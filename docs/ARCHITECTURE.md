# Architecture

How WindowsLanguageWidget works, and why it is built this way. Behavior requirements live in
`openspec/specs/`; this document explains the mechanics behind them.

## Processes, windows, threads

One process, two WebView2 windows (declared in `src-tauri/tauri.conf.json`):

| Window | Label | Notes |
|---|---|---|
| Widget | `widget` | Frameless, transparent, always-on-top, no taskbar entry. Made **non-activating** (`WS_EX_NOACTIVATE` + `WM_MOUSEACTIVATE`, so clicks don't take focus). |
| Settings | `settings` | Created hidden at startup. Close hides it, so it can open again instantly. |

Both windows get `--disable-background-timer-throttling`/occlusion flags, so the widget keeps
updating while a game covers it.

Rust threads:

1. **Tauri main/UI thread**: handles commands, the tray and window events.
2. **Hook thread** (`hook::install`): owns a Win32 message loop that receives:
   - a `WH_KEYBOARD_LL` low-level keyboard hook, and
   - an `EVENT_SYSTEM_FOREGROUND` WinEvent hook (`WINEVENT_SKIPOWNPROCESS`), which stores the
     latest *external* foreground window in `hook::LAST_FOREGROUND`.
3. **Enforcement thread** (in `main.rs` `setup`): a loop every `lock::POLL_INTERVAL` (80 ms).

## Shared state

```
AppState (Arc, Tauri-managed)
├─ lock: Mutex<Lock>            runtime: layout_locked, target HKL, tracked window, own HWNDs
├─ settings: Mutex<Settings>    the ONLY authoritative copy of persisted settings
└─ autostart_item               tray check item, synced with the settings panel
hook::BLOCK_ACTIVE: AtomicBool  read by the keyboard hook (no locks in the hook callback)
hook::LAST_FOREGROUND: AtomicIsize
toggle::SAVED: Mutex<Option<Values>>  original registry values while the hard block is on
```

Lock order rule: never hold `lock` and `settings` together.

## The enforcement loop (every 80 ms)

1. If the widget became the foreground window (WebView2 can still take focus), call
   `SetForegroundWindow(last_external_hwnd)` so the game keeps the keyboard.
2. `current_external`: choose the window we care about (`lock::pick_external`: the tracked
   WinEvent foreground, then the raw `GetForegroundWindow()`, then the last known window,
   always skipping our own HWNDs) and read its layout (`GetKeyboardLayout(thread)`).
3. `sync_block_layers`: `BLOCK_ACTIVE = locked && block_hotkeys`. Call `toggle::set_blocked(...)`,
   which is idempotent.
4. If locked, the throttle (`ENFORCE_THROTTLE`, 100 ms) has passed, and
   `lock::needs_enforce(cur, target)` is true (the language id, the HKL low word, differs),
   post `WM_INPUTLANGCHANGEREQUEST` to the **focused control** of that window's thread
   (`GetGUIThreadInfo().hwndFocus`). This is the "snap-back".
5. Emit `layout` `{lang, locked}` to the widget, only when it changed. While locked, the
   *target* is shown (not the live value), so a snap-back does not flicker.

## Three levels of "lock"

| Level | Where | What it does | Default |
|---|---|---|---|
| Snap-back | enforcement loop | Puts the layout back after a switch. Games may still see the switch event and redraw their hints. | always while locked |
| Keyboard hook | `hook.rs` | When the second modifier of Alt+Shift / Ctrl+Shift goes down, injects a no-op key (`VK 0xE8`), so Windows' toggle detector never sees a clean pair. Real keys still reach the game. | only with hard block |
| Registry | `toggle.rs` | Sets `HKCU\Keyboard Layout\Toggle` `Language Hotkey`/`Layout Hotkey`/`Hotkey` = `"3"` (none) and applies it with `SPI_SETLANGTOGGLE`. The OS has no switch hotkey at all. | only with hard block |

`Win+Space` and the taskbar indicator are never blocked. They are deliberate user actions.

### Registry safety net (`toggle.rs`)

When the block turns on: read the original values (`None` = the value did not exist), write
them to `hotkey_backup.json`, register a `RunOnce` command that restores them, then write `"3"`.
When it turns off (unlock or app exit): write the originals back (delete the ones that were `None`),
remove the backup and `RunOnce`. On startup, a leftover backup file means the last run crashed,
so the values are restored before anything else.
The `RunOnce` command must stay under 260 characters (a test checks this).

## Settings flow

```
settings.js / widget.js                       backend (main.rs + settings.rs)
───────────────────────                       ───────────────────────────────
invoke("get_settings") ─────────────────────▶ clone of AppState.settings
invoke("update_settings",{patch:{opacity:40}}) ▶ Settings::apply_patch (only given keys)
◀──────────── emit("settings-changed", full) ─ → broadcast to ALL windows (immediately)
                                               → save settings.json (debounced 300 ms,
                                                 flushed on exit)
invoke("toggle_lock") ──────────────────────▶ flips Lock, persists layout_locked, broadcasts
invoke("reset_settings") ───────────────────▶ reset_preserving_state (keeps pos + locks)
```

Who owns which keys: the widget sends `pos_x`, `pos_y` and `pos_locked`. The backend owns
`layout_locked`. The settings panel sends everything else. Because only changed keys travel,
a stale copy in one window can no longer overwrite another window's fields.

Files: `%APPDATA%\com.mykolamoskal.windowslanguagewidget\settings.json` (missing fields
get their defaults, unknown fields are ignored, garbage falls back to defaults) and
`hotkey_backup.json`, which exists only while the hard block is on or after a crash. The UI language
is stored separately in the settings WebView's `localStorage` (`ui_lang`).

## Tauri commands

| Command | Called by | Effect |
|---|---|---|
| `get_settings` | both | current settings |
| `update_settings(patch)` | both | merge, save, broadcast `settings-changed`, return the merged settings |
| `reset_settings` | settings | defaults, keeping position and lock states; broadcast |
| `get_status` | widget | `{lang, locked}` |
| `toggle_lock` | widget | flip the lock, capture the target, sync the block layers, persist |
| `get_autostart` / `set_autostart(enabled)` | settings | autostart plugin + tray check item |
| `set_always_on_top(value)` | settings | widget window flag |
| `resize_widget(width,height)` | widget | fit the window to the pill |
| `open_settings` / `quit_app` | both | |

Events: `layout` (backend to widget), `settings-changed` (backend to all), `autostart-changed`
(tray to settings).

## Known limitations

- **Exclusive fullscreen** games: the widget is not visible, and the snap-back may not apply.
- Games running as administrator: Windows' UIPI stops a normal-rights process from sending
  window messages to (or hooking keyboard input of) a higher-rights process. The snap-back
  (`WM_INPUTLANGCHANGEREQUEST`) and the keyboard-hook layer therefore do nothing in such a
  game. The registry layer still works, because it changes a per-user setting rather than
  talking to the game. Running the widget itself as administrator would fix it, at the cost
  of a UAC prompt on every start; this is not done.
- CSP is disabled (`csp: null`) to allow custom CSS and the GitHub update check.
- External links must go through the opener plugin (`window.__TAURI__.opener.openUrl`),
  scoped to `https://github.com/*` in `capabilities/default.json`. A plain
  `target="_blank"` would open a bare WebView2 popup inside the app.
