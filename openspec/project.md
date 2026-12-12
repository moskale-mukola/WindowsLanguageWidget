# Project Context

## Purpose

WindowsLanguageWidget is a Windows 11 desktop widget that shows the keyboard layout of the
active window and can lock it. It prevents accidental input-language switches (`Alt+Shift`,
`Ctrl+Shift`) while gaming. Some games redraw their key-binding hints when the system input
language changes, and they often use `Alt+Shift` themselves.

## Tech Stack

- Tauri 2 (Rust 2021 backend, WebView2 frontend), Windows only
- `windows` crate 0.58 (Win32: keyboard layouts, hooks, focus), `winreg` (registry)
- Plugins: `tauri-plugin-autostart`, `tauri-plugin-single-instance`
- Frontend: plain HTML/CSS/JS classic scripts, no bundler, no framework
- Tests: `cargo test` (Rust unit tests), `node --test` (JS, no dependencies)
- CI: GitHub Actions on `windows-latest` (`test.yml`, and `build.yml` for tagged releases)

## Project Conventions

### Code Style

- Rust: `cargo fmt`, `clippy -D warnings`. Put pure logic in small testable functions, and keep Win32 calls thin.
- JS: no globals beyond the shared helper scripts. Testable code goes in `src/utils.js`.
- Code comments explain the *why* (Win32 or game quirks).
- Code, comments, commits and docs are in English. The UI is in English and Ukrainian (`src/i18n.js`).

### Architecture Patterns

- The backend owns state. Windows send partial patches and listen for broadcasts.
- A background enforcement loop (80 ms) plus OS hooks. No work inside hook callbacks beyond atomics.
- Every system change (the registry) is reversible and has crash recovery.

See `docs/ARCHITECTURE.md`.

### Testing Strategy

- Unit-test pure decision logic (lock decisions, settings merge, hotkey-pair detection,
  RunOnce command) and cross-file consistency (i18n keys, theme names, versions, commands).
- Never write to the real registry in automated tests.
- Hooks, focus and WebView behavior are checked manually (see the checklist in `docs/SDD.md`).

### Git Workflow

- `master` is the main branch. Release by pushing a `v*` tag.
- Commit messages: an imperative subject, then a body with bullet points explaining the why.

## Domain Context

- **HKL**: a Windows keyboard layout handle. The low 16 bits are the language id (LCID), for example `0x0409`
  for en-US and `0x0422` for uk-UA. The high bits identify the layout variant.
- **Foreground window**: the window that receives keyboard input. Layouts are per thread, so
  "the current layout" means the layout of the foreground window's thread.
- `WM_INPUTLANGCHANGEREQUEST`: the message that asks a window to switch layout.
- `HKCU\Keyboard Layout\Toggle`: the per-user language-switch hotkey setting.

## Important Constraints

- Must never leave the user's system hotkeys disabled (backup + `RunOnce` + restore on start).
- Must never take keyboard focus from the game.
- Must stay lightweight (it runs all the time during gaming).

## External Dependencies

- GitHub Releases API: an optional update check from the settings panel.
