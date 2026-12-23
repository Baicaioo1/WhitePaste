import { describe, it, expect, beforeEach } from "vitest";
import { useAppStore } from "./useAppStore";

describe("useAppStore", () => {
  beforeEach(async () => {
    useAppStore.setState({
      search: "",
      filter: "all",
      activeCollectionId: null,
      selectedIds: [],
    });
    await useAppStore.getState().init();
  });

  it("filters by kind and search keyword", async () => {
    useAppStore.getState().setFilter("color");
    await new Promise((r) => setTimeout(r, 20));
    const colors = useAppStore.getState().clips;
    expect(colors.length).toBeGreaterThan(0);
    expect(colors.every((c) => c.kind === "color")).toBe(true);

    useAppStore.getState().setFilter("all");
    useAppStore.getState().setSearch("WhitePaste");
    await new Promise((r) => setTimeout(r, 20));
    const searched = useAppStore.getState().clips;
    expect(searched.length).toBeGreaterThan(0);
  });

  it("tracks multi-select toggle order and clears cleanly", () => {
    const { clips } = useAppStore.getState();
    const a = clips[0].id;
    const b = clips[1].id;
    useAppStore.getState().toggleMultiSelect(a);
    useAppStore.getState().toggleMultiSelect(b);
    expect(useAppStore.getState().selectedIds).toEqual([a, b]);
    useAppStore.getState().toggleMultiSelect(a);
    expect(useAppStore.getState().selectedIds).toEqual([b]);
    useAppStore.getState().clearMultiSelect();
    expect(useAppStore.getState().selectedIds).toEqual([]);
  });

  it("opens and dismisses permission guide cleanly", async () => {
    useAppStore.getState().setPermissionGuideOpen(true);
    expect(useAppStore.getState().permissionGuideOpen).toBe(true);
    await useAppStore.getState().dismissPermissionGuide();
    expect(useAppStore.getState().permissionGuideOpen).toBe(false);
  });
});
