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
    date_part = f" （{date}）" if date else ""
    badges = "\n".join([
        "<p>",
        f'  <a href="https://github.com/Baicaioo1/WhitePaste/releases/tag/v{ver}"><img src="https://img.shields.io/badge/release-v{ver}-38BDF8?style=flat-square&labelColor=0F172A" alt="Release v{ver}" /></a>',
        '  <img src="https://img.shields.io/badge/platform-macOS%2014%2B%20%7C%20Windows%2010%2F11-64748B?style=flat-square&labelColor=0F172A" alt="Platform" />',
        '  <img src="https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust%20%2B%20React%2019-0A84FF?style=flat-square&labelColor=0F172A" alt="Stack" />',
        '  <a href="https://github.com/Baicaioo1/WhitePaste/actions"><img src="https://img.shields.io/github/actions/workflow/status/Baicaioo1/WhitePaste/ci.yml?branch=main&style=flat-square&label=CI&labelColor=0F172A" alt="CI Status" /></a>',
        '  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-64748B?style=flat-square&labelColor=0F172A" alt="MIT License" /></a>',
        "</p>",
    ])
    whats_new = f"### 最新更新 · `v{ver}`{date_part}\n\n{notes}"
    out = replace_block(src, "BADGES", badges)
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
