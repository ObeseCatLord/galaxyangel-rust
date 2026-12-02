#!/usr/bin/env python3
"""从 reverse/symbols.toml 生成派生物（只读源，不写 IDA）。

生成：
  docs/INDEX-逆向索引.md      —— 人读的总表
  reverse/idb_annotate.py     —— IDA 里手动运行的注释脚本

用法：python tools/rev_gen.py
"""
from __future__ import annotations

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB = ROOT / "reverse" / "symbols.toml"
IDX = ROOT / "docs" / "INDEX-逆向索引.md"
IDA_SCRIPT = ROOT / "reverse" / "idb_annotate.py"

CONF_MARK = {"confirmed": "✅", "probable": "🔶", "guess": "❓"}


def load_entries() -> list[dict]:
    with DB.open("rb") as f:
        db = tomllib.load(f)
    out = []
    for s in db.get("symbol", []):
        s.setdefault("kind", "function")
        out.append(s)
    for d in db.get("data", []):
        d.setdefault("kind", "data")
        out.append(d)
    out.sort(key=lambda e: (e.get("module", ""), e.get("va", 0)))
    return out


def gen_index(entries: list[dict]) -> None:
    lines = [
        "# 逆向索引（自动生成，勿手改）",
        "",
        "> 由 `tools/rev_gen.py` 从 `reverse/symbols.toml` 生成。",
        "> 查询用 `python tools/rev_query.py <地址|--grep 关键词>`。",
        "",
        f"共 **{len(entries)}** 条记录。",
        "",
        "| 地址 | 名称 | 类型 | 摘要 | 状态 | 验证者 | 详见 |",
        "|---|---|---|---|---|---|---|",
    ]
    for e in entries:
        va = f"`0x{e['va']:08X}`"
        mark = CONF_MARK.get(e.get("confidence", ""), "?")
        ev = e.get("evidence") or []
        ev_s = ev[0] if ev else ""
        summary = str(e.get("summary", "")).replace("|", "\\|")
        lines.append(
            f"| {va} | `{e.get('name','?')}` | {e.get('kind','?')} | {summary} "
            f"| {mark} | {e.get('verified_by','?')} | {ev_s} |"
        )
    lines.append("")
    lines.append("## 状态图例")
    lines.append("")
    lines.append("- ✅ `confirmed`：有 VA 证据且有数据验证")
    lines.append("- 🔶 `probable`：有 VA 证据但未充分验证")
    lines.append("- ❓ `guess`：推测，**使用前必须复验**")
    IDX.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"生成 {IDX.relative_to(ROOT)}（{len(entries)} 条）")


def gen_ida_script(entries: list[dict]) -> None:
    head = '''"""在 IDA 里手动运行：给已逆向的地址打名字和注释。

⚠ 这是**生成物**，不要手改。改 reverse/symbols.toml 后重新生成。

用法（在 IDA 的 File > Script file 里选这个，或在 IDAPython 控制台 exec）：
    exec(open(r"D:\\ga_remake\\reverse\\idb_annotate.py", encoding="utf-8").read())

只读 symbols.toml 的导出结果，**不会**修改 symbols.toml。
"""
import ida_name
import ida_bytes

'''
    lines = [head, "NAMES = {"]
    for e in entries:
        if e.get("kind") not in ("function", "data"):
            continue
        name = e.get("name")
        if not name:
            continue
        lines.append(f"    0x{e['va']:08X}: {name!r},")
    lines.append("}")
    lines.append("")
    lines.append("COMMENTS = {")
    for e in entries:
        name = e.get("name", "?")
        summary = e.get("summary", "")
        ev = (e.get("evidence") or [""])[0]
        conf = e.get("confidence", "")
        who = e.get("verified_by", "?")
        txt = f"{name} | {summary} | [{conf} by {who}] {ev}"
        lines.append(f"    0x{e['va']:08X}: {txt!r},")
    lines.append("}")
    lines.append("""
def apply():
    n_ok = 0
    for va, name in NAMES.items():
        try:
            if ida_name.set_name(va, name, ida_name.SN_NOCHECK | ida_name.SN_FORCE):
                n_ok += 1
        except Exception as ex:
            print(f"set_name 0x{va:X} 失败: {ex}")
    c_ok = 0
    for va, cmt in COMMENTS.items():
        try:
            if ida_bytes.set_cmt(va, cmt, False):
                c_ok += 1
        except Exception as ex:
            print(f"set_cmt 0x{va:X} 失败: {ex}")
    print(f"已命名 {n_ok}/{len(NAMES)}，已注释 {c_ok}/{len(COMMENTS)}")


apply()
""")
    IDA_SCRIPT.write_text("\n".join(lines), encoding="utf-8")
    print(f"生成 {IDA_SCRIPT.relative_to(ROOT)}")


def main() -> int:
    if not DB.exists():
        print(f"知识库不存在: {DB}", file=sys.stderr)
        return 1
    entries = load_entries()
    gen_index(entries)
    gen_ida_script(entries)
    return 0


if __name__ == "__main__":
    sys.exit(main())
