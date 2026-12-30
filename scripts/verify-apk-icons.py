#!/usr/bin/env python3
"""Verify Android APK preserves embedded offline packs and ships the Benkyou icon."""

from __future__ import annotations

import re
import struct
import sys
import zipfile
import zlib
from typing import Tuple


def paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def decode_png_rgb(data: bytes) -> Tuple[int, int, int, bytes]:
    """Minimal stdlib-only PNG decoder supporting 8-bit RGB/RGBA non-interlaced PNGs."""
    sig = b"\x89PNG\r\n\x1a\n"
    if not data.startswith(sig):
        raise ValueError("Invalid PNG signature")
    pos = 8
    width = height = bit_depth = color_type = interlace = None
    idat = bytearray()
    while pos + 8 <= len(data):
        length, ctype = struct.unpack(">I4s", data[pos : pos + 8])
        pos += 8
        chunk = data[pos : pos + length]
        pos += length + 4  # skip CRC
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, comp, flt, interlace = struct.unpack(">IIBBBBB", chunk)
            if comp != 0 or flt != 0:
                raise ValueError(f"Unsupported PNG compression/filter: {comp}/{flt}")
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break

    if width is None or height is None or bit_depth != 8 or interlace != 0:
        raise ValueError(f"Unsupported PNG format: {width}x{height} depth={bit_depth} interlace={interlace}")
    if color_type == 2:
        bpp = 3
    elif color_type == 6:
        bpp = 4
    else:
        raise ValueError(f"Unsupported PNG color_type={color_type}")

    raw = zlib.decompress(bytes(idat))
    stride = width * bpp
    out = bytearray(height * stride)
    src = 0
    for y in range(height):
        flt = raw[src]
        src += 1
        row_start = y * stride
        prev_start = (y - 1) * stride
        for x in range(stride):
            val = raw[src + x]
            left = out[row_start + x - bpp] if x >= bpp else 0
            up = out[prev_start + x] if y > 0 else 0
            up_left = out[prev_start + x - bpp] if (y > 0 and x >= bpp) else 0
            if flt == 0:
                recon = val
            elif flt == 1:
                recon = (val + left) & 0xFF
            elif flt == 2:
                recon = (val + up) & 0xFF
            elif flt == 3:
                recon = (val + ((left + up) >> 1)) & 0xFF
            elif flt == 4:
                recon = (val + paeth(left, up, up_left)) & 0xFF
            else:
                raise ValueError(f"Unknown PNG filter type {flt}")
            out[row_start + x] = recon
        src += stride

    return width, height, bpp, bytes(out)


def verify_icon_png(png_bytes: bytes, label: str) -> None:
    w, h, bpp, pixels = decode_png_rgb(png_bytes)
    if w < 100 or h < 100:
        raise AssertionError(f"{label}: unexpectedly small dimensions {w}x{h}")

    def px(x: int, y: int) -> Tuple[int, int, int]:
        idx = (y * w + x) * bpp
        return pixels[idx], pixels[idx + 1], pixels[idx + 2]

    r, g, b = px(2, 2)
    if not (b > 200 and r < 100 and b > g > r):
        raise AssertionError(f"{label}: top-left pixel (2,2) is not blue: RGB=({r},{g},{b})")

    x0, x1 = w // 4, (3 * w) // 4
    y0, y1 = h // 4, (3 * h) // 4
    total = (x1 - x0) * (y1 - y0)
    black_count = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            pr, pg, pb = px(x, y)
            if pr < 20 and pg < 20 and pb < 20:
                black_count += 1
    ratio = black_count / total
    if ratio < 0.05:
        raise AssertionError(f"{label}: center region lacks black glyph ink (ratio={ratio:.4f})")
    print(f"OK {label}: {w}x{h} corner=RGB({r},{g},{b}) center_black_ratio={ratio:.3f}")


def verify_apk(apk_path: str) -> None:
    with zipfile.ZipFile(apk_path, "r") as zf:
        names = set(zf.namelist())

        if "lib/arm64-v8a/libmain.so" not in names:
            raise AssertionError("Missing lib/arm64-v8a/libmain.so")

        unpacked = sorted(n for n in names if re.match(r"^assets/(manifest\.bin|pack_n[1-5]\.bin)", n))
        if unpacked:
            raise AssertionError(f"Curriculum packs must be embedded in libmain.so, found: {unpacked}")

        stale_webps = sorted(n for n in names if n.endswith("ic_launcher.webp"))
        if stale_webps:
            raise AssertionError(f"Found stale default ic_launcher.webp files: {stale_webps}")

        if "res/drawable-v24/ic_launcher_foreground.xml" in names:
            raise AssertionError("Found default res/drawable-v24/ic_launcher_foreground.xml override")

        required = [
            "res/mipmap-anydpi-v26/ic_launcher.xml",
            "res/drawable/ic_launcher_background.xml",
            "res/drawable/ic_launcher_foreground.xml",
            "res/mipmap-xxxhdpi-v4/ic_launcher.png",
            "res/layout/widget_word_of_day.xml",
            "res/xml/word_of_day_widget_info.xml",
            "res/drawable/ic_stat_benkyou.xml",
        ]
        missing = [r for r in required if r not in names]
        if missing:
            res_sample = sorted(
                n for n in names
                if n.startswith("res/") and any(k in n for k in ("launcher", "mipmap", "ic_"))
            )
            raise AssertionError(
                f"Missing required launcher icon resources in APK: {missing}; found res entries: {res_sample[:40]}"
            )

        verify_icon_png(
            zf.read("res/mipmap-xxxhdpi-v4/ic_launcher.png"),
            "APK res/mipmap-xxxhdpi-v4/ic_launcher.png",
        )
    print(f"APK_VERIFY_OK: {apk_path}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(f"Usage: {sys.argv[0]} <path-to-apk>", file=sys.stderr)
        sys.exit(2)
    verify_apk(sys.argv[1])
