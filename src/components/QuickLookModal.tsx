import { useEffect, useState } from "react";
import { X, CornerDownLeft, Copy } from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { tFor } from "../lib/i18n";
import { formatBytes } from "../lib/transforms";

export function QuickLookModal() {
  const { quickLookOpen, setQuickLookOpen, item, fullImg, thumbImg, language, pasteSelected, loadBlobPreview } =
    useAppStore(
      useShallow((s) => {
        const cur = s.quickLookOpen && s.selectedId != null
          ? s.clips.find((c) => c.id === s.selectedId) ?? null
          : null;
        return {
          quickLookOpen: s.quickLookOpen,
          setQuickLookOpen: s.setQuickLookOpen,
          item: cur,
          fullImg: cur?.blobPath ? s.blobCache[cur.blobPath] : undefined,
          thumbImg: cur?.thumbPath ? s.blobCache[cur.thumbPath] : undefined,
          language: s.settings?.language,
          pasteSelected: s.pasteSelected,
          loadBlobPreview: s.loadBlobPreview,
        };
      })
    );
  const [fullText, setFullText] = useState<string | null>(null);

  useEffect(() => {
    if (!quickLookOpen || !item) {
      setFullText(null);
      return;
    }
    if (item.kind === "image" && item.blobPath && !fullImg) {
      void loadBlobPreview(item.blobPath);
    }
    if (item.kind !== "image" && item.kind !== "file" && item.charCount > (item.textContent?.length ?? 0)) {
      let cancelled = false;
      void api.getClipDetail(item.id).then((detail) => {
        if (!cancelled && detail?.textContent != null) setFullText(detail.textContent);
      });
      return () => {
        cancelled = true;
      };
    }
    setFullText(null);
  }, [quickLookOpen, item?.id, item?.kind, item?.blobPath, item?.charCount, item?.textContent?.length, fullImg, loadBlobPreview]);

  if (!quickLookOpen || !item) return null;

  const t = tFor(language ?? "zh-CN");
  const displayImg = fullImg || thumbImg;

  return (
    <div className="wp-overlay" onClick={() => setQuickLookOpen(false)}>
      <div
        className="glass-modal wp-pop rounded-2xl w-full max-w-[740px] max-h-[82vh] flex flex-col overflow-hidden"
        onClick={(e) => e.stopPropagation()}
      >
        <div
          className="flex items-center justify-between px-4 py-3 shrink-0"
          style={{ borderBottom: "1px solid var(--border-subtle)" }}
        >
          <div className="flex items-center gap-2 min-w-0">
            <span className="text-[13.5px] font-semibold" style={{ color: "var(--fg)" }}>
              {item.sourceApp ?? "WhitePaste"}
            </span>
            <span className="text-[11.5px] tabular" style={{ color: "var(--fg-muted)" }}>
              {formatBytes(item.byteSize)}
              {item.imageWidth && item.imageHeight ? ` · ${item.imageWidth}×${item.imageHeight}` : ""}
            </span>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              className="wp-btn wp-btn-surface h-7 px-2.5 rounded-lg"
              onClick={() => void pasteSelected(item.id, false, true)}
            >
              <Copy size={12.5} />
              <span>{t.copyOnly}</span>
            </button>
            <button
              type="button"
              className="wp-btn wp-btn-primary h-7 px-3 rounded-lg"
              onClick={() => {
                setQuickLookOpen(false);
                void pasteSelected(item.id, false, false);
              }}
            >
              <CornerDownLeft size={12.5} />
              <span>{t.paste}</span>
            </button>
            <button
              type="button"
              className="wp-btn w-7 h-7 rounded-lg"
              aria-label="Close"
              onClick={() => setQuickLookOpen(false)}
            >
              <X size={14} />
            </button>
          </div>
        </div>

        <div className="p-4 overflow-auto flex-1 flex items-center justify-center">
          {item.kind === "image" ? (
            displayImg ? (
              <img
                src={displayImg}
                alt="Quick Look"
                className="max-w-full max-h-[62vh] rounded-xl object-contain"
              />
            ) : (
              <div className="text-[13px]" style={{ color: "var(--fg-muted)" }}>
                Loading image...
              </div>
            )
          ) : item.kind === "color" && item.colorHex ? (
            <div className="flex flex-col items-center gap-4 py-6">
              <div
                className="w-40 h-40 rounded-3xl"
                style={{
                  background: item.colorHex,
                  border: "1px solid rgba(255,255,255,0.3)",
                  boxShadow: "0 20px 44px -18px rgba(0,0,0,0.6)",
                }}
              />
              <div className="text-center">
                <div className="mono text-[22px] font-bold" style={{ color: "var(--fg)" }}>
                  {item.colorHex}
                </div>
                {item.colorRgb && (
                  <div className="mono text-[13px]" style={{ color: "var(--fg-muted)" }}>
                    {item.colorRgb}
                  </div>
                )}
              </div>
            </div>
          ) : (
            <pre
              className={`w-full m-0 p-4 rounded-xl glass-well text-[12.5px] leading-[1.6] whitespace-pre-wrap break-words ${
                item.kind === "code" ? "mono" : ""
              }`}
              style={{ color: "var(--fg)" }}
            >
              {fullText ?? item.textContent}
            </pre>
          )}
        </div>
      </div>
    </div>
  );
}
