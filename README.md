<div align="center">

<img src="resources/app_icon.png" alt="WhitePaste" width="72" height="72" />

# WhitePaste

通透液态玻璃风的跨平台剪贴板管理与快捷转换工具

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.1"><img src="https://img.shields.io/badge/release-v1.0.1-0A84FF?style=flat-square&labelColor=18181B" alt="Release v1.0.1" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-27272A?style=flat-square&labelColor=18181B" alt="Platform" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=18181B" alt="CI Status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-27272A?style=flat-square&labelColor=18181B" alt="MIT License" /></a>
</p>
<!-- AUTO:BADGES:END -->

[下载](#download) · [特性](#features) · [更新日志](CHANGELOG.md) · [English](docs/README.en.md)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg" />
  <img src="docs/assets/hero-dark.svg" width="880" alt="WhitePaste 液态玻璃剪贴板工具" />
</picture>

</div>

<a id="download"></a>

## 下载

<!-- AUTO:DOWNLOADS:START -->
| 平台 | 安装包 | 版本与要求 |
| :--- | :--- | :--- |
| **macOS** | [PKG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-macos.pkg) · [DMG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-macos.dmg) | macOS 14+ · Apple Silicon |
| **Windows** | [Setup](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-win64-setup.exe) · [Portable](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/WhitePaste-v1.0.1-win64-portable.zip) | Windows 10/11 (x64) |

<sub>校验清单：[SHA256SUMS.txt](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.1/SHA256SUMS.txt) · 全部版本：[GitHub Releases](https://github.com/Baicaioo1/WhitePaste/releases)</sub>
<!-- AUTO:DOWNLOADS:END -->

<a id="features"></a>

## 特性

- **液态玻璃界面与多形态停靠** — macOS 原生玻璃材质与 Windows Acrylic/Mica，支持列表/卡片双视图及悬浮、底部 Dock、侧边栏三种形态。
- **毫秒级中英文检索** — 独立 Rust 线程监听，SQLite WAL + FTS5 全文检索、SHA-256 去重与图片独立落盘回收。
- **集合整理与文本转换** — 自定义彩色集合（豁免自动清理）、可折叠详情侧栏直接编辑，以及 8 种一键文本 / JSON 转换。
- **全键盘极速流** — 方向键导航、回车自动回焦粘贴、`⌘/Ctrl + 1–9` 直贴、空格预览与多选合并粘贴。
- **默认重视隐私** — 自动忽略常见密码管理器与系统隐私剪贴板类型，数据仅保存在本机并排除系统备份。
- **应用内更新** — macOS 专属缓存校验 `.pkg` 并拉起原生安装器，Windows 校验后自动升级重启。

<!-- AUTO:WHATS_NEW:START -->
<details>
<summary><strong>最新更新 · v1.0.1（2026-12-25）</strong></summary>

- **macOS 专属缓存 `.pkg` 更新、原生安装器与双入口清理**：
  - `.pkg` 下载严格限定于 `~/Library/Caches/com.baicai.whitepaste/Updates/`，不再写入或扫描 `~/Downloads`，避免触发 macOS 文件夹隐私弹窗。
  - 先写 `.part` 临时文件并校验文件大小、`xar!` 文件头与 SHA-256（远端提供时），原子重命名后写 `cache_meta.json`；重复下载同版本时通过完整校验即直接复用。
  - 校验通过后执行 `xattr -d com.apple.quarantine`、写入 `NSUserDefaults` 待完成升级标记，并直接调用系统原生 `/System/Library/CoreServices/Installer.app`（不再做应用内静默替换或提权自重启脚本）；「安装包已就绪」弹窗提供打开安装器、访达显示、删除安装包与退出当前应用四个操作。
  - 提供两个删除入口：就绪页立即删除，以及升级重启/手动检查“已是最新”时的顶部橙色提示卡片（支持「删除安装包」「在访达中显示」「暂保留」并记入 `NSUserDefaults` 忽略名单，下次升级新版本自动重置）。
- **macOS `.pkg` 非可重定位打包与双端发布流优化**：
  - 本地发布脚本与工作流新增非可重定位（`BundleIsRelocatable = False`）`/Applications` 目标 `WhitePaste-v1.0.1-macos.pkg` 构建、`xar!` 头校验与 `SHA256SUMS.txt` 合并，并自动注销删除中间 `.app` 避免本机残留双份应用。
  - 解耦 Windows Release CI 与 macOS 构建队列，双端产物自动合并写入同一份 `SHA256SUMS.txt`。

完整记录见 [CHANGELOG.md](CHANGELOG.md)。
</details>
<!-- AUTO:WHATS_NEW:END -->

<details>
<summary><strong>快捷键</strong></summary>

| 操作 | macOS | Windows |
| :--- | :---: | :---: |
| 全局呼出 / 隐藏 | `⌘ ⇧ V` | `Ctrl + Shift + V` |
| 回焦粘贴 / 纯文本粘贴 | `↵` / `⇧ ↵` | `Enter` / `Shift + Enter` |
| 前 9 条快捷直贴 | `⌘ 1..9` | `Ctrl + 1..9` |
| 仅复制 / 预览 / 置顶 | `⌘ C` / `Space` / `⌘ P` | `Ctrl + C` / `Space` / `Ctrl + P` |
| 多选并合并粘贴 | `⌘ Click` | `Ctrl + Click` |
| 搜索 / 详情 / 删除 | `⌘ F` / `⌘ I` / `⌘ ⌫` | `Ctrl + F` / `Ctrl + I` / `Ctrl + Backspace` |
| 偏好设置 / 逐层退出 | `⌘ ,` / `Esc` | `Ctrl + ,` / `Esc` |

</details>

<details>
<summary><strong>首次运行提示</strong></summary>

- **macOS**：开源版未作 Apple 公证，首次打开若拦截请右键选择「打开」，或执行 `xattr -cr "/Applications/WhitePaste.app"`。自动粘贴需在系统设置中开启 **辅助功能** 权限。
- **Windows**：SmartScreen 提示时点击「更多信息 → 仍要运行」；在可执行文件旁放置 `portable.flag` 即可切换便携模式（数据存入 `./data/`）。

</details>

<details>
<summary><strong>架构与源码构建</strong></summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/architecture-light.svg" />
    <img src="docs/assets/architecture-dark.svg" width="840" alt="WhitePaste 架构图" />
  </picture>
</p>

```bash
npm install
npm run typecheck && npm test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
# macOS 本地上传 Release
./macos/upload_release.sh v1.0.1
```

<sub>本机数据目录：macOS `~/Library/Application Support/WhitePaste/` · Windows `%APPDATA%\WhitePaste\`（或便携模式 `./data/`）。</sub>

</details>

<br />

<div align="center">

<sub>[WhitePin](https://github.com/Baicaioo1/WhitePin) · [WhiteSee](https://github.com/Baicaioo1/WhiteSee) · [WhiteDesk](https://github.com/Baicaioo1/WhiteDesk) · [WhitePaste](https://github.com/Baicaioo1/WhitePaste)</sub><br />
<sub>MIT License © 2026 Baicaioo1</sub>

</div>
