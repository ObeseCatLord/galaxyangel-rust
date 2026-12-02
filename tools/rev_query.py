#!/usr/bin/env python3
"""查询逆向知识库（只读）。**逆向动手前必须先跑这个。**

用法：
    python tools/rev_query.py 0x41F390           # 按地址
    python tools/rev_query.py --name Scenario    # 按名字子串
    python tools/rev_query.py --grep 跳转         # 全文搜索
    python tools/rev_query.py --list             # 列出全部
    python tools/rev_query.py --module GA        # 按模块
    python tools/rev_query.py --confidence guess  # 待确认的
    python tools/rev_query.py --stale            # 超过 30 天未复验
    python tools/rev_query.py --callers 0x41F390 # 谁调用了它
    python tools/rev_query.py --callees 0x41F390 # 它调用了谁
    python tools/rev_query.py --why 0x41F390     # 完整历史
    python tools/rev_query.py --json             # 输出 JSON

数据源：reverse/rev.db（由 rev_sync.py 从 symbols.toml 建）
若数据库不存在会自动从 TOML 同步。
"""
from __future__ import annotations

import argparse
import json
import sqlite3
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rev_db  # noqa: E402


def parse_int(s: str) -> int:
    return int(s, 16) if s.lower().startswith("0x") else int(s, 16)


def ensure_db() -> sqlite3.Connection:
    conn = rev_db.connect()
    n = conn.execute("SELECT COUNT(*) FROM symbol").fetchone()[0]
    if n == 0:
        rev_db.sync_toml_to_db(conn)
    return conn


def not_found(va: int | None = None) -> int:
    if va is not None:
        print(f"未找到 0x{va:08X} 的记录。")
    else:
        print("未找到匹配记录。")
    print()
    print("→ 说明还没逆向过，可以做。做完务必写回：")
    print("  python tools/rev_add.py --va 0x... --module GA_chs_window.exe \\")
    print("      --name <名字> --kind function --summary \"...\" \\")
    print("      --confidence confirmed --by <你的名字> --evidence \"docs/xx §n\"")
    return 1


def main() -> int:
    ap = argparse.ArgumentParser(description="查询逆向知识库")
    ap.add_argument("va", nargs="?", help="地址")
    ap.add_argument("--name", help="名字子串")
    ap.add_argument("--grep", help="全文搜索")
    ap.add_argument("--module", help="模块过滤")
    ap.add_argument("--confidence", help="可信度过滤")
    ap.add_argument("--list", action="store_true", help="列出全部")
    ap.add_argument("--stale", action="store_true", help="30 天内未复验的")
    ap.add_argument("--callers", help="谁调用了这个地址")
    ap.add_argument("--callees", help="这个地址调用了谁")
    ap.add_argument("--why", help="看某地址的完整变更历史")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--all-status", action="store_true", help="含 retired/refuted")
    args = ap.parse_args()

    conn = ensure_db()

    # —— 历史 ——
    if args.why:
        va = parse_int(args.why)
        rows = conn.execute(
            """SELECT h.*, s.name, s.va FROM history h
               JOIN symbol s ON s.id = h.symbol_id
               WHERE s.va = ? ORDER BY h.id""", (va,)).fetchall()
        if not rows:
            conn.close()
            return not_found(va)
        print(f"0x{va:08X} 的变更历史（{len(rows)} 条）\n")
        for r in rows:
            print(f"[{r['changed_at']}] {r['action']}  by {r['changed_by']}")
            if r["field"]:
                print(f"    {r['field']}: {r['old_value']} → {r['new_value']}")
            if r["reason"]:
                print(f"    理由: {r['reason']}")
        conn.close()
        return 0

    # —— 调用图 ——
    if args.callers or args.callees:
        va = parse_int(args.callers or args.callees)
        if args.callers:
            rows = conn.execute(
                "SELECT * FROM symbol WHERE status='active' AND calls LIKE ?",
                (f"%{va}%",)).fetchall()
            label = f"调用了 0x{va:08X} 的函数"
        else:
            rows = conn.execute(
                "SELECT * FROM symbol WHERE va = ?", (va,)).fetchall()
            label = f"0x{va:08X} 调用了"
        if not rows:
            conn.close()
            return not_found(va)
        if args.callees:
            d = rev_db.row_to_dict(rows[0])
            print(f"0x{va:08X} 调用了 {len(d['calls'])} 个已知符号：")
            for c in d["calls"]:
                r = conn.execute("SELECT name,summary FROM symbol WHERE va=?",
                                 (c,)).fetchone()
                nm = f"{r['name']} — {r['summary']}" if r else "（未收录）"
                print(f"  0x{c:08X}  {nm}")
        else:
            print(f"{label}（{len(rows)} 个）：")
            for r in rows:
                d = rev_db.row_to_dict(r)
                print(f"  0x{d['va']:08X}  {d['name']} — {d['summary']}")
        conn.close()
        return 0

    # —— 常规查询 ——
    sql = "SELECT * FROM symbol WHERE 1=1"
    params: list = []
    if not args.all_status:
        sql += " AND status = 'active'"
    if args.va:
        sql += " AND va = ?"
        params.append(parse_int(args.va))
    if args.name:
        sql += " AND name LIKE ?"
        params.append(f"%{args.name}%")
    if args.module:
        sql += " AND module LIKE ?"
        params.append(f"%{args.module}%")
    if args.confidence:
        sql += " AND confidence = ?"
        params.append(args.confidence)
    if args.stale:
        sql += " AND verified_at < date('now', '-30 days')"
    if args.grep:
        sql += (" AND (name LIKE ? OR summary LIKE ? OR notes LIKE ?"
                " OR evidence LIKE ?)")
        params += [f"%{args.grep}%"] * 4
    sql += " ORDER BY va"

    rows = conn.execute(sql, params).fetchall()
    conn.close()

    if not rows:
        return not_found(parse_int(args.va) if args.va else None)

    out = [rev_db.row_to_dict(r) for r in rows]
    if args.json:
        print(json.dumps(out, ensure_ascii=False, indent=2, default=str))
        return 0

    if len(out) == 1:
        print(rev_db.fmt_text(out[0]))
        return 0

    print(f"找到 {len(out)} 条记录\n")
    for i, d in enumerate(out):
        if i:
            print("-" * 62)
        print(rev_db.fmt_text(d))
    return 0


if __name__ == "__main__":
    sys.exit(main())
