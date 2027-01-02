<div align="center">

<img src="resources/app_icon.png" alt="WhitePaste" width="72" height="72" />

# WhitePaste

通透液态玻璃风的跨平台剪贴板管理与快捷转换工具

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.2"><img src="https://img.shields.io/badge/release-v1.0.2-0A84FF?style=flat-square&labelColor=18181B" alt="Release v1.0.2" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-27272A?style=flat-square&labelColor=18181B" alt="Platform" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=18181B" alt="CI Status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-27272A?style=flat-square&labelColor=18181B" alt="MIT License" /></a>
</p>
<!-- AUTO:BADGES:END -->

[下载](#download) · [特性](#features) · [更新日志](CHANGELOG.md) · [English](docs/README.en.md)

<br />

<img src="docs/assets/preview.png" width="860" alt="WhitePaste 液态玻璃剪贴板工具" />

</div>

<a id="download"></a>

## 下载

<!-- AUTO:DOWNLOADS:START -->
| 平台 | 安装包 | 版本与要求 |
| :--- | :--- | :--- |
| **macOS** | [PKG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.2/WhitePaste-v1.0.2-macos.pkg) · [DMG](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.2/WhitePaste-v1.0.2-macos.dmg) | macOS 14+ · Apple Silicon |
| **Windows** | [Setup](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.2/WhitePaste-v1.0.2-win64-setup.exe) · [Portable](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.2/WhitePaste-v1.0.2-win64-portable.zip) | Windows 10/11 (x64) |

<sub>校验清单：[SHA256SUMS.txt](https://github.com/Baicaioo1/WhitePaste/releases/download/v1.0.2/SHA256SUMS.txt) · 全部版本：[GitHub Releases](https://github.com/Baicaioo1/WhitePaste/releases)</sub>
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
<summary><strong>最新更新 · v1.0.2（2026-12-27）</strong></summary>

- **macOS 原生 `.pkg` 缓存更新与双端校验加固**：`.pkg` 仅下载至应用专属缓存目录并校验 `xar!` 文件头与 `SHA256SUMS.txt`（失败封闭），支持系统原生安装器引导及双入口旧包清理提示。
- **SQLite 事务与性能加固**：列表查询批处理与预览截断、核心写操作事务化、无上限 JSON 导入导出及孤立文件清理；升级 `useShallow`、Grid 虚拟化渲染与有界图片缓存。
- **跨平台粘贴可靠性与测试保障**：优化 macOS 物理 `Cmd+V` 与 Windows 修饰键释放、中文输入法组合态保护；补齐前后端核心自动化用例与本地打包流水线。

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
