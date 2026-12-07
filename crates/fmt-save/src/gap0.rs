//! `GAP0` 进度存档（881 / 62385 字节）。
//!
//! ```text
//! +0x00  char[4]  "GAP0"
//! +0x04  8×u16    SYSTEMTIME（年/月/星期/日/时/分/秒/毫秒）
//! +0x14  u32      内部块1长度，实测恒 28
//! +0x18  7×u32    未确认（docs/52 §七 U7）
//! +0x34  u32      记录块长度字段，实测恒 460
//! +0x38  ...      进度记录块（426 + n1 + n2 字节）
//! ...    399 B    未确认尾部
//! ```
//!
//! 证据：`docs/52` §一 1.4 / 1.5 / §三 3.2。
//!
//! # 只有两段是可靠的
//!
//! 1. **时间戳**：`+0x04..0x14` 是 `SYSTEMTIME` 的 8 个 `u16`，与 `GetLocalTime`
//!    的 16 字节输出同构（`sub_415CB0` 里 `GetLocalTime(v17+16)` 之后写入）。
//!    22 个真实进度档的「星期几」与「年月日算出来的星期」**逐个吻合**，
//!    年月日时分秒也都在合法范围内 —— 这条已被本 crate 的 `systemtime_is_consistent`
//!    测试在全量样本上钉住。
//! 2. **`flg` 位图**：记录块 `+0x000..0x0FF` 共 256 字节 = 2048 个 flag。
//!
//! 其余全部按「未确认」处理：原样存放、原样写回，**不解释语义**。
//!
//! # `flg` 那段 256 / 266 的坑
//!
//! `sub_41BE00` 的伪 C 写的是 `qmemcpy(a1, a2, 0x10A)` = 266 字节，看起来像
//! 「266 字节的位图」。机器码真相是**两次独立拷贝**：先 `mov ecx,64` + `rep movsd`
//! 拷 **256** 字节，再逐字段拷 **10** 字节（`docs/52` §五 有完整反汇编）。
//! 所以位图边界严格是 256，后面那 10 字节是独立字段 —— 本结构体按 256 切开，
//! 与 `FLG_COUNT = 2048` 对应。
//!
//! # `GAS1` 与 `GAP0` 是不是同一批文件
//!
//! 是：`save\ga00.sav` 是设置档（`GAS1`），`ga01..ga11` 是进度档（`GAP0`）。
//! 两者**不是**同一个结构的两种版本，不要试图互相转换。

use std::fmt;

/// `GAP0` 魔数。
pub const GAP0_MAGIC: [u8; 4] = *b"GAP0";

/// 固定头部长度（到记录块起点 `+0x38`）。
pub const HEADER_LEN: usize = 0x38;

/// `flg` 位图的字节数：2048 个 flag / 8。
///
/// 证据：`sub_41BE00` 机器码 `b9 40 00 00 00`（`mov ecx, 64` = 64 dword = 256 字节）
/// + `f3 a5`（`rep movsd`），见 `docs/52` §五。
pub const FLG_BYTES: usize = 256;

/// `flg` 的个数（2048）。
pub const FLG_COUNT: usize = FLG_BYTES * 8;

/// 记录块的**定长部分**长度（不含 `var1` / `var2` 数据）。
///
/// `0x1AA = 426` 来自 `sub_41BDE0` 的机器码
/// （`lea eax, [ecx+edx+0x1AA]`，`ecx = n2`、`edx = n1`，`docs/52` §三 3.2）。
/// 拆开正好是 `410 + 4 + 4 + 4 + 4`：410 字节定长字段 + 两个长度前缀 + 两个 u32 尾。
pub const RECORD_FIXED_LEN: usize = 426;

/// 记录块定长字段的长度（`+0x000..+0x19A`，410 字节）。
const RECORD_BODY_LEN: usize = 0x19A;

/// 记录块之后那段结构化尾部的标准长度（当记录数为 6 时：`111 + 48 * 6 = 399`）。
///
/// 22 个真实进度档**全部**是 399 字节（`111 + 48 * 6`，见 [`ProgressTrailer`]）。
/// 保留此常量用于长度校验与向后兼容的测试。
pub const TRAILER_TAIL_LEN: usize = 399;

/// [`ProgressTrailer`] 头部定长部分字节数：`4(version) + 2(word) + 1(byte) + 4(blob_len) + 92(blob) + 4(count) + 4(elem_size) = 111`。
pub const TRAILER_HEADER_LEN: usize = 111;

/// [`ProgressTrailer`] 版本号（`sub_41BC30`: `*(u32*)q = 3`）。
pub const TRAILER_VERSION: u32 = 3;

/// [`ProgressTrailer`] 内嵌 blob 长度（`sub_41BC30`: `*(u32*)(q+7) = 92`）。
pub const TRAILER_BLOB_LEN: usize = 92;

/// [`ProgressTrailer`] 每条记录的字节数（`sub_41BC30`: `*(u32*)(q+107) = 48`）。
pub const TRAILER_RECORD_SIZE: usize = 48;

/// [`ProgressTrailer`] 默认记录条数（22/22 真实存档均为 6）。
pub const TRAILER_DEFAULT_RECORDS: usize = 6;

/// 实际出现过的两种载荷长度（`docs/52` §一 1.4，本 crate 全量复核）。
pub const SMALL_LEN: usize = 881;
/// 见 [`SMALL_LEN`]。
pub const LARGE_LEN: usize = 62_385;

// ---------------------------------------------------------------------------
// 字段偏移（唯一定义点，理由同 gas1.rs 的说明：偏移写两遍会让「对称的错」蒙混过关）
// ---------------------------------------------------------------------------

/// `u16`，星期几（0 = 周日），`+0x08`。
const OFF_WEEKDAY: usize = 0x08;
/// 8×`u16` 时间戳起点。
const OFF_TIME: usize = 0x04;
/// `u32` 内部块1长度，`+0x14`。
const OFF_BLOCK1_LEN: usize = 0x14;
/// 7×`u32` 未确认，`+0x18`。
const OFF_UNKNOWN_18: usize = 0x18;
/// `u32` 记录块长度字段，`+0x34`。
const OFF_RECORD_LEN: usize = 0x34;
/// 记录块内：`flg` 位图起点。
const REC_OFF_FLG: usize = 0x000;
/// 记录块内：10 字节独立字段。
const REC_OFF_UNKNOWN_100: usize = 0x100;
/// 记录块内：20 字节。
const REC_OFF_UNKNOWN_10A: usize = 0x10A;
/// 记录块内：40 字节。
const REC_OFF_UNKNOWN_11E: usize = 0x11E;
/// 记录块内：40 字节。
const REC_OFF_UNKNOWN_146: usize = 0x146;
/// 记录块内：44 字节。
const REC_OFF_UNKNOWN_16E: usize = 0x16E;
/// 记录块内：`u32` var1 长度，`+0x19A`。
const REC_OFF_VAR1_LEN: usize = 0x19A;

/// `GAP0` 的失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gap0Error {
    /// 载荷太短。
    TooShort {
        /// 至少需要的字节数。
        need: usize,
        /// 实际拿到的字节数。
        got: usize,
    },
    /// 前 4 字节不是 `"GAP0"`。
    BadMagic([u8; 4]),
    /// `+0x14` 的内部块1长度不是 28（`sub_41B6C0` 里明确校验 `v5[4] == 28`）。
    BadBlock1Len(u32),
    /// 记录块长度不够容纳定长部分。
    RecordTooShort {
        /// 至少需要的字节数。
        need: usize,
        /// 实际拿到的字节数。
        got: usize,
    },
    /// `var1` / `var2` 的长度前缀会把数据切出界。
    BadVarLen {
        /// 是第几个变长块（1 或 2）。
        which: u8,
        /// 块里声明的长度。
        declared: u32,
        /// 声明位置之后实际剩余的字节数。
        available: usize,
    },
}

impl fmt::Display for Gap0Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "GAP0 载荷太短: 至少 {need} 字节，实际 {got}")
            }
            Self::BadMagic(m) => write!(f, "GAP0 魔数不对: {m:02X?}（应为 \"GAP0\"）"),
            Self::BadBlock1Len(n) => {
                write!(
                    f,
                    "GAP0 头部 +0x14 的内部块长度是 {n}，应为 28（sub_41B6C0 的校验）"
                )
            }
            Self::RecordTooShort { need, got } => {
                write!(
                    f,
                    "GAP0 记录块太短: 定长部分 {need} 字节，实际只有 {got} 字节"
                )
            }
            Self::BadVarLen {
                which,
                declared,
                available,
            } => write!(
                f,
                "GAP0 变长块{which} 声明 {declared} 字节，但后面只剩 {available} 字节"
            ),
        }
    }
}

impl std::error::Error for Gap0Error {}

/// 从 `+0x04` 起的 16 字节时间戳，语义与 Win32 `SYSTEMTIME` 一致。
///
/// 保留**原样**的 8 个 `u16` 而不是转成 `std::time`：`SYSTEMTIME` 里有个
/// 「星期几」字段是**冗余**的（可由年月日算出），原版写的是 `GetLocalTime` 的
/// 返回值。转成 `chrono` 式类型就必须在「信谁的星期几」上做选择，而这里
/// 没有任何理由替原版做这个选择 —— 原样存、原样写。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SaveTime {
    /// `wYear`，`+0x04`。真实样本恒 2025。
    pub year: u16,
    /// `wMonth`，`+0x06`，1..=12。
    pub month: u16,
    /// `wDayOfWeek`，`+0x08`，0 = 周日。**原样保留**，不与年月日重新推算比对。
    pub day_of_week: u16,
    /// `wDay`，`+0x0A`，1..=31。
    pub day: u16,
    /// `wHour`，`+0x0C`。
    pub hour: u16,
    /// `wMinute`，`+0x0E`。
    pub minute: u16,
    /// `wSecond`，`+0x10`。
    pub second: u16,
    /// `wMilliseconds`，`+0x12`。
    pub millisecond: u16,
}

impl SaveTime {
    /// 解析 8 个 `u16`（小端）。
    fn from_words(w: [u16; 8]) -> Self {
        Self {
            year: w[0],
            month: w[1],
            day_of_week: w[2],
            day: w[3],
            hour: w[4],
            minute: w[5],
            second: w[6],
            millisecond: w[7],
        }
    }

    /// 拆回 8 个 `u16`（小端）。
    fn to_words(self) -> [u16; 8] {
        [
            self.year,
            self.month,
            self.day_of_week,
            self.day,
            self.hour,
            self.minute,
            self.second,
            self.millisecond,
        ]
    }

    /// 各字段是否都落在 `SYSTEMTIME` 的合法范围内。
    ///
    /// 只做范围判断，**不**判断「年月日是否存在」（不引入日历逻辑）。
    /// 用途是给解析后的样本做一致性断言；解析本身不因它失败 ——
    /// 一个时间戳奇怪的存档仍然是可以读的存档，不该因此拒绝载入。
    pub fn is_in_range(&self) -> bool {
        (1970..=9999).contains(&self.year)
            && (1..=12).contains(&self.month)
            && self.day_of_week <= 6
            && (1..=31).contains(&self.day)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
            && self.millisecond < 1000
    }
}

/// 进度记录块：定长 410 字节 + `var1` + `var2` + 两个 u32 尾（共 426 + n1 + n2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressRecord {
    /// ★ `flg`：2048 个 flag 的 256 字节位图，记录块 `+0x000..+0x0FF`。
    ///
    /// 语义（bit N = flag N）与「置位在字节内是 LSB 优先」来自
    /// `sub_41E490` / `0x41C250` 的 `>> (a2 % 8) & 1`，与 [`Self::flg_get`] 一致。
    ///
    /// ⚠ 「flag N 对应哪段剧情」**未确认**（`docs/52` §七 U2），所以这里只提供
    /// 位级读写，不提供任何命名常量。
    pub flg: [u8; FLG_BYTES],
    /// `+0x100` 起 10 字节，未确认。
    ///
    /// TODO(`docs/52` §七 U3)：这段与 `flg` 位图**分属两个语义**
    /// （机器码是两次独立拷贝），但各自含义没查到。
    pub unknown_100: [u8; 10],
    /// `+0x10A` 起 20 字节，未确认。TODO(`docs/52` §七 U3)。
    pub unknown_10a: [u8; 20],
    /// `+0x11E` 起 40 字节，未确认。TODO(`docs/52` §七 U3)。
    pub unknown_11e: [u8; 40],
    /// `+0x146` 起 40 字节，未确认。TODO(`docs/52` §七 U3)。
    ///
    /// ⚠ `docs/52` §1.5 记这次拷贝的**源**是内存结构 `a2+82`（不是 `a2+326`），
    /// 也就是「目标连续、源不连续」。落盘时目标仍是连续的 40 字节，所以按字节透传
    /// 不影响往返；但若将来要做「内存结构 ↔ 记录」的映射，这个错位必须重新核对。
    pub unknown_146: [u8; 40],
    /// `+0x16E` 起 44 字节，未确认。TODO(`docs/52` §七 U3)。
    pub unknown_16e: [u8; 44],
    /// `+0x19A` 起：变长块1。**整块不透明**，长度由 `+0x19A` 的前缀决定。
    ///
    /// 实测两种取值：0（16 个样本）或 **61124**（6 个样本，与「大进度档」62385 对应）。
    /// TODO(`docs/52` §七 U3)：内容未解析。
    pub var1: Vec<u8>,
    /// 变长块2。紧接在 `var1` 之后，长度由它自己的 u32 前缀决定。
    ///
    /// 实测：`var1` 为空时它也是空；`var1 = 61124` 时它是 **380**。
    /// TODO(`docs/52` §七 U3)。
    pub var2: Vec<u8>,
    /// `var2` 之后两个 u32，未确认。
    ///
    /// 22 个样本里第一个恒为 **1**，第二个轮换出现 `0 / 1 / 3`。
    /// 因为观察到「恒为 1」，唯一能说的事实就是「不是随机垃圾」，语义仍未确认。
    pub unknown_tail_u32: [u32; 2],
}

impl ProgressRecord {
    /// 定长部分字节数（410）。
    pub const BODY_LEN: usize = RECORD_BODY_LEN;

    /// 取 flag `n`（`n < 2048`）。
    ///
    /// 越界返回 `false` 而不是 panic：调用方（UI / 脚本 VM）的 flag id 来自不可信输入。
    /// 位序按 `(byte >> (n % 8)) & 1`，与 `0x41C250` 一致。
    pub fn flg_get(&self, n: usize) -> bool {
        self.flg.get(n / 8).is_some_and(|b| (b >> (n % 8)) & 1 != 0)
    }

    /// 置位 flag `n`；越界时**什么都不做**（同上，不 panic）。
    pub fn flg_set(&mut self, n: usize) {
        if let Some(b) = self.flg.get_mut(n / 8) {
            *b |= 1 << (n % 8);
        }
    }

    /// 清除 flag `n`；越界时什么都不做。
    pub fn flg_clear(&mut self, n: usize) {
        if let Some(b) = self.flg.get_mut(n / 8) {
            *b &= !(1 << (n % 8));
        }
    }

    /// 置位的 flag 共多少个（`docs/52` §五 用这个数当「周目推进」指标）。
    pub fn flg_popcount(&self) -> u32 {
        self.flg.iter().map(|b| b.count_ones()).sum()
    }

    /// 全部置位的 flag id，升序。
    pub fn flg_set_ids(&self) -> Vec<usize> {
        (0..FLG_COUNT).filter(|&n| self.flg_get(n)).collect()
    }

    /// 整个记录块的字节数（`426 + var1 + var2`）。
    pub fn len(&self) -> usize {
        RECORD_FIXED_LEN + self.var1.len() + self.var2.len()
    }

    /// 永远为 `false`（记录块定长部分恒非空）。存在只是为了 `len()` 有配套方法。
    pub fn is_empty(&self) -> bool {
        false
    }

    /// 解析记录块（从 `+0x38` 起到载荷末尾之前的任意长度）。
    pub fn parse(data: &[u8]) -> Result<Self, Gap0Error> {
        // 定长部分 410 字节 + 两个 u32 长度前缀 = 418 字节是绝对下限
        if data.len() < RECORD_BODY_LEN + 8 {
            return Err(Gap0Error::RecordTooShort {
                need: RECORD_BODY_LEN + 8,
                got: data.len(),
            });
        }
        let flg = {
            let mut f = [0u8; FLG_BYTES];
            f.copy_from_slice(&data[REC_OFF_FLG..REC_OFF_FLG + FLG_BYTES]);
            f
        };

        // 五段定长未知区的长度（10 / 20 / 40 / 40 / 44）在常量里已经写成
        // 「起点 + 宽度」的形式，这里按下标直接切，切片越界会 panic，
        // 但上面的长度检查已经保证 `REC_OFF_UNKNOWN_16E + 44 == 410` 且在界内。
        let slice = |off: usize, len: usize| -> Vec<u8> { data[off..off + len].to_vec() };
        let u100 = slice(REC_OFF_UNKNOWN_100, 10);
        let u10a = slice(REC_OFF_UNKNOWN_10A, 20);
        let u11e = slice(REC_OFF_UNKNOWN_11E, 40);
        let u146 = slice(REC_OFF_UNKNOWN_146, 40);
        let u16e = slice(REC_OFF_UNKNOWN_16E, 44);

        let mut at = REC_OFF_VAR1_LEN;
        let n1 = read_u32(data, at).ok_or(Gap0Error::RecordTooShort {
            need: at + 4,
            got: data.len(),
        })? as usize;
        at += 4;
        let var1 = Self::take_block(data, &mut at, n1, 1)?;

        let n2 = read_u32(data, at).ok_or(Gap0Error::BadVarLen {
            which: 2,
            declared: 0,
            available: data.len().saturating_sub(at),
        })? as usize;
        at += 4;
        let var2 = Self::take_block(data, &mut at, n2, 2)?;

        let t0 = read_u32(data, at).ok_or(Gap0Error::BadVarLen {
            which: 2,
            declared: 0,
            available: data.len().saturating_sub(at),
        })?;
        let t1 = read_u32(data, at + 4).ok_or(Gap0Error::BadVarLen {
            which: 2,
            declared: 0,
            available: data.len().saturating_sub(at + 4),
        })?;

        Ok(Self {
            flg,
            unknown_100: u100.try_into().expect("长度 10"),
            unknown_10a: u10a.try_into().expect("长度 20"),
            unknown_11e: u11e.try_into().expect("长度 40"),
            unknown_146: u146.try_into().expect("长度 40"),
            unknown_16e: u16e.try_into().expect("长度 44"),
            var1,
            var2,
            unknown_tail_u32: [t0, t1],
        })
    }

    /// 切出一段变长块并推进游标；越界时报 `BadVarLen` 而不是 panic。
    fn take_block(
        data: &[u8],
        at: &mut usize,
        len: usize,
        which: u8,
    ) -> Result<Vec<u8>, Gap0Error> {
        let end = at.checked_add(len).ok_or(Gap0Error::BadVarLen {
            which,
            declared: u32::try_from(len).unwrap_or(u32::MAX),
            available: data.len().saturating_sub(*at),
        })?;
        let s = data.get(*at..end).ok_or(Gap0Error::BadVarLen {
            which,
            declared: u32::try_from(len).unwrap_or(u32::MAX),
            available: data.len().saturating_sub(*at),
        })?;
        *at = end;
        Ok(s.to_vec())
    }

    /// 序列化记录块（定长 426 字节 + var1 + var2）。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len());
        out.extend_from_slice(&self.flg);
        out.extend_from_slice(&self.unknown_100);
        out.extend_from_slice(&self.unknown_10a);
        out.extend_from_slice(&self.unknown_11e);
        out.extend_from_slice(&self.unknown_146);
        out.extend_from_slice(&self.unknown_16e);
        debug_assert_eq!(out.len(), REC_OFF_VAR1_LEN, "定长部分应正好 410 字节");
        out.extend_from_slice(&(self.var1.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.var1);
        out.extend_from_slice(&(self.var2.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.var2);
        out.extend_from_slice(&self.unknown_tail_u32[0].to_le_bytes());
        out.extend_from_slice(&self.unknown_tail_u32[1].to_le_bytes());
        out
    }
}

impl Default for ProgressRecord {
    fn default() -> Self {
        Self {
            flg: [0; FLG_BYTES],
            unknown_100: [0; 10],
            unknown_10a: [0; 20],
            unknown_11e: [0; 40],
            unknown_146: [0; 40],
            unknown_16e: [0; 44],
            var1: Vec::new(),
            var2: Vec::new(),
            // 实测 22/22 的第一个尾 u32 都是 1，所以默认值取 1 而不是 0 ——
            // 「新档」更接近原版的形状。这是**默认值**，不是「已确认语义」。
            unknown_tail_u32: [1, 0],
        }
    }
}

/// `GAP0` 记录块之后的结构化尾部（`sub_41BC30` / `sub_415B00`）。
///
/// 布局（共 `111 + 48 * records.len()` 字节，当 `records.len() == 6` 时正好 399 字节）：
///
/// ```text
/// +0x00  u32        version    (= 3)
/// +0x04  u16        word       (SaveData+0x278)
/// +0x06  u8         byte       (SaveData+0x27A)
/// +0x07  u32        blob_len   (= 92 = 0x5C)
/// +0x0B  [u8; 92]   blob       (SaveData+0x27C)
/// +0x67  u32        count      (= records.len())
/// +0x6B  u32        elem_size  (= 48)
/// +0x6F  count*48B  records    (每条 48 字节)
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressTrailer {
    /// 尾部版本号（`sub_41BC30` 恒写 `3`）。
    pub version: u32,
    /// `SaveData+0x278`（`a2+488`）的 `u16`。
    pub word: u16,
    /// `SaveData+0x27A`（`a2+490`）的 `u8`。
    pub byte: u8,
    /// `SaveData+0x27C`（`a2+492`）的 92 字节块。
    pub blob: [u8; TRAILER_BLOB_LEN],
    /// 变长记录数组，每条 48 字节（22/22 真实存档均为 6 条）。
    pub records: Vec<[u8; TRAILER_RECORD_SIZE]>,
}

impl Default for ProgressTrailer {
    fn default() -> Self {
        Self {
            version: TRAILER_VERSION,
            word: 0,
            byte: 0,
            blob: [0; TRAILER_BLOB_LEN],
            records: vec![[0; TRAILER_RECORD_SIZE]; TRAILER_DEFAULT_RECORDS],
        }
    }
}

impl ProgressTrailer {
    /// 解析结构化尾部。若字节布局不满足 `version == 3`、`blob_len == 92`、
    /// `elem_size == 48` 或总长不等于 `111 + 48 * count`，返回 `None`
    /// （调用方可回退使用不透明的 `after_record`）。
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < TRAILER_HEADER_LEN {
            return None;
        }
        let version = read_u32(data, 0)?;
        if version != TRAILER_VERSION {
            return None;
        }
        let word = u16::from_le_bytes([data[4], data[5]]);
        let byte = data[6];
        let blob_len = read_u32(data, 7)? as usize;
        if blob_len != TRAILER_BLOB_LEN {
            return None;
        }
        let mut blob = [0u8; TRAILER_BLOB_LEN];
        blob.copy_from_slice(&data[11..11 + TRAILER_BLOB_LEN]);

        let count = read_u32(data, 103)? as usize;
        let elem_size = read_u32(data, 107)? as usize;
        if elem_size != TRAILER_RECORD_SIZE {
            return None;
        }
        let expected_len = count
            .checked_mul(TRAILER_RECORD_SIZE)
            .and_then(|n| TRAILER_HEADER_LEN.checked_add(n))?;
        if data.len() != expected_len {
            return None;
        }

        let mut records = Vec::with_capacity(count);
        for chunk in data[TRAILER_HEADER_LEN..].chunks_exact(TRAILER_RECORD_SIZE) {
            let mut rec = [0u8; TRAILER_RECORD_SIZE];
            rec.copy_from_slice(chunk);
            records.push(rec);
        }

        Some(Self {
            version,
            word,
            byte,
            blob,
            records,
        })
    }

    /// 序列化为 `111 + 48 * records.len()` 字节。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len());
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&self.word.to_le_bytes());
        out.push(self.byte);
        out.extend_from_slice(&(TRAILER_BLOB_LEN as u32).to_le_bytes());
        out.extend_from_slice(&self.blob);
        out.extend_from_slice(&(self.records.len() as u32).to_le_bytes());
        out.extend_from_slice(&(TRAILER_RECORD_SIZE as u32).to_le_bytes());
        for rec in &self.records {
            out.extend_from_slice(rec);
        }
        debug_assert_eq!(out.len(), self.len());
        out
    }

    /// 序列化后的字节数（`111 + 48 * records.len()`）。
    pub fn len(&self) -> usize {
        TRAILER_HEADER_LEN + self.records.len() * TRAILER_RECORD_SIZE
    }

    /// 恒为 `false`（头部至少 111 字节）。
    pub fn is_empty(&self) -> bool {
        false
    }
}

/// 一个完整的 `GAP0` 进度存档。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgressSave {
    /// `+0x04` 的 `SYSTEMTIME`。
    pub time: SaveTime,
    /// `+0x14` 内部块1长度，实测恒 28（`sub_41B6C0` 明确校验）。
    pub block1_len: u32,
    /// `+0x18..+0x33` 的 7 个 u32，未确认。
    ///
    /// TODO(`docs/52` §七 U7)：只观察到取值集合（`+0x18` ∈ {1..10}、
    /// `+0x20` ∈ {102, 300, 700, …}），没找到写入它们的代码。
    pub unknown_18: [u32; 7],
    /// `+0x34` 的记录块长度字段，22/22 实测恒 **460**。
    ///
    /// ⚠ 名字沿用 `docs/52` §1.4，但**它与实际记录块长度对不上**：
    /// `sub_41BDE0` 的公式给出记录块 = `426 + n1 + n2`（881 档是 426）。
    /// 460 与 426 差 34，这个差没有任何证据解释。
    /// TODO(`docs/52` §七 U7 相关)：460 到底是什么的「长度」未确认。
    /// 本 crate 原样保留该字段，不用它做任何切分。
    pub record_len: u32,
    /// `+0x38` 起的记录块。
    pub record: ProgressRecord,
    /// 记录块之后那段 399 字节。
    ///
    /// TODO(`docs/52` §七 U3)：**完全未确认**。22/22 样本都是 399 字节，
    /// 内容随存档变化（比如 `save\ga02` 开头是 `03 00 00 00 02 0e 1e 5c …`）。
    /// 原样透传，不解析、不声称是「填充」。
    pub after_record: Vec<u8>,
}

impl ProgressSave {
    /// 解析整段 `GAP0` 载荷（881 或 62385 字节，但**不按长度判定**）。
    ///
    /// 判断只依赖结构自洽：头 → 记录块（按长度前缀切）→ 剩余字节全部归
    /// [`Self::after_record`]。这样即使将来出现第三种长度也能读，
    /// 而不会因为「不是 881/62385」就拒绝一个结构完好的存档。
    pub fn parse(data: &[u8]) -> Result<Self, Gap0Error> {
        if data.len() < HEADER_LEN {
            return Err(Gap0Error::TooShort {
                need: HEADER_LEN,
                got: data.len(),
            });
        }
        let magic = [data[0], data[1], data[2], data[3]];
        if magic != GAP0_MAGIC {
            return Err(Gap0Error::BadMagic(magic));
        }
        let mut words = [0u16; 8];
        for (i, w) in words.iter_mut().enumerate() {
            let at = OFF_TIME + i * 2;
            *w = u16::from_le_bytes([data[at], data[at + 1]]);
        }
        let stored_weekday = u16::from_le_bytes([data[OFF_WEEKDAY], data[OFF_WEEKDAY + 1]]);
        let mut time = SaveTime::from_words(words);
        // from_words 读的就是同一处，这里显式对一次，避免 OFF_WEEKDAY 将来改错没人发现
        debug_assert_eq!(time.day_of_week, stored_weekday);
        time.day_of_week = stored_weekday;

        let block1_len = read_u32(data, OFF_BLOCK1_LEN).expect("HEADER_LEN 已保证");
        if block1_len != 28 {
            return Err(Gap0Error::BadBlock1Len(block1_len));
        }
        let mut unknown_18 = [0u32; 7];
        for (i, v) in unknown_18.iter_mut().enumerate() {
            *v = read_u32(data, OFF_UNKNOWN_18 + i * 4).expect("HEADER_LEN 已保证");
        }
        let record_len = read_u32(data, OFF_RECORD_LEN).expect("HEADER_LEN 已保证");

        let record = ProgressRecord::parse(&data[HEADER_LEN..])?;
        let consumed = HEADER_LEN + record.len();
        let after_record = data.get(consumed..).unwrap_or(&[]).to_vec();

        Ok(Self {
            time,
            block1_len,
            unknown_18,
            record_len,
            record,
            after_record,
        })
    }

    /// 序列化整段 `GAP0` 载荷。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_LEN + self.record.len() + self.after_record.len());
        out.extend_from_slice(&GAP0_MAGIC);
        for w in self.time.to_words() {
            out.extend_from_slice(&w.to_le_bytes());
        }
        out.extend_from_slice(&self.block1_len.to_le_bytes());
        for v in self.unknown_18 {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&self.record_len.to_le_bytes());
        debug_assert_eq!(out.len(), HEADER_LEN, "头部应正好 0x38 字节");
        out.extend_from_slice(&self.record.to_bytes());
        out.extend_from_slice(&self.after_record);
        out
    }

    /// 整个载荷应有多少字节。
    pub fn len(&self) -> usize {
        HEADER_LEN + self.record.len() + self.after_record.len()
    }

    /// 恒为 `false`（载荷至少有 0x38 字节头）。
    pub fn is_empty(&self) -> bool {
        false
    }

    /// 尝试把 [`Self::after_record`] 解成结构化尾部 [`ProgressTrailer`]。
    ///
    /// 真实存档（22/22）均满足结构化格式；若遇到全零占位或未知扩展尾部则返回 `None`。
    pub fn trailer(&self) -> Option<ProgressTrailer> {
        ProgressTrailer::parse(&self.after_record)
    }

    /// 用结构化尾部覆盖 [`Self::after_record`]。
    pub fn set_trailer(&mut self, trailer: &ProgressTrailer) {
        self.after_record = trailer.to_bytes();
    }
}

fn read_u32(data: &[u8], at: usize) -> Option<u32> {
    let s = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{hex, payload_of, GA02_DISK_HEX};

    /// `docs/52` §1.4 与 §6.4 给出的 `save\ga02.sav` 头部（0x00..0x38）与 `flg` 前 40 字节，
    /// 逐字节抄自真实文件（那份真实文件与文档 dump 一致）。
    const GA02_HEADER_HEX: &str = "\
47415030e90703000200040014001d002100bd031c0000000200000019000000\
2c01000002000000020000000000000013000000cc010000";

    const GA02_FLG40_HEX: &str = "\
0208000000000000000000048002000000000000000000000086830b08370014\
2800000000000000";

    fn ga02_payload() -> Vec<u8> {
        payload_of(GA02_DISK_HEX)
    }

    #[test]
    fn parses_documented_sample() {
        let p = ga02_payload();
        assert_eq!(p.len(), SMALL_LEN, "docs/52 §六 6.2: save/ga02 = 881 字节");
        let s = ProgressSave::parse(&p).expect("真实进度档应当解析成功");

        // SYSTEMTIME：docs/52 §1.4 的 dump 是 e9 07 | 03 00 | 02 00 | 04 00 | 14 00 | 1d 00 | 21 00 | bd 03
        assert_eq!(s.time.year, 2025, "0x07E9");
        assert_eq!(s.time.month, 3);
        assert_eq!(s.time.day_of_week, 2);
        assert_eq!(s.time.day, 4);
        assert_eq!(s.time.hour, 20);
        assert_eq!(s.time.minute, 29);
        assert_eq!(s.time.second, 33);
        assert_eq!(s.time.millisecond, 957, "0x03BD");
        assert!(s.time.is_in_range());

        // 头部定长字段
        assert_eq!(s.block1_len, 28, "docs/52 §1.4：恒 28");
        assert_eq!(s.record_len, 460, "docs/52 §1.4：恒 460");
        assert_eq!(s.unknown_18, [2, 25, 300, 2, 2, 0, 19]);

        // 记录块
        assert_eq!(s.record.var1.len(), 0);
        assert_eq!(s.record.var2.len(), 0);
        assert_eq!(s.record.unknown_tail_u32, [1, 0]);
        assert_eq!(
            s.record.len(),
            RECORD_FIXED_LEN,
            "小档的记录块就是 426 字节"
        );
        assert_eq!(s.after_record.len(), TRAILER_TAIL_LEN);

        // flg 位图：docs/52 §五 表里的 24 个置位
        assert_eq!(s.record.flg_popcount(), 24, "docs/52 §五: save/ga02 = 24");
        assert_eq!(&s.record.flg[0..13], &hex(GA02_FLG40_HEX)[..13]);
    }

    /// 文档给的十六进制片段必须与真实样本解出来的字节**逐字节吻合**。
    #[test]
    fn documented_hex_matches_real_sample() {
        let p = ga02_payload();
        assert_eq!(
            &p[..HEADER_LEN],
            &hex(GA02_HEADER_HEX)[..],
            "头部 0x00..0x38"
        );
        assert_eq!(
            &p[HEADER_LEN..HEADER_LEN + 40],
            &hex(GA02_FLG40_HEX)[..],
            "记录块开头 40 字节（flg 位图起点）"
        );
    }

    #[test]
    fn systemtime_layout_is_eight_le_u16() {
        let mut p = ga02_payload();
        // 把时间戳改成 2024-12-31 23:59:58.999，星期 6
        let words: [u16; 8] = [2024, 12, 6, 31, 23, 59, 58, 999];
        for (i, w) in words.iter().enumerate() {
            p[OFF_TIME + i * 2..OFF_TIME + i * 2 + 2].copy_from_slice(&w.to_le_bytes());
        }
        let s = ProgressSave::parse(&p).unwrap();
        assert_eq!(s.time.year, 2024);
        assert_eq!(s.time.month, 12);
        assert_eq!(s.time.day_of_week, 6);
        assert_eq!(s.time.day, 31);
        assert_eq!(s.time.millisecond, 999);
        assert_eq!(s.to_bytes(), p, "改过的时间戳必须原样写回");
    }

    #[test]
    fn roundtrip_is_lossless() {
        let payload = ga02_payload();
        let s = ProgressSave::parse(&payload).unwrap();
        assert_eq!(s.to_bytes(), payload, "881 字节往返必须逐字节相同");
    }

    #[test]
    fn flg_bit_level_access() {
        let mut r = ProgressRecord::default();
        assert_eq!(r.flg_popcount(), 0);
        assert!(!r.flg_get(0));

        r.flg_set(0);
        assert!(r.flg_get(0));
        assert_eq!(r.flg[0], 0x01, "bit 0 应落在字节 0 的最低位");

        r.flg_set(11); // docs/52 §6.4 里 ga02 的第二个字节 0x08 就是 bit 11
        assert_eq!(r.flg[1], 0x08);
        r.flg_set(FLG_COUNT - 1);
        assert_eq!(
            r.flg[FLG_BYTES - 1],
            0x80,
            "最后一个 flag 是最后一字节的最高位"
        );
        assert_eq!(r.flg_popcount(), 3);

        r.flg_clear(11);
        assert!(!r.flg_get(11));
        assert_eq!(r.flg[1], 0x00);

        // 越界：不 panic，返回 false / 无操作
        assert!(!r.flg_get(FLG_COUNT));
        assert!(!r.flg_get(usize::MAX));
        let before = r.flg;
        r.flg_set(FLG_COUNT);
        r.flg_set(usize::MAX);
        r.flg_clear(usize::MAX);
        assert_eq!(r.flg, before, "越界写必须无副作用");
    }

    /// `flg_set_ids` 必须与 `flg_get` 完全一致（包括位序）。
    #[test]
    fn flg_set_ids_matches_bit_access() {
        let p = ga02_payload();
        let s = ProgressSave::parse(&p).unwrap();
        let ids = s.record.flg_set_ids();
        assert_eq!(ids.len(), 24);
        for n in 0..FLG_COUNT {
            assert_eq!(ids.contains(&n), s.record.flg_get(n), "flag {n}");
        }
        // 第一字节 0x02 → bit 1；第二字节 0x08 → bit 11；
        // 其余取自第 11、12 字节（0x04 0x80 → bit 90、103）
        assert_eq!(&ids[..4], &[1, 11, 90, 103]);
        assert_eq!(ids.len(), 24);
    }

    #[test]
    fn rejects_wrong_magic_and_short_input() {
        assert!(matches!(
            ProgressSave::parse(&[]),
            Err(Gap0Error::TooShort { need: 0x38, got: 0 })
        ));
        let p = ga02_payload();
        assert!(ProgressSave::parse(&p[..0x37]).is_err());
        let mut bad = p.clone();
        bad[0] = b'X';
        assert!(matches!(
            ProgressSave::parse(&bad),
            Err(Gap0Error::BadMagic(_))
        ));
    }

    /// `sub_41B6C0` 校验 `+0x14 == 28`，本 crate 也校验 —— 这条对齐不能悄悄放宽。
    #[test]
    fn enforces_block1_len_28() {
        let mut p = ga02_payload();
        p[OFF_BLOCK1_LEN..OFF_BLOCK1_LEN + 4].copy_from_slice(&32u32.to_le_bytes());
        assert_eq!(ProgressSave::parse(&p), Err(Gap0Error::BadBlock1Len(32)));
    }

    /// 变长块长度前缀被改爆时必须报错而不是越界读。
    #[test]
    fn bogus_var_len_is_an_error() {
        let mut p = ga02_payload();
        // 记录块 +0x19A 在载荷里的位置
        let at = HEADER_LEN + REC_OFF_VAR1_LEN;
        p[at..at + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        assert!(matches!(
            ProgressSave::parse(&p),
            Err(Gap0Error::BadVarLen { which: 1, .. })
        ));

        let mut p = ga02_payload();
        let at = HEADER_LEN + REC_OFF_VAR1_LEN + 4; // n1 = 0 之后的 n2
        p[at..at + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        assert!(matches!(
            ProgressSave::parse(&p),
            Err(Gap0Error::BadVarLen { which: 2, .. })
        ));
    }

    /// 任何截断都只能是 `Err`，不能 panic、不能越界。
    #[test]
    fn every_truncation_is_an_error() {
        let p = ga02_payload();
        for cut in 0..p.len() {
            let _ = ProgressSave::parse(&p[..cut]);
        }
    }

    #[test]
    fn record_constants_are_consistent() {
        // 410 = 256 + 10 + 20 + 40 + 40 + 44
        assert_eq!(
            REC_OFF_UNKNOWN_100 + 10 + 20 + 40 + 40 + 44,
            REC_OFF_VAR1_LEN
        );
        // 426 = 410 + 4(n1) + 4(n2) + 8(两个尾 u32)
        assert_eq!(REC_OFF_VAR1_LEN + 8 + 8, RECORD_FIXED_LEN);
        assert_eq!(FLG_COUNT, 2048);
        assert_eq!(FLG_BYTES * 8, FLG_COUNT);
        // 默认记录块长度就是定长部分
        assert_eq!(ProgressRecord::default().len(), RECORD_FIXED_LEN);
    }

    #[test]
    fn default_progress_serializes_to_parsable_bytes() {
        let mut s = ProgressSave {
            time: SaveTime {
                year: 2025,
                month: 12,
                day_of_week: 4,
                day: 4,
                hour: 21,
                minute: 0,
                second: 0,
                millisecond: 0,
            },
            block1_len: 28,
            unknown_18: [0; 7],
            record_len: 460,
            record: ProgressRecord::default(),
            after_record: vec![0; TRAILER_TAIL_LEN],
        };
        s.record.flg_set(19);
        let bytes = s.to_bytes();
        assert_eq!(
            bytes.len(),
            HEADER_LEN + RECORD_FIXED_LEN + TRAILER_TAIL_LEN
        );
        let back = ProgressSave::parse(&bytes).expect("自己写的必须能自己读回");
        assert_eq!(back, s);
    }

    /// 修改 `flg` 一个 bit 之后，序列化出来的差异必须**只**在对应字节上。
    #[test]
    fn editing_flg_touches_only_its_byte() {
        let p = ga02_payload();
        let mut s = ProgressSave::parse(&p).unwrap();
        let before = s.to_bytes();
        s.record.flg_set(100);
        let after = s.to_bytes();
        assert_eq!(before.len(), after.len(), "改 flag 不该改变长度");
        let diffs: Vec<usize> = (0..before.len())
            .filter(|&i| before[i] != after[i])
            .collect();
        assert_eq!(
            diffs,
            vec![HEADER_LEN + 100 / 8],
            "bit100 只应落在记录块 flg 的第 12 字节"
        );
        assert_eq!(after[HEADER_LEN + 12], before[HEADER_LEN + 12] | 0x10);
    }

    #[test]
    fn var_blocks_roundtrip_including_large() {
        // 手工造一个大档形状：var1 = 61124、var2 = 380（与真实样本同尺寸）
        let mut s = ProgressSave::parse(&ga02_payload()).unwrap();
        s.record.var1 = vec![0xA5; 61_124];
        s.record.var2 = vec![0x5A; 380];
        let bytes = s.to_bytes();
        assert_eq!(bytes.len(), s.len());
        let back = ProgressSave::parse(&bytes).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.record.var1.len(), 61_124);
        assert_eq!(back.record.var2.len(), 380);
    }

    #[test]
    fn ga02_trailer_decodes_as_structured_progress_trailer() {
        let s = ProgressSave::parse(&ga02_payload()).unwrap();
        let t = s
            .trailer()
            .expect("真实存档 ga02 的 399 字节尾部必须符合 ProgressTrailer 结构");
        assert_eq!(t.version, TRAILER_VERSION);
        assert_eq!(t.records.len(), TRAILER_DEFAULT_RECORDS);
        assert_eq!(t.len(), TRAILER_TAIL_LEN);
        assert_eq!(t.to_bytes(), s.after_record);
    }

    #[test]
    fn progress_trailer_roundtrips_and_falls_back_on_zeros() {
        let zeroed = ProgressSave {
            time: SaveTime::default(),
            block1_len: 28,
            unknown_18: [0; 7],
            record_len: 460,
            record: ProgressRecord::default(),
            after_record: vec![0; TRAILER_TAIL_LEN],
        };
        assert!(zeroed.trailer().is_none(), "全零占位尾部应回退为 None");

        let mut custom = ProgressTrailer::default();
        custom.word = 0x1234;
        custom.byte = 0x56;
        custom.blob[0] = 0xAA;
        custom.blob[TRAILER_BLOB_LEN - 1] = 0xBB;
        custom.records.push([0xCC; TRAILER_RECORD_SIZE]);
        assert_eq!(custom.len(), TRAILER_HEADER_LEN + 7 * TRAILER_RECORD_SIZE);

        let bytes = custom.to_bytes();
        let parsed = ProgressTrailer::parse(&bytes).expect("自定义记录数应可解析");
        assert_eq!(parsed, custom);
    }
}
