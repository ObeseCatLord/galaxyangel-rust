#!/usr/bin/env python3
"""Z0 头结构裁决器（只读）。

背景：三份规格文档对 Z0 头的字段划分给出两种说法，但都是 10 字节：
  A) "Z0"(2) + u32BE 原始大小(4) + u32BE CRC32(4)
  B) "Z0"(2) + u8 + u24BE 原始大小(3) + u32BE CRC32(4)
本脚本用真实容器数据判定哪一种成立。

用法：python tools/verify_z0.py
只读，不写任何解包文件。
"""
from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

DAT = Path(r"D:\ga\Dat")

# IPF 索引： "IPF " + u32LE count + count × {u32 hash, u32 offset, u32 size}
HEADER_LEN = 8
ENTRY_LEN = 12


def iter_pak():
    for pak in sorted(DAT.glob("gadat*.pak")):
        raw = pak.read_bytes()
        if not raw.startswith(b"IPF "):
            continue
        (count,) = struct.unpack_from("<I", raw, 4)
        if not (0 < count < 1_000_000):
            continue
        expected = HEADER_LEN + ENTRY_LEN * count
        if expected != len(raw):
            print(f"!! {pak.name}: 索引长度不符 {expected} != {len(raw)}")
            continue
        for i in range(count):
            off = HEADER_LEN + i * ENTRY_LEN
            h, o, sz = struct.unpack_from("<III", raw, off)
            yield pak, h, o, sz


def main() -> int:
    total = 0
    z0 = 0
    ok_a = 0          # 说法 A 全部成立
    ok_b = 0          # 说法 B 全部成立
    a_only = 0        # A 成立但这也不排除 B
    both = 0
    neither: list[str] = []
    b_u8_nonzero = 0

    for pak, h, off, size in iter_pak():
        total += 1
        part_idx = off >> 28
        local = off & 0x0FFFFFFF
        part = DAT / f"{pak.stem}.p{part_idx:02d}"
        if not part.exists():
            continue
        with part.open("rb") as f:
            f.seek(local)
            blob = f.read(size)
        if len(blob) < 10 or blob[:2] != b"Z0":
            continue
        z0 += 1

        # A: u32BE @2 = 原始大小
        size_a = struct.unpack_from(">I", blob, 2)[0]
        crc_a = struct.unpack_from(">I", blob, 6)[0]

        # B: u24BE @3 = 原始大小, u8 @2 = 其他
        u8_b = blob[2]
        size_b = int.from_bytes(blob[3:6], "big")
        crc_b = struct.unpack_from(">I", blob, 6)[0]

        payload = blob[10:]
        try:
            data = zlib.decompress(payload, -15)  # raw deflate
        except zlib.error as e:
            neither.append(f"{pak.stem}:{h:08X} deflate失败 {e}")
            continue

        real_len = len(data)
        real_crc = zlib.crc32(data) & 0xFFFFFFFF

        hit_a = size_a == real_len and crc_a == real_crc
        hit_b = size_b == real_len and crc_b == real_crc

        if hit_a:
            ok_a += 1
        if hit_b:
            ok_b += 1
        if hit_a and hit_b:
            both += 1
        if hit_a and not hit_b:
            a_only += 1
        if not hit_a and not hit_b:
            neither.append(f"{pak.stem}:{h:08X} len={real_len} crc={real_crc:08X} A=({size_a},{crc_a:08X}) B=({size_b},{crc_b:08X})")
        if u8_b != 0:
            b_u8_nonzero += 1

    print("=" * 68)
    print(f"扫描 IPF 条目        : {total}")
    print(f"其中 Z0 块           : {z0}")
    print("-" * 68)
    print(f"说法A 成立           : {ok_a}/{z0}")
    print(f"说法B 成立           : {ok_b}/{z0}")
    print(f"A∩B 同时成立         : {both}")
    print(f"仅A 成立 (判决性证据) : {a_only}")
    print(f"B 说法里 u8 非零次数  : {b_u8_nonzero}")
    print("-" * 68)
    if ok_a == z0 and a_only > 0:
        print("仲裁结论: 说法 A 正确")
        print("  Z0 头 = 'Z0'(2) + u32BE 原始大小(4) + u32BE CRC32(4)，共 10 字节")
        print("  所谓 u8+u24 的划分会把大小高字节误当独立字段；")
        print("  u8 恒为 0 只是因为文件都小于 16 MiB。")
        return 0
    if ok_b == z0 and a_only == 0 and b_u8_nonzero == 0:
        print("仲裁结论: 两种说法在现有数据上等价，无法区分")
        return 0
    print("仲裁结论: 无法判定，失败样本如下")
    for line in neither[:20]:
        print("  " + line)
    return 1


if __name__ == "__main__":
    sys.exit(main())
