//! Persisted user settings.
//!
//! The backend is the single source of truth: one in-memory `Settings`
//! lives in `AppState`, every window changes it through a *partial* patch
//! (`update_settings`), and the merged result is broadcast back to all
//! windows. Windows never write their whole local copy, so the widget
//! (position / pin / lock) and the settings panel (appearance) can't
//! overwrite each other's fields with stale values.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub scale: f64,
    pub opacity: u32,     // 20..100 (percent, applied to card background)
    pub radius: u32,      // corner radius in px
    pub bg_color: String, // hex without '#'
    pub always_on_top: bool,
    pub pos_x: i32,
    pub pos_y: i32,
    pub layout_locked: bool,
    pub pos_locked: bool,
    pub show_lock: bool,
    pub show_pin: bool,
    pub show_settings: bool,
    pub theme: String,
    pub custom_css: String,
    // Experimental single "hard block" switch. While locked it engages
    // BOTH blocking layers: the keyboard hook (breaks Alt+Shift /
    // Ctrl+Shift before the switch fires) and the registry-level disable
    // (HKCU\Keyboard Layout\Toggle + SPI_SETLANGTOGGLE — the reliable one
    // that games respect). Off by default because it writes to the
    // registry; guarded by a backup file and a RunOnce restore entry.
    // Win+Space and the taskbar indicator keep working either way.
    pub block_hotkeys: bool,
    // Check for updates on start and every few hours, and install them
    // automatically while the layout is not locked.
    pub auto_update: bool,
    // App version that last ran, to show "What's new" once after an update.
    pub last_version: String,
    // Language the lock uses: "" = whatever layout is active when locking,
    // or a code such as "EN" (see lock::pick_target).
    pub lock_lang: String,
    // Per-app rules: switch (and optionally lock) the layout when that app
    // becomes the active window.
    pub game_rules: Vec<GameRule>,
    // Global hotkey that toggles the lock, e.g. "Ctrl+Alt+L"; "" = off.
    pub lock_hotkey: String,
    // Hide the widget while the active window is fullscreen.
    pub hide_fullscreen: bool,
}

/// One per-app rule (settings panel: "Apps").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct GameRule {
    /// Executable file name, e.g. "game.exe" (matched case-insensitively).
    pub exe: String,
    /// Language code to switch to ("" = the lock language).
    pub lang: String,
    /// Also lock the layout while this app is active.
    pub lock: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            scale: 1.0,
            opacity: 100,
            radius: 16,
            bg_color: "1E1E1E".into(),
            always_on_top: true,
            pos_x: 1000,
            pos_y: 400,
            layout_locked: false,
            pos_locked: false,
            show_lock: true,
            show_pin: true,
            show_settings: true,
            theme: "default".into(),
            custom_css: String::new(),
            block_hotkeys: false,
            auto_update: true,
            last_version: String::new(),
            lock_lang: String::new(),
            game_rules: Vec::new(),
            lock_hotkey: "Ctrl+Alt+L".into(),
            hide_fullscreen: false,
        }
    }
}

impl Settings {
    /// Parse a settings file's contents. Missing fields take their defaults
    /// and unknown fields are ignored, so old/new files stay compatible;
    /// unparseable content falls back to all defaults.
    pub fn from_json(txt: &str) -> Settings {
        serde_json::from_str(txt).unwrap_or_default()
    }

    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .map(|t| Settings::from_json(&t))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(txt) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, txt);
        }
    }

    /// Merge a partial JSON object into these settings. Only the keys present
    /// in `patch` change. Returns an error (and leaves `self` untouched) if
    /// the patch isn't an object or a value has the wrong type.
    pub fn apply_patch(&mut self, patch: &serde_json::Value) -> Result<(), String> {
        let patch = patch.as_object().ok_or("patch must be a JSON object")?;
        let mut merged = serde_json::to_value(&*self).map_err(|e| e.to_string())?;
        let obj = merged
            .as_object_mut()
            .expect("Settings serializes to an object");
        for (k, v) in patch {
            // Ignore keys that aren't settings fields instead of silently
            // carrying them around.
            if obj.contains_key(k) {
                obj.insert(k.clone(), v.clone());
            }
        }
        *self = serde_json::from_value(merged).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Defaults for appearance/behavior, but keep the widget's position and
    /// lock state — a "reset settings" click shouldn't yank the widget
    /// across the screen or drop an active lock mid-session.
    pub fn reset_preserving_state(&self) -> Settings {
        Settings {
            pos_x: self.pos_x,
            pos_y: self.pos_y,
            layout_locked: self.layout_locked,
            pos_locked: self.pos_locked,
            last_version: self.last_version.clone(),
            // The app list is data the user typed in, not a preference.
            game_rules: self.game_rules.clone(),
            ..Settings::default()
        }
    }

    /// Record that `current` is running. Returns `Some(current)` when this is
    /// the first start after an update from a known earlier version (show
    /// "What's new"). A fresh install or the same version returns `None`.
    pub fn note_running_version(&mut self, current: &str) -> Option<String> {
        if self.last_version == current {
            return None;
        }
        let upgraded = !self.last_version.is_empty();
        self.last_version = current.to_string();
        upgraded.then(|| current.to_string())
    }
}

/// `<app_config_dir>/<file>`, falling back to the temp dir.
pub fn config_file(config_dir: Option<PathBuf>, file: &str) -> PathBuf {
    config_dir.unwrap_or_else(std::env::temp_dir).join(file)
}

/// Run `f` once per burst of requests: after a request arrives, wait until
/// no new request has come for `delay`, then call `f`. Used to save
/// settings.json once a slider drag settles instead of on every tick.
/// The thread exits once every `Sender` is dropped (after a final call).
pub fn spawn_debounced(delay: Duration, f: impl Fn() + Send + 'static) -> Sender<()> {
    let (tx, rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            while rx.recv_timeout(delay).is_ok() {}
            f();
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn debounce_coalesces_a_burst_into_one_call() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        let tx = spawn_debounced(Duration::from_millis(50), move || {
            c.fetch_add(1, Ordering::SeqCst);
        });
        for _ in 0..10 {
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        tx.send(()).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "a later change saves again"
        );
    }

    #[test]
    fn missing_fields_take_defaults() {
        let s = Settings::from_json(r#"{ "opacity": 50 }"#);
        assert_eq!(s.opacity, 50);
        assert_eq!(s.radius, Settings::default().radius);
        assert_eq!(s.theme, "default");
        assert!(!s.block_hotkeys, "hard block must be off by default");
    }

    #[test]
    fn unknown_fields_are_ignored_and_garbage_falls_back() {
        let s = Settings::from_json(r#"{ "radius": 3, "from_the_future": true }"#);
        assert_eq!(s.radius, 3);
        assert_eq!(Settings::from_json("not json"), Settings::default());
    }

    #[test]
    fn roundtrip_through_file() {
        let dir = std::env::temp_dir().join(format!("llw-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let s = Settings {
            pos_x: -120,
            custom_css: "#lang { color: red; }".into(),
            ..Settings::default()
        };
        s.save(&path);
        assert_eq!(Settings::load(&path), s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn patch_changes_only_given_fields() {
        let mut s = Settings {
            pos_x: 10,
            layout_locked: true,
            ..Settings::default()
        };
        s.apply_patch(&json!({ "opacity": 40, "theme": "minimal" }))
            .unwrap();
        assert_eq!(s.opacity, 40);
        assert_eq!(s.theme, "minimal");
        // Fields owned by the widget are untouched by a settings-panel patch.
        assert_eq!(s.pos_x, 10);
        assert!(s.layout_locked);
    }

    #[test]
    fn patch_ignores_unknown_keys() {
        let mut s = Settings::default();
        s.apply_patch(&json!({ "nope": 1, "radius": 4 })).unwrap();
        assert_eq!(s.radius, 4);
    }

    #[test]
    fn bad_patch_is_rejected_without_changes() {
        let mut s = Settings::default();
        assert!(s.apply_patch(&json!({ "opacity": "loud" })).is_err());
        assert!(s.apply_patch(&json!([1, 2])).is_err());
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn whats_new_only_after_an_update() {
        let mut s = Settings::default();
        assert_eq!(s.note_running_version("1.3.0"), None, "fresh install");
        assert_eq!(s.last_version, "1.3.0");
        assert_eq!(s.note_running_version("1.3.0"), None, "same version");
        assert_eq!(s.note_running_version("1.4.0"), Some("1.4.0".into()));
        assert_eq!(s.note_running_version("1.4.0"), None, "shown once");
    }

    #[test]
    fn new_fields_have_safe_defaults_and_patch() {
        let s = Settings::from_json(r#"{"scale":1.0}"#);
        assert_eq!(s.lock_lang, "");
        assert!(s.game_rules.is_empty());
        assert_eq!(s.lock_hotkey, "Ctrl+Alt+L");
        assert!(!s.hide_fullscreen);
        let mut s = s;
        s.apply_patch(&serde_json::json!({
            "game_rules": [{"exe": "game.exe", "lang": "EN", "lock": true}, {"exe": "x.exe"}]
        }))
        .unwrap();
        assert_eq!(s.game_rules.len(), 2);
        assert!(s.game_rules[0].lock && !s.game_rules[1].lock);
        assert!(s
            .apply_patch(&serde_json::json!({"game_rules": "nope"}))
            .is_err());
    }

    #[test]
    fn auto_update_is_on_by_default() {
        assert!(Settings::default().auto_update);
        assert!(Settings::from_json("{}").auto_update);
    }

    #[test]
    fn reset_keeps_position_and_locks() {
        let s = Settings {
            pos_x: 5,
            pos_y: 6,
            layout_locked: true,
            pos_locked: true,
            opacity: 30,
            block_hotkeys: true,
            ..Settings::default()
        };
        let r = s.reset_preserving_state();
        assert_eq!((r.pos_x, r.pos_y), (5, 6));
        assert!(r.layout_locked && r.pos_locked);
        assert_eq!(r.opacity, 100);
        assert!(!r.block_hotkeys);
    }

    #[test]
    fn reset_keeps_last_version() {
        let s = Settings {
            last_version: "1.3.0".into(),
            ..Settings::default()
        };
        assert_eq!(s.reset_preserving_state().last_version, "1.3.0");
    }
}
