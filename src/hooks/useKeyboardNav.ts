import { useEffect } from "react";
import { useAppStore } from "../store/useAppStore";
import { api } from "../lib/tauri";

export function useKeyboardNav(searchInputRef: React.RefObject<HTMLInputElement | null>) {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      // Never hijack Enter/Escape/Arrows while confirming CJK/IME composition.
      if (e.isComposing || e.keyCode === 229) return;
      const st = useAppStore.getState();
      const target = e.target as HTMLElement | null;
      const isEditing =
        target != null &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT" ||
          target.isContentEditable);
      const isSearchFocused = target === searchInputRef.current;
      const mod = e.metaKey || e.ctrlKey;

      // Cmd/Ctrl + , -> Preferences
      if (mod && e.key === ",") {
        e.preventDefault();
        st.openSettings("general");
        return;
      }

      // Cmd/Ctrl + F or `/` -> Focus Search
      if ((mod && e.key.toLowerCase() === "f") || (!isEditing && e.key === "/")) {
        e.preventDefault();
        searchInputRef.current?.focus();
        searchInputRef.current?.select();
        return;
      }

      // Esc unwinds layers cleanly
      if (e.key === "Escape") {
        e.preventDefault();
        if (st.permissionGuideOpen) {
          void st.dismissPermissionGuide();
        } else if (st.quickLookOpen) {
          st.setQuickLookOpen(false);
        } else if (st.updateModalOpen) {
          st.setUpdateModalOpen(false);
        } else if (st.settingsOpen) {
          st.closeSettings();
        } else if (st.selectedIds.length > 0) {
          st.clearMultiSelect();
        } else if (st.search.length > 0) {
          st.setSearch("");
        } else {
          void api.hideMainWindow();
        }
        return;
      }

      if (st.settingsOpen || st.updateModalOpen || st.permissionGuideOpen || st.quickLookOpen) return;

      // Cmd/Ctrl + 1..9 -> Instant quick paste
      if (mod && e.key >= "1" && e.key <= "9") {
        const idx = Number(e.key) - 1;
        const clip = st.clips[idx];
        if (clip) {
          e.preventDefault();
          void st.pasteSelected(clip.id, e.shiftKey, false);
        }
        return;
      }

      // Allow arrow navigation & Enter paste while search bar is focused
      if (isEditing && !isSearchFocused) return;

      if (e.key === "ArrowDown" || (st.dockMode === "bottom_dock" && e.key === "ArrowRight")) {
        e.preventDefault();
        st.moveSelection(1);
        return;
      }
      if (e.key === "ArrowUp" || (st.dockMode === "bottom_dock" && e.key === "ArrowLeft")) {
        e.preventDefault();
        st.moveSelection(-1);
        return;
      }
      if (st.viewMode === "grid" && st.dockMode !== "bottom_dock") {
        if (e.key === "ArrowRight") {
          e.preventDefault();
          st.moveSelection(1);
          return;
        }
        if (e.key === "ArrowLeft") {
          e.preventDefault();
          st.moveSelection(-1);
          return;
        }
      }

      if (e.key === "Enter" && st.selectedId != null) {
        e.preventDefault();
        if (st.selectedIds.length > 1) {
          void st.mergePasteSelected("\n");
        } else {
          void st.pasteSelected(st.selectedId, e.shiftKey, false);
        }
        return;
      }

      if (isSearchFocused) return;

      // Space -> Quick Look
      if (e.key === " " && st.selectedId != null) {
        e.preventDefault();
        st.setQuickLookOpen(!st.quickLookOpen);
        return;
      }

      // Cmd/Ctrl + I -> Toggle inspector
      if (mod && e.key.toLowerCase() === "i") {
        e.preventDefault();
        st.setInspectorOpen(!st.inspectorOpen);
        return;
      }

      // Cmd/Ctrl + P -> Toggle pin
      if (mod && e.key.toLowerCase() === "p" && st.selectedId != null) {
        e.preventDefault();
        void st.togglePin(st.selectedId);
        return;
      }

      // Cmd/Ctrl + C -> Copy only
      if (mod && e.key.toLowerCase() === "c" && st.selectedId != null) {
        e.preventDefault();
        void st.pasteSelected(st.selectedId, e.shiftKey, true);
        return;
      }

      // Cmd/Ctrl + Backspace -> Delete selected
      if (mod && e.key === "Backspace" && (st.selectedIds.length > 0 || st.selectedId != null)) {
        e.preventDefault();
        const targets = st.selectedIds.length > 0 ? st.selectedIds : [st.selectedId!];
        void st.deleteSelected(targets);
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [searchInputRef]);
}
