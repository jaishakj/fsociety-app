//! Lightweight local panic/crash logger so device crashes leave an exact,
//! user-shareable record (message, location, version, timestamp) inside the
//! app-private directory without adding external crash-reporting SDKs.

use chrono::Utc;
use std::{
    fs,
    io::{Read, Write},
    panic::PanicHookInfo,
    path::{Path, PathBuf},
    sync::{Mutex, Once, OnceLock},
};

pub(crate) const CRASH_LOG_MAX_BYTES: usize = 8 * 1024;

static HOOK_ONCE: Once = Once::new();
static CRASH_LOG_PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn truncate_utf8(input: &str, max_bytes: usize) -> &str {
    if input.len() <= max_bytes {
        return input;
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    &input[..end]
}

fn payload_text(info: &PanicHookInfo<'_>) -> String {
    if let Some(msg) = info.payload().downcast_ref::<&str>() {
        (*msg).to_owned()
    } else if let Some(msg) = info.payload().downcast_ref::<String>() {
        msg.clone()
    } else {
        "non-string panic payload".to_owned()
    }
}

pub(crate) fn format_crash_report(
    version: &str,
    timestamp: &str,
    message: &str,
    location: Option<&str>,
) -> String {
    let loc = location.unwrap_or("unknown location");
    let raw = format!(
        "version: {version}\ntime: {timestamp}\nlocation: {loc}\nmessage: {message}\n"
    );
    truncate_utf8(&raw, CRASH_LOG_MAX_BYTES).to_owned()
}

fn write_atomic_best_effort(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("log.tmp");
    let wrote = fs::File::create(&tmp).and_then(|mut file| {
        file.write_all(content.as_bytes())?;
        file.sync_all()
    });
    if wrote.is_ok() {
        let _ = fs::rename(&tmp, path);
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

/// Install a process-wide panic hook once, chaining to the previous hook so
/// Android logcat still receives the panic while we save a local copy.
pub(crate) fn install_panic_hook(log_path: PathBuf) {
    let slot = CRASH_LOG_PATH.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(log_path);
    }
    HOOK_ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let location = info
                .location()
                .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()));
            let message = payload_text(info);
            let timestamp = Utc::now().to_rfc3339();
            let report = format_crash_report(
                env!("CARGO_PKG_VERSION"),
                &timestamp,
                &message,
                location.as_deref(),
            );
            if let Some(path) = CRASH_LOG_PATH
                .get()
                .and_then(|lock| lock.lock().ok())
                .and_then(|guard| guard.clone())
            {
                write_atomic_best_effort(&path, &report);
            }
            previous(info);
        }));
    });
}

pub(crate) fn read_last_crash(log_path: &Path) -> Option<String> {
    let file = fs::File::open(log_path).ok()?;
    let mut bytes = Vec::with_capacity(CRASH_LOG_MAX_BYTES.min(4096));
    file.take(CRASH_LOG_MAX_BYTES as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8_lossy(&bytes).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

pub(crate) fn clear_crash_log(log_path: &Path) {
    let _ = fs::remove_file(log_path);
}

#[cfg(test)]
mod tests {
    use super::{clear_crash_log, format_crash_report, read_last_crash, truncate_utf8};
    use super::{write_atomic_best_effort, CRASH_LOG_MAX_BYTES};

    #[test]
    fn format_crash_report_includes_metadata_and_caps_utf8_safely() {
        let long_msg = "黒".repeat(4000);
        let report = format_crash_report(
            "0.1.0",
            "2026-12-30T10:00:00Z",
            &long_msg,
            Some("src/app.rs:42:7"),
        );
        assert!(report.contains("version: 0.1.0"));
        assert!(report.contains("location: src/app.rs:42:7"));
        assert!(report.len() <= CRASH_LOG_MAX_BYTES);
        assert!(truncate_utf8("ééé", 3).is_char_boundary(truncate_utf8("ééé", 3).len()));
    }

    #[test]
    fn crash_log_round_trips_and_clears() {
        let path = std::env::temp_dir().join(format!("fsociety-crash-{}.log", std::process::id()));
        write_atomic_best_effort(&path, "version: 0.1.0\nmessage: boom\n");
        let loaded = read_last_crash(&path);
        assert!(loaded.as_deref().is_some_and(|s| s.contains("boom")));
        clear_crash_log(&path);
        assert!(read_last_crash(&path).is_none());
    }
}
