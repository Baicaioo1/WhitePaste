<div align="center">

<img src="../resources/app_icon.png" alt="WhitePaste Logo" width="88" height="88" />

# WhitePaste

**Cross-platform Apple Liquid Glass clipboard manager combining PasteNow's UI, PastePal's workflows, and Ditto's rock-solid stability**

[简体中文](../README.md) | **English (Current)**

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.0"><img src="https://img.shields.io/badge/release-v1.0.0-38BDF8?style=flat-square&labelColor=0F172A" alt="Release v1.0.0" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-64748B?style=flat-square&labelColor=0F172A" alt="Platform" />
  <img src="https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20React%2019-0A84FF?style=flat-square&labelColor=0F172A" alt="Stack" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=0F172A" alt="CI Status" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-MIT-64748B?style=flat-square&labelColor=0F172A" alt="MIT License" /></a>
</p>
<!-- AUTO:BADGES:END -->

</div>

---

<!-- AUTO:WHATS_NEW:START -->
### Latest Release · `v1.0.0` (2026-12-24)

- Initial public dual-platform release for **macOS 14+** and **Windows 10/11**, built with **Tauri 2, Rust, React 19, and Tailwind CSS v4**.
- **PasteNow Liquid Glass UI**: native macOS `NSGlassEffectView` (with `NSVisualEffectView` fallback), Windows Acrylic/Mica backdrop, list/grid views, floating/bottom-dock/side-drawer modes, color swatches, image thumbnails, link domain chips, code blocks, and Space Quick Look.
- **PastePal Workflows**: color-coded Collections (exempt from pruning), collapsible inline editor & 8 quick text/JSON transforms, password-manager ignore rules, and native OS privacy pasteboard filtering.
- **Ditto Stability & Keyboard Speed**: background Rust clipboard watcher, SQLite WAL + FTS5 (`trigram` + CJK fallback), SHA-256 dedup & bump-to-top, external Blob GC, `Cmd/Ctrl+1..9` quick paste, multi-select merge paste, atomic `.wppart` writes, macOS Accessibility TCC upgrade recovery, and in-app GitHub Release updater.
<!-- AUTO:WHATS_NEW:END -->

---

## Downloads

<!-- AUTO:DOWNLOADS:START -->
| Platform | Package | Link |
| :--- | :--- | :--- |
| **macOS 14+ (Apple Silicon)** | DMG Installer | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
| **Windows 10/11 (x64)** | NSIS Setup / Portable ZIP | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
<!-- AUTO:DOWNLOADS:END -->

## Build from Source

```bash
npm install
npm run typecheck && npm test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

## License

[MIT](../LICENSE) © 2026 Baicaioo1
