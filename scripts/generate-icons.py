#!/usr/bin/env python3
"""Generate crisp Benkyou app icons (solid black 勉 on #3B82F6 blue) for all targets.

Uses Noto Sans CJK JP Bold with explicit Pango `ja-JP` language tag so Han
unification always selects the Japanese JIS glyph for 勉 (U+52C9).
"""

from __future__ import annotations

import io
import json
from pathlib import Path
from typing import List, Tuple

import cairo
import gi
from PIL import Image

gi.require_version("Pango", "1.0")
gi.require_version("PangoCairo", "1.0")
from gi.repository import Pango, PangoCairo  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parent.parent

GLYPH = "\u52c9"  # 勉 (first kanji of 勉強 / Benkyou)
FONT_DESC = "Noto Sans CJK JP Bold 300"
BG_HEX = "#3B82F6"
FG_HEX = "#000000"
BG_RGB = (0x3B / 255.0, 0x82 / 255.0, 0xF6 / 255.0)
FG_RGB = (0.0, 0.0, 0.0)


def extract_glyph_path() -> Tuple[List[Tuple[int, Tuple[float, ...]]], Tuple[float, float, float, float]]:
    """Extract raw vector contours and tight bounding box of Japanese 勉."""
    surf = cairo.RecordingSurface(cairo.CONTENT_ALPHA, None)
    ctx = cairo.Context(surf)
    layout = PangoCairo.create_layout(ctx)
    layout.set_font_description(Pango.FontDescription(FONT_DESC))
    attrs = Pango.AttrList()
    attrs.insert(Pango.attr_language_new(Pango.Language.from_string("ja-JP")))
    layout.set_attributes(attrs)
    layout.set_text(GLYPH, -1)
    PangoCairo.layout_path(ctx, layout)
    ext = ctx.path_extents()
    ops = [(op_type, tuple(pts)) for op_type, pts in ctx.copy_path()]
    if not ops or ext[2] <= ext[0] or ext[3] <= ext[1]:
        raise RuntimeError(f"Failed to extract valid glyph path for {GLYPH!r}: ext={ext}, ops={len(ops)}")
    return ops, ext


def fmt_num(val: float) -> str:
    s = f"{val:.2f}".rstrip("0").rstrip(".")
    return "0" if s == "-0" else s


def transform_ops(
    ops: List[Tuple[int, Tuple[float, ...]]],
    ext: Tuple[float, float, float, float],
    canvas_size: float,
    target_box: float,
) -> List[Tuple[int, Tuple[float, ...]]]:
    min_x, min_y, max_x, max_y = ext
    w = max_x - min_x
    h = max_y - min_y
    cx = (min_x + max_x) / 2.0
    cy = (min_y + max_y) / 2.0
    target_c = canvas_size / 2.0
    scale = target_box / max(w, h)

    def tx(x: float) -> float:
        return target_c + (x - cx) * scale

    def ty(y: float) -> float:
        return target_c + (y - cy) * scale

    out: List[Tuple[int, Tuple[float, ...]]] = []
    for op_type, pts in ops:
        if op_type in (cairo.PATH_MOVE_TO, cairo.PATH_LINE_TO):
            out.append((op_type, (tx(pts[0]), ty(pts[1]))))
        elif op_type == cairo.PATH_CURVE_TO:
            out.append(
                (
                    op_type,
                    (tx(pts[0]), ty(pts[1]), tx(pts[2]), ty(pts[3]), tx(pts[4]), ty(pts[5])),
                )
            )
        elif op_type == cairo.PATH_CLOSE_PATH:
            out.append((op_type, ()))
    return out


def ops_to_svg_d(ops: List[Tuple[int, Tuple[float, ...]]]) -> str:
    parts: List[str] = []
    for op_type, pts in ops:
        if op_type == cairo.PATH_MOVE_TO:
            parts.append(f"M{fmt_num(pts[0])} {fmt_num(pts[1])}")
        elif op_type == cairo.PATH_LINE_TO:
            parts.append(f"L{fmt_num(pts[0])} {fmt_num(pts[1])}")
        elif op_type == cairo.PATH_CURVE_TO:
            parts.append(
                "C"
                + " ".join(
                    [
                        fmt_num(pts[0]),
                        fmt_num(pts[1]),
                        fmt_num(pts[2]),
                        fmt_num(pts[3]),
                        fmt_num(pts[4]),
                        fmt_num(pts[5]),
                    ]
                )
            )
        elif op_type == cairo.PATH_CLOSE_PATH:
            parts.append("Z")
    return "".join(parts)


def render_opaque_png(
    ops: List[Tuple[int, Tuple[float, ...]]],
    ext: Tuple[float, float, float, float],
    size: int,
    glyph_ratio: float,
    dest: Path,
) -> None:
    """Render an opaque RGB PNG at 4x supersampling (capped at 2048px) and downsample."""
    supersample = min(4, max(1, 2048 // size))
    render_size = size * supersample
    surface = cairo.ImageSurface(cairo.FORMAT_RGB24, render_size, render_size)
    ctx = cairo.Context(surface)
    ctx.set_antialias(cairo.ANTIALIAS_BEST)

    ctx.set_source_rgb(*BG_RGB)
    ctx.paint()

    scaled_ops = transform_ops(ops, ext, float(render_size), float(render_size) * glyph_ratio)
    ctx.new_path()
    for op_type, pts in scaled_ops:
        if op_type == cairo.PATH_MOVE_TO:
            ctx.move_to(pts[0], pts[1])
        elif op_type == cairo.PATH_LINE_TO:
            ctx.line_to(pts[0], pts[1])
        elif op_type == cairo.PATH_CURVE_TO:
            ctx.curve_to(pts[0], pts[1], pts[2], pts[3], pts[4], pts[5])
        elif op_type == cairo.PATH_CLOSE_PATH:
            ctx.close_path()

    ctx.set_fill_rule(cairo.FILL_RULE_WINDING)
    ctx.set_source_rgb(*FG_RGB)
    ctx.fill()

    buf = io.BytesIO()
    surface.write_to_png(buf)
    buf.seek(0)
    img = Image.open(buf).convert("RGB")
    if render_size != size:
        img = img.resize((size, size), Image.Resampling.LANCZOS)

    dest.parent.mkdir(parents=True, exist_ok=True)
    img.save(dest, format="PNG", optimize=True)


def write_text(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def main() -> None:
    ops, ext = extract_glyph_path()
    print(f"Extracted {GLYPH} ({FONT_DESC}): extents={tuple(round(v, 2) for v in ext)}, ops={len(ops)}")

    # 1. Web / PWA / Desktop icons
    web_dir = REPO_ROOT / "crates/kanji-app/assets/icons"
    svg_ops = transform_ops(ops, ext, 512.0, 336.0)
    svg_d = ops_to_svg_d(svg_ops)
    svg_xml = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512">\n'
        f'  <rect width="512" height="512" rx="96" fill="{BG_HEX}"/>\n'
        f'  <path fill="{FG_HEX}" d="{svg_d}"/>\n'
        "</svg>\n"
    )
    write_text(web_dir / "icon.svg", svg_xml)
    render_opaque_png(ops, ext, 512, 0.64, web_dir / "icon-512.png")
    render_opaque_png(ops, ext, 192, 0.64, web_dir / "icon-192.png")
    render_opaque_png(ops, ext, 180, 0.64, web_dir / "apple-touch-icon.png")

    # 2. Android native adaptive + legacy mipmap icons (outside assets/ so PWA skips them)
    android_res = REPO_ROOT / "packaging/icons/android/res"
    fg_ops = transform_ops(ops, ext, 108.0, 48.0)
    fg_d = ops_to_svg_d(fg_ops)

    bg_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp"\n'
        '    android:height="108dp"\n'
        '    android:viewportWidth="108"\n'
        '    android:viewportHeight="108">\n'
        "    <path\n"
        f'        android:fillColor="{BG_HEX}"\n'
        '        android:pathData="M0,0h108v108h-108z" />\n'
        "</vector>\n"
    )
    fg_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="108dp"\n'
        '    android:height="108dp"\n'
        '    android:viewportWidth="108"\n'
        '    android:viewportHeight="108">\n'
        "    <path\n"
        f'        android:fillColor="{FG_HEX}"\n'
        f'        android:pathData="{fg_d}" />\n'
        "</vector>\n"
    )
    adaptive_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@drawable/ic_launcher_background" />\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
        '    <monochrome android:drawable="@drawable/ic_launcher_foreground" />\n'
        "</adaptive-icon>\n"
    )
    write_text(android_res / "drawable/ic_launcher_background.xml", bg_xml)
    write_text(android_res / "drawable/ic_launcher_foreground.xml", fg_xml)
    write_text(android_res / "mipmap-anydpi-v26/ic_launcher.xml", adaptive_xml)

    # 2b. Android monochrome notification status icon (24dp viewport, 18dp centered white 勉)
    stat_ops = transform_ops(ops, ext, 24.0, 18.0)
    stat_d = ops_to_svg_d(stat_ops)
    stat_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
        '    android:width="24dp"\n'
        '    android:height="24dp"\n'
        '    android:viewportWidth="24"\n'
        '    android:viewportHeight="24">\n'
        "    <path\n"
        '        android:fillColor="#FFFFFF"\n'
        f'        android:pathData="{stat_d}" />\n'
        "</vector>\n"
    )
    write_text(REPO_ROOT / "packaging/android/res/drawable/ic_stat_benkyou.xml", stat_xml)

    for density, px in [
        ("mdpi", 48),
        ("hdpi", 72),
        ("xhdpi", 96),
        ("xxhdpi", 144),
        ("xxxhdpi", 192),
    ]:
        render_opaque_png(ops, ext, px, 0.64, android_res / f"mipmap-{density}/ic_launcher.png")

    # 3. iOS Asset Catalog (outside assets/ so PWA skips it)
    ios_root = REPO_ROOT / "packaging/icons/ios/Assets.xcassets"
    ios_appicon = ios_root / "AppIcon.appiconset"
    write_text(
        ios_root / "Contents.json",
        json.dumps({"info": {"author": "xcode", "version": 1}}, indent=2) + "\n",
    )

    ios_specs = [
        ("iphone", "60x60", "2x", 120, "AppIcon-120.png"),
        ("iphone", "60x60", "3x", 180, "AppIcon-180.png"),
        ("ipad", "76x76", "2x", 152, "AppIcon-152.png"),
        ("ipad", "83.5x83.5", "2x", 167, "AppIcon-167.png"),
        ("ios-marketing", "1024x1024", "1x", 1024, "AppIcon-1024.png"),
    ]
    images_json = []
    for idiom, pt_size, scale, px, filename in ios_specs:
        render_opaque_png(ops, ext, px, 0.64, ios_appicon / filename)
        images_json.append(
            {
                "filename": filename,
                "idiom": idiom,
                "scale": scale,
                "size": pt_size,
            }
        )

    write_text(
        ios_appicon / "Contents.json",
        json.dumps(
            {
                "images": images_json,
                "info": {"author": "xcode", "version": 1},
            },
            indent=2,
        )
        + "\n",
    )

    print("Generated Web/PWA/Desktop, Android, and iOS icon sets successfully.")


if __name__ == "__main__":
    main()
