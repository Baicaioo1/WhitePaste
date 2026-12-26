import { memo, useEffect } from "react";
import {
  Pin,
  Link2,
  Code2,
  Image as ImageIcon,
  Folder,
  FileText,
  Palette,
  Copy,
  Trash2,
} from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import type { ClipItem } from "../types";
import { extractDomain, formatBytes, formatRelativeTime, isMacPlatform } from "../lib/transforms";
import { useAppStore } from "../store/useAppStore";

interface ClipCardProps {
  item: ClipItem;
  index: number;
  selected: boolean;
  multiSelected: boolean;
  compact: boolean;
  onClick: (e: React.MouseEvent) => void;
  onDoubleClick: () => void;
}

const KIND_META = {
  text: { labelZh: "文本", labelEn: "Text", icon: FileText, tint: "rgba(148,163,184,0.22)", fg: "#94a3b8" },
  rich_text: { labelZh: "富文本", labelEn: "Rich", icon: FileText, tint: "rgba(168,85,247,0.2)", fg: "#c084fc" },
  link: { labelZh: "链接", labelEn: "Link", icon: Link2, tint: "rgba(10,132,255,0.22)", fg: "#60a5fa" },
  image: { labelZh: "图片", labelEn: "Image", icon: ImageIcon, tint: "rgba(48,209,88,0.20)", fg: "#4ade80" },
  file: { labelZh: "文件", labelEn: "File", icon: Folder, tint: "rgba(251,191,36,0.20)", fg: "#fbbf24" },
  color: { labelZh: "颜色", labelEn: "Color", icon: Palette, tint: "rgba(236,72,153,0.20)", fg: "#f472b6" },
  code: { labelZh: "代码", labelEn: "Code", icon: Code2, tint: "rgba(6,182,212,0.20)", fg: "#22d3ee" },
} as const;

export const ClipCard = memo(function ClipCard({
  item,
  index,
  selected,
  multiSelected,
  compact,
  onClick,
  onDoubleClick,
}: ClipCardProps) {
  const thumbUrl = useAppStore((s) => (item.thumbPath ? s.blobCache[item.thumbPath] : undefined));
  const { language, togglePin, pasteSelected, deleteSelected, loadBlobPreview, collections } =
    useAppStore(
      useShallow((s) => ({
        language: s.settings?.language,
        togglePin: s.togglePin,
        pasteSelected: s.pasteSelected,
        deleteSelected: s.deleteSelected,
        loadBlobPreview: s.loadBlobPreview,
        collections: s.collections,
      }))
    );
  useEffect(() => {
    if (item.kind === "image" && item.thumbPath && !thumbUrl) {
      void loadBlobPreview(item.thumbPath);
    }
  }, [item.kind, item.thumbPath, thumbUrl, loadBlobPreview]);
  const isZh = (language ?? "zh-CN") !== "en";
  const isMac = isMacPlatform();
  const meta = KIND_META[item.kind];
  const Icon = meta.icon;
  const domain = item.kind === "link" && item.textContent ? extractDomain(item.textContent) : null;
  const itemCols = collections.filter((c) => item.collectionIds.includes(c.id));

  return (
    <div
      role="button"
      tabIndex={0}
      onClick={onClick}
      onDoubleClick={onDoubleClick}
      className={`clip-card group flex flex-col gap-2 px-3 py-2.5 h-full ${
        selected || multiSelected ? "is-selected" : ""
      }`}
    >
      {/* Card Header */}
      <div className="flex items-center justify-between gap-2 min-w-0">
        <div className="flex items-center gap-1.5 min-w-0">
          <span
            className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded-md text-[11px] font-semibold shrink-0"
            style={{ background: meta.tint, color: "var(--fg)" }}
          >
            <Icon size={10.5} strokeWidth={2} style={{ color: meta.fg }} />
            <span>{isZh ? meta.labelZh : meta.labelEn}</span>
          </span>
          {item.sourceApp && (
            <span className="text-[11px] truncate" style={{ color: "var(--fg-muted)" }}>
              {item.sourceApp}
            </span>
          )}
          <span className="text-[11px] tabular shrink-0" style={{ color: "var(--fg-muted)" }}>
            · {formatRelativeTime(item.updatedAt, isZh)}
          </span>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          {/* Quick action buttons on hover */}
          <div className="hidden group-hover:flex items-center gap-0.5">
            <button
              type="button"
              className="wp-btn w-5 h-5 rounded-md"
              title="Copy"
              onClick={(e) => {
                e.stopPropagation();
                void pasteSelected(item.id, false, true);
              }}
            >
              <Copy size={11} />
            </button>
            <button
              type="button"
              className="wp-btn w-5 h-5 rounded-md"
              title="Pin"
              style={item.isPinned ? { color: "var(--accent-ink)" } : undefined}
              onClick={(e) => {
                e.stopPropagation();
                void togglePin(item.id);
              }}
            >
              <Pin size={11} />
            </button>
            <button
              type="button"
              className="wp-btn w-5 h-5 rounded-md"
              title="Delete"
              style={{ color: "var(--danger)" }}
              onClick={(e) => {
                e.stopPropagation();
                void deleteSelected([item.id]);
              }}
            >
              <Trash2 size={11} />
            </button>
          </div>

          {item.isPinned && (
            <Pin size={11.5} className="group-hover:hidden" style={{ color: "var(--accent-ink)" }} />
          )}

          {index < 9 && (
            <span className="wp-kbd">
              {isMac ? `⌘${index + 1}` : `^${index + 1}`}
            </span>
          )}
        </div>
      </div>

      {/* Type-Specific Content Preview */}
      <div className="flex-1 min-h-0 flex flex-col justify-center">
        {item.kind === "color" && item.colorHex && (
          <div className="flex items-center gap-3 py-0.5">
            <div
              className="w-10 h-10 rounded-[10px] shrink-0"
              style={{
                background: item.colorHex,
                border: "1px solid rgba(255,255,255,0.28)",
                boxShadow: "0 6px 14px -6px rgba(0,0,0,0.45)",
              }}
            />
            <div className="min-w-0">
              <div className="mono text-[13.5px] font-semibold tracking-tight" style={{ color: "var(--fg)" }}>
                {item.colorHex}
              </div>
              {item.colorRgb && (
                <div className="mono text-[11px] truncate" style={{ color: "var(--fg-muted)" }}>
                  {item.colorRgb}
                </div>
              )}
            </div>
          </div>
        )}

        {item.kind === "image" && (
          <div className="flex items-center gap-3 min-w-0">
            <div
              className={`rounded-lg overflow-hidden shrink-0 flex items-center justify-center ${
                compact ? "w-16 h-11" : "w-full h-24"
              }`}
              style={{
                background: "var(--surface-well)",
                border: "1px solid var(--border-subtle)",
              }}
            >
              {thumbUrl ? (
                <img
                  src={thumbUrl}
                  alt={item.textContent ?? "Clipboard image"}
                  className="w-full h-full object-cover"
                />
              ) : (
                <ImageIcon size={18} style={{ color: "var(--fg-muted)" }} />
              )}
            </div>
            {compact && (
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium tabular" style={{ color: "var(--fg)" }}>
                  {item.imageWidth && item.imageHeight
                    ? `${item.imageWidth} × ${item.imageHeight}`
                    : "Image"}
                </div>
                <div className="text-[11px] tabular" style={{ color: "var(--fg-muted)" }}>
                  {formatBytes(item.byteSize)}
                </div>
              </div>
            )}
          </div>
        )}

        {item.kind === "link" && (
          <div className="flex flex-col gap-1 min-w-0">
            {domain && (
              <span
                className="mono text-[11px] font-medium self-start px-1.5 py-0.5 rounded-md"
                style={{ background: "var(--accent-soft)", color: "var(--accent-ink)" }}
              >
                {domain}
              </span>
            )}
            <div
              className={`text-[12.5px] break-all ${compact ? "line-clamp-1" : "line-clamp-3"}`}
              style={{ color: "var(--fg-2)" }}
            >
              {item.textContent}
            </div>
          </div>
        )}

        {item.kind === "code" && (
          <div
            className="px-2.5 py-1.5 rounded-lg overflow-hidden"
            style={{
              background: "var(--surface-well)",
              border: "1px solid var(--border-subtle)",
            }}
          >
            <pre
              className={`mono m-0 text-[11.5px] leading-[1.45] whitespace-pre-wrap break-all overflow-hidden ${
                compact ? "line-clamp-2" : "line-clamp-4"
              }`}
              style={{ color: "var(--fg-2)" }}
            >
              {item.textContent}
            </pre>
          </div>
        )}

        {item.kind === "file" && (
          <div className="flex flex-col gap-1 min-w-0">
            <div className="text-[12.5px] font-medium truncate" style={{ color: "var(--fg)" }}>
              {item.filePaths[0]?.split(/[\\/]/).pop() || item.textContent}
              {item.filePaths.length > 1 && (
                <span className="ml-1.5 text-[11px] tabular" style={{ color: "var(--fg-muted)" }}>
                  +{item.filePaths.length - 1}
                </span>
              )}
            </div>
            <div className="mono text-[11px] truncate tabular" style={{ color: "var(--fg-muted)" }}>
              {formatBytes(item.fileTotalBytes)} · {item.filePaths.length} {isZh ? "个文件" : "file(s)"}
            </div>
          </div>
        )}

        {(item.kind === "text" || item.kind === "rich_text") && (
          <div
            className={`text-[12.5px] leading-[1.48] whitespace-pre-wrap break-words overflow-hidden ${
              compact ? "line-clamp-2" : "line-clamp-4"
            }`}
            style={{ color: "var(--fg)" }}
          >
            {item.textContent}
          </div>
        )}
      </div>

      {/* Footer chips for collections & copy count */}
      {(itemCols.length > 0 || item.copyCount > 1 || (item.kind === "image" && !compact)) && (
        <div className="flex items-center justify-between gap-2 pt-0.5">
          <div className="flex items-center gap-1 min-w-0 overflow-hidden">
            {itemCols.slice(0, 3).map((col) => (
              <span
                key={col.id}
                className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded-full text-[11px] shrink-0"
                style={{ background: "var(--control-bg)", color: "var(--fg-2)" }}
              >
                <span className="w-1.5 h-1.5 rounded-full" style={{ background: col.color }} />
                <span>{col.name}</span>
              </span>
            ))}
          </div>
          <div className="flex items-center gap-2 text-[11px] tabular shrink-0" style={{ color: "var(--fg-muted)" }}>
            {item.kind === "image" && !compact && item.imageWidth && item.imageHeight && (
              <span>
                {item.imageWidth}×{item.imageHeight}
              </span>
            )}
            {item.copyCount > 1 && <span>×{item.copyCount}</span>}
          </div>
        </div>
      )}
    </div>
  );
});
