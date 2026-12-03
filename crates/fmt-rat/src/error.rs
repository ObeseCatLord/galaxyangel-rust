//! 解析错误。
//!
//! 变体划分的原则：**每个变体都要能独立定位问题**。
//! 容器里没有文件名，出问题时调用方手里只有 hash + 这里的数字，
//! 所以每个错误都带偏移/下标/需要的字节数。
//!
//! 全部由检查产生，**没有任何 `panic!` 路径**。

use std::fmt;

/// `.rat` 解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RatError {
    /// 连 24 字节头都读不满。
    TooShort {
        /// 至少需要多少字节
        need: usize,
        /// 实际给了多少
        got: usize,
    },
    /// 前 4 字节不是 `"RAT "`。
    BadMagic([u8; 4]),
    /// `numObjects` 条 56 字节记录放不下。
    ///
    /// 这是「被改坏的巨大计数」的主要拦截面：先算清需要多少字节再分配，
    /// 所以畸形头不会触发天量 `Vec::with_capacity`。
    ObjectTablePastEof {
        /// 头部读出的对象数
        count: u32,
        /// 对象表结束后需要的字节数
        need: u64,
        /// 实际数据长度
        got: usize,
    },
    /// 第 `index` 条轨道的 8 字节头都放不下。
    TrackHeaderPastEof {
        /// 对象序号
        index: usize,
        /// 该轨道头在数据里的偏移
        at: u64,
        /// 实际数据长度
        got: usize,
    },
    /// 第 `index` 条轨道的关键帧放不下。
    KeysPastEof {
        /// 对象序号
        index: usize,
        /// 该轨道声明的关键帧数
        count: u32,
        /// 关键帧区结束后需要的字节数
        need: u64,
        /// 实际数据长度
        got: usize,
    },
    /// 解完所有轨道后仍剩下字节。
    ///
    /// **这是本 crate 最重要的错误**：958/958 个真实载荷都精确到 EOF，
    /// 出现残留就说明字段宽度/顺序理解错了（或者是被改坏的数据）。
    /// 不静默忽略，是因为静默会让错误延迟到画面上去。
    TrailingBytes {
        /// 解析消耗掉的字节数
        consumed: u64,
        /// 数据总长度
        len: usize,
    },
}

impl fmt::Display for RatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "RAT 太短: 至少 {need} 字节，实际 {got}")
            }
            Self::BadMagic(m) => {
                write!(f, "RAT 魔数不对: {:02X?}（应为 \"RAT \"）", m)
            }
            Self::ObjectTablePastEof { count, need, got } => write!(
                f,
                "对象表越界: numObjects={count} 需要 {need} 字节，数据只有 {got}"
            ),
            Self::TrackHeaderPastEof { index, at, got } => write!(
                f,
                "第 {index} 条轨道的头越界: 偏移 {at}，数据只有 {got} 字节"
            ),
            Self::KeysPastEof {
                index,
                count,
                need,
                got,
            } => write!(
                f,
                "第 {index} 条轨道的 {count} 个关键帧越界: 需要 {need} 字节，数据只有 {got}"
            ),
            Self::TrailingBytes { consumed, len } => write!(
                f,
                "RAT 解到 {consumed} 字节就停了，文件有 {len} 字节（残留 {} 字节）",
                len.saturating_sub(*consumed as usize)
            ),
        }
    }
}

impl std::error::Error for RatError {}
