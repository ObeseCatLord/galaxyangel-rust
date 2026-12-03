#!/usr/bin/env python
"""在 IDA 里跑，把函数/符号索引 dump 成 JSON。

# 为什么需要

`ida -A -B` 生成的 `.asm` 是 MASM 源格式，**地址藏在标签名里**
（`sub_62041090 proc near`）。但 C++ 修饰名函数（`?SetLastError@CDS@@ABEXH@Z`）
的标签里没有地址，导致一半函数拿不到地址。

这个脚本用 IDA 的 API 直接导出 `{name, ea, end, size, type, exported, calls}`，
彻底解决地址问题。

# 跑法（每个二进制一次，约 10~60 秒）

```powershell
$env:PATH='D:\idapro91;'+$env:PATH
& 'D:\idapro91\ida.exe' -A -S"D:\ga_remake\tools\ida_dump.py" "D:\ga\IksSnd.dll.i64"
```

输出到 `D:\ga_remake\target\ida_index\<binary>.json`。

# 注意

- 必须用 `-A`（autonomous），否则会停下来问问题
- 跑完 IDA 会自己退出
- **如果该 .i64 正在 GUI 里打开着，会失败**，先关掉
"""

import json
import os
import sys

import ida_funcs
import ida_nalt
import idautils
import idc

OUT_DIR = r"D:\ga_remake\target\ida_index"


def try_(fn, *a, **kw):
    try:
        return fn(*a, **kw)
    except Exception:  # noqa: BLE001
        return kw.get("default")


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    path = ida_nalt.get_input_file_path()
    stem = os.path.basename(path).replace(".dll", "").replace(".exe", "")
    out = os.path.join(OUT_DIR, stem + ".json")

    funcs = []
    for ea in idautils.Functions():
        f = ida_funcs.get_func(ea)
        if not f:
            continue
        name = idc.get_func_name(ea) or f"sub_{ea:X}"
        # 类型签名（如果 IDA 有）
        typ = try_(idc.get_type, ea, default=None)
        # 调用目标
        calls = []
        cur = f.start_ea
        seen = set()
        while cur < f.end_ea:
            for tgt in idautils.CodeRefsFrom(cur, 0):
                tf = ida_funcs.get_func(tgt)
                if not tf:
                    continue
                # 跳过函数内部的跳转目标（那是基本块，不是调用）
                if f.start_ea <= tf.start_ea < f.end_ea:
                    continue
                if tf.start_ea not in seen:
                    seen.add(tf.start_ea)
                    calls.append(tf.start_ea)
            nxt = idc.next_head(cur)
            if nxt <= cur:
                break
            cur = nxt
        funcs.append({
            "name": name,
            "ea": f.start_ea,
            "end": f.end_ea,
            "size": f.end_ea - f.start_ea,
            "type": typ,
            "calls": calls,
            "flags": f.flags,
        })

    # 导出
    exports = []
    for _idx, ordn, ea, name in idautils.Entries():
        exports.append({"ord": ordn, "ea": ea, "name": name})

    # 导入
    imports = []
    try:
        import idaapi

        for i in range(idaapi.get_import_module_qty()):
            mod = idaapi.get_import_module_name(i) or "?"

            def cb(ea, name, ordinal, _mod=mod):
                imports.append({"module": _mod, "ea": ea,
                                "name": name or f"ord_{ordinal}"})
                return True

            idaapi.enum_import_names(i, cb)
    except Exception:  # noqa: BLE001
        pass

    data = {"file": path, "funcs": funcs, "exports": exports, "imports": imports}
    with open(out, "w", encoding="utf-8") as fh:
        json.dump(data, fh, ensure_ascii=False)
    print(f"[ida_dump] {stem}: {len(funcs)} 函数, {len(exports)} 导出, "
          f"{len(imports)} 导入 -> {out}")


if __name__ == "__main__":
    main()
    idc.qexit(0)
