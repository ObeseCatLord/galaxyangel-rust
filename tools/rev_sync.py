#!/usr/bin/env python3
"""同步：TOML 事实源 -> SQLite 查询索引（或反向导出）。

用法：
    python tools/rev_sync.py              # TOML -> SQLite（增量）
    python tools/rev_sync.py --rebuild    # 删库重建
    python tools/rev_sync.py --export     # SQLite -> TOML（写回 git 镜像）
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rev_db  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser(description="逆向知识库同步")
    ap.add_argument("--rebuild", action="store_true", help="删除数据库重建")
    ap.add_argument("--export", action="store_true", help="SQLite -> TOML")
    args = ap.parse_args()

    if args.export:
        conn = rev_db.connect()
        n = rev_db.write_toml(conn)
        conn.close()
        print(f"已导出 {n} 条到 {rev_db.TOML_PATH.relative_to(rev_db.ROOT)}")
        print("→ 记得 git add reverse/symbols.toml")
        return 0

    if args.rebuild and rev_db.DB_PATH.exists():
        rev_db.DB_PATH.unlink()
        for suffix in ("-wal", "-shm"):
            p = Path(str(rev_db.DB_PATH) + suffix)
            if p.exists():
                p.unlink()
        print("已删除旧数据库")

    conn = rev_db.connect()
    added, updated = rev_db.sync_toml_to_db(conn)
    total = conn.execute("SELECT COUNT(*) FROM symbol").fetchone()[0]
    conn.close()

    print(f"同步完成：新增 {added}，更新 {updated}，共 {total} 条")
    print(f"  源  : {rev_db.TOML_PATH.relative_to(rev_db.ROOT)}")
    print(f"  索引: {rev_db.DB_PATH.relative_to(rev_db.ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
