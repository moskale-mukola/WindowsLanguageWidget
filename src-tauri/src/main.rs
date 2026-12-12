// Hide the console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod hook;
mod keyboard;
mod lock;
mod settings;
mod toggle;

use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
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
}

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
    let hard_block = s.hard_block();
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
        cur.apply_patch(&patch)?;
        cur.clone()
    };
    state.lock.lock().unwrap().block_hotkeys = merged.block_hotkeys;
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
    state.lock.lock().unwrap().block_hotkeys = merged.block_hotkeys;
    commit_settings(&app, &state, &merged);
    merged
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
fn toggle_lock(app: AppHandle, state: State<'_, Arc<AppState>>) -> bool {
    let locked = {
        let mut s = state.lock.lock().unwrap();
        s.layout_locked = !s.layout_locked;
        if s.layout_locked {
            let (_, hkl) = current_external(&mut s);
            s.target = hkl;
        }
        sync_block_layers(&s);
        s.layout_locked
    };
    // Persist the lock state here (not from the widget) so it can't be
    // overwritten by another window's stale copy.
    let merged = {
        let mut cur = state.settings.lock().unwrap();
        cur.layout_locked = locked;
        cur.clone()
    };
    commit_settings(&app, &state, &merged);
    locked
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

// Subclass proc that refuses activation on mouse clicks. Combined with
// WS_EX_NOACTIVATE this guarantees clicking anywhere on the widget (including
// the WebView2 client area, which otherwise grabs focus) never pulls the
// foreground away from the game — so the layout indicator keeps tracking the
// real active window in real time.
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
    use windows::Win32::UI::WindowsAndMessaging::{MA_NOACTIVATE, WM_MOUSEACTIVATE};
    if msg == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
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
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            reset_settings,
            get_autostart,
            set_autostart,
            get_status,
            toggle_lock,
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

            // Load persisted settings into memory, then restore lock state.
            let settings = Settings::load(&settings_path(&handle));
            *state.settings.lock().unwrap() = settings.clone();
            {
                let (h, st) = (handle.clone(), state.clone());
                let tx = settings::spawn_debounced(SAVE_DEBOUNCE, move || flush_settings(&h, &st));
                let _ = state.save_tx.set(tx);
            }
            {
                let mut s = state.lock.lock().unwrap();
                s.layout_locked = settings.layout_locked;
                s.block_hotkeys = settings.block_hotkeys;
                if s.layout_locked {
                    let (_, hkl) = current_external(&mut s);
                    s.target = hkl;
                }
            }

            // Install the language-hotkey-breaking keyboard hook. It stays
            // installed for the app's lifetime; BLOCK_ACTIVE (synced by the
            // enforcement loop below) decides whether it interferes.
            hook::install();

            // Registry-level hotkey disabling (the reliable layer): restore
            // leftovers from a crashed run, then let the enforcement loop
            // keep it in sync with the lock state.
            toggle::init(config_file(&handle, "hotkey_backup.json"));

            if let Some(w) = app.get_webview_window("widget") {
                let _ = w.set_always_on_top(settings.always_on_top);
                let _ = w.set_position(tauri::LogicalPosition::new(
                    settings.pos_x as f64,
                    settings.pos_y as f64,
                ));
            }

            #[cfg(windows)]
            make_noactivate(&handle);

            // Tray icon + menu.
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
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
            let menu = Menu::with_items(app, &[&settings_i, &autostart_i, &sep, &quit_i])?;

            // Share the check item with the settings panel (via AppState) and
            // with the tray click handler, so all three stay in sync.
            *state.autostart_item.lock().unwrap() = Some(autostart_i.clone());
            let autostart_tray = autostart_i.clone();

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("WindowsLanguageWidget")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "settings" => show_settings_window(app),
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

            // Background thread: enforce the lock and push layout updates.
            // Enforcement itself always acts on the real observed layout of
            // the tracked external window (never a blindly-trusted
            // "target"), so a stuck/ignored request is retried correctly.
            // The UI shows the stable locked target (see lock::display_hkl).
            let st = state.clone();
            std::thread::spawn(move || {
                let mut last: Option<(String, bool)> = None;
                loop {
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
