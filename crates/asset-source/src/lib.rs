//! 只读资源访问抽象层。
//!
//! # 设计约束（详见 `docs/01-路线与决策.md`）
//!
//! - **C2 不改资源存储格式**：容器（`*.pak` + `*.p00..pNN`）以原始形态**只读**打开，
//!   解密与解压在内存中完成，任何情况下不向磁盘写散文件。
//! - 上层（渲染、脚本、音频）只面对 [`AssetSource`]，完全不知道分卷、压缩、
//!   哈希索引的存在。
//!
//! # 分层
//!
//! ```text
//! 上层 (rt-*)            ← 只认 AssetSource
//!     ↓
//! asset-source (本 crate) ← 本层：统一的只读资源接口
//!     ↓
//! fmt-hub 等格式实现      ← 具体容器解析（待 P0 规格确定后实现）
//! ```

use std::fmt;

/// 资源标识。
///
/// 容器内的条目**没有文件名字符串**，只有 32 位哈希（见 `docs/02-容器格式规格.md`）。
/// 因此在运行时，一个资源要靠 `(容器号, 哈希)` 唯一定位，而不是靠路径字符串。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AssetId {
    /// 容器序号，例如 `gadat011` 里的 `11`。
    pub container: u32,
    /// 容器内条目哈希（原始 uint32，非字符串）。
    pub hash: u32,
}

impl AssetId {
    pub const fn new(container: u32, hash: u32) -> Self {
        Self { container, hash }
    }
}

impl fmt::Display for AssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "gadat{:03}:{:08X}", self.container, self.hash)
    }
}

/// 资源读取错误。
#[derive(Debug)]
pub enum AssetError {
    /// 容器不存在。
    ContainerNotFound(u32),
    /// 容器内没有这个哈希的条目。
    EntryNotFound(AssetId),
    /// 索引或数据损坏。
    Corrupt(String),
    /// 解压/解密失败。
    Decode(String),
    /// 底层 I/O 错误。
    Io(std::io::Error),
    /// 该来源不支持的操作。
    Unsupported(&'static str),
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContainerNotFound(c) => write!(f, "容器不存在: gadat{c:03}"),
            Self::EntryNotFound(id) => write!(f, "条目不存在: {id}"),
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

impl From<std::io::Error> for AssetError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, AssetError>;

/// 只读资源来源。
///
/// 实现者负责把 `AssetId` 解析成**完整、已解压解密**的字节流。
/// 调用方拿到的是最终字节，不需要也不允许再处理分卷或压缩。
pub trait AssetSource {
    /// 读出条目的完整字节。
    fn read(&self, id: AssetId) -> Result<Vec<u8>>;

    /// 列出某个容器内的全部条目，按哈希排序。
    fn list(&self, container: u32) -> Result<Vec<AssetId>>;

    /// 条目解压后的大小（字节）。
    ///
    /// 上层做预分配或流式解码时需要它，避免先 `read` 再测长度。
    fn size(&self, id: AssetId) -> Result<u32>;

    /// 该条目是否存在于容器中。
    fn contains(&self, id: AssetId) -> Result<bool> {
        match self.size(id) {
            Ok(_) => Ok(true),
            Err(AssetError::EntryNotFound(_)) => Ok(false),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_id_display() {
        let id = AssetId::new(11, 0xDEADBEEF);
        assert_eq!(id.to_string(), "gadat011:DEADBEEF");
    }

    #[test]
    fn asset_id_ordering_is_stable() {
        let a = AssetId::new(1, 10);
        let b = AssetId::new(1, 20);
        let c = AssetId::new(2, 5);
        assert!(a < b);
        assert!(b < c);
    }
}
