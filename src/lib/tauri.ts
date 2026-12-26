import type {
  AppInfo,
  AppSettings,
  ClipCounts,
  ClipItem,
  ClipListQuery,
  ClipListResponse,
  Collection,
  DeletePkgResult,
  DockMode,
  PasteResult,
  PermissionStatus,
  PkgCleanupState,
  StorageStats,
  UpdateInfo,
  UpdateInstallResult,
  UpdateProgressPayload,
} from "../types";

export const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

// ---------------------------------------------------------------------------
// Realistic browser mock state (used only when running outside Tauri shell)
// ---------------------------------------------------------------------------
const now = Date.now();
const sampleSvgThumb = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(
  `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="400" viewBox="0 0 640 400">
    <defs>
      <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#0ea5e9"/>
        <stop offset="52%" stop-color="#4f46e5"/>
        <stop offset="100%" stop-color="#0f172a"/>
      </linearGradient>
    </defs>
    <rect width="640" height="400" fill="url(#g)"/>
    <circle cx="150" cy="110" r="68" fill="#ffffff" fill-opacity="0.22"/>
    <rect x="88" y="196" width="464" height="148" rx="22" fill="#ffffff" fill-opacity="0.16" stroke="#ffffff" stroke-opacity="0.38" stroke-width="2"/>
    <rect x="122" y="232" width="180" height="18" rx="9" fill="#ffffff" fill-opacity="0.88"/>
    <rect x="122" y="266" width="320" height="12" rx="6" fill="#ffffff" fill-opacity="0.52"/>
    <rect x="122" y="294" width="240" height="12" rx="6" fill="#ffffff" fill-opacity="0.36"/>
    <circle cx="500" cy="272" r="24" fill="#30d158" fill-opacity="0.85"/>
  </svg>`
)}`;

let mockCollections: Collection[] = [
  { id: 1, name: "常用片段", color: "#0A84FF", icon: "star", sortOrder: 1, itemCount: 2, createdAt: now - 86_400_000 * 7 },
  { id: 2, name: "设计色板", color: "#A855F7", icon: "palette", sortOrder: 2, itemCount: 2, createdAt: now - 86_400_000 * 4 },
  { id: 3, name: "代码模板", color: "#30D158", icon: "code", sortOrder: 3, itemCount: 1, createdAt: now - 86_400_000 * 2 },
];

let mockClips: ClipItem[] = [
  {
    id: 101,
    kind: "code",
    contentHash: "mock-code-1",
    textContent: `app.liquid_glass().set_effect(\n  &window,\n  LiquidGlassConfig {\n    enabled: true,\n    corner_radius: 16.0,\n    tint_color: Some("#0b0d1578".into()),\n    variant: GlassMaterialVariant::HudWindow,\n  },\n)?;`,
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: null,
    colorRgb: null,
    sourceApp: "VS Code",
    sourceBundleId: "com.microsoft.VSCode",
    isPinned: true,
    copyCount: 6,
    charCount: 214,
    createdAt: now - 120_000,
    updatedAt: now - 45_000,
    byteSize: 214,
    collectionIds: [1, 3],
  },
  {
    id: 102,
    kind: "color",
    contentHash: "mock-color-1",
    textContent: "#0A84FF",
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: "#0A84FF",
    colorRgb: "rgb(10, 132, 255)",
    sourceApp: "Figma",
    sourceBundleId: "com.figma.Desktop",
    isPinned: true,
    copyCount: 11,
    charCount: 7,
    createdAt: now - 300_000,
    updatedAt: now - 180_000,
    byteSize: 7,
    collectionIds: [2],
  },
  {
    id: 103,
    kind: "image",
    contentHash: "mock-img-1",
    textContent: "Image 1920×1200",
    htmlContent: null,
    rtfContent: null,
    blobPath: "mock-hero",
    thumbPath: "mock-hero",
    imageWidth: 1920,
    imageHeight: 1200,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: null,
    colorRgb: null,
    sourceApp: "WhitePin",
    sourceBundleId: "com.baicai.whitepin",
    isPinned: false,
    copyCount: 2,
    charCount: 15,
    createdAt: now - 420_000,
    updatedAt: now - 420_000,
    byteSize: 642_180,
    collectionIds: [],
  },
  {
    id: 104,
    kind: "link",
    contentHash: "mock-link-1",
    textContent: "https://tauri.app/v2/reference/javascript/api/namespacewindow/",
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: null,
    colorRgb: null,
    sourceApp: "Safari",
    sourceBundleId: "com.apple.Safari",
    isPinned: false,
    copyCount: 3,
    charCount: 62,
    createdAt: now - 900_000,
    updatedAt: now - 840_000,
    byteSize: 62,
    collectionIds: [1],
  },
  {
    id: 105,
    kind: "text",
    contentHash: "mock-text-1",
    textContent: "WhitePaste 融合了 PasteNow 的液态玻璃界面、PastePal 的集合与快捷转换，以及 Ditto 的稳定内核和全键盘极速粘贴工作流。",
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: null,
    colorRgb: null,
    sourceApp: "Notes",
    sourceBundleId: "com.apple.Notes",
    isPinned: false,
    copyCount: 1,
    charCount: 64,
    createdAt: now - 1_500_000,
    updatedAt: now - 1_500_000,
    byteSize: 152,
    collectionIds: [],
  },
  {
    id: 106,
    kind: "color",
    contentHash: "mock-color-2",
    textContent: "#5E52EE",
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: "#5E52EE",
    colorRgb: "rgb(94, 82, 238)",
    sourceApp: "Figma",
    sourceBundleId: "com.figma.Desktop",
    isPinned: false,
    copyCount: 4,
    charCount: 7,
    createdAt: now - 2_200_000,
    updatedAt: now - 2_200_000,
    byteSize: 7,
    collectionIds: [2],
  },
  {
    id: 107,
    kind: "code",
    contentHash: "mock-json-1",
    textContent: `{"name":"WhitePaste","version":"1.0.0","engine":"tauri-2","platforms":["macos","windows"]}`,
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    fileTotalBytes: 0,
    colorHex: null,
    colorRgb: null,
    sourceApp: "Terminal",
    sourceBundleId: "com.apple.Terminal",
    isPinned: false,
    copyCount: 2,
    charCount: 90,
    createdAt: now - 3_600_000,
    updatedAt: now - 3_600_000,
    byteSize: 90,
    collectionIds: [],
  },
  {
    id: 108,
    kind: "file",
    contentHash: "mock-file-1",
    textContent: "/Users/baicai/Documents/WhitePaste-v1.0.0-macos.dmg\n/Users/baicai/Documents/SHA256SUMS.txt",
    htmlContent: null,
    rtfContent: null,
    blobPath: null,
    thumbPath: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [
      "/Users/baicai/Documents/WhitePaste-v1.0.0-macos.dmg",
      "/Users/baicai/Documents/SHA256SUMS.txt",
    ],
    fileTotalBytes: 14_820_400,
    colorHex: null,
    colorRgb: null,
    sourceApp: "Finder",
    sourceBundleId: "com.apple.finder",
    isPinned: false,
    copyCount: 1,
    charCount: 90,
    createdAt: now - 5_400_000,
    updatedAt: now - 5_400_000,
    byteSize: 14_820_400,
    collectionIds: [],
  },
];

let mockSettings: AppSettings = {
  shortcut: "CommandOrControl+Shift+V",
  autoPaste: true,
  pastePlainByDefault: false,
  maxHistoryItems: 2000,
  retentionDays: 90,
  privacyProtection: true,
  ignoredApps: ["1Password", "Bitwarden", "KeePassXC", "Keychain Access"],
  theme: "dark",
  language: "zh-CN",
  defaultView: "list",
  launchAtLogin: false,
  autoCheckUpdates: true,
  suppressUpdatePrompt: false,
  monitoringPaused: false,
  windowGeometry: { x: null, y: null, width: 940, height: 620, dockMode: "floating" },
};

function computeMockCounts(): ClipCounts {
  const counts: ClipCounts = {
    all: mockClips.length,
    pinned: 0,
    text: 0,
    link: 0,
    image: 0,
    file: 0,
    color: 0,
    code: 0,
    richText: 0,
  };
  for (const c of mockClips) {
    if (c.isPinned) counts.pinned += 1;
    if (c.kind === "text") counts.text += 1;
    else if (c.kind === "link") counts.link += 1;
    else if (c.kind === "image") counts.image += 1;
    else if (c.kind === "file") counts.file += 1;
    else if (c.kind === "color") counts.color += 1;
    else if (c.kind === "code") counts.code += 1;
    else if (c.kind === "rich_text") counts.richText += 1;
  }
  return counts;
}

function recalcMockCollectionCounts() {
  mockCollections = mockCollections.map((col) => ({
    ...col,
    itemCount: mockClips.filter((c) => c.collectionIds.includes(col.id)).length,
  }));
}

export const api = {
  async listClips(query: ClipListQuery): Promise<ClipListResponse> {
    if (isTauri) return call<ClipListResponse>("list_clips", { query });
    let items = [...mockClips];
    if (query.kind) items = items.filter((c) => c.kind === query.kind);
    if (query.pinnedOnly) items = items.filter((c) => c.isPinned);
    if (query.collectionId != null) {
      items = items.filter((c) => c.collectionIds.includes(query.collectionId!));
    }
    const q = (query.search ?? "").trim().toLowerCase();
    if (q) {
      items = items.filter(
        (c) =>
          (c.textContent ?? "").toLowerCase().includes(q) ||
          (c.sourceApp ?? "").toLowerCase().includes(q) ||
          (c.colorHex ?? "").toLowerCase().includes(q) ||
          c.filePaths.some((p) => p.toLowerCase().includes(q))
      );
    }
    items.sort((a, b) => Number(b.isPinned) - Number(a.isPinned) || b.updatedAt - a.updatedAt);
    return { items, total: items.length, counts: computeMockCounts() };
  },

  async getClipDetail(id: number): Promise<ClipItem | null> {
    if (isTauri) return call<ClipItem | null>("get_clip_detail", { id });
    return mockClips.find((c) => c.id === id) ?? null;
  },

  async getBlobPreview(relPath: string): Promise<string> {
    if (isTauri) return call<string>("get_blob_preview", { relPath });
    return sampleSvgThumb;
  },

  async pasteClip(id: number, plainText: boolean, copyOnly: boolean): Promise<PasteResult> {
    if (isTauri) return call<PasteResult>("paste_clip", { id, plainText, copyOnly });
    const item = mockClips.find((c) => c.id === id);
    if (item?.textContent && navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(item.textContent).catch(() => {});
    }
    return { pasted: !copyOnly, fallbackCopyOnly: false, reason: null };
  },

  async mergePasteClips(ids: number[], separator: string, copyOnly: boolean): Promise<PasteResult> {
    if (isTauri) return call<PasteResult>("merge_paste_clips", { ids, separator, copyOnly });
    const text = ids
      .map((id) => mockClips.find((c) => c.id === id)?.textContent ?? "")
      .filter(Boolean)
      .join(separator);
    if (text && navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text).catch(() => {});
    }
    return { pasted: !copyOnly, fallbackCopyOnly: false, reason: null };
  },

  async updateClipText(id: number, text: string): Promise<ClipItem> {
    if (isTauri) return call<ClipItem>("update_clip_text", { id, text });
    const idx = mockClips.findIndex((c) => c.id === id);
    if (idx === -1) throw new Error("clip not found");
    mockClips[idx] = { ...mockClips[idx], textContent: text, charCount: text.length, updatedAt: Date.now() };
    return mockClips[idx];
  },

  async togglePinClip(id: number): Promise<boolean> {
    if (isTauri) return call<boolean>("toggle_pin_clip", { id });
    const idx = mockClips.findIndex((c) => c.id === id);
    if (idx === -1) return false;
    const next = !mockClips[idx].isPinned;
    mockClips[idx] = { ...mockClips[idx], isPinned: next };
    return next;
  },

  async deleteClips(ids: number[]): Promise<number> {
    if (isTauri) return call<number>("delete_clips", { ids });
    const before = mockClips.length;
    mockClips = mockClips.filter((c) => !ids.includes(c.id));
    recalcMockCollectionCounts();
    return before - mockClips.length;
  },

  async clearHistory(includePinnedAndCollections: boolean): Promise<number> {
    if (isTauri) return call<number>("clear_history", { includePinnedAndCollections });
    const before = mockClips.length;
    mockClips = includePinnedAndCollections
      ? []
      : mockClips.filter((c) => c.isPinned || c.collectionIds.length > 0);
    recalcMockCollectionCounts();
    return before - mockClips.length;
  },

  async listCollections(): Promise<Collection[]> {
    if (isTauri) return call<Collection[]>("list_collections");
    recalcMockCollectionCounts();
    return [...mockCollections];
  },

  async createCollection(name: string, color: string, icon = "folder"): Promise<Collection> {
    if (isTauri) return call<Collection>("create_collection", { name, color, icon });
    const col: Collection = {
      id: Date.now(),
      name,
      color,
      icon,
      sortOrder: mockCollections.length + 1,
      itemCount: 0,
      createdAt: Date.now(),
    };
    mockCollections.push(col);
    return col;
  },

  async updateCollection(id: number, name: string, color: string, icon = "folder"): Promise<void> {
    if (isTauri) return call<void>("update_collection", { id, name, color, icon });
    mockCollections = mockCollections.map((c) => (c.id === id ? { ...c, name, color, icon } : c));
  },

  async deleteCollection(id: number): Promise<void> {
    if (isTauri) return call<void>("delete_collection", { id });
    mockCollections = mockCollections.filter((c) => c.id !== id);
    mockClips = mockClips.map((c) => ({
      ...c,
      collectionIds: c.collectionIds.filter((cid) => cid !== id),
    }));
  },

  async setClipCollections(clipId: number, collectionIds: number[]): Promise<void> {
    if (isTauri) return call<void>("set_clip_collections", { clipId, collectionIds });
    mockClips = mockClips.map((c) => (c.id === clipId ? { ...c, collectionIds } : c));
    recalcMockCollectionCounts();
  },

  async getSettings(): Promise<AppSettings> {
    if (isTauri) return call<AppSettings>("get_settings");
    return { ...mockSettings };
  },

  async saveSettings(newSettings: AppSettings): Promise<AppSettings> {
    if (isTauri) return call<AppSettings>("save_settings", { newSettings });
    mockSettings = { ...newSettings };
    return { ...mockSettings };
  },

  async setMonitoringPaused(paused: boolean): Promise<boolean> {
    if (isTauri) return call<boolean>("set_monitoring_paused", { paused });
    mockSettings.monitoringPaused = paused;
    return paused;
  },

  async getStorageStats(): Promise<StorageStats> {
    if (isTauri) return call<StorageStats>("get_storage_stats");
    return {
      dataDir: "~/Library/Application Support/WhitePaste",
      dbBytes: 245_760,
      blobBytes: 642_180,
      totalItems: mockClips.length,
      pinnedItems: mockClips.filter((c) => c.isPinned).length,
      collectionItems: mockClips.filter((c) => c.collectionIds.length > 0).length,
      portableMode: false,
    };
  },

  async exportBackup(path: string): Promise<number> {
    if (isTauri) return call<number>("export_backup", { path });
    return mockClips.length;
  },

  async importBackup(path: string): Promise<number> {
    if (isTauri) return call<number>("import_backup", { path });
    return 0;
  },

  async setDockMode(mode: DockMode): Promise<void> {
    if (isTauri) return call<void>("set_dock_mode", { mode });
    mockSettings.windowGeometry.dockMode = mode;
  },

  async saveWindowGeometry(): Promise<void> {
    if (isTauri) return call<void>("save_window_geometry");
  },

  async hideMainWindow(): Promise<void> {
    if (isTauri) return call<void>("hide_main_window");
  },

  async getPermissionStatus(): Promise<PermissionStatus> {
    if (isTauri) return call<PermissionStatus>("get_permission_status");
    const isPermPreview =
      typeof window !== "undefined" &&
      new URLSearchParams(window.location.search).get("guide") === "perm";
    if (isPermPreview) {
      return {
        platform: "macos",
        accessibilityGranted: false,
        staleAfterUpgrade: true,
        everGranted: true,
        postUpdatePending: true,
        shouldAutoGuide: true,
        bundleId: "com.baicai.whitepaste",
        needsPrompt: true,
        resetError: null,
      };
    }
    return {
      platform: "macos",
      accessibilityGranted: true,
      staleAfterUpgrade: false,
      everGranted: true,
      postUpdatePending: false,
      shouldAutoGuide: false,
      bundleId: "com.baicai.whitepaste",
      needsPrompt: false,
      resetError: null,
    };
  },

  async requestAccessibility(): Promise<boolean> {
    if (isTauri) return call<boolean>("request_accessibility");
    return true;
  },

  async openAccessibilitySettings(): Promise<void> {
    if (isTauri) return call<void>("open_accessibility_settings");
  },

  async resetAccessibilityTcc(): Promise<PermissionStatus> {
    if (isTauri) return call<PermissionStatus>("reset_accessibility_tcc");
    return this.getPermissionStatus();
  },

  async dismissPermissionGuide(): Promise<void> {
    if (isTauri) return call<void>("dismiss_permission_guide");
  },

  async relaunchApp(): Promise<void> {
    if (isTauri) return call<void>("relaunch_app");
  },

  async checkForUpdates(): Promise<UpdateInfo> {
    if (isTauri) return call<UpdateInfo>("check_for_updates");
    const mode =
      typeof window !== "undefined"
        ? new URLSearchParams(window.location.search).get("update")
        : null;
    if (mode === "ready") {
      return {
        currentVersion: "1.0.0",
        latestVersion: "1.1.0",
        hasUpdate: true,
        releaseUrl: "https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.1.0",
        notes: "- 升级专属更新缓存与系统原生 .pkg 安装器\n- 新增双入口安装包清理与暂保留防打扰策略",
        assetName: "WhitePaste-v1.1.0-macos.pkg",
        assetUrl: "https://github.com/Baicaioo1/WhitePaste/releases/download/v1.1.0/WhitePaste-v1.1.0-macos.pkg",
        assetSize: 4_928_307,
        portableAssetName: null,
        portableAssetUrl: null,
        sha256Url: null,
        source: "mock",
      };
    }
    return {
      currentVersion: "1.0.0",
      latestVersion: "1.0.0",
      hasUpdate: false,
      releaseUrl: "https://github.com/Baicaioo1/WhitePaste/releases",
      notes: "WhitePaste v1.0.0 首个双端正式版：PasteNow 液态玻璃界面 + PastePal 集合与快捷转换 + Ditto 稳态内核。",
      assetName: null,
      assetUrl: null,
      assetSize: null,
      portableAssetName: null,
      portableAssetUrl: null,
      sha256Url: null,
      source: "mock",
    };
  },

  async installUpdateAndRelaunch(info: UpdateInfo): Promise<UpdateInstallResult> {
    if (isTauri) return call<UpdateInstallResult>("install_update_and_relaunch", { info });
    const filename = info.assetName || `WhitePaste-v${info.latestVersion}-macos.pkg`;
    return {
      relaunching: false,
      fallbackManualPath: `~/Library/Caches/com.baicai.whitepaste/Updates/${filename}`,
      readyPkg: {
        version: info.latestVersion,
        filename,
        path: `~/Library/Caches/com.baicai.whitepaste/Updates/${filename}`,
        size: info.assetSize ?? 4_928_307,
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        reusedCache: false,
        installerLaunched: true,
      },
      message: "安装包已就绪并已打开系统安装器",
    };
  },

  async inspectUpdateCacheCleanup(): Promise<PkgCleanupState> {
    if (isTauri) return call<PkgCleanupState>("inspect_update_cache_cleanup");
    const mode =
      typeof window !== "undefined"
        ? new URLSearchParams(window.location.search).get("update")
        : null;
    if (mode === "cleanup") {
      return {
        cacheDir: "~/Library/Caches/com.baicai.whitepaste/Updates",
        files: [
          {
            filename: "WhitePaste-v1.0.0-macos.pkg",
            path: "~/Library/Caches/com.baicai.whitepaste/Updates/WhitePaste-v1.0.0-macos.pkg",
            version: "1.0.0",
            size: 4_928_307,
          },
        ],
        totalBytes: 4_928_307,
        shouldAutoPrompt: true,
        upgradedFromPending: true,
        cleanedTempCount: 1,
      };
    }
    return {
      cacheDir: "~/Library/Caches/com.baicai.whitepaste/Updates",
      files: [],
      totalBytes: 0,
      shouldAutoPrompt: false,
      upgradedFromPending: false,
      cleanedTempCount: 0,
    };
  },

  async openPkgInstaller(path: string): Promise<void> {
    if (isTauri) return call<void>("open_pkg_installer", { path });
  },

  async revealUpdateFile(path: string): Promise<void> {
    if (isTauri) return call<void>("reveal_update_file", { path });
  },

  async deleteReadyUpdatePkg(filename: string): Promise<DeletePkgResult> {
    if (isTauri) return call<DeletePkgResult>("delete_ready_update_pkg", { filename });
    return { deletedCount: 1, freedBytes: 4_928_307, deletedFiles: [filename] };
  },

  async deleteObsoleteUpdatePkgs(): Promise<DeletePkgResult> {
    if (isTauri) return call<DeletePkgResult>("delete_obsolete_update_pkgs");
    return { deletedCount: 1, freedBytes: 4_928_307, deletedFiles: ["WhitePaste-v1.0.0-macos.pkg"] };
  },

  async ignoreObsoleteUpdatePkgs(): Promise<string[]> {
    if (isTauri) return call<string[]>("ignore_obsolete_update_pkgs");
    return ["WhitePaste-v1.0.0-macos.pkg"];
  },

  async quitForInstaller(): Promise<void> {
    if (isTauri) return call<void>("quit_for_installer");
  },

  async downloadUpdate(assetUrl: string, assetName: string, sha256Url: string | null): Promise<string> {
    if (isTauri) return call<string>("download_update", { assetUrl, assetName, sha256Url });
    return `/Downloads/${assetName}`;
  },

  async cancelUpdateDownload(): Promise<void> {
    if (isTauri) return call<void>("cancel_update_download");
  },

  async openDownloadedUpdate(): Promise<void> {
    if (isTauri) return call<void>("open_downloaded_update");
  },

  async getAppInfo(): Promise<AppInfo> {
    if (isTauri) return call<AppInfo>("get_app_info");
    return {
      name: "WhitePaste",
      version: "1.0.0",
      repo: "Baicaioo1/WhitePaste",
      platform: "macos",
      arch: "aarch64",
      dataDir: "~/Library/Application Support/WhitePaste",
      portableMode: false,
    };
  },

  async startWindowDragging(): Promise<void> {
    if (!isTauri) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().startDragging();
  },

  async listenEvent<T>(name: string, handler: (payload: T) => void): Promise<() => void> {
    if (!isTauri) return () => {};
    const { listen } = await import("@tauri-apps/api/event");
    const unlisten = await listen<T>(name, (ev) => handler(ev.payload));
    return unlisten;
  },

  async openExternal(url: string): Promise<void> {
    if (!isTauri) {
      window.open(url, "_blank", "noopener,noreferrer");
      return;
    }
    const { openUrl } = await import("@tauri-apps/plugin-opener");
    await openUrl(url);
  },

  async saveFileDialog(defaultName: string): Promise<string | null> {
    if (!isTauri) return null;
    const { save } = await import("@tauri-apps/plugin-dialog");
    return save({ defaultPath: defaultName, filters: [{ name: "JSON", extensions: ["json"] }] });
  },

  async openFileDialog(): Promise<string | null> {
    if (!isTauri) return null;
    const { open } = await import("@tauri-apps/plugin-dialog");
    const res = await open({ multiple: false, filters: [{ name: "JSON", extensions: ["json"] }] });
    return typeof res === "string" ? res : null;
  },
};

export type { UpdateProgressPayload };
