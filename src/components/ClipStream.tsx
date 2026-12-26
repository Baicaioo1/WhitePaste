import { useRef, useEffect, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { Clipboard, SearchX } from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";
import { tFor } from "../lib/i18n";
import { ClipCard } from "./ClipCard";

export function ClipStream() {
  const {
    clips,
    selectedId,
    selectedIds,
    setSelectedId,
    toggleMultiSelect,
    pasteSelected,
    viewMode,
    dockMode,
    search,
    filter,
    activeCollectionId,
    setSearch,
    setFilter,
    language,
  } = useAppStore(
    useShallow((s) => ({
      clips: s.clips,
      selectedId: s.selectedId,
      selectedIds: s.selectedIds,
      setSelectedId: s.setSelectedId,
      toggleMultiSelect: s.toggleMultiSelect,
      pasteSelected: s.pasteSelected,
      viewMode: s.viewMode,
      dockMode: s.dockMode,
      search: s.search,
      filter: s.filter,
      activeCollectionId: s.activeCollectionId,
      setSearch: s.setSearch,
      setFilter: s.setFilter,
      language: s.settings?.language,
    }))
  );

  const t = tFor(language ?? "zh-CN");
  const parentRef = useRef<HTMLDivElement>(null);
  const [gridCols, setGridCols] = useState(3);

  const isHorizontal = dockMode === "bottom_dock";
  const isGrid = !isHorizontal && viewMode === "grid";

  useEffect(() => {
    if (!isGrid) return;
    const el = parentRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const update = (w: number) => {
      const inner = Math.max(220, w - 28);
      setGridCols(Math.max(1, Math.floor((inner + 10) / 230)));
    };
    update(el.clientWidth);
    const ro = new ResizeObserver((entries) => {
      if (entries[0]) update(entries[0].contentRect.width);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [isGrid]);

  const rowCount = isGrid ? Math.ceil(clips.length / gridCols) : clips.length;

  const virtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => parentRef.current,
    horizontal: isHorizontal,
    estimateSize: (idx) => {
      if (isHorizontal) return 260;
      if (isGrid) return 156;
      const item = clips[idx];
      if (item?.kind === "color" || item?.kind === "image") return 92;
      if (item?.kind === "code") return 112;
      return 96;
    },
    overscan: isGrid ? 3 : 6,
  });

  useEffect(() => {
    if (selectedId == null) return;
    const idx = clips.findIndex((c) => c.id === selectedId);
    if (idx >= 0) {
      virtualizer.scrollToIndex(isGrid ? Math.floor(idx / gridCols) : idx, { align: "auto" });
    }
  }, [selectedId, clips, isGrid, gridCols, virtualizer]);

  if (clips.length === 0) {
    const isFiltering = Boolean(search.trim()) || filter !== "all" || activeCollectionId != null;
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-8 text-center gap-3">
        <div
          className="w-12 h-12 rounded-2xl flex items-center justify-center glass-surface"
          style={{ color: "var(--accent-ink)" }}
        >
          {isFiltering ? <SearchX size={22} strokeWidth={1.75} /> : <Clipboard size={22} strokeWidth={1.75} />}
        </div>
        <div className="text-[14px] font-semibold" style={{ color: "var(--fg)" }}>
          {isFiltering ? t.emptySearchTitle : t.emptyTitle}
        </div>
        <div className="text-[12.5px] max-w-[300px]" style={{ color: "var(--fg-muted)" }}>
          {isFiltering ? t.emptySearchDesc : t.emptyDesc}
        </div>
        {isFiltering && (
          <button
            type="button"
            className="wp-btn wp-btn-surface px-3.5 h-8 rounded-full mt-1"
            onClick={() => {
              setSearch("");
              setFilter("all");
            }}
          >
            {t.resetFilter}
          </button>
        )}
      </div>
    );
  }

  const handleCardClick = (e: React.MouseEvent, id: number) => {
    if (e.metaKey || e.ctrlKey) {
      toggleMultiSelect(id);
    } else {
      setSelectedId(id);
    }
  };

  if (isGrid) {
    return (
      <div ref={parentRef} className="flex-1 overflow-y-auto p-3.5">
        <div className="relative w-full" style={{ height: `${virtualizer.getTotalSize()}px` }}>
          {virtualizer.getVirtualItems().map((vRow) => {
            const start = vRow.index * gridCols;
            const rowItems = clips.slice(start, start + gridCols);
            return (
              <div
                key={vRow.index}
                data-index={vRow.index}
                className="absolute left-0 right-0 grid gap-2.5 pb-2.5"
                style={{
                  transform: `translateY(${vRow.start}px)`,
                  height: `${vRow.size}px`,
                  gridTemplateColumns: `repeat(${gridCols}, minmax(0, 1fr))`,
                }}
              >
                {rowItems.map((item, offset) => (
                  <div key={item.id} className="min-h-0 h-full">
                    <ClipCard
                      item={item}
                      index={start + offset}
                      selected={selectedId === item.id}
                      multiSelected={selectedIds.includes(item.id)}
                      compact={false}
                      onClick={(e) => handleCardClick(e, item.id)}
                      onDoubleClick={() => void pasteSelected(item.id, false, false)}
                    />
                  </div>
                ))}
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  if (isHorizontal) {
    return (
      <div ref={parentRef} className="flex-1 overflow-x-auto overflow-y-hidden px-3.5 py-3">
        <div
          className="relative h-full"
          style={{ width: `${virtualizer.getTotalSize()}px` }}
        >
          {virtualizer.getVirtualItems().map((vItem) => {
            const item = clips[vItem.index];
            return (
              <div
                key={item.id}
                className="absolute top-0 bottom-0 pr-2.5"
                style={{
                  left: `${vItem.start}px`,
                  width: `${vItem.size}px`,
                }}
              >
                <ClipCard
                  item={item}
                  index={vItem.index}
                  selected={selectedId === item.id}
                  multiSelected={selectedIds.includes(item.id)}
                  compact={false}
                  onClick={(e) => handleCardClick(e, item.id)}
                  onDoubleClick={() => void pasteSelected(item.id, false, false)}
                />
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  // Virtualized vertical list
  return (
    <div ref={parentRef} className="flex-1 overflow-y-auto px-3.5 py-3">
      <div
        className="relative w-full"
        style={{ height: `${virtualizer.getTotalSize()}px` }}
      >
        {virtualizer.getVirtualItems().map((vItem) => {
          const item = clips[vItem.index];
          return (
            <div
              key={item.id}
              data-index={vItem.index}
              ref={virtualizer.measureElement}
              className="absolute left-0 right-0 pb-2"
              style={{ transform: `translateY(${vItem.start}px)` }}
            >
              <ClipCard
                item={item}
                index={vItem.index}
                selected={selectedId === item.id}
                multiSelected={selectedIds.includes(item.id)}
                compact
                onClick={(e) => handleCardClick(e, item.id)}
                onDoubleClick={() => void pasteSelected(item.id, false, false)}
              />
            </div>
          );
        })}
      </div>
    </div>
  );
}
