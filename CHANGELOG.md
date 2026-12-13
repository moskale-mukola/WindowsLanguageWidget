# Changelog

All notable changes to this project are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [Unreleased]

## [1.4.0] - 2026-12-13

### Added

- **Per-app rules.** In Settings → Apps, add a game (or click "Add current app" right after
  using it) and choose its language. When the game becomes active, the widget switches it to that
  language and, if "Lock" is checked, locks it. When you leave the game, that lock is released.
  If you unlock by hand inside the game, it stays unlocked until you leave and come back.
- **Lock to a chosen language.** Settings → Lock → "Lock to": lock always to EN (for example)
  instead of the language that happens to be active.
- **Lock hotkey.** Ctrl+Alt+L toggles the lock from anywhere, also inside games. You can change it
  or turn it off in Settings.
- **Tray icon shows the layout.** It shows EN/UK, turns amber with a bar while locked, and the
  tray menu has "Lock layout".
- **Hide in fullscreen apps** (off by default): the widget hides while a fullscreen game is active.
- **Diagnostics log.** The widget keeps a small log of what it did (`app.log`). Settings →
  "Open log folder". Attach it when reporting a problem. It contains no keystrokes or window titles.

## [1.3.0] - 2026-12-13

### Added

- **Automatic updates.** The widget checks for new versions on start and every 6 hours,
  shows what changed, and installs them. This happens automatically (Settings → "Install updates
  automatically", on by default) or when you click "Install now". It never updates while the
  layout is locked. After an update, Settings opens once with the list of changes.
  Updates are signed and verified.
- Note: version 1.2.0 and older can't update themselves. Install 1.3.0 by hand once.

### Fixed

- The widget no longer disappears after a restart, for example after moving it to another
  monitor and rebooting. Before, it kept running (tray and settings worked) but stayed
  invisible until its settings were deleted. If this happened to you, it fixes itself.
  If a monitor is missing at startup, the widget shows on the main monitor and moves back
  when that monitor returns.
- Changing anything in Settings no longer resets the widget's position, pin or lock.
- "Hard-block layout switch" now also works on Windows profiles that never changed the
  language hotkey.
- The update link opens in your browser instead of a window inside the app.
- Dragging sliders no longer writes the settings file on every step.

### For developers

- Unit tests and a CI workflow, `CLAUDE.md`, architecture docs, and OpenSpec specs.
  Release notes are taken from this file.

## [1.2.0] - 2026-07-14

### Fixed

- The widget updates live: WebView2 occlusion/background throttling is disabled.
- The active window is tracked with an `EVENT_SYSTEM_FOREGROUND` hook, and focus is handed
  back to the game if the widget takes it, so keystrokes stay with the game.
- The tray and settings "Autostart" toggles stay in sync both ways.

### Changed

- The two experimental blocking options are merged into one "hard block" toggle.
- The widget can be dragged by the language label. Only one instance can run.
- The settings window is resizable, without maximize/fullscreen.

### Added

- "Check for updates" (GitHub Releases) and "Exit app" buttons in Settings.

## [1.1.0] - 2026-07-09

### Added

- Ukrainian / English settings UI.
- Experimental hard block: disables the system language hotkey while locked (keyboard hook
  + registry), with a crash-recovery backup and a `RunOnce` restore entry.
- Five built-in themes and a custom CSS field.
- Reset-to-defaults button and an autostart toggle in Settings.

### Changed

- Renamed to WindowsLanguageWidget; new icons.
- Removed click-to-switch on the language label.

### Fixed

- Lock enforcement tracks the real external window instead of trusting
  `GetForegroundWindow()`, which broke when the settings panel took focus.
- Enforcement is throttled so it can't loop with apps that react to the request.

## [1.0.0] - 2026-07-08

Initial release. Built with Tauri (Rust + WebView2).

### Added

- Keyboard layout widget for the active window (EN / UK / RU…).
- Click the language label to switch the active window's layout.
- Layout lock with snap-back if `Alt+Shift` changes it anyway.
- Position pin for the widget itself.
- Settings panel: size, opacity, corner radius, background color, always-on-top.
- Autostart via the tray-icon menu.
- Settings persisted across restarts.
