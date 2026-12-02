//! IPF 容器格式（只读）。
//!
//! 规格来源：`docs/02-容器格式规格.md`，仲裁见 `docs/06-规格仲裁与整合.md`。
//!
//! # 结构
//!
//! ```text
//! gadatNNN.pak :  "IPF "(4) + u32LE count(4) + count × { hash, offset, size }（各 u32LE）
//! gadatNNN.pMM :  分卷数据，MM = offset >> 28
//! ```
//!
//! 卷内偏移 = `offset & 0x0FFF_FFFF`。
//!
//! # 压缩
//!
//! 条目可能以 `"Z0"` 开头，表示 raw deflate：
//!
//! ```text
//! "Z0"(2) + u32BE 原始大小(4) + u32BE CRC32(4) + raw deflate 数据
//! ```
//!
//! ⚠ 头部字段划分有两种等价说法（见 docs/06 §1 裁决 2），解压后必须用
//! **实际长度**校验，不盲信头部。

pub struct HubArchive;
