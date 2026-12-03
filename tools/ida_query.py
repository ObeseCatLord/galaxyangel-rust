#!/usr/bin/env python
"""用 idalib 离线查询 IDA 数据库，不受 MCP 单实例限制。

# 为什么需要这个

IDA MCP 只能同时连一个实例，所以当项目里有 6 个二进制
（exe + Iks2DGrp / Iks3DGrp / IksBase / IksApp / IksSnd）时，
多个子代理会挤在同一个实例上，分析错文件。

`idalib` 是 IDA 9 的官方 Python 库，能**在进程内按需加载任意 .i64**，
不占用 GUI 实例，也不互斥。

# 用法

```powershell
$env:IDADIR='D:\idapro91'
$env:PYTHONPATH='D:\idapro91\idalib\python'
$env:PATH='D:\idapro91;' + $env:PATH

python tools\ida_query.py IksSnd funcs
python tools\ida_query.py IksSnd exports
python tools\ida_query.py IksSnd imports
python tools\ida_query.py IksSnd strings --min 4
python tools\ida_query.py IksSnd xrefs 0x10001234
python tools\ida_query.py IksSnd disasm 0x10001234 --count 40
python tools\ida_query.py IksSnd decompile 0x10001234
python tools\ida_query.py IksSnd func --name CGMan_Render
python tools\ida_query.py IksSnd callgraph 0x10001234 --depth 2
python tools\ida_query.py IksSnd eval "print(hex(idc.get_imagebase()))"
```

`eval` 是逃生舱：给一段 Python，直接跑，`print` 的输出会返回。
脚本里可以直接用 `idc / idautils / ida_funcs / ida_bytes / ida_name / ...`。

# 注意

- 加载 .i64 会被 IDA 加锁，**别和已打开的 GUI 实例用同一个库**
  （GUI 里打开的那个 .i64 正被占用）。要么先关 GUI 里那个，
  要么让脚本自己从原始 DLL 新建库（见 `--rebuild`）。
- 加载耗时 2~10 秒，批量查询时尽量一个进程里做完（用 `eval` 写脚本）。
"""

import argparse
import os
import sys

IDAPRO = r"D:\idapro91"
DATADIR = r"D:\ga"


def bootstrap():
    """设置 idalib 需要的环境变量，然后导入。"""
    os.environ.setdefault("IDADIR", IDAPRO)
    sys.path.insert(0, os.path.join(IDAPRO, "idalib", "python"))
    if IDAPRO not in os.environ.get("PATH", ""):
        os.environ["PATH"] = IDAPRO + os.pathsep + os.environ.get("PATH", "")
    import idapro  # noqa: F401  (必须在使用 ida_* 模块之前导入)

    return idapro


def resolve_db(name):
    """把 `IksSnd` / `IksSnd.dll` / 完整路径 归一成 .i64 路径。"""
    if name.endswith(".i64"):
        return name
    if name.endswith(".dll") or name.endswith(".exe"):
        return os.path.join(DATADIR, name + ".i64")
    for cand in (name + ".dll.i64", name + ".exe.i64", name):
        p = os.path.join(DATADIR, cand)
        if os.path.exists(p):
            return p
    raise SystemExit(f"找不到数据库：{name}（试过 {DATADIR}）")


def open_db(path):
    import idapro

    if not os.path.exists(path):
        # 没有库就从原始二进制新建（-B 那次生成的）
        raw = path.replace(".i64", "")
        if not os.path.exists(raw):
            raise SystemExit(f"既没有 .i64 也没有原始文件：{path}")
        print(f"[ida_query] 新建数据库 {path} …", file=sys.stderr)
        idapro.open_database(raw, run_auto_analysis=True)
    else:
        print(f"[ida_query] 打开 {path} …", file=sys.stderr)
        idapro.open_database(path, run_auto_analysis=False)
    import ida_nalt

    print(f"[ida_query] 已连上：{ida_nalt.get_input_file_path()}", file=sys.stderr)


def hexs(v):
    return f"0x{v:X}" if isinstance(v, int) else str(v)


# ------------------------------------------------------------------ 子命令


def cmd_funcs(args):
    import ida_funcs
    import idautils

    rows = []
    for ea in idautils.Functions():
        f = ida_funcs.get_func(ea)
        if not f:
            continue
        rows.append((ea, f.end_ea - f.start_ea))
    rows.sort(key=lambda t: -t[1])
    print(f"共 {len(rows)} 个函数")
    limit = args.limit or 40
    for ea, size in rows[:limit]:
        import idc

        print(f"  {hexs(ea):>12}  {size:6d} B  {idc.get_func_name(ea)}")
    if len(rows) > limit:
        print(f"  …（还有 {len(rows)-limit} 个，用 --limit 调整）")


def cmd_exports(args):
    import idautils

    n = 0
    for idx, ordn, ea, name in idautils.Entries():
        print(f"  [{ordn:>4}] {hexs(ea):>12}  {name}")
        n += 1
    print(f"共 {n} 个导出")


def cmd_imports(args):
    import ida_nalt
    import idaapi
    import idc

    qty = idaapi.get_import_module_qty()
    total = 0
    for i in range(qty):
        mod = idaapi.get_import_module_name(i)
        print(f"--- {mod} ---")
        cnt = [0]

        def cb(ea, name, ordinal):
            print(f"  {hexs(ea):>12}  {name or ordinal}")
            cnt[0] += 1
            return True

        idaapi.enum_import_names(i, cb)
        total += cnt[0]
    print(f"共 {total} 个导入")


def cmd_strings(args):
    import idautils

    n = 0
    for s in idautils.Strings():
        if s is None:
            continue
        txt = str(s)
        if args.min and len(txt) < args.min:
            continue
        if args.grep and args.grep.lower() not in txt.lower():
            continue
        print(f"  {hexs(s.ea):>12}  {txt!r}")
        n += 1
        if args.limit and n >= args.limit:
            break
    print(f"共 {n} 条")


def cmd_xrefs(args):
    import ida_funcs
    import idautils
    import idc

    ea = int(args.addr, 0)
    print(f"=== XrefsTo {hexs(ea)} ===")
    for x in idautils.XrefsTo(ea):
        f = ida_funcs.get_func(x.frm)
        nm = idc.get_func_name(f.start_ea) if f else "?"
        print(f"  {hexs(x.frm):>12}  type={x.type:<3}  in {nm}")
    print(f"=== XrefsFrom {hexs(ea)} ===")
    for x in idautils.XrefsFrom(ea, 0):
        f = ida_funcs.get_func(x.to)
        nm = idc.get_func_name(f.start_ea) if f else "?"
        print(f"  {hexs(x.to):>12}  type={x.type:<3}  in {nm}")


def cmd_disasm(args):
    import idc

    ea = int(args.addr, 0)
    for _ in range(args.count or 30):
        print(f"  {hexs(ea):>12}  {idc.generate_disasm_line(ea, 0)}")
        nxt = idc.next_head(ea)
        if nxt <= ea:
            break
        ea = nxt


def cmd_decompile(args):
    import ida_hexrays
    import idaapi

    ea = int(args.addr, 0)
    if not ida_hexrays.init_hexrays_plugin():
        raise SystemExit("Hex-Rays 反编译器不可用")
    try:
        cf = ida_hexrays.decompile(ea)
    except Exception as e:  # noqa: BLE001
        raise SystemExit(f"反编译失败：{e}") from e
    print(cf)


def cmd_func(args):
    import ida_funcs
    import idautils
    import idc

    ea = None
    if args.addr:
        ea = int(args.addr, 0)
    elif args.name:
        for a in idautils.Functions():
            if args.name.lower() in idc.get_func_name(a).lower():
                ea = a
                break
        if ea is None:
            raise SystemExit(f"找不到名字含 {args.name!r} 的函数")
    f = ida_funcs.get_func(ea)
    if not f:
        raise SystemExit(f"{hexs(ea)} 不在任何函数内")
    print(f"{idc.get_func_name(f.start_ea)}  {hexs(f.start_ea)}..{hexs(f.end_ea)}"
          f"  {f.end_ea - f.start_ea} B")
    cur = f.start_ea
    while cur < f.end_ea:
        print(f"  {hexs(cur):>12}  {idc.generate_disasm_line(cur, 0)}")
        nxt = idc.next_head(cur)
        if nxt <= cur:
            break
        cur = nxt


def cmd_callgraph(args):
    """从某函数向下看调用图（BFS，限定深度）。"""
    import collections

    import ida_funcs
    import idautils
    import idc

    root = int(args.addr, 0)
    depth_max = args.depth or 2
    seen = set()
    q = collections.deque([(root, 0)])
    while q:
        ea, d = q.popleft()
        f = ida_funcs.get_func(ea)
        if not f or f.start_ea in seen:
            continue
        seen.add(f.start_ea)
        print(f"{'  '*d}{idc.get_func_name(f.start_ea)}  {hexs(f.start_ea)}"
              f"  {f.end_ea - f.start_ea} B")
        if d >= depth_max:
            continue
        cur = f.start_ea
        while cur < f.end_ea:
            for tgt in idautils.CodeRefsFrom(cur, 0):
                tf = ida_funcs.get_func(tgt)
                if tf and tf.start_ea not in seen:
                    q.append((tf.start_ea, d + 1))
            nxt = idc.next_head(cur)
            if nxt <= cur:
                break
            cur = nxt
    print(f"共 {len(seen)} 个函数")


def cmd_eval(args):
    """逃生舱：跑一段 Python。"""
    g = {"__name__": "__main__"}
    for mod in (
        "idc",
        "idautils",
        "ida_funcs",
        "ida_bytes",
        "ida_name",
        "ida_nalt",
        "ida_segment",
        "ida_entry",
        "ida_hexrays",
        "ida_typeinf",
        "ida_xref",
    ):
        try:
            g[mod] = __import__(mod)
        except ImportError:
            pass
    exec(args.code, g)  # noqa: S102  (这是设计好的逃生舱)


def main():
    ap = argparse.ArgumentParser(description="idalib 离线查询")
    ap.add_argument("db", help="数据库名（IksSnd / IksSnd.dll / 路径）")
    ap.add_argument("cmd", choices=[
        "funcs", "exports", "imports", "strings", "xrefs",
        "disasm", "decompile", "func", "callgraph", "eval",
    ])
    ap.add_argument("addr", nargs="?", help="地址（0x…）")
    ap.add_argument("--name", help="func 子命令：按名字找")
    ap.add_argument("--count", type=int, default=30, help="disasm 行数")
    ap.add_argument("--limit", type=int, help="结果上限")
    ap.add_argument("--min", type=int, help="strings 最短长度")
    ap.add_argument("--grep", help="strings 过滤")
    ap.add_argument("--depth", type=int, default=2, help="callgraph 深度")
    ap.add_argument("--code", help="eval 子命令：Python 代码（也可用位置参数）")
    args = ap.parse_args()

    if args.cmd == "eval":
        args.code = args.code or args.addr
        if not args.code:
            raise SystemExit("eval 需要代码：ida_query.py DB eval \"print(...)\"")

    bootstrap()
    open_db(resolve_db(args.db))

    {
        "funcs": cmd_funcs,
        "exports": cmd_exports,
        "imports": cmd_imports,
        "strings": cmd_strings,
        "xrefs": cmd_xrefs,
        "disasm": cmd_disasm,
        "decompile": cmd_decompile,
        "func": cmd_func,
        "callgraph": cmd_callgraph,
        "eval": cmd_eval,
    }[args.cmd](args)


if __name__ == "__main__":
    main()
