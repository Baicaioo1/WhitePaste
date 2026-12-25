<div align="center">

<img src="../resources/app_icon.png" alt="WhitePaste Logo" width="88" height="88" />

# WhitePaste

**Cross-platform Apple Liquid Glass clipboard manager combining PasteNow's UI, PastePal's workflows, and Ditto's rock-solid stability**

[简体中文](../README.md) | **English (Current)**

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.1"><img src="https://img.shields.io/badge/release-v1.0.1-38BDF8?style=flat-square&labelColor=0F172A" alt="Release v1.0.1" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-64748B?style=flat-square&labelColor=0F172A" alt="Platform" />
  <img src="https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20React%2019-0A84FF?style=flat-square&labelColor=0F172A" alt="Stack" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=0F172A" alt="CI Status" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-MIT-64748B?style=flat-square&labelColor=0F172A" alt="MIT License" /></a>
</p>
<!-- AUTO:BADGES:END -->

</div>

---

<!-- AUTO:WHATS_NEW:START -->
### Latest Release · `v1.0.1` (2026-12-25)

- **macOS App-Cache `.pkg` Updater & Native Installer Handoff**: downloads exclusively into `~/Library/Caches/com.baicai.whitepaste/Updates/` (never touching `~/Downloads`), writes `.part` with size + `xar!` magic + optional SHA-256 verification before atomic rename and `cache_meta.json`, reuses validated cached packages, strips `com.apple.quarantine`, stores pending upgrade version in `NSUserDefaults`, and opens `/System/Library/CoreServices/Installer.app` directly with a 4-action Ready modal.
- **Dual Cleanup Prompts & Anti-Nag Policy**: delete immediately from the Ready modal, or accept the post-upgrade / up-to-date amber cleanup card (`Delete`, `Reveal in Finder`, `Keep for Now` saved to `NSUserDefaults` ignore list and reset on newer versions).
- **Non-Relocatable `.pkg` Packaging & Decoupled Release CI**: builds non-relocatable (`BundleIsRelocatable = False`) `/Applications`-targeted `WhitePaste-v1.0.1-macos.pkg`, auto-unregisters and cleans intermediate `.app` bundles, decouples Windows Release CI from macOS queues, and merges all platform checksums into a single `SHA256SUMS.txt`.
<!-- AUTO:WHATS_NEW:END -->

---

## Downloads

<!-- AUTO:DOWNLOADS:START -->
| Platform | Package | Link |
| :--- | :--- | :--- |
| **macOS 14+ (Apple Silicon)** | PKG Installer (Recommended) / DMG | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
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
