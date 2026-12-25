export type TransformKind =
  | "trim"
  | "uppercase"
  | "lowercase"
  | "title"
  | "single_line"
  | "collapse_blank"
  | "json_pretty"
  | "json_minify";

export function applyTextTransform(input: string, kind: TransformKind): { text: string; error?: string } {
  switch (kind) {
    case "trim":
      return { text: input.trim() };
    case "uppercase":
      return { text: input.toUpperCase() };
    case "lowercase":
      return { text: input.toLowerCase() };
    case "title":
      return {
        text: input.replace(/\b([a-z])/g, (m) => m.toUpperCase()),
      };
    case "single_line":
      return {
        text: input
          .split(/\r?\n/)
          .map((l) => l.trim())
          .filter(Boolean)
          .join(" "),
      };
    case "collapse_blank":
      return {
        text: input.replace(/\r\n/g, "\n").replace(/\n{3,}/g, "\n\n").trim(),
      };
    case "json_pretty":
      try {
        return { text: JSON.stringify(JSON.parse(input), null, 2) };
      } catch {
        return { text: input, error: "内容不是有效的 JSON" };
      }
    case "json_minify":
      try {
        return { text: JSON.stringify(JSON.parse(input)) };
      } catch {
        return { text: input, error: "内容不是有效的 JSON" };
      }
  }
}

export function extractDomain(urlText: string): string | null {
  try {
    const parsed = new URL(urlText.trim());
    return parsed.hostname.replace(/^www\./, "");
  } catch {
    return null;
  }
}

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  let val = bytes;
  let idx = 0;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return idx === 0 ? `${Math.round(val)} B` : `${val.toFixed(1)} ${units[idx]}`;
}

export function formatMB(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0.0 MB";
  const mb = bytes / (1024 * 1024);
  if (mb > 0 && mb < 0.1) return "0.1 MB";
  return `${mb.toFixed(1)} MB`;
}

export function formatRelativeTime(timestampMs: number, isZh = true): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - timestampMs) / 1000));
  if (diffSec < 10) return isZh ? "刚刚" : "Just now";
  if (diffSec < 60) return isZh ? `${diffSec} 秒前` : `${diffSec}s ago`;
  const min = Math.floor(diffSec / 60);
  if (min < 60) return isZh ? `${min} 分钟前` : `${min}m ago`;
  const hr = Math.floor(min / 60);
  if (hr < 24) return isZh ? `${hr} 小时前` : `${hr}h ago`;
  const day = Math.floor(hr / 24);
  if (day < 30) return isZh ? `${day} 天前` : `${day}d ago`;
  const d = new Date(timestampMs);
  return `${d.getMonth() + 1}/${d.getDate()}`;
}

export function mergeClipsText(texts: string[], separator: string): string {
  return texts.filter((t) => t.length > 0).join(separator);
}

export function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") return true;
  return /mac/i.test(navigator.platform || navigator.userAgent);
}

export function formatShortcutLabel(shortcut: string, isMac = isMacPlatform()): string {
  if (!shortcut) return "";
  return shortcut
    .replace(/CommandOrControl/g, isMac ? "⌘" : "Ctrl")
    .replace(/Cmd/g, isMac ? "⌘" : "Ctrl")
    .replace(/Shift/g, isMac ? "⇧" : "Shift")
    .replace(/Alt/g, isMac ? "⌥" : "Alt")
    .replace(/Option/g, isMac ? "⌥" : "Alt")
    .replace(/\+/g, isMac ? " " : " + ");
}
