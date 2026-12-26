import { X } from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";

export function ToastHost() {
  const { toasts, dismissToast } = useAppStore(
    useShallow((s) => ({ toasts: s.toasts, dismissToast: s.dismissToast }))
  );
  if (toasts.length === 0) return null;

  return (
    <div className="fixed top-14 left-1/2 -translate-x-1/2 z-[80] flex flex-col items-center gap-2 pointer-events-none">
      {toasts.map((toast) => {
        const accent =
          toast.tone === "ok"
            ? "var(--ok)"
            : toast.tone === "warn"
            ? "var(--warn)"
            : toast.tone === "danger"
            ? "var(--danger)"
            : "var(--accent-ink)";
        return (
          <div
            key={toast.id}
            className="glass-modal wp-pop pointer-events-auto rounded-full pl-3.5 pr-2 py-1.5 flex items-center gap-2.5 text-[12px]"
            style={{ color: "var(--fg)" }}
          >
            <span className="w-1.5 h-1.5 rounded-full shrink-0" style={{ background: accent }} />
            <span>{toast.text}</span>
            {toast.actionLabel && toast.onAction && (
              <button
                type="button"
                className="wp-btn h-5 px-2 rounded-full text-[11px] font-semibold"
                style={{ background: "var(--accent-soft)", color: "var(--accent-ink)" }}
                onClick={() => {
                  toast.onAction?.();
                  dismissToast(toast.id);
                }}
              >
                {toast.actionLabel}
              </button>
            )}
            <button
              type="button"
              className="wp-btn w-5 h-5 rounded-full"
              onClick={() => dismissToast(toast.id)}
              aria-label="Dismiss"
            >
              <X size={11} />
            </button>
          </div>
        );
      })}
    </div>
  );
}
