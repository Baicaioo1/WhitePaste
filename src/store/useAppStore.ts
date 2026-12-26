import { create } from "zustand";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";
import type {
  AppInfo,
  AppSettings,
  ClipCounts,
  ClipItem,
  ClipKind,
  Collection,
  DockMode,
  PermissionStatus,
  PkgCleanupState,
  ReadyPkgInfo,
  StorageStats,
  UpdateInfo,
  UpdateProgressPayload,
  ViewMode,
} from "../types";

export interface ToastMessage {
  id: number;
  text: string;
  tone?: "info" | "ok" | "warn" | "danger";
  actionLabel?: string;
  onAction?: () => void;
}

export type FilterMode = "all" | "pinned" | ClipKind;

interface AppStore {
  clips: ClipItem[];
  total: number;
  counts: ClipCounts;
  collections: Collection[];
  blobCache: Record<string, string>;

  search: string;
  filter: FilterMode;
  activeCollectionId: number | null;
  selectedId: number | null;
  selectedIds: number[];

  viewMode: ViewMode;
  dockMode: DockMode;
  inspectorOpen: boolean;
  quickLookOpen: boolean;
  settingsOpen: boolean;
  settingsTab: "general" | "storage" | "privacy" | "permissions" | "updates";
  updateModalOpen: boolean;
  permissionGuideOpen: boolean;
  permissionResetting: boolean;

  settings: AppSettings | null;
  appInfo: AppInfo | null;
  permissions: PermissionStatus | null;
  storageStats: StorageStats | null;
  updateInfo: UpdateInfo | null;
  updateChecking: boolean;
  updateProgress: UpdateProgressPayload | null;
  readyPkg: ReadyPkgInfo | null;
  readyDeletedNotice: string | null;
  pkgCleanup: PkgCleanupState | null;
  cleanupFreedNotice: string | null;
  cleanupDismissed: boolean;
  toasts: ToastMessage[];

  init: () => Promise<void>;
  refreshClips: () => Promise<void>;
  refreshCollections: () => Promise<void>;
  refreshPermissions: () => Promise<void>;
  refreshStorageStats: () => Promise<void>;
  loadBlobPreview: (relPath: string) => Promise<void>;

  setSearch: (q: string) => void;
  setFilter: (f: FilterMode) => void;
  setActiveCollection: (id: number | null) => void;
  setSelectedId: (id: number | null) => void;
  toggleMultiSelect: (id: number) => void;
  clearMultiSelect: () => void;
  moveSelection: (delta: number) => void;

  setViewMode: (m: ViewMode) => void;
  setDockMode: (m: DockMode) => Promise<void>;
  setInspectorOpen: (open: boolean) => void;
  setQuickLookOpen: (open: boolean) => void;
  openSettings: (tab?: AppStore["settingsTab"]) => void;
  closeSettings: () => void;
  setUpdateModalOpen: (open: boolean) => void;
  setPermissionGuideOpen: (open: boolean) => void;
  resetPermissionsWithGuide: () => Promise<void>;
  dismissPermissionGuide: () => Promise<void>;
  relaunchApp: () => Promise<void>;

  pasteSelected: (id: number, plainText?: boolean, copyOnly?: boolean) => Promise<void>;
  mergePasteSelected: (separator: string) => Promise<void>;
  updateClipText: (id: number, text: string) => Promise<void>;
  togglePin: (id: number) => Promise<void>;
  deleteSelected: (ids: number[]) => Promise<void>;
  clearHistory: (includePinned: boolean) => Promise<void>;

  createCollection: (name: string, color: string) => Promise<void>;
  deleteCollection: (id: number) => Promise<void>;
  toggleClipCollection: (clipId: number, collectionId: number) => Promise<void>;

  saveSettings: (next: AppSettings) => Promise<boolean>;
  toggleMonitoring: () => Promise<void>;
  checkForUpdates: (silent?: boolean) => Promise<void>;
  refreshPkgCleanup: (autoOpenIfNeeded?: boolean) => Promise<void>;
  startUpdateDownload: () => Promise<void>;
  cancelUpdateDownload: () => Promise<void>;
  openReadyInstaller: () => Promise<void>;
  revealUpdatePath: (path: string) => Promise<void>;
  deleteReadyPkg: () => Promise<void>;
  deleteObsoletePkgs: () => Promise<void>;
  keepObsoletePkgs: () => Promise<void>;
  quitForInstaller: () => Promise<void>;
  pushToast: (toast: Omit<ToastMessage, "id">) => void;
  dismissToast: (id: number) => void;
}

const emptyCounts: ClipCounts = {
  all: 0,
  pinned: 0,
  text: 0,
  link: 0,
  image: 0,
  file: 0,
  color: 0,
  code: 0,
  richText: 0,
};

let toastSeq = 1;
let listSeq = 0;
let searchDebounceTimer: ReturnType<typeof setTimeout> | null = null;
const MAX_BLOB_CACHE_ENTRIES = 120;
const inFlightBlobs = new Set<string>();
const blobLruOrder: string[] = [];

function putBlobLru(cache: Record<string, string>, relPath: string, dataUrl: string): Record<string, string> {
  const existingIdx = blobLruOrder.indexOf(relPath);
  if (existingIdx >= 0) blobLruOrder.splice(existingIdx, 1);
  blobLruOrder.push(relPath);
  const next = { ...cache, [relPath]: dataUrl };
  while (blobLruOrder.length > MAX_BLOB_CACHE_ENTRIES) {
    const oldest = blobLruOrder.shift();
    if (oldest) delete next[oldest];
  }
  return next;
}

function evictBlobPaths(cache: Record<string, string>, paths: string[]): Record<string, string> {
  if (paths.length === 0) return cache;
  const next = { ...cache };
  for (const p of paths) {
    delete next[p];
    const idx = blobLruOrder.indexOf(p);
    if (idx >= 0) blobLruOrder.splice(idx, 1);
  }
  return next;
}

export const useAppStore = create<AppStore>((set, get) => ({
  clips: [],
  total: 0,
  counts: emptyCounts,
  collections: [],
  blobCache: {},

  search: "",
  filter: "all",
  activeCollectionId: null,
  selectedId: null,
  selectedIds: [],

  viewMode: "list",
  dockMode: "floating",
  inspectorOpen: true,
  quickLookOpen: false,
  settingsOpen: false,
  settingsTab: "general",
  updateModalOpen: false,
  permissionGuideOpen: false,
  permissionResetting: false,

  settings: null,
  appInfo: null,
  permissions: null,
  storageStats: null,
  updateInfo: null,
  updateChecking: false,
  updateProgress: null,
  readyPkg: null,
  readyDeletedNotice: null,
  pkgCleanup: null,
  cleanupFreedNotice: null,
  cleanupDismissed: false,
  toasts: [],

  async init() {
    const [settings, appInfo, permissions, collections] = await Promise.all([
      api.getSettings(),
      api.getAppInfo(),
      api.getPermissionStatus(),
      api.listCollections(),
    ]);
    set({
      settings,
      appInfo,
      permissions,
      collections,
      viewMode: settings.defaultView === "grid" ? "grid" : "list",
      dockMode: settings.windowGeometry.dockMode,
      ...(permissions.shouldAutoGuide ? { permissionGuideOpen: true } : {}),
    });
    await get().refreshClips();
    void get().refreshPkgCleanup(true);
    if (settings.autoCheckUpdates && !settings.suppressUpdatePrompt) {
      void get().checkForUpdates(true);
    }
  },

  async refreshClips() {
    const seq = ++listSeq;
    const { search, filter, activeCollectionId, selectedId } = get();
    const res = await api.listClips({
      search: search.trim() || null,
      kind: filter !== "all" && filter !== "pinned" ? filter : null,
      pinnedOnly: filter === "pinned" ? true : null,
      collectionId: activeCollectionId,
      limit: 500,
    });
    if (seq !== listSeq) return;
    const stillExists = selectedId != null && res.items.some((c) => c.id === selectedId);
    set({
      clips: res.items,
      total: res.total,
      counts: res.counts,
      selectedId: stillExists ? selectedId : res.items[0]?.id ?? null,
    });
  },

  async refreshCollections() {
    const collections = await api.listCollections();
    set({ collections });
  },

  async refreshPermissions() {
    const permissions = await api.getPermissionStatus();
    set({ permissions });
  },

  async refreshStorageStats() {
    const storageStats = await api.getStorageStats();
    set({ storageStats });
  },

  async loadBlobPreview(relPath: string) {
    if (!relPath || get().blobCache[relPath] || inFlightBlobs.has(relPath)) return;
    inFlightBlobs.add(relPath);
    try {
      const dataUrl = await api.getBlobPreview(relPath);
      set((s) => ({ blobCache: putBlobLru(s.blobCache, relPath, dataUrl) }));
    } catch {
      // Missing thumbnail is handled softly by card placeholder
    } finally {
      inFlightBlobs.delete(relPath);
    }
  },

  setSearch(q) {
    set({ search: q });
    if (searchDebounceTimer != null) clearTimeout(searchDebounceTimer);
    if (!q.trim()) {
      searchDebounceTimer = null;
      void get().refreshClips();
      return;
    }
    searchDebounceTimer = setTimeout(() => {
      searchDebounceTimer = null;
      void get().refreshClips();
    }, 120);
  },

  setFilter(f) {
    set({ filter: f, activeCollectionId: null, selectedIds: [] });
    void get().refreshClips();
  },

  setActiveCollection(id) {
    set({ activeCollectionId: id, filter: "all", selectedIds: [] });
    void get().refreshClips();
  },

  setSelectedId(id) {
    set({ selectedId: id, selectedIds: [] });
  },

  toggleMultiSelect(id) {
    set((s) => {
      const exists = s.selectedIds.includes(id);
      const next = exists ? s.selectedIds.filter((x) => x !== id) : [...s.selectedIds, id];
      return { selectedIds: next, selectedId: id };
    });
  },

  clearMultiSelect() {
    set({ selectedIds: [] });
  },

  moveSelection(delta) {
    const { clips, selectedId } = get();
    if (clips.length === 0) return;
    const curIdx = clips.findIndex((c) => c.id === selectedId);
    const nextIdx =
      curIdx === -1
        ? 0
        : Math.max(0, Math.min(clips.length - 1, curIdx + delta));
    set({ selectedId: clips[nextIdx].id, selectedIds: [] });
  },

  setViewMode(m) {
    set({ viewMode: m });
    const s = get().settings;
    if (s) {
      void api.saveSettings({ ...s, defaultView: m }).then((saved) => set({ settings: saved }));
    }
  },

  async setDockMode(m) {
    set({ dockMode: m, inspectorOpen: m === "floating" ? get().inspectorOpen : false });
    await api.setDockMode(m);
    const s = get().settings;
    if (s) {
      set({ settings: { ...s, windowGeometry: { ...s.windowGeometry, dockMode: m } } });
    }
  },

  setInspectorOpen(open) {
    set({ inspectorOpen: open });
  },

  setQuickLookOpen(open) {
    set({ quickLookOpen: open });
  },

  openSettings(tab = "general") {
    set({ settingsOpen: true, settingsTab: tab });
    void get().refreshPermissions();
    void get().refreshStorageStats();
  },

  closeSettings() {
    set({ settingsOpen: false });
  },

  setUpdateModalOpen(open) {
    set({ updateModalOpen: open });
  },

  setPermissionGuideOpen(open) {
    set({ permissionGuideOpen: open });
  },

  async resetPermissionsWithGuide() {
    set({ permissionResetting: true });
    try {
      const next = await api.resetAccessibilityTcc();
      set({ permissions: next, permissionResetting: false });
      if (next.accessibilityGranted) {
        set({ permissionGuideOpen: false });
        const t = tFor(get().settings?.language ?? "zh-CN");
        get().pushToast({ text: t.permStep2Active, tone: "ok" });
      }
    } catch (e) {
      set({ permissionResetting: false });
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async dismissPermissionGuide() {
    set({ permissionGuideOpen: false });
    await api.dismissPermissionGuide();
    await get().refreshPermissions();
  },

  async relaunchApp() {
    const fresh = await api.getPermissionStatus();
    set({ permissions: fresh });
    if (fresh.accessibilityGranted && get().permissionGuideOpen) {
      set({ permissionGuideOpen: false });
      const t = tFor(get().settings?.language ?? "zh-CN");
      get().pushToast({ text: t.permStep2Active, tone: "ok" });
      return;
    }
    await api.relaunchApp();
  },

  async pasteSelected(id, plainText = false, copyOnly = false) {
    const t = tFor(get().settings?.language ?? "zh-CN");
    try {
      const res = await api.pasteClip(id, plainText, copyOnly);
      if (res.fallbackCopyOnly) {
        get().pushToast({
          text: t.missingAxToast,
          tone: "warn",
          actionLabel: t.goAuthorize,
          onAction: () => get().openSettings("permissions"),
        });
      } else if (copyOnly || !res.pasted) {
        get().pushToast({ text: t.copiedToast, tone: "ok" });
      } else {
        get().pushToast({ text: t.pastedToast, tone: "ok" });
      }
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async mergePasteSelected(separator) {
    const { selectedIds, settings } = get();
    if (selectedIds.length < 2) return;
    const t = tFor(settings?.language ?? "zh-CN");
    try {
      const res = await api.mergePasteClips(selectedIds, separator, false);
      set({ selectedIds: [] });
      if (res.fallbackCopyOnly) {
        get().pushToast({
          text: t.missingAxToast,
          tone: "warn",
          actionLabel: t.goAuthorize,
          onAction: () => get().openSettings("permissions"),
        });
      } else {
        get().pushToast({ text: t.mergedToast(selectedIds.length), tone: "ok" });
      }
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async updateClipText(id, text) {
    const t = tFor(get().settings?.language ?? "zh-CN");
    await api.updateClipText(id, text);
    await get().refreshClips();
    get().pushToast({ text: t.savedToast, tone: "ok" });
  },

  async togglePin(id) {
    await api.togglePinClip(id);
    await get().refreshClips();
  },

  async deleteSelected(ids) {
    if (ids.length === 0) return;
    const t = tFor(get().settings?.language ?? "zh-CN");
    const removedBlobPaths: string[] = [];
    for (const c of get().clips) {
      if (ids.includes(c.id)) {
        if (c.thumbPath) removedBlobPaths.push(c.thumbPath);
        if (c.blobPath) removedBlobPaths.push(c.blobPath);
      }
    }
    await api.deleteClips(ids);
    set((s) => ({
      selectedIds: [],
      blobCache: evictBlobPaths(s.blobCache, removedBlobPaths),
    }));
    await Promise.all([get().refreshClips(), get().refreshCollections()]);
    get().pushToast({ text: t.deletedToast(ids.length), tone: "info" });
  },

  async clearHistory(includePinned) {
    await api.clearHistory(includePinned);
    blobLruOrder.length = 0;
    set({ blobCache: {} });
    await Promise.all([get().refreshClips(), get().refreshCollections(), get().refreshStorageStats()]);
  },

  async createCollection(name, color) {
    if (!name.trim()) return;
    await api.createCollection(name.trim(), color, "folder");
    await get().refreshCollections();
  },

  async deleteCollection(id) {
    await api.deleteCollection(id);
    if (get().activeCollectionId === id) {
      set({ activeCollectionId: null });
    }
    await Promise.all([get().refreshCollections(), get().refreshClips()]);
  },

  async toggleClipCollection(clipId, collectionId) {
    const clip = get().clips.find((c) => c.id === clipId);
    if (!clip) return;
    const next = clip.collectionIds.includes(collectionId)
      ? clip.collectionIds.filter((id) => id !== collectionId)
      : [...clip.collectionIds, collectionId];
    await api.setClipCollections(clipId, next);
    await Promise.all([get().refreshClips(), get().refreshCollections()]);
  },

  async saveSettings(next) {
    try {
      const saved = await api.saveSettings(next);
      set({ settings: saved });
      return true;
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
      return false;
    }
  },

  async toggleMonitoring() {
    const cur = get().settings?.monitoringPaused ?? false;
    const next = await api.setMonitoringPaused(!cur);
    const s = get().settings;
    if (s) set({ settings: { ...s, monitoringPaused: next } });
  },

  async checkForUpdates(silent = false) {
    set({ updateChecking: true, readyDeletedNotice: null });
    try {
      const info = await api.checkForUpdates();
      set({ updateInfo: info, updateChecking: false });
      if (info.hasUpdate) {
        if (!silent && !get().settings?.suppressUpdatePrompt) {
          set({ updateModalOpen: true });
        }
      } else if (!silent) {
        await get().refreshPkgCleanup(false);
        const cleanup = get().pkgCleanup;
        if (cleanup && cleanup.files.length > 0) {
          set({ cleanupDismissed: false, cleanupFreedNotice: null, updateModalOpen: true });
        }
      }
    } catch (e) {
      set({ updateChecking: false });
      if (!silent) {
        get().pushToast({ text: String(e), tone: "danger" });
      }
    }
  },

  async refreshPkgCleanup(autoOpenIfNeeded = false) {
    try {
      const state = await api.inspectUpdateCacheCleanup();
      set({ pkgCleanup: state });
      if (autoOpenIfNeeded && state.shouldAutoPrompt && state.files.length > 0) {
        const curVersion = get().appInfo?.version ?? "1.0.0";
        if (!get().updateInfo) {
          set({
            updateInfo: {
              currentVersion: curVersion,
              latestVersion: curVersion,
              hasUpdate: false,
              releaseUrl: "https://github.com/Baicaioo1/WhitePaste/releases",
              notes: "",
              assetName: null,
              assetUrl: null,
              assetSize: null,
              portableAssetName: null,
              portableAssetUrl: null,
              sha256Url: null,
              source: "local_cache",
            },
          });
        }
        set({ cleanupDismissed: false, cleanupFreedNotice: null, updateModalOpen: true });
      }
    } catch {
      // Ignore transient cache inspection errors
    }
  },

  async startUpdateDownload() {
    const info = get().updateInfo;
    if (!info?.assetUrl && !info?.portableAssetUrl) return;
    set({
      readyDeletedNotice: null,
      updateProgress: {
        stage: "downloading",
        downloadedBytes: 0,
        totalBytes: info.assetSize ?? 0,
        percent: 0,
        message: null,
        savedPath: null,
      },
    });
    try {
      const res = await api.installUpdateAndRelaunch(info);
      if (res.readyPkg) {
        set({
          readyPkg: res.readyPkg,
          updateProgress: {
            stage: "ready",
            downloadedBytes: res.readyPkg.size,
            totalBytes: res.readyPkg.size,
            percent: 100,
            message: res.message,
            savedPath: res.readyPkg.path,
          },
        });
      } else {
        set({
          updateProgress: {
            stage: "done",
            downloadedBytes: info.assetSize ?? 0,
            totalBytes: info.assetSize ?? 0,
            percent: 100,
            message: res.message,
            savedPath: res.fallbackManualPath,
          },
        });
      }
    } catch (e) {
      set({ updateProgress: null });
      if (String(e) !== "cancelled") {
        get().pushToast({ text: String(e), tone: "danger" });
      }
    }
  },

  async openReadyInstaller() {
    const pkg = get().readyPkg;
    if (!pkg) return;
    try {
      await api.openPkgInstaller(pkg.path);
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async revealUpdatePath(path) {
    try {
      await api.revealUpdateFile(path);
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async deleteReadyPkg() {
    const pkg = get().readyPkg;
    if (!pkg) return;
    const t = tFor(get().settings?.language ?? "zh-CN");
    try {
      const res = await api.deleteReadyUpdatePkg(pkg.filename);
      const mb = res.freedBytes > 0 ? `${Math.max(0.1, res.freedBytes / (1024 * 1024)).toFixed(1)} MB` : "0.0 MB";
      set({
        readyPkg: null,
        updateProgress: null,
        readyDeletedNotice: t.pkgDeletedNotice(mb),
      });
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async deleteObsoletePkgs() {
    const t = tFor(get().settings?.language ?? "zh-CN");
    try {
      const res = await api.deleteObsoleteUpdatePkgs();
      const mb = res.freedBytes > 0 ? `${Math.max(0.1, res.freedBytes / (1024 * 1024)).toFixed(1)} MB` : "0.0 MB";
      const cur = get().pkgCleanup;
      set({
        pkgCleanup: cur
          ? { ...cur, files: [], totalBytes: 0, shouldAutoPrompt: false }
          : null,
        cleanupFreedNotice: t.cleanupPromptFreed(mb),
      });
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async keepObsoletePkgs() {
    try {
      await api.ignoreObsoleteUpdatePkgs();
      const cur = get().pkgCleanup;
      set({
        cleanupDismissed: true,
        pkgCleanup: cur ? { ...cur, shouldAutoPrompt: false } : null,
      });
    } catch (e) {
      get().pushToast({ text: String(e), tone: "danger" });
    }
  },

  async quitForInstaller() {
    // Close all modals and auxiliary views first so macOS Installer replaces cleanly.
    set({
      quickLookOpen: false,
      settingsOpen: false,
      updateModalOpen: false,
      permissionGuideOpen: false,
    });
    await api.quitForInstaller();
  },

  async cancelUpdateDownload() {
    await api.cancelUpdateDownload();
    set({ updateProgress: null });
  },

  pushToast(toast) {
    const id = toastSeq++;
    set((s) => ({ toasts: [...s.toasts.slice(-2), { ...toast, id }] }));
    window.setTimeout(() => {
      get().dismissToast(id);
    }, 3200);
  },

  dismissToast(id) {
    set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) }));
  },
}));
