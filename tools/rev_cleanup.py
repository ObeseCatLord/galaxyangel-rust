#!/usr/bin/env python3
"""开发期维护：清理指定模块的测试记录。

用法：python tools/rev_cleanup.py --module TEST.exe
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rev_db  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description="清理测试记录")
    ap.add_argument("--module", required=True)
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    conn = rev_db.connect()
    ids = [r[0] for r in conn.execute(
        "SELECT id FROM symbol WHERE module = ?", (args.module,)).fetchall()]
    if not ids:
        conn.close()
        print(f"没有 module={args.module} 的记录")
        return 0

    print(f"将删除 {len(ids)} 条 module={args.module} 的记录")
    if args.dry_run:
        conn.close()
        return 0

    marks = ",".join("?" * len(ids))
    conn.execute(f"DELETE FROM history WHERE symbol_id IN ({marks})", ids)
    conn.execute(f"DELETE FROM symbol WHERE id IN ({marks})", ids)
    conn.commit()
    n = rev_db.write_toml(conn)
    conn.close()
    print(f"清理完成，剩余 {n} 条")
    return 0


if __name__ == "__main__":
    sys.exit(main())
