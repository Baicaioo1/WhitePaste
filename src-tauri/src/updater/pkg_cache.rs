#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
use crate::models::{
    CachedPkgFile, DeletePkgResult, PkgCleanupState, ReadyPkgInfo, UpdateInfo,
    UpdateProgressPayload,
};
use crate::storage::db::Database;
use crate::storage::paths::atomic_write;
use futures_util::StreamExt;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use tokio::io::AsyncWriteExt;

pub const BUNDLE_ID: &str = "com.baicai.whitepaste";
pub const CACHE_META_FILE: &str = "cache_meta.json";
pub const KEY_PENDING_UPGRADE_VERSION: &str = "WhitePastePendingUpgradeVersion";
pub const KEY_IGNORED_CLEANUP_FILES: &str = "WhitePasteIgnoredCleanupPkgNames";
pub const KEY_LAST_LAUNCHED_VERSION: &str = "WhitePasteLastLaunchedVersion";
const XAR_MAGIC: &[u8; 4] = b"xar!";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheMeta {
    pub version: String,
    pub filename: String,
    pub size: u64,
    pub sha256: String,
}

/// Application-owned update cache directory (`~/Library/Caches/com.baicai.whitepaste/Updates/` on macOS).
/// Never uses or scans `~/Downloads` so macOS never prompts for Downloads folder privacy permission.
pub fn updates_cache_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let base = dirs::cache_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join("Library").join("Caches")))
            .unwrap_or_else(std::env::temp_dir);
        base.join(BUNDLE_ID).join("Updates")
    }
    #[cfg(not(target_os = "macos"))]
    {
        let base = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
        base.join("WhitePaste").join("Updates")
    }
}

pub fn normalize_version(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

pub fn is_version_lte(candidate: &str, current: &str) -> bool {
    super::compare_versions(candidate, current) != Ordering::Greater
}

pub fn extract_version_from_pkg_name(filename: &str) -> Option<String> {
    let re = Regex::new(r"(?i)v?(\d+\.\d+\.\d+)").ok()?;
    let caps = re.captures(filename)?;
    Some(caps.get(1)?.as_str().to_string())
}

pub fn read_cache_meta(dir: &Path) -> Option<CacheMeta> {
    let raw = fs::read_to_string(dir.join(CACHE_META_FILE)).ok()?;
    serde_json::from_str::<CacheMeta>(&raw).ok()
}

pub fn write_cache_meta(dir: &Path, meta: &CacheMeta) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(meta).map_err(|e| e.to_string())?;
    atomic_write(&dir.join(CACHE_META_FILE), &bytes).map_err(|e| e.to_string())
}

pub fn verify_xar_header(path: &Path) -> Result<(), String> {
    let mut f = File::open(path).map_err(|e| format!("无法打开安装包进行校验: {e}"))?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic)
        .map_err(|_| "安装包文件过小或已损坏（缺少 xar! 文件头）".to_string())?;
    if &magic != XAR_MAGIC {
        return Err("安装包格式无效：缺少 xar! 文件头".to_string());
    }
    Ok(())
}

pub fn compute_file_sha256_and_size(path: &Path) -> Result<(u64, String), String> {
    let mut f = File::open(path).map_err(|e| format!("无法读取安装包: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, hex::encode(hasher.finalize())))
}

pub fn verify_pkg_file(
    path: &Path,
    expected_size: Option<u64>,
    expected_sha256: Option<&str>,
) -> Result<(u64, String), String> {
    let meta = fs::metadata(path).map_err(|e| format!("安装包不存在或无法访问: {e}"))?;
    if !meta.is_file() {
        return Err("安装包路径不是有效文件".to_string());
    }
    let size = meta.len();
    if size < 4 {
        return Err("安装包体积异常（小于 4 字节）".to_string());
    }
    if let Some(exp_sz) = expected_size.filter(|&n| n > 0) {
        if size != exp_sz {
            return Err(format!(
                "安装包大小校验失败（期望 {exp_sz} 字节，实际 {size} 字节）"
            ));
        }
    }
    verify_xar_header(path)?;
    let (actual_size, actual_sha) = compute_file_sha256_and_size(path)?;
    if actual_size != size {
        return Err("安装包读取大小不一致，文件可能正在被修改".to_string());
    }
    if let Some(exp_sha) = expected_sha256.map(str::trim).filter(|s| !s.is_empty()) {
        if !actual_sha.eq_ignore_ascii_case(exp_sha) {
            return Err("安装包 SHA-256 校验不匹配".to_string());
        }
    }
    Ok((actual_size, actual_sha))
}

pub fn try_reuse_cached_pkg(
    dir: &Path,
    target_version: &str,
    expected_filename: &str,
    remote_size: Option<u64>,
    remote_sha256: Option<&str>,
) -> Option<ReadyPkgInfo> {
    let meta = read_cache_meta(dir)?;
    let norm_target = normalize_version(target_version);
    if normalize_version(&meta.version) != norm_target || meta.filename != expected_filename {
        return None;
    }
    if let Some(rs) = remote_size.filter(|&n| n > 0) {
        if meta.size != rs {
            return None;
        }
    }
    if let Some(rsha) = remote_sha256.map(str::trim).filter(|s| !s.is_empty()) {
        if !meta.sha256.eq_ignore_ascii_case(rsha) {
            return None;
        }
    }
    let pkg_path = dir.join(&meta.filename);
    let (size, sha256) =
        verify_pkg_file(&pkg_path, Some(meta.size), Some(&meta.sha256)).ok()?;
    Some(ReadyPkgInfo {
        version: norm_target,
        filename: meta.filename,
        path: pkg_path.to_string_lossy().to_string(),
        size,
        sha256,
        reused_cache: true,
        installer_launched: false,
    })
}

pub trait UpgradePrefs: Send + Sync {
    fn get_pending_upgrade_version(&self) -> Option<String>;
    fn set_pending_upgrade_version(&self, version: &str);
    fn clear_pending_upgrade_version(&self);

    fn get_ignored_cleanup_files(&self) -> Vec<String>;
    fn set_ignored_cleanup_files(&self, files: &[String]);
    fn clear_ignored_cleanup_files(&self);

    fn get_last_launched_version(&self) -> Option<String>;
    fn set_last_launched_version(&self, version: &str);
}

#[cfg(target_os = "macos")]
pub struct DefaultUpgradePrefs;

#[cfg(target_os = "macos")]
impl DefaultUpgradePrefs {
    fn get_string(key: &str) -> Option<String> {
        use objc2_foundation::{NSString, NSUserDefaults};
        let defaults = NSUserDefaults::standardUserDefaults();
        let ns_key = NSString::from_str(key);
        defaults.stringForKey(&ns_key).map(|s| s.to_string())
    }

    fn set_string(key: &str, value: &str) {
        use objc2::runtime::AnyObject;
        use objc2_foundation::{NSString, NSUserDefaults};
        let defaults = NSUserDefaults::standardUserDefaults();
        let ns_key = NSString::from_str(key);
        let ns_val = NSString::from_str(value);
        unsafe {
            let obj: &AnyObject = &*(&*ns_val as *const NSString as *const AnyObject);
            defaults.setObject_forKey(Some(obj), &ns_key);
        }
    }

    fn remove_key(key: &str) {
        use objc2_foundation::{NSString, NSUserDefaults};
        let defaults = NSUserDefaults::standardUserDefaults();
        let ns_key = NSString::from_str(key);
        defaults.removeObjectForKey(&ns_key);
    }
}

#[cfg(target_os = "macos")]
impl UpgradePrefs for DefaultUpgradePrefs {
    fn get_pending_upgrade_version(&self) -> Option<String> {
        Self::get_string(KEY_PENDING_UPGRADE_VERSION)
    }

    fn set_pending_upgrade_version(&self, version: &str) {
        Self::set_string(KEY_PENDING_UPGRADE_VERSION, version);
    }

    fn clear_pending_upgrade_version(&self) {
        Self::remove_key(KEY_PENDING_UPGRADE_VERSION);
    }

    fn get_ignored_cleanup_files(&self) -> Vec<String> {
        use objc2_foundation::{NSString, NSUserDefaults};
        let defaults = NSUserDefaults::standardUserDefaults();
        let ns_key = NSString::from_str(KEY_IGNORED_CLEANUP_FILES);
        let Some(arr) = defaults.stringArrayForKey(&ns_key) else {
            return Vec::new();
        };
        (0..arr.count())
            .map(|i| arr.objectAtIndex(i).to_string())
            .collect()
    }

    fn set_ignored_cleanup_files(&self, files: &[String]) {
        use objc2::rc::Retained;
        use objc2::runtime::AnyObject;
        use objc2_foundation::{NSArray, NSString, NSUserDefaults};
        let defaults = NSUserDefaults::standardUserDefaults();
        let ns_key = NSString::from_str(KEY_IGNORED_CLEANUP_FILES);
        let ns_items: Vec<Retained<NSString>> =
            files.iter().map(|s| NSString::from_str(s)).collect();
        let ns_arr = NSArray::from_retained_slice(&ns_items);
        unsafe {
            let obj: &AnyObject = &*(&*ns_arr as *const NSArray<NSString> as *const AnyObject);
            defaults.setObject_forKey(Some(obj), &ns_key);
        }
    }

    fn clear_ignored_cleanup_files(&self) {
        Self::remove_key(KEY_IGNORED_CLEANUP_FILES);
    }

    fn get_last_launched_version(&self) -> Option<String> {
        Self::get_string(KEY_LAST_LAUNCHED_VERSION)
    }

    fn set_last_launched_version(&self, version: &str) {
        Self::set_string(KEY_LAST_LAUNCHED_VERSION, version);
    }
}

#[cfg(not(target_os = "macos"))]
pub struct DefaultUpgradePrefs;

#[cfg(not(target_os = "macos"))]
impl UpgradePrefs for DefaultUpgradePrefs {
    fn get_pending_upgrade_version(&self) -> Option<String> {
        None
    }
    fn set_pending_upgrade_version(&self, _version: &str) {}
    fn clear_pending_upgrade_version(&self) {}
    fn get_ignored_cleanup_files(&self) -> Vec<String> {
        Vec::new()
    }
    fn set_ignored_cleanup_files(&self, _files: &[String]) {}
    fn clear_ignored_cleanup_files(&self) {}
    fn get_last_launched_version(&self) -> Option<String> {
        None
    }
    fn set_last_launched_version(&self, _version: &str) {}
}

pub fn remove_quarantine_xattr(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/xattr")
            .args(["-d", "com.apple.quarantine"])
            .arg(path)
            .status();
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
    }
}

pub fn open_with_macos_installer(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err("安装包文件不存在或已被删除".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("/usr/bin/open")
            .args(["-a", "/System/Library/CoreServices/Installer.app"])
            .arg(path)
            .status()
            .map_err(|e| format!("无法拉起系统安装器: {e}"))?;
        if !status.success() {
            return Err("系统安装器启动失败，请点击「在访达中显示」后双击打开安装包。".to_string());
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("当前系统不支持 macOS 安装器".to_string())
    }
}

pub fn reveal_in_finder(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err("文件或目录不存在".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let mut cmd = std::process::Command::new("/usr/bin/open");
        if path.is_file() {
            cmd.arg("-R").arg(path);
        } else {
            cmd.arg(path);
        }
        let status = cmd.status().map_err(|e| format!("无法打开访达: {e}"))?;
        if !status.success() {
            return Err("打开访达失败".to_string());
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let arg = if path.is_file() {
            format!("/select,{}", path.to_string_lossy())
        } else {
            path.to_string_lossy().to_string()
        };
        std::process::Command::new("explorer.exe")
            .arg(arg)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法打开文件资源管理器: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Ok(())
    }
}

/// Validate that a caller-provided path lives inside the app's own `Updates` cache directory.
pub fn validate_cache_child_path(raw: &str, require_pkg: bool) -> Result<PathBuf, String> {
    let dir = updates_cache_dir();
    let canon_dir = fs::canonicalize(&dir).map_err(|_| "更新缓存目录不存在".to_string())?;
    let canon_target = fs::canonicalize(Path::new(raw)).map_err(|_| "目标文件不存在".to_string())?;
    if !canon_target.starts_with(&canon_dir) {
        return Err("拒绝访问缓存目录之外的路径".to_string());
    }
    if require_pkg {
        let is_pkg = canon_target
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("pkg"))
            .unwrap_or(false);
        if !is_pkg || !canon_target.is_file() {
            return Err("目标不是有效的 .pkg 安装包".to_string());
        }
    }
    Ok(canon_target)
}

fn is_temp_clutter(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".part") || lower.ends_with(".wppart") || lower.ends_with(".tmp")
}

fn remove_temp_files(dir: &Path) -> (usize, u64, Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0, Vec::new());
    };
    let mut count = 0usize;
    let mut freed = 0u64;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if is_temp_clutter(&name) {
            let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&p).is_ok() {
                count += 1;
                freed += sz;
                names.push(name);
            }
        }
    }
    (count, freed, names)
}

fn list_obsolete_pkg_files(dir: &Path, current_version: &str) -> Vec<CachedPkgFile> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let cache_meta = read_cache_meta(dir);
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.to_lowercase().ends_with(".pkg") {
            continue;
        }
        let ver = cache_meta
            .as_ref()
            .filter(|m| m.filename == name)
            .map(|m| normalize_version(&m.version))
            .or_else(|| extract_version_from_pkg_name(&name));
        let Some(ver) = ver else {
            continue;
        };
        if is_version_lte(&ver, current_version) {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            files.push(CachedPkgFile {
                filename: name,
                path: p.to_string_lossy().to_string(),
                version: ver,
                size,
            });
        }
    }
    files.sort_by(|a, b| a.filename.cmp(&b.filename));
    files
}

/// Download `.pkg` to the app-owned cache directory (or reuse validated cache),
/// verify size + `xar!` header + remote SHA-256 (when available), atomically rename,
/// write `cache_meta.json`, strip quarantine, record pending upgrade version in UserDefaults,
/// and launch macOS native `/System/Library/CoreServices/Installer.app`.
pub async fn download_or_prepare_pkg(
    dir: &Path,
    info: &UpdateInfo,
    prefs: &dyn UpgradePrefs,
    db: &Arc<Mutex<Database>>,
    cancel_flag: Arc<AtomicBool>,
    on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
) -> Result<ReadyPkgInfo, String> {
    let asset_url = info
        .asset_url
        .as_deref()
        .ok_or_else(|| "当前版本未提供可用的 macOS .pkg 安装包".to_string())?;
    let asset_name = info
        .asset_name
        .as_deref()
        .ok_or_else(|| "缺少安装包文件名".to_string())?;
    if !asset_name.to_lowercase().ends_with(".pkg") {
        return Err("当前版本未附带 .pkg 安装包，请在 GitHub Release 页面手动下载。".to_string());
    }
    if !super::is_trusted_download_url(asset_url) {
        return Err("更新下载地址不受信任，已中止下载。".to_string());
    }
    let safe_name = Path::new(asset_name)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "安装包文件名无效".to_string())?
        .to_string();
    let target_ver = normalize_version(&info.latest_version);

    fs::create_dir_all(dir).map_err(|e| format!("无法创建更新缓存目录: {e}"))?;

    let client = reqwest::Client::builder()
        .user_agent("WhitePaste-Updater/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    // Fail closed: require a trusted SHA-256 manifest URL and matching entry before cache reuse,
    // quarantine removal, or launching Installer.app.
    let sums_url = info
        .sha256_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "更新缺少 SHA-256 校验清单地址，已中止安装。".to_string())?;
    if !super::is_trusted_download_url(sums_url) {
        return Err("SHA-256 校验地址不受信任，已中止下载。".to_string());
    }
    on_progress(UpdateProgressPayload {
        stage: "verifying".to_string(),
        downloaded_bytes: 0,
        total_bytes: 0,
        percent: 2.0,
        message: Some("正在获取 SHA-256 校验信息...".to_string()),
        saved_path: None,
    });
    let sums_resp = client
        .get(sums_url)
        .send()
        .await
        .map_err(|e| format!("无法获取 SHA-256 校验清单，已中止下载: {e}"))?;
    if !sums_resp.status().is_success() {
        return Err(format!(
            "SHA-256 校验清单请求失败 (HTTP {})，已中止下载。",
            sums_resp.status()
        ));
    }
    let sums_text = sums_resp
        .text()
        .await
        .map_err(|e| format!("读取 SHA-256 校验清单失败: {e}"))?;
    let expected_sha = super::parse_sha256_manifest(&sums_text, &safe_name)
        .ok_or_else(|| format!("SHA-256 校验清单中未找到 {safe_name}，已中止下载。"))?;
    let remote_sha256: Option<String> = Some(expected_sha);

    // Reuse cached .pkg if version, filename, size, xar! header, and SHA-256 all pass.
    let mut ready = if let Some(cached) = try_reuse_cached_pkg(
        dir,
        &target_ver,
        &safe_name,
        info.asset_size,
        remote_sha256.as_deref(),
    ) {
        on_progress(UpdateProgressPayload {
            stage: "verifying".to_string(),
            downloaded_bytes: cached.size,
            total_bytes: cached.size,
            percent: 96.0,
            message: Some("已复用本地校验通过的缓存安装包".to_string()),
            saved_path: Some(cached.path.clone()),
        });
        cached
    } else {
        let pkg_path = dir.join(&safe_name);
        let part_path = dir.join(format!("{safe_name}.part"));

        let resp = client
            .get(asset_url)
            .send()
            .await
            .map_err(|e| format!("下载安装包失败: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("下载安装包失败 (HTTP {})", resp.status()));
        }
        let expected_size = resp.content_length().or(info.asset_size);
        let mut file = tokio::fs::File::create(&part_path)
            .await
            .map_err(|e| format!("创建临时下载文件失败: {e}"))?;
        let mut stream = resp.bytes_stream();
        let mut downloaded = 0u64;

        while let Some(chunk) = stream.next().await {
            if cancel_flag.load(AtomicOrdering::Relaxed) {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err("cancelled".to_string());
            }
            let bytes = match chunk {
                Ok(b) => b,
                Err(e) => {
                    drop(file);
                    let _ = tokio::fs::remove_file(&part_path).await;
                    return Err(format!("下载中断: {e}"));
                }
            };
            if let Err(e) = file.write_all(&bytes).await {
                drop(file);
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(format!("写入临时文件失败: {e}"));
            }
            downloaded += bytes.len() as u64;
            let total_for_pct = expected_size.unwrap_or(0);
            let percent = if total_for_pct > 0 {
                ((downloaded as f64 / total_for_pct as f64) * 88.0).min(88.0)
            } else {
                0.0
            };
            on_progress(UpdateProgressPayload {
                stage: "downloading".to_string(),
                downloaded_bytes: downloaded,
                total_bytes: total_for_pct,
                percent,
                message: Some("正在下载 .pkg 安装包...".to_string()),
                saved_path: None,
            });
        }
        if let Err(e) = file.flush().await {
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(e.to_string());
        }
        if let Err(e) = file.sync_all().await {
            let _ = tokio::fs::remove_file(&part_path).await;
            return Err(e.to_string());
        }
        drop(file);

        on_progress(UpdateProgressPayload {
            stage: "verifying".to_string(),
            downloaded_bytes: downloaded,
            total_bytes: expected_size.unwrap_or(downloaded),
            percent: 92.0,
            message: Some("正在校验安装包大小、xar! 文件头与 SHA-256...".to_string()),
            saved_path: None,
        });

        let (verified_size, verified_sha) = match verify_pkg_file(
            &part_path,
            expected_size,
            remote_sha256.as_deref(),
        ) {
            Ok(v) => v,
            Err(e) => {
                let _ = tokio::fs::remove_file(&part_path).await;
                return Err(e);
            }
        };

        if pkg_path.exists() {
            let _ = tokio::fs::remove_file(&pkg_path).await;
        }
        tokio::fs::rename(&part_path, &pkg_path)
            .await
            .map_err(|e| {
                let _ = fs::remove_file(&part_path);
                format!("保存安装包失败: {e}")
            })?;

        write_cache_meta(
            dir,
            &CacheMeta {
                version: target_ver.clone(),
                filename: safe_name.clone(),
                size: verified_size,
                sha256: verified_sha.clone(),
            },
        )?;

        ReadyPkgInfo {
            version: target_ver.clone(),
            filename: safe_name,
            path: pkg_path.to_string_lossy().to_string(),
            size: verified_size,
            sha256: verified_sha,
            reused_cache: false,
            installer_launched: false,
        }
    };

    let pkg_path = PathBuf::from(&ready.path);
    remove_quarantine_xattr(&pkg_path);
    prefs.set_pending_upgrade_version(&target_ver);
    if let Ok(guard) = db.lock() {
        let _ = guard.set_meta("post_update_pending", "1");
        let _ = guard.set_meta("perm_upgrade_prompted_sha256", "");
    }

    ready.installer_launched = open_with_macos_installer(&pkg_path).is_ok();
    on_progress(UpdateProgressPayload {
        stage: "ready".to_string(),
        downloaded_bytes: ready.size,
        total_bytes: ready.size,
        percent: 100.0,
        message: Some(if ready.reused_cache {
            "已复用本地缓存安装包并打开系统安装器".to_string()
        } else {
            "安装包已就绪，已打开系统安装器".to_string()
        }),
        saved_path: Some(ready.path.clone()),
    });
    Ok(ready)
}

/// Entry 1: Immediately delete a downloaded ready `.pkg`, any `.part` temp files, and associated `cache_meta.json`.
pub fn delete_ready_pkg(
    dir: &Path,
    filename: &str,
    prefs: &dyn UpgradePrefs,
    db: &Arc<Mutex<Database>>,
) -> Result<DeletePkgResult, String> {
    let safe_name = Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "无效的安装包文件名".to_string())?;
    let mut deleted_count = 0usize;
    let mut freed_bytes = 0u64;
    let mut deleted_files = Vec::new();

    let pkg_path = dir.join(safe_name);
    if pkg_path.is_file() {
        let sz = fs::metadata(&pkg_path).map(|m| m.len()).unwrap_or(0);
        fs::remove_file(&pkg_path).map_err(|e| format!("删除安装包失败: {e}"))?;
        deleted_count += 1;
        freed_bytes += sz;
        deleted_files.push(safe_name.to_string());
    }

    let (tmp_count, tmp_bytes, tmp_names) = remove_temp_files(dir);
    deleted_count += tmp_count;
    freed_bytes += tmp_bytes;
    deleted_files.extend(tmp_names);

    let meta_path = dir.join(CACHE_META_FILE);
    if meta_path.is_file() {
        let should_remove_meta = read_cache_meta(dir)
            .map(|m| m.filename == safe_name || !dir.join(&m.filename).is_file())
            .unwrap_or(true);
        if should_remove_meta {
            let sz = fs::metadata(&meta_path).map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&meta_path).is_ok() {
                freed_bytes += sz;
            }
        }
    }

    prefs.clear_pending_upgrade_version();
    if let Ok(guard) = db.lock() {
        let _ = guard.set_meta("post_update_pending", "");
    }

    Ok(DeletePkgResult {
        deleted_count,
        freed_bytes,
        deleted_files,
    })
}

/// Entry 2 (on launch or manual up-to-date check): clean `.part`/`.tmp` clutter while preserving
/// downloaded `.pkg` files whose version `<= current_version` for explicit user cleanup prompt.
pub fn inspect_and_cleanup_on_launch(
    dir: &Path,
    current_version: &str,
    prefs: &dyn UpgradePrefs,
) -> PkgCleanupState {
    let norm_current = normalize_version(current_version);
    let (cleaned_temp_count, _, _) = remove_temp_files(dir);

    // Reset ignored cleanup list whenever app upgrades to a different version.
    let last_ver = prefs.get_last_launched_version();
    if last_ver.as_deref().map(normalize_version).as_deref() != Some(norm_current.as_str()) {
        if last_ver.is_some() {
            prefs.clear_ignored_cleanup_files();
        }
        prefs.set_last_launched_version(&norm_current);
    }

    let mut upgraded_from_pending = false;
    if let Some(pending) = prefs.get_pending_upgrade_version() {
        if is_version_lte(&pending, &norm_current) {
            upgraded_from_pending = true;
            prefs.clear_pending_upgrade_version();
        }
    }

    let files = list_obsolete_pkg_files(dir, &norm_current);
    let total_bytes: u64 = files.iter().map(|f| f.size).sum();
    let ignored = prefs.get_ignored_cleanup_files();
    let should_auto_prompt = !files.is_empty() && files.iter().any(|f| !ignored.contains(&f.filename));

    PkgCleanupState {
        cache_dir: dir.to_string_lossy().to_string(),
        files,
        total_bytes,
        should_auto_prompt,
        upgraded_from_pending,
        cleaned_temp_count,
    }
}

/// Entry 2 action: delete all obsolete `.pkg` files (`version <= current_version`), temp files, and stale `cache_meta.json`.
pub fn delete_obsolete_pkgs(
    dir: &Path,
    current_version: &str,
    prefs: &dyn UpgradePrefs,
) -> Result<DeletePkgResult, String> {
    let norm_current = normalize_version(current_version);
    let targets = list_obsolete_pkg_files(dir, &norm_current);
    let mut deleted_count = 0usize;
    let mut freed_bytes = 0u64;
    let mut deleted_files = Vec::new();

    for item in targets {
        let p = PathBuf::from(&item.path);
        if p.is_file() {
            fs::remove_file(&p).map_err(|e| format!("删除 {} 失败: {e}", item.filename))?;
            deleted_count += 1;
            freed_bytes += item.size;
            deleted_files.push(item.filename);
        }
    }

    let (tmp_count, tmp_bytes, tmp_names) = remove_temp_files(dir);
    deleted_count += tmp_count;
    freed_bytes += tmp_bytes;
    deleted_files.extend(tmp_names);

    let meta_path = dir.join(CACHE_META_FILE);
    if meta_path.is_file() {
        let stale = read_cache_meta(dir)
            .map(|m| is_version_lte(&m.version, &norm_current) || !dir.join(&m.filename).is_file())
            .unwrap_or(true);
        if stale {
            let sz = fs::metadata(&meta_path).map(|m| m.len()).unwrap_or(0);
            if fs::remove_file(&meta_path).is_ok() {
                freed_bytes += sz;
            }
        }
    }

    prefs.clear_ignored_cleanup_files();
    Ok(DeletePkgResult {
        deleted_count,
        freed_bytes,
        deleted_files,
    })
}

/// Entry 2 action: remember current obsolete `.pkg` filenames in UserDefaults so startup won't nag again
/// until the user upgrades to a newer version.
pub fn keep_obsolete_pkgs_for_now(
    dir: &Path,
    current_version: &str,
    prefs: &dyn UpgradePrefs,
) -> Result<Vec<String>, String> {
    let names: Vec<String> = list_obsolete_pkg_files(dir, current_version)
        .into_iter()
        .map(|f| f.filename)
        .collect();
    prefs.set_ignored_cleanup_files(&names);
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as StdMutex;

    #[derive(Default)]
    struct MemPrefs {
        pending: StdMutex<Option<String>>,
        ignored: StdMutex<Vec<String>>,
        last_ver: StdMutex<Option<String>>,
    }

    impl UpgradePrefs for MemPrefs {
        fn get_pending_upgrade_version(&self) -> Option<String> {
            self.pending.lock().unwrap().clone()
        }
        fn set_pending_upgrade_version(&self, version: &str) {
            *self.pending.lock().unwrap() = Some(version.to_string());
        }
        fn clear_pending_upgrade_version(&self) {
            *self.pending.lock().unwrap() = None;
        }
        fn get_ignored_cleanup_files(&self) -> Vec<String> {
            self.ignored.lock().unwrap().clone()
        }
        fn set_ignored_cleanup_files(&self, files: &[String]) {
            *self.ignored.lock().unwrap() = files.to_vec();
        }
        fn clear_ignored_cleanup_files(&self) {
            self.ignored.lock().unwrap().clear();
        }
        fn get_last_launched_version(&self) -> Option<String> {
            self.last_ver.lock().unwrap().clone()
        }
        fn set_last_launched_version(&self, version: &str) {
            *self.last_ver.lock().unwrap() = Some(version.to_string());
        }
    }

    fn write_fake_pkg(path: &Path, payload: &[u8]) -> (u64, String) {
        let mut buf = Vec::with_capacity(4 + payload.len());
        buf.extend_from_slice(XAR_MAGIC);
        buf.extend_from_slice(payload);
        fs::write(path, &buf).unwrap();
        compute_file_sha256_and_size(path).unwrap()
    }

    #[test]
    fn verifies_xar_header_size_and_sha256() {
        let dir = std::env::temp_dir().join(format!("whitepaste-xar-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();

        let good = dir.join("WhitePaste-v1.1.0-macos.pkg");
        let (sz, sha) = write_fake_pkg(&good, b"mock-pkg-payload-data");
        assert!(verify_pkg_file(&good, Some(sz), Some(&sha)).is_ok());
        assert!(verify_pkg_file(&good, Some(sz + 1), Some(&sha)).is_err());
        assert!(verify_pkg_file(&good, Some(sz), Some("deadbeef")).is_err());

        let bad = dir.join("bad.pkg");
        fs::write(&bad, b"DMG!not-a-xar-package").unwrap();
        assert!(verify_xar_header(&bad).unwrap_err().contains("xar!"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reuses_valid_cached_pkg_and_rejects_tampered_or_stale_cache() {
        let dir = std::env::temp_dir().join(format!("whitepaste-reuse-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();

        let fname = "WhitePaste-v1.2.0-macos.pkg";
        let pkg = dir.join(fname);
        let (sz, sha) = write_fake_pkg(&pkg, b"verified-installer-body");
        write_cache_meta(
            &dir,
            &CacheMeta {
                version: "1.2.0".to_string(),
                filename: fname.to_string(),
                size: sz,
                sha256: sha.clone(),
            },
        )
        .unwrap();

        let hit = try_reuse_cached_pkg(&dir, "v1.2.0", fname, Some(sz), Some(&sha)).unwrap();
        assert!(hit.reused_cache);
        assert_eq!(hit.size, sz);

        // Remote SHA changed -> reject reuse
        assert!(try_reuse_cached_pkg(&dir, "1.2.0", fname, Some(sz), Some("0000")).is_none());
        // Tamper file on disk -> reject reuse
        fs::write(&pkg, b"xar!tampered-body-diff").unwrap();
        assert!(try_reuse_cached_pkg(&dir, "1.2.0", fname, None, None).is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn entry1_delete_ready_pkg_cleans_pkg_part_meta_and_pending_flag() {
        let dir = std::env::temp_dir().join(format!("whitepaste-del1-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let db = Arc::new(Mutex::new(Database::open_in_memory(&dir.join("blobs")).unwrap()));
        db.lock().unwrap().set_meta("post_update_pending", "1").unwrap();

        let prefs = MemPrefs::default();
        prefs.set_pending_upgrade_version("1.1.0");

        let fname = "WhitePaste-v1.1.0-macos.pkg";
        let (sz, sha) = write_fake_pkg(&dir.join(fname), b"pkg-bytes");
        fs::write(dir.join(format!("{fname}.part")), b"partial").unwrap();
        write_cache_meta(
            &dir,
            &CacheMeta {
                version: "1.1.0".to_string(),
                filename: fname.to_string(),
                size: sz,
                sha256: sha,
            },
        )
        .unwrap();

        let res = delete_ready_pkg(&dir, fname, &prefs, &db).unwrap();
        assert!(!dir.join(fname).exists());
        assert!(!dir.join(format!("{fname}.part")).exists());
        assert!(!dir.join(CACHE_META_FILE).exists());
        assert!(res.freed_bytes >= sz);
        assert!(prefs.get_pending_upgrade_version().is_none());
        assert_eq!(
            db.lock().unwrap().get_meta("post_update_pending").unwrap().as_deref(),
            Some("")
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn entry2_cleanup_and_keep_for_now_respect_version_upgrades() {
        let dir = std::env::temp_dir().join(format!("whitepaste-del2-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let prefs = MemPrefs::default();
        prefs.set_last_launched_version("1.0.0");
        prefs.set_pending_upgrade_version("1.1.0");

        let old_pkg = "WhitePaste-v1.1.0-macos.pkg";
        let future_pkg = "WhitePaste-v2.0.0-macos.pkg";
        let (old_sz, old_sha) = write_fake_pkg(&dir.join(old_pkg), b"installed-version-pkg");
        write_fake_pkg(&dir.join(future_pkg), b"future-version-pkg");
        fs::write(dir.join("stale.part"), b"junk").unwrap();
        write_cache_meta(
            &dir,
            &CacheMeta {
                version: "1.1.0".to_string(),
                filename: old_pkg.to_string(),
                size: old_sz,
                sha256: old_sha,
            },
        )
        .unwrap();

        // Upgraded to 1.1.0 -> temp junk removed, <=1.1.0 kept, future kept, auto-prompt true
        let s1 = inspect_and_cleanup_on_launch(&dir, "1.1.0", &prefs);
        assert_eq!(s1.cleaned_temp_count, 1);
        assert!(!dir.join("stale.part").exists());
        assert!(dir.join(old_pkg).exists());
        assert!(dir.join(future_pkg).exists());
        assert!(s1.upgraded_from_pending);
        assert!(s1.should_auto_prompt);
        assert_eq!(s1.files.len(), 1);
        assert_eq!(s1.files[0].filename, old_pkg);

        // User chooses "Keep for now" -> no repeat prompt on 1.1.0
        keep_obsolete_pkgs_for_now(&dir, "1.1.0", &prefs).unwrap();
        let s2 = inspect_and_cleanup_on_launch(&dir, "1.1.0", &prefs);
        assert!(!s2.should_auto_prompt);
        assert_eq!(s2.files.len(), 1);

        // Upgrade to 1.2.0 -> ignore list resets automatically and prompt returns
        let s3 = inspect_and_cleanup_on_launch(&dir, "1.2.0", &prefs);
        assert!(s3.should_auto_prompt);
        assert!(prefs.get_ignored_cleanup_files().is_empty());

        // User deletes obsolete pkgs -> removes <=1.2.0 & stale meta, leaves 2.0.0 untouched
        let del = delete_obsolete_pkgs(&dir, "1.2.0", &prefs).unwrap();
        assert_eq!(del.deleted_count, 1);
        assert!(!dir.join(old_pkg).exists());
        assert!(!dir.join(CACHE_META_FILE).exists());
        assert!(dir.join(future_pkg).exists());
        assert!(del.freed_bytes >= old_sz);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn download_or_prepare_pkg_fails_closed_without_sha256_url() {
        let dir = std::env::temp_dir().join(format!("whitepaste-failclosed-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let db = Arc::new(Mutex::new(Database::open_in_memory(&dir.join("blobs")).unwrap()));
        let prefs = MemPrefs::default();
        let cancel = Arc::new(AtomicBool::new(false));
        let info = UpdateInfo {
            current_version: "1.0.0".to_string(),
            latest_version: "1.1.0".to_string(),
            has_update: true,
            release_url: "https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.1.0".to_string(),
            notes: String::new(),
            asset_name: Some("WhitePaste-v1.1.0-macos.pkg".to_string()),
            asset_url: Some("https://github.com/Baicaioo1/WhitePaste/releases/download/v1.1.0/WhitePaste-v1.1.0-macos.pkg".to_string()),
            asset_size: Some(128),
            portable_asset_name: None,
            portable_asset_url: None,
            sha256_url: None,
            source: "test".to_string(),
        };
        let err = tauri::async_runtime::block_on(download_or_prepare_pkg(
            &dir,
            &info,
            &prefs,
            &db,
            cancel,
            |_| {},
        ))
        .expect_err("must fail closed without sha256_url");
        assert!(err.contains("SHA-256"), "unexpected error: {err}");
        let _ = fs::remove_dir_all(&dir);
    }
}
