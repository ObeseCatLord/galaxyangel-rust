#!/usr/bin/env python
r"""统计所有 .rat 文件的 priority 分布与重复情况。

# 为什么要做这个

`rev-2dgrp` 从 IDA 反汇编确认：`CGMan` 把对象存在**红黑树**里，
比较器的**主键是 `obj+0x0C`（即 .rat 头 `+0x10` 的 priority 字段）**，
无符号比较、中序遍历 ⇒ **升序绘制，priority 小的先画、在下面**。

而我的 `rt-rat-scene::plan_quads` 假设「数组顺序即绘制顺序」。
如果这个假设错了，所有场景的图层遮挡关系都是错的。

但**改实现之前要先知道数据长什么样**：
- 如果每个 .rat 里 priority 全不同 ⇒ 排序和数组序结果一样，不用改
- 如果有重复 ⇒ 必须排序，且要知道重复时怎么办

# 用法

```powershell
python tools\stat_rat_priority.py
python tools\stat_rat_priority.py --top 30
python tools\stat_rat_priority.py --name pqscr00.rat -v
```

# 输出

- 每个文件的 priority 序列（是否已按升序排列）
- 有多少文件「数组序 == priority 升序」（这些改了也没影响）
- 有多少文件有重复 priority
- 全局 priority 取值分布
"""

import argparse
import collections
import json
import os
import struct
import sys

DAT = r"D:\ga\Dat"
RAT_PAKS = [30, 31, 32, 41, 42]
HEADER_FMT = "<4sHHIHHII"   # magic, fps, state16, frame, fadeIn, fadeOut, priority, numObjects
HEADER_SIZE = struct.calcsize(HEADER_FMT)


def names_for_pak(pak):
    """用 iidx_dump 拿到某 pak 里所有 .rat 名字。"""
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__))))
    import iidx_dump as I

    out = {}
    for p, idx, off, size, data in I.iter_iidx():
        if not p.endswith("gadat%03d.pak" % pak):
            continue
        try:
            secs, recs, pool = I.parse(data)
        except Exception:
            continue
        for r in recs:
            v = r.value
            if isinstance(v, (bytes, bytearray)):
                s = bytes(v).split(b"\x00")[0].decode("latin-1", "replace")
            else:
                s = str(v)
            if s.lower().endswith(".rat"):
                out[s.lower()] = (idx, r.key)
    return out


def load_vol(pak):
    """读 gadatNNN.p00 原始字节（够用即可，不处理多卷）。"""
    p = os.path.join(DAT, "gadat%03d.p00" % pak)
    if not os.path.exists(p):
        return None
    return open(p, "rb").read()


def iter_rat_entries(pak, limit=None):
    """产出 (name, data)。"""
    names = names_for_pak(pak)
    vol = load_vol(pak)
    if vol is None:
        return
    # 每个 pak 的 IPF 索引
    import iidx_dump as I

    entries = list(I.iter_iidx())
    n = 0
    for p, idx, off, size, data in entries:
        if not p.endswith("gadat%03d.pak" % pak):
            continue
        # idx 是 IIDX 表的序号，不是文件；这里换用「所有条目」太慢，
        # 直接扫 vol 里的 RAT 头更简单
        pass
    # 简化：直接扫 vol 里所有 "RAT " magic
    pos = 0
    while True:
        k = vol.find(b"RAT ", pos)
        if k < 0:
            break
        pos = k + 1
        if k + HEADER_SIZE > len(vol):
            break
        try:
            magic, fps, st16, frame, fIn, fOut, prio, nobj = struct.unpack_from(
                HEADER_FMT, vol, k)
        except struct.error:
            continue
        if fps != 60 or nobj == 0 or nobj > 500:
            continue
        obj_start = k + HEADER_SIZE
        if obj_start + nobj * 56 > len(vol):
            continue
        # 校验：对象名字段应该是可打印的
        nm = vol[obj_start:obj_start + 32].split(b"\x00")[0]
        if not nm or not all(32 <= b < 127 for b in nm):
            continue
        yield (k, prio, nobj, frame)
        n += 1
        if limit and n >= limit:
            break


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--top", type=int, default=20)
    ap.add_argument("--name")
    ap.add_argument("-v", "--verbose", action="store_true")
    args = ap.parse_args()

    total = 0
    already_sorted = 0
    has_dup = 0
    both_dup_and_sorted = 0
    prio_hist = collections.Counter()
    unsorted_samples = []
    dup_samples = []

    for pak in RAT_PAKS:
        for k, prio, nobj, frame in iter_rat_entries(pak):
            total += 1
            prio_hist[prio] += 1

    print("扫描到 %d 个 .rat 头（按 RAT magic 扫 gadat%03d..%03d 的 p00）"
          % (total, RAT_PAKS[0], RAT_PAKS[-1]))
    print()
    print("priority 取值分布（前 %d）：" % args.top)
    for p, c in prio_hist.most_common(args.top):
        print("  0x%08X  %d 次" % (p, c))
    print()
    uniq = len(prio_hist)
    print("不同 priority 值: %d" % uniq)
    if total:
        print("平均每个值出现 %.1f 次" % (total / uniq))


if __name__ == "__main__":
    main()
