# CLAUDE.md

Guidance for AI coding agents (Claude Code and others) working in this repository.

## What this is

**WindowsLanguageWidget**: a small always-on-top Windows 11 desktop widget that shows the
keyboard layout of the *active window* and can **lock** it. It exists because some games
draw key-binding hints according to the system input language (e.g. Cyrillic) and use
`Alt+Shift` as a game action, which Windows also treats as "switch input language".

Stack: **Tauri 2** (Rust backend + WebView2 frontend). The frontend is plain HTML/CSS/JS:
no bundler and no framework. Windows-only (Win32 via the `windows` crate).

## Commands

```powershell
npm install            # Tauri CLI only (no frontend deps)
npm run dev            # run the app (debug, console visible)
npm test               # all tests: JS (node:test) + Rust (cargo test)
npm run test:js        # node --test "tests/*.test.js"
npm run test:rust      # cargo test --manifest-path src-tauri/Cargo.toml
cargo fmt --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run build          # NSIS installer in src-tauri/target/release/bundle/nsis
```

Before you report a change as done, all of these must pass: `npm test`, `cargo fmt --check`
and `cargo clippy ... -D warnings`. CI (`.github/workflows/test.yml`) runs them on every push
and pull request. For releases, see "Release" below.

## Map

| Path | Role |
|---|---|
| `src-tauri/src/main.rs` | App wiring: `AppState`, Tauri commands, tray, window setup, **enforcement thread** |
| `src-tauri/src/settings.rs` | `Settings` struct, load/save, `apply_patch`, `reset_preserving_state` (pure, tested) |
| `src-tauri/src/placement.rs` | Pure geometry: is a position on a monitor, where to put the widget, what to save (tested) |
| `src-tauri/src/lock.rs` | `Lock` runtime state + pure decisions: `pick_external`, `needs_enforce`, `display_hkl`, `pick_target`, per-app rules `match_rule`/`rule_step` (tested) |
| `src-tauri/src/keyboard.rs` | Win32 layout access: read the foreground window's HKL, request a switch, HKL to "EN"/"UK" |
| `src-tauri/src/hook.rs` | Low-level keyboard hook (breaks Alt+Shift/Ctrl+Shift) + foreground WinEvent hook |
| `src-tauri/src/applog.rs` | Diagnostics log (`app.log`, rotated at 1 MB); `applog!` macro |
| `src-tauri/src/tray_icon.rs` | Pure pixel code: tray icon with the layout letters and lock state (tested) |
| `src-tauri/src/toggle.rs` | Registry hard block (`HKCU\Keyboard Layout\Toggle`), backup file + `RunOnce` crash recovery |
| `src/index.html` + `widget.js` | The widget pill (themes are CSS in `index.html`) |
| `src/settings.html` + `settings.js` | Settings panel |
| `src/utils.js` | Pure JS helpers shared by both windows and the Node tests |
| `src/i18n.js` | `I18N` dictionaries (`en`, `uk`) + `applyI18n` |
| `tests/*.test.js` | JS unit + cross-file consistency tests |
| `scripts/changelog-section.js` | Prints one version's CHANGELOG section (release body and in-app update notes) |
| `openspec/` | Specs (source of truth for behavior) and change proposals; see `docs/SDD.md` |
| `docs/ARCHITECTURE.md` | How it works, in depth. Read it before touching threads, hooks or the registry |

## Invariants: do not break these

1. **Settings have one owner.** The backend `AppState.settings` is the only authoritative
   copy. Windows change it only with `invoke("update_settings", { patch })`, sending **just the
   changed keys**, and they replace their local mirror from the `settings-changed` broadcast.
   Never send a whole settings object from the frontend: that caused windows to overwrite
   each other's position/pin/lock state with stale values.
2. **Never hold `AppState.lock` and `AppState.settings` at the same time.** Take one,
   release it, then take the other (deadlock avoidance).
3. **Our own windows are never "the target app".** The enforcement and lock target always use
   `Lock::last_external_hwnd`, which skips `own_hwnds`. The widget must not take focus:
   `WS_EX_NOACTIVATE` + `WM_MOUSEACTIVATE` subclass, and the loop gives focus back.
4. **The registry hard block must always be reversible.** Any path that sets
   `Toggle` to "3" must first write the backup file and the `RunOnce` entry. Unlock, exit and
   the next launch restore them. Keep `toggle::set_blocked` idempotent.
5. **Only user drags save the widget position** (`WM_EXITSIZEMOVE`, on-screen only), and
   every restore goes through `placement::place`. Never persist positions from move events:
   system moves (minimize at -32000, a monitor disappearing) made the widget permanently invisible.
6. **The hard block is opt-in** (`block_hotkeys` defaults to `false`), and `Win+Space` and the taskbar
   indicator must keep working while locked.
7. **The version is in three places:** `package.json`, `src-tauri/Cargo.toml` and
   `src-tauri/tauri.conf.json`. A test enforces that they match.
8. **Every `invoke("x")` in the frontend must be registered** in `generate_handler!` (tested),
   and every `data-i18n` key must exist in all `I18N` languages (tested).

## Safety rules for agents

- **Do not run tests or code that write to the real registry** (`HKCU\Keyboard Layout\Toggle`,
  `RunOnce`) or that call `toggle::set_blocked(true)`. Registry code is tested only through
  pure helpers (`runonce_command`, the backup format). If you must test it manually, tell the
  user first and confirm the values are restored afterwards.
- Do not launch the app while the user's installed copy is running (single-instance would
  hand off to it). The debug build uses the **same** config dir as the installed app:
  `%APPDATA%\com.mykolamoskal.windowslanguagewidget\` (`settings.json`, `hotkey_backup.json`).
  Back it up before a manual run, or restore it afterwards.
- Do not install a global keyboard hook, change the hook logic, or call `SetForegroundWindow` without
  explaining the user-visible effect.

## Conventions

- Rust: `cargo fmt`, clippy clean. Put **pure logic in testable functions** (see `lock.rs`,
  `settings.rs`, `hook::completes_toggle_pair`) and keep Win32 calls thin. Comments explain
  *why* (Win32 quirks, game behavior), not *what*.
- JS: classic scripts that share globals in load order (`utils.js`, then `i18n.js`, then the page script).
  Code that should be testable goes in `utils.js` (no DOM/Tauri) and is exported with
  `if (typeof module !== "undefined") module.exports = ...`.
- Use DOM APIs for remote or user data, not `innerHTML` (CSP is off and pages can invoke commands).
  Custom CSS is an intentional exception, injected as text into a `<style>`.
- User-facing strings: add them to **both** `I18N.en` and `I18N.uk`.
- New setting: add the field to `Settings` (with a default), to the UI, to `I18N`, and to
  `openspec/specs/settings/spec.md`.
- Line endings: the repo uses `core.autocrlf=true`, so the working copy is CRLF. Multi-line
  sed/perl replacements fail on CRLF. Use the Edit tool or normalize `\r\n` first.

## Workflow (spec-driven)

Behavior lives in `openspec/specs/*/spec.md`. For anything beyond a bug fix or a typo:
write a change proposal in `openspec/changes/<id>/` first, get the user's OK, then implement,
test and archive it. The full process and templates are in `docs/SDD.md` and `openspec/AGENTS.md`.
A bug fix that restores specified behavior needs no proposal, but it needs a regression test.

## Release

Follow `docs/RELEASE.md`. In short: move `[Unreleased]` in `CHANGELOG.md` to `[X.Y.Z]`, bump
the three version files, and push tag `vX.Y.Z`. `build.yml` tests, builds, signs and publishes,
and installed apps update themselves. **`CHANGELOG.md` is user-facing**: its version section
is shown inside the app as the update notes, so write entries for users, not developers.
Never commit the updater private key. Only the public key goes into `tauri.conf.json`.

## Communication

The owner is a PHP/Node.js developer who is new to Windows internals. Explain Win32
concepts in plain words, with web-stack analogies where they help. Reply in **Ukrainian**
unless asked otherwise. Code, comments, commits and docs stay in **English**.
