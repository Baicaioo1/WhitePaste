<div align="center">

<img src="resources/app_icon.png" alt="WhitePaste Logo" width="88" height="88" />

# WhitePaste

**融合 PasteNow 液态玻璃界面、PastePal 集合与快捷转换、Ditto 稳态内核的双端开源剪贴板工具**

**简体中文（当前）** | [English](docs/README.en.md)

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.1"><img src="https://img.shields.io/badge/release-v1.0.1-38BDF8?style=flat-square&labelColor=0F172A" alt="Release v1.0.1" /></a>
  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-64748B?style=flat-square&labelColor=0F172A" alt="Platform" />
  <img src="https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20React%2019-0A84FF?style=flat-square&labelColor=0F172A" alt="Stack" />
  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=0F172A" alt="CI Status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-64748B?style=flat-square&labelColor=0F172A" alt="MIT License" /></a>
</p>
<!-- AUTO:BADGES:END -->

[下载安装](#download) · [核心亮点](#features) · [快捷键](#shortcuts) · [架构设计](#architecture) · [更新日志](CHANGELOG.md)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.svg" />
  <img src="docs/assets/hero-dark.svg" width="100%" alt="WhitePaste 跨平台 Apple Liquid Glass 剪贴板工具" />
</picture>

</div>

---

<!-- AUTO:WHATS_NEW:START -->
### 最新更新 · `v1.0.1` （2026-12-25）

- **macOS 专属缓存 `.pkg` 更新、原生安装器与双入口清理**：
  - `.pkg` 下载严格限定于 `~/Library/Caches/com.baicai.whitepaste/Updates/`，不再写入或扫描 `~/Downloads`，避免触发 macOS 文件夹隐私弹窗。
  - 先写 `.part` 临时文件并校验文件大小、`xar!` 文件头与 SHA-256（远端提供时），原子重命名后写 `cache_meta.json`；重复下载同版本时通过完整校验即直接复用。
  - 校验通过后执行 `xattr -d com.apple.quarantine`、写入 `NSUserDefaults` 待完成升级标记，并直接调用系统原生 `/System/Library/CoreServices/Installer.app`（不再做应用内静默替换或提权自重启脚本）；「安装包已就绪」弹窗提供打开安装器、访达显示、删除安装包与退出当前应用四个操作。
  - 提供两个删除入口：就绪页立即删除，以及升级重启/手动检查“已是最新”时的顶部橙色提示卡片（支持「删除安装包」「在访达中显示」「暂保留」并记入 `NSUserDefaults` 忽略名单，下次升级新版本自动重置）。
- **macOS `.pkg` 非可重定位打包与双端发布流优化**：
  - 本地发布脚本与工作流新增非可重定位（`BundleIsRelocatable = False`）`/Applications` 目标 `WhitePaste-v1.0.1-macos.pkg` 构建、`xar!` 头校验与 `SHA256SUMS.txt` 合并，并自动注销删除中间 `.app` 避免本机残留双份应用。
  - 解耦 Windows Release CI 与 macOS 构建队列，双端产物自动合并写入同一份 `SHA256SUMS.txt`。
<!-- AUTO:WHATS_NEW:END -->

---

<a id="download"></a>

## 下载与安装

<!-- AUTO:DOWNLOADS:START -->
| 平台 | 推荐版本 | 直接下载 |
| :--- | :--- | :--- |
| **macOS 14+ (Apple Silicon)** | PKG 安装包（推荐升级）/ DMG 安装包 | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
| **Windows 10/11 (x64)** | NSIS 安装向导 / 便携 ZIP | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
<!-- AUTO:DOWNLOADS:END -->

> [!NOTE]
> **首次启动提示（开源无商业签名）**
> - **macOS**：若 Gatekeeper 提示无法验证开发者，按住 `Control` 右键 `WhitePaste.app` 选择 **打开**，或在终端执行 `xattr -cr "/Applications/WhitePaste.app"`。
> - **Windows**：若 SmartScreen 提示保护电脑，点击 **更多信息 → 仍要运行**。

---

<a id="features"></a>

## 三家融合核心亮点

| 维度 | 借鉴来源 | WhitePaste 实现 |
| :--- | :--- | :--- |
| **Apple Liquid Glass 界面** | PasteNow | macOS `NSGlassEffectView` / `NSVisualEffectView`、Windows Acrylic/Mica、双色自适应、列表/卡片双视图、悬浮/底部 Dock/侧栏三形态 |
| **整理、编辑与隐私** | PastePal | 彩色自定义集合（豁免自动清理）、可折叠详情侧栏直接编辑、8 种一键文本/JSON 转换、密码管理器忽略 + 系统隐私剪贴板类型过滤 |
| **稳定与极速键盘流** | Ditto | 独立 Rust 线程监听、SQLite WAL + FTS5（`trigram` 中英文搜索）、SHA-256 去重顶置、Blob 分离回收、`⌘1–9` 直贴与多选合并粘贴 |
| **工程稳态与家族对齐** | WhiteDesk / WhitePin | `3px` 拖拽死区、`(0, 0)` 坐标保护与多屏钳位、`.wppart` 原子写入、macOS 升级后 TCC 权限自愈、应用内更新中心（含 API 限流 HTML 回退） |

---

<a id="shortcuts"></a>

## 快捷键一览

| 操作 | macOS | Windows |
| :--- | :---: | :---: |
| 全局呼出 / 隐藏面板 | `⌘ + ⇧ + V` | `Ctrl + Shift + V` |
| 上下 / 左右选择条目 | `↑ ↓ ← →` | `↑ ↓ ← →` |
| 回焦自动粘贴 / 纯文本粘贴 | `↵` / `⇧ + ↵` | `Enter` / `Shift + Enter` |
| 前 9 条快捷直贴 | `⌘ + 1..9` | `Ctrl + 1..9` |
| 仅复制 / 空格放大预览 | `⌘ + C` / `Space` | `Ctrl + C` / `Space` |
| 置顶 / 取消置顶 | `⌘ + P` | `Ctrl + P` |
| 多选并合并粘贴 | `⌘ + Click` | `Ctrl + Click` |
| 聚焦搜索 / 切换详情 / 删除 | `⌘ + F` / `⌘ + I` / `⌘ + ⌫` | `Ctrl + F` / `Ctrl + I` / `Ctrl + Backspace` |
| 偏好设置 / 逐层退出 | `⌘ + ,` / `Esc` | `Ctrl + ,` / `Esc` |

---

<a id="architecture"></a>

## 双端架构

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/architecture-light.svg" />
    <img src="docs/assets/architecture-dark.svg" width="100%" alt="WhitePaste Tauri 2 双端架构图" />
  </picture>
</p>

- **数据目录**：
  - macOS：`~/Library/Application Support/WhitePaste/`（热更新或重装 `.app` 绝不丢数据）
  - Windows 安装版：`%APPDATA%\WhitePaste\`；便携版（在可执行文件旁放置 `portable.flag`）：`./data/`

---

## 本地开发与构建

```bash
# 安装前端依赖
npm install

# 前端类型检查与单元测试
npm run typecheck && npm test

# Rust 单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 启动桌面开发环境
npm run tauri dev

# 构建安装包
npm run tauri build
```

macOS 本地一键编译并上传 Release：`./macos/upload_release.sh v1.0.1`

## License

[MIT](LICENSE) © 2026 Baicaioo1
