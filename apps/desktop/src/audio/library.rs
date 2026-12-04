//! 容器查找：按资源键找到**能流式打开它的那一层**，交给 [`crate::audio::play`]。
//!
//! # 为什么不去用 `crate::assets_source::Assets`
//!
//! `Assets` 是资源访问的统一入口，但它现在只暴露 `read_path` / `read_hash`
//! （**整块读**，内部 `read_to_end`）。音频必须走流式读取器：
//! 4.4 MB 的 `title.wav` 整块进内存就违背了「真流式」铁律。
//!
//! `Assets` 补一个 `open(&AssetKey) -> Box<dyn Read>` 是**一行**的事，
//! 但那个文件不在本任务的写作用域内（`apps/desktop/src/assets_source.rs`
//! 正被别的任务用）。所以这里先自己开容器：
//!
//! * 只持有 `HubArchive`（每个容器的索引，最大 152 KiB）；
//! * 数据一律走 [`AssetSource::open`] 返回的流；
//! * 找到之后交给 `play()`，本模块的职责就结束了。
//!
//! 等 `Assets` 加上 `open`，把本文件的 [`Library::locate`] 换成一次 trait 调用即可。

use asset_source::{AssetKey, AssetSource};
use fmt_hub::HubArchive;

/// 一组已打开的容器（按编号升序）。
pub struct Library {
    /// 每个容器一条（打不开的编号直接跳过，原版数据不一定每个号都有）。
    archives: Vec<HubArchive>,
}

impl Library {
    /// 打开数据目录下所有能打开的容器。
    ///
    /// 编号范围与 `assets_source::Assets::open_dir` 一致（`0..=200`），
    /// 这样「音频能找到的文件」与「其它资源能找到的文件」是同一批 ——
    /// 两个不同的范围会让「图能显示但声音放不出来」这种 bug 变得莫名其妙。
    pub fn open_default() -> Result<Self, String> {
        Self::open_dir(&fmt_hub::data_dir())
    }

    /// 打开指定目录下的所有容器（测试用）。
    pub fn open_dir(dir: &std::path::Path) -> Result<Self, String> {
        let mut archives = Vec::new();
        for id in 0..=200u32 {
            if let Ok(arch) = HubArchive::open(dir, id) {
                archives.push(arch);
            }
        }
        if archives.is_empty() {
            return Err(format!(
                "{} 下一个容器都打不开。用环境变量 GA_DAT_DIR 指向资源目录。",
                dir.display()
            ));
        }
        Ok(Self { archives })
    }

    /// 已打开的容器数。
    pub fn len(&self) -> usize {
        self.archives.len()
    }

    /// 是不是一个容器都没打开（[`Self::open_dir`] 不会产出这种状态）。
    #[allow(dead_code, reason = "与 len() 配对的健全性接口；CLI 只打印 len()")]
    pub fn is_empty(&self) -> bool {
        self.archives.is_empty()
    }

    /// 找到能提供 `key` 的那一层，返回 `(序号, 容器)`。
    ///
    /// 只问 `resolve_hash`（一次二分），**不打开流** —— 找一个 4 MB 的 wav
    /// 不该先解压一遍。
    pub fn locate(&self, key: &AssetKey) -> Option<(&dyn AssetSource, AssetKey)> {
        for arch in &self.archives {
            if arch.resolve_hash(key).is_some() {
                let src: &dyn AssetSource = arch;
                return Some((src, key.clone()));
            }
        }
        None
    }

    /// 容器编号（诊断输出用）。
    pub fn ids(&self) -> Vec<u32> {
        self.archives.iter().map(HubArchive::id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 数据目录不存在就跳过（CI 上没有游戏数据，项目里的统一约定）。
    fn lib_or_skip() -> Option<Library> {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            eprintln!("跳过：{} 不存在", dir.display());
            return None;
        }
        Library::open_default().ok()
    }

    /// `title.wav` 必须能被找到，而且找到的那一层能报出 4.4 MB 的大小。
    ///
    /// 这条是「音频链路第一环」的验证：如果这里找不到，
    /// 后面所有播放代码都跑不起来。
    #[test]
    fn locate_title_wav() {
        let Some(lib) = lib_or_skip() else { return };
        let key = AssetKey::path("title.wav");
        let Some((src, key)) = lib.locate(&key) else {
            panic!("容器里应有 title.wav（gadat010.pak）");
        };
        let size = src.size(&key).expect("应能报出大小");
        assert!(
            (4_000_000..5_000_000).contains(&size),
            "title.wav 应约 4.4 MB，实际 {size}"
        );
    }

    /// 大小写不敏感：`Title.WAV` 与 `title.wav` 必须找到同一条。
    ///
    /// 容器里只有 hash，而 `filehash` 会小写化，所以这条本来该成立；
    /// 但 `AssetKey::Path` 的构造方式（`path()` 会 `to_ascii_lowercase`）
    /// 才是保证它的那一行 —— 断了会让「按名字点播音频」时灵时不灵。
    #[test]
    fn locate_is_case_insensitive() {
        let Some(lib) = lib_or_skip() else { return };
        let lower = AssetKey::path("title.wav");
        let upper = AssetKey::path("Title.WAV");
        let a = lib.locate(&lower).map(|(s, k)| s.size(&k).unwrap());
        let b = lib.locate(&upper).map(|(s, k)| s.size(&k).unwrap());
        assert_eq!(a, b, "大小写不同必须指向同一条资源");
        assert!(a.is_some(), "title.wav 应能找到");
    }

    /// 不存在的名字必须返回 `None`，不能 panic、不能给错文件。
    #[test]
    fn locate_missing_returns_none() {
        let Some(lib) = lib_or_skip() else { return };
        let key = AssetKey::path("definitely_not_here_xyz.wav");
        assert!(lib.locate(&key).is_none(), "不存在的资源必须返回 None");
    }
}
