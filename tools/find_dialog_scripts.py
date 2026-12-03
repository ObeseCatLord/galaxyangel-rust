#!/usr/bin/env python
r"""在容器里找「有对白」的 .scn 脚本，并把 hash 打出来。

# 为什么要这个

`--adv` 的 `FALLBACK = 0x3218027A` 那份脚本一启动就是 `End`（0 行台词），
所以想验证打字机就得先找到**真有 `@1(` 对话块**的脚本。

`.scn` 在容器里是 Z0 压缩的，直接搜字节搜不到 —— 必须先解压。

# 用法

```powershell
python tools\find_dialog_scripts.py           # 列前 20 个
python tools\find_dialog_scripts.py --limit 50
```
"""

import argparse
import struct
import sys
import zlib


def iidx_hash(s):
    """和 `fmt_tbl::iidx_hash` 一致（IIDX 用的那套，不小写化）。"""
    if isinstance(s, str):
        s = s.encode("gbk", "replace")
    v2 = 0
    v3 = 0
    for b in s:
        # IDA 的伪代码是 `v6 = *i` 且 `CHAR` 有符号，但这里的调用方
        # （资源名）都是 ASCII，符号扩展不影响结果
        v2 = (b + (v2 << 8)) & 0xFFFFFFFF
        v3 = (v3 + b) & 0xFFFFFFFF
        if v2 & 0xFF800000:
            v2 %= 0xFFF9D7
    return (v2 | (v3 << 24)) & 0xFFFFFFFF


def filehash(s):
    """和 `nametable::filehash` 一致（小写化）。"""
    return iidx_hash(s.lower())


def z0_decompress(d):
    """`Z0` 头 + raw deflate。"""
    if d[:2] != b"Z0":
        return None
    if len(d) < 10:
        return None
    orig_size = struct.unpack_from(">I", d, 2)[0]
    try:
        out = zlib.decompress(d[10:], -15)
    except zlib.error:
        return None
    if len(out) != orig_size:
        return None
    return out


def iter_entries():
    """产出 (paknum, hash, data)。"""
    sys.path.insert(0, "tools")
    import iidx_dump as I

    for pakname, idx, off, size, data in I.iter_iidx():
        pass
    # 用 nametable 的方式遍历所有 pak 的 IPF 条目
    import os

    dat = r"D:\ga\Dat"
    for paknum in range(0, 41):
        pak = os.path.join(dat, "gadat%03d.pak" % paknum)
        if not os.path.exists(pak):
            continue
        d = open(pak, "rb").read()
        if d[:4] != b"IPF ":
            continue
        n = struct.unpack_from("<I", d, 4)[0]
        vols = {}
        for i in range(n):
            h, raw_off, sz = struct.unpack_from("<III", d, 8 + i * 12)
            vol = raw_off >> 28
            o = raw_off & 0x0FFFFFFF
            if vol not in vols:
                p = os.path.join(dat, "gadat%03d.p%02d" % (paknum, vol))
                if not os.path.exists(p):
                    continue
                vols[vol] = open(p, "rb").read()
            buf = vols.get(vol)
            if buf is None or o + sz > len(buf):
                continue
            yield paknum, h, buf[o:o + sz]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--limit", type=int, default=20)
    args = ap.parse_args()

    found = []
    total_scn = 0
    for paknum, h, raw in iter_entries():
        d = z0_decompress(raw)
        if d is None:
            d = raw
        # .scn 是明文 GBK，有 @1( 就是对话块
        if b"@1(" not in d:
            continue
        total_scn += 1
        # 统计台词行数
        body = 0
        inside = False
        for line in d.split(b"\n"):
            s = line.strip()
            if s == b"@1(" or s.startswith(b"@1("):
                inside = True
                continue
            if s.startswith(b"@@)"):
                inside = False
                continue
            if inside and s and not s.startswith(b"\\"):
                body += 1
        if body > 0:
            found.append((paknum, h, body, len(d)))

    found.sort(key=lambda x: -x[2])
    print("含 `@1(` 的脚本: %d 个，其中有台词正文的: %d 个" % (total_scn, len(found)))
    print()
    print("台词行数最多的一批：")
    for paknum, h, body, size in found[: args.limit]:
        print("  hash=0x%08X  pak=%d  台词 %4d 行  %6d 字节" % (h, paknum, body, size))
    if found:
        print()
        print("建议用：")
        print("  cargo run --offline -p desktop -- --adv --script %08X" % found[0][1])


if __name__ == "__main__":
    main()
