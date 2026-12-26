#!/usr/bin/env python3
"""Sync README.md badges & latest changelog section from CHANGELOG.md."""

from __future__ import annotations

import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CHANGELOG = ROOT / "CHANGELOG.md"
README_ZH = ROOT / "README.md"


def latest_changelog() -> tuple[str, str, str]:
    text = CHANGELOG.read_text(encoding="utf-8")
    m = re.search(r"^##\s+v?(\d+\.\d+\.\d+)\s*(?:\(([^)]+)\))?\s*\n(.*?)(?=\n##\s+|\Z)", text, re.M | re.S)
    if not m:
        raise RuntimeError("Could not parse latest version from CHANGELOG.md")
    return m.group(1), (m.group(2) or "").strip(), m.group(3).strip()


def replace_block(src: str, name: str, content: str) -> str:
    start = f"<!-- AUTO:{name}:START -->"
    end = f"<!-- AUTO:{name}:END -->"
    pattern = re.compile(re.escape(start) + r".*?" + re.escape(end), re.S)
    if not pattern.search(src):
        return src
    return pattern.sub(f"{start}\n{content}\n{end}", src)


def build_zh_readme(src: str, ver: str, date: str, notes: str) -> str:
    date_part = f"（{date}）" if date else ""
    base = f"https://github.com/Baicaioo1/WhitePaste/releases/download/v{ver}"
    badges = "\n".join([
        "<p>",
        f'  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v{ver}"><img src="https://img.shields.io/badge/release-v{ver}-0A84FF?style=flat-square&labelColor=18181B" alt="Release v{ver}" /></a>',
        '  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-27272A?style=flat-square&labelColor=18181B" alt="Platform" />',
        '  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=18181B" alt="CI Status" /></a>',
        '  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-27272A?style=flat-square&labelColor=18181B" alt="MIT License" /></a>',
        "</p>",
    ])
    downloads = "\n".join([
        "| 平台 | 安装包 | 版本与要求 |",
        "| :--- | :--- | :--- |",
        f"| **macOS** | [PKG]({base}/WhitePaste-v{ver}-macos.pkg) · [DMG]({base}/WhitePaste-v{ver}-macos.dmg) | macOS 14+ · Apple Silicon |",
        f"| **Windows** | [Setup]({base}/WhitePaste-v{ver}-win64-setup.exe) · [Portable]({base}/WhitePaste-v{ver}-win64-portable.zip) | Windows 10/11 (x64) |",
        "",
        f"<sub>校验清单：[SHA256SUMS.txt]({base}/SHA256SUMS.txt) · 全部版本：[GitHub Releases](https://github.com/Baicaioo1/WhitePaste/releases)</sub>",
    ])
    whats_new = "\n".join([
        "<details>",
        f"<summary><strong>最新更新 · v{ver}{date_part}</strong></summary>",
        "",
        notes,
        "",
        "完整记录见 [CHANGELOG.md](CHANGELOG.md)。",
        "</details>",
    ])
    out = replace_block(src, "BADGES", badges)
    out = replace_block(out, "DOWNLOADS", downloads)
    out = replace_block(out, "WHATS_NEW", whats_new)
    return out


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()

    ver, date, notes = latest_changelog()
    current = README_ZH.read_text(encoding="utf-8")
    updated = build_zh_readme(current, ver, date, notes)

    if args.check:
        if current != updated:
            print("README.md is out of sync with CHANGELOG.md", file=sys.stderr)
            return 1
        print(f"README.md synced at v{ver}")
        return 0

    README_ZH.write_text(updated, encoding="utf-8")
    print(f"Updated README.md for v{ver}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
