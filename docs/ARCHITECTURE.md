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

Who owns which keys: the backend writes `pos_x`/`pos_y` (see "Widget position" below),
the widget sends `pos_locked`. The backend owns
`layout_locked`. The settings panel sends everything else. Because only changed keys travel,
a stale copy in one window can no longer overwrite another window's fields.

Files: `%APPDATA%\com.mykolamoskal.windowslanguagewidget\settings.json` (missing fields
get their defaults, unknown fields are ignored, garbage falls back to defaults) and
`hotkey_backup.json`, which exists only while the hard block is on or after a crash. The UI language
is stored separately in the settings WebView's `localStorage` (`ui_lang`).

## Widget position (`placement.rs` + the widget's subclass proc)

The saved position is in logical pixels. All decisions are pure functions in
`placement.rs`, tested against the owner's real 3-monitor layout.

| When | What happens |
|---|---|
| Startup | `place_widget(keep_current=false)`: the saved position if it is on an existing monitor, else the center-top of the primary monitor. The saved value is **not** overwritten, so the widget can return later. |
| `WM_EXITSIZEMOVE` (the user finished a drag) | `save_widget_position`: saved only if the window is not minimized and its center is on a monitor. **This is the only place the position is saved.** |
| `WM_DISPLAYCHANGE` | After 500 ms, `place_widget(keep_current=true)`: back to the saved spot if that monitor exists again, else stay put if visible, else go to the primary monitor. |
| `WM_SIZE` + `SIZE_MINIMIZED` | `ShowWindowAsync(SW_SHOWNOACTIVATE)`: the widget never stays minimized. |

Why: before, every move event was saved from JS, including system moves. A minimized window
sits at -32000,-32000, so the app saved -25600,-25600 (at 125%) and restored it on every start,
leaving the widget permanently off-screen. Repro without a reboot: put
`"pos_x": -25600, "pos_y": -25600` into settings.json and start the app, or minimize the
widget with `ShowWindow(SW_MINIMIZE)` on an old build and restart.

The subclass proc runs on the UI thread, and Tauri window calls block until the UI thread
handles them, so the proc hands the work to a short-lived thread.

## Per-app rules, lock language, hotkey, fullscreen, tray

- **Lock target.** Locking picks `lock::pick_target(lock_lang, installed layouts, current)`: the
  first installed layout (`GetKeyboardLayoutList`) with that language code, or the current layout.
- **Per-app rules.** The enforcement loop reads the exe name of the tracked external window
  (`QueryFullProcessImageNameW`, with `PROCESS_QUERY_LIMITED_INFORMATION`, which also works for
  elevated games) only when that window changes. `lock::rule_step` turns "rule before / rule now"
  into *leave* (release a lock that a rule set: `Lock::auto_locked`) and *enter* (switch the
  language, maybe lock). Rules act only on these edges, so a manual unlock inside a game holds.
  A rule's lock is never written to `layout_locked`. Our own windows are skipped by
  `last_external_hwnd`, so clicking the widget is not "leaving the game".
- **Hotkey.** `tauri-plugin-global-shortcut` = `RegisterHotKey`, not a hook: Windows delivers the
  combination only to us while it is registered. Re-registered when `lock_hotkey` changes; failure
  is logged and sent to the settings panel as `hotkey-error`.
- **Hide in fullscreen.** Each tick, if `hide_fullscreen`, the widget is hidden with
  `ShowWindowAsync(SW_HIDE)` while the external window covers its whole monitor
  (`placement::covers_monitor`; desktop and taskbar classes excluded) and shown with
  `SW_SHOWNOACTIVATE` otherwise (never steals focus).
- **Tray.** When the shown (layout, locked) pair changes, the loop redraws the tray icon from
  `tray_icon::render` (5x7 bitmap font, 32x32 RGBA) and updates the tooltip and "Lock layout".
- **Settings mirror.** The loop reads `lock_lang`, `rules`, `hide_fullscreen`, `block_hotkeys` from
  `Lock` (`Lock::mirror`, called on every settings change), never from the settings mutex.
- **Log.** `applog!` writes to `app.log` in the config dir (rotated to `app.log.1` at 1 MB):
  start, placement, drags, display changes, lock changes and their source, rules, hotkey, updates.

## Updates (`tauri-plugin-updater`, driven from `settings.js`)

The settings page loads at startup and lives for the whole session (the window only hides),
so it runs the update logic: check on start and every 6 hours. If there is an update and
`auto_update` is on, it calls `installWhenIdle` (it waits while `get_status().locked`, and
retries every minute), then `download`, `set_updating(true)` and `install`. The NSIS installer runs in
passive mode and restarts the app. If `auto_update` is off, or on a manual check, the
panel at the top of the settings shows the notes and an "Install now" button.

On the next start, `Settings::note_running_version` sees `last_version` change and fills
`AppState.whats_new`. The settings page takes it, fetches that release's body from the GitHub API,
and shows "Updated to vX" (once). Notes are rendered by `parseNotes` (utils.js) as plain text.

Signing: the CI signs installers with `TAURI_SIGNING_PRIVATE_KEY`, and the app verifies them
with `plugins.updater.pubkey`. Releases without `latest.json` fall back to a link from the
GitHub API. See `docs/RELEASE.md`.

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
| `set_updating(updating)` | settings | before installing an update: save settings, release the hard block (the updater exits with `process::exit`, so `RunEvent::Exit` never runs); `false` undoes this if the install failed |
| `list_layouts` / `current_app_exe` / `open_log_folder` | settings | installed language codes; exe of the last external app; opens the config folder |
| `take_whats_new` | settings | the version to show "Updated to" for, once after an update |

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
