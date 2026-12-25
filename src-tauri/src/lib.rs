mod clipboard;
mod commands;
mod models;
mod platform;
mod settings;
mod storage;
mod updater;
mod window;

use clipboard::watcher::{start_clipboard_watcher, SelfWriteGuard};
use commands::AppState;
use models::AppSettings;
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub fn toggle_main_window(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let is_visible = win.is_visible().unwrap_or(false);
    if is_visible {
        let _ = win.hide();
        return;
    }

    if let Some(state) = app.try_state::<AppState>() {
        if let Some(front) = platform::capture_frontmost_app() {
            if let Ok(mut g) = state.last_frontmost.lock() {
                *g = Some(front);
            }
        }
        if let Ok(settings) = state.settings.lock() {
            let mode = settings.window_geometry.dock_mode;
            let snap = settings.clone();
            drop(settings);
            window::apply_dock_mode(&win, &snap, mode);
        }
    }

    let _ = win.show();
    let _ = win.set_focus();
    let _ = app.emit("app:window-shown", ());
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "打开 WhitePaste", true, None::<&str>)?;
    let pause_item = MenuItem::with_id(app, "pause", "暂停 / 恢复监听", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "偏好设置...", true, None::<&str>)?;
    let update_item = MenuItem::with_id(app, "update", "检查更新...", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 WhitePaste", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &pause_item,
            &sep,
            &settings_item,
            &update_item,
            &sep,
            &quit_item,
        ],
    )?;

    let tray_icon_bytes = include_bytes!("../icons/tray.png");
    let icon = tauri::image::Image::from_bytes(tray_icon_bytes)?;

    TrayIconBuilder::with_id("whitepaste-tray")
        .icon_templated(icon)
        .tooltip("WhitePaste")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => toggle_main_window(app),
            "pause" => {
                if let Some(state) = app.try_state::<AppState>() {
                    let next_opt = state.settings.lock().ok().map(|mut s| {
                        s.monitoring_paused = !s.monitoring_paused;
                        (s.monitoring_paused, s.clone())
                    });
                    if let Some((paused, snap)) = next_opt {
                        let _ = settings::save_settings(&state.paths.settings_path, &snap);
                        let _ = app.emit("app:monitoring-changed", paused);
                    }
                }
            }
            "settings" => {
                toggle_main_window(app);
                let _ = app.emit("app:open-settings", ());
            }
            "update" => {
                toggle_main_window(app);
                let _ = app.emit("app:open-update", ());
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_main_window(app);
                    }
                })
                .build(),
        );

    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_plugin_liquid_glass::init());
    }

    builder
        .setup(|app| {
            let paths = storage::paths::resolve_app_paths();
            let loaded_settings: AppSettings = settings::load_settings(&paths.settings_path);
            let db = storage::db::Database::open(&paths.db_path, &paths.blobs_dir)
                .expect("failed to initialize WhitePaste SQLite database");

            let db_arc = Arc::new(Mutex::new(db));
            let settings_arc = Arc::new(Mutex::new(loaded_settings.clone()));
            let guard = SelfWriteGuard::default();

            let state = AppState {
                paths: paths.clone(),
                db: db_arc.clone(),
                settings: settings_arc.clone(),
                guard: guard.clone(),
                last_frontmost: Arc::new(Mutex::new(platform::capture_frontmost_app())),
                update_cancel: Arc::new(Mutex::new(None)),
                last_downloaded_update: Arc::new(Mutex::new(None)),
                watcher_shutdown: Arc::new(Mutex::new(None)),
            };
            let shutdown_slot = state.watcher_shutdown.clone();
            app.manage(state);

            if let Some(win) = app.get_webview_window("main") {
                platform::apply_window_glass(app.handle(), &win, loaded_settings.theme);
                platform::configure_floating_panel(&win);
                window::apply_dock_mode(&win, &loaded_settings, loaded_settings.window_geometry.dock_mode);
            }

            if let Ok(shortcut) = loaded_settings.shortcut.parse::<Shortcut>() {
                if let Err(e) = app.global_shortcut().register(shortcut) {
                    log::warn!("failed to register global shortcut '{}': {e}", loaded_settings.shortcut);
                }
            }

            let _ = setup_tray(app.handle());

            // Start native background clipboard watcher and retain its shutdown handle for app lifetime.
            let app_handle = app.handle().clone();
            let shutdown = start_clipboard_watcher(
                db_arc.clone(),
                paths.blobs_dir,
                settings_arc,
                guard,
                move |clip_id| {
                    let _ = app_handle.emit("clipboard:updated", clip_id);
                },
            );
            if let Ok(mut slot) = shutdown_slot.lock() {
                *slot = shutdown;
            }

            // Check TCC permissions and obsolete cached .pkg cleanup after event loop setup.
            let perm_app = app.handle().clone();
            let perm_db = db_arc;
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(350));
                let cache_dir = updater::pkg_cache::updates_cache_dir();
                let prefs = updater::pkg_cache::DefaultUpgradePrefs;
                let cleanup = updater::pkg_cache::inspect_and_cleanup_on_launch(
                    &cache_dir,
                    updater::CURRENT_VERSION,
                    &prefs,
                );
                let status = platform::query_permissions(&perm_db);
                if status.should_auto_guide {
                    if let Some(win) = perm_app.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                    let _ = perm_app.emit("app:permission-guide", &status);
                }
                if cleanup.should_auto_prompt {
                    if let Some(win) = perm_app.get_webview_window("main") {
                        let _ = win.show();
                        let _ = win.set_focus();
                    }
                    let _ = perm_app.emit("app:pkg-cleanup-prompt", &cleanup);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_clips,
            commands::get_clip_detail,
            commands::get_blob_preview,
            commands::paste_clip,
            commands::merge_paste_clips,
            commands::update_clip_text,
            commands::toggle_pin_clip,
            commands::delete_clips,
            commands::clear_history,
            commands::list_collections,
            commands::create_collection,
            commands::update_collection,
            commands::delete_collection,
            commands::set_clip_collections,
            commands::get_settings,
            commands::save_settings,
            commands::set_monitoring_paused,
            commands::get_storage_stats,
            commands::export_backup,
            commands::import_backup,
            commands::set_dock_mode,
            commands::save_window_geometry,
            commands::hide_main_window,
            commands::get_permission_status,
            commands::request_accessibility,
            commands::open_accessibility_settings,
            commands::reset_accessibility_tcc,
            commands::dismiss_permission_guide,
            commands::relaunch_app,
            commands::install_update_and_relaunch,
            commands::check_for_updates,
            commands::download_update,
            commands::cancel_update_download,
            commands::open_downloaded_update,
            commands::inspect_update_cache_cleanup,
            commands::open_pkg_installer,
            commands::reveal_update_file,
            commands::delete_ready_update_pkg,
            commands::delete_obsolete_update_pkgs,
            commands::ignore_obsolete_update_pkgs,
            commands::quit_for_installer,
            commands::get_app_info,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WhitePaste");
}
