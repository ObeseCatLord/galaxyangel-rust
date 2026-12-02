#!/usr/bin/env python3
"""标记一条逆向结论失效（**不删除**，保留追溯）。

用法：
    python tools/rev_retire.py --va 0x41F390 --by lead --reason "结论错误，见 docs/20"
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
    ap = argparse.ArgumentParser(description="标记结论失效")
    ap.add_argument("--va", required=True)
    ap.add_argument("--module", default="GA_chs_window.exe")
    ap.add_argument("--by", required=True)
    ap.add_argument("--reason", required=True)
    args = ap.parse_args()

    try:
        va = parse_int(args.va)
    except ValueError:
        print(f"无效地址: {args.va}", file=sys.stderr)
        return 2

    conn = rev_db.connect()
    try:
        rev_db.retire_symbol(conn, va=va, module=args.module,
                             by=args.by, reason=args.reason)
    except ValueError as e:
        conn.close()
        print(f"❌ {e}", file=sys.stderr)
        return 1
    n = rev_db.write_toml(conn)
    conn.close()

    print(f"✅ 已标记 0x{va:08X} 为 retired（不删除，可追溯）")
    print(f"   已同步 {n} 条到 reverse/symbols.toml")
    return 0


if __name__ == "__main__":
    sys.exit(main())
