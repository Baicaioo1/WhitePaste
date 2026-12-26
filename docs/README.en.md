<div align="center">

<img src="../resources/app_icon.png" alt="WhitePaste" width="72" height="72" />

# WhitePaste

Liquid-glass cross-platform clipboard manager and quick text transformer

<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.1"><img src="https://img.shields.io/badge/release-v1.0.1-0A84FF?style=flat-square&labelColor=18181B" alt="Release v1.0.1" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-27272A?style=flat-square&labelColor=18181B" alt="Platform" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=18181B" alt="CI Status" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-MIT-27272A?style=flat-square&labelColor=18181B" alt="MIT License" /></a>
</p>

[Download](#download) · [Features](#features) · [Changelog](../CHANGELOG.md) · [简体中文](../README.md)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="assets/hero-light.svg" />
  <img src="assets/hero-dark.svg" width="880" alt="WhitePaste liquid-glass clipboard manager" />
</picture>

</div>

<a id="download"></a>

## Download

| Platform | Packages | Requirements |
| :--- | :--- | :--- |
| **macOS** | [PKG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-macos.pkg) · [DMG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-macos.dmg) | macOS 14+ · Apple Silicon |
| **Windows** | [Setup](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-win64-setup.exe) · [Portable](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-win64-portable.zip) | Windows 10/11 (x64) |

<sub>Checksums: [SHA256SUMS.txt](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/SHA256SUMS.txt) · All versions: [GitHub Releases](https://github.com/Baicaioo1/WhitePaste/releases)</sub>

<a id="features"></a>

## Features

- **Liquid glass & flexible layouts** — Native macOS vibrancy and Windows Acrylic/Mica with list/grid views and floating, Dock, or drawer placement.
- **Fast local search** — Dedicated Rust listener backed by SQLite WAL + FTS5 search, SHA-256 deduplication, and separated image blob storage.
- **Collections & quick transforms** — Color-coded collections exempt from auto-cleanup, inline editing sidebar, and 8 one-click text/JSON transforms.
- **Keyboard-first workflow** — Arrow navigation, Enter-to-paste, `⌘/Ctrl + 1–9` direct paste, Quick Look preview, and multi-select merge paste.
- **Privacy by default** — Ignores password managers and concealed clipboard formats; local-only storage excluded from macOS backups.
- **In-app updates** — App-cache verified `.pkg` handoff to macOS Installer and checksum-verified Windows upgrades.

<details>
<summary><strong>What's New · v1.0.1 (2026-12-25)</strong></summary>

- Downloads macOS `.pkg` updates strictly into `~/Library/Caches/com.baicai.whitepaste/Updates/` with size, `xar!`, and SHA-256 checks before opening native `Installer.app`.
- Adds one-click `.pkg` deletion in the ready modal plus a dismissible post-upgrade / up-to-date cleanup card.
- Builds non-relocatable `/Applications`-targeted `.pkg` packages and decouples Windows CI from macOS queues while merging `SHA256SUMS.txt`.

Full history in [CHANGELOG.md](../CHANGELOG.md).
</details>

<details>
<summary><strong>Shortcuts</strong></summary>

| Action | macOS | Windows |
| :--- | :---: | :---: |
| Toggle window | `⌘ ⇧ V` | `Ctrl + Shift + V` |
| Paste / plain-text paste | `↵` / `⇧ ↵` | `Enter` / `Shift + Enter` |
| Direct paste items 1–9 | `⌘ 1..9` | `Ctrl + 1..9` |
| Copy / preview / pin | `⌘ C` / `Space` / `⌘ P` | `Ctrl + C` / `Space` / `Ctrl + P` |
| Multi-select merge paste | `⌘ Click` | `Ctrl + Click` |
| Search / details / delete | `⌘ F` / `⌘ I` / `⌘ ⌫` | `Ctrl + F` / `Ctrl + I` / `Ctrl + Backspace` |
| Preferences / dismiss | `⌘ ,` / `Esc` | `Ctrl + ,` / `Esc` |

</details>

<details>
<summary><strong>First Launch Notes</strong></summary>

- **macOS**: Ad-hoc signed open-source build. Right-click → Open or run `xattr -cr "/Applications/WhitePaste.app"` if Gatekeeper blocks launch. Grant **Accessibility** for auto-paste.
- **Windows**: Click **More info → Run anyway** on SmartScreen. Create `portable.flag` beside the executable for portable mode (`./data/`).

</details>

<details>
<summary><strong>Architecture &amp; Build</strong></summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/architecture-light.svg" />
    <img src="assets/architecture-dark.svg" width="840" alt="WhitePaste architecture" />
  </picture>
</p>

```bash
npm install
npm run typecheck && npm test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
# Upload macOS release locally
./macos/upload_release.sh v1.0.1
```

<sub>Data directories: macOS `~/Library/Application Support/WhitePaste/` · Windows `%APPDATA%\WhitePaste\` (or `./data/` in portable mode).</sub>

</details>

<br />

<div align="center">

<sub>[WhitePin](https://github.com/Baicaioo1/WhitePin) · [WhiteSee](https://github.com/Baicaioo1/WhiteSee) · [WhiteDesk](https://github.com/Baicaioo1/WhiteDesk) · [WhitePaste](https://github.com/Baicaioo1/WhitePaste)</sub><br />
<sub>MIT License © 2026 Baicaioo1</sub>

</div>
