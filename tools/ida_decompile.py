#!/usr/bin/env python
"""在 IDA 里跑，把所有函数反编译成 C 伪代码。

# 为什么

`.asm` 只有汇编；Hex-Rays 伪代码的可读性高一个数量级：

```c
void __thiscall CDS::SetLastError(CDS *this, int a2)
{
  *((_DWORD *)this + 1) = a2;
}
```

IDA 9 的反编译器对 32 位 x86 可用（`hexx64.dll` 同时处理 32/64 位）。

# 跑法

```powershell
& 'D:\idapro91\ida.exe' -A -S"D:\ga_remake\tools\ida_decompile.py" "D:\ga\IksSnd.dll.i64"
```

输出 `reverse/ida_pseudo/<name>.c`（一个大文件，每个函数一段，带地址和签名）
以及 `<name>.index.json`（函数名 → 行号，便于定位）。

# 注意

- 耗时较长：约 **50~200 函数/分钟**。`Iks2DGrp`（2887 函数）约 15~30 分钟
- 失败函数（反编译不了）会写一行注释，不会中断
- 必须 `-A`（autonomous）
- **.i64 不能在 GUI 里同时打开**
"""

import json
import os
import sys
import time

import ida_funcs
import ida_hexrays
import ida_nalt
import idautils
import idc

OUT_DIR = r"D:\ga_remake\reverse\ida_pseudo"
ONLY = os.environ.get("IDA_DECOMPILE_ONLY", "").strip()  # 可选：只反编译名字含此串的


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    path = ida_nalt.get_input_file_path()
    stem = os.path.basename(path).replace(".dll", "").replace(".exe", "")
    out_c = os.path.join(OUT_DIR, stem + ".c")
    out_idx = os.path.join(OUT_DIR, stem + ".index.json")

    if not ida_hexrays.init_hexrays_plugin():
        print("[ida_decompile] 反编译器不可用，放弃")
        idc.qexit(1)
        return

    funcs = list(idautils.Functions())
    total = len(funcs)
    print(f"[ida_decompile] {stem}: {total} 个函数")

    index = {}
    ok = 0
    fail = 0
    line_no = 0
    t0 = time.time()

    with open(out_c, "w", encoding="utf-8") as fh:
        for i, ea in enumerate(funcs):
            f = ida_funcs.get_func(ea)
            if not f:
                continue
            name = idc.get_func_name(ea) or f"sub_{ea:X}"
            if ONLY and ONLY.lower() not in name.lower():
                continue

            header = (f"\n/* ===== {name} ===== */\n"
                      f"/* {f.start_ea:08X}..{f.end_ea:08X}  {f.end_ea - f.start_ea} B */\n")
            index[name] = {"ea": f.start_ea, "end": f.end_ea, "line": line_no + 2}

            try:
                cf = ida_hexrays.decompile(ea)
                text = str(cf) if cf else "/* 反编译返回空 */\n"
                ok += 1
            except Exception as e:  # noqa: BLE001
                text = f"/* 反编译失败：{e} */\n"
                fail += 1

            block = header + text
            fh.write(block)
            line_no += block.count("\n")

            if (i + 1) % 200 == 0:
                el = time.time() - t0
                print(f"[ida_decompile] {i+1}/{total}  {el:.0f}s  "
                      f"ok={ok} fail={fail}")

    with open(out_idx, "w", encoding="utf-8") as fh:
        json.dump(index, fh, ensure_ascii=False, indent=0)

    el = time.time() - t0
    size = os.path.getsize(out_c)
    print(f"[ida_decompile] 完成 {stem}: ok={ok} fail={fail} "
          f"{el:.0f}s  {size:,} B -> {out_c}")
    idc.qexit(0)


if __name__ == "__main__":
    main()
