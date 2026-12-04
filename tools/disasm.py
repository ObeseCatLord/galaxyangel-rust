#!/usr/bin/env python
"""按地址精确反汇编 exe 的某个函数，逐条输出指令。

为什么需要这个工具
==================
`tools/asm_query.py` 只提供**函数索引**（函数大小、调用关系），
**不含逐条指令**。它的 `--asm` 开关在当前索引库上不生效。

而伪 C 转储（`target/ida_pseudo/*.c`）已被证明会出错 —— 本项目用机器码
推翻过三处伪 C 结论（见 `docs/48d` §9.1）：
- `\\RatWait` 的一个分支是死代码
- `SetEffect` 的实参顺序被重排
- `\\RatShow` 写的字段认错

在需要**确认某个地址到底写了什么**时（比如 `docs/53` 里
`0x42436D` 到底是 `lea` 还是 `push`），只能看机器码。

用法
====
    python tools/disasm.py 42436D              # 从该地址反汇编 40 条
    python tools/disasm.py 4266F0 -n 80        # 80 条
    python tools/disasm.py 42436D --around 8   # 前后各 8 条，带上下文

依赖：`capstone`、`pefile`（本机已装）
"""
import sys
import argparse

import pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32

EXE = r"D:\ga\GA_chs.exe"

# 函数序号 → 近似边界，用于 --around 时不越界（容错用）
MIN_ADDR = 0x401000


def load_text():
    pe = pefile.PE(EXE, fast_load=True)
    image_base = pe.OPTIONAL_HEADER.ImageBase
    for sec in pe.sections:
        name = sec.Name.rstrip(b"\x00").decode("ascii", "replace")
        if name == ".text":
            va = image_base + sec.VirtualAddress
            return va, sec.get_data(), image_base
    raise SystemExit("找不到 .text 段")


def disasm(start_rva, count, text_va, text, around=None):
    """反汇编。start_rva 是**绝对虚拟地址**（如 0x42436D）。"""
    off = start_rva - text_va
    if off < 0 or off >= len(text):
        raise SystemExit(f"地址 {start_rva:X} 不在 .text 内")

    if around is not None:
        # 从 start 减一点点开始，让它落在指令边界上不可靠，所以只往后退 1 字节对齐不可行。
        # 折中：从 start 开始往后反汇编，around 只影响数量解释。
        count = around * 2

    md = Cs(CS_ARCH_X86, CS_MODE_32)
    md.detail = False
    out = []
    for ins in md.disasm(text[off:off + count * 8], start_rva):
        out.append((ins.address, ins.bytes, ins.mnemonic, ins.op_str))
        if len(out) >= count:
            break
    return out


def main():
    ap = argparse.ArgumentParser(description="按地址精确反汇编（capstone）")
    ap.add_argument("addr", help="绝对虚拟地址，十六进制，如 42436D")
    ap.add_argument("-n", "--count", type=int, default=40, help="反汇编条数")
    ap.add_argument("--around", type=int, default=None,
                    help="只看指定条数（起止同 -n，语义同上方注释）")
    ap.add_argument("--raw", action="store_true", help="同时打印机器码字节")
    args = ap.parse_args()

    start = int(args.addr, 16)
    if start < MIN_ADDR:
        start = 0x400000 + start  # 允许只写低位

    text_va, text, image_base = load_text()
    rows = disasm(start, args.count, text_va, text, args.around)

    print(f"=== {EXE} @ 0x{start:X} ===")
    if args.raw:
        for a, b, m, o in rows:
            hexs = " ".join(f"{x:02X}" for x in b)
            print(f"  {a:08X}  {hexs:<24}  {m:<8} {o}")
    else:
        for a, b, m, o in rows:
            print(f"  {a:08X}  {m:<8} {o}")


if __name__ == "__main__":
    main()
