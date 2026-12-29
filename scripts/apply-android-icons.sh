#!/usr/bin/env bash
set -euo pipefail

ANDROID_ROOT="${1:-target/dx/benkyou/release/android}"
OUT_APK="${2:-}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ICON_RES_DIR="$REPO_ROOT/packaging/icons/android/res"

if [[ ! -d "$ANDROID_ROOT" ]]; then
  echo "error: Android build root not found: $ANDROID_ROOT" >&2
  exit 1
fi
if [[ ! -d "$ICON_RES_DIR" ]]; then
  echo "error: Android icon resource directory not found: $ICON_RES_DIR" >&2
  exit 1
fi

GRADLEW="$(find "$ANDROID_ROOT" -maxdepth 4 -name gradlew -print -quit)"
if [[ -z "$GRADLEW" ]]; then
  echo "error: gradlew not found under $ANDROID_ROOT" >&2
  exit 1
fi
GRADLE_DIR="$(cd "$(dirname "$GRADLEW")" && pwd)"
RES_DIR="$GRADLE_DIR/app/src/main/res"
if [[ ! -d "$RES_DIR" ]]; then
  echo "error: Android res directory not found: $RES_DIR" >&2
  exit 1
fi

echo "Replacing launcher icons in $RES_DIR"
find "$RES_DIR" -name '*ic_launcher*' -delete
rmdir "$RES_DIR/drawable-v24" 2>/dev/null || true
cp -R "$ICON_RES_DIR/." "$RES_DIR/"
find "$RES_DIR" -maxdepth 3 -type f | sort

APK_OUT_DIR="$GRADLE_DIR/app/build/outputs/apk/debug"
if [[ -d "$APK_OUT_DIR" ]]; then
  rm -f "$APK_OUT_DIR"/*.apk
fi

chmod +x "$GRADLE_DIR/gradlew"
(cd "$GRADLE_DIR" && ./gradlew :app:clean assembleDebug)

REBUILT_APK="$(find "$APK_OUT_DIR" -maxdepth 2 -name '*.apk' -print -quit)"
if [[ -z "$REBUILT_APK" || ! -f "$REBUILT_APK" ]]; then
  echo "error: rebuilt debug APK not found in $APK_OUT_DIR" >&2
  exit 1
fi

if [[ -n "$OUT_APK" ]]; then
  mkdir -p "$(dirname "$OUT_APK")"
  cp "$REBUILT_APK" "$OUT_APK"
  echo "Copied rebuilt APK to $OUT_APK"
else
  echo "$REBUILT_APK"
fi
