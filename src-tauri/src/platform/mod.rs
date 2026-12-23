#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod fallback {
    use crate::models::{PermissionStatus, ThemeMode};
    use crate::storage::db::Database;
    use std::sync::{Arc, Mutex};
    use tauri::{AppHandle, WebviewWindow};

    #[derive(Debug, Clone)]
    pub struct FrontmostApp {
        pub name: String,
        pub bundle_id: Option<String>,
    }

    pub fn apply_window_glass(_app: &AppHandle, _window: &WebviewWindow, _theme: ThemeMode) {}
    pub fn configure_floating_panel(_window: &WebviewWindow) {}
    pub fn capture_frontmost_app() -> Option<FrontmostApp> {
        None
    }
    pub fn restore_frontmost_app(_target: &FrontmostApp) {}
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
        PermissionStatus {
            platform: "linux".to_string(),
            accessibility_granted: true,
            stale_after_upgrade: false,
            bundle_id: "com.baicai.whitepaste".to_string(),
            needs_prompt: false,
        }
    }
    pub fn simulate_paste() -> Result<(), String> {
        Err("paste_unsupported".to_string())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub use fallback::*;
