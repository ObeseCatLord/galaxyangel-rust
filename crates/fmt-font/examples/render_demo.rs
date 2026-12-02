//! 调试示例：把渲染结果落成 PNG 到 `target/font_debug/`，供人眼验证。
//!
//! 用法：
//! ```text
//! cargo run --offline -p fmt-font --example render_demo
//! python tools/render_demo.py          # 用 Pillow 独立校验一遍
//! ```
//!
//! 产物（**只写 `target/`**，不碰资源目录，也不落解包文件）：
//!
//! | 文件 | 内容 |
//! |---|---|
//! | `body_line.png` | 原版正文三行（`x=144`，`y=384/408/432`） |
//! | `charset_sheet.png` | 字模总览：ASCII + 常用汉字 |
//! | `kinsoku_demo.png` | 禁则表命中/未命中的对照 |
//! | `supersample_compare.png` | 1 倍 vs 4 倍超采样的肉眼对比 |

use std::path::PathBuf;

use fmt_font::font::{find_heiti, SystemFont, BODY_CELL_HEIGHT};
use fmt_font::layout::{wrap, BODY_LINE_HEIGHT, BODY_X, BODY_Y, LINE_BYTES};
use fmt_font::render::{draw_lines, Canvas};
use fmt_font::png;

fn out_dir() -> PathBuf {
    // 用 CARGO_MANIFEST_DIR 上溯两级到 workspace 根下的 target/font_debug
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(|p| p.join("target").join("font_debug"))
        .unwrap_or_else(|| PathBuf::from("target/font_debug"))
}

fn save(canvas: &Canvas, name: &str) -> std::io::Result<()> {
    let path = out_dir().join(name);
    png::write_rgba(&path, &canvas.pixels, canvas.width, canvas.height)?;
    println!("  {:<26} {}x{}  {}", name, canvas.width, canvas.height, path.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out_dir())?;

    let Some(path) = find_heiti() else {
        eprintln!("本机找不到黑体（simhei.ttf / msyh.ttc），无法渲染演示图");
        return Ok(());
    };
    println!("字体: {}", path.display());

    // 原版正文：CreateFontA(-20, charset=0x86 GB2312, "黑体")
    let font = SystemFont::load(&path, BODY_CELL_HEIGHT)?;
    println!(
        "校准: PxScale(y)={:.3}  cell_height={:.3}  ascent={:.3} descent={:.3} line_gap={:.3}",
        font.scale().y,
        font.cell_height(),
        font.ascent(),
        font.descent(),
        font.line_gap()
    );

    // ---------------------------------------------------------- 1. 正文三行
    // 一句真 GBK（「……不过，虽说天使队受人嘱目是理所当然的，」），
    // 故意写成 `\c(n)` 高亮，验证转义不占行宽。
    let gbk: &[u8] = &[
        0xA1, 0xAD, 0xA1, 0xAD, 0xB2, 0xBB, 0xB9, 0xFD, 0xA3, 0xAC, 0xCB, 0xE4, 0xCB, 0xB5, 0xCC,
        0xEC, 0xCA, 0xB9, 0xB6, 0xD3, 0xCA, 0xDC, 0xC8, 0xCB, 0xD6, 0xF6, 0xC4, 0xBF, 0xCA, 0xC7,
        0xC0, 0xED, 0xCB, 0xF9, 0xB5, 0xB1, 0xC8, 0xBB, 0xB5, 0xC4, 0xA3, 0xAC,
    ];
    // **唯一的 GBK 边界**：从这里之后全程 UTF-8 文本
    let (sentence, offsets) = fmt_font::gbk::decode_script_text(gbk);
    println!(
        "\nGBK {} 字节 → UTF-8 {} 字符（{} 字节内存）",
        gbk.len(),
        sentence.chars().count(),
        sentence.len()
    );
    assert_eq!(offsets.len(), sentence.chars().count());
    // 再加一句，凑够三行，看看换行是否真的落在 46 字节内
    let long = format!("\\c(4){sentence}\\c(0)这是一句用来检验换行逻辑的中文测试文本，长度应当超过一行。");
    let lines = wrap(&long, LINE_BYTES);
    println!("\n正文切行（每行 <= {LINE_BYTES} 字节）:");
    for (i, l) in lines.iter().enumerate() {
        println!(
            "  行{}: {:>2} 字节  {:?}",
            i + 1,
            l.used_bytes,
            l.text()
        );
    }

    let mut canvas = Canvas::filled(640, 480, [16, 16, 24, 255]);
    let shown = draw_lines(
        &mut canvas,
        &font,
        &lines,
        (BODY_X as i32, BODY_Y as i32),
        BODY_LINE_HEIGHT as i32,
        1,
        1.0,
    );
    println!("\n产物:");
    println!("  正文画出 {shown} 个字形（共 {} 行）", lines.len());
    save(&canvas, "body_line.png")?;

    // ---------------------------------------------------------- 2. 字模总览
    let rows: Vec<String> = vec![
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string(),
        "abcdefghijklmnopqrstuvwxyz".to_string(),
        "0123456789 !?.,:;()[]{}".to_string(),
        "黑体中文测试字体渲染效果".to_string(),
        "天地玄黄宇宙洪荒日月盈昃".to_string(),
        "……不过，虽说天使队受人嘱目是理所当然的，".to_string(),
    ];
    let sheet_lines: Vec<_> = rows
        .iter()
        .flat_map(|r| wrap(r, 0))
        .collect();
    let mut sheet = Canvas::filled(520, 40 + sheet_lines.len() as u32 * 26, [0, 0, 0, 255]);
    draw_lines(&mut sheet, &font, &sheet_lines, (10, 12), 26, 1, 1.0);
    save(&sheet, "charset_sheet.png")?;

    // ---------------------------------------------------------- 3. 禁则对照
    // 左：中文全角标点（原版 SJIS 表里没有）→ 允许落行首
    // 右：GBK 里编码成 81 78 的「亁」→ 命中 SJIS 表，被挤到上一行
    let mut kinsoku = Canvas::filled(620, 150, [0, 0, 0, 255]);
    let (kinsoku_char, _) = fmt_font::gbk::decode_script_text(&[0x81, 0x78]);
    let case_a = format!("{}，中文标点不算禁则", "中".repeat(21));
    let case_b = format!("{}{}这是禁则字", "中".repeat(21), kinsoku_char);
    let mut kl = Vec::new();
    kl.extend(wrap(&case_a, LINE_BYTES));
    kl.extend(wrap(&case_b, LINE_BYTES));
    draw_lines(&mut kinsoku, &font, &kl, (10, 12), 26, 1, 1.0);
    println!(
        "  禁则对照: GBK 8178 = 「{kinsoku_char}」命中={}；中文「，」命中={}",
        fmt_font::is_kinsoku(kinsoku_char.chars().next().unwrap()),
        fmt_font::is_kinsoku('，')
    );
    save(&kinsoku, "kinsoku_demo.png")?;

    // ---------------------------------------------------------- 4. 超采样对比
    let mut ss = Canvas::filled(560, 90, [0, 0, 0, 255]);
    let probe = wrap("永中文字体", 0);
    draw_lines(&mut ss, &font, &probe, (10, 10), 26, 1, 1.0); // 1 倍
    draw_lines(&mut ss, &font, &probe, (10, 52), 26, 4, 1.0); // 4 倍超采样
    save(&ss, "supersample_compare.png")?;

    println!("\n完成。用眼睛看 target/font_debug/ 下的 PNG。");
    Ok(())
}
