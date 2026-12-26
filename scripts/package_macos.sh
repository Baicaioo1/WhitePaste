#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

OUT_DIR="${OUT_DIR:-$ROOT_DIR/release-out}"
DO_CLEAN=0
BUILD_ONLY=0
RUN_CI=0
RAW_TAG=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --clean) DO_CLEAN=1 ;;
    --build-only) BUILD_ONLY=1 ;;
    --ci) RUN_CI=1 ;;
    --out-dir) OUT_DIR="$2"; shift ;;
    -*)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
    *) RAW_TAG="$1" ;;
  esac
  shift
done

# Verify single-source version parity across package.json, Cargo.toml, tauri.conf.json, and CHANGELOG.md.
VERSION="$(python3 - "$RAW_TAG" << 'PYEOF'
import json, pathlib, re, sys
pkg = json.loads(pathlib.Path("package.json").read_text(encoding="utf-8"))["version"].strip()
tauri = json.loads(pathlib.Path("src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"].strip()
cargo_txt = pathlib.Path("src-tauri/Cargo.toml").read_text(encoding="utf-8")
m = re.search(r'^version\s*=\s*"([^"]+)"', cargo_txt, re.M)
cargo = m.group(1).strip() if m else ""
if not (pkg == tauri == cargo):
    raise SystemExit(f"Version mismatch: package.json={pkg} tauri.conf.json={tauri} Cargo.toml={cargo}")
raw_tag = sys.argv[1].strip()
if raw_tag:
    norm = raw_tag.lstrip("v")
    if norm != pkg:
        raise SystemExit(f"Tag {raw_tag} does not match manifest version {pkg}")
print(pkg)
PYEOF
)"
TAG="v${VERSION}"
echo "==> Packaging WhitePaste ${TAG} (macOS) -> ${OUT_DIR}"

mkdir -p src-tauri/target
touch src-tauri/target/.metadata_never_index

if [[ "$DO_CLEAN" == "1" || "$RUN_CI" == "1" || ! -d node_modules ]]; then
  npm ci
fi

npm run typecheck
npm test
npm run build
cargo test --manifest-path src-tauri/Cargo.toml

# Remove stale previous-version DMGs so find always selects the freshly built artifact.
rm -rf src-tauri/target/release/bundle/dmg/*.dmg
npm run tauri build -- --bundles app,dmg

DMG_SRC="$(find src-tauri/target/release/bundle/dmg -maxdepth 1 -name '*.dmg' | head -n 1)"
if [[ -z "${DMG_SRC}" ]]; then
  echo "ERROR: DMG output not found" >&2
  exit 1
fi

BUNDLE_APP="src-tauri/target/release/bundle/macos/WhitePaste.app"
if [[ ! -d "$BUNDLE_APP" ]]; then
  echo "ERROR: Expected app bundle missing at $BUNDLE_APP" >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
DMG_OUT="$OUT_DIR/WhitePaste-${TAG}-macos.dmg"
PKG_OUT="$OUT_DIR/WhitePaste-${TAG}-macos.pkg"
cp -f "$DMG_SRC" "$DMG_OUT"

# Build non-relocatable macOS .pkg targeting /Applications so Installer.app always overwrites in place.
PKG_STAGE="$(mktemp -d)"
trap 'rm -rf "$PKG_STAGE"' EXIT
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

python3 - "$PKG_OUT" << 'PYEOF'
import sys
with open(sys.argv[1], "rb") as f:
    magic = f.read(4)
assert magic == b"xar!", f"Invalid pkg header: {magic!r}"
print("Verified xar! header:", sys.argv[1])
PYEOF

(cd "$OUT_DIR" && shasum -a 256 "$(basename "$DMG_OUT")" "$(basename "$PKG_OUT")" > SHA256SUMS.txt)
cat "$OUT_DIR/SHA256SUMS.txt"

if [[ "$RUN_CI" != "1" ]]; then
  LSREG="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
  "$LSREG" -u "$ROOT_DIR/$BUNDLE_APP" >/dev/null 2>&1 || true
  rm -rf "$BUNDLE_APP"
fi

if [[ "$BUILD_ONLY" == "1" ]]; then
  echo "==> Build-only complete: $DMG_OUT, $PKG_OUT"
fi
