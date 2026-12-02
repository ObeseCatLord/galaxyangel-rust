#!/usr/bin/env python3
"""修改一条逆向结论的某个字段。自动记录旧值到 history。

用法：
    python tools/rev_update.py --va 0x41F390 --field summary \\
        --value "新的说明" --by lead --reason "实测修正"

    # 标记结论被推翻
    python tools/rev_update.py --va 0x41F390 --field confidence \\
        --value refuted --by lead --reason "实测不成立，见 docs/20"
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rev_db  # noqa: E402


def parse_int(s: str) -> int:
    return int(s, 16) if s.lower().startswith("0x") else int(s, 16)


def main() -> int:
    ap = argparse.ArgumentParser(description="修改逆向结论")
    ap.add_argument("--va", required=True)
    ap.add_argument("--module", default="GA_chs_window.exe")
    ap.add_argument("--field", required=True,
                    choices=["name", "kind", "summary", "confidence",
                             "evidence", "notes", "calls", "called_by", "status"])
    ap.add_argument("--value", required=True, help="新值（evidence/calls 用逗号分隔）")
    ap.add_argument("--by", required=True)
    ap.add_argument("--reason")
    args = ap.parse_args()

    try:
        va = parse_int(args.va)
    except ValueError:
        print(f"无效地址: {args.va}", file=sys.stderr)
        return 2

    value = args.value
    if args.field in rev_db.JSON_FIELDS:
        parts = [p.strip() for p in value.split(",") if p.strip()]
        if args.field in ("calls", "called_by"):
            value = []
            for p in parts:
                try:
                    value.append(parse_int(p))
                except ValueError:
                    print(f"无效地址: {p}", file=sys.stderr)
                    return 2
        else:
            value = parts

    conn = rev_db.connect()
    try:
        changed = rev_db.update_symbol(
            conn, va=va, module=args.module, field=args.field,
            value=value, by=args.by, reason=args.reason)
    except ValueError as e:
        conn.close()
        print(f"❌ {e}", file=sys.stderr)
        return 1

    if not changed:
        conn.close()
        print("值未变化，无需修改。")
        return 0

    n = rev_db.write_toml(conn)
    conn.close()

    print(f"✅ 已更新 0x{va:08X} 的 {args.field}")
    print(f"   已同步 {n} 条到 reverse/symbols.toml")
    print("   记得 git add reverse/symbols.toml")
    return 0


if __name__ == "__main__":
    sys.exit(main())
