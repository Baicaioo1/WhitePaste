import { describe, it, expect, beforeEach } from "vitest";
import { useAppStore } from "./useAppStore";

describe("useAppStore", () => {
  beforeEach(async () => {
    useAppStore.setState({
      search: "",
      filter: "all",
      activeCollectionId: null,
      selectedIds: [],
    });
    await useAppStore.getState().init();
  });

  it("filters by kind and search keyword", async () => {
    useAppStore.getState().setFilter("color");
    await new Promise((r) => setTimeout(r, 20));
    const colors = useAppStore.getState().clips;
    expect(colors.length).toBeGreaterThan(0);
    expect(colors.every((c) => c.kind === "color")).toBe(true);

    useAppStore.getState().setFilter("all");
    useAppStore.getState().setSearch("WhitePaste");
    await new Promise((r) => setTimeout(r, 180));
    const searched = useAppStore.getState().clips;
    expect(searched.length).toBeGreaterThan(0);
  });

  it("evicts deleted image blobCache entries and ignores stale out-of-order listClips responses", async () => {
    const { api } = await import("../lib/tauri");
    const origList = api.listClips;
    useAppStore.setState({
      blobCache: { "a.thumb.png": "data:a", "a.png": "data:full" },
      clips: [
        {
          id: 901,
          kind: "image",
          contentHash: "ih1",
          textContent: "Image 10x10",
          htmlContent: null,
          rtfContent: null,
          blobPath: "a.png",
          thumbPath: "a.thumb.png",
          imageWidth: 10,
          imageHeight: 10,
          filePaths: [],
          fileTotalBytes: 0,
          colorHex: null,
          colorRgb: null,
          sourceApp: "Preview",
          sourceBundleId: null,
          isPinned: false,
          copyCount: 1,
          charCount: 0,
          createdAt: 1,
          updatedAt: 1,
          byteSize: 10,
          collectionIds: [],
        },
      ],
    });
    await useAppStore.getState().deleteSelected([901]);
    expect(useAppStore.getState().blobCache["a.thumb.png"]).toBeUndefined();
    expect(useAppStore.getState().blobCache["a.png"]).toBeUndefined();

    let resolveSlow!: (v: Awaited<ReturnType<typeof origList>>) => void;
    let callIdx = 0;
    api.listClips = () => {
      callIdx += 1;
      if (callIdx === 1) {
        return new Promise((r) => {
          resolveSlow = r;
        });
      }
      return Promise.resolve({
        items: [useAppStore.getState().clips[0] ?? {
          id: 2, kind: "text", contentHash: "new", textContent: "NEW", htmlContent: null, rtfContent: null,
          blobPath: null, thumbPath: null, imageWidth: null, imageHeight: null, filePaths: [], fileTotalBytes: 0,
          colorHex: null, colorRgb: null, sourceApp: null, sourceBundleId: null, isPinned: false, copyCount: 1,
          charCount: 3, createdAt: 1, updatedAt: 1, byteSize: 3, collectionIds: [],
        }],
        total: 1,
        counts: useAppStore.getState().counts,
      });
    };
    try {
      const pSlow = useAppStore.getState().refreshClips();
      const pFast = useAppStore.getState().refreshClips();
      await pFast;
      const fastItems = useAppStore.getState().clips;
      resolveSlow({ items: [], total: 0, counts: useAppStore.getState().counts });
      await pSlow;
      expect(useAppStore.getState().clips).toEqual(fastItems);
    } finally {
      api.listClips = origList;
    }
  });

  it("tracks multi-select toggle order and clears cleanly", () => {
    const { clips } = useAppStore.getState();
    const a = clips[0].id;
    const b = clips[1].id;
    useAppStore.getState().toggleMultiSelect(a);
    useAppStore.getState().toggleMultiSelect(b);
    expect(useAppStore.getState().selectedIds).toEqual([a, b]);
    useAppStore.getState().toggleMultiSelect(a);
    expect(useAppStore.getState().selectedIds).toEqual([b]);
    useAppStore.getState().clearMultiSelect();
    expect(useAppStore.getState().selectedIds).toEqual([]);
  });

  it("opens and dismisses permission guide cleanly", async () => {
    useAppStore.getState().setPermissionGuideOpen(true);
    expect(useAppStore.getState().permissionGuideOpen).toBe(true);
    await useAppStore.getState().dismissPermissionGuide();
    expect(useAppStore.getState().permissionGuideOpen).toBe(false);
  });

  it("handles ready pkg deletion, obsolete cleanup, keep-for-now, and quit modal teardown", async () => {
    useAppStore.setState({
      readyPkg: {
        version: "1.1.0",
        filename: "WhitePaste-v1.1.0-macos.pkg",
        path: "~/Library/Caches/com.baicai.whitepaste/Updates/WhitePaste-v1.1.0-macos.pkg",
        size: 4_928_307,
        sha256: "abcdef",
        reusedCache: false,
        installerLaunched: true,
      },
      readyDeletedNotice: null,
      pkgCleanup: {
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
        cleanedTempCount: 0,
      },
      cleanupFreedNotice: null,
      cleanupDismissed: false,
      updateModalOpen: true,
      settingsOpen: true,
      quickLookOpen: true,
      permissionGuideOpen: true,
    });

    await useAppStore.getState().deleteReadyPkg();
    expect(useAppStore.getState().readyPkg).toBeNull();
    expect(useAppStore.getState().readyDeletedNotice).toContain("4.7 MB");

    await useAppStore.getState().keepObsoletePkgs();
    expect(useAppStore.getState().cleanupDismissed).toBe(true);

    await useAppStore.getState().deleteObsoletePkgs();
    expect(useAppStore.getState().pkgCleanup?.files).toEqual([]);
    expect(useAppStore.getState().cleanupFreedNotice).toContain("4.7 MB");

    await useAppStore.getState().quitForInstaller();
    expect(useAppStore.getState().updateModalOpen).toBe(false);
    expect(useAppStore.getState().settingsOpen).toBe(false);
    expect(useAppStore.getState().quickLookOpen).toBe(false);
    expect(useAppStore.getState().permissionGuideOpen).toBe(false);
  });
});
