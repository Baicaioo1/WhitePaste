# WhitePaste 更新日志

## v1.0.2 (2026-12-27)

- **失败封闭更新器与跨平台 Clippy CI 修复**：`download_or_prepare_pkg` 强制要求可信 `sha256_url`、HTTP 200 与 manifest 校验一致；修复 Windows 端 `cargo clippy --all-targets -- -D warnings` 全部 21 处跨平台lint。
- **SQLite 批量查询、事务与导出加固**：`list_clips` 截断预览字段并批量拉取集合关系，开启 `auto_vacuum = INCREMENTAL`；删除/集合绑定/导入全部纳入事务保护，`export_json` 取消上限，`import_json` 自动剔除悬空 blob；新增 `.wppart` 过期清理与 `tmutil` 一次性备份排除。
- **粘贴可靠性、窗口生命周期与前端性能**：macOS 改用 CoreGraphics 物理 `kVK_ANSI_V` + `Cmd` 掩码，Windows 粘贴前释放 `Shift`/`Alt`；支持 300ms 节流保存悬浮窗位置、`CloseRequested` 隐藏保护与中文输入法组合态 Guard；全组件切换 `useShallow` 选择器、Grid 虚拟化渲染、120 条有界 LRU `blobCache` 与 120ms 搜索防抖。
- **测试与打包流水线**：补齐前后端极端用例（Vitest 10/10、`cargo test` 27/27），新增 `scripts/package_macos.sh` 统一版本校验与 `release-out/` 产出。

## v1.0.1 (2026-12-25)

- **macOS 专属缓存 `.pkg` 更新、原生安装器与双入口清理**：
  - `.pkg` 下载严格限定于 `~/Library/Caches/com.baicai.whitepaste/Updates/`，不再写入或扫描 `~/Downloads`，避免触发 macOS 文件夹隐私弹窗。
  - 先写 `.part` 临时文件并校验文件大小、`xar!` 文件头与 SHA-256（远端提供时），原子重命名后写 `cache_meta.json`；重复下载同版本时通过完整校验即直接复用。
  - 校验通过后执行 `xattr -d com.apple.quarantine`、写入 `NSUserDefaults` 待完成升级标记，并直接调用系统原生 `/System/Library/CoreServices/Installer.app`（不再做应用内静默替换或提权自重启脚本）；「安装包已就绪」弹窗提供打开安装器、访达显示、删除安装包与退出当前应用四个操作。
  - 提供两个删除入口：就绪页立即删除，以及升级重启/手动检查“已是最新”时的顶部橙色提示卡片（支持「删除安装包」「在访达中显示」「暂保留」并记入 `NSUserDefaults` 忽略名单，下次升级新版本自动重置）。
- **macOS `.pkg` 非可重定位打包与双端发布流优化**：
  - 本地发布脚本与工作流新增非可重定位（`BundleIsRelocatable = False`）`/Applications` 目标 `WhitePaste-v1.0.1-macos.pkg` 构建、`xar!` 头校验与 `SHA256SUMS.txt` 合并，并自动注销删除中间 `.app` 避免本机残留双份应用。
  - 解耦 Windows Release CI 与 macOS 构建队列，双端产物自动合并写入同一份 `SHA256SUMS.txt`。

## v1.0.0 (2026-12-24)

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
