#[cfg(not(target_os = "macos"))]
use crate::models::PermissionStatus;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedPermission {
    pub stale_after_upgrade: bool,
    pub should_auto_guide: bool,
    pub clear_pending: bool,
    pub update_granted_hash: bool,
}

/// Pure TCC upgrade-recovery state machine.
/// Key invariant: when `granted == false`, we NEVER overwrite `perm_granted_exe_sha256`,
/// so repeated permission queries keep reporting `stale_after_upgrade = true` until
/// the user re-authorizes the new binary (avoiding the lost-state bug on restart).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn evaluate_permission_state(
    granted: bool,
    current_hash: &str,
    prev_granted_hash: Option<&str>,
    ever_granted: bool,
    post_update_pending: bool,
    prompted_hash: Option<&str>,
) -> EvaluatedPermission {
    if granted {
        return EvaluatedPermission {
            stale_after_upgrade: false,
            should_auto_guide: false,
            clear_pending: true,
            update_granted_hash: !current_hash.is_empty(),
        };
    }

    let hash_changed = prev_granted_hash
        .map(|old| !old.is_empty() && !current_hash.is_empty() && old != current_hash)
        .unwrap_or(false);
    let legacy_prior = ever_granted && prev_granted_hash.unwrap_or("").is_empty();
    let stale = post_update_pending || hash_changed || legacy_prior;
    let already_prompted = !current_hash.is_empty() && prompted_hash == Some(current_hash);
    let should_auto_guide = post_update_pending || (stale && !already_prompted);

    EvaluatedPermission {
        stale_after_upgrade: stale,
        should_auto_guide,
        clear_pending: false,
        update_granted_hash: false,
    }
}

#[cfg(not(target_os = "macos"))]
pub fn make_ok_status(platform: &str, bundle_id: &str) -> PermissionStatus {
    PermissionStatus {
        platform: platform.to_string(),
        accessibility_granted: true,
        stale_after_upgrade: false,
        ever_granted: true,
        post_update_pending: false,
        should_auto_guide: false,
        bundle_id: bundle_id.to_string(),
        needs_prompt: false,
        reset_error: None,
    }
}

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
    use super::make_ok_status;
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
        make_ok_status("linux", "com.baicai.whitepaste")
    }
    pub fn dismiss_permission_guide(_db: &Arc<Mutex<Database>>) {}
    pub fn simulate_paste() -> Result<(), String> {
        Err("paste_unsupported".to_string())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub use fallback::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcc_state_machine_preserves_stale_state_until_reauthorized() {
        // v1 granted
        let s1 = evaluate_permission_state(true, "hash-v1", None, false, false, None);
        assert!(!s1.stale_after_upgrade);
        assert!(s1.update_granted_hash);
        assert!(s1.clear_pending);

        // Upgraded to v2, TCC not granted yet -> stale AND auto-guide on 1st query
        let s2 = evaluate_permission_state(false, "hash-v2", Some("hash-v1"), true, false, None);
        assert!(s2.stale_after_upgrade);
        assert!(s2.should_auto_guide);
        assert!(!s2.update_granted_hash);

        // Repeated query WITHOUT dismissing -> still stale & still auto-guides
        let s3 = evaluate_permission_state(false, "hash-v2", Some("hash-v1"), true, false, None);
        assert!(s3.stale_after_upgrade);
        assert!(s3.should_auto_guide);

        // User dismissed guide for v2 -> auto-guide suppressed, stale STILL true in Settings!
        let s4 = evaluate_permission_state(
            false,
            "hash-v2",
            Some("hash-v1"),
            true,
            false,
            Some("hash-v2"),
        );
        assert!(s4.stale_after_upgrade);
        assert!(!s4.should_auto_guide);

        // Post-update pending ALWAYS triggers auto-guide even if previously dismissed or first-time upgrade
        let s5 = evaluate_permission_state(false, "hash-v2", None, false, true, Some("hash-v2"));
        assert!(s5.stale_after_upgrade);
        assert!(s5.should_auto_guide);

        // Once user grants permission again -> clears everything cleanly
        let s6 = evaluate_permission_state(
            true,
            "hash-v2",
            Some("hash-v1"),
            true,
            true,
            Some("hash-v2"),
        );
        assert!(!s6.stale_after_upgrade);
        assert!(!s6.should_auto_guide);
        assert!(s6.clear_pending);
        assert!(s6.update_granted_hash);
    }
}
