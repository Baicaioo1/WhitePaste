use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub blobs_dir: PathBuf,
    pub settings_path: PathBuf,
    pub portable_mode: bool,
}

pub fn resolve_app_paths() -> AppPaths {
    #[cfg(target_os = "macos")]
    let (data_dir, portable_mode) = {
        let base = dirs::data_dir()
            .or_else(|| dirs::home_dir().map(|h| h.join("Library").join("Application Support")))
            .unwrap_or_else(|| PathBuf::from("."));
        (base.join("WhitePaste"), false)
    };

    #[cfg(target_os = "windows")]
    let (data_dir, portable_mode) = {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf));
        if let Some(dir) = exe_dir {
            if dir.join("portable.flag").exists() {
                (dir.join("data"), true)
            } else {
                let appdata = dirs::config_dir()
                    .or_else(dirs::data_dir)
                    .unwrap_or_else(|| dir.clone());
                (appdata.join("WhitePaste"), false)
            }
        } else {
            let appdata = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
            (appdata.join("WhitePaste"), false)
        }
    };

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let (data_dir, portable_mode) = {
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        (base.join("WhitePaste"), false)
    };

    let blobs_dir = data_dir.join("blobs");
    let _ = fs::create_dir_all(&blobs_dir);
    set_private_dir_perms(&data_dir);
    set_private_dir_perms(&blobs_dir);
    exclude_from_backup(&data_dir);

    AppPaths {
        db_path: data_dir.join("whitepaste.db"),
        settings_path: data_dir.join("settings.json"),
        blobs_dir,
        data_dir,
        portable_mode,
    }
}

/// Exclude the clipboard data directory from macOS Time Machine backups once off the main thread.
pub fn exclude_from_backup(path: &Path) {
    #[cfg(target_os = "macos")]
    {
        let marker = path.join(".tm_excluded");
        if marker.exists() {
            return;
        }
        let target = path.to_path_buf();
        let _ = thread::Builder::new()
            .name("whitepaste-tmutil".to_string())
            .spawn(move || {
                let status = std::process::Command::new("/usr/bin/tmutil")
                    .args(["addexclusion", &target.to_string_lossy()])
                    .status();
                if status.map(|s| s.success()).unwrap_or(false) {
                    let _ = fs::write(marker, b"1");
                }
            });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

/// Restrict directory permissions to owner-only (`0700`) on Unix systems.
pub fn set_private_dir_perms(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Restrict file permissions to owner read/write only (`0600`) on Unix systems.
pub fn set_private_file_perms(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    let _ = path;
}

/// Write bytes via `<target>.wppart`, fsync, and atomic rename with retry backoff
/// to handle transient Windows antivirus file locks.
pub fn atomic_write(target: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        "{}.wppart",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("tmp")
    );
    let tmp_path = target.with_file_name(tmp_name);

    {
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp_path)?;
        set_private_file_perms(&tmp_path);
        file.write_all(data)?;
        file.sync_all()?;
    }

    let mut last_err = None;
    for attempt in 0..5u32 {
        match fs::rename(&tmp_path, target) {
            Ok(()) => return Ok(()),
            Err(err) => {
                // On Windows, rename fails if target is briefly locked by AV or already exists on older APIs.
                #[cfg(target_os = "windows")]
                if err.kind() == std::io::ErrorKind::AlreadyExists {
                    let _ = fs::remove_file(target);
                }
                last_err = Some(err);
                thread::sleep(Duration::from_millis(20u64 * (1u64 << attempt.min(3))));
            }
        }
    }

    let _ = fs::remove_file(&tmp_path);
    Err(last_err.unwrap_or_else(|| std::io::Error::other("atomic rename failed")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_creates_and_replaces_file() {
        let dir = std::env::temp_dir().join(format!("whitepaste-atomic-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("settings.json");

        atomic_write(&target, b"first").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "first");

        atomic_write(&target, b"second-updated").unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "second-updated");
        assert!(!dir.join("settings.json.wppart").exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn private_perms_applied_on_unix() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("whitepaste-perms-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        set_private_dir_perms(&dir);
        let target = dir.join("secret.json");
        atomic_write(&target, b"{}").unwrap();

        let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        let file_mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);

        let _ = fs::remove_dir_all(&dir);
    }
}
