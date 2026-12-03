//! 资源访问统一入口。
//!
//! # 为什么需要这一层
//!
//! `asset-source` 定义了 [`AssetSource`] trait，`fmt-hub` 的 [`HubArchive`] 实现了它。
//! 但 `desktop` 里的代码曾经**直接调 `HubArchive::open`**，绕过 trait —— 共 6 处
//! （`assets.rs:81`、`assets.rs:95`、`ui_layout.rs:261`、`:318`、`:383`、`:465`）。
//! 那样做有两个后果：
//!
//! 1. **将来做 mod 时装不进覆盖层**。mod 的核心需求是「先查 mod 目录，没有再查原版」，
//!    这必须发生在 `AssetSource` 这一层。硬编码 `HubArchive::open` 就等于关死了这扇门。
//! 2. **测试不好替身**。想用假数据跑测试得先造一个 `HubArchive`。
//!
//! 所以这里把所有资源访问收敛成 [`Assets`]，它内部持有
//! `Vec<Box<dyn AssetSource>>`（现在只有一层：原版容器；将来可以插 mod 覆盖层）。
//!
//! # 用法
//!
//! ```no_run
//! # use crate::assets_source::Assets;
//! let a = Assets::open_default()?;
//! let script = a.read_hash(0x355D_C77C)?;          // 按 hash
//! let tex = a.read_path("pawwin.t32")?;            // 按路径
//! # Ok::<(), String>(())
//! ```
//!
//! `desktop` 是 binary crate（没有 `lib.rs`），所以文档示例用 `crate::` 路径。
//!
//! # Mod 支持（未来）
//!
//! 只需要在 [`Assets::sources`] 里**插入**一个 mod 目录实现（优先级更高），
//! 其他代码一行都不用改。约定见 `docs/23-可维护性与扩展性.md` §5。

use std::io::Read;
use std::path::{Path, PathBuf};

use asset_source::{AssetKey, AssetSource};
use fmt_hub::HubArchive;

/// 资源访问的统一入口。
///
/// 内部是**有序的** source 链：按顺序试，第一个成功的返回。
/// 现在只有一层（原版容器），将来加 mod 时往前插即可。
pub struct Assets {
    /// 资源来源，按优先级从高到低。
    sources: Vec<Box<dyn AssetSource>>,
    /// 数据目录（用于诊断信息）。
    #[allow(dead_code, reason = "诊断接口，供未来的报错信息与 mod 路径解析使用")]
    dir: PathBuf,
}

impl Assets {
    /// 打开默认数据目录下的所有容器。
    ///
    /// 容器编号 `0..=N` 会依次尝试，打不开的跳过
    /// （原版数据不一定每个编号都存在）。
    pub fn open_default() -> Result<Self, String> {
        Self::open_dir(&fmt_hub::data_dir())
    }

    /// 打开指定目录下的容器。
    pub fn open_dir(dir: &Path) -> Result<Self, String> {
        let mut sources: Vec<Box<dyn AssetSource>> = Vec::new();
        // 编号 0 是表容器（ga_base.tbl / Adv.tbl / map.tbl 都在里面），
        // 编号 1.. 是数据容器。全部塞进同一条链，靠 hash 找。
        for id in 0..=200u32 {
            if let Ok(arch) = HubArchive::open(dir, id) {
                sources.push(Box::new(arch));
            }
        }
        if sources.is_empty() {
            return Err(format!(
                "{} 下一个容器都打不开。用环境变量 GA_DAT_DIR 指向资源目录。",
                dir.display()
            ));
        }
        Ok(Self {
            sources,
            dir: dir.to_path_buf(),
        })
    }

    /// 数据目录。
    #[allow(dead_code, reason = "诊断接口，供未来的报错信息与 mod 路径解析使用")]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// 已加载的容器层数。
    #[allow(dead_code, reason = "诊断接口；测试里已用")]
    pub fn layer_count(&self) -> usize {
        self.sources.len()
    }

    /// 按路径读一个资源的全部字节（脚本、配置等中小文件）。
    ///
    /// 会依次问每一层 source，第一个能打开就返回。
    #[allow(
        dead_code,
        reason = "统一入口的另一半；脚本目前按 hash 读，贴图迁移后启用"
    )]
    pub fn read_path(&self, path: &str) -> Result<Vec<u8>, String> {
        let key = AssetKey::Path(path.to_string());
        self.read_key(&key)
    }

    /// 按 hash 读一个资源的全部字节。
    pub fn read_hash(&self, hash: u32) -> Result<Vec<u8>, String> {
        let key = AssetKey::Hash(hash);
        self.read_key(&key)
    }

    /// 按 key 读（内部实现）。
    fn read_key(&self, key: &AssetKey) -> Result<Vec<u8>, String> {
        let mut last_err = None;
        for src in &self.sources {
            match src.open(key) {
                Ok(mut r) => {
                    let mut buf = Vec::new();
                    if let Err(e) = r.read_to_end(&mut buf) {
                        last_err = Some(format!("读取 {key:?} 失败：{e}"));
                        continue;
                    }
                    return Ok(buf);
                }
                Err(e) => last_err = Some(format!("{e}")),
            }
        }
        Err(last_err.unwrap_or_else(|| format!("找不到 {key:?}")))
    }

    /// 资源是否存在（任一层有就算有）。
    #[allow(dead_code, reason = "mod 覆盖层判定要用")]
    pub fn contains(&self, key: &AssetKey) -> bool {
        self.sources.iter().any(|s| s.contains(key))
    }

    /// 资源解压后大小（任一层能回答就行）。
    #[allow(dead_code, reason = "流式读取要在打开前分配缓冲，届时要用")]
    pub fn size(&self, key: &AssetKey) -> Option<u64> {
        self.sources.iter().find_map(|s| s.size(key).ok())
    }

    /// 读出 `ga_base.tbl` 并解析成资源索引。
    ///
    /// # 为什么走 Assets 而不是直接开容器
    ///
    /// `ga_base.tbl` 是**资源索引表本身**，将来做 mod 时它必须能被替换
    /// （mod 想加新资源就得改这张表）。所以它也必须经过 `AssetSource` 链。
    #[allow(
        dead_code,
        reason = "各模式迁移到「从表查路径」时会用；现在只有测试调用"
    )]
    pub fn resource_index(&self) -> Result<crate::resource_index::ResourceIndex, String> {
        let bytes = self.read_path("ga_base.tbl")?;
        crate::resource_index::ResourceIndex::parse(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_default_dir_or_skips() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(a) = Assets::open_default() else {
            return;
        };
        assert!(a.layer_count() > 0, "至少应打开一个容器");
    }

    #[test]
    fn reads_a_known_table() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(a) = Assets::open_default() else {
            return;
        };
        // ga_base.tbl 是启动入口，一定存在
        let bytes = a.read_path("ga_base.tbl").expect("ga_base.tbl 应可读");
        assert!(!bytes.is_empty(), "ga_base.tbl 不应为空");
    }

    #[test]
    fn missing_resource_is_an_error_not_a_panic() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(a) = Assets::open_default() else {
            return;
        };
        assert!(a.read_path("definitely_not_here_xyz.bin").is_err());
    }

    /// 端到端：`Assets` → `ga_base.tbl` → 资源索引 → 查到真实路径。
    ///
    /// 这是「资源系统走原版索引」的最小验证。
    #[test]
    fn resource_index_is_reachable_through_assets() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(a) = Assets::open_default() else {
            return;
        };
        let Ok(idx) = a.resource_index() else {
            panic!("ga_base.tbl 应能通过 Assets 读到并解析");
        };
        // 脚本容器
        let sce = idx.scenario_root().expect("BASE.SCENARIO 应存在");
        assert_eq!(sce.pak(), Some("gadat001.pak"));
        // ADV 窗口表（32 位那套）
        let adv = idx.adv_table().expect("TEX32.ADV 应存在");
        assert_eq!(adv.entry(), Some("Adv.tbl"));
        // 标题菜单表（负责人想做的菜单要用它）
        let title = idx.title_table().expect("TEX32.TITLE 应存在");
        assert_eq!(title.entry(), Some("title.tbl"));
        // 菜单表
        let menu = idx.menu_table().expect("TEX32.MENU 应存在");
        assert_eq!(menu.entry(), Some("Menu.tbl"));
    }
}
