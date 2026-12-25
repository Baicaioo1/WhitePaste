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
PKG_OUT="dist/WhitePaste-v${VERSION}-macos.pkg"
cp -f "$DMG_SRC" "$DMG_OUT"

BUNDLE_APP="src-tauri/target/release/bundle/macos/WhitePaste.app"
if [[ ! -d "$BUNDLE_APP" ]]; then
  echo "ERROR: Expected app bundle missing at $BUNDLE_APP" >&2
  exit 1
fi

# Build non-relocatable macOS .pkg targeting /Applications so Installer.app always overwrites in place.
PKG_STAGE="$(mktemp -d)"
PKG_ROOT="$PKG_STAGE/root"
PKG_PLIST="$PKG_STAGE/component.plist"
mkdir -p "$PKG_ROOT"
/usr/bin/ditto "$BUNDLE_APP" "$PKG_ROOT/WhitePaste.app"
/usr/bin/xattr -cr "$PKG_ROOT/WhitePaste.app"
pkgbuild --analyze --root "$PKG_ROOT" "$PKG_PLIST"
python3 - "$PKG_PLIST" << 'PYEOF'
import plistlib, sys
p = sys.argv[1]
with open(p, "rb") as f:
    data = plistlib.load(f)
for item in data:
    if isinstance(item, dict):
        item["BundleIsRelocatable"] = False
with open(p, "wb") as f:
    plistlib.dump(data, f)
PYEOF
pkgbuild \
  --root "$PKG_ROOT" \
  --component-plist "$PKG_PLIST" \
  --identifier com.baicai.whitepaste \
  --version "${VERSION}" \
  --install-location /Applications \
  "$PKG_OUT"
rm -rf "$PKG_STAGE"

# Verify xar! magic header on generated .pkg
python3 - "$PKG_OUT" << 'PYEOF'
import sys
with open(sys.argv[1], "rb") as f:
    magic = f.read(4)
assert magic == b"xar!", f"Invalid pkg header: {magic!r}"
print("Verified xar! header:", sys.argv[1])
PYEOF

TMP_SUMS="$(mktemp -d)"
trap 'rm -rf "$TMP_SUMS"' EXIT
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  gh release download "$TAG" -p SHA256SUMS.txt --repo "$REPO" -D "$TMP_SUMS" >/dev/null 2>&1 || true
fi
(cd dist && shasum -a 256 "$(basename "$DMG_OUT")" "$(basename "$PKG_OUT")" > "$TMP_SUMS/new.txt")
python3 - "$TMP_SUMS/SHA256SUMS.txt" "$TMP_SUMS/new.txt" "dist/SHA256SUMS.txt" << 'PYEOF'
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
rm -rf "$TMP_SUMS"
trap - EXIT
cat dist/SHA256SUMS.txt

# Unregister and remove the intermediate bundle so Spotlight/LaunchServices never lists a duplicate app.
LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
if [[ -d "$BUNDLE_APP" ]]; then
  "$LSREG" -u "$ROOT_DIR/$BUNDLE_APP" >/dev/null 2>&1 || true
  rm -rf "$BUNDLE_APP"
fi

echo "==> Uploading macOS artifacts to ${REPO} Release ${TAG}..."
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  gh release upload "$TAG" "$DMG_OUT" "$PKG_OUT" dist/SHA256SUMS.txt --repo "$REPO" --clobber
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
  gh release create "$TAG" "$DMG_OUT" "$PKG_OUT" dist/SHA256SUMS.txt \
    --repo "$REPO" \
    --title "WhitePaste ${TAG}" \
    --notes-file "$NOTES_TMP"
  rm -f "$NOTES_TMP"
fi

echo "==> Done: https://github.com/${REPO}/releases/tag/${TAG}"
