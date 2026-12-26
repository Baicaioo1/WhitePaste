import { useEffect, useRef } from "react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "./store/useAppStore";
import { api, isTauri, type UpdateProgressPayload } from "./lib/tauri";
import { useKeyboardNav } from "./hooks/useKeyboardNav";
import { isMacPlatform } from "./lib/transforms";
import { tFor } from "./lib/i18n";
import { TitleBar } from "./components/TitleBar";
import { Sidebar } from "./components/Sidebar";
import { ClipStream } from "./components/ClipStream";
import { InspectorPanel } from "./components/InspectorPanel";
import { QuickLookModal } from "./components/QuickLookModal";
import { MultiSelectBar } from "./components/MultiSelectBar";
import { SettingsModal } from "./components/SettingsModal";
import { UpdateModal } from "./components/UpdateModal";
import { PermissionGuideModal } from "./components/PermissionGuideModal";
import { ToastHost } from "./components/ToastHost";

function applyThemeAttr(theme: "system" | "dark" | "light") {
  const root = document.documentElement;
  if (theme === "system") {
    const prefersDark = window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? true;
    root.setAttribute("data-theme", prefersDark ? "dark" : "light");
  } else {
    root.setAttribute("data-theme", theme);
  }
}

export default function App() {
  const searchInputRef = useRef<HTMLInputElement | null>(null);
  const {
    init,
    themeSetting,
    languageSetting,
    dockMode,
    inspectorOpen,
    refreshClips,
    openSettings,
    setUpdateModalOpen,
    setPermissionGuideOpen,
    refreshPermissions,
    refreshPkgCleanup,
    checkForUpdates,
  } = useAppStore(
    useShallow((s) => ({
      init: s.init,
      themeSetting: s.settings?.theme,
      languageSetting: s.settings?.language,
      dockMode: s.dockMode,
      inspectorOpen: s.inspectorOpen,
      refreshClips: s.refreshClips,
      openSettings: s.openSettings,
      setUpdateModalOpen: s.setUpdateModalOpen,
      setPermissionGuideOpen: s.setPermissionGuideOpen,
      refreshPermissions: s.refreshPermissions,
      refreshPkgCleanup: s.refreshPkgCleanup,
      checkForUpdates: s.checkForUpdates,
    }))
  );

  useKeyboardNav(searchInputRef);

  useEffect(() => {
    if (!isTauri) {
      document.documentElement.classList.add("is-browser-preview");
      const params = new URLSearchParams(window.location.search);
      if (params.get("guide") === "perm") {
        setPermissionGuideOpen(true);
      }
      const updateMode = params.get("update");
      if (updateMode === "ready") {
        void checkForUpdates(false).then(() => {
          useAppStore.setState({
            updateModalOpen: true,
            readyPkg: {
              version: "1.1.0",
              filename: "WhitePaste-v1.1.0-macos.pkg",
              path: "~/Library/Caches/com.baicai.whitepaste/Updates/WhitePaste-v1.1.0-macos.pkg",
              size: 4_928_307,
              sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
              reusedCache: true,
              installerLaunched: true,
            },
          });
        });
      } else if (updateMode === "cleanup") {
        void refreshPkgCleanup(true);
      }
    }
    void init();
  }, [init, setPermissionGuideOpen, checkForUpdates, refreshPkgCleanup]);

  // Apply theme & listen to OS appearance changes
  useEffect(() => {
    const queryTheme = !isTauri
      ? new URLSearchParams(window.location.search).get("theme")
      : null;
    const override = queryTheme === "light" || queryTheme === "dark" ? queryTheme : null;
    const theme = override ?? themeSetting ?? "dark";
    applyThemeAttr(theme);
    const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
    if (!mq) return;
    const onChange = () => {
      if (!override && (useAppStore.getState().settings?.theme ?? "system") === "system") {
        applyThemeAttr("system");
      }
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, [themeSetting]);

  // Subscribe to Rust backend events (guarded with `disposed` so StrictMode never leaks listeners)
  useEffect(() => {
    let disposed = false;
    const cleanups: (() => void)[] = [];
    const sub = <T,>(event: string, handler: (payload: T) => void) => {
      void api.listenEvent<T>(event, handler).then((u) => {
        if (disposed) u();
        else cleanups.push(u);
      });
    };
    sub<number>("clipboard:updated", () => void refreshClips());
    sub("app:window-shown", () => {
      void refreshClips();
      window.setTimeout(() => searchInputRef.current?.focus(), 40);
    });
    sub("app:open-settings", () => openSettings("general"));
    sub("app:open-update", () => {
      setUpdateModalOpen(true);
      void checkForUpdates(false);
    });
    sub("app:permission-guide", () => {
      void refreshPermissions();
      setPermissionGuideOpen(true);
    });
    sub("app:pkg-cleanup-prompt", () => {
      void refreshPkgCleanup(true);
    });
    sub<boolean>("app:monitoring-changed", (paused) => {
      const s = useAppStore.getState().settings;
      if (s) useAppStore.setState({ settings: { ...s, monitoringPaused: paused } });
    });
    sub<UpdateProgressPayload>("updater:progress", (p) => {
      useAppStore.setState({ updateProgress: p });
    });

    let saveTimer: number | undefined;
    const onResizeOrMove = () => {
      if (!isTauri) return;
      window.clearTimeout(saveTimer);
      saveTimer = window.setTimeout(() => void api.saveWindowGeometry(), 400);
    };
    window.addEventListener("resize", onResizeOrMove);

    return () => {
      disposed = true;
      cleanups.forEach((fn) => fn());
      window.removeEventListener("resize", onResizeOrMove);
      window.clearTimeout(saveTimer);
    };
  }, [refreshClips, openSettings, setUpdateModalOpen, setPermissionGuideOpen, refreshPermissions, refreshPkgCleanup, checkForUpdates]);

  const t = tFor(languageSetting ?? "zh-CN");
  const isMac = isMacPlatform();

  return (
    <div className="wp-shell">
      <TitleBar searchInputRef={searchInputRef} />

      {dockMode === "floating" ? (
        <main className="wp-layer flex-1 min-h-0 flex overflow-hidden">
          <Sidebar />
          <ClipStream />
          {inspectorOpen && <InspectorPanel />}
        </main>
      ) : (
        <main className="wp-layer flex-1 min-h-0 flex flex-col overflow-hidden">
          <Sidebar />
          <ClipStream />
        </main>
      )}

      {/* Bottom Keyboard Shortcut Bar */}
      <footer
        className="wp-layer h-8 px-3.5 flex items-center justify-between gap-4 text-[11px] shrink-0 select-none"
        style={{
          borderTop: "1px solid var(--border-subtle)",
          color: "var(--fg-muted)",
          background: "var(--surface-rail)",
        }}
      >
        <div className="flex items-center gap-3.5 overflow-hidden">
          <span className="inline-flex items-center gap-1 shrink-0">
            <span className="wp-kbd">↵</span>
            <span>{t.shortcutBarPaste}</span>
          </span>
          <span className="inline-flex items-center gap-1 shrink-0">
            <span className="wp-kbd">⇧↵</span>
            <span>{t.shortcutBarPlain}</span>
          </span>
          <span className="inline-flex items-center gap-1 shrink-0">
            <span className="wp-kbd">Space</span>
            <span>{t.shortcutBarPreview}</span>
          </span>
          <span className="inline-flex items-center gap-1 shrink-0">
            <span className="wp-kbd">{isMac ? "⌘1-9" : "^1-9"}</span>
            <span>{t.shortcutBarQuick}</span>
          </span>
        </div>
        <span className="truncate hidden sm:inline">{t.shortcutBarMulti}</span>
      </footer>

      <MultiSelectBar />
      <QuickLookModal />
      <SettingsModal />
      <UpdateModal />
      <PermissionGuideModal />
      <ToastHost />
    </div>
  );
}
