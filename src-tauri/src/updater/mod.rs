pub mod apply;
pub mod pkg_cache;

use crate::models::{UpdateInfo, UpdateProgressPayload};
use futures_util::StreamExt;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::AsyncWriteExt;

pub const GITHUB_REPO: &str = "Baicaioo1/WhitePaste";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const RATE_LIMIT_DEFAULT_COOLDOWN_SECS: i64 = 600;
static API_RATE_LIMIT_UNTIL: AtomicI64 = AtomicI64::new(0);

fn unix_now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn unescape_html_entities(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

pub fn parse_atom_release_notes(atom_xml: &str, tag: &str) -> Option<String> {
    let want_tag = tag.trim();
    if want_tag.is_empty() {
        return None;
    }
    let want_ver = want_tag.trim_start_matches(['v', 'V']);
    let entry_re = Regex::new(r"(?is)<entry>(.*?)</entry>").ok()?;
    let content_re = Regex::new(r"(?is)<content[^>]*>(.*?)</content>").ok()?;
    let tag_re = Regex::new(r"<[^>]+>").ok()?;
    let blank_re = Regex::new(r"\n{3,}").ok()?;
    let block_end_re = Regex::new(r"(?i)</?(?:p|li|br|h[1-6]|div)\b[^>]*>").ok()?;

    let needle_tag = format!("/{want_tag}").to_lowercase();
    let needle_ver = format!("/v{want_ver}").to_lowercase();

    for caps in entry_re.captures_iter(atom_xml) {
        let entry = caps.get(1)?.as_str();
        let lower_entry = entry.to_lowercase();
        let matched = lower_entry.contains(&format!("{needle_tag}</id>"))
            || lower_entry.contains(&format!("{needle_tag}\""))
            || lower_entry.contains(&format!("{needle_ver}</id>"))
            || lower_entry.contains(&format!("{needle_ver}\""));
        if !matched {
            continue;
        }
        let raw_content = content_re.captures(entry)?.get(1)?.as_str();
        let decoded = unescape_html_entities(raw_content);
        let extracted = extract_clean_release_notes(&decoded);
        let with_breaks = block_end_re.replace_all(&extracted, "\n");
        let stripped = tag_re.replace_all(&with_breaks, "");
        let unescaped = unescape_html_entities(&stripped);
        let cleaned = blank_re.replace_all(unescaped.trim(), "\n\n").to_string();
        if !cleaned.is_empty() {
            return Some(cleaned);
        }
    }
    None
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct MatchedAssets {
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_size: Option<u64>,
    pub portable_asset_name: Option<String>,
    pub portable_asset_url: Option<String>,
    pub sha256_url: Option<String>,
}

pub fn parse_version(tag: &str) -> Vec<u32> {
    let cleaned = tag.trim().trim_start_matches(['v', 'V']);
    let head = cleaned.split(['-', '+', ' ']).next().unwrap_or("");
    let mut parts: Vec<u32> = head
        .split('.')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u32>().unwrap_or(0)
        })
        .collect();
    while parts.len() > 3 && parts.last() == Some(&0) {
        parts.pop();
    }
    parts
}

pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let va = parse_version(a);
    let vb = parse_version(b);
    let max_len = va.len().max(vb.len());
    for i in 0..max_len {
        let av = *va.get(i).unwrap_or(&0);
        let bv = *vb.get(i).unwrap_or(&0);
        if av != bv {
            return av.cmp(&bv);
        }
    }
    std::cmp::Ordering::Equal
}

pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    compare_versions(candidate, current) == std::cmp::Ordering::Greater
}

pub fn extract_clean_release_notes(raw_body: &str) -> String {
    if raw_body.trim().is_empty() {
        return String::new();
    }
    let marker_re = Regex::new(
        r"(?s)<!--\s*WHITEPASTE_CHANGELOG_START\s*-->(.*?)<!--\s*WHITEPASTE_CHANGELOG_END\s*-->",
    )
    .unwrap();
    let mut text = if let Some(caps) = marker_re.captures(raw_body) {
        caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string()
    } else {
        let html_re = Regex::new(r"<[^>]+>").unwrap();
        let table_re = Regex::new(r"(?m)^\s*\|.*\|\s*$").unwrap();
        let t = html_re.replace_all(raw_body, "");
        table_re.replace_all(&t, "").to_string()
    };

    text = text.replace("\r\n", "\n");
    let blank_re = Regex::new(r"\n{3,}").unwrap();
    blank_re.replace_all(text.trim(), "\n\n").to_string()
}

pub fn parse_html_release_fallback(html: &str, resolved_tag: &str) -> UpdateInfo {
    let ver = resolved_tag.trim().trim_start_matches(['v', 'V']).to_string();
    let md_re =
        Regex::new(r#"(?is)<div[^>]*class="[^"]*markdown-body[^"]*"[^>]*>(.*?)</div>"#).unwrap();
    let raw_notes = md_re
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
        .unwrap_or("");
    let tag_re = Regex::new(r"<[^>]+>").unwrap();
    let cleaned = extract_clean_release_notes(&tag_re.replace_all(raw_notes, " "));

    let (asset_name, asset_url) = default_asset_for_version(&ver);
    let (portable_asset_name, portable_asset_url) = default_portable_for_version(&ver);
    let sha_url = Some(format!(
        "https://github.com/{GITHUB_REPO}/releases/download/v{ver}/SHA256SUMS.txt"
    ));

    UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: ver.clone(),
        has_update: is_newer_version(&ver, CURRENT_VERSION),
        release_url: format!("https://github.com/{GITHUB_REPO}/releases/tag/v{ver}"),
        notes: if cleaned.is_empty() {
            format!("WhitePaste v{ver}")
        } else {
            cleaned
        },
        asset_name: Some(asset_name),
        asset_url: Some(asset_url),
        asset_size: None,
        portable_asset_name,
        portable_asset_url,
        sha256_url: sha_url,
        source: "web_fallback".to_string(),
    }
}

fn default_asset_for_version(ver: &str) -> (String, String) {
    #[cfg(target_os = "macos")]
    let name = format!("WhitePaste-v{ver}-macos.pkg");
    #[cfg(target_os = "windows")]
    let name = format!("WhitePaste-v{ver}-win64-setup.exe");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let name = format!("WhitePaste-v{ver}.tar.gz");
    let url = format!("https://github.com/{GITHUB_REPO}/releases/download/v{ver}/{name}");
    (name, url)
}

fn default_portable_for_version(ver: &str) -> (Option<String>, Option<String>) {
    #[cfg(target_os = "windows")]
    {
        let name = format!("WhitePaste-v{ver}-win64-portable.zip");
        let url = format!("https://github.com/{GITHUB_REPO}/releases/download/v{ver}/{name}");
        (Some(name), Some(url))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = ver;
        (None, None)
    }
}

pub fn pick_matching_asset_for_os(assets: &[Value], os: &str) -> MatchedAssets {
    let mut out = MatchedAssets::default();

    for asset in assets {
        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let dl = asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let size = asset.get("size").and_then(|v| v.as_u64());
        if name.eq_ignore_ascii_case("SHA256SUMS.txt") {
            out.sha256_url = Some(dl.to_string());
            continue;
        }

        let lower = name.to_lowercase();
        if lower.ends_with(".sha256") {
            continue;
        }

        match os {
            "macos" => {
                let is_pkg = lower.ends_with(".pkg");
                let is_dmg = lower.ends_with(".dmg");
                let is_zip = lower.contains("macos") && lower.ends_with(".zip");
                if is_zip {
                    out.portable_asset_name = Some(name.to_string());
                    out.portable_asset_url = Some(dl.to_string());
                }
                if is_pkg {
                    // Always prefer native .pkg installer on macOS.
                    out.asset_name = Some(name.to_string());
                    out.asset_url = Some(dl.to_string());
                    out.asset_size = size;
                } else if (is_dmg || is_zip)
                    && !out
                        .asset_name
                        .as_deref()
                        .map(|n| n.to_lowercase().ends_with(".pkg"))
                        .unwrap_or(false)
                {
                    if out.asset_name.is_none() || is_dmg {
                        out.asset_name = Some(name.to_string());
                        out.asset_url = Some(dl.to_string());
                        out.asset_size = size;
                    }
                }
            }
            "windows" => {
                if lower.contains("portable") && lower.ends_with(".zip") {
                    out.portable_asset_name = Some(name.to_string());
                    out.portable_asset_url = Some(dl.to_string());
                    continue;
                }
                let is_setup = lower.ends_with("-setup.exe") || lower.ends_with("setup.exe");
                if is_setup {
                    out.asset_name = Some(name.to_string());
                    out.asset_url = Some(dl.to_string());
                    out.asset_size = size;
                } else if lower.ends_with(".exe") && out.asset_name.is_none() {
                    out.asset_name = Some(name.to_string());
                    out.asset_url = Some(dl.to_string());
                    out.asset_size = size;
                }
            }
            _ => {
                if lower.ends_with(".appimage") && out.asset_name.is_none() {
                    out.asset_name = Some(name.to_string());
                    out.asset_url = Some(dl.to_string());
                    out.asset_size = size;
                }
            }
        }
    }

    out
}

pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    let client = reqwest::Client::builder()
        .user_agent("WhitePaste-Updater/1.0")
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let now = unix_now_secs();
    if now >= API_RATE_LIMIT_UNTIL.load(Ordering::Relaxed) {
        let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
        if let Ok(resp) = client
            .get(&api_url)
            .timeout(std::time::Duration::from_secs(5))
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            let status = resp.status();
            if status.as_u16() == 403 || status.as_u16() == 429 {
                let reset = resp
                    .headers()
                    .get("x-ratelimit-reset")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<i64>().ok())
                    .filter(|&ts| ts > now)
                    .unwrap_or(now + RATE_LIMIT_DEFAULT_COOLDOWN_SECS);
                API_RATE_LIMIT_UNTIL.store(reset, Ordering::Relaxed);
            } else if status.is_success() {
                if let Ok(json) = resp.json::<Value>().await {
                    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
                    if !tag.is_empty() {
                        let ver = tag.trim_start_matches(['v', 'V']).to_string();
                        let body = json.get("body").and_then(|v| v.as_str()).unwrap_or("");
                        let notes = extract_clean_release_notes(body);
                        let release_url = json
                            .get("html_url")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| {
                                format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag}")
                            });
                        let assets = json
                            .get("assets")
                            .and_then(|v| v.as_array())
                            .cloned()
                            .unwrap_or_default();
                        let matched = pick_matching_asset_for_os(&assets, std::env::consts::OS);
                        return Ok(UpdateInfo {
                            current_version: CURRENT_VERSION.to_string(),
                            latest_version: ver.clone(),
                            has_update: is_newer_version(&ver, CURRENT_VERSION),
                            release_url,
                            notes,
                            asset_name: matched.asset_name,
                            asset_url: matched.asset_url,
                            asset_size: matched.asset_size,
                            portable_asset_name: matched.portable_asset_name,
                            portable_asset_url: matched.portable_asset_url,
                            sha256_url: matched.sha256_url,
                            source: "github_api".to_string(),
                        });
                    }
                }
            }
        }
    }

    // Fallback: GitHub web redirect + releases.atom (immune to REST API anonymous rate limits)
    let web_url = format!("https://github.com/{GITHUB_REPO}/releases/latest");
    let resp = client
        .get(&web_url)
        .send()
        .await
        .map_err(|e| format!("检查更新失败: {e}"))?;
    let final_url = resp.url().to_string();
    let tag = final_url.rsplit('/').next().unwrap_or("").to_string();
    if tag.is_empty() || tag == "releases" || tag == "latest" {
        return Ok(UpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            has_update: false,
            release_url: format!("https://github.com/{GITHUB_REPO}/releases"),
            notes: "暂无已发布的更新版本。".to_string(),
            asset_name: None,
            asset_url: None,
            asset_size: None,
            portable_asset_name: None,
            portable_asset_url: None,
            sha256_url: None,
            source: "no_release".to_string(),
        });
    }
    let html = resp.text().await.unwrap_or_default();
    let mut info = parse_html_release_fallback(&html, &tag);
    let atom_url = format!("https://github.com/{GITHUB_REPO}/releases.atom");
    if let Ok(atom_resp) = client
        .get(&atom_url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
    {
        if atom_resp.status().is_success() {
            if let Ok(atom_xml) = atom_resp.text().await {
                if let Some(atom_notes) = parse_atom_release_notes(&atom_xml, &tag) {
                    info.notes = atom_notes;
                }
            }
        }
    }
    Ok(info)
}

pub fn parse_sha256_manifest(sums_txt: &str, target_name: &str) -> Option<String> {
    let want = Path::new(target_name)
        .file_name()?
        .to_string_lossy()
        .to_lowercase();
    for raw_line in sums_txt.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let sum = fields.next()?;
        let name = fields.next()?.trim_start_matches('*');
        if sum.len() != 64 || !sum.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        let entry_base = Path::new(name)
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if entry_base == want {
            return Some(sum.to_lowercase());
        }
    }
    None
}

pub fn is_trusted_download_url(raw: &str) -> bool {
    let Ok(parsed) = url::Url::parse(raw.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    match parsed.host_str().map(|h| h.to_lowercase()) {
        Some(host) if host == "github.com" => parsed
            .path()
            .to_lowercase()
            .starts_with(&format!("/{}/", GITHUB_REPO.to_lowercase())),
        Some(host)
            if host == "objects.githubusercontent.com"
                || host == "release-assets.githubusercontent.com" =>
        {
            true
        }
        _ => false,
    }
}

pub async fn download_to_path_verified(
    asset_url: &str,
    asset_name: &str,
    dest: &Path,
    sha256_url: Option<&str>,
    cancel_flag: Arc<AtomicBool>,
    on_progress: &(dyn Fn(UpdateProgressPayload) + Send + Sync),
) -> Result<PathBuf, String> {
    if !is_trusted_download_url(asset_url) {
        return Err("更新下载地址不受信任，已中止下载。".to_string());
    }
    let sums_url = sha256_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "缺少官方 SHA256SUMS.txt 校验地址，已中止自动更新。".to_string())?;
    if !is_trusted_download_url(sums_url) {
        return Err("SHA-256 校验地址不受信任，已中止自动更新。".to_string());
    }

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let part = dest.with_extension("wppart");

    let client = reqwest::Client::builder()
        .user_agent("WhitePaste-Updater/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    on_progress(UpdateProgressPayload {
        stage: "verifying".to_string(),
        downloaded_bytes: 0,
        total_bytes: 0,
        percent: 2.0,
        message: Some("正在获取官方 SHA-256 校验清单...".to_string()),
        saved_path: None,
    });
    let sums_resp = client
        .get(sums_url)
        .send()
        .await
        .map_err(|e| format!("获取 SHA256SUMS.txt 失败，已中止更新: {e}"))?;
    if !sums_resp.status().is_success() {
        return Err(format!(
            "获取 SHA256SUMS.txt 失败 (HTTP {})，已中止更新。",
            sums_resp.status()
        ));
    }
    let sums_txt = sums_resp
        .text()
        .await
        .map_err(|e| format!("读取 SHA256SUMS.txt 失败，已中止更新: {e}"))?;
    let expected = parse_sha256_manifest(&sums_txt, asset_name)
        .ok_or_else(|| format!("SHA256SUMS.txt 中未找到 {asset_name} 的校验值，已中止更新。"))?;

    let resp = client
        .get(asset_url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("下载失败 (HTTP {})", resp.status()));
    }
    let total = resp.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&part)
        .await
        .map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    let mut downloaded = 0u64;
    let mut hasher = Sha256::new();

    while let Some(chunk) = stream.next().await {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = tokio::fs::remove_file(&part).await;
            return Err("cancelled".to_string());
        }
        let bytes = chunk.map_err(|e| e.to_string())?;
        hasher.update(&bytes);
        file.write_all(&bytes).await.map_err(|e| e.to_string())?;
        downloaded += bytes.len() as u64;
        let percent = if total > 0 {
            ((downloaded as f64 / total as f64) * 84.0).min(84.0)
        } else {
            0.0
        };
        on_progress(UpdateProgressPayload {
            stage: "downloading".to_string(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent,
            message: Some("正在下载更新包...".to_string()),
            saved_path: None,
        });
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    let actual_hex = hex::encode(hasher.finalize());
    on_progress(UpdateProgressPayload {
        stage: "verifying".to_string(),
        downloaded_bytes: downloaded,
        total_bytes: total,
        percent: 86.0,
        message: Some("正在校验 SHA-256...".to_string()),
        saved_path: None,
    });
    if expected != actual_hex {
        let _ = tokio::fs::remove_file(&part).await;
        return Err("SHA-256 校验不匹配，已删除下载文件。".to_string());
    }

    tokio::fs::rename(&part, dest)
        .await
        .map_err(|e| e.to_string())?;
    Ok(dest.to_path_buf())
}

pub async fn download_update_asset(
    asset_url: &str,
    asset_name: &str,
    sha256_url: Option<&str>,
    cancel_flag: Arc<AtomicBool>,
    on_progress: impl Fn(UpdateProgressPayload) + Send + Sync + 'static,
) -> Result<PathBuf, String> {
    let cache_dir = pkg_cache::updates_cache_dir();
    let safe_name = Path::new(asset_name)
        .file_name()
        .ok_or_else(|| "invalid asset name".to_string())?;
    let dest = cache_dir.join(safe_name);
    let path = download_to_path_verified(
        asset_url,
        asset_name,
        &dest,
        sha256_url,
        cancel_flag,
        &on_progress,
    )
    .await?;
    on_progress(UpdateProgressPayload {
        stage: "done".to_string(),
        downloaded_bytes: 0,
        total_bytes: 0,
        percent: 100.0,
        message: Some("下载并校验完成".to_string()),
        saved_path: Some(path.to_string_lossy().to_string()),
    });
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_accurately() {
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(is_newer_version("1.2.0", "1.1.9"));
        assert!(!is_newer_version("1.0.0", "v1.0.0"));
        assert!(!is_newer_version("0.9.9", "1.0.0"));
    }

    #[test]
    fn extracts_marker_notes_and_html_fallback() {
        let body = "header\n<!-- WHITEPASTE_CHANGELOG_START -->\n- 新功能 A\n<!-- WHITEPASTE_CHANGELOG_END -->\n| table |";
        assert_eq!(extract_clean_release_notes(body), "- 新功能 A");

        let html = r#"<div class="markdown-body"><!-- WHITEPASTE_CHANGELOG_START -->- 修复若干问题<!-- WHITEPASTE_CHANGELOG_END --></div>"#;
        let info = parse_html_release_fallback(html, "v9.9.9");
        assert!(info.has_update);
        assert_eq!(info.latest_version, "9.9.9");
        assert!(info.notes.contains("修复若干问题"));
    }

    #[test]
    fn matches_windows_setup_and_portable_zip_assets() {
        let assets = vec![
            serde_json::json!({
                "name": "WhitePaste-v1.1.0-win64-setup.exe",
                "browser_download_url": "https://example.com/setup.exe",
                "size": 1000
            }),
            serde_json::json!({
                "name": "WhitePaste-v1.1.0-win64-portable.zip",
                "browser_download_url": "https://example.com/portable.zip",
                "size": 900
            }),
            serde_json::json!({
                "name": "SHA256SUMS.txt",
                "browser_download_url": "https://example.com/SHA256SUMS.txt",
                "size": 200
            }),
        ];
        let matched = pick_matching_asset_for_os(&assets, "windows");
        assert_eq!(
            matched.asset_name.as_deref(),
            Some("WhitePaste-v1.1.0-win64-setup.exe")
        );
        assert_eq!(
            matched.portable_asset_name.as_deref(),
            Some("WhitePaste-v1.1.0-win64-portable.zip")
        );
        assert_eq!(
            matched.sha256_url.as_deref(),
            Some("https://example.com/SHA256SUMS.txt")
        );
    }

    #[test]
    fn parses_sha256_manifest_entries() {
        let hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let manifest = format!("# comment\n{hex} *WhitePaste-v1.0.0-macos.dmg\n");
        assert_eq!(
            parse_sha256_manifest(&manifest, "WhitePaste-v1.0.0-macos.dmg").as_deref(),
            Some(hex)
        );
        assert_eq!(parse_sha256_manifest(&manifest, "other.dmg"), None);
    }

    #[test]
    fn enforces_trusted_github_download_urls() {
        assert!(is_trusted_download_url(
            "https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.0/SHA256SUMS.txt"
        ));
        assert!(is_trusted_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset/123"
        ));
        assert!(is_trusted_download_url(
            "https://release-assets.githubusercontent.com/github-production-release-asset/123"
        ));
        assert!(!is_trusted_download_url(
            "http://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.0/a.dmg"
        ));
        assert!(!is_trusted_download_url(
            "https://github.com/OtherUser/OtherRepo/releases/download/v1.0.0/a.dmg"
        ));
        assert!(!is_trusted_download_url("https://evil.example.com/a.dmg"));
    }

    #[test]
    fn download_fails_closed_without_trusted_checksum() {
        let dest = std::env::temp_dir().join(format!("whitepaste-fc-{}", uuid::Uuid::new_v4()));
        let cancel = Arc::new(AtomicBool::new(false));
        let err = tauri::async_runtime::block_on(download_to_path_verified(
            "https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.0/WhitePaste-v1.0.0-macos.dmg",
            "WhitePaste-v1.0.0-macos.dmg",
            &dest,
            None,
            cancel.clone(),
            &|_| {},
        ))
        .unwrap_err();
        assert!(err.contains("SHA256SUMS"));

        let bad_url = tauri::async_runtime::block_on(download_to_path_verified(
            "https://evil.example.com/WhitePaste.dmg",
            "WhitePaste.dmg",
            &dest,
            Some("https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.0/SHA256SUMS.txt"),
            cancel,
            &|_| {},
        ))
        .unwrap_err();
        assert!(bad_url.contains("不受信任"));
    }

    #[test]
    fn parses_atom_release_notes() {
        let atom = r#"
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry>
    <id>tag:github.com,2008:Repository/1/v1.2.3</id>
    <link rel="alternate" type="text/html" href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.2.3"/>
    <content type="html">&lt;p&gt;header&lt;/p&gt;&lt;!-- WHITEPASTE_CHANGELOG_START --&gt;&lt;ul&gt;&lt;li&gt;修复 &amp;amp; 优化&lt;/li&gt;&lt;/ul&gt;&lt;!-- WHITEPASTE_CHANGELOG_END --&gt;</content>
  </entry>
</feed>"#;
        let notes = parse_atom_release_notes(atom, "v1.2.3").unwrap();
        assert_eq!(notes, "修复 & 优化");
        assert!(parse_atom_release_notes(atom, "v9.9.9").is_none());
    }

    #[test]
    fn prefers_pkg_asset_on_macos_over_dmg_and_zip() {
        let assets = vec![
            serde_json::json!({
                "name": "WhitePaste-v1.1.0-macos.dmg",
                "browser_download_url": "https://example.com/a.dmg",
                "size": 1000
            }),
            serde_json::json!({
                "name": "WhitePaste-v1.1.0-macos.zip",
                "browser_download_url": "https://example.com/a.zip",
                "size": 900
            }),
            serde_json::json!({
                "name": "WhitePaste-v1.1.0-macos.pkg",
                "browser_download_url": "https://example.com/a.pkg",
                "size": 1100
            }),
        ];
        let matched = pick_matching_asset_for_os(&assets, "macos");
        assert_eq!(matched.asset_name.as_deref(), Some("WhitePaste-v1.1.0-macos.pkg"));
        assert_eq!(matched.asset_size, Some(1100));
    }
}
