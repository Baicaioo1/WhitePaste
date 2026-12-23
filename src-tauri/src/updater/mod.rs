use crate::models::{UpdateInfo, UpdateProgressPayload};
use futures_util::StreamExt;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::AsyncWriteExt;

pub const GITHUB_REPO: &str = "Baicaioo1/WhitePaste";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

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

pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    let a = parse_version(candidate);
    let b = parse_version(current);
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

pub fn extract_clean_release_notes(raw_body: &str) -> String {
    if raw_body.trim().is_empty() {
        return String::new();
    }
    let marker_re =
        Regex::new(r"(?s)<!--\s*WHITEPASTE_CHANGELOG_START\s*-->(.*?)<!--\s*WHITEPASTE_CHANGELOG_END\s*-->")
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
    let md_re = Regex::new(r#"(?is)<div[^>]*class="[^"]*markdown-body[^"]*"[^>]*>(.*?)</div>"#).unwrap();
    let raw_notes = md_re
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
        .unwrap_or("");
    let tag_re = Regex::new(r"<[^>]+>").unwrap();
    let cleaned = extract_clean_release_notes(&tag_re.replace_all(raw_notes, " "));

    let (asset_name, asset_url) = default_asset_for_version(&ver);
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
        sha256_url: sha_url,
        source: "web_fallback".to_string(),
    }
}

fn default_asset_for_version(ver: &str) -> (String, String) {
    #[cfg(target_os = "macos")]
    let name = format!("WhitePaste-v{ver}-macos.dmg");
    #[cfg(target_os = "windows")]
    let name = format!("WhitePaste-v{ver}-win64-setup.exe");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let name = format!("WhitePaste-v{ver}.tar.gz");
    let url = format!("https://github.com/{GITHUB_REPO}/releases/download/v{ver}/{name}");
    (name, url)
}

fn pick_matching_asset(assets: &[Value]) -> (Option<String>, Option<String>, Option<u64>, Option<String>) {
    let mut sha_url = None;
    let mut best: Option<(String, String, Option<u64>)> = None;

    for asset in assets {
        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let dl = asset
            .get("browser_download_url")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let size = asset.get("size").and_then(|v| v.as_u64());
        if name.eq_ignore_ascii_case("SHA256SUMS.txt") {
            sha_url = Some(dl.to_string());
            continue;
        }

        let lower = name.to_lowercase();
        #[cfg(target_os = "macos")]
        let matches = lower.ends_with(".dmg") && !lower.ends_with(".sha256");
        #[cfg(target_os = "windows")]
        let matches = (lower.ends_with("-setup.exe") || lower.ends_with(".exe")) && !lower.ends_with(".sha256");
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let matches = lower.ends_with(".appimage");

        if matches && best.is_none() {
            best = Some((name.to_string(), dl.to_string(), size));
        }
    }

    match best {
        Some((n, u, s)) => (Some(n), Some(u), s, sha_url),
        None => (None, None, None, sha_url),
    }
}

pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    let client = reqwest::Client::builder()
        .user_agent("WhitePaste-Updater/1.0")
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| e.to_string())?;

    let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    if let Ok(resp) = client
        .get(&api_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        if resp.status().is_success() {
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
                        .unwrap_or_else(|| format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag}"));
                    let assets = json
                        .get("assets")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    let (asset_name, asset_url, asset_size, sha256_url) = pick_matching_asset(&assets);
                    return Ok(UpdateInfo {
                        current_version: CURRENT_VERSION.to_string(),
                        latest_version: ver.clone(),
                        has_update: is_newer_version(&ver, CURRENT_VERSION),
                        release_url,
                        notes,
                        asset_name,
                        asset_url,
                        asset_size,
                        sha256_url,
                        source: "github_api".to_string(),
                    });
                }
            }
        }
    }

    // Fallback: GitHub web redirect (immune to REST API anonymous rate limits)
    let web_url = format!("https://github.com/{GITHUB_REPO}/releases/latest");
    let resp = client.get(&web_url).send().await.map_err(|e| format!("检查更新失败: {e}"))?;
    let final_url = resp.url().to_string();
    let tag = final_url
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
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
            sha256_url: None,
            source: "no_release".to_string(),
        });
    }
    let html = resp.text().await.unwrap_or_default();
    Ok(parse_html_release_fallback(&html, &tag))
}

pub async fn download_update_asset(
    asset_url: &str,
    asset_name: &str,
    sha256_url: Option<&str>,
    cancel_flag: Arc<AtomicBool>,
    on_progress: impl Fn(UpdateProgressPayload) + Send + 'static,
) -> Result<PathBuf, String> {
    let dl_dir = dirs::download_dir().unwrap_or_else(std::env::temp_dir);
    let safe_name = Path::new(asset_name)
        .file_name()
        .ok_or_else(|| "invalid asset name".to_string())?;
    let dest = dl_dir.join(safe_name);
    let part = dest.with_extension("wppart");

    let client = reqwest::Client::builder()
        .user_agent("WhitePaste-Updater/1.0")
        .build()
        .map_err(|e| e.to_string())?;

    let resp = client.get(asset_url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("下载失败 (HTTP {})", resp.status()));
    }
    let total = resp.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&part).await.map_err(|e| e.to_string())?;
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
            ((downloaded as f64 / total as f64) * 100.0).min(100.0)
        } else {
            0.0
        };
        on_progress(UpdateProgressPayload {
            stage: "downloading".to_string(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent,
            message: None,
            saved_path: None,
        });
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    let actual_hex = hex::encode(hasher.finalize());
    if let Some(sums_url) = sha256_url {
        on_progress(UpdateProgressPayload {
            stage: "verifying".to_string(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            percent: 100.0,
            message: Some("正在校验 SHA-256...".to_string()),
            saved_path: None,
        });
        if let Ok(resp) = client.get(sums_url).send().await {
            if let Ok(sums_txt) = resp.text().await {
                let target_name = safe_name.to_string_lossy();
                if let Some(line) = sums_txt.lines().find(|l| l.contains(target_name.as_ref())) {
                    let expected = line.split_whitespace().next().unwrap_or("").to_lowercase();
                    if !expected.is_empty() && expected != actual_hex {
                        let _ = tokio::fs::remove_file(&part).await;
                        return Err("SHA-256 校验不匹配，已删除下载文件。".to_string());
                    }
                }
            }
        }
    }

    tokio::fs::rename(&part, &dest).await.map_err(|e| e.to_string())?;
    on_progress(UpdateProgressPayload {
        stage: "done".to_string(),
        downloaded_bytes: downloaded,
        total_bytes: downloaded,
        percent: 100.0,
        message: Some("下载并校验完成".to_string()),
        saved_path: Some(dest.to_string_lossy().to_string()),
    });
    Ok(dest)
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
}
