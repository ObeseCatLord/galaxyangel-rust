#!/usr/bin/env python3
"""新增一条逆向结论。**子代理写回知识库必须用这个，不要直接改 TOML。**

用法：
    python tools/rev_add.py --va 0x4A1234 --module GA_chs_window.exe \\
        --name Scenario_HandleWait --kind function \\
        --summary "处理 \\Wait(n) 指令" \\
        --confidence confirmed --by rev-script \\
        --evidence "docs/08 §5" --notes "参数是 atof 秒数"

自动：
  - 校验 confidence / kind 取值
  - 查重（同一 VA+module 已存在则报错，防止矛盾结论）
  - 写审计历史
  - 同步回 reverse/symbols.toml
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rev_db  # noqa: E402


def parse_int(s: str) -> int:
    s = s.strip()
    return int(s, 16) if s.lower().startswith("0x") else int(s, 16)


def main() -> int:
    ap = argparse.ArgumentParser(description="新增逆向结论")
    ap.add_argument("--va", required=True, help="虚拟地址，如 0x41F390")
    ap.add_argument("--module", default="GA_chs_window.exe")
    ap.add_argument("--name")
    ap.add_argument("--kind", default="function")
    ap.add_argument("--summary")
    ap.add_argument("--confidence", default="probable")
    ap.add_argument("--by", required=True, help="谁逆向的")
    ap.add_argument("--at", help="验证时间，默认现在")
    ap.add_argument("--evidence", action="append", default=[])
    ap.add_argument("--notes")
    ap.add_argument("--calls", action="append", default=[], help="调用了谁（可多次）")
    ap.add_argument("--called-by", action="append", default=[], help="谁调用了它")
    ap.add_argument("--allow-dup", action="store_true", help="允许重复（谨慎）")
    args = ap.parse_args()

    try:
        va = parse_int(args.va)
    except ValueError:
        print(f"无效地址: {args.va}", file=sys.stderr)
        return 2

    conn = rev_db.connect()
    try:
        sid = rev_db.add_symbol(
            conn,
            va=va, module=args.module, name=args.name, kind=args.kind,
            summary=args.summary, confidence=args.confidence, by=args.by,
            at=args.at, evidence=args.evidence, notes=args.notes,
            calls=[parse_int(x) for x in args.calls],
            called_by=[parse_int(x) for x in args.called_by],
            allow_dup=args.allow_dup,
        )
    except ValueError as e:
        conn.close()
        print(f"❌ {e}", file=sys.stderr)
        if "已存在" in str(e):
            print("\n提示：查看现有记录 →python tools/rev_query.py {}".format(args.va),
                  file=sys.stderr)
            print("      修改现有记录 →python tools/rev_update.py --va {} --field ..."
                  .format(args.va), file=sys.stderr)
        return 1

    n = rev_db.write_toml(conn)
    conn.close()

    print(f"✅ 已新增 0x{va:08X} {args.name or ''}（id={sid}）")
    print(f"   已同步 {n} 条到 reverse/symbols.toml")
    print("   记得 git add reverse/symbols.toml")
    return 0


if __name__ == "__main__":
    sys.exit(main())
