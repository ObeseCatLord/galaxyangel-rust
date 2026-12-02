#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
probe_icons.py -- 确认 Font.tbl 里那些 T32/TAN 图集到底是什么（**只读**，不落解包文件）。

负责人的说法是"扩展/数字用，不是正文"。这里用像素统计给出证据：
  * 尺寸、是否单色、每行/每列是否对齐到固定网格
  * 字符格推测：找非空像素的行列分布，用周期性推格子尺寸

产物只写 target/font_debug/（PNG + 文本报告）。

用法：
    python tools/probe_icons.py
"""
from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

from PIL import Image

DAT = Path(r"D:\ga\Dat")
OUT = Path(__file__).resolve().parent.parent / "target" / "font_debug"

MASK32 = 0xFFFFFFFF
MOD = 0xFFF9D7


def filehash(s: str) -> int:
    """容器索引用的名字哈希（**小写化**）。"""
    v2 = v3 = 0
    for ch in s.lower():
        c = ord(ch)
        v3 = (c + v3) & MASK32
        v2 = (c + (v2 << 8)) & MASK32
        if v2 & 0xFF800000:
            v2 %= MOD
    return (v2 | (v3 << 24)) & MASK32


def grab(name: str, pak_id: int = 32) -> bytes | None:
    """从指定容器里按名字取一条（先试指定容器，再全扫）。"""
    def try_pak(pid: int) -> bytes | None:
        idx = DAT / f"gadat{pid:03d}.pak"
        if not idx.is_file():
            return None
        raw = idx.read_bytes()
        if len(raw) < 8:
            return None
        cnt = struct.unpack_from("<I", raw, 4)[0]
        # 防御：索引条数超出文件长度就是坏索引，直接跳过这个容器
        if 8 + cnt * 12 > len(raw):
            return None
        h = filehash(name)
        for i in range(cnt):
            hh, o, sz = struct.unpack_from("<III", raw, 8 + i * 12)
            if hh != h:
                continue
            part = DAT / f"gadat{pid:03d}.p{o >> 28:02d}"
            if not part.is_file():
                return None
            local = o & 0x0FFFFFFF
            with part.open("rb") as f:
                f.seek(local)
                blob = f.read(sz)
            if blob[:2] == b"Z0":
                return zlib.decompress(blob[10:], -15)
            return blob
        return None

    got = try_pak(pak_id)
    if got is not None:
        return got
    for pid in range(0, 200):
        got = try_pak(pid)
        if got is not None:
            return got
    return None


# ---------------------------------------------------------------- T32 解码
def decode_t32(data: bytes) -> tuple[Image.Image, dict]:
    """T32：32 字节头 + 块偏移表 + 每块 (x,y,w,h)+BGRA8888。

    头部字段（与 crates/fmt-image/src/header.rs 一致）：
        0x08 u32 priority / 0x0C i32 posX / 0x10 i32 posY /
        0x14 u32 width / 0x18 u32 height / 0x1C u32 parts / 0x20 u32[parts]
    """
    if data[:4] != b"T32 ":
        raise ValueError(f"不是 T32：{data[:4]!r}")
    priority = struct.unpack_from("<I", data, 0x08)[0]
    pos_x = struct.unpack_from("<i", data, 0x0C)[0]
    pos_y = struct.unpack_from("<i", data, 0x10)[0]
    width = struct.unpack_from("<I", data, 0x14)[0]
    height = struct.unpack_from("<I", data, 0x18)[0]
    parts = struct.unpack_from("<I", data, 0x1C)[0]
    info = {
        "priority": priority,
        "pos": (pos_x, pos_y),
        "width": width,
        "height": height,
        "parts": parts,
    }
    img = Image.new("RGBA", (width, height), (0, 0, 0, 0))

    for p in range(parts):
        base = struct.unpack_from("<I", data, 0x20 + p * 4)[0]
        x, y, w, h = struct.unpack_from("<iiii", data, base)
        pitch = (w * 4 + 3) & ~3
        px = base + 16
        for row in range(h):
            src = data[px + row * pitch: px + row * pitch + w * 4]
            if len(src) < w * 4:
                break
            for col in range(w):
                b, g, r, a = src[col * 4: col * 4 + 4]
                dx, dy = x + col, y + row
                if 0 <= dx < width and 0 <= dy < height:
                    img.putpixel((dx, dy), (r, g, b, a))
    return img, info


def analyze(img: Image.Image, name: str) -> list[str]:
    """统计并推测字符网格。"""
    lines = []
    w, h = img.size
    if w == 0 or h == 0:
        return ["尺寸为 0，无法统计"]
    px = img.convert("RGBA")
    data = list(px.getdata())
    opaque = [p for p in data if p[3] > 0]
    colored = [p for p in opaque if not (p[0] == p[1] == p[2])]
    lines.append(f"尺寸: {w}x{h}")
    lines.append(f"非透明像素: {len(opaque)} / {w*h} ({len(opaque)*100.0/(w*h):.2f}%)")
    lines.append(f"其中非灰度（有色）: {len(colored)}")

    # 每列/每行的非透明像素数
    col_ink = [0] * w
    row_ink = [0] * h
    for y in range(h):
        base = y * w
        for x in range(w):
            if data[base + x][3] > 0:
                col_ink[x] += 1
                row_ink[y] += 1

    def runs(flags: list[int]) -> list[tuple[int, int]]:
        """连续的"有内容"区间。"""
        out, start = [], None
        for i, v in enumerate(flags):
            if v and start is None:
                start = i
            elif not v and start is not None:
                out.append((start, i))
                start = None
        if start is not None:
            out.append((start, len(flags)))
        return out

    col_runs = runs([1 if c else 0 for c in col_ink])
    row_runs = runs([1 if c else 0 for c in row_ink])
    lines.append(f"有内容的列区间: {len(col_runs)} 段")
    lines.append(f"有内容行区间: {len(row_runs)} 段")
    if col_runs[:8]:
        lines.append(f"  列前几段: {col_runs[:8]}")
    if row_runs[:8]:
        lines.append(f"  行前几段: {row_runs[:8]}")
    return lines


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    report = []

    for name, section in [
        ("pjfont00.t32", "HEART"),
        ("pjfont01.t32", "RETURN"),
        ("gigaiji5.t32", "TRIANGLE"),
        ("gigaiji4.t32", "CIRCLE"),
    ]:
        raw = grab(name)
        if raw is None:
            report.append(f"## {name} ({section}) —— 容器里没找到")
            continue
        report.append(f"## {name}  （Font.tbl / {section} 段）")
        report.append(f"载荷 {len(raw)} 字节, magic={raw[:4]!r}")
        try:
            img, info = decode_t32(raw)
        except Exception as e:
            report.append(f"  解码失败: {e}")
            report.append("")
            continue
        report.append(f"  头部: {info}")
        report.extend("  " + l for l in analyze(img, name))
        img.save(OUT / (name.replace(".", "_") + ".png"))
        report.append(f"  → 已存 {OUT / name.replace('.', '_')}")
        report.append("")

    for name, section in [("gigaiji3.tan", "TALK")]:
        raw = grab(name)
        if raw is None:
            report.append(f"## {name} ({section}) —— 容器里没找到")
        else:
            report.append(f"## {name} （Font.tbl / {section} 段）")
            report.append(f"载荷 {len(raw)} 字节, magic={raw[:4]!r}")
            report.append(f"  前 64 字节: {raw[:64].hex()}")
            report.append("  （TAN 是图集描述，不是贴图本身，未解码）")
            report.append("")

    text = "\n".join(report)
    (OUT / "icon_probe.txt").write_text(text, encoding="utf-8")
    print(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
