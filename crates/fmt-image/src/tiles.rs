//! 分块（tile）目录：每个分块 = **16 字节矩形描述** + 紧随其后的像素。
//!
//! ```text
//! ofs+0x00  i32 LE  x        本块在画布中的左边界
//! ofs+0x04  i32 LE  y        上边界
//! ofs+0x08  i32 LE  w        宽（像素）
//! ofs+0x0C  i32 LE  h        高（像素）
//! ofs+0x10  u8[]    像素     pitch × h 字节，pitch = (w*bpp + 3) & !3
//! ```
//!
//! 这套骨架 **T32 家族和 TBM 完全一致**，只有 `bpp` 的来源不同
//! （T32 看 magic，TBM 看 `colorBits`）。所以本模块对两种格式共用。
//!
//! 注意两点实测结论（docs/03 §3.4 / §4.4）：
//!
//! * 块矩形**不是** 256 网格：单块图常常四周内缩（如 `(1,2,100,116)`），
//!   所以绝不能假设「块 = 网格单元」；
//! * 块在文件里首尾相接，最后一块的终点**恰好等于**数据长度
//!   （实测 4701/4701），可以用 [`Tile::end`] 做自校验。

use crate::error::ImageError;
use crate::header::{read_i32_le, read_u32_le, BLOCK_HEADER_LEN};

/// 一个分块及其像素切片（**零拷贝**，直接借原始载荷）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile<'a> {
    /// 在偏移表里的下标（出错时报它）
    pub index: u32,
    /// 块目录项在载荷里的绝对偏移
    pub offset: u32,
    /// 画布左边界（PC 实测恒 ≥ 0）
    pub x: i32,
    /// 画布上边界（PC 实测恒 ≥ 0）
    pub y: i32,
    /// 块宽（像素）
    pub width: u32,
    /// 块高（像素）
    pub height: u32,
    /// 行距，4 字节对齐；`pixels.len() == pitch * height`
    pub pitch: usize,
    /// 像素数据（已 4 字节对齐的行距）
    pub pixels: &'a [u8],
}

impl Tile<'_> {
    /// 本块在载荷里的结束偏移（不含任何尾部填充）。
    ///
    /// 实测「最后一块的 `end()` 恰好等于载荷长度」在 4701/4701 条上成立，
    /// 集成测试里拿它当结构自校验。
    pub fn end(&self) -> u64 {
        u64::from(self.offset) + BLOCK_HEADER_LEN as u64 + self.pixels.len() as u64
    }
}

/// 分块迭代器。逐块解析，**不一次性分配**。
///
/// 用 `Result` 作 `Item`：某一块坏掉时能明确告诉调用方是哪一块，
/// 而不是整张图静默变空白。
pub struct Tiles<'a> {
    data: &'a [u8],
    table_offset: usize,
    count: u32,
    next: u32,
    bpp: usize,
}

impl<'a> Tiles<'a> {
    /// 由 [`crate::Header::tiles`] 创建；调用前偏移表的位置与大小必须已校验过。
    pub(crate) fn new(data: &'a [u8], table_offset: usize, count: u32, bpp: usize) -> Self {
        Self {
            data,
            table_offset,
            count,
            next: 0,
            bpp,
        }
    }

    /// 分块总数。
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// 还没吐出来的块数。
    pub const fn remaining(&self) -> u32 {
        self.count - self.next
    }
}

impl<'a> Iterator for Tiles<'a> {
    type Item = Result<Tile<'a>, ImageError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.count {
            return None;
        }
        let index = self.next;
        self.next += 1;
        Some(parse_tile(self.data, self.table_offset, index, self.bpp))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining() as usize;
        (n, Some(n))
    }
}

/// 解析第 `index` 块。
fn parse_tile(
    data: &[u8],
    table_offset: usize,
    index: u32,
    bpp: usize,
) -> Result<Tile<'_>, ImageError> {
    let ptr_at = table_offset
        .checked_add(
            (index as usize)
                .checked_mul(4)
                .ok_or(ImageError::ArithmeticOverflow {
                    what: "偏移表下标"
                })?,
        )
        .ok_or(ImageError::ArithmeticOverflow {
            what: "偏移表位置"
        })?;

    let offset = read_u32_le(data, ptr_at)?;
    let header_at = offset as usize;
    let header_end =
        header_at
            .checked_add(BLOCK_HEADER_LEN)
            .ok_or(ImageError::ArithmeticOverflow {
                what: "块目录项终点",
            })?;
    if header_end > data.len() {
        return Err(ImageError::BlockHeaderOutOfRange {
            index,
            offset: u64::from(offset),
            len: data.len(),
        });
    }

    let x = read_i32_le(data, header_at)?;
    let y = read_i32_le(data, header_at + 4)?;
    let width = read_i32_le(data, header_at + 8)?;
    let height = read_i32_le(data, header_at + 12)?;

    // PC 实测：负坐标 0 例、非正尺寸 0 例。按「不修复、只报错」处理（docs/03 §11.4#12）。
    if width <= 0 || height <= 0 || x < 0 || y < 0 {
        return Err(ImageError::BadBlockRect {
            index,
            x,
            y,
            width,
            height,
        });
    }
    let width = width as u32;
    let height = height as u32;

    // pitch = (w * bpp + 3) & !3 —— 四格式共用（docs/03 §8.3）
    let row_bytes = (width as usize)
        .checked_mul(bpp)
        .ok_or(ImageError::ArithmeticOverflow {
            what: "行宽 w*bpp"
        })?;
    let pitch = row_bytes
        .checked_add(3)
        .ok_or(ImageError::ArithmeticOverflow { what: "行距 +3" })?
        & !3usize;
    let need = pitch
        .checked_mul(height as usize)
        .ok_or(ImageError::ArithmeticOverflow {
            what: "像素总量 pitch*h",
        })?;

    let start = header_end;
    let end = start
        .checked_add(need)
        .ok_or(ImageError::ArithmeticOverflow { what: "块终点" })?;
    if end > data.len() {
        return Err(ImageError::BlockPixelsOutOfRange {
            index,
            offset: u64::from(offset),
            need: need as u64,
            len: data.len(),
        });
    }

    Ok(Tile {
        index,
        offset,
        x,
        y,
        width,
        height,
        pitch,
        pixels: &data[start..end],
    })
}
