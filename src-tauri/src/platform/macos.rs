use crate::models::{PermissionStatus, ThemeMode};
use crate::storage::db::Database;
use objc2_app_kit::{NSRunningApplication, NSWindow, NSWindowCollectionBehavior, NSWorkspace};
use std::ffi::c_void;
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};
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

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreateKeyboardEvent(source: *const c_void, virtual_key: u16, key_down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
}

const K_VK_ANSI_V: u16 = 0x09;
const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;
const K_CG_HID_EVENT_TAP: u32 = 0;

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
    let workspace = NSWorkspace::sharedWorkspace();
    for _ in 0..18 {
        if workspace
            .frontmostApplication()
            .map(|a| a.processIdentifier() == target.pid)
            .unwrap_or(false)
        {
            break;
        }
        thread::sleep(Duration::from_millis(10));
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
    let out = Command::new("/usr/bin/tccutil")
        .args(["reset", "Accessibility", bundle_id])
        .output()
        .map_err(|e| e.to_string())?;
    let reset_err = if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Some(if err.is_empty() {
            "系统限制自动清除旧 TCC 记录，请在列表中选中旧项点「-」移除后重新勾选".to_string()
        } else {
            err
        })
    } else {
        None
    };

    let granted = request_accessibility_permission();
    if !granted {
        open_accessibility_settings();
    }
    if let Some(msg) = reset_err {
        return Err(msg);
    }
    Ok(())
}

pub fn current_exe_sha256() -> Option<String> {
    static CACHED: OnceLock<Option<String>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            let bytes = std::fs::read(exe).ok()?;
            Some(crate::storage::blobs::sha256_hex(&bytes))
        })
        .clone()
}

pub fn query_permissions(db: &Arc<Mutex<Database>>) -> PermissionStatus {
    let granted = is_accessibility_granted();
    let current_hash = current_exe_sha256().unwrap_or_default();

    let (prev_granted_hash, ever_granted, post_update_pending, prompted_hash) =
        if let Ok(guard) = db.lock() {
            let prev = guard.get_meta("perm_granted_exe_sha256").ok().flatten();
            let ever = guard
                .get_meta("perm_ever_granted")
                .ok()
                .flatten()
                .as_deref()
                == Some("1");
            let pending = guard
                .get_meta("post_update_pending")
                .ok()
                .flatten()
                .as_deref()
                == Some("1");
            let prompted = guard
                .get_meta("perm_upgrade_prompted_sha256")
                .ok()
                .flatten();
            (prev, ever, pending, prompted)
        } else {
            (None, false, false, None)
        };

    let eval = super::evaluate_permission_state(
        granted,
        &current_hash,
        prev_granted_hash.as_deref(),
        ever_granted,
        post_update_pending,
        prompted_hash.as_deref(),
    );

    if let Ok(guard) = db.lock() {
        if eval.update_granted_hash {
            let _ = guard.set_meta("perm_granted_exe_sha256", &current_hash);
            let _ = guard.set_meta("perm_ever_granted", "1");
        }
        if eval.clear_pending {
            let _ = guard.set_meta("post_update_pending", "");
            let _ = guard.set_meta("perm_upgrade_prompted_sha256", "");
        }
    }

    PermissionStatus {
        platform: "macos".to_string(),
        accessibility_granted: granted,
        stale_after_upgrade: eval.stale_after_upgrade,
        ever_granted: ever_granted || granted,
        post_update_pending: if eval.clear_pending {
            false
        } else {
            post_update_pending
        },
        should_auto_guide: eval.should_auto_guide,
        bundle_id: BUNDLE_ID.to_string(),
        needs_prompt: !granted,
        reset_error: None,
    }
}

pub fn dismiss_permission_guide(db: &Arc<Mutex<Database>>) {
    let current_hash = current_exe_sha256().unwrap_or_default();
    if let Ok(guard) = db.lock() {
        if !current_hash.is_empty() {
            let _ = guard.set_meta("perm_upgrade_prompted_sha256", &current_hash);
        }
        let _ = guard.set_meta("post_update_pending", "");
    }
}

pub fn simulate_paste() -> Result<(), String> {
    if !is_accessibility_granted() {
        return Err("missing_accessibility".to_string());
    }
    // Use physical kVK_ANSI_V with an explicit Command-only flag mask so physically held
    // Shift (Shift+Enter) cannot morph into Cmd+Shift+V and non-Latin IMEs paste reliably.
    thread::sleep(Duration::from_millis(45));
    unsafe {
        let down = CGEventCreateKeyboardEvent(std::ptr::null(), K_VK_ANSI_V, true);
        let up = CGEventCreateKeyboardEvent(std::ptr::null(), K_VK_ANSI_V, false);
        if down.is_null() || up.is_null() {
            if !down.is_null() {
                CFRelease(down);
            }
            if !up.is_null() {
                CFRelease(up);
            }
            return Err("无法创建系统粘贴键盘事件".to_string());
        }
        CGEventSetFlags(down, K_CG_EVENT_FLAG_MASK_COMMAND);
        CGEventSetFlags(up, K_CG_EVENT_FLAG_MASK_COMMAND);
        CGEventPost(K_CG_HID_EVENT_TAP, down);
        thread::sleep(Duration::from_millis(12));
        CGEventPost(K_CG_HID_EVENT_TAP, up);
        CFRelease(down);
        CFRelease(up);
    }
    Ok(())
}
