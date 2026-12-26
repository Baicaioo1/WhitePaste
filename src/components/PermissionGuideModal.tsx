import { useEffect } from "react";
import { useShallow } from "zustand/react/shallow";
import {
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  RefreshCw,
  RotateCcw,
  ShieldCheck,
  X,
} from "lucide-react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";

export function PermissionGuideModal() {
  const {
    permissionGuideOpen,
    permissionResetting,
    permissions,
    language,
    refreshPermissions,
    resetPermissionsWithGuide,
    dismissPermissionGuide,
    relaunchApp,
  } = useAppStore(
    useShallow((s) => ({
      permissionGuideOpen: s.permissionGuideOpen,
      permissionResetting: s.permissionResetting,
      permissions: s.permissions,
      language: s.settings?.language,
      refreshPermissions: s.refreshPermissions,
      resetPermissionsWithGuide: s.resetPermissionsWithGuide,
      dismissPermissionGuide: s.dismissPermissionGuide,
      relaunchApp: s.relaunchApp,
    }))
  );

  useEffect(() => {
    if (!permissionGuideOpen) return;
    const timer = window.setInterval(() => {
      void refreshPermissions();
    }, 1500);
    return () => window.clearInterval(timer);
  }, [permissionGuideOpen, refreshPermissions]);

  if (!permissionGuideOpen || !permissions) return null;
  const t = tFor(language ?? "zh-CN");
  const isStale = permissions.staleAfterUpgrade || permissions.postUpdatePending;
  const granted = permissions.accessibilityGranted;

  return (
    <div className="wp-overlay" onClick={() => void dismissPermissionGuide()}>
      <div
        className="glass-modal wp-pop rounded-2xl w-full max-w-[500px] flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-label={isStale ? t.permGuideTitleStale : t.permGuideTitleFirst}
      >
        {/* Header */}
        <div
          className="flex items-start justify-between gap-3 px-5 py-4"
          style={{ borderBottom: "1px solid var(--border-subtle)" }}
        >
          <div className="flex items-start gap-3 min-w-0">
            <div
              className="w-9 h-9 rounded-xl flex items-center justify-center shrink-0"
              style={{
                background: granted ? "var(--ok-soft)" : "var(--warn-soft)",
                color: granted ? "var(--ok)" : "var(--warn)",
              }}
            >
              {granted ? <ShieldCheck size={19} /> : <AlertTriangle size={19} />}
            </div>
            <div className="min-w-0">
              <h2 className="m-0 text-[14.5px] font-semibold" style={{ color: "var(--fg)" }}>
                {isStale ? t.permGuideTitleStale : t.permGuideTitleFirst}
              </h2>
              <p className="m-0 mt-1 text-[12px] leading-[1.5]" style={{ color: "var(--fg-muted)" }}>
                {isStale ? t.permGuideWhyStale : t.permGuideWhyFirst}
              </p>
            </div>
          </div>
          <button
            type="button"
            className="wp-btn w-7 h-7 rounded-lg shrink-0"
            aria-label="Close"
            onClick={() => void dismissPermissionGuide()}
          >
            <X size={14} />
          </button>
        </div>

        {/* 3-Step Guided Recovery */}
        <div className="p-5 flex flex-col gap-3">
          {/* Step 1 */}
          <div className="glass-well rounded-xl p-3.5 flex items-start gap-3">
            <span
              className="w-5 h-5 rounded-full flex items-center justify-center text-[11px] font-semibold tabular shrink-0 mt-0.5"
              style={{ background: "var(--accent)", color: "#FFFFFF" }}
            >
              1
            </span>
            <div className="flex-1 min-w-0 flex flex-col gap-2">
              <div>
                <div className="text-[12.5px] font-semibold" style={{ color: "var(--fg)" }}>
                  {t.permStep1Title}
                </div>
                <div className="text-[11.5px] mt-0.5" style={{ color: "var(--fg-muted)" }}>
                  {t.permStep1Desc}
                </div>
              </div>
              {permissions.resetError && (
                <div
                  className="rounded-lg px-2.5 py-2 text-[11.5px] leading-[1.45]"
                  style={{
                    background: "var(--warn-soft)",
                    border: "1px solid rgba(251,191,36,0.32)",
                    color: "var(--fg-2)",
                  }}
                >
                  {permissions.resetError}
                </div>
              )}
              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  disabled={permissionResetting || granted}
                  className="wp-btn wp-btn-primary h-8 px-3.5 rounded-lg text-[12px]"
                  onClick={() => void resetPermissionsWithGuide()}
                >
                  <RotateCcw size={13} className={permissionResetting ? "animate-spin" : ""} />
                  <span>{permissionResetting ? t.permGuideResetting : t.resetAx}</span>
                </button>
                <button
                  type="button"
                  className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
                  onClick={() => void api.openAccessibilitySettings()}
                >
                  <ExternalLink size={12.5} />
                  <span>{t.openAxSettings}</span>
                </button>
              </div>
            </div>
          </div>

          {/* Step 2 */}
          <div className="glass-well rounded-xl p-3.5 flex items-start gap-3">
            <span
              className="w-5 h-5 rounded-full flex items-center justify-center text-[11px] font-semibold tabular shrink-0 mt-0.5"
              style={{
                background: granted ? "var(--ok)" : "var(--control-hover)",
                color: granted ? "#FFFFFF" : "var(--fg)",
              }}
            >
              {granted ? "✓" : "2"}
            </span>
            <div className="flex-1 min-w-0">
              <div className="flex items-center gap-2">
                <span className="text-[12.5px] font-semibold" style={{ color: "var(--fg)" }}>
                  {t.permStep2Title}
                </span>
                {granted && (
                  <span
                    className="inline-flex items-center gap-1 text-[11px] font-semibold"
                    style={{ color: "var(--ok)" }}
                  >
                    <CheckCircle2 size={12} />
                    {t.permStep2Active}
                  </span>
                )}
              </div>
              <div className="text-[11.5px] mt-0.5" style={{ color: "var(--fg-muted)" }}>
                {t.permStep2Desc}
              </div>
            </div>
          </div>

          {/* Step 3 */}
          <div className="glass-well rounded-xl p-3.5 flex items-start gap-3">
            <span
              className="w-5 h-5 rounded-full flex items-center justify-center text-[11px] font-semibold tabular shrink-0 mt-0.5"
              style={{ background: "var(--control-hover)", color: "var(--fg)" }}
            >
              3
            </span>
            <div className="flex-1 min-w-0 flex items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="text-[12.5px] font-semibold" style={{ color: "var(--fg)" }}>
                  {t.permStep3Title}
                </div>
                <div className="text-[11.5px] mt-0.5" style={{ color: "var(--fg-muted)" }}>
                  {t.permStep3Desc}
                </div>
              </div>
              <button
                type="button"
                className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px] shrink-0"
                onClick={() => void relaunchApp()}
              >
                <RefreshCw size={12.5} />
                <span>{t.relaunchNow}</span>
              </button>
            </div>
          </div>
        </div>

        {/* Footer */}
        <div
          className="flex items-center justify-between px-5 py-3"
          style={{ borderTop: "1px solid var(--border-subtle)" }}
        >
          <span className="text-[11px] mono" style={{ color: "var(--fg-muted)" }}>
            {permissions.bundleId}
          </span>
          <button
            type="button"
            className="wp-btn wp-btn-surface h-8 px-3 rounded-lg text-[12px]"
            onClick={() => void dismissPermissionGuide()}
          >
            {t.permGuideLater}
          </button>
        </div>
      </div>
    </div>
  );
}
