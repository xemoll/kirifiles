use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{OnceLock, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{App, Window};
use regex::Regex;
use serde::{Deserialize, Serialize};

const MAX_REPORT: usize = 192 * 1024;
const MAX_LOG: u64 = 48 * 1024;
const MAX_CRASH: u64 = 256 * 1024;
const CONFIG_URL: &str = "https://raw.githubusercontent.com/xemoll/kirifiles/main/support.json";
static CRASH_PENDING: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema: u8,
    app: String,
    version: String,
    platform: String,
    arch: String,
    created_at: String,
    #[serde(deserialize_with = "Option::deserialize")]
    crash_id: Option<String>,
    logs: String,
}

pub fn init() {
    CRASH_PENDING.store(crate::settings::app_dir().is_some_and(|dir| dir.join("crash-pending").is_file()), Ordering::Relaxed);
}

pub fn has_crash() -> bool { CRASH_PENDING.load(Ordering::Relaxed) }

pub fn offer_crash(cx: &mut App) {
    if !has_crash() { return; }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_secs(2)).await;
        cx.update(|cx| {
            let Some(handle) = cx.active_window().or_else(|| cx.windows().first().copied()) else { return };
            let _ = handle.update(cx, |_, window, cx| {
                use crate::prompt::{Button, Kind};
                crate::prompt::show(
                    crate::t!("Önceki oturumda çökme kaydedildi"),
                    Some(crate::t!("Ayrıntılar yalnızca bu bilgisayarda tutuldu. Raporu inceleyip kaydedebilir veya açık onayınızla gönderebilirsiniz.").into()),
                    None,
                    vec![Button::cancel(), Button::new(crate::t!("Raporu incele"), Kind::Primary, |_, window, cx| {
                        show(window, cx);
                        Ok(())
                    })],
                    window,
                    cx,
                );
            });
        });
    }).detach();
}

pub fn record_crash(dir: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join("crash.log");
    if std::fs::metadata(&path).is_ok_and(|metadata| metadata.len().saturating_add(text.len().min(MAX_CRASH as usize) as u64) > MAX_CRASH) {
        let old = dir.join("crash.log.old");
        match std::fs::remove_file(&old) {
            Ok(()) => {},
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
            Err(error) => return Err(error),
        }
        std::fs::rename(&path, old)?;
    }
    let mut file = private_options().create(true).append(true).open(path)?;
    let end = text.floor_char_boundary(text.len().min(MAX_CRASH as usize));
    file.write_all(text[..end].as_bytes())?;
    file.sync_data()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos().to_string();
    let mut pending = private_options().create(true).truncate(true).write(true).open(dir.join("crash-pending"))?;
    pending.write_all(stamp.as_bytes())?;
    CRASH_PENDING.store(true, Ordering::Relaxed);
    Ok(())
}

fn private_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

fn tail(path: &Path, limit: u64) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(limit)))?;
    let mut bytes = Vec::new();
    file.take(limit).read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    let text = if length > limit { text.split_once('\n').map_or("", |(_, rest)| rest) } else { &text };
    Ok(text.to_string())
}

fn redact(text: &str) -> String {
    static PATTERNS: OnceLock<[Regex; 5]> = OnceLock::new();
    let [sensitive, urls, paths, emails, tokens] = PATTERNS.get_or_init(|| [
        Regex::new(r"(?i)password|passwd|token|authorization|cookie|secret|credential|bearer|api[_-]?key|session[_-]?id").unwrap(),
        Regex::new(r#"(?i)\b(?:https?|sftp|ftp)://[^\s<>\"']+"#).unwrap(),
        Regex::new(r"(?i)(?:(?:file|smb)://|[a-z]:[\\/]|\\\\|/).*").unwrap(),
        Regex::new(r"(?i)\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b").unwrap(),
        Regex::new(r"\b(?:[A-Za-z0-9_+/=-]{32,}|[0-9]{6,}:[A-Za-z0-9_-]{20,}|(?:[0-9]{1,3}\.){3}[0-9]{1,3})\b").unwrap(),
    ]);
    text.lines().map(|line| {
        if sensitive.is_match(line) { return "[sensitive line removed]".to_string(); }
        let line = urls.replace_all(line, "<URL>");
        let line = paths.replace_all(&line, "<PATH>");
        let line = emails.replace_all(&line, "<EMAIL>");
        tokens.replace_all(&line, "<REDACTED>").into_owned()
    }).collect::<Vec<_>>().join("\n")
}

fn collect(dir: &Path) -> Result<String, String> {
    crate::logfile::flush();
    let mut logs = String::new();
    for name in ["kirifiles.log.old", "kirifiles.log", "crash.log"] {
        match tail(&dir.join(name), MAX_LOG) {
            Ok(text) => {
                logs.push_str(&format!("\n--- {name} ---\n"));
                logs.push_str(&redact(&text));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
            Err(_) => logs.push_str(&format!("\n--- {name}: could not read ---\n")),
        }
    }
    let mut report = Report {
        schema: 1,
        app: "Kiri Files".into(),
        version: format!("{}+{}", env!("CARGO_PKG_VERSION"), env!("KIRI_FILES_COMMIT")),
        platform: std::env::consts::OS.into(),
        arch: std::env::consts::ARCH.into(),
        created_at: chrono::Utc::now().to_rfc3339(),
        crash_id: tail(&dir.join("crash-pending"), 64).ok(),
        logs,
    };
    loop {
        let text = serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?;
        if text.len() <= MAX_REPORT {
            validate(&text)?;
            return Ok(text);
        }
        let start = report.logs.ceil_char_boundary(report.logs.len() / 2);
        report.logs = report.logs[start..].to_string();
    }
}

fn validate(text: &str) -> Result<Report, String> {
    if text.len() > MAX_REPORT { return Err(crate::t!("Rapor çok büyük (en çok 192 KiB).").into()); }
    let report: Report = serde_json::from_str(text).map_err(|_| crate::t!("Rapor geçerli bir JSON belgesi olmalıdır.").to_string())?;
    if report.schema != 1 || report.app != "Kiri Files" || report.version.len() > 64 || report.created_at.len() > 64
        || report.platform.len() > 32 || report.arch.len() > 32 || report.crash_id.as_ref().is_some_and(|id| id.len() > 64)
    {
        return Err(crate::t!("Rapor biçimi desteklenmiyor.").into());
    }
    Ok(report)
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().https_only(true).max_redirects(0).timeout_global(Some(Duration::from_secs(15))).build().into()
}

fn validate_upload(text: &str) -> Result<Report, String> {
    static VERSION: OnceLock<Regex> = OnceLock::new();
    let report = validate(text)?;
    let version = VERSION.get_or_init(|| Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.+-]+)?$").unwrap());
    if !version.is_match(&report.version)
        || !matches!(report.platform.as_str(), "linux" | "windows")
        || report.arch.is_empty() || !report.arch.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        || chrono::DateTime::parse_from_rfc3339(&report.created_at).is_err()
        || report.crash_id.as_ref().is_some_and(|id| id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(crate::t!("Rapor biçimi desteklenmiyor.").into());
    }
    Ok(report)
}

fn endpoint() -> Result<String, String> {
    let mut response = agent().get(CONFIG_URL).header("User-Agent", "KiriFiles-Support").call().map_err(|_| crate::t!("Özel rapor alıcısı henüz kullanılamıyor. Raporu yerel olarak kaydedebilirsiniz.").to_string())?;
    if !response.status().is_success() { return Err(crate::t!("Rapor alıcısı yapılandırılamadı.").into()); }
    let body = response.body_mut().with_config().limit(4096).read_to_string().map_err(|_| crate::t!("Rapor alıcısı yapılandırılamadı.").to_string())?;
    let config: serde_json::Value = serde_json::from_str(&body).map_err(|_| crate::t!("Rapor alıcısı yapılandırılamadı.").to_string())?;
    let url = config["endpoint"].as_str().unwrap_or_default();
    if config["enabled"] != true || !valid_endpoint(url) { return Err(crate::t!("Özel rapor alıcısı henüz kullanılamıyor. Raporu yerel olarak kaydedebilirsiniz.").into()); }
    Ok(url.to_string())
}

fn valid_endpoint(url: &str) -> bool {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^https://kirifiles-reports\.[a-z0-9-]+\.workers\.dev/reports$").unwrap()).is_match(url)
}

fn mark_handled(dir: &Path, report: &Report) {
    if report.crash_id.is_some() && tail(&dir.join("crash-pending"), 64).ok() == report.crash_id {
        if std::fs::remove_file(dir.join("crash-pending")).is_ok() {
            CRASH_PENDING.store(false, Ordering::Relaxed);
        }
    }
}

fn save(dir: &Path, text: &str) -> Result<PathBuf, String> {
    let report = validate(text)?;
    let reports = dir.join("reports");
    std::fs::create_dir_all(&reports).map_err(|error| error.to_string())?;
    let name = format!("KiriFiles-report-{}.json", chrono::Utc::now().format("%Y%m%d-%H%M%S-%f"));
    let path = reports.join(name);
    let mut file = private_options().create_new(true).write(true).open(&path).map_err(|error| error.to_string())?;
    file.write_all(text.as_bytes()).and_then(|_| file.sync_all()).map_err(|error| error.to_string())?;
    mark_handled(dir, &report);
    Ok(path)
}

fn send(url: &str, text: &str) -> Result<String, String> {
    validate_upload(text)?;
    if !valid_endpoint(url) { return Err(crate::t!("Rapor alıcısı yapılandırılamadı.").into()); }
    let mut response = agent().post(url).header("Content-Type", "application/json").header("User-Agent", "KiriFiles-Support").send(text.as_bytes())
        .map_err(|_| crate::t!("Rapor gönderilemedi. Daha sonra yeniden deneyin veya yerel olarak kaydedin.").to_string())?;
    if !response.status().is_success() { return Err(crate::t!("Rapor gönderilemedi. Daha sonra yeniden deneyin veya yerel olarak kaydedin.").into()); }
    let body = response.body_mut().with_config().limit(4096).read_to_string().map_err(|_| crate::t!("Alıcı yanıtı okunamadı.").to_string())?;
    let result: serde_json::Value = serde_json::from_str(&body).map_err(|_| crate::t!("Alıcı yanıtı okunamadı.").to_string())?;
    let id = result["id"].as_str().filter(|id| id.len() == 36 && id.bytes().all(|byte| byte.is_ascii_hexdigit() || byte == b'-'))
        .ok_or_else(|| crate::t!("Alıcı yanıtı okunamadı.").to_string())?;
    Ok(id.to_string())
}

pub fn show(window: &mut Window, cx: &mut App) {
    let Some(dir) = crate::settings::app_dir() else { return };
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let report = cx.background_executor().spawn(async move { collect(&dir) }).await;
        cx.update(|cx| {
            let _ = handle.update(cx, |_, window, cx| match report {
                Ok(text) => preview(text, None, None, window, cx),
                Err(error) => crate::prompt::notice(crate::t!("Hata raporu"), error, window, cx),
            });
        });
    }).detach();
}

fn preview(text: String, receiver: Option<String>, failure: Option<String>, window: &mut Window, cx: &mut App) {
    use crate::prompt::{Button, Kind};
    let mut message = crate::t!("Raporu inceleyip düzenleyin. Yalnızca Gönder düğmesine bastığınızda özel alıcıya iletilir. Otomatik gizleme tüm kişisel verileri bulamayabilir.").to_string();
    if let Some(url) = &receiver { message.push_str(&format!("\n{url}")); }
    if let Some(failure) = failure { message.push_str(&format!("\n{failure}")); }
    let destination = receiver.clone();
    let mut buttons = vec![Button::cancel(), Button::new(crate::t!("Kaydet"), Kind::Normal, move |text, window, cx| {
        let text = text.unwrap_or_default();
        validate(&text)?;
        let Some(dir) = crate::settings::app_dir() else { return Err(crate::t!("Ayar klasörü bulunamadı.").into()) };
        let handle = window.window_handle();
        let destination = destination.clone();
        cx.spawn(async move |cx| {
            let (result, text) = cx.background_executor().spawn(async move { (save(&dir, &text), text) }).await;
            cx.update(|cx| {
                let _ = handle.update(cx, |_, window, cx| match result {
                    Ok(path) => crate::prompt::notice(crate::t!("Rapor kaydedildi"), path.display().to_string(), window, cx),
                    Err(error) => preview(text, destination, Some(error), window, cx),
                });
                cx.refresh_windows();
            });
        }).detach();
        Ok(())
    })];
    if let Some(url) = receiver {
        buttons.push(Button::new(crate::t!("Raporu gönder"), Kind::Primary, move |text, window, cx| {
            let text = text.unwrap_or_default();
            let report = validate_upload(&text)?;
            let Some(dir) = crate::settings::app_dir() else { return Err(crate::t!("Ayar klasörü bulunamadı.").into()) };
            let url = url.clone();
            let handle = window.window_handle();
            cx.spawn(async move |cx| {
                let result = cx.background_executor().spawn(async move {
                    let result = send(&url, &text);
                    if result.is_ok() { mark_handled(&dir, &report); }
                    (result, text, url)
                }).await;
                cx.update(|cx| {
                    let _ = handle.update(cx, |_, window, cx| match result {
                        (Ok(id), _, _) => crate::prompt::notice(crate::t!("Rapor gönderildi"), id, window, cx),
                        (Err(error), text, url) => {
                            log::warn!("report upload failed");
                            preview(text, Some(url), Some(error), window, cx);
                        }
                    });
                    cx.refresh_windows();
                });
            }).detach();
            Ok(())
        }));
    } else {
        buttons.push(Button::new(crate::t!("Gönderime hazırla…"), Kind::Normal, |text, window, cx| {
            let text = text.unwrap_or_default();
            validate_upload(&text)?;
            let handle = window.window_handle();
            cx.spawn(async move |cx| {
                let receiver = cx.background_executor().spawn(async { endpoint() }).await;
                cx.update(|cx| {
                    let _ = handle.update(cx, |_, window, cx| match receiver {
                        Ok(url) => preview(text, Some(url), None, window, cx),
                        Err(error) => preview(text, None, Some(error), window, cx),
                    });
                });
            }).detach();
            Ok(())
        }));
    }
    crate::prompt::show_multiline(crate::t!("Hata raporu"), Some(message), Some((text, String::new())), buttons, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directory() -> PathBuf {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("kirifiles-reports-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn secrets_paths_urls_and_addresses_are_removed() {
        let text = "WARN token=do-not-share\nfailed /home/person/private.txt\nfailed C:\\Users\\person\\secret.txt\nhttps://example.test/private?q=value user@example.test\n123456789:abcdefghijklmnopqrstuvwxyz012345 192.168.1.2\nERROR decoder failed";
        let result = redact(text);
        for value in ["do-not-share", "/home/person", "person", "example.test", "123456789", "192.168.1.2"] { assert!(!result.contains(value), "{result}"); }
        assert!(result.contains("ERROR decoder failed"));
    }

    #[test]
    fn paths_with_spaces_are_removed_through_the_end_of_the_line() {
        let log = r#"WARN /home/Иван Иванов/Личные фото/отпуск 2026.jpg
WARN C:\Users\Anna Maria\My Files\estimate final.xlsx
WARN \\office\team share\бюджет квартала.csv
WARN file:///home/renée/家族 写真.png
ERROR retry failed"#;
        assert_eq!(redact(log), "WARN <PATH>\nWARN <PATH>\nWARN <PATH>\nWARN <PATH>\nERROR retry failed");
    }

    #[test]
    fn tails_are_bounded_and_skip_partial_lines() {
        let dir = directory();
        let file = dir.join("log");
        std::fs::write(&file, "first line\nsecond line\nlast line").unwrap();
        assert_eq!(tail(&file, 20).unwrap(), "last line");
        assert_eq!(tail(&file, 100).unwrap(), "first line\nsecond line\nlast line");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn report_roundtrip_and_crash_rotation_preserve_new_reports() {
        let dir = directory();
        record_crash(&dir, &"x".repeat(MAX_CRASH as usize)).unwrap();
        let first = collect(&dir).unwrap();
        let report = validate(&first).unwrap();
        assert_eq!(report.version, format!("{}+{}", env!("CARGO_PKG_VERSION"), env!("KIRI_FILES_COMMIT")));
        std::fs::write(dir.join("reports"), "occupied").unwrap();
        assert!(save(&dir, &first).is_err());
        assert!(dir.join("crash-pending").exists());
        std::fs::remove_file(dir.join("reports")).unwrap();
        let saved = save(&dir, &first).unwrap();
        assert_eq!(saved.parent().unwrap(), dir.join("reports"));
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), first);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(saved.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert!(!dir.join("crash-pending").exists());
        record_crash(&dir, "second crash").unwrap();
        assert!(dir.join("crash.log.old").exists());
        assert_eq!(std::fs::read_to_string(dir.join("crash.log")).unwrap(), "second crash");
        save(&dir, &first).unwrap();
        assert!(dir.join("crash-pending").exists());
        mark_handled(&dir, &validate(&collect(&dir).unwrap()).unwrap());
        assert!(!dir.join("crash-pending").exists());
        assert!(validate(&"x".repeat(MAX_REPORT + 1)).is_err());
        assert!(validate("{}").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn escaped_unicode_logs_stay_inside_the_upload_limit() {
        let dir = directory();
        for name in ["kirifiles.log.old", "kirifiles.log", "crash.log"] {
            std::fs::write(dir.join(name), "\u{1}\\\"あ\n".repeat(12000)).unwrap();
        }
        let text = collect(&dir).unwrap();
        assert!(text.len() <= MAX_REPORT);
        assert!(!validate(&text).unwrap().logs.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn upload_destinations_require_cloudflare_https_without_extra_parts() {
        assert!(valid_endpoint("https://kirifiles-reports.owner.workers.dev/reports"));
        assert!(!valid_endpoint("https://other.owner.workers.dev/reports"));
        for url in ["http://kirifiles-reports.owner.workers.dev/reports", "https://evil.test/reports", "https://kirifiles-reports.owner.workers.dev.evil.test/reports", "https://kirifiles-reports.owner.workers.dev/reports?token=x", "https://user@kirifiles-reports.owner.workers.dev/reports"] { assert!(!valid_endpoint(url)); }
    }

    #[test]
    fn edited_metadata_is_checked_before_upload() {
        let dir = directory();
        let mut report: serde_json::Value = serde_json::from_str(&collect(&dir).unwrap()).unwrap();
        for platform in ["linux", "windows"] {
            report["platform"] = platform.into();
            assert!(validate_upload(&report.to_string()).is_ok());
        }
        for (field, value) in [("arch", ""), ("arch", "x86 64"), ("platform", "other"), ("version", "dev"), ("created_at", "tomorrow"), ("crash_id", "bad")] {
            let mut edited = report.clone();
            edited[field] = value.into();
            assert!(validate(&edited.to_string()).is_ok());
            assert!(validate_upload(&edited.to_string()).is_err());
        }
        report.as_object_mut().unwrap().remove("crash_id");
        assert!(validate_upload(&report.to_string()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
