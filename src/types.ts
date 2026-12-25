export type ClipKind =
  | "text"
  | "link"
  | "image"
  | "file"
  | "color"
  | "code"
  | "rich_text";

export type DockMode = "floating" | "bottom_dock" | "side_drawer";
export type ThemeMode = "system" | "dark" | "light";
export type ViewMode = "list" | "grid";

export interface ClipItem {
  id: number;
  kind: ClipKind;
  contentHash: string;
  textContent: string | null;
  htmlContent: string | null;
  rtfContent: string | null;
  blobPath: string | null;
  thumbPath: string | null;
  imageWidth: number | null;
  imageHeight: number | null;
  filePaths: string[];
  fileTotalBytes: number;
  colorHex: string | null;
  colorRgb: string | null;
  sourceApp: string | null;
  sourceBundleId: string | null;
  isPinned: boolean;
  copyCount: number;
  charCount: number;
  createdAt: number;
  updatedAt: number;
  byteSize: number;
  collectionIds: number[];
}

export interface ClipListQuery {
  search?: string | null;
  kind?: ClipKind | null;
  collectionId?: number | null;
  pinnedOnly?: boolean | null;
  sourceApp?: string | null;
  limit?: number;
  offset?: number;
}

export interface ClipCounts {
  all: number;
  pinned: number;
  text: number;
  link: number;
  image: number;
  file: number;
  color: number;
  code: number;
  richText: number;
}

export interface ClipListResponse {
  items: ClipItem[];
  total: number;
  counts: ClipCounts;
}

export interface Collection {
  id: number;
  name: string;
  color: string;
  icon: string;
  sortOrder: number;
  itemCount: number;
  createdAt: number;
}

export interface WindowGeometry {
  x: number | null;
  y: number | null;
  width: number;
  height: number;
  dockMode: DockMode;
}

export interface AppSettings {
  shortcut: string;
  autoPaste: boolean;
  pastePlainByDefault: boolean;
  maxHistoryItems: number;
  retentionDays: number;
  privacyProtection: boolean;
  ignoredApps: string[];
  theme: ThemeMode;
  language: string;
  defaultView: ViewMode;
  launchAtLogin: boolean;
  autoCheckUpdates: boolean;
  suppressUpdatePrompt: boolean;
  monitoringPaused: boolean;
  windowGeometry: WindowGeometry;
}

export interface PermissionStatus {
  platform: string;
  accessibilityGranted: boolean;
  staleAfterUpgrade: boolean;
  everGranted: boolean;
  postUpdatePending: boolean;
  shouldAutoGuide: boolean;
  bundleId: string;
  needsPrompt: boolean;
  resetError: string | null;
}

export interface StorageStats {
  dataDir: string;
  dbBytes: number;
  blobBytes: number;
  totalItems: number;
  pinnedItems: number;
  collectionItems: number;
  portableMode: boolean;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseUrl: string;
  notes: string;
  assetName: string | null;
  assetUrl: string | null;
  assetSize: number | null;
  portableAssetName: string | null;
  portableAssetUrl: string | null;
  sha256Url: string | null;
  source: string;
}

export interface ReadyPkgInfo {
  version: string;
  filename: string;
  path: string;
  size: number;
  sha256: string;
  reusedCache: boolean;
  installerLaunched: boolean;
}

export interface CachedPkgFile {
  filename: string;
  path: string;
  version: string;
  size: number;
}

export interface PkgCleanupState {
  cacheDir: string;
  files: CachedPkgFile[];
  totalBytes: number;
  shouldAutoPrompt: boolean;
  upgradedFromPending: boolean;
  cleanedTempCount: number;
}

export interface DeletePkgResult {
  deletedCount: number;
  freedBytes: number;
  deletedFiles: string[];
}

export interface UpdateInstallResult {
  relaunching: boolean;
  fallbackManualPath: string | null;
  readyPkg: ReadyPkgInfo | null;
  message: string;
}

export interface UpdateProgressPayload {
  stage: string;
  downloadedBytes: number;
  totalBytes: number;
  percent: number;
  message: string | null;
  savedPath: string | null;
}

export interface AppInfo {
  name: string;
  version: string;
  repo: string;
  platform: string;
  arch: string;
  dataDir: string;
  portableMode: boolean;
}

export interface PasteResult {
  pasted: boolean;
  fallbackCopyOnly: boolean;
  reason: string | null;
}
