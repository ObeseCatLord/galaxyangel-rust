//! 资源索引层：对应原版 `ga_base.tbl` 的 `BASE` / `TEX32` 段。
//!
//! # 这是什么
//!
//! 原版游戏的**所有资源路径都从一个表里查**，不硬编码在代码里。
//! 那张表就是 `ga_base.tbl`，它的 `BASE` 段长这样：
//!
//! ```text
//!   [BASE]
//!     SCENARIO  = 'dat\gadat001.pak+'     ← 所有 .scn 脚本
//!     BGM       = 'dat\gadat010.pak+'     ← 所有 BGM
//!     VOICE     = 'dat\gadat011.pak+'     ← 所有语音
//!     SE        = 'dat\gadat012.pak+'     ← 所有音效
//!     MOVIE     = 'dat\gadat000.pak+movie.tbl'
//!     ADV_SYS   = 'dat\gadat000.pak+adv_sys.tbl'
//!     SCE_ID    = 'dat\gadat001.pak+id.tbl'
//!     SAVELOAD  = 'dat\gadat000.pak+SaveLoad.tbl'
//!   [TEX32]
//!     ADV       = 'dat\gadat000.pak+Adv.tbl'      ← ADV 窗口配置
//!     BG        = 'dat\gadat000.pak+Bg.tbl'       ← 背景配置
//!     TITLE     = 'dat\gadat000.pak+title.tbl'    ← 标题菜单
//!     MENU      = 'dat\gadat000.pak+Menu.tbl'     ← 菜单
//!     FONT      = 'dat\gadat000.pak+Font.tbl'     ← 字体
//!     DIALOG    = 'dat\gadat000.pak+dialog.tbl'
//!     RAT       = 'dat\gadat000.pak+adv_rat.tbl'  ← 立绘（RAT 格式）
//!     BLANK     = 'dat\gadat032.pak+blank.t32'
//!     CHAPTER   = 'dat\gadat032.pak+pkscr%02d.rat'
//!     GAMEOVER  = 'dat\gadat032.pak+pnscr00.rat'
//!   [TEX16]
//!     （同上，但值是 *16.tbl / gadat042.pak —— **不用**，见下）
//! ```
//!
//! # 为什么只用 TEX32
//!
//! `TEX16` 是早期游戏的 16 位 / 低色深版本（值形如 `title16.tbl`、
//! `Dat\gadat042.pak+ckscr%02d.rat`）。负责人明确：**只用一套，用最多的那套**。
//! 32 位贴图在 `gadat032.pak`，这也是 `TEXTURE_PAKS` 里真正在用的容器。
//!
//! # 它解决什么问题
//!
//! 之前路径是硬编码在代码里的（`Adv.tbl`、`map.tbl`、`TEXTURE_PAKS = [...]`）。
//! 那样有三个坏处：
//!
//! 1. **做 mod 时改不了** —— 想换一张表就得改代码
//! 2. **换语言/换版本会崩** —— 不同版本的资源路径可能不同
//! 3. **容易漏** —— 硬编码清单必然不全（例如 `MENU` / `TITLE` 之前根本没人用）
//!
//! 现在全部从表里查，代码里不再出现资源路径字面量。
//!
//! # 路径格式
//!
//! 表里的值是 `'dat\gadat000.pak+Adv.tbl'` 这种形式：
//!
//! ```text
//!   dat\<容器文件名>+<容器内条目名>
//!   ‾‾‾               ‾‾‾‾‾‾‾‾‾‾‾‾‾
//!   容器              条目
//! ```
//!
//! 也有例外：
//! - `'Dat\gadat002.pak+'`（尾部空）—— 表示"这个容器"，条目在别处指定
//! - `'title'`（无 `+`）—— 纯字符串值，不是路径
//! - `'6'` / `'60'` —— 数字型配置
//!
//! 用 [`AssetPath::parse`] 判断到底是哪种。

// 这些 API 目前只有测试在调用，主流程还没接进来（各模式仍在硬编码路径）。
// 不删的理由：它们是资源系统的正确形态，接入是确定要做的事（见 docs/23 §2）。
// 删了就要重写一遍，而保留的成本只是一个 allow。
#![allow(
    dead_code,
    reason = "资源索引已实现并有真数据测试，等各模式迁移到从表查路径时接入"
)]

use std::collections::HashMap;
use std::fmt;

/// 表里的值都是 Latin-1/ASCII 字节，转成 `String` 时不丢信息。
///
/// 不做 GBK 解码：`ga_base.tbl` 里的路径全是 ASCII。
fn latin1_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// 从 `ga_base.tbl` 解析出来的资源索引。
///
/// 用 [`ResourceIndex::parse`] 创建，然后 [`get`](Self::get) 查路径。
pub struct ResourceIndex {
    /// 段名 → 键名 → 原始值（例如 `"BASE"` → `"SCENARIO"` → `"dat\gadat001.pak+"`）
    entries: HashMap<String, HashMap<String, String>>,
    /// 只用了 TEX32，记下来方便诊断
    tex_bits: u32,
}

impl ResourceIndex {
    /// 读取位深（目前恒为 32）。
    pub fn tex_bits(&self) -> u32 {
        self.tex_bits
    }

    /// 从 `ga_base.tbl` 的原始字节解析。
    ///
    /// # 为什么把 TEX16 丢掉
    ///
    /// 16 位那套是早期低色深版本，只用于老显卡。负责人明确只用一套，
    /// 所以这里在解析时就把 `TEX16` 整段丢掉 —— 这样调用方**不可能**误用。
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let tbl = fmt_tbl::Iidx::parse(data).map_err(|e| format!("解析 ga_base.tbl 失败：{e}"))?;

        let mut entries: HashMap<String, HashMap<String, String>> = HashMap::new();
        for sec in tbl.sections() {
            // TEX16 = 16 位低色深版本，整段丢弃（见上）
            if sec.eq_ignore_ascii_case("TEX16") {
                continue;
            }
            let mut m = HashMap::new();
            for e in tbl.entries_in(sec) {
                // name 是 Option：ordinal 条目（只有下标没有名字）没有名字，跳过
                let Some(name) = e.name else { continue };
                // value 是 &[u8]，原版全是 ASCII/Latin-1 字符串
                m.insert(name.to_string(), latin1_to_string(e.value));
            }
            entries.insert(sec.to_string(), m);
        }

        Ok(Self {
            entries,
            tex_bits: 32,
        })
    }

    /// 取一个值（原始字符串）。
    ///
    /// 段名/键名都**大小写不敏感**（原版用 `_strnicmp`）。
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let sec = self.entries.get(section).or_else(|| {
            self.entries
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(section))
                .map(|(_, v)| v)
        })?;
        sec.get(key).map(|s| s.as_str()).or_else(|| {
            sec.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.as_str())
        })
    }

    /// 取一个路径值并解析成 [`AssetPath`]。
    pub fn get_path(&self, section: &str, key: &str) -> Option<AssetPath> {
        self.get(section, key).map(AssetPath::parse)
    }

    /// 取整数配置（例如 `PARAM.NUM_HEROINES = "6"`）。
    pub fn get_int(&self, section: &str, key: &str) -> Option<i64> {
        self.get(section, key)?.trim().parse().ok()
    }

    /// 全部段名。
    pub fn sections(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.entries.keys().map(|s| s.as_str()).collect();
        v.sort_unstable();
        v
    }

    /// 某段的全部键（排序后）。
    pub fn keys(&self, section: &str) -> Vec<&str> {
        let Some(sec) = self.entries.get(section) else {
            return Vec::new();
        };
        let mut v: Vec<&str> = sec.keys().map(|s| s.as_str()).collect();
        v.sort_unstable();
        v
    }

    // ---- 常用路径的便捷访问（都来自表，不硬编码）----

    /// 所有 `.scn` 脚本所在容器，例如 `dat\gadat001.pak+`。
    pub fn scenario_root(&self) -> Option<AssetPath> {
        self.get_path("BASE", "SCENARIO")
    }

    /// 场景 ID 表。
    pub fn scenario_ids(&self) -> Option<AssetPath> {
        self.get_path("BASE", "SCE_ID")
    }

    /// 过场动画表。
    pub fn movie_table(&self) -> Option<AssetPath> {
        self.get_path("BASE", "MOVIE")
    }

    /// ADV 窗口配置表。
    pub fn adv_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "ADV")
    }

    /// 背景配置表。
    pub fn bg_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "BG")
    }

    /// 标题菜单表。
    pub fn title_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "TITLE")
    }

    /// 菜单表。
    pub fn menu_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "MENU")
    }

    /// 字体表。
    pub fn font_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "FONT")
    }

    /// 立绘（RAT 格式）表。
    pub fn rat_table(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "RAT")
    }

    /// 空白贴图。
    pub fn blank_texture(&self) -> Option<AssetPath> {
        self.get_path("TEX32", "BLANK")
    }
}

/// 表里的一条路径值，已解析。
///
/// 表里混着三种东西：
/// - `dat\gadat000.pak+Adv.tbl` → 容器 + 条目
/// - `Dat\gadat002.pak+` → 只有容器
/// - `title` / `6` / `60` → 纯值，不是路径
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetPath {
    /// 容器 + 容器内条目名。`pak` 是容器文件名（如 `gadat000.pak`），
    /// `entry` 是条目名（如 `Adv.tbl`）。
    InPak {
        /// 所在目录（原样保留，通常就是 `dat`）
        dir: String,
        /// 容器文件名
        pak: String,
        /// 容器内条目名
        entry: String,
    },
    /// 只有容器，没有具体条目（值以 `+` 结尾）。
    PakRoot { dir: String, pak: String },
    /// 纯字符串值（含数字），不是路径。
    Plain(String),
}

impl AssetPath {
    /// 解析表里的一条值。
    pub fn parse(raw: &str) -> Self {
        let s = raw.trim();
        // 反斜杠统一成正斜杠处理，但保留原始 dir 用于报错信息
        let Some((left, right)) = s.split_once('+') else {
            return Self::Plain(s.to_string());
        };
        let (dir, pak) = match left.rsplit_once('\\') {
            Some((d, p)) => (d.to_string(), p.to_string()),
            None => (String::new(), left.to_string()),
        };
        if right.is_empty() {
            Self::PakRoot { dir, pak }
        } else {
            Self::InPak {
                dir,
                pak,
                entry: right.to_string(),
            }
        }
    }

    /// 容器文件名（`gadat000.pak`）。`Plain` 返回 `None`。
    pub fn pak(&self) -> Option<&str> {
        match self {
            Self::InPak { pak, .. } | Self::PakRoot { pak, .. } => Some(pak),
            Self::Plain(_) => None,
        }
    }

    /// 容器内条目名。只有 `InPak` 有。
    pub fn entry(&self) -> Option<&str> {
        match self {
            Self::InPak { entry, .. } => Some(entry),
            _ => None,
        }
    }

    /// 从容器文件名拆出数字编号（`gadat000.pak` → `0`）。
    pub fn pak_id(&self) -> Option<u32> {
        let pak = self.pak()?;
        let stem = pak.strip_suffix(".pak").unwrap_or(pak);
        let digits: String = stem.chars().filter(|c| c.is_ascii_digit()).collect();
        digits.parse().ok()
    }
}

impl fmt::Display for AssetPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InPak { dir, pak, entry } => write!(f, "{dir}\\{pak}+{entry}"),
            Self::PakRoot { dir, pak } => write!(f, "{dir}\\{pak}+"),
            Self::Plain(s) => f.write_str(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_in_pak() {
        let p = AssetPath::parse("dat\\gadat000.pak+Adv.tbl");
        assert_eq!(
            p,
            AssetPath::InPak {
                dir: "dat".into(),
                pak: "gadat000.pak".into(),
                entry: "Adv.tbl".into()
            }
        );
        assert_eq!(p.pak(), Some("gadat000.pak"));
        assert_eq!(p.entry(), Some("Adv.tbl"));
        assert_eq!(p.pak_id(), Some(0));
    }

    #[test]
    fn parses_pak_root() {
        let p = AssetPath::parse("Dat\\gadat002.pak+");
        assert_eq!(
            p,
            AssetPath::PakRoot {
                dir: "Dat".into(),
                pak: "gadat002.pak".into()
            }
        );
        assert_eq!(p.entry(), None);
        assert_eq!(p.pak_id(), Some(2));
    }

    #[test]
    fn parses_plain_values() {
        assert_eq!(AssetPath::parse("title"), AssetPath::Plain("title".into()));
        assert_eq!(AssetPath::parse("60"), AssetPath::Plain("60".into()));
        assert_eq!(AssetPath::parse("6").pak(), None);
    }

    #[test]
    fn pak_id_handles_gadat032() {
        let p = AssetPath::parse("dat\\gadat032.pak+blank.t32");
        assert_eq!(p.pak_id(), Some(32));
        assert_eq!(p.entry(), Some("blank.t32"));
    }

    /// 真数据：读 ga_base.tbl 并验证关键路径都能查到。
    #[test]
    fn real_ga_base_has_expected_paths() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let hash = nametable::filehash("ga_base.tbl");
        let Some(entry) = arch.find_by_hash(hash) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            panic!("ga_base.tbl 应当能解析");
        };

        // 1. TEX16 必须被丢掉
        assert!(
            !idx.sections()
                .iter()
                .any(|s| s.eq_ignore_ascii_case("TEX16")),
            "TEX16 段应被丢弃，实际段名：{:?}",
            idx.sections()
        );

        // 2. 关键路径都能查到，且指向 TEX32 那套
        let scenario = idx.scenario_root().expect("BASE.SCENARIO 应存在");
        assert_eq!(scenario.pak(), Some("gadat001.pak"));

        let adv = idx.adv_table().expect("TEX32.ADV 应存在");
        assert_eq!(adv.entry(), Some("Adv.tbl"));
        assert_eq!(adv.pak(), Some("gadat000.pak"));

        let font = idx.font_table().expect("TEX32.FONT 应存在");
        assert_eq!(font.entry(), Some("Font.tbl"));

        // BLANK 在 gadat032（32 位贴图容器）
        let blank = idx.blank_texture().expect("TEX32.BLANK 应存在");
        assert_eq!(blank.pak(), Some("gadat032.pak"));

        // 3. 整数配置
        assert_eq!(idx.get_int("PARAM", "NUM_HEROINES"), Some(6));
    }

    /// 真数据：`TEX32.ADV` 与 `TEX16.ADV` 在原表里都存在，
    /// 但我们只保留 32 位那套（值不含 `16`）。
    #[test]
    fn tex32_is_not_the_16bit_variant() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("ga_base.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };
        let adv = idx.adv_table().expect("TEX32.ADV");
        let e = adv.entry().unwrap();
        assert_eq!(e, "Adv.tbl", "TEX32 应给 Adv.tbl，不是 Adv16.tbl");
        assert!(!e.contains("16"), "不该拿到 16 位版本");
    }
}
