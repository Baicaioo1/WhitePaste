#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

RAW_TAG="${1:-v1.0.0}"
TAG="v${RAW_TAG#v}"
VERSION="${TAG#v}"
REPO="${GITHUB_REPO:-Baicaioo1/WhitePaste}"

echo "==> Building WhitePaste ${TAG} (macOS)..."
mkdir -p src-tauri/target
touch src-tauri/target/.metadata_never_index
npm ci
npm run typecheck
npm test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build -- --bundles app,dmg

DMG_SRC="$(find src-tauri/target/release/bundle/dmg -maxdepth 1 -name '*.dmg' | head -n 1)"
if [[ -z "${DMG_SRC}" ]]; then
  echo "ERROR: DMG output not found" >&2
  exit 1
fi

mkdir -p dist
DMG_OUT="dist/WhitePaste-v${VERSION}-macos.dmg"
cp -f "$DMG_SRC" "$DMG_OUT"
(cd dist && shasum -a 256 "$(basename "$DMG_OUT")" > SHA256SUMS.txt)

# Unregister and remove the intermediate bundle so Spotlight/LaunchServices never lists a duplicate app.
BUNDLE_APP="src-tauri/target/release/bundle/macos/WhitePaste.app"
LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [[ -d "$BUNDLE_APP" ]]; then
  "$LSREG" -u "$ROOT_DIR/$BUNDLE_APP" >/dev/null 2>&1 || true
  rm -rf "$BUNDLE_APP"
fi

echo "==> Uploading macOS artifacts to ${REPO} Release ${TAG}..."
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  gh release upload "$TAG" "$DMG_OUT" dist/SHA256SUMS.txt --repo "$REPO" --clobber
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
  gh release create "$TAG" "$DMG_OUT" dist/SHA256SUMS.txt \
    --repo "$REPO" \
    --title "WhitePaste ${TAG}" \
    --notes-file "$NOTES_TMP"
  rm -f "$NOTES_TMP"
fi

echo "==> Done: https://github.com/${REPO}/releases/tag/${TAG}"
