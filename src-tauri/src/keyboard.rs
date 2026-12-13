//! Win32 keyboard-layout access.
//!
//! Mirrors what the original AutoHotkey prototype did, but through the
//! `windows` crate instead of raw DllCall:
//!   - read the *foreground window's* layout (not this app's)
//!   - switch it via WM_INPUTLANGCHANGEREQUEST
//!   - map an HKL's low word (an LCID) to an ISO-639 abbreviation (EN/UK/…)
//!
//! Two things matter for reliability against real games:
//!   - the top-level foreground window is not always the one that owns
//!     keyboard focus (it may be a child control) — GetGUIThreadInfo's
//!     hwndFocus is the window that actually needs the message.
//!   - our own windows (widget/settings) can become foreground (e.g. when
//!     the settings panel is clicked); callers should exclude those HWNDs
//!     before treating GetForegroundWindow()'s result as "the target app".

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SISO639LANGNAME};
use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, PostMessageW,
    SetForegroundWindow, GUITHREADINFO, WM_INPUTLANGCHANGEREQUEST,
};

/// Raw foreground window handle, as an integer (0 if none). Callers should
/// check this against their own windows before treating it as "the app".
pub fn foreground_hwnd_raw() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Hand the foreground back to a given window. Used to bounce focus off our
/// own widget the instant WebView2 grabs it on a click, so the game/app stays
/// the foreground window and keeps receiving the keyboard.
pub fn set_foreground(hwnd_val: isize) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let _ = SetForegroundWindow(HWND(hwnd_val as *mut _));
    }
}

/// HKL of the given window's thread (0 if the handle is null).
pub fn hwnd_hkl(hwnd_val: isize) -> usize {
    if hwnd_val == 0 {
        return 0;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut _);
        let tid = GetWindowThreadProcessId(hwnd, None);
        GetKeyboardLayout(tid).0 as usize
    }
}

/// The window that actually owns keyboard focus within `hwnd`'s thread (this
/// may be a child control, not `hwnd` itself). Falls back to `hwnd` if the
/// thread info can't be read.
fn focus_hwnd_for(hwnd: HWND) -> HWND {
    unsafe {
        let tid = GetWindowThreadProcessId(hwnd, None);
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndFocus.0.is_null() {
            info.hwndFocus
        } else {
            hwnd
        }
    }
}

/// Uppercase ISO-639 abbreviation for an HKL value, e.g. "EN" / "UK".
pub fn lang_of_hkl(hkl: usize) -> String {
    if hkl == 0 {
        return "--".to_string();
    }
    let lcid = (hkl & 0xFFFF) as u32;
    let mut buf = [0u16; 16];
    let n = unsafe { GetLocaleInfoW(lcid, LOCALE_SISO639LANGNAME, Some(&mut buf)) };
    if n <= 0 {
        return format!("{:04X}", lcid);
    }
    String::from_utf16_lossy(&buf[..(n as usize).saturating_sub(1)]).to_uppercase()
}

/// Request the given window to switch to the given layout. Posts to the
/// actual focused control within that window's thread, not just the
/// top-level window, since many apps only react on the control that has
/// keyboard focus.
pub fn apply_hkl_to(hwnd_val: isize, hkl: usize) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut _);
        let target = focus_hwnd_for(hwnd);
        let _ = PostMessageW(
            target,
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(0),
            LPARAM(hkl as isize),
        );
    }
}

/// The installed keyboard layouts with their language codes, in the order
/// Windows lists them (Settings → Language).
pub fn installed_layouts() -> Vec<(usize, String)> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayoutList, HKL};
    unsafe {
        let n = GetKeyboardLayoutList(None);
        if n <= 0 {
            return Vec::new();
        }
        let mut buf = vec![HKL::default(); n as usize];
        let got = GetKeyboardLayoutList(Some(&mut buf)).max(0) as usize;
        buf.truncate(got);
        buf.into_iter()
            .map(|h| (h.0 as usize, lang_of_hkl(h.0 as usize)))
            .collect()
    }
}

/// Executable file name of the process that owns a window, e.g.
/// "game.exe" ("" if unknown). PROCESS_QUERY_LIMITED_INFORMATION is enough,
/// and is granted even for elevated processes.
pub fn process_exe_name(hwnd_val: isize) -> String {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    if hwnd_val == 0 {
        return String::new();
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(HWND(hwnd_val as *mut _), Some(&mut pid));
        if pid == 0 {
            return String::new();
        }
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                .is_ok();
        let _ = CloseHandle(h);
        if !ok {
            return String::new();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or("").to_string()
    }
}

/// Is this window fullscreen: covering its whole monitor, and not the
/// desktop or the taskbar (which also span the screen)?
pub fn is_fullscreen(hwnd_val: isize) -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowRect};
    if hwnd_val == 0 {
        return false;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut _);
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_err() {
            return false;
        }
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let m = mi.rcMonitor;
        crate::placement::covers_monitor(
            (r.left, r.top, r.right, r.bottom),
            (m.left, m.top, m.right, m.bottom),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::lang_of_hkl;

    #[test]
    fn null_hkl_shows_placeholder() {
        assert_eq!(lang_of_hkl(0), "--");
    }

    #[test]
    fn maps_lcid_low_word_to_iso639() {
        assert_eq!(lang_of_hkl(0x0409_0409), "EN"); // en-US
        assert_eq!(lang_of_hkl(0x0422_0422), "UK"); // uk-UA
        assert_eq!(lang_of_hkl(0xF002_0409), "EN"); // other layout, same language
    }
}
