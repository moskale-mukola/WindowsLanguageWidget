//! Lock state and the pure decisions the enforcement loop makes.
//!
//! Everything here is plain data + logic (no Win32 calls), so the rules
//! that decide *which window we track* and *when we snap the layout back*
//! are unit-testable.

use std::time::{Duration, Instant};

use crate::settings::{GameRule, Settings};

/// Minimum gap between two snap-back requests. Throttles re-enforcement so
/// we don't hammer apps that ignore/fight WM_INPUTLANGCHANGEREQUEST, while
/// still correcting fast enough to feel instant.
pub const ENFORCE_THROTTLE: Duration = Duration::from_millis(100);

/// How often the background thread polls the foreground layout.
pub const POLL_INTERVAL: Duration = Duration::from_millis(80);

pub struct Lock {
    pub layout_locked: bool,
    /// HKL captured when the lock was engaged; 0 = unknown.
    pub target: usize,
    pub last_enforce: Instant,
    // Last foreground window that wasn't one of our own (widget/settings).
    // Enforcement and lock-target capture act on this, not a fresh
    // GetForegroundWindow() call, so opening the settings panel (which can
    // steal focus) doesn't corrupt which app we're tracking.
    pub last_external_hwnd: isize,
    // Our own window handles, excluded when picking "the target app".
    pub own_hwnds: Vec<isize>,
    // The widget window specifically. If it ever becomes the foreground
    // window (WebView2 grabs focus on click), we bounce focus straight back
    // to last_external_hwnd so the game keeps the keyboard.
    pub widget_hwnd: isize,
    // Mirror of Settings::block_hotkeys, so the enforcement loop can sync
    // the blocking layers without touching the settings mutex.
    pub block_hotkeys: bool,
    // True while the lock was engaged by a per-app rule (not by the user).
    // Such a lock is released when the user leaves that app, and is never
    // saved as `layout_locked`.
    pub auto_locked: bool,
    // Mirrors of settings the enforcement loop reads every tick (see
    // `mirror`), so it never needs the settings mutex.
    pub lock_lang: String,
    pub rules: Vec<GameRule>,
    pub hide_fullscreen: bool,
}

impl Default for Lock {
    fn default() -> Self {
        Lock {
            layout_locked: false,
            target: 0,
            last_enforce: Instant::now(),
            last_external_hwnd: 0,
            own_hwnds: Vec::new(),
            widget_hwnd: 0,
            block_hotkeys: false,
            auto_locked: false,
            lock_lang: String::new(),
            rules: Vec::new(),
            hide_fullscreen: false,
        }
    }
}

impl Lock {
    /// Both blocking layers (keyboard hook + registry) are engaged only
    /// while the layout is locked AND the user opted into the hard block.
    pub fn hard_block(&self) -> bool {
        self.layout_locked && self.block_hotkeys
    }

    /// Copy the settings the enforcement loop needs.
    pub fn mirror(&mut self, s: &Settings) {
        self.block_hotkeys = s.block_hotkeys;
        self.lock_lang = s.lock_lang.clone();
        self.rules = s.game_rules.clone();
        self.hide_fullscreen = s.hide_fullscreen;
    }

    /// Update `last_external_hwnd` from the WinEvent-tracked foreground
    /// (preferred) or a fresh GetForegroundWindow() value, skipping our own
    /// windows and nulls, and return the resulting window.
    pub fn track_external(&mut self, tracked: isize, raw: isize) -> isize {
        self.last_external_hwnd =
            pick_external(tracked, raw, &self.own_hwnds, self.last_external_hwnd);
        self.last_external_hwnd
    }
}

/// Which window counts as "the app the user is in": the WinEvent-tracked
/// foreground if it's a real external window, else the raw foreground if
/// that is, else whatever we had before.
pub fn pick_external(tracked: isize, raw: isize, own: &[isize], last: isize) -> isize {
    if tracked != 0 && !own.contains(&tracked) {
        tracked
    } else if raw != 0 && !own.contains(&raw) {
        raw
    } else {
        last
    }
}

/// Should we snap the layout back? Compares only the HKL low word (the
/// language id): the high word (device/layout variant) can legitimately
/// differ for the same language.
pub fn needs_enforce(cur_hkl: usize, target: usize) -> bool {
    target != 0 && cur_hkl != 0 && (cur_hkl & 0xFFFF) != (target & 0xFFFF)
}

/// What the widget shows: the stable lock target while locked (so a brief
/// Alt+Shift-then-snap-back doesn't flicker), the live layout otherwise.
pub fn display_hkl(locked: bool, target: usize, cur_hkl: usize) -> usize {
    if locked {
        target
    } else {
        cur_hkl
    }
}

/// The layout to lock to: the first installed layout whose language code is
/// `lang` (e.g. "EN"), or `current` when `lang` is empty or not installed.
/// `installed` pairs each HKL with its code (keyboard::lang_of_hkl).
pub fn pick_target(lang: &str, installed: &[(usize, String)], current: usize) -> usize {
    if lang.is_empty() {
        return current;
    }
    installed
        .iter()
        .find(|(_, code)| code.eq_ignore_ascii_case(lang))
        .map(|(hkl, _)| *hkl)
        .unwrap_or(current)
}

/// The rule for an executable name, matched case-insensitively. A rule may
/// be written with or without ".exe", or as a full path.
pub fn match_rule<'a>(rules: &'a [GameRule], exe: &str) -> Option<&'a GameRule> {
    fn norm(s: &str) -> String {
        let name = s
            .trim()
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_lowercase();
        name.strip_suffix(".exe").unwrap_or(&name).to_string()
    }
    let exe = norm(exe);
    if exe.is_empty() {
        return None;
    }
    rules.iter().find(|r| norm(&r.exe) == exe)
}

/// What to do when the active app changes from one whose rule is
/// `prev` (None = no rule) to `next`. Rules act only on these edges, so a
/// manual unlock inside a game holds until the user leaves and comes back.
#[derive(Debug, PartialEq)]
pub struct RuleStep {
    /// Release the lock if a rule engaged it.
    pub leave: bool,
    /// Apply this rule (switch the language, maybe lock).
    pub enter: Option<GameRule>,
}

pub fn rule_step(prev: Option<&GameRule>, next: Option<&GameRule>) -> RuleStep {
    if prev == next {
        return RuleStep {
            leave: false,
            enter: None,
        };
    }
    RuleStep {
        leave: prev.is_some(),
        enter: next.cloned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(exe: &str, lang: &str, lock: bool) -> GameRule {
        GameRule {
            exe: exe.into(),
            lang: lang.into(),
            lock,
        }
    }

    #[test]
    fn target_prefers_installed_language() {
        let installed = vec![
            (0x0409_0409, "EN".to_string()),
            (0x0422_0422, "UK".to_string()),
        ];
        assert_eq!(pick_target("EN", &installed, 0x0422_0422), 0x0409_0409);
        assert_eq!(pick_target("uk", &installed, 0x0409_0409), 0x0422_0422);
        assert_eq!(pick_target("", &installed, 0x0422_0422), 0x0422_0422);
        assert_eq!(
            pick_target("DE", &installed, 0x0422_0422),
            0x0422_0422,
            "not installed"
        );
    }

    #[test]
    fn rules_match_exe_names_loosely() {
        let rules = vec![rule("Game.exe", "EN", true), rule("other", "", false)];
        assert_eq!(match_rule(&rules, "game.exe").unwrap().lang, "EN");
        assert_eq!(match_rule(&rules, "GAME.EXE").unwrap().lang, "EN");
        assert!(match_rule(&rules, "other.exe").is_some());
        assert!(match_rule(&rules, "chrome.exe").is_none());
        assert!(match_rule(&rules, "").is_none());
        let by_path = vec![rule(r"C:\Games\Game.exe", "EN", true)];
        assert!(match_rule(&by_path, "game.exe").is_some());
    }

    #[test]
    fn rules_act_on_enter_and_leave_only() {
        let game = rule("game.exe", "EN", true);
        let other = rule("other.exe", "UK", false);
        let stay = rule_step(Some(&game), Some(&game));
        assert_eq!(
            stay,
            RuleStep {
                leave: false,
                enter: None
            }
        );
        let enter = rule_step(None, Some(&game));
        assert!(!enter.leave && enter.enter == Some(game.clone()));
        let leave = rule_step(Some(&game), None);
        assert!(leave.leave && leave.enter.is_none());
        let switch = rule_step(Some(&game), Some(&other));
        assert!(switch.leave && switch.enter == Some(other));
        assert_eq!(
            rule_step(None, None),
            RuleStep {
                leave: false,
                enter: None
            }
        );
    }

    const WIDGET: isize = 100;
    const SETTINGS: isize = 200;
    const GAME: isize = 300;
    const BROWSER: isize = 400;

    #[test]
    fn prefers_tracked_external_window() {
        assert_eq!(pick_external(GAME, BROWSER, &[WIDGET, SETTINGS], 0), GAME);
    }

    #[test]
    fn own_windows_never_become_the_target() {
        let own = [WIDGET, SETTINGS];
        // Tracked is ours -> fall back to raw.
        assert_eq!(pick_external(WIDGET, GAME, &own, 0), GAME);
        // Both ours -> keep the previous external window.
        assert_eq!(pick_external(WIDGET, SETTINGS, &own, GAME), GAME);
        // Nothing known -> stays 0.
        assert_eq!(pick_external(0, WIDGET, &own, 0), 0);
    }

    #[test]
    fn track_external_remembers_last_good_window() {
        let mut l = Lock {
            own_hwnds: vec![WIDGET],
            ..Lock::default()
        };
        assert_eq!(l.track_external(GAME, 0), GAME);
        assert_eq!(l.track_external(WIDGET, WIDGET), GAME);
    }

    #[test]
    fn enforce_only_on_language_mismatch() {
        let en = 0x0409_0409;
        let uk = 0x0422_0422;
        let en_other_variant = 0xF002_0409;
        assert!(needs_enforce(uk, en));
        assert!(!needs_enforce(en, en));
        assert!(!needs_enforce(en_other_variant, en), "same language id");
        assert!(!needs_enforce(0, en), "unknown current layout");
        assert!(!needs_enforce(uk, 0), "no target captured");
    }

    #[test]
    fn display_is_stable_while_locked() {
        assert_eq!(display_hkl(true, 0x0409, 0x0422), 0x0409);
        assert_eq!(display_hkl(false, 0x0409, 0x0422), 0x0422);
    }

    #[test]
    fn hard_block_needs_lock_and_opt_in() {
        let mut l = Lock {
            block_hotkeys: true,
            ..Lock::default()
        };
        assert!(!l.hard_block());
        l.layout_locked = true;
        assert!(l.hard_block());
        l.block_hotkeys = false;
        assert!(!l.hard_block());
    }
}
