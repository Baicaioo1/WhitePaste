# WhitePaste Design Specification

Date: 2026-12-24
Repository: `https://github.com/Baicaioo1/WhitePaste`
License: MIT (`Baicaioo1`)

## 1. Product Positioning

**WhitePaste** is a cross-platform (macOS 14+ & Windows 10/11) open-source clipboard manager built with **Tauri 2**, combining:

- **PasteNow UI (Apple Liquid Glass)**: translucent layered glass surfaces, compact list / card grid views, smart type categories (`all`, `pinned`, `text`, `link`, `image`, `file`, `color`, `code`), rich type-aware previews (color swatch + HEX/RGB, image thumbnail + resolution, link domain pill, monospace code block, file paths + total size, source app + relative timestamp), Space Quick Look preview, automatic light/dark appearance.
- **PastePal Workflows**: user-defined Collections (color/icon/CRUD, exempt from retention pruning), collapsible Inspector & Transform drawer (inline edit & save, plain text, JSON format/minify, collapse blank lines, single line, case transforms, trim), privacy rules (password-manager ignore list + OS concealed/transient pasteboard markers), and dock modes (`floating`, `bottom_dock`, `side_drawer`).
- **Ditto Reliability & Speed**: dedicated Rust clipboard watcher thread (`AddClipboardFormatListener` on Windows, `NSPasteboard.changeCount` on macOS), SQLite WAL + FTS5 (`trigram` with graceful `unicode61` + `LIKE` fallback for CJK substring search), SHA-256 deduplication & bump-to-top, externalized image Blob + thumbnail storage with orphan GC, full keyboard workflow (`↑↓←→`, `Enter`, `Shift+Enter`, `Cmd/Ctrl+1..9`, multi-select merge paste, `Esc`), and idempotent JSON/ZIP backup export/import.

## 2. White Family Engineering Guardrails (Lessons Learned)

1. **Window Geometry & Drag Debounce** (WhitePin v1.2.1, WhiteDesk v1.2.4):
   - Persist coordinates as `Option<i32>` so `(0, 0)` is never treated as unset.
   - Clamp restored positions to visible monitor work areas across display reconnects/disconnects.
   - Skip writing `settings.json` when geometry has not changed.
   - Custom frameless title bar requires a `3px` drag deadzone, primary button press guard, and blur/hide cleanup.
2. **Persistence & Atomic Writes** (WhitePin v1.2.0, WhiteDesk v1.2.3):
   - macOS stores all data & settings in `~/Library/Application Support/WhitePaste/` (never inside `.app`).
   - Windows checks for `portable.flag` beside the executable (`./data/`); otherwise uses `%APPDATA%\WhitePaste\`.
   - All file writes use `<path>.wppart` -> `sync_all()` -> atomic `rename` with retry backoff (5×, 20–160ms) for transient Windows AV locks.
3. **Lock Safety & Async I/O** (WhiteDesk v1.2.5):
   - Never re-enter a held `Mutex` or emit Tauri events / invoke platform callbacks while holding locks.
   - Image decoding, thumbnail scaling, and file stat run on a bounded background worker channel outside the clipboard listener callback.
4. **macOS Accessibility TCC & Upgrade Recovery** (WhiteDesk v1.2.0, WhitePin v1.1.0):
   - Detect `AXIsProcessTrusted()`, offer 1-click prompt (`AXIsProcessTrustedWithOptions`) and deep link to Privacy & Security -> Accessibility.
   - Record current executable SHA-256 in SQLite `meta`; when executable fingerprint changes after upgrade while untrusted, surface `stale_after_upgrade` with 1-click `tccutil reset Accessibility com.baicai.whitepaste` + relaunch recovery.
   - Without Accessibility permission, degrade gracefully to copy-only + toast guidance (never panic).
5. **Windows Silent Subprocesses & Encoding** (Agy-Borad v2.1.1, WhitePin v1.2.0):
   - Every Windows child process sets `CREATE_NO_WINDOW` (`0x08000000`).
   - All Chinese installer scripts must include UTF-8 BOM.
6. **Unified Icon & Glass Visual Identity** (WhiteDesk v1.2.1, WhitePin v1.2.1, Agy-Borad v2.0.0):
   - App icon uses `8.30%` outer margin (`~83.4%` visible tile, `22.37%` corner radius), `#0C94FF -> #5E52EE` diagonal gradient with top specular rim, translucent frosted back history card, and crisp pure-white minimalist clipboard glyph.
   - Companion monochrome template tray icon for macOS menu bar.
   - Apple Liquid Glass styling uses layered translucent surfaces, `1px` top specular highlight, subtle dark outer rim to preserve contrast against bright desktops, subtle SVG noise grain, `tabular-nums`, and restrained `150–220ms` Operate transitions respecting `prefers-reduced-motion`.
7. **In-App Update Center & Open-Source Sync** (WhitePin v1.2.0, WhiteDesk v1.2.2):
   - Check GitHub Releases API (`Baicaioo1/WhitePaste`) with HTML fallback parsing `<!-- WHITEPASTE_CHANGELOG_START -->` when rate-limited.
   - Stream downloads with progress events and `SHA256SUMS.txt` verification.
   - Keep `auto_check_updates` and `suppress_update_prompt` synchronized in real time between Settings and Update modal.

## 3. Architecture

### 3.1 Storage Schema (SQLite WAL + FTS5)

- `clips`: `id`, `kind`, `content_hash` (UNIQUE), `text_content`, `html_content`, `rtf_content`, `blob_path`, `thumb_path`, `image_width`, `image_height`, `file_paths_json`, `file_total_bytes`, `color_hex`, `color_rgb`, `source_app`, `source_bundle_id`, `is_pinned`, `copy_count`, `char_count`, `created_at`, `updated_at`, `byte_size`.
- `clips_fts`: `fts5(text_content, source_app, file_paths_json, content='clips', content_rowid='id', tokenize='trigram')` with `AFTER INSERT / UPDATE / DELETE` triggers (graceful fallback to `unicode61` + `LIKE` if `trigram` is unavailable).
- `collections`: `id`, `name`, `color`, `icon`, `sort_order`, `created_at`.
- `clip_collections`: `(clip_id, collection_id)` primary key with `ON DELETE CASCADE`.
- `meta`: `(key, value)` storing `schema_version` and `exe_sha256`.

### 3.2 Native Glass & Platform Layer (`src-tauri/src/platform/`)

- **macOS**: tries `tauri-plugin-liquid-glass` (`NSGlassEffectView` on macOS 26+ with `NSVisualEffectView` fallback) or `window-vibrancy` fallback, configures `NSWindowCollectionBehavior` (`CanJoinAllSpaces | FullScreenAuxiliary`), records/restores frontmost app via `NSWorkspace`, simulates `Meta+V` via `enigo` after focus yield, and handles Accessibility TCC detection & reset.
- **Windows**: applies `window-vibrancy` Acrylic (with Mica/translucent fallback), captures/restores `GetForegroundWindow()` HWND, simulates `Control+V` via `enigo`, detects privacy clipboard formats (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`).

### 3.3 IPC Contract (Tauri Commands)

Clips: `list_clips`, `get_clip_detail`, `get_blob_preview`, `paste_clip`, `merge_paste_clips`, `update_clip_text`, `toggle_pin_clip`, `delete_clips`, `clear_history`.
Collections: `list_collections`, `create_collection`, `update_collection`, `delete_collection`, `set_clip_collections`.
Settings/Data: `get_settings`, `save_settings`, `set_monitoring_paused`, `get_storage_stats`, `export_backup`, `import_backup`.
Window: `set_dock_mode`, `save_window_geometry`, `hide_main_window`.
Permissions: `get_permission_status`, `request_accessibility`, `open_accessibility_settings`, `reset_accessibility_tcc`.
Updates/Info: `check_for_updates`, `download_update`, `open_downloaded_update`, `get_app_info`.
Events: `clipboard:updated`, `updater:progress`, `app:open-settings`, `app:open-update`, `app:monitoring-changed`.

## 4. Verification Plan

- Rust unit tests (`cargo test`): SQLite CRUD, FTS5 CJK/ASCII search, SHA-256 dedup bump, retention pruning exemptions (pinned + collections), Blob atomic writes + orphan GC, content classifier, privacy rules, `(0,0)` geometry & monitor clamping, version comparison & GitHub release HTML fallback parsing.
- Frontend checks (`npx tsc --noEmit`, `npx vitest run`, `npm run build`): transforms, store filtering & merge ordering, keyboard shortcuts mapping, clean production bundle.
- Visual check: Dark & Light mode renders with browser mock bridge.
- Packaging check: macOS `.app` / `.dmg` build via `npx tauri build`, dual-platform GitHub Actions workflows for Windows (`Setup.exe` + portable `.zip`) and macOS (`.dmg`).
