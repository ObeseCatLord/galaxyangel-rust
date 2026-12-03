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
//! 四层读取接口，按数据量选择：
//!
//! | 方法 | 适用 | 峰值额外内存 |
//! |---|---|---|
//! | [`AssetSource::open`] | 任意大小，**首选** | 与资源大小无关（见下） |
//! | [`AssetSource::copy_to`] | 落到写端（文件/解码器/哈希） | 恰一个 `buf_len`，恒定 |
//! | [`AssetSource::read_into`] | 已知目标缓冲 | 复用调用方缓冲 |
//! | [`AssetSource::read_small`] | 明显很小的资源（< 64 KiB 量级） | 有 `max` 硬上限 |
//!
//! 贴图动辄几百 KB 到数 MB，音频单个可达上 MB，**一律用 `open` / `copy_to`**。
//!
//! # 关于「内存恒定」的准确说法（审计结论）
//!
//! 「流式」在本项目里的含义是**解压输出侧不整块驻留**，这一点成立：
//! `open()` 返回的读取器边解压边吐，峰值内存不随解压后大小线性增长。
//!
//! 但要说清楚一个实现细节：对 `Z0`（deflate）条目，**压缩输入**目前会被
//! 整体读进内存（`fmt-hub` 的 `Inflater::new` 需要一段连续切片）。
//! 实测 `gadat*.pak` 全部 7,200 个 `Z0` 条目，压缩数据最大 754,973 字节
//! （≈0.72 MiB），加上 `fmt-hub` 内部的两份拷贝，单次 `open()` 峰值约 2.2 MiB。
//! 也就是说峰值由**压缩后**大小决定，与解压后大小（最大 1,228,852 字节）无关。
//! 详情与改进建议见 `crates/asset-source/README.md` 的审计一节。
//!
//! 原样存储（`Raw`）条目是**零拷贝**的：`open()` 直接给出分卷上的受限切片，
//! 连压缩输入缓冲都没有。实测 15,730 条 `Raw` 条目（含全部 >5 MB 的大资源，
//! 最大 11,417,660 字节）都走这条路径。

use std::fmt;
use std::io::{self, Read, Write};

/// [`AssetSource::read_small`] 的预分配上限（64 KiB）。
///
/// 资源头里的长度字段是**不可信输入**（`Z0` 头可能被改坏，见 `docs/06` 裁决 2），
/// 所以不能用它来决定一次性分配多少。真正的小资源远小于这个数，
/// 超出部分交给 `Vec` 的摊还增长。
pub const MAX_SMALL_PREALLOC: usize = 64 * 1024;

/// [`AssetSource::copy_to`] 的推荐缓冲大小（64 KiB）。
///
/// 这个尺寸能摊薄每次 `read` 的状态机开销，又不至于让常驻内存变大。
pub const DEFAULT_COPY_BUF: usize = 64 * 1024;

/// [`AssetSource::copy_to`] 允许的缓冲上限，防止调用方传入巨型缓冲。
pub const MAX_COPY_BUF: usize = 1 << 20;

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
    ///
    /// # 这是不可信值
    ///
    /// `Z0` 头是容器里的数据，可能损坏或被改过。**不要**用它做
    /// `Vec::with_capacity` 的唯一依据 —— 头说 10 亿字节就该拒绝，而不是照办。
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

    /// 把资源**流式**拷进任意 [`Write`] 端（文件、解码器、哈希器）。
    ///
    /// 这是「恒定内存」的主入口：内部只有一个 `buf_len` 大小的中转缓冲，
    /// 峰值额外内存与资源大小**无关**。`buf_len` 会被夹到
    /// `1..=[`MAX_COPY_BUF`]`，传 0 或超大值都不会炸。
    ///
    /// 返回写出的字节数。写端失败按 [`AssetError::Io`] 上抛。
    ///
    /// # 为什么参数是 `&mut dyn Write` 而不是 `<W: Write>`
    ///
    /// [`AssetSource`] 必须保持 **dyn 兼容**：上层 `Assets` 持有的是
    /// `Vec<Box<dyn AssetSource>>`（多层资源覆盖，见 `apps/desktop/src/assets_source.rs`）。
    /// 一旦 trait 里出现泛型方法，`Box<dyn AssetSource>` 就不成立，整条资源链断掉。
    ///
    /// `&mut dyn Write` 的动态分发开销是**每次 `write_all` 一次虚调用**，
    /// 相对于解压本身可以忽略。所以这里不用泛型。
    fn copy_to(
        &self,
        key: &AssetKey,
        out: &mut dyn Write,
        buf_len: usize,
    ) -> Result<u64> {
        let buf_len = buf_len.clamp(1, MAX_COPY_BUF);
        let mut r = self.open(key)?;
        let mut buf = vec![0u8; buf_len];
        let mut total = 0u64;
        loop {
            match r.read(&mut buf) {
                Ok(0) => return Ok(total),
                Ok(n) => {
                    out.write_all(&buf[..n])?;
                    total += n as u64;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// 整块读出，**仅用于确实很小的资源**（脚本行、配置、中小表）。
    ///
    /// 有 `max` 上限保护，而且是**两道**：
    ///
    /// 1. 先看 [`size`](Self::size) 报的（不可信）长度，超了直接拒绝；
    /// 2. 真读的时候用 `take(max + 1)` 兜底 —— 因为 `size` 可能**撒谎**
    ///    （头被改小），只看第 1 道的话 `read_to_end` 会一路吃到
    ///    `fmt-hub` 的 256 MiB 解压上限，`max` 保护形同虚设。
    ///
    /// 预分配也只取 `min(size, MAX_SMALL_PREALLOC)`，避免被巨型长度字段
    /// 诱导一次分配几个 GiB。
    fn read_small(&self, key: &AssetKey, max: usize) -> Result<Vec<u8>> {
        let size = self.size(key)?;
        if size > max as u64 {
            return Err(AssetError::Unsupported(
                "read_small: 资源超出上限，请改用 open() 流式读取",
            ));
        }

        // 预分配不信任头里的长度：小资源一次分配够用，大资源交给摊还增长
        let hint = (size as usize).min(max).min(MAX_SMALL_PREALLOC);
        let mut buf = Vec::with_capacity(hint);
        let mut r = self.open(key)?;
        // 第 2 道闸：多读 1 字节用来判定「是不是超了」
        let read = (&mut r).take(max as u64 + 1).read_to_end(&mut buf)?;
        if read > max {
            return Err(AssetError::Unsupported(
                "read_small: 实际解压长度超出上限（头部长度不可信），请改用 open() 流式读取",
            ));
        }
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
