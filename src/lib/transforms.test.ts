import { describe, it, expect } from "vitest";
import {
  applyTextTransform,
  extractDomain,
  formatBytes,
  formatMB,
  mergeClipsText,
  formatShortcutLabel,
} from "./transforms";

describe("transforms", () => {
  it("formats and minifies valid JSON, returns error on invalid JSON", () => {
    const pretty = applyTextTransform('{"a":1,"b":2}', "json_pretty");
    expect(pretty.error).toBeUndefined();
    expect(pretty.text).toBe('{\n  "a": 1,\n  "b": 2\n}');

    const minified = applyTextTransform(pretty.text, "json_minify");
    expect(minified.text).toBe('{"a":1,"b":2}');

    const bad = applyTextTransform("{not json", "json_pretty");
    expect(bad.error).toBeTruthy();
    expect(bad.text).toBe("{not json");
  });

  it("handles line collapsing, single line, and case transforms", () => {
    expect(applyTextTransform("a\n\n\n\nb", "collapse_blank").text).toBe("a\n\nb");
    expect(applyTextTransform("  hello  \n  world ", "single_line").text).toBe("hello world");
    expect(applyTextTransform("hello world", "title").text).toBe("Hello World");
    expect(applyTextTransform("AbC", "uppercase").text).toBe("ABC");
    expect(applyTextTransform("AbC", "lowercase").text).toBe("abc");
    expect(applyTextTransform("  padded  ", "trim").text).toBe("padded");
  });

  it("extracts domains, formats bytes, merges clips, and formats shortcuts", () => {
    expect(extractDomain("https://www.tauri.app/v2/guide")).toBe("tauri.app");
    expect(extractDomain("not a url")).toBeNull();
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatMB(0)).toBe("0.0 MB");
    expect(formatMB(1024)).toBe("0.1 MB");
    expect(formatMB(4_928_307)).toBe("4.7 MB");
    expect(mergeClipsText(["alpha", "", "beta"], " | ")).toBe("alpha | beta");
    expect(formatShortcutLabel("CommandOrControl+Shift+V", true)).toBe("⌘ ⇧ V");
    expect(formatShortcutLabel("CommandOrControl+Shift+V", false)).toBe("Ctrl + Shift + V");
  });
});
