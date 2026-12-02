#!/usr/bin/env python3
"""逆向知识库核心模块：SQLite schema、TOML 同步、查询。

被 rev_query / rev_add / rev_update / rev_retire / rev_sync 共用。
只依赖 Python 标准库。

设计（详见 docs/19-知识库架构v2.md）：
    reverse/symbols.toml   ← git 跟踪的事实源（可 diff/review）
    reverse/rev.db         ← SQLite 查询索引（本地生成，.gitignore）
    两者由本模块保持同步。
"""
from __future__ import annotations

import json
import sqlite3
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB_PATH = ROOT / "reverse" / "rev.db"
TOML_PATH = ROOT / "reverse" / "symbols.toml"

VALID_CONFIDENCE = {"confirmed", "probable", "guess", "refuted"}
VALID_KIND = {"function", "data", "pointer_array", "string", "string_table",
              "byte_array", "struct", "const"}
JSON_FIELDS = {"evidence", "calls", "called_by"}

SCHEMA = """
PRAGMA journal_mode=WAL;

CREATE TABLE IF NOT EXISTS symbol (
    id           INTEGER PRIMARY KEY,
    va           INTEGER NOT NULL,
    module       TEXT    NOT NULL DEFAULT '',
    name         TEXT,
    kind         TEXT,
    summary      TEXT,
    confidence   TEXT,
    verified_by  TEXT,
    verified_at  TEXT,
    evidence     TEXT,
    notes        TEXT,
    calls        TEXT,
    called_by    TEXT,
    status       TEXT NOT NULL DEFAULT 'active',
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    UNIQUE(va, module)
);

CREATE TABLE IF NOT EXISTS history (
    id          INTEGER PRIMARY KEY,
    symbol_id   INTEGER REFERENCES symbol(id),
    action      TEXT NOT NULL,
    field       TEXT,
    old_value   TEXT,
    new_value   TEXT,
    changed_by  TEXT,
    changed_at  TEXT NOT NULL,
    reason      TEXT
);

CREATE INDEX IF NOT EXISTS idx_symbol_va     ON symbol(va);
CREATE INDEX IF NOT EXISTS idx_symbol_name   ON symbol(name);
CREATE INDEX IF NOT EXISTS idx_symbol_module ON symbol(module);
CREATE INDEX IF NOT EXISTS idx_history_sym   ON history(symbol_id);
"""


def now() -> str:
    return datetime.now(timezone.utc).astimezone().strftime("%Y-%m-%dT%H:%M:%S%z")


def connect(create: bool = True) -> sqlite3.Connection:
    if not DB_PATH.exists() and not create:
        raise FileNotFoundError(
            f"知识库未建：{DB_PATH}\n先跑 python tools/rev_sync.py")
    DB_PATH.parent.mkdir(parents=True, exist_ok=True)
    conn = sqlite3.connect(DB_PATH)
    conn.row_factory = sqlite3.Row
    conn.executescript(SCHEMA)
    return conn


# ---------------------------------------------------------------- TOML 读写

def load_toml() -> dict:
    if not TOML_PATH.exists():
        return {"symbol": [], "data": []}
    with TOML_PATH.open("rb") as f:
        return tomllib.load(f)


def toml_entries(db_dict: dict) -> list[dict]:
    """把 TOML 的 symbol + data 合并成统一记录列表。"""
    out = []
    for key, default_kind in (("symbol", "function"), ("data", "data")):
        for e in db_dict.get(key, []):
            r = dict(e)
            r.setdefault("kind", default_kind)
            r.setdefault("module", "")
            out.append(r)
    return out


def write_toml(conn: sqlite3.Connection) -> int:
    """把 SQLite 里的 active 记录写回 TOML（生成 git 镜像）。"""
    rows = conn.execute(
        "SELECT * FROM symbol WHERE status = 'active' ORDER BY module, va"
    ).fetchall()

    lines = [
        "# 逆向知识库 —— 单一事实源",
        "#",
        "# ⚠ 本文件由 tools/rev_sync.py --export 从 reverse/rev.db 生成。",
        "# 不要手改；改用工具写入：",
        "#   python tools/rev_add.py    --va 0x... --name ... --summary ...",
        "#   python tools/rev_update.py --va 0x... --field ... --value ...",
        "#   python tools/rev_retire.py --va 0x... --reason ...",
        "# 查询：python tools/rev_query.py 0x... | --grep 关键词 | --list",
        "",
        "# 字段：va / module / name / kind / summary / confidence",
        "#       verified_by / verified_at / evidence / notes / calls / called_by",
        "",
    ]

    sym_count = 0
    data_count = 0
    for r in rows:
        kind = r["kind"] or "function"
        table = "data" if kind in ("data", "pointer_array", "string",
                                   "string_table", "byte_array", "struct") else "symbol"
        if table == "symbol":
            sym_count += 1
        else:
            data_count += 1

        lines.append(f"[[{table}]]")
        lines.append(f"va = 0x{r['va']:X}")
        if r["module"]:
            lines.append(f"module = {r['module']!r}")
        if r["name"]:
            lines.append(f"name = {r['name']!r}")
        lines.append(f"kind = {kind!r}")
        if r["summary"]:
            lines.append(f"summary = {r['summary']!r}")
        if r["confidence"]:
            lines.append(f"confidence = {r['confidence']!r}")
        if r["verified_by"]:
            lines.append(f"verified_by = {r['verified_by']!r}")
        if r["verified_at"]:
            lines.append(f"verified_at = {r['verified_at']!r}")
        for jf in ("evidence", "calls", "called_by"):
            raw = r[jf]
            if not raw:
                continue
            vals = json.loads(raw)
            if not vals:
                continue
            rendered = ", ".join(
                f"0x{v:X}" if isinstance(v, int) else repr(v) for v in vals)
            lines.append(f"{jf} = [{rendered}]")
        if r["notes"]:
            # 用 TOML 的**字面量**多行字符串 ''' ... '''：
            # 内容原样保留，反斜杠和引号都不需要转义。
            # 用 """ 的话，notes 里的 \SceneChg( 这种反斜杠会被当成转义符，解析失败。
            lines.append("notes = '''")
            for ln in str(r["notes"]).rstrip().splitlines():
                lines.append(ln)
            lines.append("'''")
        lines.append("")

    lines.insert(6, f"# 共 {sym_count} 个 symbol + {data_count} 个 data")
    TOML_PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(rows)


def sync_toml_to_db(conn: sqlite3.Connection) -> tuple[int, int]:
    """把 TOML 全量同步进 SQLite。返回 (新增, 更新)。"""
    entries = toml_entries(load_toml())
    added = updated = 0
    ts = now()
    for e in entries:
        va = e.get("va")
        if not isinstance(va, int):
            print(f"跳过无效 va: {e}", file=sys.stderr)
            continue
        module = e.get("module", "") or ""
        row = conn.execute(
            "SELECT * FROM symbol WHERE va = ? AND module = ?", (va, module)
        ).fetchone()

        def pack(v) -> str | None:
            return json.dumps(v, ensure_ascii=False) if v is not None else None

        vals = {
            "name": e.get("name"),
            "kind": e.get("kind"),
            "summary": e.get("summary"),
            "confidence": e.get("confidence"),
            "verified_by": e.get("verified_by"),
            "verified_at": e.get("verified_at"),
            "evidence": pack(e.get("evidence")),
            "notes": e.get("notes"),
            "calls": pack(e.get("calls")),
            "called_by": pack(e.get("called_by")),
        }
        if row is None:
            conn.execute(
                """INSERT INTO symbol
                   (va, module, name, kind, summary, confidence, verified_by,
                    verified_at, evidence, notes, calls, called_by,
                    status, created_at, updated_at)
                   VALUES (?,?,?,?,?,?,?,?,?,?,?,?, 'active', ?, ?)""",
                (va, module, vals["name"], vals["kind"], vals["summary"],
                 vals["confidence"], vals["verified_by"], vals["verified_at"],
                 vals["evidence"], vals["notes"], vals["calls"],
                 vals["called_by"], ts, ts),
            )
            sid = conn.execute("SELECT last_insert_rowid()").fetchone()[0]
            conn.execute(
                """INSERT INTO history
                   (symbol_id, action, changed_by, changed_at, reason)
                   VALUES (?, 'add', 'rev_sync', ?, 'TOML 同步')""",
                (sid, ts),
            )
            added += 1
        else:
            changed = {k: v for k, v in vals.items() if v != row[k]}
            if changed:
                sets = ", ".join(f"{k} = ?" for k in changed)
                conn.execute(
                    f"UPDATE symbol SET {sets}, updated_at = ? WHERE id = ?",
                    (*changed.values(), ts, row["id"]),
                )
                for k, v in changed.items():
                    conn.execute(
                        """INSERT INTO history
                           (symbol_id, action, field, old_value, new_value,
                            changed_by, changed_at, reason)
                           VALUES (?, 'update', ?, ?, ?, 'rev_sync', ?, 'TOML 同步')""",
                        (row["id"], k, row[k], v, ts),
                    )
                updated += 1
    conn.commit()
    return added, updated


# ---------------------------------------------------------------- 写入口

def add_symbol(conn: sqlite3.Connection, *, va: int, module: str,
               name: str | None, kind: str, summary: str | None,
               confidence: str, by: str, at: str | None = None,
               evidence: list[str] | None = None, notes: str | None = None,
               calls: list[int] | None = None,
               called_by: list[int] | None = None,
               allow_dup: bool = False) -> int:
    """新增一条记录。已存在且 allow_dup=False 时报错。"""
    if confidence not in VALID_CONFIDENCE:
        raise ValueError(f"无效 confidence: {confidence}（可选 {VALID_CONFIDENCE}）")
    if kind not in VALID_KIND:
        raise ValueError(f"无效 kind: {kind}（可选 {VALID_KIND}）")

    row = conn.execute(
        "SELECT id, confidence, name FROM symbol WHERE va = ? AND module = ?",
        (va, module)).fetchone()
    if row is not None and not allow_dup:
        raise ValueError(
            f"记录已存在：0x{va:08X} ({row['name']}, {row['confidence']})\n"
            f"→ 用 rev_update.py 修改，或用 rev_add.py --allow-dup 强制新增")

    ts = now()
    conn.execute(
        """INSERT INTO symbol
           (va, module, name, kind, summary, confidence, verified_by,
            verified_at, evidence, notes, calls, called_by,
            status, created_at, updated_at)
           VALUES (?,?,?,?,?,?,?,?,?,?,?,?, 'active', ?, ?)""",
        (va, module, name, kind, summary, confidence, by, at or ts,
         json.dumps(evidence or [], ensure_ascii=False), notes,
         json.dumps(calls or []), json.dumps(called_by or []), ts, ts),
    )
    sid = conn.execute("SELECT last_insert_rowid()").fetchone()[0]
    conn.execute(
        """INSERT INTO history
           (symbol_id, action, changed_by, changed_at, reason)
           VALUES (?, 'add', ?, ?, ?)""",
        (sid, by, ts, summary),
    )
    conn.commit()
    return sid


def update_symbol(conn: sqlite3.Connection, *, va: int, module: str,
                  field: str, value, by: str, reason: str | None) -> bool:
    """修改单个字段。记录旧值到 history。"""
    if field not in ("name", "kind", "summary", "confidence", "evidence",
                     "notes", "calls", "called_by", "status"):
        raise ValueError(f"不可改的字段: {field}")
    row = conn.execute(
        "SELECT * FROM symbol WHERE va = ? AND module = ?", (va, module)).fetchone()
    if row is None:
        raise ValueError(f"记录不存在：0x{va:08X}")

    if field == "confidence" and value not in VALID_CONFIDENCE:
        raise ValueError(f"无效 confidence: {value}")

    stored = json.dumps(value, ensure_ascii=False) if field in JSON_FIELDS else value
    old = row[field]
    if stored == old:
        return False

    ts = now()
    conn.execute(
        f"UPDATE symbol SET {field} = ?, updated_at = ? WHERE id = ?",
        (stored, ts, row["id"]),
    )
    conn.execute(
        """INSERT INTO history
           (symbol_id, action, field, old_value, new_value, changed_by,
            changed_at, reason)
           VALUES (?, 'update', ?, ?, ?, ?, ?, ?)""",
        (row["id"], field, old, stored, by, ts, reason),
    )
    conn.commit()
    return True


def retire_symbol(conn: sqlite3.Connection, *, va: int, module: str,
                  by: str, reason: str) -> bool:
    """标记失效（不删除，保留追溯）。"""
    row = conn.execute(
        "SELECT id FROM symbol WHERE va = ? AND module = ?", (va, module)).fetchone()
    if row is None:
        raise ValueError(f"记录不存在：0x{va:08X}")
    ts = now()
    conn.execute(
        "UPDATE symbol SET status = 'retired', updated_at = ? WHERE id = ?",
        (ts, row["id"]))
    conn.execute(
        """INSERT INTO history
           (symbol_id, action, changed_by, changed_at, reason)
           VALUES (?, 'retire', ?, ?, ?)""",
        (row["id"], by, ts, reason))
    conn.commit()
    return True


# ---------------------------------------------------------------- 输出

def row_to_dict(r: sqlite3.Row) -> dict:
    d = dict(r)
    for jf in JSON_FIELDS:
        if d.get(jf):
            try:
                d[jf] = json.loads(d[jf])
            except (json.JSONDecodeError, TypeError):
                d[jf] = []
        else:
            d[jf] = []
    return d


def fmt_text(d: dict) -> str:
    lines = [
        f"地址    : 0x{d['va']:08X}",
        f"名称    : {d.get('name') or '?'}",
        f"类型    : {d.get('kind') or '?'}",
        f"模块    : {d.get('module') or '?'}",
        f"状态    : {d.get('status')}  /  可信度 {d.get('confidence')}",
        f"验证者  : {d.get('verified_by') or '?'}  @ {d.get('verified_at') or '?'}",
        f"摘要    : {d.get('summary') or ''}",
    ]
    ev = d.get("evidence") or []
    if ev:
        lines.append("证据    :")
        for x in ev:
            lines.append(f"          - {x}")
    rel = []
    for k in ("calls", "called_by"):
        v = d.get(k) or []
        if v:
            rel.append(f"          {k}: " + ", ".join(
                f"0x{x:08X}" if isinstance(x, int) else str(x) for x in v))
    if rel:
        lines.append("关联    :")
        lines.extend(rel)
    notes = (d.get("notes") or "").strip()
    if notes:
        lines.append("备注    :")
        for ln in notes.splitlines():
            lines.append(f"          {ln}")
    return "\n".join(lines)
