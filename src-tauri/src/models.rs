use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipKind {
    Text,
    Link,
    Image,
    File,
    Color,
    Code,
    RichText,
}

impl ClipKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ClipKind::Text => "text",
            ClipKind::Link => "link",
            ClipKind::Image => "image",
            ClipKind::File => "file",
            ClipKind::Color => "color",
            ClipKind::Code => "code",
            ClipKind::RichText => "rich_text",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "link" => ClipKind::Link,
            "image" => ClipKind::Image,
            "file" => ClipKind::File,
            "color" => ClipKind::Color,
            "code" => ClipKind::Code,
            "rich_text" => ClipKind::RichText,
            _ => ClipKind::Text,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DockMode {
    #[default]
    Floating,
    BottomDock,
    SideDrawer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    pub id: i64,
    pub kind: ClipKind,
    pub content_hash: String,
    pub text_content: Option<String>,
    pub html_content: Option<String>,
    pub rtf_content: Option<String>,
    pub blob_path: Option<String>,
    pub thumb_path: Option<String>,
    pub image_width: Option<u32>,
    pub image_height: Option<u32>,
    pub file_paths: Vec<String>,
    pub file_total_bytes: i64,
    pub color_hex: Option<String>,
    pub color_rgb: Option<String>,
    pub source_app: Option<String>,
    pub source_bundle_id: Option<String>,
    pub is_pinned: bool,
    pub copy_count: i64,
    pub char_count: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub byte_size: i64,
    pub collection_ids: Vec<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipListQuery {
    pub search: Option<String>,
    pub kind: Option<ClipKind>,
    pub collection_id: Option<i64>,
    pub pinned_only: Option<bool>,
    pub source_app: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipCounts {
    pub all: i64,
    pub pinned: i64,
    pub text: i64,
    pub link: i64,
    pub image: i64,
    pub file: i64,
    pub color: i64,
    pub code: i64,
    pub rich_text: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipListResponse {
    pub items: Vec<ClipItem>,
    pub total: i64,
    pub counts: ClipCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub icon: String,
    pub sort_order: i64,
    pub item_count: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowGeometry {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
    pub dock_mode: DockMode,
}

impl Default for WindowGeometry {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 940,
            height: 620,
            dock_mode: DockMode::Floating,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub shortcut: String,
    pub auto_paste: bool,
    pub paste_plain_by_default: bool,
    pub max_history_items: i64,
    pub retention_days: i64,
    pub privacy_protection: bool,
    pub ignored_apps: Vec<String>,
    pub theme: ThemeMode,
    pub language: String,
    pub default_view: String,
    pub launch_at_login: bool,
    pub auto_check_updates: bool,
    pub suppress_update_prompt: bool,
    pub monitoring_paused: bool,
    pub window_geometry: WindowGeometry,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            shortcut: "CommandOrControl+Shift+V".to_string(),
            auto_paste: true,
            paste_plain_by_default: false,
            max_history_items: 2000,
            retention_days: 90,
            privacy_protection: true,
            ignored_apps: vec![
                "1Password".to_string(),
                "Bitwarden".to_string(),
                "KeePassXC".to_string(),
                "Keychain Access".to_string(),
                "LastPass".to_string(),
                "Dashlane".to_string(),
                "Enpass".to_string(),
            ],
            theme: ThemeMode::System,
            language: "zh-CN".to_string(),
            default_view: "list".to_string(),
            launch_at_login: false,
            auto_check_updates: true,
            suppress_update_prompt: false,
            monitoring_paused: false,
            window_geometry: WindowGeometry::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionStatus {
    pub platform: String,
    pub accessibility_granted: bool,
    pub stale_after_upgrade: bool,
    pub ever_granted: bool,
    pub post_update_pending: bool,
    pub should_auto_guide: bool,
    pub bundle_id: String,
    pub needs_prompt: bool,
    pub reset_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub data_dir: String,
    pub db_bytes: u64,
    pub blob_bytes: u64,
    pub total_items: i64,
    pub pinned_items: i64,
    pub collection_items: i64,
    pub portable_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_size: Option<u64>,
    pub portable_asset_name: Option<String>,
    pub portable_asset_url: Option<String>,
    pub sha256_url: Option<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyPkgInfo {
    pub version: String,
    pub filename: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub reused_cache: bool,
    pub installer_launched: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedPkgFile {
    pub filename: String,
    pub path: String,
    pub version: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PkgCleanupState {
    pub cache_dir: String,
    pub files: Vec<CachedPkgFile>,
    pub total_bytes: u64,
    pub should_auto_prompt: bool,
    pub upgraded_from_pending: bool,
    pub cleaned_temp_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletePkgResult {
    pub deleted_count: usize,
    pub freed_bytes: u64,
    pub deleted_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInstallResult {
    pub relaunching: bool,
    pub fallback_manual_path: Option<String>,
    pub ready_pkg: Option<ReadyPkgInfo>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressPayload {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f64,
    pub message: Option<String>,
    pub saved_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub repo: String,
    pub platform: String,
    pub arch: String,
    pub data_dir: String,
    pub portable_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasteResult {
    pub pasted: bool,
    pub fallback_copy_only: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewClip {
    pub kind: ClipKind,
    pub content_hash: String,
    pub text_content: Option<String>,
    pub html_content: Option<String>,
    pub rtf_content: Option<String>,
    pub blob_path: Option<String>,
    pub thumb_path: Option<String>,
    pub image_width: Option<u32>,
    pub image_height: Option<u32>,
    pub file_paths: Vec<String>,
    pub file_total_bytes: i64,
    pub color_hex: Option<String>,
    pub color_rgb: Option<String>,
    pub source_app: Option<String>,
    pub source_bundle_id: Option<String>,
    pub byte_size: i64,
}
