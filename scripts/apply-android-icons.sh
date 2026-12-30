#!/usr/bin/env bash
set -euo pipefail

ANDROID_ROOT="${1:-target/dx/benkyou/release/android}"
OUT_APK="${2:-}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ICON_RES_DIR="$REPO_ROOT/packaging/icons/android/res"
NATIVE_RES_DIR="$REPO_ROOT/packaging/android/res"
NATIVE_KT_DIR="$REPO_ROOT/packaging/android/kotlin"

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
KT_DIR="$GRADLE_DIR/app/src/main/kotlin"
MANIFEST_XML="$GRADLE_DIR/app/src/main/AndroidManifest.xml"
if [[ ! -d "$RES_DIR" ]]; then
  echo "error: Android res directory not found: $RES_DIR" >&2
  exit 1
fi

echo "Replacing launcher icons in $RES_DIR"
find "$RES_DIR" -name '*ic_launcher*' -delete
rmdir "$RES_DIR/drawable-v24" 2>/dev/null || true
cp -R "$ICON_RES_DIR/." "$RES_DIR/"

if [[ -d "$NATIVE_RES_DIR" ]]; then
  echo "Copying Benkyou native Android resources (widget + notification icon)"
  cp -R "$NATIVE_RES_DIR/." "$RES_DIR/"
fi
if [[ -d "$NATIVE_KT_DIR" ]]; then
  echo "Copying Benkyou native Kotlin sources (notifications + widget + MainActivity)"
  mkdir -p "$KT_DIR"
  cp -R "$NATIVE_KT_DIR/." "$KT_DIR/"
fi

if [[ -f "$MANIFEST_XML" ]]; then
  python3 - "$MANIFEST_XML" <<'PY'
import sys
import xml.etree.ElementTree as ET

ANDROID_NS = "http://schemas.android.com/apk/res/android"
ET.register_namespace("android", ANDROID_NS)
A = f"{{{ANDROID_NS}}}"

path = sys.argv[1]
tree = ET.parse(path)
root = tree.getroot()

def has_permission(name: str) -> bool:
    return any(
        el.tag == "uses-permission" and el.get(f"{A}name") == name
        for el in root
    )

for perm in [
    "android.permission.INTERNET",
    "android.permission.POST_NOTIFICATIONS",
    "android.permission.RECEIVE_BOOT_COMPLETED",
]:
    if not has_permission(perm):
        el = ET.Element("uses-permission", {f"{A}name": perm})
        root.insert(0, el)

app = root.find("application")
if app is None:
    raise SystemExit("error: <application> element missing from AndroidManifest.xml")

for act in app.findall("activity"):
    if act.get(f"{A}name") == "dev.dioxus.main.MainActivity":
        act.set(f"{A}launchMode", "singleTop")

def has_receiver(name: str) -> bool:
    return any(el.get(f"{A}name") == name for el in app.findall("receiver"))

if not has_receiver("dev.dioxus.main.BenkyouReminderReceiver"):
    ET.SubElement(
        app,
        "receiver",
        {
            f"{A}name": "dev.dioxus.main.BenkyouReminderReceiver",
            f"{A}exported": "false",
        },
    )

if not has_receiver("dev.dioxus.main.BenkyouBootReceiver"):
    rec = ET.SubElement(
        app,
        "receiver",
        {
            f"{A}name": "dev.dioxus.main.BenkyouBootReceiver",
            f"{A}exported": "true",
        },
    )
    filt = ET.SubElement(rec, "intent-filter")
    for action in [
        "android.intent.action.BOOT_COMPLETED",
        "android.intent.action.TIME_SET",
        "android.intent.action.TIMEZONE_CHANGED",
        "android.intent.action.MY_PACKAGE_REPLACED",
    ]:
        ET.SubElement(filt, "action", {f"{A}name": action})

if not has_receiver("dev.dioxus.main.WordOfTheDayWidgetProvider"):
    rec = ET.SubElement(
        app,
        "receiver",
        {
            f"{A}name": "dev.dioxus.main.WordOfTheDayWidgetProvider",
            f"{A}exported": "true",
            f"{A}label": "@string/widget_name",
        },
    )
    filt = ET.SubElement(rec, "intent-filter")
    ET.SubElement(
        filt,
        "action",
        {f"{A}name": "android.appwidget.action.APPWIDGET_UPDATE"},
    )
    ET.SubElement(
        rec,
        "meta-data",
        {
            f"{A}name": "android.appwidget.provider",
            f"{A}resource": "@xml/word_of_day_widget_info",
        },
    )

ET.indent(tree, space="    ")
tree.write(path, encoding="utf-8", xml_declaration=True)
print(f"Patched {path} with notification & widget components.")
PY
fi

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
