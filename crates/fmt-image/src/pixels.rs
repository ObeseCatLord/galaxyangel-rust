//! 像素格式：把各变体的原始字节转成**统一 RGBA8**。
//!
//! 本作 PC 版一共五种直接色格式，全部由 `fmt-hub` 之外的这一层处理：
//!
//! | magic | 位深 | 格式 | 解码规则 |
//! |---|---|---|---|
//! | `T32 ` | 32 | BGRA8888 | 通道序 `B,G,R,A` |
//! | `4444` | 16 | ARGB4444 | `A=15..12, R=11..8, G=7..4, B=3..0` |
//! | `1555` | 16 | ARGB1555 | `A=bit15, R=14..10, G=9..5, B=4..0` |
//! | `TBM ` | 24 | BGR888 | `B,G,R`，alpha 恒 255 |
//! | `TBM ` | 16 | A1R5G5B5 **或** X1R5G5B5 | 见 [`Tbm16Layout`] |
//!
//! 5 位 → 8 位扩展一律用 `(c << 3) | (c >> 2)`（复制高位），比 `c << 3` 平滑
//! （docs/03 §3.5）。
//!
//! 没有调色板、没有 mipmap、像素数据本身不压缩（docs/03 §7）。

use crate::error::ImageError;
use crate::header::ImageKind;

/// TBM `colorBits == 16` 的两种互斥解释。
///
/// 规格里这是一个**未决分歧**（docs/06 §4.1）：
///
/// * 两份 C# 参考实现的注释写「无 alpha / X1R5G5B5」；
/// * 实测主张 A1R5G5B5，证据是 bit15 有 46.3% 为 1、水平邻域一致率 95.5%，
///   且按 `15/11/6/1` 取位段时邻域色差 7.53，而按 `14/10/5/0` 是 19.80
///   （docs/03 §10#1）。
///
/// 两种都实现了：用 crate feature 选默认值，运行时可以用
/// [`crate::Surface::decode_with`] 指定，测试里两种都跑一遍做对比。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tbm16Layout {
    /// `A = bit15`（1 位），`R = bit15..11`、`G = bit10..6`、`B = bit5..1`。
    ///
    /// 【默认】实测主张，也是 `docs/03`、`docs/06` 的推荐。
    A1R5G5B5,
    /// `bit15` 未用（alpha 恒 255），`R = bit14..10`、`G = bit9..5`、`B = bit4..0`。
    ///
    /// C# 注释的说法；按此解码时 bit15 的信息被直接丢弃。
    X1R5G5B5,
}

impl Tbm16Layout {
    /// 编译期默认值：由 crate feature 决定。
    ///
    /// 默认 `tbm16-a1r5g5b5`；显式开 `no-default-features --features tbm16-x1r5g5b5`
    /// 才切到 X1。两个 feature 同时开会在 `lib.rs` 里 `compile_error!`。
    pub const DEFAULT: Self = if cfg!(feature = "tbm16-x1r5g5b5") {
        Self::X1R5G5B5
    } else {
        Self::A1R5G5B5
    };
}

/// 解码选项。
///
/// 目前只有一项：TBM 16bpp 的位段布局。其余格式没有可选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DecodeOptions {
    /// TBM `colorBits == 16` 时的位段布局
    pub tbm16: Tbm16Layout,
}

impl Default for DecodeOptions {
    fn default() -> Self {
        Self {
            tbm16: Tbm16Layout::DEFAULT,
        }
    }
}

impl DecodeOptions {
    /// 显式指定 TBM 16bpp 布局。
    pub const fn with_tbm16(tbm16: Tbm16Layout) -> Self {
        Self { tbm16 }
    }
}

/// 解析表：每个分块的像素按哪种规则转成 RGBA8。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PixelFormat {
    /// `T32 ` / TBM `colorBits == 32`（兼容分支）：`B,G,R,A`
    Bgra8888,
    /// TBM `colorBits == 24`：`B,G,R`，alpha 恒 255
    Bgr888,
    /// `4444`：ARGB4444
    Argb4444,
    /// `1555`：ARGB1555
    Argb1555,
    /// TBM `colorBits == 16`：带布局分支的 5-5-5
    Tbm16Rgb555(Tbm16Layout),
}

impl PixelFormat {
    /// 每像素占用的**源**字节数。
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Bgra8888 => 4,
            Self::Bgr888 => 3,
            Self::Argb4444 | Self::Argb1555 | Self::Tbm16Rgb555(_) => 2,
        }
    }

    /// 按 magic 与 TBM 的 `colorBits` 选格式。
    pub fn from_parts(
        kind: ImageKind,
        color_bits: Option<u32>,
        opts: DecodeOptions,
    ) -> Result<Self, ImageError> {
        match kind {
            ImageKind::T32 => Ok(Self::Bgra8888),
            ImageKind::T32_4444 => Ok(Self::Argb4444),
            ImageKind::T32_1555 => Ok(Self::Argb1555),
            ImageKind::Tbm => match color_bits {
                Some(16) => Ok(Self::Tbm16Rgb555(opts.tbm16)),
                Some(24) => Ok(Self::Bgr888),
                // PC 版没有 32bpp TBM（docs/03 §8.2⑦）。这里按 BGRA 兼容处理并标注未验证。
                Some(32) => Ok(Self::Bgra8888),
                Some(other) => Err(ImageError::BadColorBits(other)),
                None => Err(ImageError::BadColorBits(0)),
            },
        }
    }
}

/// 5 位 → 8 位扩展：复制高位，`0b11111 → 255`。
#[inline]
const fn expand5(c: u16) -> u8 {
    (((c << 3) | (c >> 2)) & 0xFF) as u8
}

/// 把一行源像素（`src.len() == width * bpp`）转成一行 RGBA8（`dst.len() == width * 4`）。
///
/// 长度不匹配时按较短的那一方处理（`zip` 语义），不会 panic：
/// 长度在 `tiles` 层已经用 `pitch` 精确算过，这里只是多一道保险。
pub(crate) fn convert_row(fmt: PixelFormat, src: &[u8], dst: &mut [u8]) {
    debug_assert_eq!(src.len(), dst.len() / 4 * fmt.bytes_per_pixel());
    match fmt {
        PixelFormat::Bgra8888 => {
            for (s, d) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }
        PixelFormat::Bgr888 => {
            for (s, d) in src.chunks_exact(3).zip(dst.chunks_exact_mut(4)) {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = 0xFF;
            }
        }
        PixelFormat::Argb4444 => {
            for (s, d) in src.chunks_exact(2).zip(dst.chunks_exact_mut(4)) {
                let v = u16::from_le_bytes([s[0], s[1]]);
                // 4 位 → 8 位：c * 17（等价于复制高低 4 位）
                d[0] = ((v >> 8) & 0xF) as u8 * 17;
                d[1] = ((v >> 4) & 0xF) as u8 * 17;
                d[2] = (v & 0xF) as u8 * 17;
                d[3] = ((v >> 12) & 0xF) as u8 * 17;
            }
        }
        PixelFormat::Argb1555 => {
            for (s, d) in src.chunks_exact(2).zip(dst.chunks_exact_mut(4)) {
                let v = u16::from_le_bytes([s[0], s[1]]);
                d[0] = expand5((v >> 10) & 0x1F);
                d[1] = expand5((v >> 5) & 0x1F);
                d[2] = expand5(v & 0x1F);
                d[3] = if v & 0x8000 != 0 { 0xFF } else { 0x00 };
            }
        }
        PixelFormat::Tbm16Rgb555(Tbm16Layout::A1R5G5B5) => {
            for (s, d) in src.chunks_exact(2).zip(dst.chunks_exact_mut(4)) {
                let v = u16::from_le_bytes([s[0], s[1]]);
                d[0] = expand5((v >> 11) & 0x1F);
                d[1] = expand5((v >> 6) & 0x1F);
                d[2] = expand5((v >> 1) & 0x1F);
                d[3] = if v & 0x8000 != 0 { 0xFF } else { 0x00 };
            }
        }
        PixelFormat::Tbm16Rgb555(Tbm16Layout::X1R5G5B5) => {
            for (s, d) in src.chunks_exact(2).zip(dst.chunks_exact_mut(4)) {
                let v = u16::from_le_bytes([s[0], s[1]]);
                d[0] = expand5((v >> 10) & 0x1F);
                d[1] = expand5((v >> 5) & 0x1F);
                d[2] = expand5(v & 0x1F);
                d[3] = 0xFF;
            }
        }
    }
}
