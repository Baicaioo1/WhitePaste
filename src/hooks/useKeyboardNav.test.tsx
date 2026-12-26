import { describe, it, expect, vi, beforeEach } from "vitest";
import { render } from "@testing-library/react";
import { useRef } from "react";
import { useKeyboardNav } from "./useKeyboardNav";
import { useAppStore } from "../store/useAppStore";

function Harness() {
  const ref = useRef<HTMLInputElement | null>(null);
  useKeyboardNav(ref);
  return <input ref={ref} data-testid="search" />;
}

describe("useKeyboardNav", () => {
  beforeEach(() => {
    useAppStore.setState({
      selectedId: 1,
      selectedIds: [],
      search: "",
      permissionGuideOpen: false,
      quickLookOpen: false,
      updateModalOpen: false,
      settingsOpen: false,
    });
  });

  it("ignores IME composing Enter so CJK confirmation never pastes", () => {
    const pasteSpy = vi.fn().mockResolvedValue(undefined);
    useAppStore.setState({ pasteSelected: pasteSpy });
    const { getByTestId } = render(<Harness />);
    const input = getByTestId("search");
    input.focus();
    const ev = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    Object.defineProperty(ev, "isComposing", { value: true });
    input.dispatchEvent(ev);
    expect(pasteSpy).not.toHaveBeenCalled();
  });

  it("unwinds permissionGuideOpen via Escape and blocks list shortcuts while open", () => {
    const dismissSpy = vi.fn().mockResolvedValue(undefined);
    const deleteSpy = vi.fn().mockResolvedValue(undefined);
    useAppStore.setState({
      permissionGuideOpen: true,
      dismissPermissionGuide: dismissSpy,
      deleteSelected: deleteSpy,
    });
    render(<Harness />);
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Backspace", metaKey: true, bubbles: true, cancelable: true }));
    expect(deleteSpy).not.toHaveBeenCalled();
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }));
    expect(dismissSpy).toHaveBeenCalledTimes(1);
  });
});
