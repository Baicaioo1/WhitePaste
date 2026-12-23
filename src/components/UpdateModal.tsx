import { X, Download, ExternalLink, CheckCircle2 } from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";

export function UpdateModal() {
  const {
    updateModalOpen,
    setUpdateModalOpen,
    updateInfo,
    updateProgress,
    startUpdateDownload,
    cancelUpdateDownload,
    settings,
    saveSettings,
  } = useAppStore();

  if (!updateModalOpen || !updateInfo || !settings) return null;
  const t = tFor(settings.language);
  const done = updateProgress?.stage === "done";
  const downloading = updateProgress != null && !done;

  return (
    <div className="wp-overlay" onClick={() => setUpdateModalOpen(false)}>
      <div
        className="glass-modal wp-pop rounded-2xl w-full max-w-[460px] flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          className="flex items-center justify-between px-4 py-3"
          style={{ borderBottom: "1px solid var(--border-subtle)" }}
        >
          <div>
            <div className="text-[14px] font-semibold" style={{ color: "var(--fg)" }}>
              {t.updateTitle} · v{updateInfo.latestVersion}
            </div>
            <div className="text-[11.5px] tabular" style={{ color: "var(--fg-muted)" }}>
              {t.currentVersion}: v{updateInfo.currentVersion}
            </div>
          </div>
          <button
            type="button"
            className="wp-btn w-7 h-7 rounded-lg"
            onClick={() => setUpdateModalOpen(false)}
          >
            <X size={14} />
          </button>
        </div>

        <div className="p-4 flex flex-col gap-3">
          <div className="text-[11.5px] font-semibold" style={{ color: "var(--fg-muted)" }}>
            {t.releaseNotes}
          </div>
          <div className="glass-well rounded-xl p-3 max-h-[180px] overflow-y-auto text-[12px] leading-[1.55] whitespace-pre-wrap" style={{ color: "var(--fg-2)" }}>
            {updateInfo.notes || `WhitePaste v${updateInfo.latestVersion}`}
          </div>

          <div className="text-[11.5px] leading-[1.48]" style={{ color: "var(--fg-muted)" }}>
            {t.updateInPlaceNote}
          </div>

          {updateProgress && (
            <div className="flex flex-col gap-1.5">
              <div className="flex items-center justify-between text-[11.5px] tabular" style={{ color: "var(--fg-muted)" }}>
                <span>{updateProgress.message || (done ? "完成" : "正在下载...")}</span>
                <span>{Math.round(updateProgress.percent)}%</span>
              </div>
              <div className="w-full h-1.5 rounded-full overflow-hidden" style={{ background: "var(--control-bg)" }}>
                <div
                  className="h-full rounded-full transition-all"
                  style={{ width: `${updateProgress.percent}%`, background: done ? "var(--ok)" : "var(--accent)" }}
                />
              </div>
            </div>
          )}

          {/* Synced with Settings -> Updates */}
          <div className="flex flex-col gap-1.5 pt-1 text-[12px]" style={{ color: "var(--fg-2)" }}>
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={settings.autoCheckUpdates}
                onChange={(e) => void saveSettings({ ...settings, autoCheckUpdates: e.target.checked })}
              />
              <span>{t.autoCheckUpdates}</span>
            </label>
            <label className="flex items-center gap-2 cursor-pointer">
              <input
                type="checkbox"
                checked={settings.suppressUpdatePrompt}
                onChange={(e) => void saveSettings({ ...settings, suppressUpdatePrompt: e.target.checked })}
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
            onClick={() => void api.openExternal(updateInfo.releaseUrl)}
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
            {done ? (
              <button
                type="button"
                className="wp-btn wp-btn-primary h-8 px-3.5 rounded-lg text-[12px]"
                onClick={() => {
                  if (updateProgress?.savedPath) {
                    void api.openDownloadedUpdate();
                  } else {
                    setUpdateModalOpen(false);
                  }
                }}
              >
                <CheckCircle2 size={13} />
                <span>{updateProgress?.message || t.openInstaller}</span>
              </button>
            ) : (
              updateInfo.hasUpdate &&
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
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
