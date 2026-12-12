# Changelog

All notable changes to this project are documented here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [Unreleased]

### Fixed

- **The widget could stay invisible on every start** (the process, tray and settings kept
  working) until its settings were deleted. Every move event was saved as the position,
  including system moves: a minimized window sits at -32000,-32000, and windows get moved
  when a monitor is missing at logon. On start, that position was restored without any
  check. Now the position is saved only when the user finishes dragging, and only if it is
  on a monitor. On start the saved position is used only if it is on an existing monitor
  (otherwise the widget goes to the primary monitor, and the saved spot is kept). After a
  display change the widget returns to its spot once that monitor is back, and a minimized
  widget restores itself. Existing broken settings files recover automatically.
- Settings panel and widget no longer overwrite each other's settings. Before, changing
  anything in Settings could reset the widget's saved position, pin state and lock state
  to stale values (and unpin the widget immediately). The backend now holds the only copy
  of the settings, and windows send just the fields they change.
- Hard block now works on profiles where `HKCU\Keyboard Layout\Toggle` does not exist yet
  (the key is created instead of the block silently doing nothing).
- The crash-recovery `RunOnce` command is shorter, well under the 260-character limit
  Windows applies to it.
- The update-available link is built without `innerHTML`, only points to github.com, and
  opens in the default browser (before, WebView2 opened it in its own bare popup window).
- `settings.json` is written once changes settle (300 ms) instead of on every slider tick;
  pending changes are flushed on exit.
- `package.json` version synced with the app version.

### Added

- **Automatic updates.** The app checks for a new version on start and every 6 hours, shows
  what changed, and installs it: automatically (setting "Install updates automatically", on by
  default, waits while the layout is locked) or with "Install now". After an update, the
  settings open once with "Updated to vX.Y.Z" and the release notes. Updates are signed and
  verified. Versions up to 1.2.0 can't update themselves: install this one by hand once.
- Unit tests (Rust: settings, lock decisions, hotkey-pair detection, RunOnce command,
  layout names; JS: helpers, i18n/theme/version/command consistency) and a `Test` CI
  workflow (`npm test`). The release workflow runs the tests before building.
- `CLAUDE.md`, `docs/ARCHITECTURE.md`, `docs/SDD.md` and OpenSpec specs in `openspec/`.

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
