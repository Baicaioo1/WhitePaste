import { useState } from "react";
import { Layers, Trash2, X } from "lucide-react";
import { useShallow } from "zustand/react/shallow";
import { useAppStore } from "../store/useAppStore";
import { tFor } from "../lib/i18n";

export function MultiSelectBar() {
  const { selectedIds, clearMultiSelect, mergePasteSelected, deleteSelected, language } = useAppStore(
    useShallow((s) => ({
      selectedIds: s.selectedIds,
      clearMultiSelect: s.clearMultiSelect,
      mergePasteSelected: s.mergePasteSelected,
      deleteSelected: s.deleteSelected,
      language: s.settings?.language,
    }))
  );
  const [sep, setSep] = useState("\n");
  const t = tFor(language ?? "zh-CN");

  if (selectedIds.length < 2) return null;

  const sepOptions = [
    { val: "\n", label: t.sepNewline },
    { val: " ", label: t.sepSpace },
    { val: ", ", label: t.sepComma },
  ];

  return (
    <div className="fixed bottom-11 left-1/2 -translate-x-1/2 z-40 wp-pop">
      <div className="glass-modal rounded-full px-3.5 py-2 flex items-center gap-2.5">
        <span className="inline-flex items-center gap-1.5 text-[12px] font-semibold tabular" style={{ color: "var(--accent-ink)" }}>
          <Layers size={13.5} />
          {t.selectedCount(selectedIds.length)}
        </span>

        <div className="w-px h-4" style={{ background: "var(--border-subtle)" }} />

        <div className="flex items-center gap-1">
          {sepOptions.map((o) => (
            <button
              key={o.label}
              type="button"
              onClick={() => setSep(o.val)}
              className="wp-btn h-6 px-2 rounded-full text-[11px]"
              style={
                sep === o.val
                  ? { background: "var(--control-active)", color: "var(--fg)" }
                  : undefined
              }
            >
              {o.label}
            </button>
          ))}
        </div>

        <button
          type="button"
          className="wp-btn wp-btn-primary h-7 px-3 rounded-full text-[12px]"
          onClick={() => void mergePasteSelected(sep)}
        >
          {t.mergePaste}
        </button>

        <button
          type="button"
          className="wp-btn wp-btn-danger h-7 w-7 rounded-full"
          title={t.delete}
          onClick={() => void deleteSelected(selectedIds)}
        >
          <Trash2 size={13} />
        </button>

        <button
          type="button"
          className="wp-btn h-7 w-7 rounded-full"
          title={t.clearSelection}
          onClick={clearMultiSelect}
        >
          <X size={13} />
        </button>
      </div>
    </div>
  );
}
