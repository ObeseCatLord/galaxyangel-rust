#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
render_demo.py -- 用 fmt-font 的调试示例产物链路，把测试句渲染成 PNG。

实际渲染由 Rust 侧完成（`cargo run -p fmt-font --example render_demo`），
这个脚本只负责把结果**用独立实现验证一遍**：读 PNG、统计墨迹、打印尺寸，
确认 Rust 写出来的 PNG 是别的工具也能读的（不是只有我们自己能开）。

用法：
    cargo run --offline -p fmt-font --example render_demo
    python tools/render_demo.py
"""
from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image, ImageStat

REPO = Path(__file__).resolve().parent.parent
DEBUG = REPO / "target" / "font_debug"

EXPECT = [
    "body_line.png",
    "charset_sheet.png",
    "kinsoku_demo.png",
    "supersample_compare.png",
]


def main() -> int:
    missing = [n for n in EXPECT if not (DEBUG / n).is_file()]
    if missing:
        print(f"缺少产物：{missing}\n先跑 examples/render_demo.rs", file=sys.stderr)
        return 1

    for name in EXPECT:
        im = Image.open(DEBUG / name).convert("RGBA")
        stat = ImageStat.Stat(im.convert("L"))
        nonblank = sum(1 for px in im.getdata() if px[:3] != (0, 0, 0) or px[3] > 0)
        print(
            f"{name:26s} {im.width}x{im.height} mode={im.mode} "
            f"非空像素={nonblank} 亮度均值={stat.mean[0]:.2f}"
        )
        if nonblank == 0:
            print(f"  ✗ {name} 是全空图", file=sys.stderr)
            return 1
    print("全部产物可被 Pillow 正常读取，且都含内容")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
