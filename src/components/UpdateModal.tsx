import {
  CheckCircle2,
  Download,
  ExternalLink,
  FolderOpen,
  Package,
  Power,
  Trash2,
  X,
} from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";
import { formatMB } from "../lib/transforms";

export function UpdateModal() {
  const {
    updateModalOpen,
    setUpdateModalOpen,
    updateInfo,
    updateProgress,
    readyPkg,
    readyDeletedNotice,
    pkgCleanup,
    cleanupFreedNotice,
    cleanupDismissed,
    startUpdateDownload,
    cancelUpdateDownload,
    openReadyInstaller,
    revealUpdatePath,
    deleteReadyPkg,
    deleteObsoletePkgs,
    keepObsoletePkgs,
    quitForInstaller,
    settings,
    saveSettings,
  } = useAppStore(
    useShallow((s) => ({
      updateModalOpen: s.updateModalOpen,
      setUpdateModalOpen: s.setUpdateModalOpen,
      updateInfo: s.updateInfo,
      updateProgress: s.updateProgress,
      readyPkg: s.readyPkg,
      readyDeletedNotice: s.readyDeletedNotice,
      pkgCleanup: s.pkgCleanup,
      cleanupFreedNotice: s.cleanupFreedNotice,
      cleanupDismissed: s.cleanupDismissed,
      startUpdateDownload: s.startUpdateDownload,
      cancelUpdateDownload: s.cancelUpdateDownload,
      openReadyInstaller: s.openReadyInstaller,
      revealUpdatePath: s.revealUpdatePath,
      deleteReadyPkg: s.deleteReadyPkg,
      deleteObsoletePkgs: s.deleteObsoletePkgs,
      keepObsoletePkgs: s.keepObsoletePkgs,
      quitForInstaller: s.quitForInstaller,
      settings: s.settings,
      saveSettings: s.saveSettings,
    }))
  );

  if (!updateModalOpen || !settings) return null;
  const t = tFor(settings.language);
  const done = updateProgress?.stage === "done";
  const downloading =
    updateProgress != null && !done && updateProgress.stage !== "ready" && !readyPkg;
  const hasObsoletePrompt =
    !cleanupDismissed && pkgCleanup != null && pkgCleanup.files.length > 0;

  return (
    <div className="wp-overlay" onClick={() => setUpdateModalOpen(false)}>
      <div
        className="glass-modal wp-pop rounded-2xl w-full max-w-[500px] flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-label={t.updateTitle}
      >
        <div
          className="flex items-center justify-between px-4 py-3"
          style={{ borderBottom: "1px solid var(--border-subtle)" }}
        >
          <div>
            <div className="text-[14px] font-semibold" style={{ color: "var(--fg)" }}>
              {updateInfo?.hasUpdate
                ? `${t.updateTitle} · v${updateInfo.latestVersion}`
                : t.updateTitle}
            </div>
            <div className="text-[11.5px] tabular" style={{ color: "var(--fg-muted)" }}>
              {t.currentVersion}: v{updateInfo?.currentVersion ?? "1.0.0"}
            </div>
          </div>
          <button
            type="button"
            className="wp-btn w-7 h-7 rounded-lg"
            aria-label="Close"
            onClick={() => setUpdateModalOpen(false)}
          >
            <X size={14} />
          </button>
        </div>

        <div className="p-4 flex flex-col gap-3">
          {/* Entry 2: Post-upgrade obsolete .pkg cleanup prompt */}
          {cleanupFreedNotice && (
            <div
              className="rounded-xl p-3 flex items-center gap-2.5 text-[12px] font-medium"
              style={{
                background: "var(--ok-soft)",
                border: "1px solid rgba(48,209,88,0.34)",
                color: "var(--ok)",
              }}
            >
              <CheckCircle2 size={15} className="shrink-0" />
              <span>{cleanupFreedNotice}</span>
            </div>
          )}

          {hasObsoletePrompt && pkgCleanup && (
            <div
              className="rounded-xl p-3.5 flex flex-col gap-2.5"
              style={{
                background: "var(--warn-soft)",
                border: "1px solid rgba(251,191,36,0.40)",
              }}
            >
              <div className="flex items-start gap-2.5">
                <Package size={16} className="shrink-0 mt-0.5" style={{ color: "var(--warn)" }} />
                <div className="min-w-0 flex-1">
                  <div className="text-[12.5px] font-semibold" style={{ color: "var(--fg)" }}>
                    {t.cleanupPromptTitle}
                  </div>
                  <div className="text-[11.5px] tabular mt-0.5 break-all" style={{ color: "var(--fg-2)" }}>
                    {formatMB(pkgCleanup.totalBytes)} ·{" "}
                    {pkgCleanup.files.map((f) => f.filename).join("、")}
                  </div>
                </div>
              </div>
              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  className="wp-btn wp-btn-danger h-7 px-3 rounded-lg text-[11.5px]"
                  onClick={() => void deleteObsoletePkgs()}
                >
                  <Trash2 size={12} />
                  <span>{t.deleteInstaller}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-surface h-7 px-2.5 rounded-lg text-[11.5px]"
                  onClick={() =>
                    void revealUpdatePath(pkgCleanup.files[0]?.path || pkgCleanup.cacheDir)
                  }
                >
                  <FolderOpen size={12} />
                  <span>{t.revealInFinder}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-surface h-7 px-2.5 rounded-lg text-[11.5px]"
                  onClick={() => void keepObsoletePkgs()}
                >
                  <span>{t.keepForNow}</span>
                </button>
              </div>
            </div>
          )}

          {/* Entry 1 confirmation banner */}
          {readyDeletedNotice && (
            <div
              className="rounded-xl p-3 flex items-center gap-2.5 text-[12px] font-medium"
              style={{
                background: "var(--ok-soft)",
                border: "1px solid rgba(48,209,88,0.34)",
                color: "var(--ok)",
              }}
            >
              <CheckCircle2 size={15} className="shrink-0" />
              <span>{readyDeletedNotice}</span>
            </div>
          )}

          {/* Ready state: 4 actions for macOS native Installer.app */}
          {readyPkg ? (
            <div className="glass-well rounded-xl p-3.5 flex flex-col gap-3">
              <div className="flex items-start gap-2.5">
                <CheckCircle2 size={18} className="shrink-0 mt-0.5" style={{ color: "var(--ok)" }} />
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="text-[13px] font-semibold" style={{ color: "var(--fg)" }}>
                      {t.pkgReadyTitle}
                    </span>
                    {readyPkg.reusedCache && (
                      <span
                        className="px-1.5 py-0.5 rounded-md text-[11px] font-medium"
                        style={{ background: "var(--accent-soft)", color: "var(--accent-ink)" }}
                      >
                        {t.pkgReadyReused}
                      </span>
                    )}
                  </div>
                  <div className="mono text-[11.5px] mt-1 break-all tabular" style={{ color: "var(--fg-2)" }}>
                    {readyPkg.filename} · {formatMB(readyPkg.size)}
                  </div>
                  <div className="mono text-[11px] mt-0.5" style={{ color: "var(--fg-muted)" }}>
                    SHA-256: {readyPkg.sha256.slice(0, 16)}…
                  </div>
                  <div className="text-[11.5px] mt-1.5 leading-[1.48]" style={{ color: "var(--fg-muted)" }}>
                    {t.pkgReadyDesc}
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-2 gap-2">
                <button
                  type="button"
                  className="wp-btn wp-btn-primary h-8 px-3 rounded-lg text-[12px]"
                  onClick={() => void openReadyInstaller()}
                >
                  <Package size={13} />
                  <span>{t.openPkgInstaller}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
                  onClick={() => void revealUpdatePath(readyPkg.path)}
                >
                  <FolderOpen size={13} />
                  <span>{t.revealInFinder}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-danger h-8 px-3 rounded-lg text-[12px]"
                  onClick={() => void deleteReadyPkg()}
                >
                  <Trash2 size={13} />
                  <span>{t.deleteInstaller}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
                  onClick={() => void quitForInstaller()}
                >
                  <Power size={13} />
                  <span>{t.quitCurrentApp}</span>
                </button>
              </div>
            </div>
          ) : (
            <>
              <div className="text-[11.5px] font-semibold" style={{ color: "var(--fg-muted)" }}>
                {t.releaseNotes}
              </div>
              <div
                className="glass-well rounded-xl p-3 max-h-[160px] overflow-y-auto text-[12px] leading-[1.55] whitespace-pre-wrap"
                style={{ color: "var(--fg-2)" }}
              >
                {updateInfo?.notes || t.upToDate}
              </div>

              <div className="text-[11.5px] leading-[1.48]" style={{ color: "var(--fg-muted)" }}>
                {t.updateInPlaceNote}
              </div>

              {updateProgress && (
                <div className="flex flex-col gap-1.5">
                  <div
                    className="flex items-center justify-between text-[11.5px] tabular"
                    style={{ color: "var(--fg-muted)" }}
                  >
                    <span>{updateProgress.message || (done ? "完成" : "正在下载...")}</span>
                    <span>{Math.round(updateProgress.percent)}%</span>
                  </div>
                  <div
                    className="w-full h-1.5 rounded-full overflow-hidden"
                    style={{ background: "var(--control-bg)" }}
                  >
                    <div
                      className="h-full rounded-full transition-all"
                      style={{
                        width: `${updateProgress.percent}%`,
                        background: done ? "var(--ok)" : "var(--accent)",
                      }}
                    />
                  </div>
                </div>
              )}
            </>
          )}

          {/* Synced with Settings -> Updates */}
          <div className="flex flex-col gap-1.5 pt-1 text-[12px]" style={{ color: "var(--fg-2)" }}>
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={settings.autoCheckUpdates}
                onChange={(e) =>
                  void saveSettings({ ...settings, autoCheckUpdates: e.target.checked })
                }
              />
              <span>{t.autoCheckUpdates}</span>
            </label>
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={settings.suppressUpdatePrompt}
                onChange={(e) =>
                  void saveSettings({ ...settings, suppressUpdatePrompt: e.target.checked })
                }
              />
              <span>{t.suppressUpdatePrompt}</span>
            </label>
          </div>
        </div>

        <div
          className="flex items-center justify-between px-4 py-3"
          style={{ borderTop: "1px solid var(--border-subtle)" }}
        >
          <button
            type="button"
            className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
            onClick={() =>
              void api.openExternal(
                updateInfo?.releaseUrl ?? "https://github.com/Baicaioo1/WhitePaste/releases"
              )
            }
          >
            <ExternalLink size={12.5} />
            <span>GitHub</span>
          </button>

          <div className="flex items-center gap-2">
            {downloading && (
              <button
                type="button"
                className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
                onClick={() => void cancelUpdateDownload()}
              >
                {t.cancel}
              </button>
            )}
            {!readyPkg &&
              (done ? (
                <button
                  type="button"
                  className="wp-btn wp-btn-primary h-8 px-3.5 rounded-lg text-[12px]"
                  onClick={() => setUpdateModalOpen(false)}
                >
                  <CheckCircle2 size={13} />
                  <span>{updateProgress?.message || t.openInstaller}</span>
                </button>
              ) : (
                updateInfo?.hasUpdate &&
                (updateInfo.assetUrl || updateInfo.portableAssetUrl) && (
                  <button
                    type="button"
                    disabled={downloading}
                    className="wp-btn wp-btn-primary h-8 px-3.5 rounded-lg text-[12px]"
                    onClick={() => void startUpdateDownload()}
                  >
                    <Download size={13} />
                    <span>{t.downloadAndOpen}</span>
                  </button>
                )
              ))}
          </div>
        </div>
      </div>
    </div>
  );
}
