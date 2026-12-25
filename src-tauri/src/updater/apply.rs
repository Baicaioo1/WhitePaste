use crate::models::{UpdateInfo, UpdateInstallResult, UpdateProgressPayload};
use crate::storage::db::Database;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

#[cfg(any(target_os = "macos", test))]
pub fn enclosing_app_bundle(exe_path: &Path) -> Option<std::path::PathBuf> {
    let macos_dir = exe_path.parent()?;
    let contents_dir = macos_dir.parent()?;
    let app_dir = contents_dir.parent()?;
    let macos_name = macos_dir.file_name()?.to_str()?;
    let contents_name = contents_dir.file_name()?.to_str()?;
    let app_name = app_dir.file_name()?.to_str()?;
    if macos_name == "MacOS"
        && contents_name == "Contents"
        && app_name.to_lowercase().ends_with(".app")
    {
        Some(app_dir.to_path_buf())
    } else {
        None
    }
}

#[cfg(any(target_os = "macos", test))]
pub fn relaunch_shell_cmd(is_bundle: bool) -> String {
    let wait = "i=0; while kill -0 \"$1\" 2>/dev/null && [ \"$i\" -lt 60 ]; do sleep 0.1; i=$((i+1)); done; \
                if kill -0 \"$1\" 2>/dev/null; then kill -TERM \"$1\" 2>/dev/null || true; sleep 0.5; fi; \
                if kill -0 \"$1\" 2>/dev/null; then kill -KILL \"$1\" 2>/dev/null || true; sleep 0.2; fi; ";
    if is_bundle {
        let lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
        // Refresh LaunchServices and invoke `open` (never `open -n`) so macOS never spawns duplicate instances.
        format!("{wait}{lsregister} -f \"$2\" >/dev/null 2>&1 || true; sleep 0.2; open \"$2\" >/dev/null 2>&1 &")
    } else {
        format!("{wait}sleep 0.2; \"$2\" >/dev/null 2>&1 &")
    }
}

#[cfg(target_os = "macos")]
mod platform_impl {
    use super::*;
    use crate::updater::pkg_cache;
    use std::fs;
    use std::process::Command;

    /// On macOS we download `.pkg` into `~/Library/Caches/com.baicai.whitepaste/Updates/`,
    /// verify size + `xar!` + optional remote SHA-256, remove quarantine, record pending upgrade
    /// version in UserDefaults, and hand off directly to native `/System/Library/CoreServices/Installer.app`.
    /// No silent in-app bundle swap or elevated relaunch scripts are performed on macOS.
    pub async fn install_update_and_relaunch(
        info: &UpdateInfo,
        db: &Arc<Mutex<Database>>,
        _portable_mode: bool,
        cancel_flag: Arc<AtomicBool>,
        on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
    ) -> Result<UpdateInstallResult, String> {
        let cache_dir = pkg_cache::updates_cache_dir();
        let prefs = pkg_cache::DefaultUpgradePrefs;
        let ready = pkg_cache::download_or_prepare_pkg(
            &cache_dir,
            info,
            &prefs,
            db,
            cancel_flag,
            on_progress,
        )
        .await?;

        let msg = if ready.installer_launched {
            if ready.reused_cache {
                "已复用本地缓存安装包并打开系统安装器"
            } else {
                "安装包已就绪并已打开系统安装器"
            }
        } else {
            "安装包已就绪，请点击「打开安装器 (.pkg)」继续安装"
        };

        Ok(UpdateInstallResult {
            relaunching: false,
            fallback_manual_path: Some(ready.path.clone()),
            ready_pkg: Some(ready),
            message: msg.to_string(),
        })
    }

    pub fn spawn_relaunch_self() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        let (target_path, is_bundle) = match enclosing_app_bundle(&exe) {
            Some(b) => (b, true),
            None => (exe, false),
        };
        let pid = std::process::id().to_string();
        Command::new("/bin/sh")
            .args([
                "-c",
                &relaunch_shell_cmd(is_bundle),
                "_",
                &pid,
                &target_path.to_string_lossy(),
            ])
            .spawn()
            .map_err(|e| format!("重启失败: {e}"))?;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod platform_impl {
    use super::*;
    use crate::updater::download_to_path_verified;
    use std::fs;
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    fn is_dir_writable(dir: &Path) -> bool {
        let probe = dir.join(format!(".whitepaste-wcheck-{}", uuid::Uuid::new_v4()));
        match fs::File::create(&probe) {
            Ok(_) => {
                let _ = fs::remove_file(&probe);
                true
            }
            Err(_) => false,
        }
    }

    fn verify_pe_executable(path: &Path) -> Result<(), String> {
        let meta = fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.len() < 512 * 1024 {
            return Err(format!("安装包体积异常 ({} 字节)", meta.len()));
        }
        let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
        let mut hdr = [0u8; 2];
        f.read_exact(&mut hdr).map_err(|e| e.to_string())?;
        if hdr != [b'M', b'Z'] {
            return Err("下载文件不是有效的 Windows 可执行文件".to_string());
        }
        Ok(())
    }

    fn write_and_spawn_cmd(script: &str) -> Result<(), String> {
        let bat_path =
            std::env::temp_dir().join(format!("whitepaste-relaunch-{}.cmd", uuid::Uuid::new_v4()));
        fs::write(&bat_path, script.as_bytes()).map_err(|e| e.to_string())?;
        Command::new("cmd.exe")
            .args(["/C", &bat_path.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("启动更新脚本失败: {e}"))?;
        Ok(())
    }

    fn wait_pid_cmd(pid: u32) -> String {
        format!(
            "for /L %%i in (1,1,60) do (\r\n\
               tasklist /FO CSV /NH /FI \"PID eq {pid}\" 2>nul | findstr /C:\",\\\"{pid}\\\",\" >nul || goto run\r\n\
               ping -n 2 127.0.0.1 >nul\r\n\
             )\r\n\
             :run\r\n"
        )
    }

    pub async fn install_update_and_relaunch(
        info: &UpdateInfo,
        _db: &Arc<Mutex<Database>>,
        portable_mode: bool,
        cancel_flag: Arc<AtomicBool>,
        on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
    ) -> Result<UpdateInstallResult, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_dir = exe
            .parent()
            .ok_or_else(|| "无法定位程序目录".to_string())?
            .to_path_buf();
        let pid = std::process::id();
        let stage_dir =
            std::env::temp_dir().join(format!("whitepaste-update-{}", uuid::Uuid::new_v4()));

        // Portable mode: replace exe in-place to preserve portable.flag & ./data and avoid duplicate installs.
        if portable_mode && is_dir_writable(&exe_dir) {
            if let (Some(zip_url), Some(zip_name)) = (
                info.portable_asset_url.as_deref(),
                info.portable_asset_name.as_deref(),
            ) {
                let zip_path = stage_dir.join("WhitePaste-portable.zip");
                download_to_path_verified(
                    zip_url,
                    zip_name,
                    &zip_path,
                    info.sha256_url.as_deref(),
                    cancel_flag,
                    &on_progress,
                )
                .await
                .map_err(|e| {
                    let _ = fs::remove_dir_all(&stage_dir);
                    e
                })?;

                on_progress(UpdateProgressPayload {
                    stage: "verifying".to_string(),
                    downloaded_bytes: 0,
                    total_bytes: 0,
                    percent: 90.0,
                    message: Some("正在解压并校验便携版...".to_string()),
                    saved_path: None,
                });

                let extract_dir = stage_dir.join("unpacked");
                let status = Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-Command",
                        &format!(
                            "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                            zip_path.to_string_lossy().replace('\'', "''"),
                            extract_dir.to_string_lossy().replace('\'', "''")
                        ),
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status()
                    .map_err(|e| {
                        let _ = fs::remove_dir_all(&stage_dir);
                        e.to_string()
                    })?;
                if !status.success() {
                    let _ = fs::remove_dir_all(&stage_dir);
                    return Err("解压便携版更新包失败".to_string());
                }

                let candidate = ["WhitePaste.exe", "whitepaste.exe"]
                    .iter()
                    .map(|n| extract_dir.join(n))
                    .find(|p| p.exists())
                    .ok_or_else(|| {
                        let _ = fs::remove_dir_all(&stage_dir);
                        "便携包中未找到 WhitePaste.exe".to_string()
                    })?;
                if let Err(e) = verify_pe_executable(&candidate) {
                    let _ = fs::remove_dir_all(&stage_dir);
                    return Err(e);
                }

                let staged_new = exe.with_extension(format!("new.{pid}.exe"));
                let backup = exe.with_extension(format!("old.{pid}.exe"));
                let _ = fs::remove_file(&staged_new);
                let _ = fs::remove_file(&backup);

                fs::copy(&candidate, &staged_new).map_err(|e| {
                    let _ = fs::remove_dir_all(&stage_dir);
                    e.to_string()
                })?;
                fs::rename(&exe, &backup).map_err(|e| {
                    let _ = fs::remove_file(&staged_new);
                    let _ = fs::remove_dir_all(&stage_dir);
                    e.to_string()
                })?;
                if let Err(e) = fs::rename(&staged_new, &exe) {
                    let _ = fs::rename(&backup, &exe);
                    let _ = fs::remove_file(&staged_new);
                    let _ = fs::remove_dir_all(&stage_dir);
                    return Err(format!("启用新版程序失败: {e}"));
                }

                let script = format!(
                    "@echo off\r\n{}\
                     start \"\" \"{exe}\"\r\n\
                     ping -n 2 127.0.0.1 >nul\r\n\
                     del /f /q \"{bak}\" >nul 2>&1\r\n\
                     rmdir /s /q \"{stage}\" >nul 2>&1\r\n\
                     del /f /q \"%~f0\" >nul 2>&1\r\n",
                    wait_pid_cmd(pid),
                    exe = exe.to_string_lossy(),
                    bak = backup.to_string_lossy(),
                    stage = stage_dir.to_string_lossy(),
                );
                write_and_spawn_cmd(&script)?;

                on_progress(UpdateProgressPayload {
                    stage: "done".to_string(),
                    downloaded_bytes: 0,
                    total_bytes: 0,
                    percent: 100.0,
                    message: Some("更新完成，正在重启...".to_string()),
                    saved_path: Some(exe.to_string_lossy().to_string()),
                });
                return Ok(UpdateInstallResult {
                    relaunching: true,
                    fallback_manual_path: None,
                    ready_pkg: None,
                    message: "便携版已原位替换，正在重启。".to_string(),
                });
            }
        }

        // Installer mode: silent NSIS overwrite in place (same install directory & uninstall key, zero duplicate apps).
        let setup_url = info
            .asset_url
            .as_deref()
            .ok_or_else(|| "当前版本未提供可用的 Windows 安装包".to_string())?;
        let setup_name = info
            .asset_name
            .as_deref()
            .unwrap_or("WhitePaste-setup.exe");
        let setup_path = stage_dir.join("WhitePaste-setup.exe");

        download_to_path_verified(
            setup_url,
            setup_name,
            &setup_path,
            info.sha256_url.as_deref(),
            cancel_flag,
            &on_progress,
        )
        .await
        .map_err(|e| {
            let _ = fs::remove_dir_all(&stage_dir);
            e
        })?;

        on_progress(UpdateProgressPayload {
            stage: "verifying".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 92.0,
            message: Some("正在校验安装程序...".to_string()),
            saved_path: None,
        });
        if let Err(e) = verify_pe_executable(&setup_path) {
            let _ = fs::remove_dir_all(&stage_dir);
            return Err(e);
        }

        on_progress(UpdateProgressPayload {
            stage: "installing".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 96.0,
            message: Some("正在静默覆盖安装并准备重启...".to_string()),
            saved_path: None,
        });

        let script = format!(
            "@echo off\r\n{}\
             \"{setup}\" /S /D={dir}\r\n\
             ping -n 2 127.0.0.1 >nul\r\n\
             start \"\" \"{exe}\"\r\n\
             rmdir /s /q \"{stage}\" >nul 2>&1\r\n\
             del /f /q \"%~f0\" >nul 2>&1\r\n",
            wait_pid_cmd(pid),
            setup = setup_path.to_string_lossy(),
            dir = exe_dir.to_string_lossy(),
            exe = exe.to_string_lossy(),
            stage = stage_dir.to_string_lossy(),
        );
        write_and_spawn_cmd(&script)?;

        on_progress(UpdateProgressPayload {
            stage: "done".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 100.0,
            message: Some("正在静默升级并重启...".to_string()),
            saved_path: Some(setup_path.to_string_lossy().to_string()),
        });
        Ok(UpdateInstallResult {
            relaunching: true,
            fallback_manual_path: None,
            ready_pkg: None,
            message: "正在静默覆盖更新并重启，不会产生重复软件。".to_string(),
        })
    }

    pub fn spawn_relaunch_self() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let pid = std::process::id();
        let script = format!(
            "@echo off\r\n{}\
             start \"\" \"{exe}\"\r\n\
             del /f /q \"%~f0\" >nul 2>&1\r\n",
            wait_pid_cmd(pid),
            exe = exe.to_string_lossy(),
        );
        write_and_spawn_cmd(&script)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod platform_impl {
    use super::*;
    pub async fn install_update_and_relaunch(
        _info: &UpdateInfo,
        _db: &Arc<Mutex<Database>>,
        _portable_mode: bool,
        _cancel_flag: Arc<AtomicBool>,
        _on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
    ) -> Result<UpdateInstallResult, String> {
        Err("当前平台暂不支持自动更新，请从 GitHub Releases 下载。".to_string())
    }
    pub fn spawn_relaunch_self() -> Result<(), String> {
        Ok(())
    }
}

pub use platform_impl::{install_update_and_relaunch, spawn_relaunch_self};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encloses_app_bundle_and_refreshes_launch_services_without_open_n() {
        let normal = Path::new("/Applications/WhitePaste.app/Contents/MacOS/whitepaste");
        assert_eq!(
            enclosing_app_bundle(normal),
            Some(std::path::PathBuf::from("/Applications/WhitePaste.app"))
        );
        let cmd = relaunch_shell_cmd(true);
        assert!(!cmd.contains("open -n"));
        assert!(cmd.contains("lsregister -f"));
        assert!(cmd.contains("kill -0 \"$1\""));
        assert!(cmd.contains("open \"$2\""));
    }
}
