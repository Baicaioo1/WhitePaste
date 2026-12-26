import { useState } from "react";
import { useShallow } from "zustand/react/shallow";
import {
  Layers,
  Pin,
  FileText,
  Link2,
  Image as ImageIcon,
  Folder,
  Palette,
  Code2,
  Plus,
  Trash2,
  Check,
  X,
} from "lucide-react";
import { useAppStore, type FilterMode } from "../store/useAppStore";
import { tFor } from "../lib/i18n";

const COLLECTION_COLORS = ["#0A84FF", "#A855F7", "#30D158", "#F59E0B", "#EC4899", "#06B6D4"];

export function Sidebar() {
  const {
    counts,
    filter,
    setFilter,
    collections,
    activeCollectionId,
    setActiveCollection,
    createCollection,
    deleteCollection,
    dockMode,
    language,
  } = useAppStore(
    useShallow((s) => ({
      counts: s.counts,
      filter: s.filter,
      setFilter: s.setFilter,
      collections: s.collections,
      activeCollectionId: s.activeCollectionId,
      setActiveCollection: s.setActiveCollection,
      createCollection: s.createCollection,
      deleteCollection: s.deleteCollection,
      dockMode: s.dockMode,
      language: s.settings?.language,
    }))
  );

  const t = tFor(language ?? "zh-CN");
  const [adding, setAdding] = useState(false);
  const [newName, setNewName] = useState("");
  const [newColor, setNewColor] = useState(COLLECTION_COLORS[0]);

  const filters: { id: FilterMode; label: string; count: number; icon: React.ReactNode }[] = [
    { id: "all", label: t.all, count: counts.all, icon: <Layers size={13.5} strokeWidth={1.8} /> },
    { id: "pinned", label: t.pinned, count: counts.pinned, icon: <Pin size={13.5} strokeWidth={1.8} /> },
    { id: "text", label: t.text, count: counts.text, icon: <FileText size={13.5} strokeWidth={1.8} /> },
    { id: "link", label: t.link, count: counts.link, icon: <Link2 size={13.5} strokeWidth={1.8} /> },
    { id: "image", label: t.image, count: counts.image, icon: <ImageIcon size={13.5} strokeWidth={1.8} /> },
    { id: "file", label: t.file, count: counts.file, icon: <Folder size={13.5} strokeWidth={1.8} /> },
    { id: "color", label: t.color, count: counts.color, icon: <Palette size={13.5} strokeWidth={1.8} /> },
    { id: "code", label: t.code, count: counts.code, icon: <Code2 size={13.5} strokeWidth={1.8} /> },
  ];

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    await createCollection(newName, newColor);
    setNewName("");
    setAdding(false);
  };

  // Horizontal pill bar for Bottom Dock & Side Drawer modes
  if (dockMode !== "floating") {
    return (
      <div
        className="wp-layer flex items-center gap-1.5 px-3.5 py-2 overflow-x-auto shrink-0"
        style={{ borderBottom: "1px solid var(--border-subtle)" }}
      >
        {filters.map((f) => {
          const active = activeCollectionId === null && filter === f.id;
          return (
            <button
              key={f.id}
              type="button"
              onClick={() => setFilter(f.id)}
              className="wp-btn h-7 px-2.5 rounded-full shrink-0 text-[12px]"
              style={
                active
                  ? {
                      background: "var(--accent)",
                      color: "#FFFFFF",
                      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.28)",
                    }
                  : { background: "var(--control-bg)", color: "var(--fg-2)" }
              }
            >
              {f.icon}
              <span>{f.label}</span>
              <span className="tabular opacity-75 text-[11px]">{f.count}</span>
            </button>
          );
        })}
        {collections.length > 0 && (
          <div className="w-px h-4 mx-1 shrink-0" style={{ background: "var(--border-subtle)" }} />
        )}
        {collections.map((col) => {
          const active = activeCollectionId === col.id;
          return (
            <button
              key={col.id}
              type="button"
              onClick={() => setActiveCollection(col.id)}
              className="wp-btn h-7 px-2.5 rounded-full shrink-0 text-[12px]"
              style={
                active
                  ? { background: "var(--accent-soft)", color: "var(--accent-ink)", borderColor: "var(--border-selected)" }
                  : { background: "var(--control-bg)", color: "var(--fg-2)" }
              }
            >
              <span className="w-2 h-2 rounded-full shrink-0" style={{ background: col.color }} />
              <span>{col.name}</span>
              <span className="tabular opacity-75 text-[11px]">{col.itemCount}</span>
            </button>
          );
        })}
      </div>
    );
  }

  return (
    <aside
      className="wp-layer w-[178px] shrink-0 flex flex-col py-3 px-2.5 overflow-y-auto"
      style={{
        background: "var(--surface-rail)",
        borderRight: "1px solid var(--border-subtle)",
      }}
    >
      <div className="px-2 pb-1.5 text-[11px] font-semibold tracking-wide" style={{ color: "var(--fg-muted)" }}>
        {t.smartFilters}
      </div>

      <nav className="flex flex-col gap-0.5">
        {filters.map((f) => {
          const active = activeCollectionId === null && filter === f.id;
          return (
            <button
              key={f.id}
              type="button"
              onClick={() => setFilter(f.id)}
              className="wp-btn justify-between px-2.5 h-8 rounded-[9px] text-[12.5px] w-full"
              style={
                active
                  ? {
                      background: "var(--accent)",
                      color: "#FFFFFF",
                      fontWeight: 600,
                      boxShadow: "inset 0 1px 0 rgba(255,255,255,0.28), 0 4px 12px -6px rgba(10,132,255,0.65)",
                    }
                  : { color: "var(--fg-2)" }
              }
            >
              <span className="flex items-center gap-2 min-w-0">
                <span className="shrink-0 opacity-90">{f.icon}</span>
                <span className="truncate">{f.label}</span>
              </span>
              <span
                className="tabular text-[11px] font-medium shrink-0"
                style={{ color: active ? "rgba(255,255,255,0.85)" : "var(--fg-muted)" }}
              >
                {f.count}
              </span>
            </button>
          );
        })}
      </nav>

      <div className="my-3 h-px mx-2" style={{ background: "var(--border-subtle)" }} />

      <div className="flex items-center justify-between px-2 pb-1.5">
        <span className="text-[11px] font-semibold tracking-wide" style={{ color: "var(--fg-muted)" }}>
          {t.collections}
        </span>
        <button
          type="button"
          onClick={() => setAdding((v) => !v)}
          className="wp-btn w-5 h-5 rounded-md"
          title={t.newCollection}
          aria-label={t.newCollection}
        >
          <Plus size={12.5} />
        </button>
      </div>

      <div className="flex flex-col gap-0.5">
        {collections.map((col) => {
          const active = activeCollectionId === col.id;
          return (
            <div key={col.id} className="group relative flex items-center">
              <button
                type="button"
                onClick={() => setActiveCollection(col.id)}
                className="wp-btn justify-between px-2.5 h-8 rounded-[9px] text-[12.5px] w-full"
                style={
                  active
                    ? {
                        background: "var(--accent-soft)",
                        color: "var(--accent-ink)",
                        borderColor: "var(--border-selected)",
                        fontWeight: 600,
                      }
                    : { color: "var(--fg-2)" }
                }
              >
                <span className="flex items-center gap-2 min-w-0">
                  <span
                    className="w-2.5 h-2.5 rounded-full shrink-0"
                    style={{ background: col.color }}
                  />
                  <span className="truncate">{col.name}</span>
                </span>
                <span className="tabular text-[11px] group-hover:hidden" style={{ color: "var(--fg-muted)" }}>
                  {col.itemCount}
                </span>
              </button>
              <button
                type="button"
                aria-label={t.delete}
                onClick={(e) => {
                  e.stopPropagation();
                  void deleteCollection(col.id);
                }}
                className="wp-btn hidden group-hover:inline-flex absolute right-1.5 w-5 h-5 rounded-md"
                style={{ color: "var(--danger)" }}
              >
                <Trash2 size={11.5} />
              </button>
            </div>
          );
        })}
      </div>

      {adding && (
        <form onSubmit={handleCreate} className="mt-2 p-2 rounded-[10px] glass-well flex flex-col gap-2">
          <input
            autoFocus
            type="text"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            placeholder={t.collectionPlaceholder}
            className="w-full h-7 px-2 rounded-md text-[12px] bg-transparent outline-none"
            style={{
              border: "1px solid var(--border-subtle)",
              color: "var(--fg)",
            }}
          />
          <div className="flex items-center justify-between gap-1">
            <div className="flex items-center gap-1">
              {COLLECTION_COLORS.map((c) => (
                <button
                  key={c}
                  type="button"
                  onClick={() => setNewColor(c)}
                  className="w-4 h-4 rounded-full cursor-pointer"
                  style={{
                    background: c,
                    outline: newColor === c ? "2px solid var(--fg)" : "none",
                    outlineOffset: 1,
                  }}
                />
              ))}
            </div>
            <div className="flex items-center gap-0.5">
              <button type="submit" className="wp-btn w-6 h-6 rounded-md" style={{ color: "var(--ok)" }}>
                <Check size={12.5} />
              </button>
              <button
                type="button"
                className="wp-btn w-6 h-6 rounded-md"
                onClick={() => {
                  setAdding(false);
                  setNewName("");
                }}
              >
                <X size={12.5} />
              </button>
            </div>
          </div>
        </form>
      )}
    </aside>
  );
}
