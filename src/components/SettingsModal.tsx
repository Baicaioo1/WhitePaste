import { useState, useEffect } from "react";
import { useShallow } from "zustand/react/shallow";
import {
  X,
  Sliders,
  Database,
  Shield,
  KeyRound,
  RefreshCw,
  Plus,
  Download,
  Upload,
  Trash2,
  CheckCircle2,
  AlertTriangle,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";
import { formatBytes } from "../lib/transforms";
import type { AppSettings, ThemeMode } from "../types";

function Toggle({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className="relative w-10 h-[22px] rounded-full shrink-0 transition-colors cursor-pointer"
      style={{
        background: checked ? "var(--accent)" : "var(--control-hover)",
        border: "1px solid var(--border-subtle)",
      }}
    >
      <span
        className="block w-4 h-4 rounded-full bg-white shadow transition-transform"
        style={{
          transform: checked ? "translateX(20px)" : "translateX(2px)",
        }}
      />
    </button>
  );
}

export function SettingsModal() {
  const {
    settingsOpen,
    settingsTab,
    openSettings,
    closeSettings,
    settings,
    saveSettings,
    storageStats,
    refreshStorageStats,
    clearHistory,
    permissions,
    refreshPermissions,
    setPermissionGuideOpen,
    relaunchApp,
    appInfo,
    updateInfo,
    updateChecking,
    checkForUpdates,
    setUpdateModalOpen,
    pushToast,
  } = useAppStore(
    useShallow((s) => ({
      settingsOpen: s.settingsOpen,
      settingsTab: s.settingsTab,
      openSettings: s.openSettings,
      closeSettings: s.closeSettings,
      settings: s.settings,
      saveSettings: s.saveSettings,
      storageStats: s.storageStats,
      refreshStorageStats: s.refreshStorageStats,
      clearHistory: s.clearHistory,
      permissions: s.permissions,
      refreshPermissions: s.refreshPermissions,
      setPermissionGuideOpen: s.setPermissionGuideOpen,
      relaunchApp: s.relaunchApp,
      appInfo: s.appInfo,
      updateInfo: s.updateInfo,
      updateChecking: s.updateChecking,
      checkForUpdates: s.checkForUpdates,
      setUpdateModalOpen: s.setUpdateModalOpen,
      pushToast: s.pushToast,
    }))
  );

  const [draft, setDraft] = useState<AppSettings | null>(null);
  const [newIgnore, setNewIgnore] = useState("");

  useEffect(() => {
    if (settingsOpen && settings) {
      setDraft({ ...settings, ignoredApps: [...settings.ignoredApps] });
    }
  }, [settingsOpen, settings]);

  if (!settingsOpen || !draft || !settings) return null;
  const t = tFor(draft.language);

  const patch = async (partial: Partial<AppSettings>) => {
    const next = { ...draft, ...partial };
    setDraft(next);
    await saveSettings(next);
  };

  const tabs: { id: typeof settingsTab; label: string; icon: React.ReactNode }[] = [
    { id: "general", label: t.tabGeneral, icon: <Sliders size={14} /> },
    { id: "storage", label: t.tabStorage, icon: <Database size={14} /> },
    { id: "privacy", label: t.tabPrivacy, icon: <Shield size={14} /> },
    { id: "permissions", label: t.tabPermissions, icon: <KeyRound size={14} /> },
    { id: "updates", label: t.tabUpdates, icon: <RefreshCw size={14} /> },
  ];

  const handleExport = async () => {
    const path = await api.saveFileDialog(`whitepaste-backup-${new Date().toISOString().slice(0, 10)}.json`);
    if (!path) return;
    try {
      const n = await api.exportBackup(path);
      pushToast({ text: `已导出 ${n} 条记录`, tone: "ok" });
    } catch (e) {
      pushToast({ text: String(e), tone: "danger" });
    }
  };

  const handleImport = async () => {
    const path = await api.openFileDialog();
    if (!path) return;
    try {
      const n = await api.importBackup(path);
      pushToast({ text: `已导入 ${n} 条记录`, tone: "ok" });
      await refreshStorageStats();
      await useAppStore.getState().refreshClips();
    } catch (e) {
      pushToast({ text: String(e), tone: "danger" });
    }
  };

  const handleAddIgnore = async (e: React.FormEvent) => {
    e.preventDefault();
    const val = newIgnore.trim();
    if (!val || draft.ignoredApps.includes(val)) return;
    await patch({ ignoredApps: [...draft.ignoredApps, val] });
    setNewIgnore("");
  };

  return (
    <div className="wp-overlay" onClick={closeSettings}>
      <div
        className="glass-modal wp-pop rounded-2xl w-full max-w-[720px] h-[500px] max-h-[86vh] flex overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Left macOS-style sidebar (aligned with WhitePin SettingsDialog) */}
        <aside
          className="w-[180px] shrink-0 flex flex-col p-3 gap-1"
          style={{
            background: "var(--surface-rail)",
            borderRight: "1px solid var(--border-subtle)",
          }}
        >
          <div className="px-2.5 pt-1 pb-2 text-[13.5px] font-semibold" style={{ color: "var(--fg)" }}>
            {t.settingsTitle}
          </div>
          {tabs.map((tab) => {
            const active = settingsTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => openSettings(tab.id)}
                className="wp-btn justify-start gap-2.5 h-8 px-2.5 rounded-lg text-[12.5px] w-full"
                style={
                  active
                    ? { background: "var(--accent)", color: "#FFFFFF", fontWeight: 600 }
                    : { color: "var(--fg-2)" }
                }
              >
                {tab.icon}
                <span>{tab.label}</span>
              </button>
            );
          })}
          <div className="mt-auto px-2.5 pt-2 text-[11px] tabular" style={{ color: "var(--fg-muted)" }}>
            WhitePaste v{appInfo?.version ?? "1.0.0"}
          </div>
        </aside>

        {/* Right content */}
        <div className="flex-1 flex flex-col min-w-0">
          <div
            className="flex items-center justify-between px-5 py-3 shrink-0"
            style={{ borderBottom: "1px solid var(--border-subtle)" }}
          >
            <h2 className="m-0 text-[14.5px] font-semibold" style={{ color: "var(--fg)" }}>
              {tabs.find((x) => x.id === settingsTab)?.label}
            </h2>
            <button type="button" className="wp-btn w-7 h-7 rounded-lg" onClick={closeSettings} aria-label="Close">
              <X size={15} />
            </button>
          </div>

          <div className="flex-1 overflow-y-auto p-5 flex flex-col gap-3.5">
            {settingsTab === "general" && (
              <>
                <div className="glass-well rounded-xl p-3.5 flex items-center justify-between gap-4">
                  <span className="text-[12.5px] font-medium">{t.shortcutLabel}</span>
                  <input
                    type="text"
                    value={draft.shortcut}
                    onChange={(e) => setDraft({ ...draft, shortcut: e.target.value })}
                    onBlur={() => void saveSettings(draft)}
                    className="mono w-[210px] h-7 px-2.5 rounded-lg text-[12px] bg-transparent outline-none"
                    style={{ border: "1px solid var(--border-subtle)", color: "var(--fg)" }}
                  />
                </div>

                <div className="glass-well rounded-xl p-3.5 flex flex-col gap-3">
                  <div className="flex items-center justify-between">
                    <span className="text-[12.5px]">{t.autoPasteLabel}</span>
                    <Toggle
                      checked={draft.autoPaste}
                      onChange={(v) => void patch({ autoPaste: v })}
                      label={t.autoPasteLabel}
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-[12.5px]">{t.pastePlainDefaultLabel}</span>
                    <Toggle
                      checked={draft.pastePlainByDefault}
                      onChange={(v) => void patch({ pastePlainByDefault: v })}
                      label={t.pastePlainDefaultLabel}
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-[12.5px]">{t.launchAtLoginLabel}</span>
                    <Toggle
                      checked={draft.launchAtLogin}
                      onChange={(v) => void patch({ launchAtLogin: v })}
                      label={t.launchAtLoginLabel}
                    />
                  </div>
                </div>

                <div className="glass-well rounded-xl p-3.5 flex items-center justify-between gap-4">
                  <span className="text-[12.5px]">{t.themeLabel}</span>
                  <div className="flex items-center gap-1">
                    {(["system", "dark", "light"] as ThemeMode[]).map((m) => (
                      <button
                        key={m}
                        type="button"
                        onClick={() => void patch({ theme: m })}
                        className="wp-btn h-7 px-2.5 rounded-lg text-[12px]"
                        style={
                          draft.theme === m
                            ? { background: "var(--accent)", color: "#FFFFFF" }
                            : { background: "var(--control-bg)" }
                        }
                      >
                        {m === "system" ? t.themeSystem : m === "dark" ? t.themeDark : t.themeLight}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="glass-well rounded-xl p-3.5 flex items-center justify-between gap-4">
                  <span className="text-[12.5px]">{t.langLabel}</span>
                  <div className="flex items-center gap-1">
                    {[
                      { id: "zh-CN", label: "简体中文" },
                      { id: "en", label: "English" },
                    ].map((l) => (
                      <button
                        key={l.id}
                        type="button"
                        onClick={() => void patch({ language: l.id })}
                        className="wp-btn h-7 px-2.5 rounded-lg text-[12px]"
                        style={
                          draft.language === l.id
                            ? { background: "var(--accent)", color: "#FFFFFF" }
                            : { background: "var(--control-bg)" }
                        }
                      >
                        {l.label}
                      </button>
                    ))}
                  </div>
                </div>
              </>
            )}

            {settingsTab === "storage" && (
              <>
                <div className="glass-well rounded-xl p-3.5 flex flex-col gap-3">
                  <div className="flex items-center justify-between gap-4">
                    <span className="text-[12.5px]">{t.retentionItemsLabel}</span>
                    <input
                      type="number"
                      min={100}
                      max={20000}
                      value={draft.maxHistoryItems}
                      onChange={(e) => {
                        const raw = Number(e.target.value);
                        setDraft({ ...draft, maxHistoryItems: Number.isFinite(raw) ? raw : 100 });
                      }}
                      onBlur={() => {
                        const clamped = Math.min(20000, Math.max(100, Math.round(Number.isFinite(draft.maxHistoryItems) ? draft.maxHistoryItems : 1000)));
                        const next = { ...draft, maxHistoryItems: clamped };
                        setDraft(next);
                        void saveSettings(next);
                      }}
                      className="tabular w-[110px] h-7 px-2.5 rounded-lg text-[12px] bg-transparent outline-none text-right"
                      style={{ border: "1px solid var(--border-subtle)", color: "var(--fg)" }}
                    />
                  </div>
                  <div className="flex items-center justify-between gap-4">
                    <span className="text-[12.5px]">{t.retentionDaysLabel}</span>
                    <input
                      type="number"
                      min={0}
                      max={3650}
                      value={draft.retentionDays}
                      onChange={(e) => {
                        const raw = Number(e.target.value);
                        setDraft({ ...draft, retentionDays: Number.isFinite(raw) ? raw : 0 });
                      }}
                      onBlur={() => {
                        const clamped = Math.min(3650, Math.max(0, Math.round(Number.isFinite(draft.retentionDays) ? draft.retentionDays : 0)));
                        const next = { ...draft, retentionDays: clamped };
                        setDraft(next);
                        void saveSettings(next);
                      }}
                      className="tabular w-[110px] h-7 px-2.5 rounded-lg text-[12px] bg-transparent outline-none text-right"
                      style={{ border: "1px solid var(--border-subtle)", color: "var(--fg)" }}
                    />
                  </div>
                  <div className="text-[11.5px]" style={{ color: "var(--fg-muted)" }}>
                    {t.exemptHint}
                  </div>
                </div>

                {storageStats && (
                  <div className="glass-well rounded-xl p-3.5 flex flex-col gap-1.5 text-[12px]">
                    <div className="flex justify-between">
                      <span style={{ color: "var(--fg-muted)" }}>SQLite / Blob</span>
                      <span className="tabular">
                        {formatBytes(storageStats.dbBytes)} / {formatBytes(storageStats.blobBytes)}
                      </span>
                    </div>
                    <div className="flex justify-between">
                      <span style={{ color: "var(--fg-muted)" }}>总记录 / 置顶 / 集合</span>
                      <span className="tabular">
                        {storageStats.totalItems} / {storageStats.pinnedItems} / {storageStats.collectionItems}
                      </span>
                    </div>
                    <div className="mono text-[11px] truncate pt-1" style={{ color: "var(--fg-muted)" }}>
                      {storageStats.dataDir} {storageStats.portableMode ? "(Portable)" : ""}
                    </div>
                  </div>
                )}

                <div className="flex flex-wrap gap-2">
                  <button type="button" className="wp-btn wp-btn-surface h-8 px-3 rounded-lg" onClick={() => void handleExport()}>
                    <Download size={13} />
                    <span>{t.exportBackup}</span>
                  </button>
                  <button type="button" className="wp-btn wp-btn-surface h-8 px-3 rounded-lg" onClick={() => void handleImport()}>
                    <Upload size={13} />
                    <span>{t.importBackup}</span>
                  </button>
                  <button
                    type="button"
                    className="wp-btn wp-btn-danger h-8 px-3 rounded-lg ml-auto"
                    onClick={() => void clearHistory(false)}
                  >
                    <Trash2 size={13} />
                    <span>{t.clearNormalHistory}</span>
                  </button>
                </div>
              </>
            )}

            {settingsTab === "privacy" && (
              <>
                <div className="glass-well rounded-xl p-3.5 flex flex-col gap-2">
                  <div className="flex items-center justify-between gap-3">
                    <span className="text-[12.5px] font-medium">{t.privacyToggleLabel}</span>
                    <Toggle
                      checked={draft.privacyProtection}
                      onChange={(v) => void patch({ privacyProtection: v })}
                      label={t.privacyToggleLabel}
                    />
                  </div>
                  <div className="text-[11.5px]" style={{ color: "var(--fg-muted)" }}>
                    {t.privacyDesc}
                  </div>
                </div>

                <div className="glass-well rounded-xl p-3.5 flex flex-col gap-2.5">
                  <div className="text-[12.5px] font-medium">{t.ignoredAppsLabel}</div>
                  <div className="flex flex-wrap gap-1.5">
                    {draft.ignoredApps.map((app) => (
                      <span
                        key={app}
                        className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[12px]"
                        style={{ background: "var(--control-bg)", color: "var(--fg-2)" }}
                      >
                        <span>{app}</span>
                        <button
                          type="button"
                          className="wp-btn w-4 h-4 rounded-full"
                          onClick={() =>
                            void patch({
                              ignoredApps: draft.ignoredApps.filter((x) => x !== app),
                            })
                          }
                        >
                          <X size={10} />
                        </button>
                      </span>
                    ))}
                  </div>
                  <form onSubmit={handleAddIgnore} className="flex gap-2 pt-1">
                    <input
                      type="text"
                      value={newIgnore}
                      onChange={(e) => setNewIgnore(e.target.value)}
                      placeholder={t.addIgnoredPlaceholder}
                      className="flex-1 h-8 px-2.5 rounded-lg text-[12px] bg-transparent outline-none"
                      style={{ border: "1px solid var(--border-subtle)", color: "var(--fg)" }}
                    />
                    <button type="submit" className="wp-btn wp-btn-primary h-8 px-3 rounded-lg">
                      <Plus size={13} />
                      <span>{t.add}</span>
                    </button>
                  </form>
                </div>
              </>
            )}

            {settingsTab === "permissions" && (
              <div className="flex flex-col gap-3">
                <div className="glass-well rounded-xl p-4 flex items-center justify-between gap-4">
                  <div className="flex items-center gap-3">
                    {permissions?.accessibilityGranted ? (
                      <CheckCircle2 size={22} style={{ color: "var(--ok)" }} />
                    ) : (
                      <AlertTriangle size={22} style={{ color: "var(--warn)" }} />
                    )}
                    <div>
                      <div className="text-[13px] font-semibold" style={{ color: "var(--fg)" }}>
                        {t.axStatusTitle}
                      </div>
                      <div className="text-[12px]" style={{ color: "var(--fg-muted)" }}>
                        {permissions?.accessibilityGranted ? t.axGranted : t.axMissing}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="wp-btn wp-btn-surface h-7 px-2.5 rounded-lg"
                    onClick={() => void refreshPermissions()}
                  >
                    <RefreshCw size={12.5} />
                  </button>
                </div>

                {permissions?.staleAfterUpgrade && (
                  <div
                    className="rounded-xl p-3.5 flex flex-col gap-2"
                    style={{ background: "var(--warn-soft)", border: "1px solid rgba(251,191,36,0.35)" }}
                  >
                    <div className="text-[12.5px] font-semibold" style={{ color: "var(--warn)" }}>
                      {t.axStaleTitle}
                    </div>
                    <div className="text-[12px]" style={{ color: "var(--fg-2)" }}>
                      {t.axStaleDesc}
                    </div>
                  </div>
                )}

                {permissions?.platform === "macos" && (
                  <div className="flex flex-wrap gap-2">
                    <button
                      type="button"
                      className="wp-btn wp-btn-primary h-8 px-3.5 rounded-lg"
                      onClick={() => setPermissionGuideOpen(true)}
                    >
                      {t.openPermGuide}
                    </button>
                    <button
                      type="button"
                      className="wp-btn wp-btn-surface h-8 px-3.5 rounded-lg"
                      onClick={() => {
                        void api.resetAccessibilityTcc().then(() => refreshPermissions());
                      }}
                    >
                      {t.resetAx}
                    </button>
                    <button
                      type="button"
                      className="wp-btn wp-btn-surface h-8 px-3.5 rounded-lg"
                      onClick={() => void api.openAccessibilitySettings()}
                    >
                      {t.openAxSettings}
                    </button>
                    <button
                      type="button"
                      className="wp-btn wp-btn-surface h-8 px-3.5 rounded-lg"
                      onClick={() => void relaunchApp()}
                    >
                      {t.relaunchNow}
                    </button>
                  </div>
                )}

                {permissions?.resetError && (
                  <div
                    className="rounded-xl p-3 text-[12px]"
                    style={{ background: "var(--warn-soft)", border: "1px solid rgba(251,191,36,0.35)", color: "var(--fg-2)" }}
                  >
                    {permissions.resetError}
                  </div>
                )}
              </div>
            )}

            {settingsTab === "updates" && (
              <div className="flex flex-col gap-3">
                <div className="glass-well rounded-xl p-4 flex items-center justify-between gap-4">
                  <div>
                    <div className="text-[13px] font-semibold">
                      {t.currentVersion}: v{appInfo?.version ?? "1.0.0"}
                    </div>
                    <div className="text-[12px]" style={{ color: "var(--fg-muted)" }}>
                      {updateInfo
                        ? updateInfo.hasUpdate
                          ? `${t.latestVersion}: v${updateInfo.latestVersion}`
                          : t.upToDate
                        : "GitHub: Baicaioo1/WhitePaste"}
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    {updateInfo?.hasUpdate && (
                      <button
                        type="button"
                        className="wp-btn wp-btn-primary h-8 px-3 rounded-lg"
                        onClick={() => setUpdateModalOpen(true)}
                      >
                        {t.updateAvailable}
                      </button>
                    )}
                    <button
                      type="button"
                      disabled={updateChecking}
                      className="wp-btn wp-btn-surface h-8 px-3 rounded-lg"
                      onClick={() => void checkForUpdates(false)}
                    >
                      <RefreshCw size={12.5} className={updateChecking ? "animate-spin" : ""} />
                      <span>{updateChecking ? t.checking : t.checkNow}</span>
                    </button>
                  </div>
                </div>

                {/* Bidirectionally synced with UpdateModal */}
                <div className="glass-well rounded-xl p-3.5 flex flex-col gap-3">
                  <div className="flex items-center justify-between">
                    <span className="text-[12.5px]">{t.autoCheckUpdates}</span>
                    <Toggle
                      checked={settings.autoCheckUpdates}
                      onChange={(v) => void patch({ autoCheckUpdates: v })}
                      label={t.autoCheckUpdates}
                    />
                  </div>
                  <div className="flex items-center justify-between">
                    <span className="text-[12.5px]">{t.suppressUpdatePrompt}</span>
                    <Toggle
                      checked={settings.suppressUpdatePrompt}
                      onChange={(v) => void patch({ suppressUpdatePrompt: v })}
                      label={t.suppressUpdatePrompt}
                    />
                  </div>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
