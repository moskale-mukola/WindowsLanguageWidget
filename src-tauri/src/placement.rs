//! Where to put the widget window: pure geometry, unit-tested.
//!
//! The saved position (`Settings::pos_x/pos_y`) is in *logical* pixels of the
//! monitor the widget was on. Windows itself works in *physical* pixels. On
//! startup and whenever the monitor layout changes we must make sure the
//! widget ends up on a monitor that actually exists right now. Otherwise the
//! app runs (tray, settings) but the widget is invisible, and since the bad
//! position was persisted, it stays invisible after every restart.
//!
//! Known ways a window gets off-screen: Windows minimizes it (moves it to
//! -32000,-32000), or the monitor it was on is missing (asleep, unplugged, not
//! initialized yet at logon).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Monitor {
    /// Physical bounds.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
    pub primary: bool,
}

impl Monitor {
    fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// The monitor that contains the center of a window at physical `pos` with
/// physical `size`, if any.
pub fn monitor_at(pos: (i32, i32), size: (i32, i32), mons: &[Monitor]) -> Option<&Monitor> {
    let (cx, cy) = (pos.0 + size.0 / 2, pos.1 + size.1 / 2);
    mons.iter().find(|m| m.contains(cx, cy))
}

/// Saved logical position to a physical one, but only if that places the
/// window's center on an existing monitor. Each monitor converts with its own
/// scale. With mixed scales a logical point can match more than one monitor;
/// the first match wins (the same ambiguity Tauri's LogicalPosition has).
pub fn to_physical(logical: (i32, i32), size: (i32, i32), mons: &[Monitor]) -> Option<(i32, i32)> {
    mons.iter().find_map(|m| {
        let p = (
            (logical.0 as f64 * m.scale).round() as i32,
            (logical.1 as f64 * m.scale).round() as i32,
        );
        let (cx, cy) = (p.0 + size.0 / 2, p.1 + size.1 / 2);
        m.contains(cx, cy).then_some(p)
    })
}

/// Physical window position to the logical one we persist. `None` when the
/// window is not on any monitor (minimized, or moved off-screen by the
/// system): such positions must never be saved.
pub fn to_logical(pos: (i32, i32), size: (i32, i32), mons: &[Monitor]) -> Option<(i32, i32)> {
    monitor_at(pos, size, mons).map(|m| {
        (
            (pos.0 as f64 / m.scale).round() as i32,
            (pos.1 as f64 / m.scale).round() as i32,
        )
    })
}

/// A safe spot on the primary monitor (or the first one): horizontally
/// centered, a quarter of the way down.
pub fn fallback(size: (i32, i32), mons: &[Monitor]) -> (i32, i32) {
    match mons.iter().find(|m| m.primary).or_else(|| mons.first()) {
        Some(m) => (m.x + (m.w - size.0) / 2, m.y + m.h / 4),
        None => (100, 100),
    }
}

/// Where the widget should be (physical), given the saved logical position,
/// where it is now, and the monitors that exist now:
/// 1. the saved position, if it is on a monitor (also brings the widget back
///    when its monitor reappears);
/// 2. else stay where it is, if that is on a monitor;
/// 3. else the fallback on the primary monitor.
pub fn place(
    saved_logical: (i32, i32),
    current: (i32, i32),
    size: (i32, i32),
    mons: &[Monitor],
) -> (i32, i32) {
    to_physical(saved_logical, size, mons)
        .or_else(|| monitor_at(current, size, mons).map(|_| current))
        .unwrap_or_else(|| fallback(size, mons))
}

/// Does a window rectangle (left, top, right, bottom) cover a whole monitor
/// rectangle? Fullscreen games do, maximized windows don't (the taskbar).
pub fn covers_monitor(win: (i32, i32, i32, i32), mon: (i32, i32, i32, i32)) -> bool {
    mon.2 > mon.0
        && mon.3 > mon.1
        && win.0 <= mon.0
        && win.1 <= mon.1
        && win.2 >= mon.2
        && win.3 >= mon.3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_means_the_whole_monitor() {
        let mon = (0, 0, 2560, 1440);
        assert!(covers_monitor((0, 0, 2560, 1440), mon));
        assert!(
            covers_monitor((-8, -8, 2568, 1448), mon),
            "borders past the edges"
        );
        assert!(
            !covers_monitor((0, 0, 2560, 1392), mon),
            "maximized above the taskbar"
        );
        assert!(!covers_monitor((0, 0, 0, 0), (0, 0, 0, 0)), "empty monitor");
    }

    // The owner's real layout: 3 monitors at 125%, the left one portrait at
    // negative x.
    fn three() -> Vec<Monitor> {
        vec![
            Monitor {
                x: -1440,
                y: 0,
                w: 1440,
                h: 2560,
                scale: 1.25,
                primary: false,
            },
            Monitor {
                x: 0,
                y: 0,
                w: 2560,
                h: 1440,
                scale: 1.25,
                primary: true,
            },
            Monitor {
                x: 2560,
                y: 0,
                w: 2560,
                h: 1440,
                scale: 1.25,
                primary: false,
            },
        ]
    }
    const SIZE: (i32, i32) = (185, 71);

    #[test]
    fn saved_position_on_any_monitor_is_kept() {
        let m = three();
        assert_eq!(to_physical((1000, 400), SIZE, &m), Some((1250, 500)));
        assert_eq!(to_physical((2500, 400), SIZE, &m), Some((3125, 500)));
        assert_eq!(to_physical((-800, 600), SIZE, &m), Some((-1000, 750)));
    }

    #[test]
    fn minimized_window_position_is_never_saved() {
        // Windows parks minimized windows at -32000,-32000. Saving that (as
        // -25600 logical) made the widget invisible on every later start.
        assert_eq!(to_logical((-32000, -32000), SIZE, &three()), None);
    }

    #[test]
    fn off_screen_saved_position_falls_back_to_primary() {
        let m = three();
        let p = place((-25600, -25600), (-32000, -32000), SIZE, &m);
        assert!(monitor_at(p, SIZE, &m).unwrap().primary);
        // A monitor that's missing right now (e.g. not awake yet at logon).
        let only_primary = vec![m[1]];
        let p = place((2500, 400), (3125, 500), SIZE, &only_primary);
        assert_eq!(p, fallback(SIZE, &only_primary));
    }

    #[test]
    fn widget_returns_when_its_monitor_comes_back() {
        let m = three();
        let now_on_primary = fallback(SIZE, &m);
        assert_eq!(place((2500, 400), now_on_primary, SIZE, &m), (3125, 500));
    }

    #[test]
    fn stays_put_if_current_is_visible_but_saved_is_not() {
        let m = three();
        assert_eq!(place((9000, 9000), (1250, 500), SIZE, &m), (1250, 500));
    }

    #[test]
    fn logical_roundtrip_uses_the_monitor_scale() {
        let m = vec![Monitor {
            x: 0,
            y: 0,
            w: 3840,
            h: 2160,
            scale: 2.0,
            primary: true,
        }];
        let phys = (3000, 400);
        let logical = to_logical(phys, SIZE, &m).unwrap();
        assert_eq!(logical, (1500, 200));
        assert_eq!(to_physical(logical, SIZE, &m), Some(phys));
    }

    #[test]
    fn no_monitors_still_gives_a_position() {
        assert_eq!(fallback(SIZE, &[]), (100, 100));
    }
}
