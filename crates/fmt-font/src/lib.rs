//! `fmt-font` —— 让游戏文字显示出来。
//!
//! 原版正文**不是**贴图字模，而是 Windows 系统字体：
//! `CreateFontA(-20, charset=0x86 GB2312, "黑体")` @ `0x40EE0D`
//! （见 `docs/10-UI交互逻辑.md` §3.1）。本 crate 用等价方式重建这条链路。
//!
//! # 文字显示不出来的三个断点，以及本 crate 怎么补
//!
//! ```text
//! .scn 脚本（GBK 字节）
//!   │
//!   ▼  ← 断点①：没有字形来源（原版用系统黑体，不是游戏贴图）
//! gbk::decode_script_text（**唯一的 GBK 边界**，一次调用换全程 UTF-8）
//!   │
//!   ▼  ← 断点②：排版规则（46 **字节**换行 + SJIS 禁则 + \c(n) 字色）
//! font::SystemFont（ab_glyph 光栅化 simhei.ttf，校准到 cell_height = 20）
//!   │
//!   ▼  ← 断点③：绘制
//! layout::wrap / render::draw_lines
//! ```
//!
//! **编码边界只在一处**：进来是 GBK 字节，[`gbk::decode_script_text`] 之后全程
//! UTF-8 `String`。行宽仍按原版的 1/2 字节算，但那是
//! [`layout::line_width`] 的纯算术（`ASCII → 1，其余 → 2`），不需要查表。
//!
//! # 模块
//!
//! | 模块 | 职责 |
//! |---|---|
//! | [`gbk`] | GBK/GB2312 → UTF-8（**唯一**的编码边界，内嵌权威映射表） |
//! | [`font`] | 系统 TTF 加载 + 校准到 `cell_height = 20` + 光栅化 |
//! | [`layout`] | 46 字节换行、SJIS 禁则表、`\c(n)` 转义、正文坐标常量 |
//! | [`render`] | 软件 RGBA8 绘制（供预览 / 将来上传 wgpu） |
//! | [`png`] | 调试用最小 PNG 编码器（stored deflate，无外部依赖） |
//!
//! # 快速上手
//!
//! ```no_run
//! use fmt_font::{font::{SystemFont, BODY_CELL_HEIGHT, find_heiti}, layout, render};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 原版正文：黑体、单元格高 20px
//! let font = SystemFont::load(find_heiti().unwrap(), BODY_CELL_HEIGHT)?;
//!
//! // 脚本里的 GBK 字节 → UTF-8（**只在这里解一次**）
//! let gbk: &[u8] = &[0xBA, 0xDA, 0xCC, 0xE5];   // 「黑体」
//! let (text, _offsets) = fmt_font::gbk::decode_script_text(gbk);
//!
//! // 之后全程 UTF-8 char
//! let lines = layout::wrap(&text, layout::LINE_BYTES);
//! let mut canvas = render::Canvas::filled(640, 480, [0, 0, 0, 255]);
//! render::draw_lines(&mut canvas, &font, &lines, (144, 384), 24, 1, 1.0);
//! # Ok(())
//! # }
//! ```
//!
//! # 不做的事
//!
//! * **不解析** `pjfont00.t32` 等 T32/TAN 图集：那是 `FONT_EX` 图标/数字用，
//!   正文不使用（见 `docs/16-M3计划.md`）。
//! * **不做** GB2312 区位映射：正文来自系统字体，没有"字模图集"可查。
//! * 不引入 wgpu：绘制是纯内存 RGBA8，上传纹理是 `apps/desktop` 的事。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod font;
pub mod gbk;
pub mod layout;
pub mod png;
pub mod render;

pub use font::{FontError, GlyphBitmap, SystemFont, BIG_CELL_HEIGHT, BODY_CELL_HEIGHT};
pub use layout::{
    byte_width, is_kinsoku, is_kinsoku_run, line_width, wrap, wrap_to_strings, Escape, Line,
    TextRun, BODY_LINES, BODY_LINE_COUNT, BODY_LINE_HEIGHT, BODY_X, BODY_Y, FONT_COLORS, KINSOKU,
    LINE_BYTES, NAME_X, NAME_Y,
};
pub use render::{color_for_index, draw_lines, render_text, Canvas};
