//! 把排好版的文本画到 RGBA8 画布上（软件光栅，供预览与将来的 wgpu 上传）。
//!
//! 本模块**只做软件绘制**，不碰 wgpu。`apps/desktop` 可以拿这里产出的
//! [`Canvas`] 直接当纹理上传，或在调试时存成 PNG 人眼验证。
//!
//! 坐标全部按**原版逻辑像素**（正文左上角 `(144, 384)`，单元格高 20，行距 24）。
//! 字形位图的分辨率与排版解耦，见 `crate::font` 的模块文档。

use crate::font::{FontError, GlyphBitmap, SystemFont};

/// 一张 RGBA8 画布（行优先、紧密排列）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    /// 宽（像素）。
    pub width: u32,
    /// 高（像素）。
    pub height: u32,
    /// `width * height * 4` 的 RGBA8。
    pub pixels: Vec<u8>,
}

impl Canvas {
    /// 新建全透明画布。
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0u8; width as usize * height as usize * 4],
        }
    }

    /// 填充整张画布为不透明底色。
    pub fn filled(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let mut c = Self::new(width, height);
        for px in c.pixels.chunks_exact_mut(4) {
            px.copy_from_slice(&rgba);
        }
        c
    }

    /// 取像素；越界返回 `None`。
    pub fn get(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let at = (y as usize * self.width as usize + x as usize) * 4;
        let s = self.pixels.get(at..at + 4)?;
        Some([s[0], s[1], s[2], s[3]])
    }

    /// 以 alpha 混合方式画一个点（`color` 的 RGB 有效，alpha 取 `coverage * color[3]`）。
    ///
    /// 用标准的 source-over 混合，字形叠加到已有内容上不会出现黑边。
    pub fn blend(&mut self, x: i32, y: i32, color: [u8; 3], coverage: u8) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as u32, y as u32);
        if ux >= self.width || uy >= self.height {
            return;
        }
        let src_a = coverage as u32;
        if src_a == 0 {
            return;
        }
        let at = (uy as usize * self.width as usize + ux as usize) * 4;
        let dst = &mut self.pixels[at..at + 4];
        // src-over（dst 视为不透明底或透明，统一按预乘前的直通公式处理）
        let inv = 255 - src_a;
        for (i, &c) in color.iter().enumerate() {
            let s = c as u32 * src_a;
            let d = dst[i] as u32 * inv;
            dst[i] = ((s + d) / 255).min(255) as u8;
        }
        let da = dst[3] as u32 * inv / 255 + src_a;
        dst[3] = da.min(255) as u8;
    }

    /// 把一张字形位图以 `(x, y)` 为**单元格左上角**画上去。
    ///
    /// `scale` 是超采样倍数对应的绘制缩放：1 表示直接按位图尺寸画。
    /// 返回值是实际绘制后光标应前进的像素（= 该字形的 advance）。
    pub fn draw_glyph(
        &mut self,
        bmp: &GlyphBitmap,
        x: i32,
        y: i32,
        color: [u8; 3],
        scale: f32,
    ) -> f32 {
        if scale <= 0.0 {
            return bmp.advance;
        }
        if (scale - 1.0).abs() < f32::EPSILON {
            for row in 0..bmp.height {
                for col in 0..bmp.width {
                    let c = bmp.coverage(col, row);
                    self.blend(
                        x + bmp.left + col as i32,
                        y + bmp.top + row as i32,
                        color,
                        c,
                    );
                }
            }
        } else {
            // 最近邻放大：用于把 1 倍位图放大预览（高清渲染应改用超采样光栅化）
            let w = ((bmp.width as f32) * scale).round().max(1.0) as u32;
            let h = ((bmp.height as f32) * scale).round().max(1.0) as u32;
            let left = (bmp.left as f32 * scale).round() as i32;
            let top = (bmp.top as f32 * scale).round() as i32;
            for row in 0..h {
                let sy = (row as f32 / scale) as u32;
                for col in 0..w {
                    let sx = (col as f32 / scale) as u32;
                    let c = bmp.coverage(sx, sy);
                    self.blend(x + left + col as i32, y + top + row as i32, color, c);
                }
            }
        }
        bmp.advance * scale
    }
}

/// `Font.tbl` 色表索引 → RGB（见 `crate::layout::FONT_COLORS`）。
///
/// 索引越界时回退到 0 号（白）。
pub fn color_for_index(index: u8) -> [u8; 3] {
    let v = crate::layout::FONT_COLORS
        .get(index as usize)
        .copied()
        .unwrap_or(crate::layout::FONT_COLORS[0]);
    [
        ((v >> 16) & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        (v & 0xFF) as u8,
    ]
}

/// 把若干行文本画到画布上。
///
/// * `origin`：首行的左上角（正文是 `(144, 384)`）；
/// * `line_height`：行距（正文 24）；
/// * `supersample`：字形光栅化的超采样倍数（1 = 原版等价）；
/// * `draw_scale`：绘制时额外放大的倍数（1 = 原尺寸）。
///
/// 返回绘制成功的字符数（缺失字形/无轮廓的空白字符不计）。
#[allow(clippy::too_many_arguments)]
pub fn draw_lines(
    canvas: &mut Canvas,
    font: &SystemFont,
    lines: &[crate::layout::Line],
    origin: (i32, i32),
    line_height: i32,
    supersample: u32,
    draw_scale: f32,
) -> usize {
    let mut drawn = 0usize;
    let (ox, oy) = origin;

    for (row, line) in lines.iter().enumerate() {
        let y = oy + row as i32 * line_height;
        let mut x = ox;
        for run in &line.runs {
            let color = color_for_index(run.color);
            for ch in run.text.chars() {
                // 空格等无轮廓字符：只推进光标
                if let Some(bmp) = font.rasterize_supersampled(ch, supersample) {
                    canvas.draw_glyph(&bmp, x, y, color, draw_scale);
                    drawn += 1;
                }
                x += (font.advance(ch) * draw_scale).round() as i32;
            }
        }
    }
    drawn
}

/// 便捷函数：渲染一段（已解码的）文本到新画布，用于测试与调试。
pub fn render_text(
    font: &SystemFont,
    text: &str,
    width: u32,
    height: u32,
    supersample: u32,
) -> Result<Canvas, FontError> {
    let mut canvas = Canvas::filled(width, height, [0, 0, 0, 255]);
    let lines = crate::layout::wrap(text, crate::layout::LINE_BYTES);
    draw_lines(
        &mut canvas,
        font,
        &lines,
        (crate::layout::BODY_X as i32, crate::layout::BODY_Y as i32),
        crate::layout::BODY_LINE_HEIGHT as i32,
        supersample,
        1.0,
    );
    Ok(canvas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::{find_heiti, BODY_CELL_HEIGHT};
    use crate::layout::wrap;

    fn test_font() -> Option<SystemFont> {
        SystemFont::load(find_heiti()?, BODY_CELL_HEIGHT).ok()
    }

    #[test]
    fn color_table_matches_font_tbl() {
        // Font.tbl FONT_COLOR：0xffffff, 0xff0000, 0x0000ff, 0xff00ff,
        //                      0xffff00, 0x00ff00, 0x00ffff, 0x000000
        assert_eq!(color_for_index(0), [0xFF, 0xFF, 0xFF]);
        assert_eq!(color_for_index(1), [0xFF, 0x00, 0x00]);
        assert_eq!(color_for_index(2), [0x00, 0x00, 0xFF]);
        assert_eq!(color_for_index(3), [0xFF, 0x00, 0xFF]);
        assert_eq!(color_for_index(4), [0xFF, 0xFF, 0x00]);
        assert_eq!(color_for_index(5), [0x00, 0xFF, 0x00]);
        assert_eq!(color_for_index(6), [0x00, 0xFF, 0xFF]);
        assert_eq!(color_for_index(7), [0x00, 0x00, 0x00]);
    }

    #[test]
    fn out_of_range_color_falls_back_to_white() {
        assert_eq!(color_for_index(99), [0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn blend_accumulates_toward_full_opacity() {
        let mut c = Canvas::new(1, 1);
        c.blend(0, 0, [255, 255, 255], 128);
        let a = c.get(0, 0).unwrap()[3];
        assert!(a > 100 && a < 160, "半覆盖应得到中等 alpha，实为 {a}");
        c.blend(0, 0, [255, 255, 255], 255);
        assert_eq!(c.get(0, 0).unwrap()[3], 255, "全覆盖应不透明");
    }

    #[test]
    fn blend_ignores_out_of_bounds() {
        let mut c = Canvas::new(2, 2);
        c.blend(-1, 0, [255; 3], 255);
        c.blend(0, -1, [255; 3], 255);
        c.blend(2, 0, [255; 3], 255);
        c.blend(0, 2, [255; 3], 255);
        assert!(c.pixels.iter().all(|&b| b == 0), "越界绘制不应改动画布");
    }

    #[test]
    fn renders_a_chinese_sentence_with_ink() {
        let Some(font) = test_font() else { return };
        let canvas = render_text(&font, "你好，世界。这是测试文字。", 640, 480, 1).expect("渲染");
        let ink = canvas
            .pixels
            .chunks_exact(4)
            .filter(|p| p[..3] != [0, 0, 0])
            .count();
        assert!(ink > 100, "中文句子的墨迹像素过少：{ink}");
    }

    #[test]
    fn draw_lines_advances_per_char_not_fixed_width() {
        let Some(font) = test_font() else { return };
        let mut canvas = Canvas::new(800, 100);
        let lines = wrap("IIIIIIIIII", 0);
        let n = draw_lines(&mut canvas, &font, &lines, (0, 0), 24, 1, 1.0);
        assert_eq!(n, 10, "应画出 10 个字符");
        // I 比 M 窄，画 10 个 I 不应占满 10 个全角宽
        let narrow = canvas.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
        let mut canvas2 = Canvas::new(800, 100);
        let lines2 = wrap("MMMMMMMMMM", 0);
        draw_lines(&mut canvas2, &font, &lines2, (0, 0), 24, 1, 1.0);
        let wide = canvas2.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(wide > narrow, "M 的墨迹应比 I 多（{wide} vs {narrow}）");
    }

    #[test]
    fn three_body_lines_land_on_expected_rows() {
        let Some(font) = test_font() else { return };
        let mut canvas = Canvas::new(800, 512);
        let lines = wrap("第一行 第二行 第三行", 0);
        draw_lines(&mut canvas, &font, &lines, (144, 384), 24, 1, 1.0);

        // 384 之上不应有墨迹
        for y in 0..384u32 {
            for x in 0..800u32 {
                assert_eq!(
                    canvas.get(x, y).unwrap()[3],
                    0,
                    "y={y} 不该有内容（正文从 384 开始）"
                );
            }
        }
        // 384..484 之间应当有
        let have = (384..484)
            .flat_map(|y| (144..700).map(move |x| (x, y)))
            .any(|(x, y)| canvas.get(x, y).unwrap()[3] > 0);
        assert!(have, "正文区域应有墨迹");
    }

    #[test]
    fn draw_scale_2_doubles_ink_area() {
        let Some(font) = test_font() else { return };
        let lines = wrap("中", 0);
        let mut c1 = Canvas::new(200, 100);
        draw_lines(&mut c1, &font, &lines, (10, 10), 24, 1, 1.0);
        let mut c2 = Canvas::new(200, 100);
        draw_lines(&mut c2, &font, &lines, (10, 10), 24, 1, 2.0);
        let n1 = c1.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
        let n2 = c2.pixels.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(n2 > n1 * 3, "2 倍放大的墨迹应约为 4 倍：{n1} → {n2}");
    }

    #[test]
    fn color_escape_changes_rendered_hue() {
        let Some(font) = test_font() else { return };
        let mut canvas = Canvas::new(400, 60);
        let lines = wrap("\\c(1)红\\c(5)绿", 0);
        draw_lines(&mut canvas, &font, &lines, (0, 0), 24, 1, 1.0);

        let mut saw_red = false;
        let mut saw_green = false;
        for px in canvas.pixels.chunks_exact(4) {
            if px[3] > 60 {
                let (r, g, b) = (i32::from(px[0]), i32::from(px[1]), i32::from(px[2]));
                if r > g + 40 && r > b + 40 {
                    saw_red = true;
                }
                if g > r + 40 && g > b + 40 {
                    saw_green = true;
                }
            }
        }
        assert!(saw_red, "\\c(1) 应画成红色");
        assert!(saw_green, "\\c(5) 应画成绿色");
    }
}
