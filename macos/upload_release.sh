#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

REPO="${GITHUB_REPO:-Baicaioo1/WhitePaste}"
OUT_DIR="$ROOT_DIR/release-out"
EXTRA_ARGS=()
RAW_TAG=""
BUILD_ONLY=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --build-only) BUILD_ONLY=1; EXTRA_ARGS+=("$1") ;;
    --clean) EXTRA_ARGS+=("$1") ;;
    -*)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
    *) RAW_TAG="$1" ;;
  esac
  shift
done

bash "$ROOT_DIR/scripts/package_macos.sh" --out-dir "$OUT_DIR" ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"} ${RAW_TAG:+"$RAW_TAG"}

if [[ "$BUILD_ONLY" == "1" ]]; then
  exit 0
fi

VERSION="$(python3 -c 'import json; print(json.load(open("package.json"))["version"].strip())')"
TAG="v${VERSION}"
DMG_OUT="$OUT_DIR/WhitePaste-${TAG}-macos.dmg"
PKG_OUT="$OUT_DIR/WhitePaste-${TAG}-macos.pkg"

TMP_SUMS="$(mktemp -d)"
trap 'rm -rf "$TMP_SUMS"' EXIT
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  gh release download "$TAG" -p SHA256SUMS.txt --repo "$REPO" -D "$TMP_SUMS" >/dev/null 2>&1 || true
fi
cp -f "$OUT_DIR/SHA256SUMS.txt" "$TMP_SUMS/new.txt"
python3 - "$TMP_SUMS/SHA256SUMS.txt" "$TMP_SUMS/new.txt" "$OUT_DIR/SHA256SUMS.txt" << 'PYEOF'
import pathlib, sys
entries = {}
for p in sys.argv[1:3]:
    fp = pathlib.Path(p)
    if not fp.is_file():
        continue
    for raw in fp.read_text(encoding="utf-8", errors="ignore").splitlines():
        parts = raw.strip().split(None, 1)
        if len(parts) == 2 and len(parts[0]) == 64:
            name = parts[1].lstrip("*").strip()
            if name and name != "SHA256SUMS.txt":
                entries[name] = parts[0].lower()
pathlib.Path(sys.argv[3]).write_text(
    "\n".join(f"{entries[k]}  {k}" for k in sorted(entries)) + "\n",
    encoding="utf-8",
)
PYEOF

echo "==> Uploading macOS artifacts to ${REPO} Release ${TAG}..."
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  gh release upload "$TAG" "$DMG_OUT" "$PKG_OUT" "$OUT_DIR/SHA256SUMS.txt" --repo "$REPO" --clobber
else
  NOTES_TMP="$(mktemp)"
  python3 - "$VERSION" "$NOTES_TMP" << 'PYEOF'
import re, sys, pathlib
ver, out_path = sys.argv[1], sys.argv[2]
text = pathlib.Path("CHANGELOG.md").read_text(encoding="utf-8")
m = re.search(rf"^##\s+v?{re.escape(ver)}\b[^\n]*\n(.*?)(?=\n##\s+|\Z)", text, re.M | re.S)
section = m.group(1).strip() if m else f"- WhitePaste v{ver}"
pathlib.Path(out_path).write_text(
    f"<!-- WHITEPASTE_CHANGELOG_START -->\n{section}\n<!-- WHITEPASTE_CHANGELOG_END -->\n",
    encoding="utf-8",
)
PYEOF
  gh release create "$TAG" "$DMG_OUT" "$PKG_OUT" "$OUT_DIR/SHA256SUMS.txt" \
    --repo "$REPO" \
    --title "WhitePaste ${TAG}" \
    --notes-file "$NOTES_TMP"
  rm -f "$NOTES_TMP"
fi
