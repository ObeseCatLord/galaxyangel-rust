#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
iidx_dump.py -- IIDX 表格式的只读检查工具（可重复运行）。

IIDX 是 Iks 引擎的通用"索引表"格式，ga_base.tbl / Adv.tbl / adv_sys.tbl
等全部是这种块。格式详见 docs/11-IIDX格式与UI配置.md。

用法：
    python tools/iidx_dump.py list                 # 枚举全部容器里的 IIDX 块
    python tools/iidx_dump.py dump Adv.tbl         # 按文件名 dump 一张表的全部键值
    python tools/iidx_dump.py dump ga_base.tbl     # 打印全部 section 与键
    python tools/iidx_dump.py hash                 # 用库内 (名字, hash) 自检哈希算法
    python tools/iidx_dump.py raw Adv.tbl          # 原始字节头 + 记录区

安全约定：只读 D:\\ga\\Dat，不落盘任何解包文件。
"""
from __future__ import annotations

import glob
import os
import struct
import sys
import zlib

DAT = r"D:\ga\Dat"

MASK32 = 0xFFFFFFFF
MOD = 0xFFF9D7


# --------------------------------------------------------------- 哈希算法
def iidx_hash(name: str) -> int:
    """IIDX 的键哈希（**区分大小写**，不做小写化）。

        v2 = 0; v3 = 0
        for c in name:
            v3 += c
            v2 = c + (v2 << 8)        # 每次左移 8 位再叠加一个字符
            if v2 & 0xFF800000:       # 顶 9 位有值就取模
                v2 %= 0xFFF9D7
        return v2 | (v3 << 24)        # 高 8 位 = 字符和

    记录里存的键还要 | 0x80000000（第 31 位是"叶子/条目"标志）。
    section 名不加这一位。
    """
    v2 = v3 = 0
    for ch in name:
        c = ord(ch)
        v3 = (v3 + c) & MASK32
        v2 = (c + (v2 << 8)) & MASK32
        if v2 & 0xFF800000:
            v2 %= MOD
    return (v2 | (v3 << 24)) & MASK32


def key_hash(name: str) -> int:
    """记录键 = iidx_hash | 0x80000000。"""
    return iidx_hash(name) | 0x80000000


def _cstr_le_mask() -> int:
    return 0xFFFFFFFF


# --------------------------------------------------------------- 容器访问
def load_index(pak: str):
    """读 .pak 的 IPF 目录：'IPF ' + u32 count + count*{hash, off, size}。"""
    raw = open(pak, "rb").read()
    if raw[:4] != b"IPF ":
        return []
    n = struct.unpack_from("<I", raw, 4)[0]
    if 8 + 12 * n > len(raw):
        return []
    return [struct.unpack_from("<III", raw, 8 + 12 * i) for i in range(n)]


def read_payload(pak: str, off_word: int, size: int):
    """按分卷号读出一条目并解压 Z0（10 字节头 + raw deflate）。"""
    part = "%s.p%02d" % (os.path.splitext(pak)[0], off_word >> 28)
    loc = off_word & 0x0FFFFFFF
    if not os.path.exists(part) or size <= 0:
        return None
    with open(part, "rb") as f:
        f.seek(loc)
        raw = f.read(size)
    if len(raw) < size:
        return None
    if raw[:2] == b"Z0":
        try:
            return zlib.decompressobj(-15).decompress(raw[10:])
        except zlib.error:
            return None
    return raw


def cstr(buf: bytes, off: int):
    if off < 0 or off >= len(buf):
        return None
    end = buf.find(b"\x00", off)
    if end < 0:
        return None
    return buf[off:end].decode("latin1")


# --------------------------------------------------------------- IIDX 解析
class Section:
    __slots__ = ("name", "hash", "pool_off")

    def __init__(self, name, h, pool_off):
        self.name, self.hash, self.pool_off = name, h, pool_off

    def __repr__(self):
        return "Section(%r, %08X, %d)" % (self.name, self.hash, self.pool_off)


class Record:
    __slots__ = ("section_hash", "key", "id", "name_off", "val_off",
                 "val_len", "name", "value")

    def __repr__(self):
        return "Record(%r=%r)" % (self.name, self.value)


def parse(buf: bytes):
    """解析 IIDX。返回 (sections, records, pool) 或 None（畸形输入）。"""
    if len(buf) < 16 or buf[:4] != b"IIDX":
        return None
    (nsec,) = struct.unpack_from("<I", buf, 4)
    if not (0 < nsec <= 256) or 8 + 8 * nsec + 4 > len(buf):
        return None
    sec_raw = [struct.unpack_from("<II", buf, 8 + 8 * i) for i in range(nsec)]
    orec = 8 + 8 * nsec
    (nrec,) = struct.unpack_from("<I", buf, orec)
    len_at = orec + 4 + 24 * nrec
    if nrec > 0x10000 or len_at + 4 > len(buf):
        return None
    (pool_len,) = struct.unpack_from("<I", buf, len_at)
    pool_off = len_at + 4
    if pool_off + pool_len > len(buf):
        return None
    pool = buf[pool_off:pool_off + pool_len]

    sections = []
    for h, po in sec_raw:
        sections.append(Section(cstr(pool, po), h, po))

    records = []
    for i in range(nrec):
        sec, key, par, no, vo, vl = struct.unpack_from("<IIIIII", buf, orec + 4 + 24 * i)
        r = Record()
        r.section_hash, r.key, r.id = sec, key, par
        r.name_off, r.val_off, r.val_len = no, vo, vl
        r.name = cstr(pool, no) if no else (sections[0].name if sections else "")
        r.value = cstr(pool, vo)
        records.append(r)
    return sections, records, pool


def iter_iidx(only_paks=None):
    """遍历所有容器里的 IIDX 块，产出 (pak, idx, comp, decomp, buf)。"""
    paks = only_paks or sorted(glob.glob(os.path.join(DAT, "gadat0*.pak")))
    for pak in paks:
        for i, (h, off, size) in enumerate(load_index(pak)):
            if size < 0x20 or size > 1 << 21:
                continue
            buf = read_payload(pak, off, size)
            if not buf or buf[:4] != b"IIDX":
                continue
            if parse(buf) is None:
                continue
            yield os.path.basename(pak), i, size, len(buf), buf


def find_file(name: str):
    """在所有容器里按 hash 反查一个文件名，返回 (pak, idx)。"""
    target = iidx_hash(name.lower())
    for pak in sorted(glob.glob(os.path.join(DAT, "gadat0*.pak"))):
        for i, (h, off, size) in enumerate(load_index(pak)):
            if h == target:
                return pak, i, off, size
    return None


# --------------------------------------------------------------- 子命令
def cmd_list():
    print("%-14s %4s %8s %8s  %s" % ("pak", "idx", "comp", "decomp", "sections"))
    total = 0
    for pak, i, comp, dec, buf in iter_iidx():
        secs, recs, pool = parse(buf)
        print("%-14s %4d %8d %8d  %s  keys=%d"
              % (pak, i, comp, dec, ",".join(s.name for s in secs), len(recs)))
        total += 1
    print("\nIIDX 块总数: %d" % total)


def show_value(v: str):
    """值可能是文本，也可能是任意二进制。文本原样显示，二进制转义并附 u16 视图。"""
    if v is None:
        return "<越界>"
    if all(32 <= ord(c) < 127 or c in "\t" for c in v):
        return repr(v) if v else "''"
    raw = v.encode("latin1")
    esc = "".join(chr(b) if 32 <= b < 127 else "\\x%02x" % b for b in raw)
    u16 = ""
    if len(raw) % 2 == 0:
        vals = struct.unpack("<%dH" % (len(raw) // 2), raw)
        u16 = "  u16=" + str(list(vals))
    return "%s  [%d B]%s" % (esc, len(raw), u16)


def cmd_dump(name: str):
    hit = find_file(name)
    if not hit:
        print("容器里找不到 %s" % name)
        return 1
    pak, idx, off, size = hit
    buf = read_payload(pak, off, size)
    if not buf:
        print("读取失败")
        return 1
    p = parse(buf)
    if not p:
        print("不是合法 IIDX")
        return 1
    secs, recs, pool = p
    print("%s  <- %s #%d  comp=%d decomp=%d" % (name, os.path.basename(pak), idx, size, len(buf)))
    print("sections: %s" % ", ".join("%s(%08X@%d)" % (s.name, s.hash, s.pool_off) for s in secs))
    print("records: %d  pool: %d bytes\n" % (len(recs), len(pool)))
    cur = None
    for r in recs:
        if r.section_hash != cur:
            cur = r.section_hash
            sn = next((s.name for s in secs if s.hash == cur), "?")
            print("[%s]" % sn)
        ordv = " #%d" % r.key if r.name_off == 0 else ""
        print("  %-16s%s key=%08X | %s" % (r.name, ordv, r.key, show_value(r.value)))
    return 0


def cmd_raw(name: str):
    hit = find_file(name)
    if not hit:
        print("找不到")
        return 1
    pak, idx, off, size = hit
    buf = read_payload(pak, off, size)
    for i in range(0, len(buf), 16):
        c = buf[i:i + 16]
        print("%06X  %-47s  %s" % (i, " ".join("%02x" % b for b in c),
                                   "".join(chr(b) if 32 <= b < 127 else "." for b in c)))
    return 0


def cmd_hash():
    """自检：库内所有 IIDX 块里，记录键/段名是否都能用 iidx_hash 复算。

    named 条目（`name_off != 0`）：key 必须 == iidx_hash(名字) | 0x80000000
    ordinal 条目（`name_off == 0`）：没有名字，key 是稀疏下标，只能校验 `id == key`
    """
    ok = bad = sec_ok = sec_bad = ord_ok = ord_bad = 0
    for pak, i, comp, dec, buf in iter_iidx():
        secs, recs, pool = parse(buf)
        for s in secs:
            if s.name is None:
                sec_bad += 1
            elif iidx_hash(s.name) == s.hash:
                sec_ok += 1
            else:
                sec_bad += 1
                print("段名不匹配 %r %08X != %08X" % (s.name, s.hash, iidx_hash(s.name)))
        for r in recs:
            if r.name_off == 0:
                if r.id == r.key:
                    ord_ok += 1
                else:
                    ord_bad += 1
                    if ord_bad < 10:
                        print("下标条目 id != key: %d != %d (%s#%d)"
                              % (r.id, r.key, pak, i))
                continue
            if r.name is None:
                bad += 1
                continue
            if key_hash(r.name) == r.key:
                ok += 1
            else:
                bad += 1
                if bad < 20:
                    print("键不匹配 %r %08X != %08X" % (r.name, r.key, key_hash(r.name)))
    print("段名  : %d 命中 / %d 失败" % (sec_ok, sec_bad))
    print("named : %d 命中 / %d 失败" % (ok, bad))
    print("下标  : %d 命中 / %d 失败" % (ord_ok, ord_bad))
    return 0 if bad == 0 and sec_bad == 0 and ord_bad == 0 else 2


def main() -> int:
    cmd = sys.argv[1] if len(sys.argv) > 1 else "list"
    if cmd == "list":
        cmd_list()
        return 0
    if cmd == "dump" and len(sys.argv) > 2:
        return cmd_dump(sys.argv[2])
    if cmd == "raw" and len(sys.argv) > 2:
        return cmd_raw(sys.argv[2])
    if cmd == "hash":
        return cmd_hash()
    print(__doc__)
    return 1


if __name__ == "__main__":
    sys.exit(main())

