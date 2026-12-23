use crate::models::{UpdateInfo, UpdateInstallResult, UpdateProgressPayload};
use crate::storage::db::Database;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

pub const BUNDLE_ID: &str = "com.baicai.whitepaste";

#[cfg(any(target_os = "macos", test))]
pub fn enclosing_app_bundle(exe_path: &Path) -> Option<PathBuf> {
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

/// Resolve the macOS target `.app` for in-place replacement.
/// If running from a read-only DMG volume or AppTranslocation sandbox, install into `/Applications/WhitePaste.app`
/// so we never leave two conflicting copies on the user's machine.
#[cfg(any(target_os = "macos", test))]
pub fn resolve_macos_target_app(exe_path: &Path) -> (PathBuf, bool) {
    if let Some(bundle) = enclosing_app_bundle(exe_path) {
        let s = bundle.to_string_lossy();
        if s.starts_with("/Volumes/") || s.contains("/AppTranslocation/") {
            return (PathBuf::from("/Applications/WhitePaste.app"), true);
        }
        return (bundle, true);
    }
    (exe_path.to_path_buf(), false)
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

#[cfg(any(target_os = "macos", test))]
pub fn swap_dir_atomic(new_dir: &Path, target_dir: &Path) -> Result<(), String> {
    use std::fs;
    let parent = target_dir
        .parent()
        .ok_or_else(|| "target path has no parent directory".to_string())?;
    let pid = std::process::id();
    let base_name = target_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("WhitePaste.app");
    let staged_new = parent.join(format!(".{base_name}.new.{pid}"));
    let backup = parent.join(format!(".{base_name}.old.{pid}"));
    let _ = fs::remove_dir_all(&staged_new);
    let _ = fs::remove_dir_all(&backup);

    if fs::rename(new_dir, &staged_new).is_err() {
        #[cfg(target_os = "macos")]
        {
            let status = std::process::Command::new("/usr/bin/ditto")
                .args([new_dir, &staged_new])
                .status()
                .map_err(|e| format!("复制新版应用失败: {e}"))?;
            if !status.success() {
                return Err("复制新版应用目录失败".to_string());
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            return Err("跨分区移动应用目录失败".to_string());
        }
    }

    let had_target = target_dir.exists();
    if had_target {
        if let Err(e) = fs::rename(target_dir, &backup) {
            let _ = fs::remove_dir_all(&staged_new);
            return Err(format!("备份旧版应用失败: {e}"));
        }
    }
    if let Err(e) = fs::rename(&staged_new, target_dir) {
        if had_target {
            let _ = fs::rename(&backup, target_dir);
        }
        let _ = fs::remove_dir_all(&staged_new);
        return Err(format!("启用新版应用失败: {e}"));
    }
    if had_target {
        let _ = fs::remove_dir_all(&backup);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod platform_impl {
    use super::*;
    use crate::updater::download_to_path_verified;
    use std::fs;
    use std::process::Command;

    const LSREGISTER_PATH: &str =
        "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";

    fn unregister_ls_path(path: &Path) {
        let _ = Command::new(LSREGISTER_PATH)
            .args(["-u"])
            .arg(path)
            .status();
    }

    fn cleanup_stage_dir(stage_dir: &Path) {
        let unpacked_app = stage_dir.join("unpacked").join("WhitePaste.app");
        if unpacked_app.exists() {
            unregister_ls_path(&unpacked_app);
        }
        let _ = fs::remove_dir_all(stage_dir);
    }

    struct DmgMountGuard(PathBuf);

    impl Drop for DmgMountGuard {
        fn drop(&mut self) {
            let mounted_app = self.0.join("WhitePaste.app");
            if mounted_app.exists() {
                unregister_ls_path(&mounted_app);
            }
            let _ = Command::new("/usr/bin/hdiutil")
                .args(["detach", "-force", "-quiet"])
                .arg(&self.0)
                .status();
            let _ = fs::remove_dir_all(&self.0);
        }
    }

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

    fn find_app_bundle(root: &Path) -> Result<PathBuf, String> {
        let direct = root.join("WhitePaste.app");
        if direct.join("Contents/MacOS/whitepaste").exists()
            || direct.join("Contents/MacOS/WhitePaste").exists()
        {
            return Ok(direct);
        }
        let entries = fs::read_dir(root).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("app"))
                    .unwrap_or(false)
            {
                if p.join("Contents/MacOS/whitepaste").exists()
                    || p.join("Contents/MacOS/WhitePaste").exists()
                {
                    return Ok(p);
                }
            }
        }
        Err("安装包内未找到完整的 WhitePaste.app".to_string())
    }

    fn extract_update_app(archive: &Path, extract_dir: &Path) -> Result<PathBuf, String> {
        fs::create_dir_all(extract_dir).map_err(|e| e.to_string())?;
        let lower = archive
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if lower == "zip" {
            let out = Command::new("/usr/bin/ditto")
                .args(["-x", "-k"])
                .arg(archive)
                .arg(extract_dir)
                .output()
                .map_err(|e| format!("解压 ZIP 失败: {e}"))?;
            if !out.status.success() {
                return Err(format!(
                    "解压 ZIP 失败: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
            return find_app_bundle(extract_dir);
        }

        let mnt_dir =
            std::env::temp_dir().join(format!("whitepaste-dmg-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&mnt_dir).map_err(|e| e.to_string())?;
        let _guard = DmgMountGuard(mnt_dir.clone());
        let attach = Command::new("/usr/bin/hdiutil")
            .args(["attach", "-nobrowse", "-readonly", "-quiet", "-mountpoint"])
            .arg(&mnt_dir)
            .arg(archive)
            .output()
            .map_err(|e| format!("挂载 DMG 失败: {e}"))?;
        if !attach.status.success() {
            return Err(format!(
                "挂载 DMG 失败: {}",
                String::from_utf8_lossy(&attach.stderr).trim()
            ));
        }
        let app_src = find_app_bundle(&mnt_dir)?;
        let dst = extract_dir.join(
            app_src
                .file_name()
                .unwrap_or_else(|| std::ffi::OsStr::new("WhitePaste.app")),
        );
        let cp = Command::new("/usr/bin/ditto")
            .arg(&app_src)
            .arg(&dst)
            .output()
            .map_err(|e| format!("复制应用包失败: {e}"))?;
        if !cp.status.success() {
            return Err(format!(
                "复制应用包失败: {}",
                String::from_utf8_lossy(&cp.stderr).trim()
            ));
        }
        Ok(dst)
    }

    fn read_bundle_short_version(app_path: &Path) -> Option<String> {
        let plist = fs::read_to_string(app_path.join("Contents/Info.plist")).ok()?;
        let marker = "<key>CFBundleShortVersionString</key>";
        let after_key = plist.split_once(marker)?.1;
        let after_open = after_key.split_once("<string>")?.1;
        let ver = after_open.split_once("</string>")?.0.trim();
        let clean = ver.trim_start_matches(['v', 'V']);
        if clean.is_empty() {
            None
        } else {
            Some(clean.to_string())
        }
    }

    fn verify_bundle_identity_and_signature(app_path: &Path) -> Result<(), String> {
        let plist = fs::read_to_string(app_path.join("Contents/Info.plist"))
            .map_err(|e| format!("无法读取 Info.plist: {e}"))?;
        if !plist.contains(BUNDLE_ID) {
            return Err(format!("安装包标识不匹配（期望 {BUNDLE_ID}）"));
        }
        let sig = Command::new("/usr/bin/codesign")
            .args(["--verify", "--deep", "--strict"])
            .arg(app_path)
            .output()
            .map_err(|e| format!("调用 codesign 校验失败: {e}"))?;
        if !sig.status.success() {
            return Err(format!(
                "新版应用签名校验失败: {}",
                String::from_utf8_lossy(&sig.stderr).trim()
            ));
        }
        let _ = Command::new("/usr/bin/xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(app_path)
            .status();
        Ok(())
    }

    fn sh_quote(s: &Path) -> String {
        let raw = s.to_string_lossy();
        format!("'{}'", raw.replace('\'', "'\\''"))
    }

    fn apply_bundle_with_admin(new_app: &Path, target_app: &Path, stage_dir: &Path) -> Result<(), String> {
        let script = format!(
            "set -e; target={t}; new={n}; stage={s}; bak=\"${{target}}.old.$$\"; rm -rf \"$bak\"; \
             if [ -e \"$target\" ]; then mv \"$target\" \"$bak\"; fi; \
             if ! /usr/bin/ditto \"$new\" \"$target\"; then rm -rf \"$target\"; [ -e \"$bak\" ] && mv \"$bak\" \"$target\"; exit 1; fi; \
             rm -rf \"$bak\" \"$stage\"; touch \"$target\"",
            t = sh_quote(target_app),
            n = sh_quote(new_app),
            s = sh_quote(stage_dir),
        );
        let escaped = script.replace('\\', "\\\\").replace('"', "\\\"");
        let osa = format!("do shell script \"{escaped}\" with administrator privileges");
        let out = Command::new("/usr/bin/osascript")
            .args(["-e", &osa])
            .output()
            .map_err(|e| format!("调用管理员授权失败: {e}"))?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if msg.is_empty() {
                "管理员授权已取消或失败".to_string()
            } else {
                format!("管理员授权安装失败: {msg}")
            });
        }
        Ok(())
    }

    pub async fn install_update_and_relaunch(
        info: &UpdateInfo,
        db: &Arc<Mutex<Database>>,
        _portable_mode: bool,
        cancel_flag: Arc<AtomicBool>,
        on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
    ) -> Result<UpdateInstallResult, String> {
        let asset_url = info
            .asset_url
            .as_deref()
            .ok_or_else(|| "当前版本未提供可用的 macOS 安装包".to_string())?;
        let asset_name = info
            .asset_name
            .as_deref()
            .unwrap_or("WhitePaste-update.dmg");

        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe = fs::canonicalize(&exe).unwrap_or(exe);
        let (target_path, is_bundle) = resolve_macos_target_app(&exe);

        let stage_dir =
            std::env::temp_dir().join(format!("whitepaste-update-{}", uuid::Uuid::new_v4()));
        let ext = if asset_name.to_lowercase().ends_with(".zip") {
            "zip"
        } else {
            "dmg"
        };
        let archive_path = stage_dir.join(format!("WhitePaste-update.{ext}"));

        let download_res = download_to_path_verified(
            asset_url,
            asset_name,
            &archive_path,
            info.sha256_url.as_deref(),
            cancel_flag,
            &on_progress,
        )
        .await;
        if let Err(e) = download_res {
            cleanup_stage_dir(&stage_dir);
            return Err(e);
        }

        on_progress(UpdateProgressPayload {
            stage: "verifying".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 90.0,
            message: Some("正在解包并校验应用签名...".to_string()),
            saved_path: None,
        });

        let extract_dir = stage_dir.join("unpacked");
        let new_app = match extract_update_app(&archive_path, &extract_dir) {
            Ok(p) => p,
            Err(e) => {
                cleanup_stage_dir(&stage_dir);
                return Err(e);
            }
        };

        if let Err(e) = verify_bundle_identity_and_signature(&new_app) {
            cleanup_stage_dir(&stage_dir);
            return Err(e);
        }

        on_progress(UpdateProgressPayload {
            stage: "installing".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 96.0,
            message: Some("正在原位替换 WhitePaste...".to_string()),
            saved_path: None,
        });

        // Mark pending post-update permission check BEFORE replacing so the relaunched version knows to guide the user if TCC becomes stale.
        if let Ok(guard) = db.lock() {
            let _ = guard.set_meta("post_update_pending", "1");
            let _ = guard.set_meta("perm_upgrade_prompted_sha256", "");
        }

        let target_parent = target_path
            .parent()
            .ok_or_else(|| "无法定位目标安装目录".to_string())?;
        if !target_parent.exists() {
            let _ = fs::create_dir_all(target_parent);
        }

        let replace_res = if is_bundle {
            if is_dir_writable(target_parent) {
                let r = swap_dir_atomic(&new_app, &target_path);
                if r.is_ok() {
                    let _ = Command::new("/usr/bin/touch").arg(&target_path).status();
                    cleanup_stage_dir(&stage_dir);
                    Ok(())
                } else {
                    // macOS App Management TCC can block direct writes despite POSIX write probe.
                    unregister_ls_path(&new_app);
                    apply_bundle_with_admin(&new_app, &target_path, &stage_dir)
                        .map_err(|ae| format!("直接替换失败 ({})；{ae}", r.unwrap_err()))
                }
            } else {
                unregister_ls_path(&new_app);
                apply_bundle_with_admin(&new_app, &target_path, &stage_dir)
            }
        } else {
            let new_bin = if new_app.join("Contents/MacOS/whitepaste").exists() {
                new_app.join("Contents/MacOS/whitepaste")
            } else {
                new_app.join("Contents/MacOS/WhitePaste")
            };
            let bak = target_path.with_extension("old");
            let _ = fs::remove_file(&bak);
            let r = fs::rename(&target_path, &bak)
                .and_then(|_| fs::copy(&new_bin, &target_path).map(|_| ()))
                .map_err(|e| {
                    if bak.exists() && !target_path.exists() {
                        let _ = fs::rename(&bak, &target_path);
                    }
                    e.to_string()
                });
            let _ = fs::remove_file(&bak);
            cleanup_stage_dir(&stage_dir);
            r
        };

        if let Err(e) = replace_res {
            cleanup_stage_dir(&stage_dir);
            if let Ok(guard) = db.lock() {
                let _ = guard.set_meta("post_update_pending", "");
            }
            return Err(e);
        }

        if is_bundle {
            let expected_ver = info.latest_version.trim().trim_start_matches(['v', 'V']);
            if !expected_ver.is_empty() {
                if let Some(disk_ver) = read_bundle_short_version(&target_path) {
                    if disk_ver != expected_ver {
                        if let Ok(guard) = db.lock() {
                            let _ = guard.set_meta("post_update_pending", "");
                        }
                        return Err(format!(
                            "磁盘应用版本校验未通过（期望 v{expected_ver}，实际 v{disk_ver}），已保留当前进程。"
                        ));
                    }
                }
            }
        }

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
            .map_err(|e| format!("启动新版应用失败: {e}"))?;

        on_progress(UpdateProgressPayload {
            stage: "done".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 100.0,
            message: Some("更新完成，正在重启...".to_string()),
            saved_path: Some(target_path.to_string_lossy().to_string()),
        });

        Ok(UpdateInstallResult {
            relaunching: true,
            fallback_manual_path: None,
            message: "已原位替换完成，正在单实例重启。".to_string(),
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
        Err("当前平台暂不支持自动原位更新，请从 GitHub Releases 下载。".to_string())
    }
    pub fn spawn_relaunch_self() -> Result<(), String> {
        Ok(())
    }
}

pub use platform_impl::{install_update_and_relaunch, spawn_relaunch_self};

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn resolves_macos_app_bundle_and_avoids_dmg_or_translocation_duplicates() {
        let normal = Path::new("/Applications/WhitePaste.app/Contents/MacOS/whitepaste");
        assert_eq!(
            enclosing_app_bundle(normal),
            Some(PathBuf::from("/Applications/WhitePaste.app"))
        );
        assert_eq!(
            resolve_macos_target_app(normal),
            (PathBuf::from("/Applications/WhitePaste.app"), true)
        );

        let from_dmg = Path::new("/Volumes/WhitePaste/WhitePaste.app/Contents/MacOS/whitepaste");
        assert_eq!(
            resolve_macos_target_app(from_dmg),
            (PathBuf::from("/Applications/WhitePaste.app"), true)
        );

        let translocated = Path::new(
            "/private/var/folders/xx/T/AppTranslocation/ABC/d/WhitePaste.app/Contents/MacOS/whitepaste",
        );
        assert_eq!(
            resolve_macos_target_app(translocated),
            (PathBuf::from("/Applications/WhitePaste.app"), true)
        );
    }

    #[test]
    fn relaunch_command_never_uses_open_n_and_refreshes_launch_services() {
        let cmd = relaunch_shell_cmd(true);
        assert!(!cmd.contains("open -n"));
        assert!(cmd.contains("lsregister -f"));
        assert!(cmd.contains("kill -0 \"$1\""));
        assert!(cmd.contains("open \"$2\""));
    }

    #[test]
    fn swap_dir_atomic_replaces_in_place_without_leftovers() {
        let root = std::env::temp_dir().join(format!("whitepaste-swap-{}", uuid::Uuid::new_v4()));
        let target = root.join("WhitePaste.app");
        let incoming = root.join("stage").join("WhitePaste.app");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&incoming).unwrap();
        fs::write(target.join("ver.txt"), b"1.0.0").unwrap();
        fs::write(incoming.join("ver.txt"), b"1.1.0").unwrap();

        swap_dir_atomic(&incoming, &target).unwrap();
        assert_eq!(fs::read_to_string(target.join("ver.txt")).unwrap(), "1.1.0");

        let names: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains("WhitePaste.app"))
            .collect();
        assert_eq!(names, vec!["WhitePaste.app".to_string()]);

        let _ = fs::remove_dir_all(&root);
    }
}
