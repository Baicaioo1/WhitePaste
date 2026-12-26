use crate::clipboard::watcher::{
    write_files_to_clipboard, write_image_file_to_clipboard, write_text_to_clipboard, SelfWriteGuard,
};
use crate::models::{
    AppInfo, AppSettings, ClipItem, ClipListQuery, ClipListResponse, Collection, DeletePkgResult,
    DockMode, PasteResult, PermissionStatus, PkgCleanupState, StorageStats, UpdateInfo,
    UpdateInstallResult,
};
use crate::platform::{self, FrontmostApp};
use crate::settings as settings_io;
use crate::storage::blobs::{read_blob_data_url, resolve_blob_file, sha256_hex};
use crate::storage::db::Database;
use crate::storage::paths::AppPaths;
use crate::updater;
use crate::window as win_ctrl;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as AutostartExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};
use tauri_plugin_opener::OpenerExt;

pub struct AppState {
    pub paths: AppPaths,
    pub db: Arc<Mutex<Database>>,
    pub settings: Arc<Mutex<AppSettings>>,
    pub guard: SelfWriteGuard,
    pub last_frontmost: Arc<Mutex<Option<FrontmostApp>>>,
    pub update_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    pub last_downloaded_update: Arc<Mutex<Option<PathBuf>>>,
    pub watcher_shutdown: Arc<Mutex<Option<clipboard_rs::WatcherShutdown>>>,
    pub allow_exit: Arc<AtomicBool>,
}

#[tauri::command]
pub fn list_clips(state: State<'_, AppState>, query: ClipListQuery) -> Result<ClipListResponse, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_clips(&query)
}

#[tauri::command]
pub fn get_clip_detail(state: State<'_, AppState>, id: i64) -> Result<Option<ClipItem>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_clip(id)
}

#[tauri::command]
pub fn get_blob_preview(state: State<'_, AppState>, rel_path: String) -> Result<String, String> {
    read_blob_data_url(&state.paths.blobs_dir, &rel_path)
}

#[tauri::command]
pub fn paste_clip(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    plain_text: bool,
    copy_only: bool,
) -> Result<PasteResult, String> {
    let (item, auto_paste, paste_plain_default) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let item = db
            .get_clip(id)?
            .ok_or_else(|| "找不到该剪贴板条目".to_string())?;
        let settings = state.settings.lock().map_err(|e| e.to_string())?;
        (item, settings.auto_paste, settings.paste_plain_by_default)
    };

    let force_plain = plain_text || paste_plain_default;

    match item.kind {
        crate::models::ClipKind::Image => {
            if let Some(rel) = item.blob_path.as_deref() {
                let full = resolve_blob_file(&state.paths.blobs_dir, rel)
                    .ok_or_else(|| "图片文件已丢失".to_string())?;
                write_image_file_to_clipboard(&full, &state.guard)?;
            }
        }
        crate::models::ClipKind::File => {
            if !item.file_paths.is_empty() {
                write_files_to_clipboard(&item.file_paths, &state.guard)?;
            }
        }
        _ => {
            let text = item.text_content.as_deref().unwrap_or("");
            let html = if force_plain {
                None
            } else {
                item.html_content.as_deref()
            };
            write_text_to_clipboard(text, html, &state.guard)?;
        }
    }

    if copy_only || !auto_paste {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.hide();
        }
        return Ok(PasteResult {
            pasted: false,
            fallback_copy_only: false,
            reason: None,
        });
    }

    let front = state.last_frontmost.lock().ok().and_then(|g| g.clone());
    #[cfg(target_os = "windows")]
    if let Some(target) = front.as_ref() {
        platform::restore_frontmost_app(target);
    }

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }

    #[cfg(not(target_os = "windows"))]
    if let Some(target) = front.as_ref() {
        platform::restore_frontmost_app(target);
    }

    match platform::simulate_paste() {
        Ok(()) => Ok(PasteResult {
            pasted: true,
            fallback_copy_only: false,
            reason: None,
        }),
        Err(reason) => Ok(PasteResult {
            pasted: false,
            fallback_copy_only: true,
            reason: Some(reason),
        }),
    }
}

#[tauri::command]
pub fn merge_paste_clips(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<i64>,
    separator: String,
    copy_only: bool,
) -> Result<PasteResult, String> {
    if ids.is_empty() {
        return Err("未选择任何条目".to_string());
    }
    let (merged, auto_paste) = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let mut parts = Vec::with_capacity(ids.len());
        for id in &ids {
            if let Some(item) = db.get_clip(*id)? {
                if let Some(t) = item.text_content {
                    parts.push(t);
                } else if !item.file_paths.is_empty() {
                    parts.push(item.file_paths.join("\n"));
                }
            }
        }
        let auto_paste = state
            .settings
            .lock()
            .map(|s| s.auto_paste)
            .unwrap_or(true);
        (parts.join(&separator), auto_paste)
    };

    write_text_to_clipboard(&merged, None, &state.guard)?;

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }

    if copy_only || !auto_paste {
        return Ok(PasteResult {
            pasted: false,
            fallback_copy_only: false,
            reason: None,
        });
    }

    let front = state.last_frontmost.lock().ok().and_then(|g| g.clone());
    if let Some(target) = front.as_ref() {
        platform::restore_frontmost_app(target);
    }

    match platform::simulate_paste() {
        Ok(()) => Ok(PasteResult {
            pasted: true,
            fallback_copy_only: false,
            reason: None,
        }),
        Err(reason) => Ok(PasteResult {
            pasted: false,
            fallback_copy_only: true,
            reason: Some(reason),
        }),
    }
}

#[tauri::command]
pub fn update_clip_text(
    state: State<'_, AppState>,
    id: i64,
    text: String,
) -> Result<ClipItem, String> {
    let hash = sha256_hex(text.as_bytes());
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_clip_text(id, &text, &hash)
}

#[tauri::command]
pub fn toggle_pin_clip(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.toggle_pin(id)
}

#[tauri::command]
pub fn delete_clips(state: State<'_, AppState>, ids: Vec<i64>) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_clips(&ids)
}

#[tauri::command]
pub fn clear_history(
    state: State<'_, AppState>,
    include_pinned_and_collections: bool,
) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.clear_history(include_pinned_and_collections)
}

#[tauri::command]
pub fn list_collections(state: State<'_, AppState>) -> Result<Vec<Collection>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_collections()
}

#[tauri::command]
pub fn create_collection(
    state: State<'_, AppState>,
    name: String,
    color: String,
    icon: String,
) -> Result<Collection, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.create_collection(&name, &color, &icon)
}

#[tauri::command]
pub fn update_collection(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    color: String,
    icon: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_collection(id, &name, &color, &icon)
}

#[tauri::command]
pub fn delete_collection(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_collection(id)
}

#[tauri::command]
pub fn set_clip_collections(
    state: State<'_, AppState>,
    clip_id: i64,
    collection_ids: Vec<i64>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_clip_collections(clip_id, &collection_ids)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state
        .settings
        .lock()
        .map(|s| s.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    mut new_settings: AppSettings,
) -> Result<AppSettings, String> {
    new_settings.max_history_items = new_settings.max_history_items.clamp(100, 20_000);
    new_settings.retention_days = new_settings.retention_days.clamp(0, 3650);
    let (old_shortcut, old_theme, old_autostart) = {
        let cur = state.settings.lock().map_err(|e| e.to_string())?;
        (cur.shortcut.clone(), cur.theme, cur.launch_at_login)
    };

    if old_shortcut != new_settings.shortcut && !new_settings.shortcut.trim().is_empty() {
        let parsed: Shortcut = new_settings
            .shortcut
            .parse()
            .map_err(|e| format!("快捷键格式无效: {e}"))?;
        let gs = app.global_shortcut();
        let _ = gs.unregister_all();
        if let Err(e) = gs.register(parsed) {
            // Re-register previous shortcut so user isn't left without one
            if let Ok(prev) = old_shortcut.parse::<Shortcut>() {
                let _ = gs.register(prev);
            }
            return Err(format!("快捷键注册失败（可能已被其他应用占用）: {e}"));
        }
    }

    if old_autostart != new_settings.launch_at_login {
        let autostart = app.autolaunch();
        if new_settings.launch_at_login {
            let _ = autostart.enable();
        } else {
            let _ = autostart.disable();
        }
    }

    settings_io::save_settings(&state.paths.settings_path, &new_settings)?;

    {
        let mut cur = state.settings.lock().map_err(|e| e.to_string())?;
        *cur = new_settings.clone();
    }

    if old_theme != new_settings.theme {
        if let Some(win) = app.get_webview_window("main") {
            platform::apply_window_glass(&app, &win, new_settings.theme);
        }
    }

    if let Ok(db) = state.db.lock() {
        let _ = db.enforce_retention(&new_settings);
    }

    let _ = app.emit("app:settings-changed", &new_settings);
    Ok(new_settings)
}

#[tauri::command]
pub fn set_monitoring_paused(
    app: AppHandle,
    state: State<'_, AppState>,
    paused: bool,
) -> Result<bool, String> {
    let snapshot = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.monitoring_paused = paused;
        s.clone()
    };
    settings_io::save_settings(&state.paths.settings_path, &snapshot)?;
    let _ = app.emit("app:monitoring-changed", paused);
    Ok(paused)
}

#[tauri::command]
pub fn get_storage_stats(state: State<'_, AppState>) -> Result<StorageStats, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let (db_bytes, blob_bytes, total_items, pinned_items, collection_items) = db.storage_numbers();
    Ok(StorageStats {
        data_dir: state.paths.data_dir.to_string_lossy().to_string(),
        db_bytes,
        blob_bytes,
        total_items,
        pinned_items,
        collection_items,
        portable_mode: state.paths.portable_mode,
    })
}

#[tauri::command]
pub fn export_backup(state: State<'_, AppState>, path: String) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.export_json(&PathBuf::from(path))
}

#[tauri::command]
pub fn import_backup(state: State<'_, AppState>, path: String) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.import_json(&PathBuf::from(path))
}

#[tauri::command]
pub fn set_dock_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: DockMode,
) -> Result<(), String> {
    let snapshot = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        if s.window_geometry.dock_mode == mode {
            s.clone()
        } else {
            s.window_geometry.dock_mode = mode;
            s.clone()
        }
    };
    if let Some(win) = app.get_webview_window("main") {
        win_ctrl::apply_dock_mode(&win, &snapshot, mode);
    }
    let _ = settings_io::save_settings(&state.paths.settings_path, &snapshot);
    Ok(())
}

#[tauri::command]
pub fn save_window_geometry(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let Some(win) = app.get_webview_window("main") else {
        return Ok(());
    };
    let mode = state
        .settings
        .lock()
        .map(|s| s.window_geometry.dock_mode)
        .unwrap_or(DockMode::Floating);
    if mode != DockMode::Floating {
        return Ok(());
    }
    let Some(next_geo) = win_ctrl::read_window_geometry(&win, mode) else {
        return Ok(());
    };
    let changed_snapshot = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        if s.window_geometry == next_geo {
            None
        } else {
            s.window_geometry = next_geo;
            Some(s.clone())
        }
    };
    if let Some(snap) = changed_snapshot {
        settings_io::save_settings(&state.paths.settings_path, &snap)?;
    }
    Ok(())
}

#[tauri::command]
pub fn hide_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
    Ok(())
}

#[tauri::command]
pub fn get_permission_status(state: State<'_, AppState>) -> Result<PermissionStatus, String> {
    Ok(platform::query_permissions(&state.db))
}

#[tauri::command]
pub fn request_accessibility() -> bool {
    platform::request_accessibility_permission()
}

#[tauri::command]
pub fn open_accessibility_settings() {
    platform::open_accessibility_settings();
}

#[tauri::command]
pub fn reset_accessibility_tcc(state: State<'_, AppState>) -> Result<PermissionStatus, String> {
    let reset_error = platform::reset_accessibility_tcc("com.baicai.whitepaste").err();
    let mut status = platform::query_permissions(&state.db);
    status.reset_error = reset_error;
    Ok(status)
}

#[tauri::command]
pub fn dismiss_permission_guide(state: State<'_, AppState>) {
    platform::dismiss_permission_guide(&state.db);
}

#[tauri::command]
pub fn relaunch_app(app: AppHandle) -> Result<(), String> {
    updater::apply::spawn_relaunch_self()?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn install_update_and_relaunch(
    app: AppHandle,
    state: State<'_, AppState>,
    info: UpdateInfo,
) -> Result<UpdateInstallResult, String> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.update_cancel.lock() {
        if let Some(prev) = guard.take() {
            prev.store(true, Ordering::Relaxed);
        }
        *guard = Some(flag.clone());
    }

    let app_handle = app.clone();
    let res = updater::apply::install_update_and_relaunch(
        &info,
        &state.db,
        state.paths.portable_mode,
        flag,
        move |payload| {
            let _ = app_handle.emit("updater:progress", &payload);
        },
    )
    .await?;

    if res.relaunching {
        let app_exit = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(250));
            app_exit.exit(0);
        });
    }
    Ok(res)
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    updater::check_for_updates().await
}

#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    state: State<'_, AppState>,
    asset_url: String,
    asset_name: String,
    sha256_url: Option<String>,
) -> Result<String, String> {
    let flag = Arc::new(AtomicBool::new(false));
    if let Ok(mut guard) = state.update_cancel.lock() {
        if let Some(prev) = guard.take() {
            prev.store(true, Ordering::Relaxed);
        }
        *guard = Some(flag.clone());
    }

    let app_handle = app.clone();
    let dest = updater::download_update_asset(
        &asset_url,
        &asset_name,
        sha256_url.as_deref(),
        flag,
        move |payload| {
            let _ = app_handle.emit("updater:progress", &payload);
        },
    )
    .await?;

    if let Ok(mut saved) = state.last_downloaded_update.lock() {
        *saved = Some(dest.clone());
    }
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn cancel_update_download(state: State<'_, AppState>) {
    if let Ok(mut guard) = state.update_cancel.lock() {
        if let Some(flag) = guard.take() {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
pub fn open_downloaded_update(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let path = state
        .last_downloaded_update
        .lock()
        .map_err(|e| e.to_string())?
        .clone()
        .ok_or_else(|| "尚未下载更新安装包".to_string())?;
    app.opener()
        .open_path(path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn inspect_update_cache_cleanup() -> PkgCleanupState {
    let dir = updater::pkg_cache::updates_cache_dir();
    let prefs = updater::pkg_cache::DefaultUpgradePrefs;
    updater::pkg_cache::inspect_and_cleanup_on_launch(&dir, updater::CURRENT_VERSION, &prefs)
}

#[tauri::command]
pub fn open_pkg_installer(path: String) -> Result<(), String> {
    let valid = updater::pkg_cache::validate_cache_child_path(&path, true)?;
    updater::pkg_cache::open_with_macos_installer(&valid)
}

#[tauri::command]
pub fn reveal_update_file(path: String) -> Result<(), String> {
    let valid = updater::pkg_cache::validate_cache_child_path(&path, false)?;
    updater::pkg_cache::reveal_in_finder(&valid)
}

#[tauri::command]
pub fn delete_ready_update_pkg(
    state: State<'_, AppState>,
    filename: String,
) -> Result<DeletePkgResult, String> {
    let dir = updater::pkg_cache::updates_cache_dir();
    let prefs = updater::pkg_cache::DefaultUpgradePrefs;
    updater::pkg_cache::delete_ready_pkg(&dir, &filename, &prefs, &state.db)
}

#[tauri::command]
pub fn delete_obsolete_update_pkgs() -> Result<DeletePkgResult, String> {
    let dir = updater::pkg_cache::updates_cache_dir();
    let prefs = updater::pkg_cache::DefaultUpgradePrefs;
    updater::pkg_cache::delete_obsolete_pkgs(&dir, updater::CURRENT_VERSION, &prefs)
}

#[tauri::command]
pub fn ignore_obsolete_update_pkgs() -> Result<Vec<String>, String> {
    let dir = updater::pkg_cache::updates_cache_dir();
    let prefs = updater::pkg_cache::DefaultUpgradePrefs;
    updater::pkg_cache::keep_obsolete_pkgs_for_now(&dir, updater::CURRENT_VERSION, &prefs)
}

#[tauri::command]
pub fn quit_for_installer(app: AppHandle, state: State<'_, AppState>) {
    state.allow_exit.store(true, Ordering::SeqCst);
    if let Ok(mut slot) = state.watcher_shutdown.lock() {
        if let Some(shutdown) = slot.take() {
            shutdown.stop();
        }
    }
    for (_label, win) in app.webview_windows() {
        let _ = win.close();
    }
    let exit_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(80));
        exit_handle.exit(0);
    });
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        name: "WhitePaste".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        repo: updater::GITHUB_REPO.to_string(),
        platform: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        data_dir: state.paths.data_dir.to_string_lossy().to_string(),
        portable_mode: state.paths.portable_mode,
    }
}
