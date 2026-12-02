#!/usr/bin/env python3
"""仲裁 IPF 索引 hash 能否用 Hash.Filehash + list.txt 反查（只读）。

背景：两份规格文档结论冲突。
  04 文档: 用 Hash.Filehash 对 list.txt 建表，22930 条目反查到 21152 条（92.2%）
  02 文档: 12 种算法暴力尝试，0 命中，判定"算法未知"

本脚本独立复现，给出一锤定音的答复。
只读，不写任何文件。

用法：python tools/verify_hash.py [list.txt 路径]
"""
from __future__ import annotations

import struct
import sys
from pathlib import Path

DAT = Path(r"D:\ga\Dat")
DEFAULT_LIST = Path(r"E:\GalaxyAngelXbox\bin\Debug\net8.0\list.txt")

MASK32 = 0xFFFFFFFF
MOD = 0xFFF9D7


def filehash(s: str) -> int:
    """[代码:Hash.cs:15-29] Filehash：逐 Unicode 字符，小写化后累加。

    v2 = (ch + (v2 << 8)) & MASK32，溢出位存在时 v2 %= 0xFFF9D7
    v3 = (v3 + ch) & MASK32
    return v2 | (v3 << 24)
    """
    v2 = 0
    v3 = 0
    for ch in s.lower():
        c = ord(ch)
        v3 = (v3 + c) & MASK32
        v2 = (c + (v2 << 8)) & MASK32
        if v2 & 0xFF800000:
            v2 %= MOD
    return (v2 | (v3 << 24)) & MASK32


def iter_pak_hashes():
    for pak in sorted(DAT.glob("gadat*.pak")):
        raw = pak.read_bytes()
        if not raw.startswith(b"IPF "):
            continue
        (count,) = struct.unpack_from("<I", raw, 4)
        if not (0 < count < 1_000_000):
            continue
        if 8 + 12 * count != len(raw):
            continue
        for i in range(count):
            off = 8 + i * 12
            h, _o, _s = struct.unpack_from("<III", raw, off)
            yield pak.stem, h


def main() -> int:
    list_path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_LIST
    if not list_path.exists():
        print(f"list.txt 不存在: {list_path}")
        return 1

    names = []
    for line in list_path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            names.append(line)
    print(f"list.txt 行数        : {len(names)}")

    table = {}
    for n in names:
        table[filehash(n)] = n
    print(f"hash 表规模          : {len(table)}  (碰撞合并后)")

    total = 0
    hit = 0
    miss_samples = []
    for stem, h in iter_pak_hashes():
        total += 1
        if h in table:
            hit += 1
        elif len(miss_samples) < 10:
            miss_samples.append(f"{stem}:{h:08X}")

    pct = (hit / total * 100) if total else 0.0
    print("=" * 62)
    print(f"容器条目总数         : {total}")
    print(f"Filehash 反查命中    : {hit}")
    print(f"命中率               : {pct:.2f}%")
    print("=" * 62)

    if pct >= 90:
        print("仲裁结论: 04 文档正确 —— Filehash + list.txt 可用作 hash→名字反查")
        print("          （封装为 nametable 模块，作为资源定位地基）")
        return 0
    if pct < 5:
        print("仲裁结论: 02 文档正确 —— Filehash 不能反查容器 hash")
        print("          未命中示例:")
        for s in miss_samples:
            print("            " + s)
        return 2
    print("仲裁结论: 部分命中，需进一步分析")
    for s in miss_samples:
        print("  未命中: " + s)
    return 3


if __name__ == "__main__":
    sys.exit(main())
