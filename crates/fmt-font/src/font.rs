//! 系统 TTF 光栅化 —— 与原版 `CreateFontA` 等价的字形来源。
//!
//! # 原版怎么做的
//!
//! `GA_chs_window.exe` @ `0x40EDCE`~`0x40EE0D`：
//!
//! ```text
//! MulDiv(15, 96, 72) = 20                  @0x40EDCE
//! CreateFontA(cHeight = -20,               @0x40EE0C/0x40EE0D
//!             cWidth  = 0,
//!             nWeight = FW_NORMAL(0),
//!             iCharSet = 0x86 GB2312,
//!             pszFaceName = "黑体" @0x4E6DF8)
//! ```
//!
//! Win32 里 `cHeight` **为负**表示「字符单元格高度」（character height），
//! 为正表示「字模高度」。所以 **-20 = 单元格高 20 px**，不是 20pt。
//!
//! # 与 `ab_glyph` 的对应
//!
//! `ab_glyph` 的 `PxScale` 大致是 **em 大小**，不是单元格高。两者的比取决于
//! 字体自己的 `hhea.ascent - hhea.descent` 与 `unitsPerEm`。
//! 所以 [`SystemFont::load`] 在加载后**先量一次**，再反解出让
//! `ascent - descent == cell_height` 的 scale —— 这样才真正等价于原版的 -20。
//!
//! # 分层：光栅化尺寸 ≠ 排版尺寸
//!
//! 排版永远按 `cell_height = 20` 算（原版逻辑，`docs/10` §3.1），
//! 但**产出位图的分辨率是独立参数**（[`SystemFont::rasterize_supersampled`]）。
//! 将来要高清字形，只改超采样倍数，不碰排版 —— 见 `docs/16-M3计划.md`。

use std::path::{Path, PathBuf};

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};

/// 原版正文的字符单元格高度（`CreateFontA` 的 `-cHeight`）。
pub const BODY_CELL_HEIGHT: f32 = 20.0;

/// 原版大字号单元格高度（`-MulDiv(30,96,72)` = -40）。
pub const BIG_CELL_HEIGHT: f32 = 40.0;

/// 校准后允许的相对误差（`cell_height` 实测值与目标值的偏差）。
const CALIBRATION_TOLERANCE: f32 = 0.51;

/// 字体加载/光栅化的错误。
#[derive(Debug)]
pub enum FontError {
    /// 读文件失败。
    Io {
        /// 出错路径。
        path: PathBuf,
        /// 底层错误。
        source: std::io::Error,
    },
    /// `ab_glyph` 不认这个字体（非 TTF/OTF，或字体集合索引越界）。
    InvalidFont {
        /// 出错路径。
        path: PathBuf,
    },
    /// 字体的度量退化了（例如 `ascent - descent` 为 0），无法校准。
    DegenerateMetrics {
        /// 实测的 `ascent - descent`。
        height: f32,
    },
}

impl std::fmt::Display for FontError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "读取字体 {} 失败: {source}", path.display())
            }
            Self::InvalidFont { path } => {
                write!(f, "{} 不是可解析的 TTF/OTF 字体", path.display())
            }
            Self::DegenerateMetrics { height } => {
                write!(
                    f,
                    "字体度量退化（ascent - descent = {height}），无法校准单元格高度"
                )
            }
        }
    }
}

impl std::error::Error for FontError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// 一个已光栅化的字形位图。
///
/// 坐标语义（与 `ab_glyph` 的 `px_bounds` 一致）：
/// 把 [`GlyphBitmap::left`] / [`GlyphBitmap::top`] 加到绘制原点
/// （= 该行的**左上角**，不是基线）上，就是这张位图的左上角。
#[derive(Debug, Clone, PartialEq)]
pub struct GlyphBitmap {
    /// 位图宽（像素）。
    pub width: u32,
    /// 位图高（像素）。
    pub height: u32,
    /// 相对绘制原点的水平偏移（像素，可为负）。
    pub left: i32,
    /// 相对绘制原点的垂直偏移（像素，从行顶开始，可为负）。
    pub top: i32,
    /// 该字形的水平步进（像素，浮点，排版累计用）。
    pub advance: f32,
    /// `width * height` 的 8 位覆盖率（alpha），行优先、无填充。
    pub data: Vec<u8>,
}

impl GlyphBitmap {
    /// 取某点的覆盖率；越界返回 0。
    pub fn coverage(&self, x: u32, y: u32) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        self.data[y as usize * self.width as usize + x as usize]
    }

    /// 这张位图里最大的覆盖率（用于调试/统计）。
    pub fn max_coverage(&self) -> u8 {
        self.data.iter().copied().max().unwrap_or(0)
    }

    /// 覆盖率非零的像素个数。
    pub fn ink_pixels(&self) -> usize {
        self.data.iter().filter(|&&c| c > 0).count()
    }
}

/// 基于系统 TTF 的字形源（对应原版那个 `HFONT`）。
pub struct SystemFont {
    font: FontVec,
    /// 校准后的 `PxScale`（em 大小，不是单元格高）。
    scale: PxScale,
    /// 实测的 `ascent - descent`（像素），应等于构造时要求的 cell height。
    cell_height: f32,
    /// 该字体文件的来源路径（仅用于报错与日志）。
    path: PathBuf,
}

impl std::fmt::Debug for SystemFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SystemFont")
            .field("path", &self.path)
            .field("scale", &self.scale)
            .field("cell_height", &self.cell_height)
            .finish_non_exhaustive()
    }
}

impl SystemFont {
    /// 从 TTF/OTF 文件加载，并校准到目标**单元格高度**（像素）。
    ///
    /// `cell_height` 就是原版 `CreateFontA` 里 `-cHeight` 的绝对值：
    /// 正文用 [`BODY_CELL_HEIGHT`]（= 20）。
    pub fn load(path: impl AsRef<Path>, cell_height: f32) -> Result<Self, FontError> {
        let path = path.as_ref().to_path_buf();
        let data = std::fs::read(&path).map_err(|source| FontError::Io {
            path: path.clone(),
            source,
        })?;
        Self::from_vec(data, path, cell_height)
    }

    /// 从内存字节加载（便于测试与内嵌字体）。
    pub fn from_bytes(data: Vec<u8>, cell_height: f32) -> Result<Self, FontError> {
        Self::from_vec(data, PathBuf::from("<memory>"), cell_height)
    }

    fn from_vec(data: Vec<u8>, path: PathBuf, cell_height: f32) -> Result<Self, FontError> {
        let font = FontVec::try_from_vec(data)
            .map_err(|_| FontError::InvalidFont { path: path.clone() })?;

        // 先在任何 scale 下量出「单元格高 : em」的比值，再反解。
        // 直接用 units_per_em 也行，但 height_unscaled 才是 ab_glyph 真正用于
        // ascent/descent 的那一对值，用实测比值能自洽。
        let probe_scale = PxScale::from(100.0);
        let probe_height = height_at(&font, probe_scale);
        if probe_height.abs() < f32::EPSILON {
            return Err(FontError::DegenerateMetrics {
                height: probe_height,
            });
        }
        let scale = PxScale::from(cell_height * probe_scale.y / probe_height);
        let cell_height_actual = height_at(&font, scale);

        Ok(Self {
            font,
            scale,
            cell_height: cell_height_actual,
            path,
        })
    }

    /// 从字体文件路径加载时的路径（`<memory>` 表示来自内存）。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 校准用的 `PxScale`（em 大小）。
    pub fn scale(&self) -> PxScale {
        self.scale
    }

    /// 实测的单元格高度（`ascent - descent`，像素）。
    pub fn cell_height(&self) -> f32 {
        self.cell_height
    }

    /// 校准后是否落在容差内（[`LOAD`](Self::load) 的目标是准的，
    /// 这里给测试与调用方一个显式检查点）。
    pub fn is_calibrated_to(&self, target: f32) -> bool {
        (self.cell_height - target).abs() <= CALIBRATION_TOLERANCE
    }

    /// 上升高度（基线以上，像素）。
    pub fn ascent(&self) -> f32 {
        self.font.as_scaled(self.scale).ascent()
    }

    /// 下降高度（基线以下，像素，负值）。
    pub fn descent(&self) -> f32 {
        self.font.as_scaled(self.scale).descent()
    }

    /// 行间距（字体自带的额外行距，像素）。
    pub fn line_gap(&self) -> f32 {
        self.font.as_scaled(self.scale).line_gap()
    }

    /// 该字符在字体里是否真的存在（`.notdef` 视为不存在）。
    pub fn has_glyph(&self, ch: char) -> bool {
        self.font.glyph_id(ch).0 != 0
    }

    /// 该字符的水平步进（像素）。不存在的字按 `U+FFFD` 的回退度量算。
    pub fn advance(&self, ch: char) -> f32 {
        let scaled = self.font.as_scaled(self.scale);
        let id = self.font.glyph_id(ch);
        let id = if id.0 == 0 {
            self.font.glyph_id('\u{FFFD}')
        } else {
            id
        };
        scaled.h_advance(id)
    }

    /// 光栅化单个字形到 8 位 alpha 位图（**1 倍分辨率**，原版等价）。
    ///
    /// 空白字符（如空格）没有轮廓，返回 `None` —— 但它的
    /// [`advance`](Self::advance) 仍然有效，排版要用那个。
    pub fn rasterize(&self, ch: char) -> Option<GlyphBitmap> {
        self.rasterize_at(ch, 1)
    }

    /// 以 `supersample` 倍分辨率光栅化再盒式降采样，得到更平滑的字形。
    ///
    /// 这是**现代优化层**：输出的 `width/height/left/top` 已缩回 1 倍坐标系，
    /// 排版照常按 `cell_height = 20` 走，调用方不需要知道超采样发生过。
    /// `supersample = 1` 与 [`rasterize`](Self::rasterize) 完全等价。
    pub fn rasterize_supersampled(&self, ch: char, supersample: u32) -> Option<GlyphBitmap> {
        self.rasterize_at(ch, supersample.clamp(1, 8))
    }

    fn rasterize_at(&self, ch: char, supersample: u32) -> Option<GlyphBitmap> {
        // 几何（宽/高/left/top/advance）**永远**由 1 倍光栅化决定，
        // 这样超采样不会让字形错位。高分只用来给出更准的覆盖率，
        // 再重采样回 1 倍的格子。
        //
        // 为什么不能直接用「高分 px_bounds 除以倍数」：`ab_glyph` 的
        // `px_bounds` 是按**整数像素网格**量化的（simhei 的 unitsPerEm 只有 256），
        // 放大 2 倍时「永」的包围盒是 28×29 而不是 30×30，
        // 除以倍数后与 1 倍的 15×15 对不上，字形会逐字漂移。
        let base = self.rasterize_mask(ch, 1)?;
        if supersample <= 1 {
            return Some(base);
        }

        let hi = self.rasterize_mask(ch, supersample.clamp(2, 8))?;
        let resampled = area_resample(&hi.data, hi.width, hi.height, base.width, base.height);
        Some(GlyphBitmap {
            data: resampled,
            ..base
        })
    }

    /// 在 `ss` 倍缩放下光栅化，返回该缩放下的位图与包围盒。
    fn rasterize_mask(&self, ch: char, ss: u32) -> Option<GlyphBitmap> {
        let advance = self.advance(ch);
        let scale = PxScale::from(self.scale.y * ss as f32);
        let scaled = self.font.as_scaled(scale);

        let font = &self.font;
        let id = font.glyph_id(ch);
        let id = if id.0 == 0 {
            font.glyph_id('\u{FFFD}')
        } else {
            id
        };
        // 定位在 (0, ascent)：px_bounds 的 y 就是「相对行顶」的偏移，
        // 与 GlyphBitmap::top 的语义一致，不用再换基线。
        let glyph = id.with_scale_and_position(scale, ab_glyph::point(0.0, scaled.ascent()));
        let outlined = font.outline_glyph(glyph)?;
        let bounds = outlined.px_bounds();

        let w = bounds.width().max(0.0) as u32;
        let h = bounds.height().max(0.0) as u32;
        if w == 0 || h == 0 {
            return None;
        }

        let mut data = vec![0u8; (w * h) as usize];
        outlined.draw(|x, y, coverage| {
            if x < w && y < h {
                // f32 0.0..=1.0 → u8，四舍五入
                data[y as usize * w as usize + x as usize] =
                    (coverage.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        });

        Some(GlyphBitmap {
            width: w,
            height: h,
            left: bounds.min.x.round() as i32,
            top: bounds.min.y.round() as i32,
            advance,
            data,
        })
    }

    /// 测量一段**已解码**文本（Unicode）的水平宽度，像素（向上取整）。
    ///
    /// 注意：排版用的换行宽度是**字节数**（见 `crate::layout`），
    /// 这里量的是真实绘制宽度，用于居中/右对齐等场景。
    pub fn measure(&self, text: &str) -> u32 {
        let w: f32 = text.chars().map(|c| self.advance(c)).sum();
        w.max(0.0).ceil() as u32
    }
}

/// 在给定 scale 下量 `ascent - descent`（即单元格高）。
fn height_at(font: &FontVec, scale: PxScale) -> f32 {
    let scaled = font.as_scaled(scale);
    scaled.ascent() - scaled.descent()
}

/// 面积重采样：把任意尺寸的 8 位蒙版缩放到目标尺寸。
///
/// 用于「高分覆盖率 → 1 倍格子」。按目标像素覆盖源像素的面积加权，
/// 因此比最近邻平滑得多，且**不改变几何**（目标尺寸由调用方给定）。
fn area_resample(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32) -> Vec<u8> {
    let mut out = vec![0u8; (dw * dh) as usize];
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 {
        return out;
    }
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    // 预先算好每个目标行/列覆盖的源区间与权重
    let x_weights = axis_weights(sw, dw);
    let y_weights = axis_weights(sh, dh);

    // 先横向缩到 (dw, sh)，再纵向缩到 (dw, dh)，两趟分离实现
    let mut mid = vec![0f32; (dw * sh) as usize];
    for sy in 0..sh {
        for (dx, spans) in x_weights.iter().enumerate() {
            let mut sum = 0f32;
            for &(sx, w) in spans {
                sum += f32::from(src[(sy * sw + sx) as usize]) * w;
            }
            mid[(sy * dw + dx as u32) as usize] = sum;
        }
    }
    for dy in 0..dh {
        for dx in 0..dw {
            let mut sum = 0f32;
            for &(sy, w) in &y_weights[dy as usize] {
                sum += mid[(sy * dw + dx) as usize] * w;
            }
            out[(dy * dw + dx) as usize] = (sum + 0.5).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// 一维面积权重：目标第 `i` 个像素覆盖源 `[i*src/dst, (i+1)*src/dst)` 的哪些源像素、各占多少。
fn axis_weights(src: u32, dst: u32) -> Vec<Vec<(u32, f32)>> {
    let ratio = src as f32 / dst as f32;
    (0..dst)
        .map(|i| {
            let start = i as f32 * ratio;
            let end = ((i + 1) as f32 * ratio).min(src as f32);
            let mut spans = Vec::new();
            let first = start.floor() as u32;
            let last = (end.ceil() as u32).min(src);
            for s in first..last {
                let lo = (s as f32).max(start);
                let hi = ((s + 1) as f32).min(end);
                if hi > lo {
                    spans.push((s, hi - lo));
                }
            }
            if spans.is_empty() {
                spans.push((start.min(src as f32 - 1.0) as u32, 1.0));
            } else {
                let total: f32 = spans.iter().map(|(_, w)| *w).sum();
                if total > 0.0 {
                    for (_, w) in spans.iter_mut() {
                        *w /= total;
                    }
                }
            }
            spans
        })
        .collect()
}

/// 找系统自带的黑体（`docs/10` 记录的 `"黑体"`）。
///
/// 顺序：`simhei.ttf`（Windows 自带黑体）→ `msyh.ttc`（雅黑，字形不同但可用作兜底）。
/// 返回 `None` 表示这台机器上没有可直接用的黑体。
pub fn find_heiti() -> Option<PathBuf> {
    let windir = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let fonts = PathBuf::from(windir).join("Fonts");
    for name in ["simhei.ttf", "msyh.ttc", "simsun.ttc"] {
        let p = fonts.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用字体：优先系统黑体，没有就跳过（无字体的机器上测试仍全绿）。
    fn test_font() -> Option<SystemFont> {
        let path = find_heiti()?;
        SystemFont::load(path, BODY_CELL_HEIGHT).ok()
    }

    #[test]
    fn loads_system_heiti_and_calibrates_to_20px() {
        let Some(font) = test_font() else { return };
        assert!(
            font.is_calibrated_to(BODY_CELL_HEIGHT),
            "单元格高应校准到 20px，实测 {}",
            font.cell_height()
        );
        assert!(font.cell_height() > 19.0 && font.cell_height() < 21.0);
    }

    #[test]
    fn ascent_minus_descent_equals_cell_height() {
        let Some(font) = test_font() else { return };
        let h = font.ascent() - font.descent();
        assert!((h - font.cell_height()).abs() < 0.01);
    }

    #[test]
    fn chinese_hanzi_has_glyph() {
        let Some(font) = test_font() else { return };
        for ch in ['中', '文', '黑', '体', '的', '是'] {
            assert!(font.has_glyph(ch), "黑体应当有「{ch}」");
        }
    }

    #[test]
    fn rasterizes_chinese_hanzi_with_ink() {
        let Some(font) = test_font() else { return };
        let bmp = font.rasterize('中').expect("「中」应能光栅化");
        assert!(bmp.width > 0 && bmp.height > 0);
        assert!(bmp.ink_pixels() > 0, "「中」的光栅化结果应有墨迹");
        assert!(bmp.max_coverage() > 32, "覆盖率峰值过低");
        // 单元格高 20 → 字形高度不应超过太多
        assert!(bmp.height <= 24, "「中」的高度 {} 异常", bmp.height);
    }

    #[test]
    fn rasterizes_ascii_with_ink() {
        let Some(font) = test_font() else { return };
        let bmp = font.rasterize('A').expect("'A' 应能光栅化");
        assert!(bmp.ink_pixels() > 0);
        assert!(bmp.advance > 0.0);
    }

    #[test]
    fn space_has_advance_but_no_bitmap() {
        let Some(font) = test_font() else { return };
        assert!(font.advance(' ') > 0.0, "空格应有步进");
        assert!(font.rasterize(' ').is_none(), "空格没有轮廓，应返回 None");
    }

    #[test]
    fn hanzi_advance_is_about_full_cell() {
        let Some(font) = test_font() else { return };
        // 汉字是全角，步进应接近单元格高
        let adv = font.advance('中');
        assert!(
            adv > 14.0 && adv < 26.0,
            "汉字步进 {adv} 不像全角（应按 20px 单元格左右）"
        );
    }

    #[test]
    fn supersampling_keeps_geometry_but_adds_gray_levels() {
        let Some(font) = test_font() else { return };
        let plain = font.rasterize('永').expect("「永」应能光栅化");
        let ss4 = font
            .rasterize_supersampled('永', 4)
            .expect("「永」应能超采样光栅化");

        // 几何必须**逐像素一致**：超采样只影响覆盖率，不影响位置与尺寸。
        // （这是 rasterize_at 里「1 倍定几何、高分给覆盖率」的契约。）
        assert_eq!(
            (plain.width, plain.height),
            (ss4.width, ss4.height),
            "超采样改变了位图尺寸"
        );
        assert_eq!(
            (plain.left, plain.top),
            (ss4.left, ss4.top),
            "超采样改变了字形位置"
        );
        // 覆盖率分布应当更丰富（中间灰阶更多）
        let distinct = |b: &GlyphBitmap| {
            let mut seen = [false; 256];
            let mut n = 0;
            for &c in &b.data {
                if !seen[c as usize] {
                    seen[c as usize] = true;
                    n += 1;
                }
            }
            n
        };
        assert!(
            distinct(&ss4) >= distinct(&plain),
            "超采样的灰阶级数不应少于 1 倍"
        );
    }

    #[test]
    fn measure_grows_with_text_length() {
        let Some(font) = test_font() else { return };
        let one = font.measure("中");
        let three = font.measure("中文字");
        assert!(one > 0);
        assert!(three > one * 2, "三个字应明显宽于一个字");
        assert_eq!(font.measure(""), 0);
    }

    #[test]
    fn missing_file_reports_io_error() {
        let err = SystemFont::load("C:\\definitely\\not\\here.ttf", BODY_CELL_HEIGHT)
            .expect_err("不存在的路径应报错");
        assert!(matches!(err, FontError::Io { .. }));
    }

    #[test]
    fn garbage_bytes_report_invalid_font() {
        let err =
            SystemFont::from_bytes(vec![0u8; 64], BODY_CELL_HEIGHT).expect_err("垃圾字节应报错");
        assert!(matches!(err, FontError::InvalidFont { .. }));
    }

    #[test]
    fn big_cell_height_scales_proportionally() {
        let Some(path) = find_heiti() else { return };
        let small = SystemFont::load(&path, BODY_CELL_HEIGHT).expect("加载小号");
        let big = SystemFont::load(&path, BIG_CELL_HEIGHT).expect("加载大号");
        assert!(big.is_calibrated_to(BIG_CELL_HEIGHT));
        let ratio = big.scale().y / small.scale().y;
        assert!(
            (ratio - 2.0).abs() < 0.05,
            "40px 应是 20px 的两倍，实为 {ratio}"
        );
    }
}
