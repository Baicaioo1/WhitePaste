import { useState, useEffect } from "react";
import {
  Copy,
  Pin,
  Trash2,
  Maximize2,
  Save,
  Sparkles,
  CornerDownLeft,
  Check,
} from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";
import { applyTextTransform, formatBytes, type TransformKind } from "../lib/transforms";
import { tFor } from "../lib/i18n";

export function InspectorPanel() {
  const {
    item,
    collections,
    thumbUrl,
    language,
    pasteSelected,
    updateClipText,
    togglePin,
    deleteSelected,
    toggleClipCollection,
    setQuickLookOpen,
    loadBlobPreview,
    pushToast,
  } = useAppStore(
    useShallow((s) => {
      const cur = s.clips.find((c) => c.id === s.selectedId) ?? null;
      return {
        item: cur,
        collections: s.collections,
        thumbUrl: cur?.thumbPath ? s.blobCache[cur.thumbPath] : undefined,
        language: s.settings?.language,
        pasteSelected: s.pasteSelected,
        updateClipText: s.updateClipText,
        togglePin: s.togglePin,
        deleteSelected: s.deleteSelected,
        toggleClipCollection: s.toggleClipCollection,
        setQuickLookOpen: s.setQuickLookOpen,
        loadBlobPreview: s.loadBlobPreview,
        pushToast: s.pushToast,
      };
    })
  );

  const t = tFor(language ?? "zh-CN");
  const [draft, setDraft] = useState("");
  const [dirty, setDirty] = useState(false);

  useEffect(() => {
    setDraft(item?.textContent ?? "");
    setDirty(false);
    if (!item) return;
    if (item.kind === "image" && item.thumbPath && !thumbUrl) {
      void loadBlobPreview(item.thumbPath);
    }
    if (item.kind !== "image" && item.kind !== "file" && item.charCount > (item.textContent?.length ?? 0)) {
      let cancelled = false;
      void api.getClipDetail(item.id).then((detail) => {
        if (!cancelled && detail?.textContent != null) {
          setDraft(detail.textContent);
        }
      });
      return () => {
        cancelled = true;
      };
    }
  }, [item?.id, item?.textContent, item?.charCount, item?.kind, item?.thumbPath, thumbUrl, loadBlobPreview]);

  if (!item) {
    return (
      <aside
        className="wp-layer w-[290px] shrink-0 flex items-center justify-center p-6 text-center text-[12.5px]"
        style={{
          background: "var(--surface-rail)",
          borderLeft: "1px solid var(--border-subtle)",
          color: "var(--fg-muted)",
        }}
      >
        {t.inspectorEmpty}
      </aside>
    );
  }

  const isTextEditable = item.kind !== "image" && item.kind !== "file";

  const runTransform = (kind: TransformKind) => {
    const res = applyTextTransform(draft, kind);
    if (res.error) {
      pushToast({ text: res.error, tone: "warn" });
      return;
    }
    setDraft(res.text);
    setDirty(res.text !== (item.textContent ?? ""));
  };

  const handleSave = async () => {
    if (!dirty) return;
    await updateClipText(item.id, draft);
    setDirty(false);
  };

  const transformActions: { kind: TransformKind; label: string }[] = [
    { kind: "trim", label: "Trim" },
    { kind: "single_line", label: "单行" },
    { kind: "collapse_blank", label: "去空行" },
    { kind: "json_pretty", label: "JSON 格式化" },
    { kind: "json_minify", label: "JSON 压缩" },
    { kind: "uppercase", label: "大写" },
    { kind: "lowercase", label: "小写" },
    { kind: "title", label: "Title" },
  ];

  return (
    <aside
      className="wp-layer w-[296px] shrink-0 flex flex-col gap-3 p-3.5 overflow-y-auto"
      style={{
        background: "var(--surface-rail)",
        borderLeft: "1px solid var(--border-subtle)",
      }}
    >
      {/* Primary actions */}
      <div className="flex items-center gap-1.5">
        <button
          type="button"
          className="wp-btn wp-btn-primary flex-1 h-8 rounded-[9px]"
          onClick={() => void pasteSelected(item.id, false, false)}
        >
          <CornerDownLeft size={13} />
          <span>{t.paste}</span>
        </button>
        <button
          type="button"
          className="wp-btn wp-btn-surface h-8 w-8 rounded-[9px]"
          title={t.copyOnly}
          onClick={() => void pasteSelected(item.id, false, true)}
        >
          <Copy size={13.5} />
        </button>
        <button
          type="button"
          className="wp-btn wp-btn-surface h-8 w-8 rounded-[9px]"
          title={t.preview}
          onClick={() => setQuickLookOpen(true)}
        >
          <Maximize2 size={13.5} />
        </button>
        <button
          type="button"
          className="wp-btn wp-btn-surface h-8 w-8 rounded-[9px]"
          title={item.isPinned ? t.unpin : t.pin}
          style={item.isPinned ? { color: "var(--accent-ink)" } : undefined}
          onClick={() => void togglePin(item.id)}
        >
          <Pin size={13.5} />
        </button>
      </div>

      {/* Preview / Inline editor */}
      {item.kind === "color" && item.colorHex && (
        <div className="glass-well rounded-xl p-3 flex items-center gap-3">
          <div
            className="w-12 h-12 rounded-xl shrink-0"
            style={{
              background: item.colorHex,
              border: "1px solid rgba(255,255,255,0.28)",
            }}
          />
          <div className="min-w-0">
            <div className="mono text-[14px] font-semibold" style={{ color: "var(--fg)" }}>
              {item.colorHex}
            </div>
            {item.colorRgb && (
              <div className="mono text-[11.5px]" style={{ color: "var(--fg-muted)" }}>
                {item.colorRgb}
              </div>
            )}
          </div>
        </div>
      )}

      {item.kind === "image" && (
        <div className="glass-well rounded-xl overflow-hidden flex items-center justify-center min-h-[150px]">
          {thumbUrl ? (
            <img src={thumbUrl} alt="preview" className="w-full max-h-[210px] object-contain" />
          ) : (
            <span className="text-[12px]" style={{ color: "var(--fg-muted)" }}>
              {item.imageWidth}×{item.imageHeight}
            </span>
          )}
        </div>
      )}

      {item.kind === "file" && (
        <div className="glass-well rounded-xl p-2.5 flex flex-col gap-1.5 max-h-[180px] overflow-y-auto">
          {item.filePaths.map((p) => (
            <div key={p} className="mono text-[11px] break-all" style={{ color: "var(--fg-2)" }}>
              {p}
            </div>
          ))}
        </div>
      )}

      {isTextEditable && (
        <div className="flex flex-col gap-2">
          <textarea
            value={draft}
            onChange={(e) => {
              setDraft(e.target.value);
              setDirty(e.target.value !== (item.textContent ?? ""));
            }}
            onKeyDown={(e) => {
              if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
                e.preventDefault();
                void handleSave();
              }
            }}
            rows={6}
            className={`w-full rounded-xl p-2.5 text-[11.5px] leading-[1.52] resize-none outline-none glass-well shrink-0 ${
              item.kind === "code" ? "mono" : ""
            }`}
            style={{ color: "var(--fg)", minHeight: "128px" }}
          />
          {dirty && (
            <button
              type="button"
              className="wp-btn wp-btn-primary h-7 rounded-lg self-end px-3 text-[11.5px]"
              onClick={() => void handleSave()}
            >
              <Save size={12} />
              <span>{t.save}</span>
            </button>
          )}
        </div>
      )}

      {/* PastePal Quick Transforms */}
      {isTextEditable && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center gap-1.5 text-[11px] font-semibold" style={{ color: "var(--fg-muted)" }}>
            <Sparkles size={11.5} />
            <span>{t.transforms}</span>
          </div>
          <div className="flex flex-wrap gap-1.5">
            {transformActions.map((act) => (
              <button
                key={act.kind}
                type="button"
                onClick={() => runTransform(act.kind)}
                className="wp-btn wp-btn-surface h-6 px-2 rounded-md text-[11px]"
              >
                {act.label}
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Collections assignment */}
      {collections.length > 0 && (
        <div className="flex flex-col gap-1.5">
          <div className="text-[11px] font-semibold" style={{ color: "var(--fg-muted)" }}>
            {t.collections}
          </div>
          <div className="flex flex-wrap gap-1.5">
            {collections.map((col) => {
              const joined = item.collectionIds.includes(col.id);
              return (
                <button
                  key={col.id}
                  type="button"
                  onClick={() => void toggleClipCollection(item.id, col.id)}
                  className="wp-btn h-6 px-2 rounded-full text-[11px]"
                  style={
                    joined
                      ? {
                          background: "var(--accent-soft)",
                          color: "var(--accent-ink)",
                          borderColor: "var(--border-selected)",
                        }
                      : { background: "var(--control-bg)", color: "var(--fg-2)" }
                  }
                >
                  <span className="w-1.5 h-1.5 rounded-full" style={{ background: col.color }} />
                  <span>{col.name}</span>
                  {joined && <Check size={10.5} />}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* Metadata */}
      <div className="glass-well rounded-xl p-2.5 flex flex-col gap-1.5 text-[11.5px] mt-auto">
        <div className="text-[11px] font-semibold mb-0.5" style={{ color: "var(--fg-muted)" }}>
          {t.metadata}
        </div>
        <div className="flex justify-between gap-2">
          <span style={{ color: "var(--fg-muted)" }}>{t.sourceApp}</span>
          <span className="truncate" style={{ color: "var(--fg-2)" }}>
            {item.sourceApp ?? "—"}
          </span>
        </div>
        <div className="flex justify-between gap-2">
          <span style={{ color: "var(--fg-muted)" }}>{t.copyCount}</span>
          <span className="tabular" style={{ color: "var(--fg-2)" }}>
            {item.copyCount}
          </span>
        </div>
        {item.charCount > 0 && (
          <div className="flex justify-between gap-2">
            <span style={{ color: "var(--fg-muted)" }}>{t.charCount}</span>
            <span className="tabular" style={{ color: "var(--fg-2)" }}>
              {item.charCount}
            </span>
          </div>
        )}
        <div className="flex justify-between gap-2">
          <span style={{ color: "var(--fg-muted)" }}>{t.size}</span>
          <span className="tabular" style={{ color: "var(--fg-2)" }}>
            {formatBytes(item.byteSize)}
          </span>
        </div>
        <div className="flex justify-between gap-2">
          <span style={{ color: "var(--fg-muted)" }}>{t.updatedAt}</span>
          <span className="tabular" style={{ color: "var(--fg-2)" }}>
            {new Date(item.updatedAt).toLocaleString()}
          </span>
        </div>
        <button
          type="button"
          className="wp-btn wp-btn-danger h-7 rounded-lg mt-1.5 w-full"
          onClick={() => void deleteSelected([item.id])}
        >
          <Trash2 size={12.5} />
          <span>{t.delete}</span>
        </button>
      </div>
    </aside>
  );
}
