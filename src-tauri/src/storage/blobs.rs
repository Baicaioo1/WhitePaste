use crate::storage::paths::atomic_write;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct StoredImage {
    pub content_hash: String,
    pub blob_rel: String,
    pub thumb_rel: String,
    pub width: u32,
    pub height: u32,
    pub byte_size: i64,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn store_image_rgba(
    blobs_dir: &Path,
    width: u32,
    height: u32,
    rgba_bytes: Vec<u8>,
    precomputed_hash: Option<String>,
) -> Result<StoredImage, String> {
    let hash = precomputed_hash.unwrap_or_else(|| sha256_hex(&rgba_bytes));
    let img_buf = image::RgbaImage::from_raw(width, height, rgba_bytes)
        .ok_or_else(|| "invalid RGBA buffer dimensions".to_string())?;
    let dyn_img = DynamicImage::ImageRgba8(img_buf);
    store_dynamic_image(blobs_dir, &dyn_img, hash)
}

fn store_dynamic_image(
    blobs_dir: &Path,
    img: &DynamicImage,
    hash: String,
) -> Result<StoredImage, String> {
    fs::create_dir_all(blobs_dir).map_err(|e| e.to_string())?;

    let blob_rel = format!("{hash}.png");
    let thumb_rel = format!("{hash}.thumb.png");
    let blob_path = blobs_dir.join(&blob_rel);
    let thumb_path = blobs_dir.join(&thumb_rel);

    let width = img.width();
    let height = img.height();

    let byte_size = if blob_path.exists() {
        fs::metadata(&blob_path).map(|m| m.len() as i64).unwrap_or(0)
    } else {
        let mut png_bytes = Vec::new();
        img.write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
            .map_err(|e| format!("png encode failed: {e}"))?;
        let sz = png_bytes.len() as i64;
        atomic_write(&blob_path, &png_bytes).map_err(|e| e.to_string())?;
        sz
    };

    if !thumb_path.exists() {
        let thumb = if width > 480 || height > 480 {
            img.resize(480, 480, FilterType::Triangle)
        } else {
            img.clone()
        };
        let mut thumb_bytes = Vec::new();
        thumb
            .write_to(&mut Cursor::new(&mut thumb_bytes), ImageFormat::Png)
            .map_err(|e| format!("thumb encode failed: {e}"))?;
        atomic_write(&thumb_path, &thumb_bytes).map_err(|e| e.to_string())?;
    }

    Ok(StoredImage {
        content_hash: hash,
        blob_rel,
        thumb_rel,
        width,
        height,
        byte_size,
    })
}

pub fn read_blob_data_url(blobs_dir: &Path, rel_path: &str) -> Result<String, String> {
    let safe_name = Path::new(rel_path)
        .file_name()
        .ok_or_else(|| "invalid blob path".to_string())?;
    let full = blobs_dir.join(safe_name);
    let bytes = fs::read(&full).map_err(|e| format!("read blob failed: {e}"))?;
    let mime = if safe_name.to_string_lossy().ends_with(".webp") {
        "image/webp"
    } else if safe_name.to_string_lossy().ends_with(".jpg")
        || safe_name.to_string_lossy().ends_with(".jpeg")
    {
        "image/jpeg"
    } else {
        "image/png"
    };
    Ok(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

pub fn resolve_blob_file(blobs_dir: &Path, rel_path: &str) -> Option<PathBuf> {
    let safe_name = Path::new(rel_path).file_name()?;
    let full = blobs_dir.join(safe_name);
    if full.exists() {
        Some(full)
    } else {
        None
    }
}

pub fn total_blob_bytes(blobs_dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(blobs_dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

pub fn gc_orphan_blobs(blobs_dir: &Path, referenced: &HashSet<String>) -> usize {
    let Ok(entries) = fs::read_dir(blobs_dir) else {
        return 0;
    };
    let stale_cutoff = std::time::Duration::from_secs(300);
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".wppart") {
            let is_stale = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.elapsed().ok())
                .map(|age| age >= stale_cutoff)
                .unwrap_or(false);
            if is_stale && fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
            continue;
        }
        if !referenced.contains(&name) && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_gc_orphan_blobs() {
        let dir = std::env::temp_dir().join(format!("whitepaste-blobs-{}", uuid::Uuid::new_v4()));
        let rgba = vec![255u8; 4 * 4 * 4];
        let stored = store_image_rgba(&dir, 4, 4, rgba, None).unwrap();
        assert!(dir.join(&stored.blob_rel).exists());
        assert!(dir.join(&stored.thumb_rel).exists());

        let data_url = read_blob_data_url(&dir, &stored.thumb_rel).unwrap();
        assert!(data_url.starts_with("data:image/png;base64,"));

        // Fresh .wppart must be preserved; stale orphan non-part blob is removed.
        let fresh_part = dir.join("active.wppart");
        fs::write(&fresh_part, b"tmp").unwrap();
        let orphan = dir.join("deadbeef.png");
        fs::write(&orphan, b"old").unwrap();
        let mut referenced = HashSet::new();
        referenced.insert(stored.blob_rel.clone());
        referenced.insert(stored.thumb_rel.clone());
        assert_eq!(gc_orphan_blobs(&dir, &referenced), 1);
        assert!(fresh_part.exists());
        assert!(!orphan.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
