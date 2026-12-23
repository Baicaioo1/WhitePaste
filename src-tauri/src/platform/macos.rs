use crate::models::{PermissionStatus, ThemeMode};
use crate::storage::db::Database;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use objc2_app_kit::{NSRunningApplication, NSWindow, NSWindowCollectionBehavior, NSWorkspace};
use std::ffi::c_void;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};
use tauri_plugin_liquid_glass::{GlassMaterialVariant, LiquidGlassConfig, LiquidGlassExt};
use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};

pub const BUNDLE_ID: &str = "com.baicai.whitepaste";

#[derive(Debug, Clone)]
pub struct FrontmostApp {
    pub pid: i32,
    pub name: String,
    pub bundle_id: Option<String>,
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFBooleanTrue: *const c_void;
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *const c_void;
    fn CFRelease(cf: *const c_void);
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: *const c_void;
}

pub fn apply_window_glass(app: &AppHandle, window: &WebviewWindow, theme: ThemeMode) {
    let is_dark = match theme {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => matches!(window.theme().ok(), Some(tauri::Theme::Dark) | None),
    };

    let tint = if is_dark {
        Some("#0b0d1578".to_string())
    } else {
        Some("#f4f7fd98".to_string())
    };

    let glass_res = app.liquid_glass().set_effect(
        window,
        LiquidGlassConfig {
            enabled: true,
            corner_radius: 16.0,
            tint_color: tint,
            variant: GlassMaterialVariant::Regular,
        },
    );

    if glass_res.is_err() {
        let _ = apply_vibrancy(window, NSVisualEffectMaterial::HudWindow, None, Some(16.0));
    }
}

pub fn configure_floating_panel(window: &WebviewWindow) {
    if let Ok(ns_win_ptr) = window.ns_window() {
        unsafe {
            let ns_win = &*(ns_win_ptr as *const NSWindow);
            let behavior = NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Transient;
            ns_win.setCollectionBehavior(behavior);
        }
    }
}

pub fn capture_frontmost_app() -> Option<FrontmostApp> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.frontmostApplication()?;
    let pid = app.processIdentifier();
    if pid == std::process::id() as i32 {
        return None;
    }
    let name = app
        .localizedName()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    let bundle_id = app.bundleIdentifier().map(|s| s.to_string());
    Some(FrontmostApp {
        pid,
        name,
        bundle_id,
    })
}

pub fn restore_frontmost_app(target: &FrontmostApp) {
    if let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(target.pid) {
        #[allow(deprecated)]
        let _ = app.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::ActivateAllWindows);
    }
}

pub fn is_accessibility_granted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub fn request_accessibility_permission() -> bool {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let dict = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &kCFTypeDictionaryKeyCallBacks,
            &kCFTypeDictionaryValueCallBacks,
        );
        let granted = AXIsProcessTrustedWithOptions(dict);
        if !dict.is_null() {
            CFRelease(dict);
        }
        granted
    }
}

pub fn open_accessibility_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

pub fn reset_accessibility_tcc(bundle_id: &str) -> Result<(), String> {
    let out = Command::new("tccutil")
        .args(["reset", "Accessibility", bundle_id])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("tccutil reset failed: {err}"));
    }
    let _ = request_accessibility_permission();
    Ok(())
}

pub fn current_exe_sha256() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let bytes = std::fs::read(exe).ok()?;
    Some(crate::storage::blobs::sha256_hex(&bytes))
}

pub fn query_permissions(db: &Arc<Mutex<Database>>) -> PermissionStatus {
    let granted = is_accessibility_granted();
    let mut stale_after_upgrade = false;

    if let Some(current_hash) = current_exe_sha256() {
        if let Ok(guard) = db.lock() {
            let prev = guard.get_meta("exe_sha256").ok().flatten();
            match prev {
                Some(old) if old != current_hash => {
                    if !granted {
                        stale_after_upgrade = true;
                    }
                    let _ = guard.set_meta("exe_sha256", &current_hash);
                }
                None => {
                    let _ = guard.set_meta("exe_sha256", &current_hash);
                }
                _ => {}
            }
        }
    }

    PermissionStatus {
        platform: "macos".to_string(),
        accessibility_granted: granted,
        stale_after_upgrade,
        bundle_id: BUNDLE_ID.to_string(),
        needs_prompt: !granted,
    }
}

pub fn simulate_paste() -> Result<(), String> {
    if !is_accessibility_granted() {
        return Err("missing_accessibility".to_string());
    }
    thread::sleep(Duration::from_millis(65));
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    enigo.key(Key::Meta, Direction::Press).map_err(|e| e.to_string())?;
    let res = enigo.key(Key::Unicode('v'), Direction::Click);
    let _ = enigo.key(Key::Meta, Direction::Release);
    res.map_err(|e| e.to_string())
}
