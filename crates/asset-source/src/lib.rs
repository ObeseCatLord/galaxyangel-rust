//! 只读资源访问抽象层。
//!
//! # 硬约束（见 `docs/00-项目章程.md`）
//!
//! - **资源原样不动**：容器以原始形态只读打开，不落散文件、不重打包
//! - **流式优先**：大块数据走 [`Read`] 管道或分块回调，**不要默认整块读进内存**
//! - **不缓存解压结果到磁盘**：每次从原容器读
//!
//! # 为什么主键是路径字符串
//!
//! 容器索引里只有 `uint32 hash`。但用 `Filehash` 对 `list.txt` 建表可反查
//! **92.25%** 的条目（`docs/06` §1 裁决 1），所以：
//!
//! - 对外主键 = **路径字符串**（人写得出来、脚本引用得到）
//! - hash 是内部实现细节
//! - 那 7.75% 只能按 hash 访问，见 [`AssetKey::Hash`]
//!
//! # 流式设计
//!
//! 三层读取接口，按数据量选择：
//!
//! | 方法 | 适用 | 内存 |
//! |---|---|---|
//! | [`AssetSource::open`] | 任意大小，**首选** | 流式，恒定 |
//! | [`AssetSource::read_into`] | 已知目标缓冲 | 复用调用方缓冲 |
//! | [`AssetSource::read_small`] | 明显很小的资源（< 64 KiB 量级） | 整块 |
//!
//! 贴图动辄几百 KB 到数 MB，音频单个可达上 MB，**一律用 `open`**。

use std::fmt;
use std::io::{self, Read};

/// 资源定位键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AssetKey {
    /// 相对路径，大小写不敏感（引擎侧 `Filehash` 会小写化）。
    Path(String),
    /// 原始 32 位哈希，用于名字表未覆盖的条目。
    Hash(u32),
}

impl AssetKey {
    pub fn path(p: impl Into<String>) -> Self {
        Self::Path(p.into().to_ascii_lowercase())
    }

    pub const fn hash(h: u32) -> Self {
        Self::Hash(h)
    }
}

impl fmt::Display for AssetKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(p) => write!(f, "{p}"),
            Self::Hash(h) => write!(f, "#{h:08X}"),
        }
    }
}

impl From<&str> for AssetKey {
    fn from(s: &str) -> Self {
        Self::path(s)
    }
}

impl From<String> for AssetKey {
    fn from(s: String) -> Self {
        Self::path(s)
    }
}

/// 资源读取错误。
#[derive(Debug)]
pub enum AssetError {
    NotFound(AssetKey),
    /// 容器索引损坏（长度不符、条目越界、分卷缺失）。
    Corrupt(String),
    /// 解压或 CRC 校验失败。
    Decode(String),
    Io(io::Error),
    Unsupported(&'static str),
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(k) => write!(f, "资源不存在: {k}"),
            Self::Corrupt(m) => write!(f, "数据损坏: {m}"),
            Self::Decode(m) => write!(f, "解码失败: {m}"),
            Self::Io(e) => write!(f, "I/O 错误: {e}"),
            Self::Unsupported(m) => write!(f, "不支持的操作: {m}"),
        }
    }
}

impl std::error::Error for AssetError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for AssetError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, AssetError>;

/// 只读资源来源。
///
/// 实现者负责把键解析成**已解压**的字节流，并保证校验通过。
pub trait AssetSource {
    /// 打开资源的流式读取器（**首选**，内存恒定）。
    ///
    /// 解压按需推进，不会先解压整个条目。
    fn open(&self, key: &AssetKey) -> Result<Box<dyn Read + '_>>;

    /// 解压后的字节数，不解压即可得到（来自 Z0 头）。
    fn size(&self, key: &AssetKey) -> Result<u64>;

    /// 流式写入调用方提供的缓冲，返回写入字节数。
    ///
    /// 适合「解码器需要连续输入」或「已知目标尺寸」的场景，
    /// 相比 [`open`](Self::open) 少一层动态分发。
    fn read_into(&self, key: &AssetKey, buf: &mut [u8]) -> Result<usize> {
        let mut r = self.open(key)?;
        let mut filled = 0;
        while filled < buf.len() {
            match r.read(&mut buf[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Ok(filled)
    }

    /// 整块读出，**仅用于确实很小的资源**（脚本行、配置、中小表）。
    ///
    /// 有 `max` 上限保护：超过就报错，避免误用导致大文件整块进内存。
    fn read_small(&self, key: &AssetKey, max: usize) -> Result<Vec<u8>> {
        let size = self.size(key)?;
        if size > max as u64 {
            return Err(AssetError::Unsupported(
                "read_small: 资源超出上限，请改用 open() 流式读取",
            ));
        }
        let mut buf = Vec::with_capacity(size as usize);
        let mut r = self.open(key)?;
        r.read_to_end(&mut buf)?;
        Ok(buf)
    }

    /// 该资源是否存在。
    fn contains(&self, key: &AssetKey) -> bool {
        self.size(key).is_ok()
    }

    /// 按名字反查 hash，用于诊断「哪些条目没被名字表覆盖」。
    fn resolve_hash(&self, key: &AssetKey) -> Option<u32>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_key_is_case_insensitive() {
        assert_eq!(AssetKey::path("PacSR.TAN"), AssetKey::path("pacsr.tan"));
    }

    #[test]
    fn key_display() {
        assert_eq!(AssetKey::path("a/b.t32").to_string(), "a/b.t32");
        assert_eq!(AssetKey::hash(0xDEADBEEF).to_string(), "#DEADBEEF");
    }

    #[test]
    fn from_str_normalizes() {
        let k: AssetKey = "PACSR.TAN".into();
        assert_eq!(k, AssetKey::Path("pacsr.tan".into()));
    }
}
