import { useRef } from "react";
import { useShallow } from "zustand/react/shallow";
import {
  Search,
  X,
  LayoutList,
  LayoutGrid,
  PanelBottom,
  PanelRight,
  AppWindow,
  SlidersHorizontal,
  Settings,
  Download,
  Pause,
  Play,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";
import type { DockMode } from "../types";

interface TitleBarProps {
  searchInputRef: React.RefObject<HTMLInputElement | null>;
}

export function TitleBar({ searchInputRef }: TitleBarProps) {
  const {
    search,
    setSearch,
    viewMode,
    setViewMode,
    dockMode,
    setDockMode,
    inspectorOpen,
    setInspectorOpen,
    openSettings,
    setUpdateModalOpen,
    settings,
    toggleMonitoring,
    updateInfo,
  } = useAppStore(
    useShallow((s) => ({
      search: s.search,
      setSearch: s.setSearch,
      viewMode: s.viewMode,
      setViewMode: s.setViewMode,
      dockMode: s.dockMode,
      setDockMode: s.setDockMode,
      inspectorOpen: s.inspectorOpen,
      setInspectorOpen: s.setInspectorOpen,
      openSettings: s.openSettings,
      setUpdateModalOpen: s.setUpdateModalOpen,
      settings: s.settings,
      toggleMonitoring: s.toggleMonitoring,
      updateInfo: s.updateInfo,
    }))
  );

  const t = tFor(settings?.language ?? "zh-CN");
  const paused = settings?.monitoringPaused ?? false;
  const dragState = useRef<{ active: boolean; x: number; y: number; started: boolean }>({
    active: false,
    x: 0,
    y: 0,
    started: false,
  });

  const resetDrag = () => {
    dragState.current = { active: false, x: 0, y: 0, started: false };
  };

  // WhitePin-aligned 3px drag deadzone + primary button guard so clicks never jitter the window.
  const onPointerDown = (e: React.PointerEvent<HTMLElement>) => {
    if (e.button !== 0) return;
    const target = e.target as HTMLElement;
    if (target.closest("button, input, textarea, select, [data-no-drag]")) return;
    dragState.current = { active: true, x: e.clientX, y: e.clientY, started: false };
  };

  const onPointerMove = (e: React.PointerEvent<HTMLElement>) => {
    const d = dragState.current;
    if (!d.active || d.started) return;
    if ((e.buttons & 1) === 0) {
      resetDrag();
      return;
    }
    const dist = Math.hypot(e.clientX - d.x, e.clientY - d.y);
    if (dist >= 3) {
      d.started = true;
      void api.startWindowDragging();
    }
  };

  const dockOptions: { mode: DockMode; label: string; icon: React.ReactNode }[] = [
    { mode: "floating", label: t.dockFloating, icon: <AppWindow size={13} strokeWidth={1.8} /> },
    { mode: "bottom_dock", label: t.dockBottom, icon: <PanelBottom size={13} strokeWidth={1.8} /> },
    { mode: "side_drawer", label: t.dockSide, icon: <PanelRight size={13} strokeWidth={1.8} /> },
  ];

  return (
    <header
      className="wp-layer flex items-center gap-2.5 px-3.5 py-2.5 select-none shrink-0"
      style={{ borderBottom: "1px solid var(--border-subtle)" }}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={resetDrag}
      onPointerCancel={resetDrag}
      onBlur={resetDrag}
    >
      {/* Brand mark */}
      <div className="flex items-center gap-2 shrink-0 pr-1">
        <div
          className="w-6 h-6 rounded-[7px] flex items-center justify-center shrink-0"
          style={{
            background: "linear-gradient(145deg, #0c94ff 0%, #5e52ee 100%)",
            boxShadow: "inset 0 1px 0 rgba(255,255,255,0.42), 0 3px 10px -3px rgba(10,132,255,0.55)",
          }}
        >
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none">
            <rect x="6" y="5" width="12" height="15" rx="3" fill="#FFFFFF" fillOpacity="0.95" />
            <rect x="9" y="3" width="6" height="4" rx="1.6" fill="#FFFFFF" />
            <rect x="8.5" y="10" width="7" height="2" rx="1" fill="#0A84FF" />
            <rect x="8.5" y="14" width="4.5" height="2" rx="1" fill="#5E52EE" fillOpacity="0.55" />
          </svg>
        </div>
        {dockMode !== "side_drawer" && (
          <span className="text-[13.5px] font-semibold tracking-[-0.02em]" style={{ color: "var(--fg)" }}>
            WhitePaste
          </span>
        )}
      </div>

      {/* Liquid Glass search capsule */}
      <div
        className="glass-pill flex items-center gap-2 flex-1 min-w-0 h-8 px-3 rounded-full"
        data-no-drag="true"
      >
        <Search size={13.5} strokeWidth={2} style={{ color: "var(--fg-muted)" }} className="shrink-0" />
        <input
          ref={searchInputRef}
          type="text"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={t.searchPlaceholder}
          aria-label={t.searchPlaceholder}
          className="flex-1 min-w-0 bg-transparent border-none outline-none text-[12.5px]"
          style={{ color: "var(--fg)" }}
        />
        {search && (
          <button
            type="button"
            className="wp-btn w-5 h-5 rounded-full"
            onClick={() => setSearch("")}
            aria-label="Clear search"
          >
            <X size={12} />
          </button>
        )}
      </div>

      {/* Status pill */}
      <button
        type="button"
        onClick={() => void toggleMonitoring()}
        title={paused ? t.monitoringPaused : t.monitoringActive}
        className="glass-pill flex items-center gap-1.5 h-8 px-2.5 rounded-full text-[11.5px] font-medium shrink-0 cursor-pointer"
        style={{
          color: paused ? "var(--warn)" : "var(--ok)",
          borderColor: paused ? "rgba(251,191,36,0.32)" : "rgba(48,209,88,0.28)",
          background: paused ? "var(--warn-soft)" : "var(--ok-soft)",
        }}
      >
        <span
          className="w-1.5 h-1.5 rounded-full"
          style={{ background: paused ? "var(--warn)" : "var(--ok)" }}
        />
        {dockMode !== "side_drawer" && (
          <span>{paused ? t.monitoringPaused : t.monitoringActive}</span>
        )}
        {paused ? <Play size={11} /> : <Pause size={11} />}
      </button>

      {/* View toggle */}
      {dockMode !== "bottom_dock" && (
        <div className="glass-pill flex items-center p-0.5 rounded-full h-8 shrink-0">
          <button
            type="button"
            onClick={() => setViewMode("list")}
            title={t.viewList}
            aria-label={t.viewList}
            className="wp-btn h-7 w-7 rounded-full"
            style={
              viewMode === "list"
                ? { background: "var(--control-active)", color: "var(--fg)" }
                : undefined
            }
          >
            <LayoutList size={13.5} strokeWidth={1.85} />
          </button>
          <button
            type="button"
            onClick={() => setViewMode("grid")}
            title={t.viewGrid}
            aria-label={t.viewGrid}
            className="wp-btn h-7 w-7 rounded-full"
            style={
              viewMode === "grid"
                ? { background: "var(--control-active)", color: "var(--fg)" }
                : undefined
            }
          >
            <LayoutGrid size={13.5} strokeWidth={1.85} />
          </button>
        </div>
      )}

      {/* Dock mode switch */}
      {dockMode !== "side_drawer" && (
        <div className="glass-pill flex items-center p-0.5 rounded-full h-8 shrink-0">
          {dockOptions.map((opt) => (
            <button
              key={opt.mode}
              type="button"
              title={opt.label}
              aria-label={opt.label}
              onClick={() => void setDockMode(opt.mode)}
              className="wp-btn h-7 w-7 rounded-full"
              style={
                dockMode === opt.mode
                  ? { background: "var(--accent-soft)", color: "var(--accent-ink)" }
                  : undefined
              }
            >
              {opt.icon}
            </button>
          ))}
        </div>
      )}

      {/* Inspector toggle (floating mode) */}
      {dockMode === "floating" && (
        <button
          type="button"
          onClick={() => setInspectorOpen(!inspectorOpen)}
          title={t.inspector}
          aria-label={t.inspector}
          className="wp-btn glass-pill h-8 w-8 rounded-full shrink-0"
          style={
            inspectorOpen
              ? { background: "var(--accent-soft)", color: "var(--accent-ink)", borderColor: "var(--border-selected)" }
              : undefined
          }
        >
          <SlidersHorizontal size={13.5} strokeWidth={1.85} />
        </button>
      )}

      {/* Update pill if new version detected */}
      {updateInfo?.hasUpdate && !settings?.suppressUpdatePrompt && (
        <button
          type="button"
          onClick={() => setUpdateModalOpen(true)}
          className="wp-btn wp-btn-primary h-8 px-2.5 rounded-full text-[11.5px] shrink-0"
        >
          <Download size={12.5} />
          <span>v{updateInfo.latestVersion}</span>
        </button>
      )}

      {/* Settings button */}
      <button
        type="button"
        onClick={() => openSettings("general")}
        title={t.settings}
        aria-label={t.settings}
        className="wp-btn glass-pill h-8 w-8 rounded-full shrink-0"
      >
        <Settings size={14} strokeWidth={1.85} />
      </button>
    </header>
  );
}
