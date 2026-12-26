use crate::clipboard::classifier::{classify_text, has_privacy_format, is_app_ignored};
use crate::models::{AppSettings, NewClip};
use crate::platform;
use crate::storage::blobs::{sha256_hex, store_image_rgba};
use crate::storage::db::Database;
use clipboard_rs::common::RustImage;
use clipboard_rs::{
    Clipboard, ClipboardContent, ClipboardContext, ClipboardHandler, ClipboardWatcher,
    ClipboardWatcherContext, ContentFormat, WatcherShutdown,
};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const MAX_GUARD_ENTRIES: usize = 8;
const MAX_TEXT_BYTES: usize = 4 * 1024 * 1024;
const MAX_IMAGE_PIXELS: u64 = 32_000_000;
const MAX_IMAGE_RGBA_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Default)]
pub struct SelfWriteGuard {
    inner: Arc<Mutex<Vec<(String, Instant)>>>,
}

impl SelfWriteGuard {
    pub fn mark(&self, hash: String) {
        if let Ok(mut guard) = self.inner.lock() {
            let now = Instant::now();
            guard.retain(|(_, exp)| now <= *exp);
            if guard.len() >= MAX_GUARD_ENTRIES {
                guard.remove(0);
            }
            guard.push((hash, now + Duration::from_millis(1600)));
        }
    }

    pub fn should_skip(&self, hash: &str) -> bool {
        let Ok(mut guard) = self.inner.lock() else {
            return false;
        };
        let now = Instant::now();
        guard.retain(|(_, exp)| now <= *exp);
        guard.iter().any(|(expected, _)| expected == hash)
    }
}

enum CaptureJob {
    Clip(NewClip),
    ImageRgba {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
        hash: String,
        source_app: Option<String>,
        source_bundle_id: Option<String>,
    },
}

struct WatcherHandler {
    ctx: ClipboardContext,
    tx: SyncSender<CaptureJob>,
    settings: Arc<Mutex<AppSettings>>,
    guard: SelfWriteGuard,
}

impl ClipboardHandler for WatcherHandler {
    fn on_clipboard_change(&mut self) {
        let (paused, privacy_on, ignored_apps) = match self.settings.lock() {
            Ok(s) => (s.monitoring_paused, s.privacy_protection, s.ignored_apps.clone()),
            Err(_) => return,
        };
        if paused {
            return;
        }

        if privacy_on {
            if let Ok(formats) = self.ctx.available_formats() {
                if has_privacy_format(&formats) {
                    return;
                }
            }
        }

        let front = platform::capture_frontmost_app();
        let source_app = front.as_ref().map(|f| f.name.clone());
        let source_bundle_id = front.as_ref().and_then(|f| f.bundle_id.clone());

        if privacy_on && is_app_ignored(&ignored_apps, source_app.as_deref(), source_bundle_id.as_deref())
        {
            return;
        }

        // Priority: Files -> Image -> Text (with HTML/RTF captured alongside)
        if self.ctx.has(ContentFormat::Files) {
            if let Ok(files) = self.ctx.get_files() {
                let cleaned: Vec<String> = files
                    .into_iter()
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect();
                if !cleaned.is_empty() {
                    let hash_src = format!("file:{}", cleaned.join("\n"));
                    let hash = sha256_hex(hash_src.as_bytes());
                    if self.guard.should_skip(&hash) {
                        return;
                    }
                    let total_bytes: i64 = cleaned
                        .iter()
                        .filter_map(|p| fs::metadata(p).ok())
                        .map(|m| m.len() as i64)
                        .sum();
                    let label = cleaned.join("\n");
                    let _ = self.tx.try_send(CaptureJob::Clip(NewClip {
                        kind: crate::models::ClipKind::File,
                        content_hash: hash,
                        text_content: Some(label),
                        html_content: None,
                        rtf_content: None,
                        blob_path: None,
                        thumb_path: None,
                        image_width: None,
                        image_height: None,
                        file_paths: cleaned,
                        file_total_bytes: total_bytes,
                        color_hex: None,
                        color_rgb: None,
                        source_app,
                        source_bundle_id,
                        byte_size: total_bytes,
                    }));
                    return;
                }
            }
        }

        if self.ctx.has(ContentFormat::Image) {
            if let Ok(img) = self.ctx.get_image() {
                let (w, h) = img.get_size();
                let pixels = (w as u64).saturating_mul(h as u64);
                if w > 0 && h > 0 && pixels <= MAX_IMAGE_PIXELS {
                    if let Ok(rgba_img) = img.get_dynamic_image() {
                        let rgba = rgba_img.to_rgba8();
                        let raw = rgba.into_raw();
                        if raw.len() <= MAX_IMAGE_RGBA_BYTES {
                            let hash = sha256_hex(&raw);
                            if self.guard.should_skip(&hash) {
                                return;
                            }
                            let _ = self.tx.try_send(CaptureJob::ImageRgba {
                                width: w,
                                height: h,
                                rgba: raw,
                                hash,
                                source_app,
                                source_bundle_id,
                            });
                            return;
                        }
                    }
                }
            }
        }

        if self.ctx.has(ContentFormat::Text) {
            if let Ok(text) = self.ctx.get_text() {
                if !text.is_empty() && text.len() <= MAX_TEXT_BYTES && !text.trim().is_empty() {
                    let hash = sha256_hex(text.as_bytes());
                    if self.guard.should_skip(&hash) {
                        return;
                    }
                    let html = self
                        .ctx
                        .get_html()
                        .ok()
                        .filter(|s| !s.is_empty() && s.len() <= MAX_TEXT_BYTES);
                    let rtf = self
                        .ctx
                        .get_rich_text()
                        .ok()
                        .filter(|s| !s.is_empty() && s.len() <= MAX_TEXT_BYTES);
                    let classified = classify_text(&text, html.is_some() || rtf.is_some());
                    let byte_size = text.len() as i64;
                    let _ = self.tx.try_send(CaptureJob::Clip(NewClip {
                        kind: classified.kind,
                        content_hash: hash,
                        text_content: Some(text),
                        html_content: html,
                        rtf_content: rtf,
                        blob_path: None,
                        thumb_path: None,
                        image_width: None,
                        image_height: None,
                        file_paths: vec![],
                        file_total_bytes: 0,
                        color_hex: classified.color_hex,
                        color_rgb: classified.color_rgb,
                        source_app,
                        source_bundle_id,
                        byte_size,
                    }));
                }
            }
        }
    }
}

pub fn start_clipboard_watcher(
    db: Arc<Mutex<Database>>,
    blobs_dir: PathBuf,
    settings: Arc<Mutex<AppSettings>>,
    guard: SelfWriteGuard,
    on_saved: impl Fn(i64) + Send + 'static,
) -> Option<WatcherShutdown> {
    let (tx, rx) = sync_channel::<CaptureJob>(8);

    // Background worker handles image encoding, blob I/O, SQLite upsert, and retention pruning off the watcher thread.
    let worker_db = db.clone();
    let worker_settings = settings.clone();
    thread::Builder::new()
        .name("whitepaste-ingest".to_string())
        .spawn(move || {
            for job in rx {
                let new_clip = match job {
                    CaptureJob::Clip(c) => c,
                    CaptureJob::ImageRgba {
                        width,
                        height,
                        rgba,
                        hash,
                        source_app,
                        source_bundle_id,
                    } => match store_image_rgba(&blobs_dir, width, height, rgba, Some(hash)) {
                        Ok(stored) => NewClip {
                            kind: crate::models::ClipKind::Image,
                            content_hash: stored.content_hash,
                            text_content: Some(format!("Image {width}×{height}")),
                            html_content: None,
                            rtf_content: None,
                            blob_path: Some(stored.blob_rel),
                            thumb_path: Some(stored.thumb_rel),
                            image_width: Some(stored.width),
                            image_height: Some(stored.height),
                            file_paths: vec![],
                            file_total_bytes: 0,
                            color_hex: None,
                            color_rgb: None,
                            source_app,
                            source_bundle_id,
                            byte_size: stored.byte_size,
                        },
                        Err(e) => {
                            log::warn!("failed to store clipboard image: {e}");
                            continue;
                        }
                    },
                };

                let settings_snapshot = worker_settings.lock().ok().map(|s| s.clone());
                let saved_id = {
                    let Ok(db_guard) = worker_db.lock() else {
                        continue;
                    };
                    let id = db_guard.upsert_clip(&new_clip).ok().map(|c| c.id);
                    if let Some(s) = settings_snapshot.as_ref() {
                        let _ = db_guard.enforce_retention(s);
                    }
                    id
                };

                if let Some(id) = saved_id {
                    on_saved(id);
                }
            }
        })
        .ok()?;

    let ctx = match ClipboardContext::new() {
        Ok(c) => c,
        Err(e) => {
            log::error!("ClipboardContext init failed: {e}");
            return None;
        }
    };
    let mut watcher = match ClipboardWatcherContext::new() {
        Ok(w) => w,
        Err(e) => {
            log::error!("ClipboardWatcherContext init failed: {e}");
            return None;
        }
    };

    let handler = WatcherHandler {
        ctx,
        tx,
        settings,
        guard,
    };
    let shutdown = watcher.add_handler(handler).get_shutdown_channel();

    thread::Builder::new()
        .name("whitepaste-watcher".to_string())
        .spawn(move || {
            watcher.start_watch();
        })
        .ok()?;

    Some(shutdown)
}

pub fn write_text_to_clipboard(
    text: &str,
    html: Option<&str>,
    guard: &SelfWriteGuard,
) -> Result<(), String> {
    let hash = sha256_hex(text.as_bytes());
    guard.mark(hash);
    let ctx = ClipboardContext::new().map_err(|e| e.to_string())?;
    if let Some(html_str) = html.filter(|s| !s.is_empty()) {
        ctx.set(vec![
            ClipboardContent::Html(html_str.to_string()),
            ClipboardContent::Text(text.to_string()),
        ])
        .map_err(|e| e.to_string())?;
    } else {
        ctx.set_text(text.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn write_image_file_to_clipboard(path: &std::path::Path, guard: &SelfWriteGuard) -> Result<(), String> {
    let img = image::open(path).map_err(|e| format!("open image failed: {e}"))?;
    let rgba = img.to_rgba8();
    let hash = sha256_hex(rgba.as_raw());
    guard.mark(hash);
    let rust_img = clipboard_rs::common::RustImageData::from_dynamic_image(img);
    let ctx = ClipboardContext::new().map_err(|e| e.to_string())?;
    ctx.set_image(rust_img).map_err(|e| e.to_string())
}

pub fn write_files_to_clipboard(files: &[String], guard: &SelfWriteGuard) -> Result<(), String> {
    let hash_src = format!("file:{}", files.join("\n"));
    guard.mark(sha256_hex(hash_src.as_bytes()));
    let ctx = ClipboardContext::new().map_err(|e| e.to_string())?;
    ctx.set_files(files.to_vec()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_write_guard_tracks_multiple_recent_hashes() {
        let g = SelfWriteGuard::default();
        g.mark("hash-a".to_string());
        g.mark("hash-b".to_string());
        assert!(g.should_skip("hash-a"));
        assert!(g.should_skip("hash-b"));
        assert!(!g.should_skip("hash-c"));
    }
}
