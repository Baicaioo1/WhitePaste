<div align="center">

<img src="resources/app_icon.png" alt="WhitePaste Logo" width="88" height="88" />

# WhitePaste

**融合 PasteNow 液态玻璃界面、PastePal 集合与快捷转换、Ditto 稳态内核的双端开源剪贴板工具**

**简体中文（当前）** | [English](docs/README.en.md)

<!-- AUTO:BADGES:START -->
<p>
  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v1.0.0"><img src="https://img.shields.io/badge/release-v1.0.0-38BDF8?style=flat-square&labelColor=0F172A" alt="Release v1.0.0" /></a>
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
### 最新更新 · `v1.0.0` （2026-12-24）

- **首个双端开源正式版（macOS 14+ & Windows 10/11）**：基于 **Tauri 2 + Rust + React 19 + Tailwind CSS v4** 构建，融合 **PasteNow 的 Apple Liquid Glass 界面**、**PastePal 的集合与转换工作流** 以及 **Ditto 的稳态内核与全键盘极速效率**。
- **PasteNow 液态玻璃界面与智能预览**：
  - macOS 原生 `NSGlassEffectView`（旧版系统自动回退 `NSVisualEffectView`）+ Windows Acrylic/Mica 毛玻璃底座，顶部 `1px` 镜面高光与暗边防融描边，支持跟随系统/深色/浅色主题。
  - 支持 **紧凑列表 / 卡片网格** 双视图以及 **悬浮弹窗 / 底部 Dock / 侧边抽屉** 三种停靠形态。
  - 自动识别文本、链接、代码、JSON、颜色、图片与文件：色块 HEX/RGB、缩略图与分辨率、域名标签、等宽代码块与相对时间，空格键一键 Quick Look 放大预览。
- **PastePal 补充功能**：
  - 自定义彩色 **集合（Collections）** 管理，置顶与集合内条目永久豁免自动清理。
  - 可折叠右侧详情侧栏：在线编辑保存（`Cmd/Ctrl+S`）、一键 Trim/单行/去空行/JSON 格式化与压缩/大小写转换。
  - 隐私保护：默认忽略 1Password / Bitwarden / KeePassXC / Keychain Access 等密码管理器，原生过滤 macOS `ConcealedType`/`TransientType` 与 Windows 隐私剪贴板格式。
- **Ditto 稳定性与全键盘效率**：
  - 独立 Rust 线程监听（Windows 原生 `AddClipboardFormatListener` / macOS `NSPasteboard.changeCount`）+ SQLite WAL & FTS5（`trigram` 中英文毫秒检索，短词自动回退 `LIKE`）+ SHA-256 去重顶置 + 图片 Blob 独立落盘与孤立回收。
  - 全键盘极速流：`↑↓←→` 导航、`Enter` 回焦粘贴、`Shift+Enter` 纯文本粘贴、`Cmd/Ctrl+1~9` 直贴、多选合并粘贴（换行/空格/逗号）、`Esc` 逐层退出。
  - 内置 `3px` 拖拽死区防抖、多屏工作区钳位与 `(0, 0)` 坐标保护、原子写入（`.wppart` + 退避重试）、macOS 辅助功能 TCC 升级指纹自愈与 GitHub Release 应用内更新中心。
- **原位单实例热更新（绝不出现两个软件）**：
  - macOS：自动定位当前 `.app`（若运行自只读 DMG 或 `AppTranslocation` 则覆盖 `/Applications/WhitePaste.app`），经 `SHA256SUMS.txt`、`CFBundleIdentifier` 与 `codesign` 校验后原子替换（可写目录直接 rename，系统目录弹单次管理员授权），并用 `lsregister -f` + PID 等待单实例 `open` 重启（绝不使用 `open -n`）。
  - Windows：便携版原位替换 `WhitePaste.exe`（保留 `portable.flag` 与 `./data/`），安装版通过隐藏脚本执行 NSIS 静默同路径覆盖（`/S /D=...`），全程无黑框、不残留重复软件与临时包。
- **升级后权限重置与分步引导向导**：
  - 修复 TCC 权限检查在未授权时覆盖旧指纹导致升级失效状态丢失的问题；原位更新前写入 `post_update_pending`，重启后若辅助功能未激活则自动弹出 `PermissionGuideModal`。
  - 提供清晰 3 步引导：一键 `tccutil reset Accessibility` 清除失效旧记录并重新打开系统设置（若系统拦截则内联给出点「-」移除说明）、1.5s 实时轮询检测授权状态、以及单实例安全「我已开启，立即重启」。
- **macOS 专属缓存 `.pkg` 更新、原生安装器与双入口清理**：
  - `.pkg` 下载严格限定于 `~/Library/Caches/com.baicai.whitepaste/Updates/`，不再写入或扫描 `~/Downloads`，避免触发 macOS 文件夹隐私弹窗。
  - 先写 `.part` 临时文件并校验文件大小、`xar!` 文件头与 SHA-256（远端提供时），原子重命名后写 `cache_meta.json`；重复下载同版本时通过完整校验即直接复用。
  - 校验通过后执行 `xattr -d com.apple.quarantine`、写入 `NSUserDefaults` 待完成升级标记，并直接调用系统原生 `/System/Library/CoreServices/Installer.app`（不再做应用内静默替换或提权自重启脚本）；「安装包已就绪」弹窗提供打开安装器、访达显示、删除安装包与退出当前应用四个操作。
  - 提供两个删除入口：就绪页立即删除，以及升级重启/手动检查“已是最新”时的顶部橙色提示卡片（支持「删除安装包」「在访达中显示」「暂保留」并记入 `UserDefaults` 忽略名单，下次升级新版本自动重置）。
<!-- AUTO:WHATS_NEW:END -->

---

<a id="download"></a>

## 下载与安装

<!-- AUTO:DOWNLOADS:START -->
| 平台 | 推荐版本 | 直接下载 |
| :--- | :--- | :--- |
| **macOS 14+ (Apple Silicon)** | DMG 安装包 | [Releases](https://github.com/Baicaioo1/WhitePaste/releases/latest) |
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

macOS 本地一键编译并上传 Release：`./macos/upload_release.sh v1.0.0`

## License

[MIT](LICENSE) © 2026 Baicaioo1
