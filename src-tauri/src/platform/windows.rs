use crate::models::{PermissionStatus, ThemeMode};
use crate::storage::db::Database;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};
use window_vibrancy::{apply_acrylic, apply_mica};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
};

#[derive(Debug, Clone)]
pub struct FrontmostApp {
    pub hwnd: isize,
    pub name: String,
    pub bundle_id: Option<String>,
}

pub fn apply_window_glass(_app: &AppHandle, window: &WebviewWindow, theme: ThemeMode) {
    let is_dark = match theme {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => matches!(window.theme().ok(), Some(tauri::Theme::Dark) | None),
    };

    let tint = if is_dark {
        Some((12, 14, 22, 175))
    } else {
        Some((244, 247, 253, 195))
    };

    if apply_acrylic(window, tint).is_err() {
        let _ = apply_mica(window, Some(is_dark));
    }
}

pub fn configure_floating_panel(_window: &WebviewWindow) {}

pub fn capture_frontmost_app() -> Option<FrontmostApp> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        let name = process_name_for_pid(pid).unwrap_or_else(|| "Windows App".to_string());
        Some(FrontmostApp {
            hwnd: hwnd as isize,
            name: name.clone(),
            bundle_id: Some(name),
        })
    }
}

fn process_name_for_pid(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        windows_sys::Win32::Foundation::CloseHandle(handle);
        if ok == 0 || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        std::path::Path::new(&full)
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    }
}

pub fn restore_frontmost_app(target: &FrontmostApp) {
    unsafe {
        let hwnd = target.hwnd as HWND;
        if !hwnd.is_null() {
            SetForegroundWindow(hwnd);
        }
    }
}

#[allow(dead_code)]
pub fn is_accessibility_granted() -> bool {
    true
}

pub fn request_accessibility_permission() -> bool {
    true
}

pub fn open_accessibility_settings() {}

pub fn reset_accessibility_tcc(_bundle_id: &str) -> Result<(), String> {
    Ok(())
}

pub fn query_permissions(_db: &Arc<Mutex<Database>>) -> PermissionStatus {
    super::make_ok_status("windows", "com.baicai.whitepaste")
}

pub fn dismiss_permission_guide(_db: &Arc<Mutex<Database>>) {}

pub fn simulate_paste() -> Result<(), String> {
    thread::sleep(Duration::from_millis(55));
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    // Release Shift/Alt if still held from Shift+Enter before sending Ctrl+V.
    let _ = enigo.key(Key::Shift, Direction::Release);
    let _ = enigo.key(Key::Alt, Direction::Release);
    enigo
        .key(Key::Control, Direction::Press)
        .map_err(|e| e.to_string())?;
    let res = enigo.key(Key::Unicode('v'), Direction::Click);
    let _ = enigo.key(Key::Control, Direction::Release);
    res.map_err(|e| e.to_string())
}
