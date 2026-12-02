//! `Z0` 压缩块：解析头 + 解压 + 校验。
//!
//! 规格：`docs/02-容器格式规格.md` §4.3，仲裁：`docs/06-规格仲裁与整合.md` §1 裁决 2。
//!
//! ```text
//! +0x00  char[2]   "Z0"
//! +0x02  uint32 BE original_size   解压后字节数
//! +0x06  uint32 BE crc32           解压数据的 CRC-32（IEEE）
//! +0x0A  ...       raw deflate     windowBits = -15，无 zlib 头尾
//! ```
//!
//! # 关于头字段划分的两种说法
//!
//! `docs/06` 裁决 2 记录了另一种读法：`u8 @0x02` + `u24 BE @0x03`。
//! 但要注意 —— **这两种读法在数值上完全相同**：
//! 「u8 当最高字节 + u24 当低三位」拼出来的整数恒等于 `u32BE @0x02`，
//! 根因是 28 位卷内偏移的设计上限 256 MiB，实测最大条目解压后 1.2 MiB，
//! 所以最高字节恒为 0。真正会导致实现出错的是**把 `+0x02` 当 `u16` 读**
//! （`docs/02` 的踩坑记录），那不是口径差异而是 bug。
//!
//! 因此本模块按 `u32BE @0x02` 解析，并且**不盲信头部**：
//! 解压后用**实际长度**与**实际 CRC** 校验，不匹配就报错（见 [`decode_block`]）。

use crate::inflate::DEFAULT_MAX_OUTPUT;
use asset_source::{AssetError, Result};
use std::io::Read;

/// `Z0` 魔数。
pub const Z0_MAGIC: [u8; 2] = *b"Z0";

/// `Z0` 定长头部的字节数。
pub const Z0_HEADER_LEN: usize = 10;

/// 解析出来的 `Z0` 头部。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Z0Header {
    /// 解压后字节数（头部记录值）
    pub original_size: u32,
    /// 解压数据的 CRC-32（头部记录值）
    pub crc32: u32,
}

impl Z0Header {
    /// 若 `stored` 以 `"Z0"` 开头则解析头部，否则返回 `None`。
    ///
    /// 只做「是不是 Z0」和「够不够 10 字节」的判断，不校验数值。
    pub fn parse(stored: &[u8]) -> Option<Self> {
        if stored.len() < Z0_HEADER_LEN || stored[0..2] != Z0_MAGIC {
            return None;
        }
        Some(Self {
            original_size: u32::from_be_bytes([stored[2], stored[3], stored[4], stored[5]]),
            crc32: u32::from_be_bytes([stored[6], stored[7], stored[8], stored[9]]),
        })
    }

    /// 压缩数据（头部之后的 raw deflate 流）的切片。
    pub fn payload<'a>(&self, stored: &'a [u8]) -> &'a [u8] {
        // 调用方保证 stored 来自 parse()，长度至少 10
        if stored.len() < Z0_HEADER_LEN {
            return &[];
        }
        &stored[Z0_HEADER_LEN..]
    }
}

/// 判断一段存储字节是不是 `Z0` 块。
pub fn is_z0(stored: &[u8]) -> bool {
    stored.len() >= Z0_HEADER_LEN && stored[0..2] == Z0_MAGIC
}

/// 解压一个 `Z0` 块，并用**实际结果**校验长度与 CRC。
///
/// 校验是强制的：头部记录的 `original_size` 与 `crc32` 只作为**期望值**，
/// 判定完全基于解压出来的真实字节。这样「压缩流损坏」和「头被改坏」
/// 都会变成明确的错误，而不是把垃圾数据交给上层。
///
/// 这是整块接口；需要流式处理大资源时用
/// [`Z0BlockReader`] 或 [`crate::archive::HubArchive::open_reader`]。
pub fn decode_block(stored: &[u8]) -> Result<Vec<u8>> {
    let mut r = Z0BlockReader::open(stored)?;
    let mut out = Vec::new();
    // 解压/校验类失败统一归到 `Decode`（便于上层区分「数据坏了」与「磁盘/句柄出问题」）
    r.read_to_end(&mut out).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            AssetError::Decode(e.to_string())
        } else {
            AssetError::Io(e)
        }
    })?;
    Ok(out)
}

/// `Z0` 块的流式读取器。
///
/// 边解压边校验，「读到底」时做长度与 CRC 的终校验。
pub struct Z0BlockReader<'a> {
    /// 解压器
    inf: crate::inflate::Inflater,
    /// 头部（校验期望值）
    header: Z0Header,
    /// 已解出字节数
    seen: u64,
    /// 累计 CRC
    crc: crate::crc32::Crc32,
    /// 是否已完成终校验
    checked: bool,
    /// 借用标记（便于以后改成零拷贝）
    _marker: std::marker::PhantomData<&'a [u8]>,
}

impl<'a> Z0BlockReader<'a> {
    /// 从一个完整的 `Z0` 块（10 字节头 + deflate 数据）建读取器。
    pub fn open(stored: &'a [u8]) -> Result<Self> {
        let header = Z0Header::parse(stored).ok_or_else(|| {
            AssetError::Decode("不是 Z0 块（魔数不匹配或长度不足 10 字节）".into())
        })?;
        let payload = &stored[Z0_HEADER_LEN..];
        Ok(Self {
            inf: crate::inflate::Inflater::new(payload, DEFAULT_MAX_OUTPUT),
            header,
            seen: 0,
            crc: crate::crc32::Crc32::new(),
            checked: false,
            _marker: std::marker::PhantomData,
        })
    }

    /// 头部信息。
    pub const fn header(&self) -> Z0Header {
        self.header
    }
}

impl std::io::Read for Z0BlockReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::io::{Error, ErrorKind};

        if buf.is_empty() {
            return Ok(0);
        }
        // 已解完：结算校验
        if self.inf.is_finished() && !self.checked {
            self.checked = true;
            if self.seen != self.header.original_size as u64 {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "解压长度不符: 头部记录 {} 字节，实际 {} 字节",
                        self.header.original_size, self.seen
                    ),
                ));
            }
            let actual = self.crc.finish();
            if actual != self.header.crc32 {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!(
                        "CRC32 校验失败: 头部 {:08X}，实际 {:08X}",
                        self.header.crc32, actual
                    ),
                ));
            }
            return Ok(0);
        }

        let n = self
            .inf
            .read_into(buf)
            .map_err(|e| Error::new(ErrorKind::InvalidData, e.to_string()))?;
        self.crc.update(&buf[..n]);
        self.seen += n as u64;
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crc32::crc32;

    /// docs/02 §4.3 的实测样本：`gadat000.p00` 偏移 0 的头。
    #[test]
    fn parse_known_header() {
        let hdr = [
            0x5A, 0x30, // "Z0"
            0x00, 0x00, 0x03, 0xA4, // 932 BE
            0x83, 0xDB, 0x1F, 0xE8, // CRC
        ];
        let h = Z0Header::parse(&hdr).expect("应当解析成功");
        assert_eq!(h.original_size, 932);
        assert_eq!(h.crc32, 0x83DB_1FE8);
    }

    /// 大尺寸样本：证明 `+0x02` 必须按 4 字节读（docs/02 §4.3）。
    #[test]
    fn parse_over_64k_header() {
        let hdr = [
            0x5A, 0x30, 0x00, 0x01, 0x4A, 0x5A, 0xCB, 0x73, 0x9F, 0xFD,
        ];
        let h = Z0Header::parse(&hdr).expect("应当解析成功");
        // 若把 +0x02 当 u16 读会得到 0
        assert_eq!(h.original_size, 84570);
        assert_eq!(h.crc32, 0xCB73_9FFD);
    }

    #[test]
    fn non_z0_is_none() {
        assert!(Z0Header::parse(b"RIFF").is_none());
        assert!(Z0Header::parse(b"Z0").is_none(), "不足 10 字节也不应解析");
        assert!(Z0Header::parse(b"Z1\x00\x00\x00\x00\x00\x00\x00\x00").is_none());
    }

    /// 完整往返：造一个 Z0 块并解压。
    #[test]
    fn roundtrip_simple_block() {
        let mut block = Vec::new();
        block.extend_from_slice(b"Z0");
        let data = b"Hello, deflate!";
        block.extend_from_slice(&(data.len() as u32).to_be_bytes());
        block.extend_from_slice(&crc32(data).to_be_bytes());
        // zlib 用 level=0 生成的存储块
        block.extend_from_slice(&[
            0x01, 0x0F, 0x00, 0xF0, 0xFF, 0x48, 0x65, 0x6C, 0x6C, 0x6F, 0x2C, 0x20, 0x64, 0x65,
            0x66, 0x6C, 0x61, 0x74, 0x65, 0x21,
        ]);
        let out = decode_block(&block).expect("应当解压成功");
        assert_eq!(out, data);
    }

    /// 改坏压缩数据的一个字节 → CRC 必须报错。
    #[test]
    fn corrupted_payload_fails_crc() {
        let data = b"ABCABCABCABC";
        let mut block = Vec::new();
        block.extend_from_slice(b"Z0");
        block.extend_from_slice(&(data.len() as u32).to_be_bytes());
        block.extend_from_slice(&crc32(data).to_be_bytes());
        // 固定 Huffman 流：73747276842100
        block.extend_from_slice(&[0x73, 0x74, 0x72, 0x76, 0x84, 0x21, 0x00]);

        assert!(decode_block(&block).is_ok());

        // 翻转最后一个字节：deflate 本身没有校验，篡改后完全可能「解得出东西」
        // （实测这一例解出 `ABCABCABCABCO`，长度还变成了 13），必须靠 CRC 发现。
        let mut bad = block.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0xFF;
        let err = decode_block(&bad).expect_err("篡改后必须报错");
        let msg = err.to_string();
        assert!(
            msg.contains("CRC32")
                || msg.contains("解压")
                || msg.contains("解码失败")
                || msg.contains("长度不符"),
            "错误信息应当指明 CRC / 解码失败 / 长度不符，实际: {msg}"
        );
    }

    /// 改坏头部记录的 CRC → 必须报错（证明我们不盲信头部）。
    #[test]
    fn corrupted_header_crc_fails() {
        let data = b"ABCABCABCABC";
        let mut block = Vec::new();
        block.extend_from_slice(b"Z0");
        block.extend_from_slice(&(data.len() as u32).to_be_bytes());
        block.extend_from_slice(&0xDEAD_BEEFu32.to_be_bytes());
        block.extend_from_slice(&[0x73, 0x74, 0x72, 0x76, 0x84, 0x21, 0x00]);
        let err = decode_block(&block).expect_err("头部 CRC 被改坏必须报错");
        assert!(err.to_string().contains("CRC32"), "实际: {err}");
    }

    /// 改坏头部记录的长度 → 必须报错（用实际长度校验）。
    #[test]
    fn corrupted_header_size_fails() {
        let data = b"ABCABCABCABC";
        let mut block = Vec::new();
        block.extend_from_slice(b"Z0");
        block.extend_from_slice(&99u32.to_be_bytes()); // 谎报 99
        block.extend_from_slice(&crc32(data).to_be_bytes());
        block.extend_from_slice(&[0x73, 0x74, 0x72, 0x76, 0x84, 0x21, 0x00]);
        let err = decode_block(&block).expect_err("头部长度被改坏必须报错");
        assert!(err.to_string().contains("长度不符"), "实际: {err}");
    }

    /// 少于 10 字节的 Z0 头 → 明确报错，不 panic。
    #[test]
    fn short_block_is_error() {
        assert!(decode_block(b"Z0\x00\x00").is_err());
        assert!(decode_block(b"").is_err());
    }
}
