//! `GAS1` 设置存档：`"GAS1"` + `u32 144` + **144 字节结构**，全部小端。
//!
//! ```text
//! +0x00  char[4]  "GAS1"
//! +0x04  u32      144            ← 载荷长度
//! +0x08  144 字节  GasSettings    ← 结构偏移 +0x00 从这里开始
//! ```
//!
//! 证据：`docs/52` §一 1.2 / 1.3。`sub_41B4B0` @ `0x41B4B0` 里
//! `CMem::Alloc(0x98)` = **152** = 8 字节头 + 144 字节载荷，
//! 与 `save\ga00.sav` 解压后的 152 字节完全吻合。
//!
//! # 这个结构是「设置」不是「进度」
//!
//! 关键更正见 `docs/52` §五：`GAS1`/`GAS0` 都不含 `flg` 位图。真实的进度
//! （`flg` 2048 位）在 [`crate::gap0`]。所以本模块**没有** `flg` 相关接口 ——
//! 在这里找 flg 是方向性错误，不是缺功能。
//!
//! # 只认 4 个半字段，其余原样透传
//!
//! 按 `docs/52` §二 的结论：**确定**的是三个音量（`+0x14` / `+0x1C` / `+0x24`），
//! **强候选**是纹理位深（`+0x0C`）。`+0x50..+0x6F` 那 8 个 dword 只是「疑似键位位图」，
//! 所以字段名老老实实叫 `unknown_50`，不叫 `keymap`（编个好名字会让人以为查清了）。
//!
//! 未确认字段一律按 `u32` 原样保留并原样写回，**不做任何「按语义重建」**。
//! 这是 `docs/52` §八 8.5 的第 2 条建议，也是「往返无损」能成立的前提。

use std::fmt;

/// 载荷长度：144 字节结构（`docs/52` §一 1.2 表格、`sub_41B4B0` 的 `qmemcpy(..., 0x90)`）。
pub const PAYLOAD_LEN: usize = 144;

/// 整个 `GAS1` 载荷长度 = 8 字节头 + 144 字节结构 = 152。
pub const FILE_LEN: usize = 8 + PAYLOAD_LEN;

/// `"GAS1"` 的 u32 小端读数（`0x31534147`，`docs/52` §一 1.2）。
pub const GAS1_MAGIC: [u8; 4] = *b"GAS1";

/// 纹理位深取这个值时引擎用 `TEX32`，否则用 `TEX16`。
///
/// 证据：`docs/52` §二 `+0x0C` 行 —— `sub_422700`；`*(776+12)!=32` 的分支 @ `0x403D55`。
/// 两个真实设置档（`save\ga00.sav`、`save1\ga00.sav`）都是 32。
pub const TEX_DEPTH_32: u32 = 32;

/// 三个音量的出厂默认值（`docs/52` §二 2.1，三方一致：`.data` 实读 / getter 机器码 / 真实存档）。
pub const DEFAULT_VOLUME_A: i32 = 700;
/// 见 [`DEFAULT_VOLUME_A`]。
pub const DEFAULT_VOLUME_B: i32 = 179;
/// 见 [`DEFAULT_VOLUME_A`]。
pub const DEFAULT_VOLUME_C: i32 = 658;

// ---------------------------------------------------------------------------
// 字段偏移：**唯一**定义点。
//
// 为什么写成常量而不是在 from_bytes / to_bytes 里各写一遍数字：方向写反一个字节
// 时往返测试会红，但如果两边写的是同一个错数字，往返测试**照样绿**（错得对称）。
// 所以偏移只写一遍，再配一条 `field_offsets_are_dense_and_fit` 测试把
// 「偏移 + 宽度 = 144」钉住 —— 这样漏字段、宽摇摆都会红。
// ---------------------------------------------------------------------------

/// `[u32;3]`，`+0x00..=+0x0B`。
const OFF_UNKNOWN_00: usize = 0x00;
/// `u32`，纹理位深。
const OFF_TEX_DEPTH: usize = 0x0C;
/// `u32`，`+0x10`。
const OFF_UNKNOWN_10: usize = 0x10;
/// `i32`，音量 A。
const OFF_VOLUME_A: usize = 0x14;
/// `u32`，`+0x18`。
const OFF_UNKNOWN_18: usize = 0x18;
/// `i32`，音量 B。
const OFF_VOLUME_B: usize = 0x1C;
/// `u32`，`+0x20`。
const OFF_UNKNOWN_20: usize = 0x20;
/// `i32`，音量 C。
const OFF_VOLUME_C: usize = 0x24;
/// `u32`，`+0x28`。
const OFF_UNKNOWN_28: usize = 0x28;
/// `[u32;4]`，`+0x2C..=+0x3B`。
const OFF_UNKNOWN_2C: usize = 0x2C;
/// `u32`，`+0x3C`。
const OFF_UNKNOWN_3C: usize = 0x3C;
/// `u32`，`+0x40`。
const OFF_UNKNOWN_40: usize = 0x40;
/// `[u32;3]`，`+0x44..=+0x4F`。
const OFF_UNKNOWN_44: usize = 0x44;
/// `[u32;8]`，`+0x50..=+0x6F`（疑似键位位图，**未确认**）。
const OFF_UNKNOWN_50: usize = 0x50;
/// `[u32;8]`，`+0x70..=+0x8F`。
const OFF_UNKNOWN_70: usize = 0x70;

/// `GAS1` 层与结构层的失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gas1Error {
    /// 载荷比 152 字节短。
    TooShort {
        /// 至少需要的字节数。
        need: usize,
        /// 实际拿到的字节数。
        got: usize,
    },
    /// 前 4 字节不是 `"GAS1"`。
    BadMagic([u8; 4]),
    /// 头里的长度字段不是 144。
    ///
    /// `sub_41B2D0` 是拿 `v12[1] == 144` 当分支条件的（`docs/52` §一 1.2），
    /// 所以这不是「我们太严格」，而是**原版也会走到别的分支**。
    BadPayloadLen(u32),
    /// 152 字节之后还有多余数据。
    ///
    /// 真实样本一个都没有（2/2 恰好 152），所以出现就意味着输入不是设置档。
    /// 报错而不是静默忽略，是为了不把「读到了别的东西」当成「读到了设置」。
    TrailingBytes {
        /// 期望的字节数。
        expected: usize,
        /// 实际的字节数。
        got: usize,
    },
}

impl fmt::Display for Gas1Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "GAS1 载荷太短: 至少 {need} 字节，实际 {got}")
            }
            Self::BadMagic(m) => write!(f, "GAS1 魔数不对: {m:02X?}（应为 \"GAS1\"）"),
            Self::BadPayloadLen(n) => {
                write!(
                    f,
                    "GAS1 长度字段是 {n}，应为 {PAYLOAD_LEN}（sub_41B2D0 的分支条件）"
                )
            }
            Self::TrailingBytes { expected, got } => {
                write!(
                    f,
                    "GAS1 载荷长度不符: 应为 {expected} 字节，实际 {got} 字节"
                )
            }
        }
    }
}

impl std::error::Error for Gas1Error {}

/// 144 字节设置结构。
///
/// 字段顺序与偏移见各字段注释；`docs/52` §八 8.2 给的骨架就是这个形状，
/// 区别只有两处命名：文档里的 `keymap` / `tail` 被改名为 `unknown_50` / `unknown_70`，
/// 因为它们的语义**没有证据**（§二 只写「疑似」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GasSettings {
    /// `+0x00..=+0x0B` 三个 u32，真实样本恒为 `1,1,1`。
    /// 证据：`sub_403E10` 里 `v53[0]=v53[1]=v53[2]=1`（`docs/52` §二 `+0x00..+0x08` 行）。
    pub unknown_00: [u32; 3],
    /// `+0x0C` 纹理位深：`== 32` 用 `TEX32`，否则 `TEX16`。
    /// 证据：`sub_422700`；`*(776+12)!=32` 的分支 @ `0x403D55`（`docs/52` §二）。
    /// 24/24 真实存档…设置档是 2/2，都是 32。
    pub tex_depth: u32,
    /// `+0x10`，真实样本为 0。
    pub unknown_10: u32,
    /// `+0x14` 音量 A。默认 700。
    /// `[A]` `docs/52` §二 2.1：getter `sub_40C650` = `mov eax,[4D3A8C]`，`.data` 实读 `0x2BC = 700`。
    /// 两个真实设置档都是 700。
    ///
    /// ⚠ 它对应「BGM / 语音 / 音效」哪一个**未确认**（§七 U1），所以只叫 A。
    pub volume_a: i32,
    /// `+0x18`，真实样本为 0。
    pub unknown_18: u32,
    /// `+0x1C` 音量 B。默认 179。
    /// `[A]` `docs/52` §二 2.1：getter `sub_40C660` = `mov eax,[4D3ABC]`，`.data` 实读 `0xB3 = 179`。
    ///
    /// ⚠ 「179 = 语音」这个映射**未确认**（§七 U1）—— `docs/38` 那样断言过，但没有证据。
    pub volume_b: i32,
    /// `+0x20`，真实样本为 0。
    pub unknown_20: u32,
    /// `+0x24` 音量 C。默认 658。
    /// `[A]` `docs/52` §二 2.1：getter `sub_40C670` = `mov eax,[4D3AEC]`，`.data` 实读 `0x292 = 658`。
    ///
    /// ⚠ 「658 = 音效」**未确认**（§七 U1）。
    pub volume_c: i32,
    /// `+0x28`，真实样本为 0。
    pub unknown_28: u32,
    /// `+0x2C..=+0x3B` 四个 u32，真实样本全 0。
    pub unknown_2c: [u32; 4],
    /// `+0x3C`。两个真实设置档不一样：`save\ga00.sav` = **6**，`save1\ga00.sav` = **62**。
    /// `docs/52` §二 只记了「文件 `0x44` = 6」（那是文件偏移，即结构 `0x3C`），
    /// 但 `save1` 的 62 说明它**不是常量**。语义未确认。
    pub unknown_3c: u32,
    /// `+0x40`。由 `sub_403E10` 写 `*(a2+64)=v53[3]`（`docs/52` §二）。
    /// 实测随机器/键位变化：`save` = `0xC6FCE7FF`，`save1` = `0xFEFFE7FF`。
    pub unknown_40: u32,
    /// `+0x44..=+0x4F` 三个 u32，真实样本全 0。
    ///
    /// TODO(`docs/52` §七 未列出)：文档 §八 8.2 把这 3 个 dword 命名成 `reserved`，
    /// 并注「`GAS0` 解包时强制清零（`a2[11..14]`）」；但**同一节的脚注**又指出
    /// `a2[11]` 是字节 `+0x2C`，不是 `+0x44`。两处互相矛盾，所以这里按「未知」处理，
    /// 既不认它是 `reserved`，也不做清零。要钉死它需要 `GAS0` 样本 —— 本机 0 个（§七 U6）。
    pub unknown_44: [u32; 3],
    /// `+0x50..=+0x6F` 八个 u32。**语义未确认**：`docs/52` §二 只写「键位位图（疑似）」。
    /// 实测两个真实档在这段相差 3 个 dword（`0x58`/`0x5C`/`0x60`），与「每台机器不同」吻合，
    /// 但「是键位」这个判断**没有代码证据**，所以不叫 `keymap`。
    pub unknown_50: [u32; 8],
    /// `+0x70..=+0x8F` 八个 u32，真实样本全 0。
    pub unknown_70: [u32; 8],
}

impl Default for GasSettings {
    /// 出厂默认值，照 `sub_403E10` 启动时的填法（`docs/52` §二 的「默认值」列）。
    ///
    /// 只有确定过的字段给非 0：`unknown_00 = [1,1,1]`、`tex_depth = 32`、三个音量。
    /// **未确认字段一律 0** —— 给它们编默认值就是编造。
    fn default() -> Self {
        Self {
            unknown_00: [1, 1, 1],
            tex_depth: TEX_DEPTH_32,
            unknown_10: 0,
            volume_a: DEFAULT_VOLUME_A,
            unknown_18: 0,
            volume_b: DEFAULT_VOLUME_B,
            unknown_20: 0,
            volume_c: DEFAULT_VOLUME_C,
            unknown_28: 0,
            unknown_2c: [0; 4],
            unknown_3c: 0,
            unknown_40: 0,
            unknown_44: [0; 3],
            unknown_50: [0; 8],
            unknown_70: [0; 8],
        }
    }
}

/// 按小端读一个 u32；`at` 必须已经在界内（调用方用 [`GasSettings::SIZE`] 保证）。
fn le_u32(buf: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]])
}

/// 按小端写一个 u32；`at` 必须已经在界内。
fn put_u32(buf: &mut [u8], at: usize, v: u32) {
    buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

impl GasSettings {
    /// 结构字节数（144）。
    pub const SIZE: usize = PAYLOAD_LEN;

    /// 是否是 `TEX32`（`+0x0C == 32`）。
    pub const fn uses_tex32(&self) -> bool {
        self.tex_depth == TEX_DEPTH_32
    }

    /// 三个音量的元组 `(A, B, C)`，方便一次比对真实样本。
    pub const fn volumes(&self) -> (i32, i32, i32) {
        (self.volume_a, self.volume_b, self.volume_c)
    }

    /// 从 144 字节还原。`data` 长度必须**恰好** 144。
    pub fn from_bytes(data: &[u8]) -> Result<Self, Gas1Error> {
        if data.len() != Self::SIZE {
            return Err(Gas1Error::TrailingBytes {
                expected: Self::SIZE,
                got: data.len(),
            });
        }
        let mut words = [0u32; 4];
        let mut arr4 = |off: usize| {
            for (i, w) in words.iter_mut().enumerate() {
                *w = le_u32(data, off + i * 4);
            }
            words
        };
        let unknown_2c = arr4(OFF_UNKNOWN_2C);
        let unknown_00 = {
            let mut a = [0u32; 3];
            for (i, w) in a.iter_mut().enumerate() {
                *w = le_u32(data, OFF_UNKNOWN_00 + i * 4);
            }
            a
        };
        let unknown_44 = {
            let mut a = [0u32; 3];
            for (i, w) in a.iter_mut().enumerate() {
                *w = le_u32(data, OFF_UNKNOWN_44 + i * 4);
            }
            a
        };
        let mut unknown_50 = [0u32; 8];
        for (i, w) in unknown_50.iter_mut().enumerate() {
            *w = le_u32(data, OFF_UNKNOWN_50 + i * 4);
        }
        let mut unknown_70 = [0u32; 8];
        for (i, w) in unknown_70.iter_mut().enumerate() {
            *w = le_u32(data, OFF_UNKNOWN_70 + i * 4);
        }
        Ok(Self {
            unknown_00,
            tex_depth: le_u32(data, OFF_TEX_DEPTH),
            unknown_10: le_u32(data, OFF_UNKNOWN_10),
            volume_a: le_u32(data, OFF_VOLUME_A) as i32,
            unknown_18: le_u32(data, OFF_UNKNOWN_18),
            volume_b: le_u32(data, OFF_VOLUME_B) as i32,
            unknown_20: le_u32(data, OFF_UNKNOWN_20),
            volume_c: le_u32(data, OFF_VOLUME_C) as i32,
            unknown_28: le_u32(data, OFF_UNKNOWN_28),
            unknown_2c,
            unknown_3c: le_u32(data, OFF_UNKNOWN_3C),
            unknown_40: le_u32(data, OFF_UNKNOWN_40),
            unknown_44,
            unknown_50,
            unknown_70,
        })
    }

    /// 序列化成 144 字节（小端）。与 [`GasSettings::from_bytes`] 严格互逆。
    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        let mut out = [0u8; Self::SIZE];
        for (i, v) in self.unknown_00.iter().enumerate() {
            put_u32(&mut out, OFF_UNKNOWN_00 + i * 4, *v);
        }
        put_u32(&mut out, OFF_TEX_DEPTH, self.tex_depth);
        put_u32(&mut out, OFF_UNKNOWN_10, self.unknown_10);
        put_u32(&mut out, OFF_VOLUME_A, self.volume_a as u32);
        put_u32(&mut out, OFF_UNKNOWN_18, self.unknown_18);
        put_u32(&mut out, OFF_VOLUME_B, self.volume_b as u32);
        put_u32(&mut out, OFF_UNKNOWN_20, self.unknown_20);
        put_u32(&mut out, OFF_VOLUME_C, self.volume_c as u32);
        put_u32(&mut out, OFF_UNKNOWN_28, self.unknown_28);
        for (i, v) in self.unknown_2c.iter().enumerate() {
            put_u32(&mut out, OFF_UNKNOWN_2C + i * 4, *v);
        }
        put_u32(&mut out, OFF_UNKNOWN_3C, self.unknown_3c);
        put_u32(&mut out, OFF_UNKNOWN_40, self.unknown_40);
        for (i, v) in self.unknown_44.iter().enumerate() {
            put_u32(&mut out, OFF_UNKNOWN_44 + i * 4, *v);
        }
        for (i, v) in self.unknown_50.iter().enumerate() {
            put_u32(&mut out, OFF_UNKNOWN_50 + i * 4, *v);
        }
        for (i, v) in self.unknown_70.iter().enumerate() {
            put_u32(&mut out, OFF_UNKNOWN_70 + i * 4, *v);
        }
        out
    }
}

/// 一个完整的 `GAS1` 设置存档（152 字节载荷）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gas1 {
    /// 结构本身。
    pub settings: GasSettings,
    /// 头里那个长度字段的**原值**。
    ///
    /// 解析时要求它等于 144，所以目前总是 144；留着是为了「原样写回」的语义
    /// 在未来放宽校验时不需要改结构，也让往返比较能直接对着它断言。
    pub declared_len: u32,
}

impl Gas1 {
    /// 用默认设置造一个。
    pub fn with_defaults() -> Self {
        Self {
            settings: GasSettings::default(),
            declared_len: PAYLOAD_LEN as u32,
        }
    }

    /// 解析 152 字节 `GAS1` 载荷。
    pub fn parse(payload: &[u8]) -> Result<Self, Gas1Error> {
        if payload.len() < FILE_LEN {
            return Err(Gas1Error::TooShort {
                need: FILE_LEN,
                got: payload.len(),
            });
        }
        let magic = [payload[0], payload[1], payload[2], payload[3]];
        if magic != GAS1_MAGIC {
            return Err(Gas1Error::BadMagic(magic));
        }
        let declared_len = le_u32(payload, 4);
        if declared_len != PAYLOAD_LEN as u32 {
            return Err(Gas1Error::BadPayloadLen(declared_len));
        }
        if payload.len() != FILE_LEN {
            return Err(Gas1Error::TrailingBytes {
                expected: FILE_LEN,
                got: payload.len(),
            });
        }
        Ok(Self {
            settings: GasSettings::from_bytes(&payload[8..FILE_LEN])?,
            declared_len,
        })
    }

    /// 序列化成 152 字节载荷。
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(FILE_LEN);
        out.extend_from_slice(&GAS1_MAGIC);
        out.extend_from_slice(&self.declared_len.to_le_bytes());
        out.extend_from_slice(&self.settings.to_bytes());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{hex, payload_of, GA00_DISK_HEX, GA00_SAVE1_DISK_HEX};

    /// `docs/52` §一 1.3 的 152 字节载荷（`save\ga00.sav` 解压结果），逐字节抄自文档。
    const GA00_PAYLOAD_HEX: &str = "\
47415331900000000100000001000000010000002000000000000000bc020000\
00000000b3000000000000009202000000000000000000000000000000000000\
0000000006000000ffe7fcc6000000000000000000000000ffff1fc0ffff00f0\
fe0300dc0100003f0000c0df0500f0fdff7e0000000000000000000000000000\
000000000000000000000000000000000000000000000000";

    #[test]
    fn parses_documented_payload() {
        let payload = hex(GA00_PAYLOAD_HEX);
        assert_eq!(payload.len(), FILE_LEN, "docs/52 §一 1.3：152 字节");
        let gas = Gas1::parse(&payload).expect("真实设置档应当解析成功");
        assert_eq!(gas.declared_len, 144);
        assert_eq!(
            gas.settings.volumes(),
            (700, 179, 658),
            "docs/52 §一 1.3 + §二 2.1"
        );
        assert_eq!(gas.settings.tex_depth, 32);
        assert!(gas.settings.uses_tex32());
        assert_eq!(gas.settings.unknown_00, [1, 1, 1]);
        assert_eq!(
            gas.settings.unknown_3c, 6,
            "save/ga00：docs/52 §二 +0x3C 行"
        );
        assert_eq!(gas.settings.unknown_40, 0xC6FC_E7FF, "docs/52 §二 +0x40 行");
        assert_eq!(
            gas.settings.unknown_50,
            [
                0xC01F_FFFF,
                0xF000_FFFF,
                0xDC00_03FE,
                0x3F00_0001,
                0xDFC0_0000,
                0xFDF0_0005,
                0x0000_7EFF,
                0
            ]
        );
        assert_eq!(gas.settings.unknown_44, [0; 3]);
        assert_eq!(gas.settings.unknown_70, [0; 8]);
    }

    /// 文档里给的磁盘样本解开后必须**恰好**是文档里给的载荷 —— 两段十六进制互为证据。
    #[test]
    fn documented_disk_and_payload_agree() {
        let from_disk = payload_of(GA00_DISK_HEX);
        assert_eq!(from_disk, hex(GA00_PAYLOAD_HEX));
    }

    /// 第二个真实设置档 `save1\ga00.sav`：音量/位深相同，但 `+0x3C`、`+0x40`、
    /// `+0x50..` 三段与 `save\ga00.sav` 不同 —— 正好证明这些是**机器/键位相关**、不是常量。
    #[test]
    fn second_real_settings_file_differs_only_in_machine_fields() {
        let a = Gas1::parse(&payload_of(GA00_DISK_HEX)).unwrap();
        let b = Gas1::parse(&payload_of(GA00_SAVE1_DISK_HEX)).unwrap();

        assert_eq!(a.settings.volumes(), b.settings.volumes(), "音量应当相同");
        assert_eq!(a.settings.tex_depth, b.settings.tex_depth, "位深应当相同");
        assert_eq!(a.settings.unknown_00, b.settings.unknown_00);

        // 这三处不同，所以它们**不能**被当成常量写进默认值
        assert_ne!(a.settings.unknown_3c, b.settings.unknown_3c);
        assert_eq!(a.settings.unknown_3c, 6);
        assert_eq!(b.settings.unknown_3c, 62);
        assert_ne!(a.settings.unknown_40, b.settings.unknown_40);
        assert_eq!(b.settings.unknown_40, 0xFEFF_E7FF);
        assert_ne!(a.settings.unknown_50, b.settings.unknown_50);
        assert_eq!(b.settings.unknown_50[2], 0xDC00_3FFF);
    }

    #[test]
    fn roundtrip_is_lossless() {
        for hex_src in [GA00_PAYLOAD_HEX, GA00_DISK_HEX, GA00_SAVE1_DISK_HEX] {
            // 磁盘样本要先解开才是载荷
            let payload = if hex_src.len() == FILE_LEN * 2 {
                hex(hex_src)
            } else {
                payload_of(hex_src)
            };
            let gas = Gas1::parse(&payload).expect("应当解析成功");
            assert_eq!(gas.to_bytes(), payload, "152 字节往返必须逐字节相同");
        }
    }

    /// 未确认字段改一个字节也必须原样写回（证明没有「按语义重建」）。
    #[test]
    fn unknown_fields_are_passed_through_verbatim() {
        let mut payload = hex(GA00_PAYLOAD_HEX);
        // 结构 +0x7C（= 载荷 +0x8C，因为载荷头部有 8 字节）是人类不可能认识的
        // 字节，照样要能往返。+0x7C 属于 unknown_70 的第 3 个 dword。
        payload[0x08 + 0x7C] = 0x5A;
        payload[0x08 + 0x84] = 0xA5;
        let gas = Gas1::parse(&payload).unwrap();
        // 小端：写的是各 dword 的**最低**字节
        assert_eq!(gas.settings.unknown_70[3], 0x5A);
        assert_eq!(gas.settings.unknown_70[5], 0xA5);
        // 再写一个最高字节，确认高位方向也没搞反
        payload[0x08 + 0x70 + 8 + 3] = 0x77;
        let gas = Gas1::parse(&payload).unwrap();
        assert_eq!(gas.settings.unknown_70[2], 0x7700_0000);
        assert_eq!(gas.to_bytes(), payload);
    }

    #[test]
    fn offsets_cover_exactly_144_bytes() {
        // 逐段累加，任何一段改宽度都会让它偏离 144
        let end = OFF_UNKNOWN_70 + 8 * 4;
        assert_eq!(end, GasSettings::SIZE);
        assert_eq!(GasSettings::SIZE, 144);
        // 相邻字段必须首尾相接，不允许有洞
        assert_eq!(OFF_UNKNOWN_00 + 3 * 4, OFF_TEX_DEPTH);
        assert_eq!(OFF_TEX_DEPTH + 4, OFF_UNKNOWN_10);
        assert_eq!(OFF_UNKNOWN_10 + 4, OFF_VOLUME_A);
        assert_eq!(OFF_VOLUME_A + 4, OFF_UNKNOWN_18);
        assert_eq!(OFF_UNKNOWN_18 + 4, OFF_VOLUME_B);
        assert_eq!(OFF_VOLUME_B + 4, OFF_UNKNOWN_20);
        assert_eq!(OFF_UNKNOWN_20 + 4, OFF_VOLUME_C);
        assert_eq!(OFF_VOLUME_C + 4, OFF_UNKNOWN_28);
        assert_eq!(OFF_UNKNOWN_28 + 4, OFF_UNKNOWN_2C);
        assert_eq!(OFF_UNKNOWN_2C + 4 * 4, OFF_UNKNOWN_3C);
        assert_eq!(OFF_UNKNOWN_3C + 4, OFF_UNKNOWN_40);
        assert_eq!(OFF_UNKNOWN_40 + 4, OFF_UNKNOWN_44);
        assert_eq!(OFF_UNKNOWN_44 + 3 * 4, OFF_UNKNOWN_50);
        assert_eq!(OFF_UNKNOWN_50 + 8 * 4, OFF_UNKNOWN_70);
    }

    /// 三个音量的偏移必须与文档逐个对上（`docs/52` §二 的「偏移」列）。
    #[test]
    fn volume_offsets_match_spec() {
        assert_eq!(OFF_VOLUME_A, 0x14);
        assert_eq!(OFF_VOLUME_B, 0x1C);
        assert_eq!(OFF_VOLUME_C, 0x24);
        assert_eq!(OFF_TEX_DEPTH, 0x0C);
        // 用可辨认的值验证「写进去 → 出现在对应字节」
        let s = GasSettings {
            volume_a: 0x1122_3344,
            volume_b: 0x5566_7788u32 as i32,
            volume_c: 0x99AA_BBCCu32 as i32,
            ..Default::default()
        };
        let b = s.to_bytes();
        assert_eq!(&b[0x14..0x18], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&b[0x1C..0x20], &0x5566_7788u32.to_le_bytes());
        assert_eq!(&b[0x24..0x28], &0x99AA_BBCCu32.to_le_bytes());
    }

    #[test]
    fn defaults_match_documented_values() {
        let s = GasSettings::default();
        assert_eq!(s.volumes(), (700, 179, 658));
        assert_eq!(s.unknown_00, [1, 1, 1]);
        assert_eq!(s.tex_depth, 32);
        // 未确认字段必须全 0（不给它们编默认值）
        assert_eq!(s.unknown_50, [0; 8]);
        assert_eq!(s.unknown_44, [0; 3]);
        assert_eq!(s.unknown_70, [0; 8]);
        assert_eq!(s.to_bytes().len(), 144);
    }

    #[test]
    fn negative_volumes_survive_roundtrip() {
        // 音量按 i32 解释（docs/52 §八 8.2 就是这么写的）。原版不会写负数，
        // 但「i32 → u32 → i32」的往返不能悄悄丢符号。
        let s = GasSettings {
            volume_a: -1,
            volume_b: i32::MIN,
            volume_c: i32::MAX,
            ..Default::default()
        };
        let back = GasSettings::from_bytes(&s.to_bytes()).unwrap();
        assert_eq!(back.volumes(), (-1, i32::MIN, i32::MAX));
    }

    #[test]
    fn malformed_payloads_are_errors_not_panics() {
        assert!(matches!(
            Gas1::parse(&[]),
            Err(Gas1Error::TooShort { need: 152, got: 0 })
        ));
        assert!(matches!(
            Gas1::parse(b"GAP0\x1c\0\0\0"),
            Err(Gas1Error::TooShort { .. })
        ));
        let mut p = hex(GA00_PAYLOAD_HEX);
        p[0] = b'X';
        assert!(matches!(Gas1::parse(&p), Err(Gas1Error::BadMagic(_))));

        let mut p = hex(GA00_PAYLOAD_HEX);
        p[4..8].copy_from_slice(&132u32.to_le_bytes());
        assert_eq!(Gas1::parse(&p), Err(Gas1Error::BadPayloadLen(132)));

        let mut p = hex(GA00_PAYLOAD_HEX);
        p.push(0);
        assert!(matches!(
            Gas1::parse(&p),
            Err(Gas1Error::TrailingBytes {
                expected: 152,
                got: 153
            })
        ));

        // 每一处截断都只能是 Err
        let p = hex(GA00_PAYLOAD_HEX);
        for cut in 0..FILE_LEN {
            assert!(Gas1::parse(&p[..cut]).is_err(), "cut={cut} 不该成功");
        }
    }

    #[test]
    fn every_field_mutation_is_visible_in_bytes() {
        // 逐字段改一个可辨认的值，确保 to_bytes 真的把每个字段都写进去了
        // （漏写某个字段 → 该字段在字节里保持 0 → 这条测试红）
        let base = GasSettings::default().to_bytes();
        let s = GasSettings {
            unknown_10: 0x1111_1111,
            unknown_18: 0x2222_2222,
            unknown_20: 0x3333_3333,
            unknown_28: 0x4444_4444,
            unknown_2c: [0x55, 0x66, 0x77, 0x88],
            unknown_3c: 0x9999_9999,
            unknown_40: 0xAAAA_AAAA,
            unknown_44: [0xBB, 0xCC, 0xDD],
            unknown_50: [0x1010_1010; 8],
            unknown_70: [0x2020_2020; 8],
            ..Default::default()
        };
        let b = s.to_bytes();
        let at = |off: usize| u32::from_le_bytes(b[off..off + 4].try_into().unwrap());
        assert_eq!(at(0x10), 0x1111_1111);
        assert_eq!(at(0x18), 0x2222_2222);
        assert_eq!(at(0x20), 0x3333_3333);
        assert_eq!(at(0x28), 0x4444_4444);
        assert_eq!(at(0x2C), 0x55);
        assert_eq!(at(0x38), 0x88);
        assert_eq!(at(0x3C), 0x9999_9999);
        assert_eq!(at(0x40), 0xAAAA_AAAA);
        assert_eq!(at(0x44), 0xBB);
        assert_eq!(at(0x4C), 0xDD);
        assert_eq!(at(0x50), 0x1010_1010);
        assert_eq!(at(0x6C), 0x1010_1010);
        assert_eq!(at(0x70), 0x2020_2020);
        assert_eq!(at(0x8C), 0x2020_2020);
        // 与默认值比较，确认确实变了（而不是碰巧相同）
        assert_ne!(b, base);
        assert_eq!(GasSettings::from_bytes(&b).unwrap(), s);
    }
}
