# SPDX-License-Identifier: MIT
# Copyright (c) 2026 ProxyLog contributors
"""
Generates original ProxyLog (Zenless Zone Zero) app icons in
apps/desktop/src-tauri/icons/ using pure Python stdlib (no Pillow required).

Design: New Eridu industrial rounded square — matte charcoal (#0b0c0f) background,
electric volt lime (#d6f528) border & geometric "PL" emblem.
"""

from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parent.parent
ICONS_DIR = ROOT / "apps" / "desktop" / "src-tauri" / "icons"

BG = (0x0B, 0x0C, 0x0F, 0xFF)
CARD = (0x16, 0x19, 0x22, 0xFF)
ACCENT = (0xD6, 0xF5, 0x28, 0xFF)
CLEAR = (0x00, 0x00, 0x00, 0x00)


def in_rounded_rect(x: float, y: float, size: int, pad: float, r: float) -> bool:
    cx = min(max(x, pad + r), size - pad - r)
    cy = min(max(y, pad + r), size - pad - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def pixel_color(u: float, v: float, size: int) -> tuple[int, int, int, int]:
    """u, v in [0, 1]. Draws rounded charcoal icon with electric lime frame & PL bars."""
    x = u * size
    y = v * size
    if not in_rounded_rect(x, y, size, size * 0.04, size * 0.22):
        return CLEAR
    if not in_rounded_rect(x, y, size, size * 0.095, size * 0.18):
        return ACCENT

    # Geometric "P" (left half: u in [0.22, 0.49], v in [0.25, 0.75])
    if 0.22 <= u <= 0.30 and 0.25 <= v <= 0.75:
        return ACCENT
    if 0.22 <= u <= 0.46 and 0.25 <= v <= 0.33:
        return ACCENT
    if 0.22 <= u <= 0.46 and 0.47 <= v <= 0.55:
        return ACCENT
    if 0.40 <= u <= 0.48 and 0.29 <= v <= 0.51:
        return ACCENT

    # Geometric "L" (right half: u in [0.55, 0.79], v in [0.25, 0.75])
    if 0.55 <= u <= 0.63 and 0.25 <= v <= 0.75:
        return ACCENT
    if 0.55 <= u <= 0.79 and 0.67 <= v <= 0.75:
        return ACCENT

    # Subtle bottom-right accent dot
    if (u - 0.76) ** 2 + (v - 0.29) ** 2 <= 0.045 ** 2:
        return ACCENT

    return CARD if in_rounded_rect(x, y, size, size * 0.13, size * 0.15) else BG


def render_rgba(size: int) -> bytes:
    buf = bytearray()
    for y in range(size):
        buf.append(0)  # PNG filter type 0 (None)
        v = (y + 0.5) / size
        for x in range(size):
            u = (x + 0.5) / size
            buf.extend(pixel_color(u, v, size))
    return bytes(buf)


def chunk(tag: bytes, data: bytes) -> bytes:
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)


def make_png(size: int) -> bytes:
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(render_rgba(size), level=9)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def make_ico(sizes: list[int]) -> bytes:
    images = [make_png(s) for s in sizes]
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    entries = bytearray()
    for size, img in zip(sizes, images):
        w = 0 if size >= 256 else size
        entries.extend(struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(img), offset))
        offset += len(img)
    return header + bytes(entries) + b"".join(images)


def main() -> None:
    ICONS_DIR.mkdir(parents=True, exist_ok=True)
    (ICONS_DIR / "32x32.png").write_bytes(make_png(32))
    (ICONS_DIR / "128x128.png").write_bytes(make_png(128))
    (ICONS_DIR / "128x128@2x.png").write_bytes(make_png(256))
    (ICONS_DIR / "icon.png").write_bytes(make_png(512))
    (ICONS_DIR / "icon.ico").write_bytes(make_ico([16, 32, 48, 64, 128, 256]))
    print(f"Generated ProxyLog icons in {ICONS_DIR}")


if __name__ == "__main__":
    main()
