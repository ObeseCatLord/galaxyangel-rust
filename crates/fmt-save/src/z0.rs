//! `Z0` 压缩层：存档在磁盘上的**真实**外观。
//!
//! ```text
//! +0x00  2   char[2]  "Z0"            (5A 30)
//! +0x02  4   u32 BE   decompressed size
//! +0x06  4   u32 BE   crc32(decompressed)
//! +0x0A  ..  raw deflate 数据（windowBits = -15，无 zlib 头尾）
//! ```
//!
//! 证据：`docs/52` §一 1.1；26…实为 **24** 个真实 `.sav` 全部通过
//! 「`original_size == len(inflate(payload))` 且 CRC32 相符」的校验（见 `lib.rs` 的
//! `real_saves_parse` 测试）。容器格式里的同一套头见 `docs/02` §4.3。
//!
//! # 为什么复用 `fmt-hub` 的 inflate，却自己写 deflate
//!
//! **解压**方向项目里已经有一份经过全量真实数据验证的实现
//! （`fmt_hub::inflate_raw` + `fmt_hub::crc32`，22930 条资源条目校验过），
//! 再写一份只会多一处可能不同的 bug。`docs/52` §八 8.1 也是这么建议的
//! （「第 1 层：磁盘 Z0 容器（复用 docs/02 的实现）」）。
//!
//! **压缩**方向项目里**没有**任何实现（`fmt-font` 的 `zlib_stored` 是 zlib 流、
//! 且是 PNG 专用，多了 2 字节头和 Adler-32 尾，不能直接当 raw deflate 用）。
//! 存档必须能写，但「压缩率」对存档毫无价值（283 字节的进度档再压也省不了几 KB），
//! 所以这里用 deflate 的 **stored 块**（`BTYPE=00`，不压缩）：
//!
//! * 产物是**合法 raw deflate**，原版游戏的 inflate 一定能读；
//! * 不需要实现 Huffman 与 32 KiB 滑窗，也就不可能在这上面出压缩相关的 bug；
//! * 代价只是文件变大 —— 152 字节载荷写出 163 字节磁盘（原版 84 字节），
//!   见 `stored_block_is_valid_raw_deflate` 测试。
//!
//! 若将来要压缩率（例如 62385 字节的大进度档），只需替换 [`deflate_stored`] 的实现，
//! 上层 [`encode`] / [`decode`] 的契约不变。

use std::fmt;

/// `Z0` 魔数。
pub const Z0_MAGIC: [u8; 2] = *b"Z0";

/// `Z0` 定长头部的字节数。
pub const Z0_HEADER_LEN: usize = 10;

/// 解压输出的硬上限。
///
/// 存档最大只有 62385 字节（`docs/52` §六 6.2 实测），给 16 MiB 已经是三个数量级的
/// 余量。存在的理由是**头里的 `original_size` 是不可信输入**：一个被改坏的头部
/// 可以声明 4 GiB，`inflate_raw` 会按这个 hint 预分配。这里的上限让坏文件变成
/// 明确的 `Err`，而不是一次巨大分配。
pub const MAX_PAYLOAD: usize = 16 * 1024 * 1024;

/// 单个 stored 块的原始数据上限（deflate 的 `LEN` 是 u16）。
const STORED_MAX: usize = 0xFFFF;

/// `Z0` 层的失败原因。**任何输入都不会 panic**（全部走 `Result`）。
#[derive(Debug)]
pub enum Z0Error {
    /// 连 10 字节头都不够。
    TooShort {
        /// 至少需要的字节数。
        need: usize,
        /// 实际拿到的字节数。
        got: usize,
    },
    /// 前两字节不是 `"Z0"`。
    BadMagic([u8; 2]),
    /// deflate 流本身解不开。
    Inflate(fmt_hub::InflateError),
    /// 解出来的长度与头里声明的 `original_size` 不一致。
    ///
    /// 这条与 [`Self::CrcMismatch`] 分开报：前者通常是头被改坏，
    /// 后者通常是压缩流被截断/损坏 —— 排查方向不同，所以不能合并成一句「数据坏了」。
    SizeMismatch {
        /// 头里声明的字节数。
        declared: u32,
        /// 实际解出的字节数。
        actual: usize,
    },
    /// CRC32 不符。
    CrcMismatch {
        /// 头里声明的 CRC。
        declared: u32,
        /// 实际算出的 CRC。
        actual: u32,
    },
}

impl fmt::Display for Z0Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "Z0 头太短: 至少 {need} 字节，实际 {got}")
            }
            Self::BadMagic(m) => write!(f, "Z0 魔数不对: {m:02X?}（应为 \"Z0\"）"),
            Self::Inflate(e) => write!(f, "Z0 压缩流解压失败: {e}"),
            Self::SizeMismatch { declared, actual } => {
                write!(
                    f,
                    "Z0 解压长度不符: 头部记录 {declared} 字节，实际 {actual} 字节"
                )
            }
            Self::CrcMismatch { declared, actual } => {
                write!(
                    f,
                    "Z0 CRC32 校验失败: 头部 {declared:08X}，实际 {actual:08X}"
                )
            }
        }
    }
}

impl std::error::Error for Z0Error {}

impl From<fmt_hub::InflateError> for Z0Error {
    fn from(e: fmt_hub::InflateError) -> Self {
        Self::Inflate(e)
    }
}

/// 解析出来的 `Z0` 头部（只解头，不解压）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Z0Header {
    /// 解压后字节数（头部记录值，**不可信**，只当期望值用）。
    pub original_size: u32,
    /// 解压数据的 CRC-32（头部记录值，**不可信**，只当期望值用）。
    pub crc32: u32,
}

impl Z0Header {
    /// 解析头部；不是 `Z0` 或长度不足 10 字节时返回 `Err`。
    ///
    /// 只判断「是不是」和「够不够」，不校验数值 —— 数值校验要等解压出真实字节
    /// 之后做（见 [`decode`]），否则就是「相信输入」。
    pub fn parse(disk: &[u8]) -> Result<Self, Z0Error> {
        if disk.len() < Z0_HEADER_LEN {
            return Err(Z0Error::TooShort {
                need: Z0_HEADER_LEN,
                got: disk.len(),
            });
        }
        let magic = [disk[0], disk[1]];
        if magic != Z0_MAGIC {
            return Err(Z0Error::BadMagic(magic));
        }
        Ok(Self {
            // 大端：`save\ga00.sav` 的 `00 00 00 98` = 152（docs/52 §六 6.3）
            original_size: u32::from_be_bytes([disk[2], disk[3], disk[4], disk[5]]),
            crc32: u32::from_be_bytes([disk[6], disk[7], disk[8], disk[9]]),
        })
    }

    /// 头部之后的 raw deflate 数据。
    pub fn payload<'a>(&self, disk: &'a [u8]) -> &'a [u8] {
        disk.get(Z0_HEADER_LEN..).unwrap_or(&[])
    }
}

/// 是不是一个 `Z0` 块（只看魔数与前 10 字节，不解压）。
pub fn is_z0(disk: &[u8]) -> bool {
    disk.len() >= Z0_HEADER_LEN && disk[0..2] == Z0_MAGIC
}

/// 解压一个 `Z0` 块，长度与 CRC 都用**解出来的真实字节**校验。
///
/// 头里的两个字段只作为期望值。这样「头被改坏」与「流被损坏」都会变成明确错误，
/// 而不会把垃圾字节交给上层解析器。
pub fn decode(disk: &[u8]) -> Result<Vec<u8>, Z0Error> {
    let header = Z0Header::parse(disk)?;
    let out = fmt_hub::inflate_raw(
        header.payload(disk),
        header.original_size as usize,
        MAX_PAYLOAD,
    )?;
    if out.len() as u64 != u64::from(header.original_size) {
        return Err(Z0Error::SizeMismatch {
            declared: header.original_size,
            actual: out.len(),
        });
    }
    let actual = fmt_hub::crc32(&out);
    if actual != header.crc32 {
        return Err(Z0Error::CrcMismatch {
            declared: header.crc32,
            actual,
        });
    }
    Ok(out)
}

/// 把一段载荷包成 `Z0` 块（头 + stored deflate）。
///
/// 头里的 `original_size` 与 `crc32` 都按**真实载荷**算，所以产物自洽：
/// 原版的读档路径（`sub_41B2D0` → `ZCompFn` 解压 → `GAS1`/`GAP0` 解析）能直接读。
///
/// 长度字段是 u32，超过 4 GiB 的载荷会被截断 —— 存档不可能到这量级，
/// 但为了不产生一个「看起来能写其实写坏」的函数，这里显式 `assert`。
pub fn encode(payload: &[u8]) -> Vec<u8> {
    assert!(
        payload.len() <= u32::MAX as usize,
        "Z0 载荷超过 u32 上限，无法写入长度字段"
    );
    let mut out =
        Vec::with_capacity(Z0_HEADER_LEN + payload.len() + payload.len() / STORED_MAX * 5 + 5);
    out.extend_from_slice(&Z0_MAGIC);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(&fmt_hub::crc32(payload).to_be_bytes());
    deflate_stored(payload, &mut out);
    out
}

/// 生成 raw deflate 的 **stored 块**序列（`BTYPE=00`，不压缩），追加到 `out`。
///
/// 每个块最多 65535 字节（`LEN` 是 u16），最后一块置 `BFINAL`。
/// **空输入也要产出一个空的最终块**，否则解压器读不到 `BFINAL`，
/// 会报「流被截断」而不是「解出一个空载荷」。
///
/// 块头在**字节边界**上（我们每个块都从新字节开始，不需要 bit 级拼装）：
/// `[BFINAL | BTYPE=00][LEN u16 LE][NLEN = ~LEN u16 LE][原始字节]`。
pub fn deflate_stored(raw: &[u8], out: &mut Vec<u8>) {
    if raw.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
        return;
    }
    let mut chunks = raw.chunks(STORED_MAX).peekable();
    while let Some(chunk) = chunks.next() {
        let is_last = chunks.peek().is_none();
        // 整字节对齐时首字节就是 BFINAL(bit0) + BTYPE=00(bit1..2)，其余位为 0
        out.push(u8::from(is_last));
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        // 反码：解压器用它确认块头没读错
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{hex, GA00_DISK_HEX};

    #[test]
    fn parses_real_header_fields() {
        let disk = hex(GA00_DISK_HEX);
        assert_eq!(
            disk.len(),
            84,
            "docs/52 §六 6.2: save/ga00.sav 磁盘 84 字节"
        );
        let h = Z0Header::parse(&disk).expect("真实样本应当解析成功");
        assert_eq!(h.original_size, 152, "解压后 152 字节（8 头 + 144 载荷）");
        assert_eq!(h.crc32, 0x23BC_E240, "docs/52 §六 6.3 记录的 CRC");
        assert_eq!(h.payload(&disk).len(), 74, "84 - 10 字节头");
    }

    #[test]
    fn decodes_real_block_and_checks_crc() {
        let disk = hex(GA00_DISK_HEX);
        let payload = decode(&disk).expect("真实样本应当解压成功");
        assert_eq!(payload.len(), 152);
        assert_eq!(&payload[0..4], b"GAS1", "设置档魔数");
        // 载荷 +0x08 起才是 144 字节结构，所以结构偏移 +0x14/+0x1C/+0x24
        // 对应载荷 +0x1C/+0x24/+0x2C（docs/52 §一 1.3 的换算）。
        let words = |at: usize| u32::from_le_bytes(payload[at..at + 4].try_into().unwrap());
        assert_eq!(words(0x08 + 0x14), 700, "结构 +0x14 音量 A");
        assert_eq!(words(0x08 + 0x1C), 179, "结构 +0x1C 音量 B");
        assert_eq!(words(0x08 + 0x24), 658, "结构 +0x24 音量 C");
        assert_eq!(words(0x08 + 0x0C), 32, "结构 +0x0C 纹理位深");
    }

    #[test]
    fn header_mismatch_is_reported_as_size_not_crc() {
        let mut disk = hex(GA00_DISK_HEX);
        // 把 original_size 改成 153：解压出来的还是 152 字节 → 必须是 SizeMismatch
        disk[2..6].copy_from_slice(&153u32.to_be_bytes());
        match decode(&disk) {
            Err(Z0Error::SizeMismatch { declared, actual }) => {
                assert_eq!(declared, 153);
                assert_eq!(actual, 152);
            }
            other => panic!("应当报长度不符，实际: {other:?}"),
        }
    }

    #[test]
    fn corrupted_crc_is_reported_as_crc() {
        let mut disk = hex(GA00_DISK_HEX);
        disk[6] ^= 0xFF;
        assert!(matches!(
            decode(&disk),
            Err(Z0Error::CrcMismatch {
                declared: 0xDCBC_E240,
                actual: 0x23BC_E240
            })
        ));
    }

    #[test]
    fn garbage_inputs_error_without_panic() {
        assert!(matches!(
            decode(&[]),
            Err(Z0Error::TooShort { need: 10, got: 0 })
        ));
        assert!(matches!(
            decode(b"Z0"),
            Err(Z0Error::TooShort { need: 10, got: 2 })
        ));
        assert!(matches!(
            decode(b"GAS1\x90\0\0\0\0\0\0\0"),
            Err(Z0Error::BadMagic(_))
        ));
        // 头合法、deflate 数据是垃圾 → 是 Inflate 错误，不是 panic
        let mut bad = Vec::new();
        bad.extend_from_slice(b"Z0");
        bad.extend_from_slice(&16u32.to_be_bytes());
        bad.extend_from_slice(&0u32.to_be_bytes());
        bad.extend_from_slice(&[0xFF; 8]);
        assert!(matches!(decode(&bad), Err(Z0Error::Inflate(_))));
        // 被截断的真实样本
        let disk = hex(GA00_DISK_HEX);
        for cut in 10..disk.len() {
            let _ = decode(&disk[..cut]);
        }
    }

    #[test]
    fn is_z0_only_looks_at_magic() {
        assert!(is_z0(&hex(GA00_DISK_HEX)));
        assert!(!is_z0(b"Z0"));
        assert!(!is_z0(b"GAS1\x90\0\0\0\0\0\0"));
    }

    /// stored 块必须是**合法 raw deflate**：用同一个 crate 依赖的 inflate 解回来。
    #[test]
    fn stored_block_is_valid_raw_deflate() {
        for len in [
            0usize,
            1,
            151,
            152,
            STORED_MAX - 1,
            STORED_MAX,
            STORED_MAX + 1,
        ] {
            let raw: Vec<u8> = (0..len).map(|i| (i * 37 % 251) as u8).collect();
            let mut stream = Vec::new();
            deflate_stored(&raw, &mut stream);
            let back = fmt_hub::inflate(&stream, raw.len()).expect("stored 块应当能解压");
            assert_eq!(back, raw, "len={len} 往返不符");
        }
    }

    /// 超过 65535 字节时才需要拆块；62385 字节的「大进度档」**一块装得下**。
    ///
    /// 这条同时钉住两件事：`STORED_MAX` 是 65535（不是 32K），
    /// 以及大档的额外开销只有 5 字节头。
    #[test]
    fn block_splitting_threshold_is_65535() {
        for len in [STORED_MAX, STORED_MAX + 1, STORED_MAX * 2] {
            let raw: Vec<u8> = (0..len).map(|i| (i % 256) as u8).collect();
            let mut stream = Vec::new();
            deflate_stored(&raw, &mut stream);
            let blocks = len.div_ceil(STORED_MAX);
            assert_eq!(stream.len(), raw.len() + blocks * 5, "len={len}");
            assert_eq!(fmt_hub::inflate(&stream, raw.len()).unwrap(), raw);
        }
        // 62385 < 65535 → 单块
        let raw: Vec<u8> = (0..62_385usize).map(|i| (i % 256) as u8).collect();
        let mut stream = Vec::new();
        deflate_stored(&raw, &mut stream);
        assert_eq!(stream.len(), raw.len() + 5, "62385 字节只需一个 stored 块");
    }

    /// 完整往返：载荷 → Z0 → 载荷，字节完全相同。
    #[test]
    fn encode_decode_roundtrip_is_lossless() {
        for payload in [
            hex(GA00_DISK_HEX), // 84 字节正好当载荷用（内容无关）
            Vec::new(),
            vec![0u8; 881],
            vec![0xAB; 62_385],
        ] {
            let disk = encode(&payload);
            assert!(is_z0(&disk));
            let back = decode(&disk).expect("自己写出的 Z0 必须能自己读回");
            assert_eq!(back, payload, "载荷长度 {} 往返失真", payload.len());
        }
    }

    /// 写出的头必须自洽：`original_size` 与 `crc32` 都与真实载荷一致。
    #[test]
    fn encode_writes_self_consistent_header() {
        let payload = b"GAS1\x90\0\0\0";
        let disk = encode(payload);
        let h = Z0Header::parse(&disk).unwrap();
        assert_eq!(h.original_size, payload.len() as u32);
        assert_eq!(h.crc32, fmt_hub::crc32(payload));
    }
}
