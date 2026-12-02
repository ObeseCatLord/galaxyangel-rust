#!/usr/bin/env python3
"""逆向知识库：按地址 / 名字 / 关键词查询已确认的逆向结论（只读）。

用途：子代理动手逆向之前先查一次，避免重复劳动。

用法：
    python tools/rev_query.py 0x41F390          # 按地址查
    python tools/rev_query.py --name Scenario   # 按名字查（子串）
    python tools/rev_query.py --grep 跳转        # 全文搜索
    python tools/rev_query.py --list            # 列出全部
    python tools/rev_query.py --module GA       # 按模块过滤
    python tools/rev_query.py --confidence guess # 列出待确认的

数据源：reverse/symbols.toml
"""
from __future__ import annotations

import argparse
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB = ROOT / "reverse" / "symbols.toml"


def load() -> dict:
    if not DB.exists():
        print(f"知识库不存在: {DB}", file=sys.stderr)
        print("先运行 python tools/rev_extract.py 从文档抽取", file=sys.stderr)
        sys.exit(1)
    with DB.open("rb") as f:
        return tomllib.load(f)


def entries(db: dict) -> list[dict]:
    out = []
    for s in db.get("symbol", []):
        s.setdefault("kind", "function")
        out.append(s)
    for d in db.get("data", []):
        d.setdefault("kind", "data")
        out.append(d)
    return out


def fmt_text(e: dict) -> str:
    lines = []
    va = e.get("va")
    if isinstance(va, int):
        va = f"0x{va:08X}"
    lines.append(f"地址    : {va}")
    lines.append(f"名称    : {e.get('name', '?')}")
    lines.append(f"类型    : {e.get('kind', '?')}")
    lines.append(f"模块    : {e.get('module', '?')}")
    lines.append(f"可信度  : {e.get('confidence', '?')}")
    lines.append(f"验证者  : {e.get('verified_by', '?')}  @ {e.get('verified_at', '?')}")
    lines.append(f"摘要    : {e.get('summary', '')}")
    if e.get("count"):
        lines.append(f"元素数  : {e['count']} × {e.get('element', '?')}")
    ev = e.get("evidence") or []
    if ev:
        lines.append("证据    :")
        for x in ev:
            lines.append(f"          - {x}")
    rel = []
    for k in ("calls", "called_by", "related"):
        v = e.get(k) or []
        if v:
            rel.append(f"          {k}: " + ", ".join(
                f"0x{x:08X}" if isinstance(x, int) else str(x) for x in v))
    if rel:
        lines.append("关联    :")
        lines.extend(rel)
    notes = (e.get("notes") or "").strip()
    if notes:
        lines.append("备注    :")
        for ln in notes.splitlines():
            lines.append(f"          {ln}")
    return "\n".join(lines)


def main() -> int:
    ap = argparse.ArgumentParser(description="查询逆向知识库")
    ap.add_argument("va", nargs="?", help="地址，如 0x41F390")
    ap.add_argument("--name", help="按名字子串查")
    ap.add_argument("--grep", help="全文搜索（摘要/备注/名称）")
    ap.add_argument("--module", help="按模块过滤")
    ap.add_argument("--confidence", help="按可信度过滤 confirmed/probable/guess")
    ap.add_argument("--list", action="store_true", help="列出全部")
    ap.add_argument("--json", action="store_true", help="输出 JSON（便于程序消费）")
    args = ap.parse_args()

    db = load()
    all_ = entries(db)

    hits: list[dict] = []
    if args.va:
        try:
            want = int(args.va, 16) if args.va.lower().startswith("0x") else int(args.va, 16)
        except ValueError:
            print(f"无效地址: {args.va}", file=sys.stderr)
            return 2
        hits = [e for e in all_ if e.get("va") == want]
    else:
        hits = all_
        if args.name:
            n = args.name.lower()
            hits = [e for e in hits if n in str(e.get("name", "")).lower()]
        if args.module:
            m = args.module.lower()
            hits = [e for e in hits if m in str(e.get("module", "")).lower()]
        if args.confidence:
            c = args.confidence.lower()
            hits = [e for e in hits if str(e.get("confidence", "")).lower() == c]
        if args.grep:
            g = args.grep.lower()
            def blob(e: dict) -> str:
                parts = [str(e.get("name", "")), str(e.get("summary", "")),
                         str(e.get("notes", "")), str(e.get("kind", ""))]
                parts += [str(x) for x in (e.get("evidence") or [])]
                return " ".join(parts).lower()
            hits = [e for e in hits if g in blob(e)]

    if args.json:
        print(json.dumps(hits, ensure_ascii=False, indent=2, default=str))
        return 0

    if not hits:
        print("未找到匹配记录。")
        print("→ 说明还没逆向过，可以做。做完记得写回 reverse/symbols.toml")
        return 1

    print(f"找到 {len(hits)} 条记录\n")
    for i, e in enumerate(hits):
        if i:
            print("-" * 60)
        print(fmt_text(e))
    return 0


if __name__ == "__main__":
    sys.exit(main())
