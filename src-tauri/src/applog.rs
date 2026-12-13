//! Diagnostics log: `app.log` in the config folder, one line per decision
//! (placement, lock changes, rules, hotkey, updates). Rotated to `app.log.1`
//! at `MAX_BYTES`, so it stays under about 2 MB. Never log keystrokes or
//! window titles: only executable names that match a rule.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const MAX_BYTES: u64 = 1024 * 1024;

static PATH: OnceLock<PathBuf> = OnceLock::new();
// Serializes writers (the enforcement thread, commands, the UI thread).
static WRITE: Mutex<()> = Mutex::new(());

pub fn init(path: PathBuf) {
    let _ = PATH.set(path);
}

/// Folder that holds the log (for "Open log folder").
pub fn dir() -> Option<PathBuf> {
    PATH.get().and_then(|p| p.parent().map(Path::to_path_buf))
}

/// Append one line. Errors are ignored: logging must never break the app.
pub fn write(msg: &str) {
    let Some(path) = PATH.get() else {
        return;
    };
    let _guard = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    append(path, &format!("{} {}", timestamp(), msg), MAX_BYTES);
}

/// Append `line` to `path`, first rotating the file to `<path>.1` if it
/// already holds `max` bytes or more.
pub fn append(path: &Path, line: &str, max: u64) {
    if std::fs::metadata(path)
        .map(|m| m.len() >= max)
        .unwrap_or(false)
    {
        let mut old = path.as_os_str().to_owned();
        old.push(".1");
        let _ = std::fs::rename(path, PathBuf::from(old));
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

#[cfg(windows)]
fn timestamp() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    )
}

#[cfg(not(windows))]
fn timestamp() -> String {
    String::new()
}

/// `applog!("placed widget at {x},{y}")`: format and write one line.
#[macro_export]
macro_rules! applog {
    ($($arg:tt)*) => { $crate::applog::write(&format!($($arg)*)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_when_full() {
        let dir = std::env::temp_dir().join(format!("wlw-log-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = dir.join("app.log");
        append(&log, "one", 10);
        append(&log, "two", 10); // 4 bytes < 10: same file
        append(&log, "three", 10); // 8 bytes < 10: same file
        append(&log, "four", 10); // 14 bytes >= 10: rotate first
        let cur = std::fs::read_to_string(&log).unwrap();
        let old = std::fs::read_to_string(dir.join("app.log.1")).unwrap();
        assert_eq!(cur.lines().collect::<Vec<_>>(), ["four"]);
        assert_eq!(old.lines().collect::<Vec<_>>(), ["one", "two", "three"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
