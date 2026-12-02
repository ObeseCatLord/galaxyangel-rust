//! 解码错误。
//!
//! 容器里**没有文件名**，出问题时只能靠调用方手里的 hash 加这里的字段定位。
//! 因此每个变体都尽量带上「哪个偏移 / 第几块 / 值是多少」。
//!
//! 所有错误都由检查产生，**没有任何 `panic!` 路径**：畸形输入只会拿到 `Err`。

use std::fmt;

/// 图像解码 / 头部解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// 数据太短，连头部都读不满。
    TooShort {
        /// 至少需要多少字节
        need: usize,
        /// 实际给了多少
        got: usize,
    },
    /// 前 4 字节不是本作 PC 版出现过的四种 magic，按「未知一律报错」处理（docs/03 §11.4#1）。
    UnknownMagic([u8; 4]),
    /// magic 属于 Xbox / 新版分支（`T8aB`、`TBMD` 等）。
    ///
    /// 这些变体要么是**大端**、要么头长不同（T32 为 0x24 / 0x2C，TBM 为 0x2C / 0x34），
    /// 按 PC 规则硬解只会得到垃圾图，所以显式报错而不是猜（docs/03 §8.2①）。
    XboxVariant([u8; 4]),
    /// `parts == 0`。PC 版不会出现（实测最小值 1），这是 Xbox 的裸像素变体（docs/03 §8.2④）。
    NoParts,
    /// 宽或高为 0 / 超过 [`crate::header::MAX_SIDE`]。
    BadDimensions {
        /// 头部 0x14 读出的宽
        width: u32,
        /// 头部 0x18 读出的高
        height: u32,
    },
    /// 宽高各自合法，但像素总量超过上限（防御畸形头导致的超大分配）。
    TooLarge {
        /// 头部 0x14 读出的宽
        width: u32,
        /// 头部 0x18 读出的高
        height: u32,
        /// 上限，单位：像素
        limit: u32,
    },
    /// TBM `0x20` 字段（`colorBits`）不是 16 / 24（以及兼容分支 32）。
    BadColorBits(u32),
    /// 分块偏移表越出数据范围。
    BlockTableOutOfRange {
        /// 表起点（T32 0x20 / TBM 0x28）
        table_offset: u64,
        /// 表需要的字节数（`4 * parts`）
        need: u64,
        /// 实际数据长度
        len: usize,
    },
    /// 第 `index` 块的 16 字节目录项越界。
    BlockHeaderOutOfRange {
        /// 块下标
        index: u32,
        /// 块偏移表里给出的绝对偏移
        offset: u64,
        /// 实际数据长度
        len: usize,
    },
    /// 第 `index` 块的像素区越界（数据被截断或偏移被改坏）。
    BlockPixelsOutOfRange {
        /// 块下标
        index: u32,
        /// 块偏移表里给出的绝对偏移
        offset: u64,
        /// 像素区需要的字节数（`pitch * h`）
        need: u64,
        /// 实际数据长度
        len: usize,
    },
    /// 第 `index` 块的矩形非法：负坐标或非正尺寸。
    ///
    /// PC 实测负坐标 0 例、非正尺寸 0 例（docs/03 §8.2⑤），所以这里报错，
    /// 不做「裁剪复原」那种隐形修复。
    BadBlockRect {
        /// 块下标
        index: u32,
        /// 块左边界
        x: i32,
        /// 块上边界
        y: i32,
        /// 块宽
        width: i32,
        /// 块高
        height: i32,
    },
    /// 偏移 / 长度计算溢出（畸形数据）。
    ArithmeticOverflow {
        /// 溢出发生的位置描述，如 `"pitch*h"`
        what: &'static str,
    },
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "数据太短：需要至少 {need} 字节，只有 {got} 字节")
            }
            Self::UnknownMagic(m) => write!(
                f,
                "未知 magic {}（本作只有 T32 / 4444 / 1555 / TBM ）",
                show_magic(m)
            ),
            Self::XboxVariant(m) => write!(
                f,
                "magic {} 属于 Xbox/新版分支（大端或头长不同），本作零出现，拒绝按 PC 规则硬解",
                show_magic(m)
            ),
            Self::NoParts => write!(f, "分块数 parts = 0，PC 版不会出现（最小值 1）"),
            Self::BadDimensions { width, height } => {
                write!(
                    f,
                    "宽高非法：{width}×{height}（要求 1..={}）",
                    crate::header::MAX_SIDE
                )
            }
            Self::TooLarge {
                width,
                height,
                limit,
            } => write!(
                f,
                "画布过大：{width}×{height} = {} 像素，上限 {limit}",
                u64::from(*width) * u64::from(*height)
            ),
            Self::BadColorBits(bits) => {
                write!(f, "TBM colorBits = {bits}，本作只有 16 / 24")
            }
            Self::BlockTableOutOfRange {
                table_offset,
                need,
                len,
            } => write!(
                f,
                "分块偏移表越界：表在 0x{table_offset:X}，需要 {need} 字节，数据只有 {len} 字节"
            ),
            Self::BlockHeaderOutOfRange { index, offset, len } => write!(
                f,
                "第 {index} 块的 16 字节目录项越界：块偏移 0x{offset:X}，数据只有 {len} 字节"
            ),
            Self::BlockPixelsOutOfRange {
                index,
                offset,
                need,
                len,
            } => write!(
                f,
                "第 {index} 块像素越界：块偏移 0x{offset:X}，需要 {need} 字节，数据只有 {len} 字节"
            ),
            Self::BadBlockRect {
                index,
                x,
                y,
                width,
                height,
            } => write!(
                f,
                "第 {index} 块矩形非法：x={x} y={y} w={width} h={height}（要求 x,y>=0 且 w,h>0）"
            ),
            Self::ArithmeticOverflow { what } => write!(f, "偏移/长度计算溢出：{what}"),
        }
    }
}

impl std::error::Error for ImageError {}

/// 把 4 字节 magic 渲染成可读形式（不可打印字节写成 `\xNN`）。
fn show_magic(m: &[u8; 4]) -> String {
    let mut s = String::with_capacity(8);
    for &b in m {
        if (0x20..=0x7E).contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("\\x{b:02X}"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_covers_every_variant() {
        let list = [
            ImageError::TooShort { need: 32, got: 3 },
            ImageError::UnknownMagic(*b"RAT "),
            ImageError::XboxVariant(*b"TBMD"),
            ImageError::NoParts,
            ImageError::BadDimensions {
                width: 0,
                height: 10,
            },
            ImageError::TooLarge {
                width: 65535,
                height: 65535,
                limit: 1,
            },
            ImageError::BadColorBits(20),
            ImageError::BlockTableOutOfRange {
                table_offset: 0x20,
                need: 400,
                len: 64,
            },
            ImageError::BlockHeaderOutOfRange {
                index: 3,
                offset: 999,
                len: 64,
            },
            ImageError::BlockPixelsOutOfRange {
                index: 0,
                offset: 0x24,
                need: 4096,
                len: 100,
            },
            ImageError::BadBlockRect {
                index: 1,
                x: -1,
                y: 0,
                width: 4,
                height: 4,
            },
            ImageError::ArithmeticOverflow { what: "pitch" },
        ];
        for e in &list {
            let s = e.to_string();
            assert!(!s.is_empty(), "{e:?} 的 Display 为空");
        }
        assert!(list[1].to_string().contains("RAT "));
        // 不可打印字节要被转义，不能把控制字符塞进日志
        let weird = ImageError::UnknownMagic([0x00, 0x1F, b'A', 0xFF]);
        assert!(weird.to_string().contains("\\x00"));
        assert!(weird.to_string().contains("\\xFF"));
    }
}
