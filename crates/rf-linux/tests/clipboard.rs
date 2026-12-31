#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use rf_linux::clipboard::{self, Content};
use rf_linux::fileops::Transfer;

const URI: &str = "text/uri-list";
const GNOME: &str = "x-special/gnome-copied-files";
const KDE: &str = "application/x-kde-cutselection";
const ORIGIN: &str = "application/x-kiri-files-origin";
const PNG: &str = "image/png";

struct Peer {
    child: Child,
}

impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn peer(action: &str, dir: &Path) -> Peer {
    let ready = dir.join("ready");
    let _ = std::fs::remove_file(&ready);
    let mut peer = Peer {
        child: Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "clipboard_peer", "--ignored", "--nocapture"])
            .env("KIRI_FILES_CLIPBOARD_PEER", action)
            .env("KIRI_FILES_CLIPBOARD_FIXTURE", dir)
            .spawn()
            .unwrap(),
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready.exists() {
        if let Some(status) = peer.child.try_wait().unwrap() {
            assert!(
                status.success() && ready.exists(),
                "clipboard peer exited before ready"
            );
            break;
        }
        assert!(Instant::now() < deadline, "clipboard peer timed out");
        std::thread::sleep(Duration::from_millis(20));
    }
    peer
}

fn external_contents(dir: &Path) -> HashMap<String, Vec<u8>> {
    let mut reader = peer("read", dir);
    assert!(reader.child.wait().unwrap().success());
    serde_json::from_slice(&std::fs::read(dir.join("received.json")).unwrap()).unwrap()
}

fn wait_for(mut condition: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(6);
    while !condition() {
        assert!(Instant::now() < deadline, "clipboard state did not settle");
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
#[ignore = "requires an isolated X11 or Wayland desktop and KIRI_FILES_TEST_CLIPBOARD=1"]
fn desktop_clipboard_round_trip() {
    assert_eq!(
        std::env::var("KIRI_FILES_TEST_CLIPBOARD").as_deref(),
        Ok("1")
    );
    let dir = std::env::temp_dir().join(format!("kiri-clipboard-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let paths = vec![
        dir.join("a b.txt"),
        dir.join("京都#%?\n.txt"),
        dir.join(OsString::from_vec(b"non-utf8-\xff".to_vec())),
        dir.join("symbolic-link"),
    ];
    std::fs::write(&paths[0], b"clipboard fixture").unwrap();
    std::os::unix::fs::symlink(&paths[0], &paths[3]).unwrap();
    clipboard::set_files(0, &paths, Transfer::Move).unwrap();
    let original_sequence = clipboard::sequence();
    let raw = external_contents(&dir);
    let uris = std::str::from_utf8(&raw[URI]).unwrap();
    assert!(uris.contains("a%20b.txt\r\n"));
    assert!(uris.contains("%23%25%3F%0A.txt\r\n"));
    assert!(uris.contains("non-utf8-%FF\r\n"));
    assert!(uris.contains("symbolic-link\r\n"));
    assert_eq!(raw[GNOME], [b"cut\n".as_slice(), &raw[URI]].concat());
    assert_eq!(raw[KDE], b"1");
    assert!(raw.contains_key(ORIGIN));
    assert_eq!(
        clipboard::get_files(0).unwrap(),
        Some((paths, Transfer::Move))
    );
    assert_eq!(clipboard::sequence(), original_sequence);

    {
        let _owner = peer("text", &dir);
        wait_for(|| {
            clipboard::sequence() != original_sequence
                && clipboard::can_paste()
                && !clipboard::has_files()
        });
        assert!(
            matches!(clipboard::get_content(0).unwrap(), Some(Content::Text(text)) if text == "外から pasted text")
        );
        assert!(clipboard::get_files(0).unwrap().is_none());
    }

    for action in ["gnome-cut", "kde-cut", "uri-copy"] {
        let _owner = peer(action, &dir);
        wait_for(clipboard::has_files);
        let expected = vec![dir.join("a b.txt"), dir.join("symbolic-link")];
        let kind = if action == "uri-copy" {
            Transfer::Copy
        } else {
            Transfer::Move
        };
        assert_eq!(clipboard::get_files(0).unwrap(), Some((expected, kind)));
    }

    clipboard::set_files(0, &[dir.join("a b.txt")], Transfer::Copy).unwrap();
    let raw = external_contents(&dir);
    assert_eq!(raw[KDE], b"0");
    assert!(raw[GNOME].starts_with(b"copy\n"));

    let rgba = [21, 58, 91, 255];
    clipboard::set_image(0, 1, 1, &rgba, &[]).unwrap();
    let raw = external_contents(&dir);
    let image = image::load_from_memory(&raw[PNG]).unwrap().into_rgba8();
    assert_eq!(image.dimensions(), (1, 1));
    assert_eq!(image.as_raw(), &rgba);
    std::fs::write(dir.join("image.png"), &raw[PNG]).unwrap();
    {
        let _owner = peer("png", &dir);
        assert!(
            matches!(clipboard::get_content(0).unwrap(), Some(Content::Png(bytes)) if bytes == raw[PNG])
        );
    }
    {
        let _owner = peer("oversize", &dir);
        assert!(clipboard::get_files(0).is_err());
    }
    clipboard::clear(0).unwrap();
    assert!(!clipboard::can_paste());
    clipboard::flush_on_exit();
    assert!(clipboard::set_files(0, &[dir.join("a b.txt")], Transfer::Copy).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[ignore = "subprocess fixture for desktop_clipboard_round_trip"]
fn clipboard_peer() {
    let Ok(action) = std::env::var("KIRI_FILES_CLIPBOARD_PEER") else {
        return;
    };
    let dir = PathBuf::from(std::env::var_os("KIRI_FILES_CLIPBOARD_FIXTURE").unwrap());
    let mut clipboard = arboard::Clipboard::new().unwrap();
    let uris = format!(
        "file://{}/a%20b.txt\r\nfile://{}/symbolic-link\r\n",
        dir.display(),
        dir.display()
    );
    match action.as_str() {
        "read" => {
            let formats = clipboard.get_formats().unwrap();
            let raw: HashMap<String, Vec<u8>> = [URI, GNOME, KDE, ORIGIN, PNG]
                .into_iter()
                .filter(|mime| formats.iter().any(|format| format == mime))
                .map(|mime| {
                    (
                        mime.into(),
                        clipboard.get_bytes(mime, 64 * 1024 * 1024).unwrap(),
                    )
                })
                .collect();
            std::fs::write(dir.join("received.json"), serde_json::to_vec(&raw).unwrap()).unwrap();
        }
        "text" => clipboard.set_text("外から pasted text").unwrap(),
        "gnome-cut" => clipboard
            .set_bytes(&[(GNOME, format!("cut\n{uris}").as_bytes())])
            .unwrap(),
        "kde-cut" => clipboard
            .set_bytes(&[(URI, uris.as_bytes()), (KDE, b"1")])
            .unwrap(),
        "uri-copy" => clipboard.set_bytes(&[(URI, uris.as_bytes())]).unwrap(),
        "png" => clipboard
            .set_bytes(&[(PNG, &std::fs::read(dir.join("image.png")).unwrap())])
            .unwrap(),
        "oversize" => clipboard
            .set_bytes(&[(URI, &vec![b'x'; 8 * 1024 * 1024 + 1])])
            .unwrap(),
        _ => panic!("unknown clipboard peer action"),
    }
    std::fs::write(dir.join("ready"), b"ready").unwrap();
    if action != "read" {
        std::thread::sleep(Duration::from_secs(30));
    }
}
