// Hide the console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[macro_use]
mod applog;
mod hook;
mod keyboard;
mod lock;
mod placement;
mod settings;
mod toggle;
mod tray_icon;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, State, WindowEvent, Wry};
use tauri_plugin_autostart::ManagerExt;

use lock::Lock;
use settings::Settings;

// Lock ordering: never hold `lock` and `settings` at the same time. Every
// code path takes one, releases it, then (if needed) takes the other.
struct AppState {
    // Runtime lock state, shared with the enforcement thread.
    lock: Mutex<Lock>,
    // The single in-memory copy of the persisted settings (source of truth).
    settings: Mutex<Settings>,
    // The tray's "Autostart" check item, so the settings panel and the tray
    // menu stay in sync when either one toggles autostart.
    autostart_item: Mutex<Option<CheckMenuItem<Wry>>>,
    // Debounced settings.json writer (see settings::spawn_debounced).
    save_tx: OnceLock<Sender<()>>,
    // Set at startup when this is the first run after an update; taken once
    // by the settings panel to show "What's new".
    whats_new: Mutex<Option<String>>,
    // Tray icon (redrawn with the layout and lock state) and its
    // "Lock layout" check item.
    tray: Mutex<Option<TrayIcon>>,
    lock_item: Mutex<Option<CheckMenuItem<Wry>>>,
}

/// True while an update is being installed: the updater ends the process
/// with std::process::exit (no RunEvent::Exit), so the hard block is
/// released up front and must not be re-engaged by the enforcement loop.
static UPDATING: AtomicBool = AtomicBool::new(false);

/// How long settings must stay unchanged before they are written to disk.
const SAVE_DEBOUNCE: Duration = Duration::from_millis(300);

fn config_file(app: &AppHandle, file: &str) -> std::path::PathBuf {
    settings::config_file(app.path().app_config_dir().ok(), file)
}

fn settings_path(app: &AppHandle) -> std::path::PathBuf {
    config_file(app, "settings.json")
}

/// Broadcast the given settings to every window right away (each one
/// replaces its local copy with the authoritative version) and schedule a
/// debounced write to disk.
fn commit_settings(app: &AppHandle, state: &AppState, s: &Settings) {
    let _ = app.emit("settings-changed", s);
    match state.save_tx.get() {
        Some(tx) => {
            let _ = tx.send(());
        }
        None => s.save(&settings_path(app)),
    }
}

/// Set once in setup, for code that runs outside Tauri's callbacks (the
/// widget's Win32 subclass procedure).
static APP: OnceLock<AppHandle> = OnceLock::new();

/// The monitors that exist right now, in physical pixels.
fn monitors(w: &tauri::WebviewWindow) -> Vec<placement::Monitor> {
    let primary = w.primary_monitor().ok().flatten().map(|m| *m.position());
    w.available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let (p, s) = (m.position(), m.size());
            placement::Monitor {
                x: p.x,
                y: p.y,
                w: s.width as i32,
                h: s.height as i32,
                scale: m.scale_factor(),
                primary: Some(*p) == primary,
            }
        })
        .collect()
}

/// Put the widget where it belongs with the monitors that exist now (see
/// placement::place). Runs at startup and after every display change, so the
/// widget is never stranded off-screen and returns to its saved spot once
/// that monitor is back. Never changes the saved position.
/// `keep_current`: false at startup, where the current position is just
/// wherever Windows first put the window and means nothing.
fn place_widget(app: &AppHandle, keep_current: bool) {
    let Some(w) = app.get_webview_window("widget") else {
        return;
    };
    let saved = {
        let state = app.state::<Arc<AppState>>();
        let s = state.settings.lock().unwrap();
        (s.pos_x, s.pos_y)
    };
    let mons = monitors(&w);
    if mons.is_empty() {
        return; // Display info unavailable: don't guess.
    }
    let size = w
        .outer_size()
        .map(|s| (s.width as i32, s.height as i32))
        .unwrap_or((300, 80));
    let current = w.outer_position().map(|p| (p.x, p.y)).ok();
    let considered = current
        .filter(|_| keep_current)
        .unwrap_or((i32::MIN / 2, i32::MIN / 2));
    let target = placement::place(saved, considered, size, &mons);
    applog!(
        "place widget: saved {saved:?}, current {current:?}, keep_current {keep_current}, {} monitor(s) -> {target:?}",
        mons.len()
    );
    if Some(target) != current {
        let _ = w.set_position(tauri::PhysicalPosition::new(target.0, target.1));
    }
}

/// Persist the widget's position after the user finished dragging it. Only
/// on-screen, non-minimized positions are saved: system moves (minimize to
/// -32000,-32000, a monitor disappearing) must never reach settings.json.
fn save_widget_position(app: &AppHandle) {
    let Some(w) = app.get_webview_window("widget") else {
        return;
    };
    if w.is_minimized().unwrap_or(true) {
        return;
    }
    let (Ok(p), Ok(s)) = (w.outer_position(), w.outer_size()) else {
        return;
    };
    let size = (s.width as i32, s.height as i32);
    let Some((x, y)) = placement::to_logical((p.x, p.y), size, &monitors(&w)) else {
        return;
    };
    let state = app.state::<Arc<AppState>>();
    let merged = {
        let mut cur = state.settings.lock().unwrap();
        if (cur.pos_x, cur.pos_y) == (x, y) {
            return;
        }
        cur.pos_x = x;
        cur.pos_y = y;
        cur.clone()
    };
    applog!("widget dragged: saved position {x},{y}");
    commit_settings(app, &state, &merged);
}

/// Write the current in-memory settings to disk now.
fn flush_settings(app: &AppHandle, state: &AppState) {
    let s = state.settings.lock().unwrap().clone();
    s.save(&settings_path(app));
}

/// Current external (non-own) foreground HWND + its keyboard layout.
/// Prefers the WinEvent-tracked foreground (updated system-wide, skips our
/// own process) so we always follow the real active window even when the
/// widget briefly grabs focus. Falls back to a fresh GetForegroundWindow(),
/// then to the last known external window.
fn current_external(s: &mut Lock) -> (isize, usize) {
    let hwnd = s.track_external(hook::last_foreground(), keyboard::foreground_hwnd_raw());
    (hwnd, keyboard::hwnd_hkl(hwnd))
}

/// Engage/release both hard-block layers (keyboard hook + registry) to
/// match the current lock state. Idempotent, cheap when nothing changes.
fn sync_block_layers(s: &Lock) {
    let hard_block = s.hard_block() && !UPDATING.load(Ordering::Relaxed);
    hook::BLOCK_ACTIVE.store(hard_block, Ordering::Relaxed);
    toggle::set_blocked(hard_block);
}

// ---------- Commands ----------
#[tauri::command]
fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings.lock().unwrap().clone()
}

/// Apply a partial update (only the changed keys), persist it, broadcast
/// `settings-changed` to all windows and return the merged settings.
#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    patch: serde_json::Value,
) -> Result<Settings, String> {
    let merged = {
        let mut cur = state.settings.lock().unwrap();
        let before = cur.lock_hotkey.clone();
        cur.apply_patch(&patch)?;
        (cur.clone(), before)
    };
    let (merged, old_hotkey) = merged;
    state.lock.lock().unwrap().mirror(&merged);
    if merged.lock_hotkey != old_hotkey {
        register_hotkey(&app, &merged.lock_hotkey);
    }
    commit_settings(&app, &state, &merged);
    Ok(merged)
}

/// Reset appearance/behavior to defaults, but keep the widget's current
/// position and lock state (see Settings::reset_preserving_state).
#[tauri::command]
fn reset_settings(app: AppHandle, state: State<'_, Arc<AppState>>) -> Settings {
    let merged = {
        let mut cur = state.settings.lock().unwrap();
        *cur = cur.reset_preserving_state();
        cur.clone()
    };
    state.lock.lock().unwrap().mirror(&merged);
    register_hotkey(&app, &merged.lock_hotkey);
    commit_settings(&app, &state, &merged);
    merged
}

/// Called by the settings panel right before installing a downloaded update
/// (`true`), and again with `false` if installing failed. Saves settings and
/// gives the user's language hotkeys back, since the updater exits the
/// process without running our normal exit path.
#[tauri::command]
fn set_updating(app: AppHandle, state: State<'_, Arc<AppState>>, updating: bool) {
    UPDATING.store(updating, Ordering::Relaxed);
    applog!("update: installing = {updating}");
    if updating {
        flush_settings(&app, &state);
    }
    sync_block_layers(&state.lock.lock().unwrap());
}

/// The version to show "What's new" for, once per update (then None).
#[tauri::command]
fn take_whats_new(state: State<'_, Arc<AppState>>) -> Option<String> {
    state.whats_new.lock().unwrap().take()
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, state: State<'_, Arc<AppState>>, enabled: bool) {
    let mgr = app.autolaunch();
    if enabled {
        let _ = mgr.enable();
    } else {
        let _ = mgr.disable();
    }
    // Keep the tray menu's check item in sync with the settings panel.
    if let Some(item) = state.autostart_item.lock().unwrap().as_ref() {
        let _ = item.set_checked(enabled);
    }
}

#[tauri::command]
fn get_status(state: State<'_, Arc<AppState>>) -> serde_json::Value {
    let mut s = state.lock.lock().unwrap();
    let hkl = if s.layout_locked {
        s.target
    } else {
        current_external(&mut s).1
    };
    json!({ "lang": keyboard::lang_of_hkl(hkl), "locked": s.layout_locked })
}

#[tauri::command]
fn toggle_lock(app: AppHandle) -> bool {
    toggle_lock_from(&app, "widget")
}

/// The user toggles the lock (widget button, tray item or hotkey). Locking
/// targets the lock language (lock::pick_target) and switches the window to
/// it right away. A user action always takes over from a per-app rule.
fn toggle_lock_from(app: &AppHandle, source: &str) -> bool {
    let state = app.state::<Arc<AppState>>();
    let locked = {
        let mut s = state.lock.lock().unwrap();
        s.layout_locked = !s.layout_locked;
        s.auto_locked = false;
        if s.layout_locked {
            let (hwnd, hkl) = current_external(&mut s);
            s.target = lock::pick_target(&s.lock_lang, &keyboard::installed_layouts(), hkl);
            if lock::needs_enforce(hkl, s.target) {
                keyboard::apply_hkl_to(hwnd, s.target);
            }
        }
        sync_block_layers(&s);
        s.layout_locked
    };
    applog!("lock {} by {source}", if locked { "on" } else { "off" });
    // Persist the lock state here (not from the widget) so it can't be
    // overwritten by another window's stale copy.
    let merged = {
        let mut cur = state.settings.lock().unwrap();
        cur.layout_locked = locked;
        cur.clone()
    };
    commit_settings(app, &state, &merged);
    locked
}

/// Apply a per-app rule edge (see lock::rule_step): release a rule's lock
/// when leaving its app; switch the language (and maybe lock) on entering.
/// A lock set by a rule is not saved as `layout_locked`.
fn apply_rule_step(st: &AppState, hwnd: isize, cur_hkl: usize, exe: &str, step: &lock::RuleStep) {
    let mut s = st.lock.lock().unwrap();
    if step.leave && s.auto_locked {
        s.layout_locked = false;
        s.auto_locked = false;
        applog!("rule: left the app, lock off");
    }
    if let Some(rule) = &step.enter {
        let lang = if rule.lang.is_empty() {
            s.lock_lang.clone()
        } else {
            rule.lang.clone()
        };
        let target = lock::pick_target(&lang, &keyboard::installed_layouts(), cur_hkl);
        if lock::needs_enforce(cur_hkl, target) {
            keyboard::apply_hkl_to(hwnd, target);
        }
        if rule.lock && !s.layout_locked && target != 0 {
            s.layout_locked = true;
            s.auto_locked = true;
            s.target = target;
        }
        applog!(
            "rule {exe}: language {} -> {}, lock {}",
            if lang.is_empty() { "current" } else { &lang },
            keyboard::lang_of_hkl(target),
            if s.auto_locked { "on" } else { "unchanged" }
        );
    }
    sync_block_layers(&s);
}

/// (Re)register the global lock hotkey; "" turns it off. RegisterHotKey,
/// not a keyboard hook: while registered, Windows delivers that combination
/// only to us. Failure (taken by another app, bad text) is logged and shown
/// in the settings panel.
fn register_hotkey(app: &AppHandle, combo: &str) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let combo = combo.trim();
    if combo.is_empty() {
        let _ = app.emit_to("settings", "hotkey-error", "");
        return;
    }
    let res = gs.on_shortcut(combo, |app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            toggle_lock_from(app, "hotkey");
        }
    });
    let err = res.err().map(|e| e.to_string()).unwrap_or_default();
    applog!(
        "hotkey {combo}: {}",
        if err.is_empty() { "registered" } else { &err }
    );
    let _ = app.emit_to("settings", "hotkey-error", err);
}

/// Language codes of the installed layouts, for the "Lock to" and per-app
/// language selects.
#[tauri::command]
fn list_layouts() -> Vec<String> {
    let mut codes: Vec<String> = Vec::new();
    for (_, code) in keyboard::installed_layouts() {
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

/// Executable name of the app the user was last in (not our windows), for
/// "Add current app".
#[tauri::command]
fn current_app_exe(state: State<'_, Arc<AppState>>) -> String {
    let hwnd = state.lock.lock().unwrap().last_external_hwnd;
    keyboard::process_exe_name(hwnd)
}

#[tauri::command]
fn open_log_folder() {
    if let Some(dir) = applog::dir() {
        let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
    }
}

/// Redraw the tray icon, tooltip and "Lock layout" check for a new state.
fn update_tray(state: &AppState, lang: &str, locked: bool) {
    if let Some(tray) = state.tray.lock().unwrap().as_ref() {
        let px = tray_icon::render(lang, locked);
        let img = tauri::image::Image::new_owned(px, tray_icon::SIZE, tray_icon::SIZE);
        let _ = tray.set_icon(Some(img));
        let tip = if locked {
            format!("{lang} · locked")
        } else {
            lang.to_string()
        };
        let _ = tray.set_tooltip(Some(format!("WindowsLanguageWidget: {tip}")));
    }
    if let Some(item) = state.lock_item.lock().unwrap().as_ref() {
        let _ = item.set_checked(locked);
    }
}

/// Show or hide the widget without activating it (hide-in-fullscreen).
#[cfg(windows)]
fn show_widget_native(hwnd: isize, show: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindowAsync, SW_HIDE, SW_SHOWNOACTIVATE};
    if hwnd != 0 {
        unsafe {
            let _ = ShowWindowAsync(
                HWND(hwnd as *mut _),
                if show { SW_SHOWNOACTIVATE } else { SW_HIDE },
            );
        }
    }
}

#[tauri::command]
fn set_always_on_top(app: AppHandle, value: bool) {
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.set_always_on_top(value);
    }
}

#[tauri::command]
fn resize_widget(app: AppHandle, width: f64, height: f64) {
    if let Some(w) = app.get_webview_window("widget") {
        let _ = w.set_size(LogicalSize::new(width, height));
    }
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_settings_window(&app);
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn show_settings_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

// Native "already running" notice, shown when a second instance is launched.
#[cfg(windows)]
fn notify_already_running() {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
    let text: Vec<u16> = "WindowsLanguageWidget is already running.\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "WindowsLanguageWidget\0".encode_utf16().collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(not(windows))]
fn notify_already_running() {}

// Subclass proc for the widget window:
// - WM_MOUSEACTIVATE: refuse activation on clicks. Combined with
//   WS_EX_NOACTIVATE this guarantees clicking anywhere on the widget
//   (including the WebView2 client area, which otherwise grabs focus) never
//   pulls the foreground away from the game.
// - WM_EXITSIZEMOVE: the user finished dragging -> persist the position.
//   This is the only place the position is saved.
// - WM_DISPLAYCHANGE: monitors were added/removed/changed -> re-place.
// - WM_SIZE/SIZE_MINIMIZED: something minimized the widget -> restore it.
// Tauri window calls block on the UI thread, which is the thread running
// this proc, so they go to a short-lived worker thread.
#[cfg(windows)]
unsafe extern "system" fn noactivate_subclass(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _uid: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::Shell::DefSubclassProc;
    use windows::Win32::UI::WindowsAndMessaging::{
        ShowWindowAsync, MA_NOACTIVATE, SIZE_MINIMIZED, SW_SHOWNOACTIVATE, WM_DISPLAYCHANGE,
        WM_EXITSIZEMOVE, WM_MOUSEACTIVATE, WM_SIZE,
    };
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_EXITSIZEMOVE => {
            if let Some(app) = APP.get().cloned() {
                std::thread::spawn(move || save_widget_position(&app));
            }
        }
        WM_DISPLAYCHANGE => {
            if let Some(app) = APP.get().cloned() {
                applog!("display change");
                std::thread::spawn(move || {
                    // Let the new monitor layout settle first.
                    std::thread::sleep(Duration::from_millis(500));
                    place_widget(&app, true);
                });
            }
        }
        WM_SIZE if wparam.0 == SIZE_MINIMIZED as usize => {
            let _ = ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

// Keep the widget from stealing focus when clicked (WS_EX_NOACTIVATE +
// WM_MOUSEACTIVATE subclass), so GetForegroundWindow keeps pointing at the
// game/app, not our widget.
#[cfg(windows)]
fn make_noactivate(app: &AppHandle) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::SetWindowSubclass;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE,
    };
    if let Some(w) = app.get_webview_window("widget") {
        if let Ok(h) = w.hwnd() {
            let hwnd = HWND(h.0 as *mut _);
            unsafe {
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE.0 as isize);
                let _ = SetWindowSubclass(hwnd, Some(noactivate_subclass), 1, 0);
            }
        }
    }
}

fn main() {
    // Capture the active window before any of our own windows exist, so we
    // know the real foreground app even if the widget grabs focus on its
    // first paint. The bounce/tracking below relies on this being seeded.
    let initial_fg = keyboard::foreground_hwnd_raw();
    if initial_fg != 0 {
        hook::LAST_FOREGROUND.store(initial_fg, Ordering::Relaxed);
    }

    let state = Arc::new(AppState {
        lock: Mutex::new(Lock::default()),
        settings: Mutex::new(Settings::default()),
        autostart_item: Mutex::new(None),
        save_tx: OnceLock::new(),
        whats_new: Mutex::new(None),
        tray: Mutex::new(None),
        lock_item: Mutex::new(None),
    });
    let exit_state = state.clone();

    tauri::Builder::default()
        // Single-instance guard MUST be the first plugin registered. When a
        // second copy is launched it hands off to the running one (which
        // surfaces the widget + a notice) and the new process exits.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("widget") {
                let _ = w.show();
                let _ = w.set_focus();
            }
            notify_already_running();
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        // Opens links in the user's default browser (the update link). Scoped
        // to https://github.com/* in capabilities/default.json.
        .plugin(tauri_plugin_opener::init())
        // Self-update from GitHub Releases (latest.json, signature-checked
        // with the public key in tauri.conf.json). Driven from settings.js.
        .plugin(tauri_plugin_updater::Builder::new().build())
        // Global lock hotkey (RegisterHotKey), see register_hotkey.
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            reset_settings,
            set_updating,
            take_whats_new,
            get_autostart,
            set_autostart,
            get_status,
            toggle_lock,
            list_layouts,
            current_app_exe,
            open_log_folder,
            set_always_on_top,
            resize_widget,
            open_settings,
            quit_app,
        ])
        .on_window_event(|window, event| {
            // Keep the settings window alive across closes so it can reopen.
            if window.label() == "settings" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();

            // Record our own window handles so the enforcement loop never
            // mistakes the widget or settings panel for "the target app".
            {
                let mut own = Vec::new();
                let mut widget_hwnd = 0isize;
                if let Some(w) = app.get_webview_window("widget") {
                    if let Ok(h) = w.hwnd() {
                        widget_hwnd = h.0 as isize;
                        own.push(widget_hwnd);
                    }
                }
                if let Some(w) = app.get_webview_window("settings") {
                    if let Ok(h) = w.hwnd() {
                        own.push(h.0 as isize);
                    }
                }
                let mut s = state.lock.lock().unwrap();
                s.own_hwnds = own;
                s.widget_hwnd = widget_hwnd;
            }

            applog::init(config_file(&handle, "app.log"));
            let current_version = handle.package_info().version.to_string();
            applog!("start v{current_version}");

            // Load persisted settings into memory, then restore lock state.
            let mut settings = Settings::load(&settings_path(&handle));
            let previous_version = settings.last_version.clone();
            *state.whats_new.lock().unwrap() = settings.note_running_version(&current_version);
            *state.settings.lock().unwrap() = settings.clone();
            if settings.last_version != previous_version {
                settings.save(&settings_path(&handle));
            }
            {
                let (h, st) = (handle.clone(), state.clone());
                let tx = settings::spawn_debounced(SAVE_DEBOUNCE, move || flush_settings(&h, &st));
                let _ = state.save_tx.set(tx);
            }
            {
                let mut s = state.lock.lock().unwrap();
                s.layout_locked = settings.layout_locked;
                s.mirror(&settings);
                if s.layout_locked {
                    let (_, hkl) = current_external(&mut s);
                    s.target = lock::pick_target(&s.lock_lang, &keyboard::installed_layouts(), hkl);
                }
            }
            register_hotkey(&handle, &settings.lock_hotkey);

            // Install the language-hotkey-breaking keyboard hook. It stays
            // installed for the app's lifetime; BLOCK_ACTIVE (synced by the
            // enforcement loop below) decides whether it interferes.
            hook::install();

            // Registry-level hotkey disabling (the reliable layer): restore
            // leftovers from a crashed run, then let the enforcement loop
            // keep it in sync with the lock state.
            toggle::init(config_file(&handle, "hotkey_backup.json"));

            let _ = APP.set(handle.clone());
            if let Some(w) = app.get_webview_window("widget") {
                let _ = w.set_always_on_top(settings.always_on_top);
            }
            // Restore the saved position, but only onto a monitor that exists.
            place_widget(&handle, false);

            #[cfg(windows)]
            make_noactivate(&handle);

            // Tray icon + menu.
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let lock_i = CheckMenuItem::with_id(
                app,
                "lock",
                "Lock layout",
                true,
                settings.layout_locked,
                None::<&str>,
            )?;
            let autostart_i = CheckMenuItem::with_id(
                app,
                "autostart",
                "Autostart",
                true,
                app.autolaunch().is_enabled().unwrap_or(false),
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_i = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&lock_i, &settings_i, &autostart_i, &sep, &quit_i])?;
            *state.lock_item.lock().unwrap() = Some(lock_i);

            // Share the check item with the settings panel (via AppState) and
            // with the tray click handler, so all three stay in sync.
            *state.autostart_item.lock().unwrap() = Some(autostart_i.clone());
            let autostart_tray = autostart_i.clone();

            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("WindowsLanguageWidget")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "settings" => show_settings_window(app),
                    "lock" => {
                        toggle_lock_from(app, "tray");
                    }
                    "quit" => app.exit(0),
                    "autostart" => {
                        let mgr = app.autolaunch();
                        let enabled = !mgr.is_enabled().unwrap_or(false);
                        if enabled {
                            let _ = mgr.enable();
                        } else {
                            let _ = mgr.disable();
                        }
                        let _ = autostart_tray.set_checked(enabled);
                        // Sync the settings panel's checkbox if it's open.
                        let _ = app.emit_to("settings", "autostart-changed", enabled);
                    }
                    _ => {}
                })
                .build(app)?;
            *state.tray.lock().unwrap() = Some(tray);

            // Background thread: enforce the lock and push layout updates.
            // Enforcement itself always acts on the real observed layout of
            // the tracked external window (never a blindly-trusted
            // "target"), so a stuck/ignored request is retried correctly.
            // The UI shows the stable locked target (see lock::display_hkl).
            let st = state.clone();
            std::thread::spawn(move || {
                let mut last: Option<(String, bool)> = None;
                // Per-app rules: the window we last looked at and its rule.
                let mut last_hwnd = 0isize;
                let mut cur_rule: Option<settings::GameRule> = None;
                let mut widget_hidden = false;
                loop {
                    let (hwnd, cur_hkl, rules, hide_fs, widget) = {
                        let mut s = st.lock.lock().unwrap();
                        let (hwnd, cur_hkl) = current_external(&mut s);
                        (
                            hwnd,
                            cur_hkl,
                            s.rules.clone(),
                            s.hide_fullscreen,
                            s.widget_hwnd,
                        )
                    };
                    if hwnd != last_hwnd {
                        last_hwnd = hwnd;
                        let exe = keyboard::process_exe_name(hwnd);
                        let next = lock::match_rule(&rules, &exe).cloned();
                        let step = lock::rule_step(cur_rule.as_ref(), next.as_ref());
                        cur_rule = next;
                        apply_rule_step(&st, hwnd, cur_hkl, &exe, &step);
                    }
                    #[cfg(windows)]
                    {
                        let hide = hide_fs && keyboard::is_fullscreen(hwnd);
                        if hide != widget_hidden {
                            widget_hidden = hide;
                            show_widget_native(widget, !hide);
                        }
                    }

                    let (hwnd, cur_hkl, locked, target, can_enforce) = {
                        let mut s = st.lock.lock().unwrap();
                        // If our widget stole the foreground (WebView2 does this
                        // on click, even with WS_EX_NOACTIVATE), hand it right
                        // back to the last real app so the game keeps the
                        // keyboard and the indicator keeps tracking it live.
                        let fg = keyboard::foreground_hwnd_raw();
                        if fg == s.widget_hwnd
                            && s.last_external_hwnd != 0
                            && s.last_external_hwnd != s.widget_hwnd
                        {
                            keyboard::set_foreground(s.last_external_hwnd);
                        }
                        let (hwnd, cur_hkl) = current_external(&mut s);
                        let can_enforce = s.last_enforce.elapsed() > lock::ENFORCE_THROTTLE;
                        // Keep both blocking layers in sync with lock state.
                        sync_block_layers(&s);
                        (hwnd, cur_hkl, s.layout_locked, s.target, can_enforce)
                    };

                    if locked && can_enforce && lock::needs_enforce(cur_hkl, target) {
                        keyboard::apply_hkl_to(hwnd, target);
                        st.lock.lock().unwrap().last_enforce = Instant::now();
                    }

                    let display = lock::display_hkl(locked, target, cur_hkl);
                    let cur = (keyboard::lang_of_hkl(display), locked);
                    if last.as_ref() != Some(&cur) {
                        update_tray(&st, &cur.0, cur.1);
                        let _ = handle.emit_to(
                            "widget",
                            "layout",
                            json!({ "lang": cur.0, "locked": cur.1 }),
                        );
                        last = Some(cur);
                    }
                    std::thread::sleep(lock::POLL_INTERVAL);
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(move |app, event| {
            if let tauri::RunEvent::Exit = event {
                // Don't lose a change still waiting in the debounce window.
                flush_settings(app, &exit_state);
                // Whatever way the app exits, put the user's language hotkeys
                // back (no-op if they weren't disabled).
                toggle::set_blocked(false);
            }
        });
}
