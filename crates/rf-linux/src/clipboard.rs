use std::collections::HashSet;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use parking_lot::Mutex;
use percent_encoding::{AsciiSet, CONTROLS, percent_decode, percent_encode};

use crate::fileops::Transfer;

const URI: &str = "text/uri-list";
const GNOME: &str = "x-special/gnome-copied-files";
const KDE_CUT: &str = "application/x-kde-cutselection";
const ORIGIN: &str = "application/x-kiri-files-origin";
const PNG: &str = "image/png";
const MAX_FILES_BYTES: usize = 8 * 1024 * 1024;
const MAX_CONTENT_BYTES: usize = 64 * 1024 * 1024;
const FILES: u8 = 1;
const CONTENT: u8 = 2;
const URI_ESCAPE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'%')
    .add(b'#')
    .add(b'?')
    .add(b'"')
    .add(b'[')
    .add(b']')
    .add(b'\\')
    .add(b'<')
    .add(b'>')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}')
    .add(b';');

pub enum Content {
    Png(Vec<u8>),
    Rgba { w: u32, h: u32, rgba: Vec<u8> },
    Text(String),
}

struct Session {
    clipboard: arboard::Clipboard,
    origin: Option<Vec<u8>>,
}

struct State {
    session: Mutex<Option<Session>>,
    sequence: AtomicU32,
    formats: AtomicU8,
    stopped: AtomicBool,
}

fn state() -> &'static State {
    static STATE: OnceLock<State> = OnceLock::new();
    STATE.get_or_init(|| {
        let state = State {
            session: Mutex::new(None),
            sequence: AtomicU32::new(1),
            formats: AtomicU8::new(0),
            stopped: AtomicBool::new(false),
        };
        if let Err(error) = std::thread::Builder::new()
            .name("kiri-clipboard-watch".into())
            .spawn(monitor)
        {
            log::error!("clipboard monitor: {error}");
        }
        state
    })
}

fn session(slot: &mut Option<Session>) -> Result<&mut Session> {
    if slot.is_none() {
        *slot = Some(Session {
            clipboard: arboard::Clipboard::new().context("open desktop clipboard")?,
            origin: None,
        });
    }
    slot.as_mut().context("desktop clipboard is unavailable")
}

fn with_session<T>(f: impl FnOnce(&mut Session, &State) -> Result<T>) -> Result<T> {
    let state = state();
    ensure!(
        !state.stopped.load(Ordering::Acquire),
        "clipboard is shutting down"
    );
    let mut slot = state.session.lock();
    ensure!(
        !state.stopped.load(Ordering::Acquire),
        "clipboard is shutting down"
    );
    f(session(&mut slot)?, state)
}

fn offered(formats: &[String]) -> u8 {
    let files = formats
        .iter()
        .any(|format| format == URI || format == GNOME);
    let content = formats.iter().any(|format| {
        format == PNG
            || format.starts_with("text/plain")
            || matches!(format.as_str(), "UTF8_STRING" | "STRING" | "TEXT")
    });
    (u8::from(files) * FILES) | (u8::from(content) * CONTENT)
}

fn refresh(session: &mut Session, state: &State) -> Result<()> {
    let formats = session.clipboard.get_formats()?;
    state.formats.store(offered(&formats), Ordering::Release);
    if let Some(origin) = &session.origin {
        let unchanged = formats.iter().any(|format| format == ORIGIN)
            && session
                .clipboard
                .get_bytes(ORIGIN, 128)
                .is_ok_and(|bytes| bytes == *origin);
        if !unchanged {
            session.origin = None;
            state.sequence.fetch_add(1, Ordering::AcqRel);
        }
    }
    Ok(())
}

fn monitor() {
    let state = state();
    let mut last_error = String::new();
    while !state.stopped.load(Ordering::Acquire) {
        if let Some(mut slot) = state.session.try_lock() {
            if state.stopped.load(Ordering::Acquire) {
                break;
            }
            let result = session(&mut slot).and_then(|session| refresh(session, state));
            match result {
                Ok(()) => last_error.clear(),
                Err(error) => {
                    let message = format!("{error:#}");
                    if message != last_error {
                        log::warn!("clipboard monitor: {message}");
                        last_error = message;
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(400));
    }
}

pub fn sequence() -> u32 {
    state().sequence.load(Ordering::Acquire)
}
pub fn has_files() -> bool {
    state().formats.load(Ordering::Acquire) & FILES != 0
}
pub fn can_paste() -> bool {
    state().formats.load(Ordering::Acquire) != 0
}

pub fn clear(_owner: isize) -> Result<()> {
    with_session(|session, state| {
        session.clipboard.clear()?;
        session.origin = None;
        state.formats.store(0, Ordering::Release);
        state.sequence.fetch_add(1, Ordering::AcqRel);
        Ok(())
    })
}

pub fn set_files(owner: isize, paths: &[PathBuf], kind: Transfer) -> Result<()> {
    if paths.is_empty() {
        return clear(owner);
    }
    let uris = encode_uris(paths)?;
    let action = if kind == Transfer::Move {
        "cut"
    } else {
        "copy"
    };
    let gnome = format!("{action}\n{uris}");
    with_session(|session, state| {
        let serial = state.sequence.load(Ordering::Acquire).wrapping_add(1);
        let origin = format!("{}:{serial}", std::process::id()).into_bytes();
        let kde = if kind == Transfer::Move { b"1" } else { b"0" };
        session.clipboard.set_bytes(&[
            (URI, uris.as_bytes()),
            (GNOME, gnome.as_bytes()),
            (KDE_CUT, kde),
            (ORIGIN, &origin),
        ])?;
        session.origin = Some(origin);
        state.formats.store(FILES, Ordering::Release);
        state.sequence.fetch_add(1, Ordering::AcqRel);
        Ok(())
    })
}

pub fn get_files(_owner: isize) -> Result<Option<(Vec<PathBuf>, Transfer)>> {
    with_session(|session, state| {
        let formats = session.clipboard.get_formats()?;
        state.formats.store(offered(&formats), Ordering::Release);
        let has = |mime: &str| formats.iter().any(|format| format == mime);
        let (paths, kind) = if has(GNOME) {
            decode_gnome(&session.clipboard.get_bytes(GNOME, MAX_FILES_BYTES)?)?
        } else if has(URI) {
            let uris = session.clipboard.get_bytes(URI, MAX_FILES_BYTES)?;
            let kind =
                if has(KDE_CUT) && session.clipboard.get_bytes(KDE_CUT, 16)?.as_slice() == b"1" {
                    ensure!(
                        session.clipboard.get_bytes(URI, MAX_FILES_BYTES)? == uris,
                        "clipboard changed while reading files"
                    );
                    Transfer::Move
                } else {
                    Transfer::Copy
                };
            (decode_uris(&uris)?, kind)
        } else {
            return Ok(None);
        };
        Ok((!paths.is_empty()).then_some((paths, kind)))
    })
}

pub fn get_content(_owner: isize) -> Result<Option<Content>> {
    with_session(|session, state| {
        let formats = session.clipboard.get_formats()?;
        state.formats.store(offered(&formats), Ordering::Release);
        if formats.iter().any(|format| format == PNG) {
            return Ok(Some(Content::Png(
                session.clipboard.get_bytes(PNG, MAX_CONTENT_BYTES)?,
            )));
        }
        if offered(&formats) & CONTENT != 0 {
            match session.clipboard.get_text() {
                Ok(text) => return Ok(Some(Content::Text(text))),
                Err(arboard::Error::ContentNotAvailable) => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(None)
    })
}

pub fn set_image(_owner: isize, w: u32, h: u32, rgba: &[u8], _png: &[u8]) -> Result<()> {
    let count = (w as usize)
        .checked_mul(h as usize)
        .and_then(|count| count.checked_mul(4));
    ensure!(
        w > 0 && h > 0 && count == Some(rgba.len()) && rgba.len() <= MAX_CONTENT_BYTES,
        "invalid clipboard image dimensions"
    );
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(rgba)?;
    }
    with_session(|session, state| {
        session.clipboard.set_bytes(&[(PNG, &png)])?;
        session.origin = None;
        state.formats.store(CONTENT, Ordering::Release);
        state.sequence.fetch_add(1, Ordering::AcqRel);
        Ok(())
    })
}

pub fn flush_on_exit() {
    state().stopped.store(true, Ordering::Release);
    drop(state().session.lock().take());
}

fn encode_uris(paths: &[PathBuf]) -> Result<String> {
    let mut uris = String::new();
    for path in paths {
        ensure!(
            path.is_absolute() && !path.as_os_str().as_bytes().contains(&0),
            "clipboard requires absolute local paths"
        );
        let uri = percent_encode(path.as_os_str().as_bytes(), URI_ESCAPE);
        use std::fmt::Write;
        write!(uris, "file://{uri}\r\n")?;
        ensure!(
            uris.len() <= MAX_FILES_BYTES,
            "clipboard file list is too large"
        );
    }
    Ok(uris)
}

fn decode_uris(bytes: &[u8]) -> Result<Vec<PathBuf>> {
    ensure!(
        bytes.len() <= MAX_FILES_BYTES,
        "clipboard file list is too large"
    );
    let mut paths = Vec::new();
    let mut seen = HashSet::new();
    for line in bytes.split(|byte| *byte == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        let uri = line
            .strip_prefix(b"file://")
            .context("clipboard contains an unsupported file URI")?;
        let slash = uri
            .iter()
            .position(|byte| *byte == b'/')
            .context("clipboard file URI has no absolute path")?;
        ensure!(
            uri[..slash].is_empty() || uri[..slash].eq_ignore_ascii_case(b"localhost"),
            "clipboard contains a remote file URI"
        );
        let path = &uri[slash..];
        ensure!(
            !path
                .iter()
                .any(|byte| byte.is_ascii_control() || matches!(*byte, b'?' | b'#')),
            "invalid clipboard file URI"
        );
        let mut at = 0;
        while at < path.len() {
            if path[at] == b'%' {
                ensure!(
                    path.get(at + 1).is_some_and(u8::is_ascii_hexdigit)
                        && path.get(at + 2).is_some_and(u8::is_ascii_hexdigit),
                    "invalid URI escape"
                );
                at += 2;
            }
            at += 1;
        }
        let path = percent_decode(path).collect::<Vec<_>>();
        ensure!(!path.contains(&0), "clipboard path contains a NUL byte");
        let path = PathBuf::from(OsString::from_vec(path));
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    }
    Ok(paths)
}

fn decode_gnome(bytes: &[u8]) -> Result<(Vec<PathBuf>, Transfer)> {
    let end = bytes
        .iter()
        .position(|byte| *byte == b'\n')
        .context("clipboard file action is missing")?;
    let action = bytes[..end].strip_suffix(b"\r").unwrap_or(&bytes[..end]);
    let kind = match action {
        b"cut" => Transfer::Move,
        b"copy" => Transfer::Copy,
        _ => bail!("invalid clipboard file action"),
    };
    Ok((decode_uris(&bytes[end + 1..])?, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uris_preserve_names_and_symbolic_links() {
        let paths = vec![
            PathBuf::from("/tmp/霧 files/#a%?;[b]\n.txt"),
            PathBuf::from(OsString::from_vec(b"/tmp/non-utf8-\xff".to_vec())),
            PathBuf::from("/tmp/a-link"),
        ];
        let encoded = encode_uris(&paths).unwrap();
        assert!(encoded.contains("%23a%25%3F%3B%5Bb%5D%0A.txt"));
        assert_eq!(decode_uris(encoded.as_bytes()).unwrap(), paths);
    }

    #[test]
    fn local_uris_accept_comments_crlf_and_deduplicate() {
        assert_eq!(
            decode_uris(b"# comment\r\nfile://localhost/tmp/a%20b\r\nfile:///tmp/a%20b\n\n")
                .unwrap(),
            vec![PathBuf::from("/tmp/a b")]
        );
    }

    #[test]
    fn malformed_or_remote_uris_never_become_local_files() {
        for uri in [
            "file://server/share/file",
            "file://user@localhost/tmp/a",
            "file://localhost:80/tmp/a",
            "file://relative",
            "file:///tmp/a%00b",
            "file:///tmp/a%",
            "file:///tmp/a%xy",
            "file:///tmp/a#fragment",
            "file:///tmp/a?query",
            "https://example.com/a",
        ] {
            assert!(decode_uris(uri.as_bytes()).is_err(), "{uri}");
        }
        assert!(encode_uris(&[PathBuf::from("relative")]).is_err());
    }

    #[test]
    fn actions_are_atomic_with_gnome_paths() {
        assert_eq!(
            decode_gnome(b"cut\nfile:///tmp/a\n").unwrap(),
            (vec![PathBuf::from("/tmp/a")], Transfer::Move)
        );
        assert_eq!(
            decode_gnome(b"copy\r\nfile:///tmp/a").unwrap().1,
            Transfer::Copy
        );
        assert!(decode_gnome(b"move\nfile:///tmp/a").is_err());
        assert!(decode_gnome(b"cut").is_err());
    }

    #[test]
    fn paste_availability_includes_text_and_images() {
        for mime in ["text/plain;charset=utf-8", "UTF8_STRING", PNG] {
            assert_eq!(offered(&[mime.into()]), CONTENT);
        }
        assert_eq!(offered(&[URI.into(), GNOME.into()]), FILES);
        assert_eq!(offered(&["application/pdf".into()]), 0);
    }

    #[test]
    fn invalid_image_sizes_fail_before_opening_the_desktop() {
        for (w, h, bytes) in [
            (0, 2, vec![]),
            (1, 1, vec![0; 3]),
            (u32::MAX, u32::MAX, vec![]),
        ] {
            assert!(set_image(0, w, h, &bytes, &[]).is_err());
        }
    }
}
