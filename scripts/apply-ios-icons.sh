#!/usr/bin/env bash
set -euo pipefail

APP="${1:-}"
if [[ -z "$APP" || ! -d "$APP" ]]; then
  echo "Usage: $0 <path-to-Benkyou.app>" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
XCASSETS="$REPO_ROOT/packaging/icons/ios/Assets.xcassets"

if [[ ! -d "$XCASSETS" ]]; then
  echo "error: iOS asset catalog not found: $XCASSETS" >&2
  exit 1
fi

PARTIAL_PLIST="$(mktemp -t benkyou-icon-plist).plist"
trap 'rm -f "$PARTIAL_PLIST"' EXIT

xcrun actool "$XCASSETS" \
  --compile "$APP" \
  --platform iphoneos \
  --minimum-deployment-target 15.0 \
  --app-icon AppIcon \
  --output-partial-info-plist "$PARTIAL_PLIST"

python3 - "$APP/Info.plist" "$PARTIAL_PLIST" <<'PY'
import plistlib
import sys

info_path, partial_path = sys.argv[1], sys.argv[2]
with open(info_path, "rb") as f:
    info = plistlib.load(f)
with open(partial_path, "rb") as f:
    partial = plistlib.load(f)

info.update(partial)
if "CFBundleIcons" not in info:
    raise SystemExit(f"error: actool partial plist missing CFBundleIcons: {list(partial.keys())}")

with open(info_path, "wb") as f:
    plistlib.dump(info, f, fmt=plistlib.FMT_XML, sort_keys=False)

print(f"Merged Info.plist icon keys: {sorted(partial.keys())}")
PY

test -f "$APP/Assets.car"
if ! compgen -G "$APP/AppIcon*.png" >/dev/null; then
  echo "error: no AppIcon*.png files emitted into $APP" >&2
  exit 1
fi

echo "IOS_ICONS_OK: $APP"
ls -la "$APP/Assets.car" "$APP"/AppIcon*.png
