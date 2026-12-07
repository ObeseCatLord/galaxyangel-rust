#!/usr/bin/env python
r"""查 Iks 引擎二进制的函数索引 —— 快速、省上下文、适合子代理。

# 数据从哪来

`tools/ida_dump.py` 在 IDA 里跑一次，导出 JSON 到 `target/ida_index/<name>.json`：

```json
{"file": "...", "funcs": [{name, ea, end, size, type, calls[]}],
 "exports": [{ord, ea, name}], "imports": [{module, ea, name}]}
```

有 JSON 时**只用 JSON**（毫秒级、精确地址）；没有就退回解析 `.asm`。

已有索引：`Iks2DGrp`(2887 函数) `Iks3DGrp` `IksBase` `IksApp` `IksSnd`

# 类别名

`2d`=Iks2DGrp  `3d`=Iks3DGrp  `base`=IksBase  `app`=IksApp  `snd`=IksSnd  `exe`=GA_chs_window

# 用法

```powershell
$env:PYTHONIOENCODING='utf-8'

python tools\asm_query.py --list              # 有哪些
python tools\asm_query.py 2d overview         # 一屏看全貌
python tools\asm_query.py 2d classes          # C++ 类一览（按方法数排）
python tools\asm_query.py 2d class CGMan      # 某个类的全部方法
python tools\asm_query.py 2d sigs -g Render   # 按名字找
python tools\asm_query.py 2d fn Render        # 看反汇编
python tools\asm_query.py 2d callers Render   # 谁调它
python tools\asm_query.py 2d callees CGMan    # 它调谁
python tools\asm_query.py 2d imports          # 依赖
python tools\asm_query.py 2d big -n 20        # 最大的函数
python tools\asm_query.py 2d grep 0x1234      # 全文搜
```

所有命令都支持 `--json`，输出结构化结果，省 token。
"""

import argparse
import json
import os
import re
import sys

DATADIR = r"D:\ga"
INDEX_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                         "target", "ida_index")
PSEUDO_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                          "reverse", "ida_pseudo")

ALIAS = {
    "2d": "Iks2DGrp", "3d": "Iks3DGrp", "base": "IksBase",
    "app": "IksApp", "snd": "IksSnd", "exe": "GA_chs_window",
}


def resolve_index(name):
    key = name.lower().replace(".dll", "").replace(".exe", "")
    key = ALIAS.get(key, key)
    for cand in (key, key.capitalize()):
        p = os.path.join(INDEX_DIR, cand + ".json")
        if os.path.exists(p):
            return p
    for f in os.listdir(INDEX_DIR) if os.path.isdir(INDEX_DIR) else []:
        if f.lower().startswith(key.lower()) and f.endswith(".json"):
            return os.path.join(INDEX_DIR, f)
    return None


def resolve_asm(name):
    stem = ALIAS.get(name.lower(), name)
    for suffix in (".dll.asm", ".exe.asm", ".asm"):
        p = os.path.join(DATADIR, stem + suffix)
        if os.path.exists(p):
            return p
    return None


# ------------------------------------------------------------------ 签名美化


def demangle(name):
    """MSVC 修饰名 → `Cls::method`。够看即可，不追求完美。"""
    if not name.startswith("?"):
        return name
    # ??0Cls / ??1Cls 构造析构
    m = re.match(r"^\?\?([0-9A-Z])([^@]+)@", name)
    if m:
        kind, cls = m.group(1), m.group(2)
        if kind == "0":
            return f"{cls}::{cls}"
        if kind == "1":
            return f"{cls}::~{cls}"
        return f"{cls}::op{kind}"
    m = re.match(r"^\?([^@]+)@([^@]+)@", name)
    if m:
        fn, cls = m.group(1), m.group(2)
        if fn == cls:
            return f"{cls}::{cls}"
        return f"{cls}::{fn}"
    return name


def signature(rec):
    """把 IDA 的 type 压成 `Cls::fn(argtypes)`。"""
    t = rec.get("type")
    if t:
        t = t.strip()
        # `int __thiscall CGMan::Render(CGMan *__hidden this, int)`
        t = t.replace("__hidden this", "").replace(" *", "*")
        t = re.sub(r"\s*,\s*\)", ")", t)
        t = re.sub(r"\(\s*,", "(", t)
        t = re.sub(r"\s+", " ", t)
        return t
    return demangle(rec["name"])


def class_of(rec):
    n = rec["name"]
    m = re.match(r"^\?\?[0-9A-Z]([^@]+)@", n)
    if m:
        return m.group(1)
    m = re.match(r"^\?([^@]+)@([^@]+)@", n)
    if m:
        return m.group(2)
    return None


# ------------------------------------------------------------------ 数据源


class Index:
    def __init__(self, name):
        self.name = name
        self.json_path = resolve_index(name)
        self.asm_path = resolve_asm(name)
        stem = os.path.basename(self.json_path or self.asm_path or name)
        stem = stem.replace(".json", "").replace(".dll.asm", "").replace(".exe.asm", "")
        self.pseudo_path = os.path.join(PSEUDO_DIR, stem + ".c")
        self.pseudo_idx = os.path.join(PSEUDO_DIR, stem + ".index.json")
        if not os.path.exists(self.pseudo_path):
            self.pseudo_path = None
            self.pseudo_idx = None
        self.data = None
        if self.json_path:
            with open(self.json_path, "r", encoding="utf-8") as f:
                self.data = json.load(f)
            self.file = self.data.get("file", "?")
        elif self.asm_path:
            self.file = self.asm_path
        else:
            raise SystemExit(f"没有 {name!r} 的数据。可用：{available()}")

    # ---- 伪代码

    def pseudo(self, rec, limit=None):
        """按地址从 .c 里抠出某函数的伪代码。"""
        if not self.pseudo_path:
            return None
        # 优先按地址定位（index.json 里有 ea -> line）
        line = None
        try:
            with open(self.pseudo_idx, "r", encoding="utf-8") as f:
                pidx = json.load(f)
            for nm, info in pidx.items():
                if info.get("ea") == rec["ea"]:
                    line = info.get("line")
                    break
        except (OSError, ValueError):
            pidx = None
        if line is None:
            return None
        out = []
        with open(self.pseudo_path, "r", encoding="utf-8") as f:
            for i, raw in enumerate(f):
                if i < line:
                    continue
                # 下一个函数段就停
                if i > line and raw.startswith("/* ===== "):
                    break
                out.append(raw.rstrip("\n"))
                if limit and len(out) >= limit:
                    out.append("  …")
                    break
        return "\n".join(out)

    # ---- 统一访问

    def funcs(self):
        if self.data:
            return self.data["funcs"]
        return parse_asm_funcs(self.asm_path)

    def exports(self):
        if self.data:
            return self.data["exports"]
        return []

    def imports(self):
        if self.data:
            return self.data["imports"]
        return []

    def find(self, needle):
        needle = str(needle).strip()
        recs = self.funcs()
        # 地址
        try:
            want = int(needle, 16)
            hit = [r for r in recs if r["ea"] <= want < r.get("end", r["ea"] + 1)]
            if hit:
                return hit
        except ValueError:
            pass
        g = needle.lower()
        exact = [r for r in recs if r["name"].lower() == g]
        if exact:
            return exact
        # 名字 / 去修饰名 / 类型
        return [r for r in recs
                if g in r["name"].lower()
                or g in demangle(r["name"]).lower()
                or (r.get("type") and g in r["type"].lower())]


def parse_asm_funcs(path):
    """无 JSON 时的兜底：从 .asm 抽函数（地址可能缺）。"""
    recs = []
    cur = None
    last_addr = None
    label_re = re.compile(r"^(?:loc_|sub_|off_|j_)?([0-9A-Fa-f]{8})(?::|\s)")
    with open(path, "r", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\n")
            m = label_re.match(line)
            addr = int(m.group(1), 16) if m else None
            if addr is not None:
                last_addr = addr
            s = line.strip()
            m = re.match(r"^(\S+)\s+proc\s+(?:near|far)", s, re.I)
            if m:
                cur = {"name": m.group(1), "ea": addr or last_addr or 0,
                       "end": None, "size": 0, "type": None, "calls": []}
                recs.append(cur)
                continue
            if re.match(r"^\S+\s+endp", s, re.I):
                if cur and addr:
                    cur["end"] = addr
                    cur["size"] = addr - cur["ea"]
                cur = None
                continue
            if cur is not None and addr is not None:
                cur["end"] = addr
                cur["size"] = addr - cur["ea"]
                m = re.search(r"\bcall\s+(\S+)", line)
                if m:
                    cur["calls"].append(0)
    return recs


def available():
    out = []
    if os.path.isdir(INDEX_DIR):
        for f in sorted(os.listdir(INDEX_DIR)):
            if f.endswith(".json"):
                out.append(f[:-5] + "(索引)")
    for f in sorted(os.listdir(DATADIR)):
        if f.endswith(".asm"):
            out.append(f[:-4].replace(".dll", "").replace(".exe", "") + "(asm)")
    return out


# ------------------------------------------------------------------ 子命令


def out(rows, as_json, summary=None):
    if as_json:
        print(json.dumps(rows, ensure_ascii=False, indent=1))
        return
    for r in rows:
        print(r)
    if summary:
        print(summary)


def cmd_overview(ix, args):
    funcs = ix.funcs()
    exp = ix.exports()
    imp = ix.imports()
    total = sum(f["size"] for f in funcs)
    rows = [
        f"文件    {os.path.basename(ix.file)}",
        f"函数    {len(funcs)} 个，代码 {total:,} B",
        f"导出    {len(exp)} 个",
        f"导入    {len(imp)} 个",
    ]
    if imp:
        mods = {}
        for i in imp:
            mods[i["module"]] = mods.get(i["module"], 0) + 1
        rows.append("")
        rows.append("依赖模块：")
        for m, c in sorted(mods.items(), key=lambda kv: -kv[1]):
            rows.append(f"  {m:<20} {c:4d}")
    # 类一览
    classes = {}
    for f in funcs:
        c = class_of(f)
        if c:
            classes[c] = classes.get(c, 0) + 1
    if classes:
        rows.append("")
        rows.append(f"C++ 类 {len(classes)} 个（按方法数）：")
        for c, n in sorted(classes.items(), key=lambda kv: -kv[1])[:10]:
            rows.append(f"  {c:<24} {n:4d} 方法")
    rows.append("")
    rows.append("最大函数：")
    for f in sorted(funcs, key=lambda x: -x["size"])[:8]:
        rows.append(f"  {f['ea']:08X}  {f['size']:5d} B  {signature(f)[:70]}")
    out(rows, args.json)


def cmd_classes(ix, args):
    funcs = ix.funcs()
    classes = {}
    for f in funcs:
        c = class_of(f)
        if c:
            classes.setdefault(c, []).append(f)
    rows = []
    for c, ms in sorted(classes.items(), key=lambda kv: -len(kv[1])):
        if args.grep and args.grep.lower() not in c.lower():
            continue
        size = sum(m["size"] for m in ms)
        rows.append({"class": c, "methods": len(ms), "size": size})
    if args.json:
        out(rows, True)
        return
    for r in rows[: args.n]:
        print(f"  {r['class']:<24} {r['methods']:4d} 方法  {r['size']:6d} B")
    print(f"共 {len(rows)} 个类")


def cmd_class(ix, args):
    if not args.target:
        raise SystemExit("class 需要类名")
    g = args.target.lower()
    funcs = ix.funcs()
    hits = [f for f in funcs if (class_of(f) or "").lower() == g]
    if not hits:
        hits = [f for f in funcs if g in (class_of(f) or "").lower()]
    if not hits:
        raise SystemExit(f"找不到类：{args.target}")
    hits.sort(key=lambda f: f["ea"])
    if args.json:
        out([{"ea": f["ea"], "sig": signature(f), "calls": len(f["calls"])} for f in hits], True)
        return
    cls = class_of(hits[0])
    print(f"{cls}  {len(hits)} 个方法")
    for f in hits:
        print(f"  {f['ea']:08X}  {f['size']:5d} B  {signature(f)}")


def cmd_sigs(ix, args):
    funcs = ix.funcs()
    rows = []
    for f in funcs:
        if args.grep:
            g = args.grep.lower()
            if g not in f["name"].lower() and g not in demangle(f["name"]).lower() \
                    and not (f.get("type") and g in f["type"].lower()):
                continue
        rows.append({"ea": f["ea"], "size": f["size"], "sig": signature(f)})
    rows.sort(key=lambda r: r["ea"])
    if args.json:
        out(rows[: args.n], True)
        return
    for r in rows[: args.n]:
        print(f"  {r['ea']:08X}  {r['size']:5d} B  {r['sig']}")
    print(f"共 {len(rows)} 个" + (f"（显示 {args.n}）" if len(rows) > args.n else ""))


def cmd_fn(ix, args):
    if not args.target:
        raise SystemExit("fn 需要函数名或地址")
    hits = ix.find(args.target)
    if not hits:
        raise SystemExit(f"找不到：{args.target}")
    f = hits[0]
    callees = [{"ea": c, "sig": ix_by_ea(ix, c)} for c in f["calls"][:60]]
    callers = []
    want = f["ea"]
    for other in ix.funcs():
        if want in other["calls"]:
            callers.append({"ea": other["ea"], "sig": signature(other)})
    info = {"ea": f["ea"], "size": f["size"], "sig": signature(f),
            "callees": callees, "callers": callers}
    if args.json:
        out(info, True)
        return
    print(signature(f))
    print(f"  {f['ea']:08X}  {f['size']} B")
    if callers:
        print(f"  被调用 {len(callers)} 处：" + ", ".join(c["sig"] for c in callers[:10]))
    if callees:
        print(f"  调用 {len(callees)} 处：")
        for c in callees[:25]:
            print(f"    → {c['ea']:08X}  {c['sig']}")
    print()

    # 默认看伪代码，--asm 看汇编
    if args.asm:
        if ix.asm_path:
            show_asm(ix.asm_path, f["ea"], args.limit or 40, name=f["name"])
        return
    code = ix.pseudo(f, limit=args.limit)
    if code:
        for line in code.splitlines():
            if line.startswith("/* ===== ") or line.startswith("/* ") and " B */" in line:
                continue
            print(f"  {line}")
    elif ix.asm_path:
        print("  （没有伪代码，以下是汇编）")
        show_asm(ix.asm_path, f["ea"], args.limit or 40, name=f["name"])


def ix_by_ea(ix, ea):
    for f in ix.funcs():
        if f["ea"] == ea:
            return demangle(f["name"])
    return f"sub_{ea:X}"


def show_asm(path, start, limit, name=None):
    """从 .asm 里取某地址附近的指令。

    `.asm` 是 MASM 源格式：`sub_XXXXXXXX proc near` 带地址，
    但 C++ 修饰名（`?Foo@Cls@@...`）的 proc 标签**不带地址**，
    所以按地址找会落空。这时退回按名字找。
    """
    label_re = re.compile(r"^(?:loc_|sub_|off_|j_)?([0-9A-Fa-f]{8})(?::|\s)")
    # 先试按地址
    found = _scan_asm(path, label_re, start=start, limit=limit)
    if found:
        return found
    if name:
        return _scan_asm(path, label_re, name=name, limit=limit)
    return []


def _scan_asm(path, label_re, start=None, name=None, limit=40):
    printing = False
    n = 0
    printed = []
    with open(path, "r", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\n")
            if not printing and name:
                if re.match(r"^\s*" + re.escape(name) + r"\s+proc\b", line):
                    printing = True
                    print(f"  --  {line.strip()}")
                continue
            m = label_re.match(line)
            addr = int(m.group(1), 16) if m else None
            if not printing and start is not None and addr == start:
                printing = True
            if printing:
                s = line.strip()
                if not s or s.startswith(";"):
                    continue
                a = f"{addr:08X}" if addr is not None else "        "
                printed.append(f"  {a}  {s}")
                n += 1
                if n >= limit:
                    break
    for p in printed:
        print(p)
    return printed


def cmd_callers(ix, args):
    if not args.target:
        raise SystemExit("callers 需要函数名")
    hits = ix.find(args.target)
    if not hits:
        raise SystemExit(f"找不到：{args.target}")
    want = {f["ea"] for f in hits}
    rows = []
    for f in ix.funcs():
        if want & set(f["calls"]):
            rows.append({"caller": signature(f), "ea": f["ea"]})
    if args.json:
        out(rows, True)
        return
    for r in rows:
        print(f"  {r['ea']:08X}  {r['caller']}")
    print(f"共 {len(rows)} 个调用者")


def cmd_callees(ix, args):
    if not args.target:
        raise SystemExit("callees 需要函数名")
    hits = ix.find(args.target)
    if not hits:
        raise SystemExit(f"找不到：{args.target}")
    f = hits[0]
    rows = [{"ea": c, "sig": ix_by_ea(ix, c)} for c in f["calls"]]
    if args.json:
        out(rows, True)
        return
    print(signature(f))
    for r in rows:
        print(f"  {r['ea']:08X}  {r['sig']}")
    print(f"共 {len(rows)} 处调用")


def cmd_exports(ix, args):
    exp = ix.exports()
    rows = []
    for e in sorted(exp, key=lambda x: x["ea"]):
        if args.grep and args.grep.lower() not in e["name"].lower():
            continue
        rows.append({"ea": e["ea"], "name": demangle(e["name"]), "ord": e["ord"]})
    if args.json:
        out(rows, True)
        return
    for r in rows[: args.n]:
        print(f"  {r['ea']:08X}  [{r['ord']:3d}]  {r['name']}")
    print(f"共 {len(rows)} 个导出")


def cmd_imports(ix, args):
    imp = ix.imports()
    rows = [i for i in imp
            if not args.grep or args.grep.lower() in i["name"].lower()
            or args.grep.lower() in i["module"].lower()]
    if args.json:
        out(rows[: args.n], True)
        return
    mod = None
    for i in sorted(rows, key=lambda x: (x["module"], x["name"])):
        if i["module"] != mod:
            mod = i["module"]
            print(f"--- {mod} ---")
        print(f"    {demangle(i['name'])}")
    print(f"共 {len(rows)} 个导入")


def cmd_big(ix, args):
    funcs = sorted(ix.funcs(), key=lambda f: -f["size"])
    rows = [{"ea": f["ea"], "size": f["size"], "sig": signature(f)} for f in funcs[: args.n]]
    if args.json:
        out(rows, True)
        return
    for r in rows:
        print(f"  {r['ea']:08X}  {r['size']:6d} B  {r['sig']}")


def cmd_grep(ix, args):
    if not ix.asm_path:
        raise SystemExit("grep 需要 .asm")
    pat = (args.target or args.grep or "").lower()
    if not pat:
        raise SystemExit("grep 需要模式")
    label_re = re.compile(r"^(?:loc_|sub_|off_|j_)?([0-9A-Fa-f]{8})(?::|\s)")
    n = 0
    with open(ix.asm_path, "r", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\n")
            if pat in line.lower():
                m = label_re.match(line)
                a = f"{int(m.group(1),16):08X}" if m else "        "
                print(f"  {a}  {line.strip()}")
                n += 1
                if n >= args.n:
                    break
    print(f"共 {n} 处")


def main():
    ap = argparse.ArgumentParser(description="查 Iks 引擎函数索引（无 IDA 实例依赖）")
    ap.add_argument("db", nargs="?", help="2d/3d/base/app/snd/exe")
    ap.add_argument("cmd", nargs="?", default="overview", choices=[
        "overview", "classes", "class", "sigs", "fn", "callers", "callees",
        "exports", "imports", "big", "grep",
    ])
    ap.add_argument("target", nargs="?", help="函数名/类名/地址/模式")
    ap.add_argument("-g", "--grep", help="过滤")
    ap.add_argument("-n", "--n", type=int, default=40, help="条数上限")
    ap.add_argument("--limit", type=int, help="反汇编行数")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--asm", action="store_true", help="fn 看汇编而非伪代码")
    ap.add_argument("--list", action="store_true")
    args = ap.parse_args()

    if args.list or not args.db:
        print("可用数据：")
        for a in available():
            print(f"  {a}")
        return

    ix = Index(args.db)
    {
        "overview": cmd_overview, "classes": cmd_classes, "class": cmd_class,
        "sigs": cmd_sigs, "fn": cmd_fn, "callers": cmd_callers,
        "callees": cmd_callees, "exports": cmd_exports, "imports": cmd_imports,
        "big": cmd_big, "grep": cmd_grep,
    }[args.cmd](ix, args)


if __name__ == "__main__":
    main()
