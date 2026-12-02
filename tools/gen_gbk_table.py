#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
gen_gbk_table.py -- 生成 crates/fmt-font/src/gbk.bin（GBK → Unicode 映射表）。

用法：
    python tools/gen_gbk_table.py

为什么用 Python 生成而不是在 Rust 里手写：
    GBK 有 21791 个有效码位，手写不现实，猜更不行。Python 自带 GBK 编解码器
    是权威实现，逐对生成可复现、可审计。

表结构（与 crates/fmt-font/src/gbk.rs 的 decode_pair 严格对应）：
    126 前导字节 (0x81..=0xFE) × 190 尾字节 (0x40..=0xFE, 跳过 0x7F)
    每槽 2 字节，小端 u16 码位；0 表示该槽无对应字符。
    总长 = 126 * 190 * 2 = 47880 字节。
"""

from __future__ import annotations

import struct
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
OUT = REPO / "crates" / "fmt-font" / "src" / "gbk.bin"

LEAD_MIN, LEAD_MAX = 0x81, 0xFE
TRAIL_MIN, TRAIL_MAX = 0x40, 0xFE
TRAIL_SKIP = 0x7F           # GBK 尾字节里跳过 0x7F


def main() -> int:
    trails = [t for t in range(TRAIL_MIN, TRAIL_MAX + 1) if t != TRAIL_SKIP]
    assert len(trails) == 190, len(trails)

    table = bytearray()
    mapped = 0
    for lead in range(LEAD_MIN, LEAD_MAX + 1):
        for trail in trails:
            cp = 0
            try:
                s = bytes((lead, trail)).decode("gbk")
                # 只要"一对一"的映射：一对一才是可逆的字形单元
                if len(s) == 1 and ord(s) <= 0xFFFF:
                    cp = ord(s)
                    mapped += 1
            except UnicodeDecodeError:
                pass
            table += struct.pack("<H", cp)

    expected = 126 * 190 * 2
    if len(table) != expected:
        print(f"表长 {len(table)} != {expected}", file=sys.stderr)
        return 1

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_bytes(table)
    print(f"写出 {OUT.relative_to(REPO)}：{len(table)} 字节，有效码位 {mapped} 个")

    # 自检几个关键值（与原版字体名 / 常用标点对齐）
    checks = {
        b"\xba\xda": "黑",
        b"\xcc\xe5": "体",
        b"\xd6\xd0": "中",
        b"\xce\xc4": "文",
        b"\xa3\xac": "，",
        b"\xa1\xa3": "。",
        b"\xa1\xad": "…",
    }
    bad = 0
    for raw, want in checks.items():
        lead, trail = raw[0], raw[1]
        # 尾字节索引：跳过 0x7F 造成的偏移（必须与 Rust 侧 decode_pair 完全一致）
        trail_idx = (trail - TRAIL_MIN) - (1 if trail > TRAIL_SKIP else 0)
        at = ((lead - LEAD_MIN) * 190 + trail_idx) * 2
        cp = struct.unpack_from("<H", table, at)[0]
        ch = chr(cp) if cp else "<none>"
        if ch != want:
            print(f"自检失败 {raw.hex()} -> {ch}（期望 {want}）", file=sys.stderr)
            bad += 1
    if bad:
        return 1
    print(f"自检全部通过（{len(checks)} 项）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
