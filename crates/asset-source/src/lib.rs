//! 只读资源访问抽象层。
//!
//! # 设计约束（详见 `docs/01-路线与决策.md`）
//!
//! - **C2 不改资源存储格式**：容器（`*.pak` + `*.p00..pNN`）以原始形态**只读**打开，
//!   解压在内存中完成，任何情况下不向磁盘写散文件。
//! - 上层（渲染、脚本、音频）只面对 [`AssetSource`]，不关心分卷、压缩、哈希索引。
//!
//! # 为什么主键是路径字符串
//!
//! 容器索引里只有 `uint32 hash`，没有文件名字符串。但经实测
//! （`docs/06-规格仲裁与整合.md` §1 裁决 1），用 `Filehash` 算法对 `list.txt`
//! 建表可以反查 **92.25%** 的条目，因此：
//!
//! - **对外主键 = 路径字符串**（如 `pacsr.tan`），这才是人写得出来、脚本引用得到的东西
//! - **hash 是内部实现细节**，仅用于在索引里定位
//! - 未命中那 7.75% 的条目只能靠 hash 访问，见 [`AssetKey::Hash`]
//!
//! # 分层
//!
//! ```text
//! 上层 (rt-*, scn)        ← 只认 AssetSource + 路径
//!     ↓
//! asset-source (本 crate) ← 统一的只读资源接口
//!     ↓
//! fmt-hub                 ← IPF 索引 / 分卷 / Z0
//! ```

use std::fmt;

/// 资源定位键。
///
/// 优先用路径（可读、脚本里怎么写就怎么查）；
/// 名字表里查不到时退回原始 hash（见 `docs/06` §3 的 1778 条未反查条目）。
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
    /// 名字表与容器里都找不到这个键。
    NotFound(AssetKey),
    /// 容器索引损坏（长度不符、条目越界、分卷缺失）。
    Corrupt(String),
    /// 解压或 CRC 校验失败。
    Decode(String),
    /// 底层 I/O 错误。
    Io(std::io::Error),
    /// 该来源不支持的操作。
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

impl From<std::io::Error> for AssetError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, AssetError>;

/// 只读资源来源。
///
/// 实现者负责把键解析成**完整、已解压**的字节流，并保证 CRC 校验通过。
pub trait AssetSource {
    /// 读出资源的完整字节。
    fn read(&self, key: &AssetKey) -> Result<Vec<u8>>;

    /// 资源解压后的大小（字节），不解压全部数据即可得到。
    fn size(&self, key: &AssetKey) -> Result<u32>;

    /// 该资源是否存在。
    fn contains(&self, key: &AssetKey) -> bool {
        self.size(key).is_ok()
    }

    /// 按文件名反查 hash，用于诊断「哪些条目没被名字表覆盖」。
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
