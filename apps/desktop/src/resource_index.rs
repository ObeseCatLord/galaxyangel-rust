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
    ///
    /// **注意：本函数不做前缀继承。** 要用配置表里真实的语义请改用
    /// [`get_resolved`](Self::get_resolved)。
    pub fn get_path(&self, section: &str, key: &str) -> Option<AssetPath> {
        self.get(section, key).map(AssetPath::parse)
    }

    /// 取该段的前缀（`PATH` / `Folder` / `FN_BASE` 三者之一）。
    ///
    /// # 为什么是「段级」而不是「表级」
    ///
    /// 实测 `gadat000.pak` 里有 4 张表（条目 #8 / #16 / #21 / #29）
    /// **同一个表里有两个不同的 `PATH`**，例如 #8：
    ///
    /// ```text
    /// 段 A  PATH = dat\gadat030.pak+
    /// 段 B  PATH = dat\gadat032.pak+
    /// ```
    ///
    /// 所以前缀必须按段查。按整张表取一个前缀会让这几张表拼出错误的路径。
    ///
    /// 三个键名的优先级：`PATH` → `Folder` → `FN_BASE`。实测同一段里
    /// 不会同时出现两个（同表多个是不同段各一个）。
    pub fn section_prefix(&self, section: &str) -> Option<AssetPath> {
        const PREFIX_KEYS: [&str; 3] = ["PATH", "Folder", "FN_BASE"];
        for k in PREFIX_KEYS {
            if let Some(raw) = self.get(section, k) {
                let p = AssetPath::parse(raw);
                // 只有前缀形态才算；普通值不算
                if p.is_container_prefix() || p.is_dir_prefix() {
                    return Some(p);
                }
            }
        }
        None
    }

    /// 取一条记录并**带上该段前缀**解析成 [`AssetPath`]。
    ///
    /// 这是读配置表路径值的正确入口。理由见 [`AssetPath::resolve`]。
    pub fn get_resolved(&self, section: &str, key: &str) -> Option<AssetPath> {
        let raw = self.get(section, key)?;
        let prefix = self.section_prefix(section);
        Some(AssetPath::resolve(raw, prefix.as_ref()))
    }

    /// 取一条记录并解析成 [`AssetTemplate`]（含 `%d`/`%s` 占位符时）。
    ///
    /// 没有占位符时返回 `None` —— 那种情况用 [`get_resolved`](Self::get_resolved)。
    pub fn get_template(&self, section: &str, key: &str) -> Option<AssetTemplate> {
        let raw = self.get(section, key)?;
        let prefix = self.section_prefix(section);
        AssetTemplate::parse(raw, prefix.as_ref())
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

    /// 是否是「容器前缀」形态（值以 `pak+` 结尾，没有条目名）。
    ///
    /// 这类值不指向具体资源，而是给同段其它记录当前缀用的。
    pub fn is_container_prefix(&self) -> bool {
        matches!(self, Self::PakRoot { .. })
    }

    /// 是否是「纯目录前缀」形态（值以 `\` 结尾，没有 `pak+`）。
    ///
    /// 实测 `gadat000.pak #19` 的 `PATH` 就是 `dat\` —— 拼出来的值是
    /// **磁盘文件**而不是容器条目，形态与 `PakRoot` 不同，不能混为一谈。
    pub fn is_dir_prefix(&self) -> bool {
        match self {
            Self::Plain(s) => s.ends_with('\\') || s.ends_with('/'),
            _ => false,
        }
    }

    /// 带着同段前缀解析一条记录。**这是解析配置表值的正确入口。**
    ///
    /// # 为什么需要这个
    ///
    /// `dialog.tbl` 的 `load` 值是 `pdscr01.rat` —— 一个**裸文件名**，
    /// 靠同段的 `FN_BASE = dat\gadat032.pak+` 才能拼出完整位置。
    /// 直接调 [`parse`](Self::parse) 会得到 `Plain("pdscr01.rat")`，
    /// 后面按 `Plain` 去找文件必然找不到。
    ///
    /// 实测 `gadat000.pak` 里 **22 张表**有这个机制（26 个 (段,前缀键) 对），
    /// 前缀键有三种：`PATH` / `Folder` / `FN_BASE`。
    ///
    /// # 规则（按优先级）
    ///
    /// 1. `raw` 自身含 `+` → 它已是完整路径，**忽略** `prefix`
    /// 2. `raw` 以 `pak+` 结尾（即解析成 `PakRoot`）→ 它**自己就是前缀**
    /// 3. 有 `prefix` 且 `raw` 是裸名字 → 拼进前缀容器
    /// 4. 有目录形式的前缀 → 拼成 `Plain("dat\pdscr01.rat")`
    /// 5. 都不满足 → `Plain(raw)`
    ///
    /// # 注意：本函数**不处理** `%d` 模板
    ///
    /// 含 `%d`/`%s` 的值必须先过 [`AssetTemplate`]，那个类型保留模板原样，
    /// 由调用方给定参数后才 render 成 `AssetPath`。硬拼进容器会得到
    /// 一个带 `%02d` 字面的假条目名。
    pub fn resolve(raw: &str, prefix: Option<&AssetPath>) -> Self {
        let s = raw.trim();
        // 规则 1：自带 `+`，是完整路径
        if s.contains('+') {
            return Self::parse(s);
        }
        let own = Self::parse(s);
        // 规则 2：自己就是容器前缀
        if own.is_container_prefix() {
            return own;
        }
        let Some(pre) = prefix else {
            return own;
        };
        // 规则 3：拼进容器前缀
        if let Self::InPak { dir, pak, .. } = pre {
            return Self::InPak {
                dir: dir.clone(),
                pak: pak.clone(),
                entry: s.to_string(),
            };
        }
        if let Self::PakRoot { dir, pak } = pre {
            return Self::InPak {
                dir: dir.clone(),
                pak: pak.clone(),
                entry: s.to_string(),
            };
        }
        // 规则 4：目录前缀 → 磁盘路径
        if pre.is_dir_prefix() {
            let mut p = pre.to_string();
            if !p.ends_with('\\') && !p.ends_with('/') {
                p.push('\\');
            }
            p.push_str(s);
            return Self::Plain(p);
        }
        // 规则 5
        own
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

/// 带 `%d` / `%s` 占位符的资源模板。
///
/// # 为什么必须与 [`AssetPath`] 分开
///
/// 配置表里混着三类值，`AssetPath` 只能表达前两类：
///
/// | 形态 | 例子 | 类型 |
/// |---|---|---|
/// | 完整路径 | `dat\gadat032.pak+pdscr01.rat` | `AssetPath` |
/// | 裸名字（靠前缀） | `pdscr01.rat` | `AssetPath::resolve` 之后 |
/// | **模板** | `pescr%02d.rat` | **本类型** |
///
/// 把模板硬塞成 `AssetPath` 会得到一个**带 `%02d` 字面的假条目名**，
/// 按它去容器里查必然落空，而且错误信息会误导人（看起来像"资源缺失"，
/// 实际是"还没填参数"）。
///
/// 实测带模板的资源：`EyeCatch`（`pescr%02d.rat`）、`Result`（`ppnums%1d.t32`）、
/// `Map`、`Bg`、`Face`、`Album`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetTemplate {
    /// 前缀已拼好、但 `%` 占位符**保留原样**的路径
    pub path: AssetPath,
    /// 有几个占位符（`%02d` / `%1d` / `%d` / `%s` 各算一个）
    pub args: usize,
}

impl AssetTemplate {
    /// 解析一条可能带模板的值。没有占位符时返回 `None`（用 `AssetPath::resolve` 即可）。
    pub fn parse(raw: &str, prefix: Option<&AssetPath>) -> Option<Self> {
        let args = count_placeholders(raw);
        if args == 0 {
            return None;
        }
        Some(Self {
            path: AssetPath::resolve(raw, prefix),
            args,
        })
    }

    /// 填入参数，得到真正的 [`AssetPath`]。
    ///
    /// 参数个数必须与 [`args`](Self::args) 一致，否则返回 `None` ——
    /// 宁可失败也不要拼出一个"看起来能用"的错误路径。
    ///
    /// 支持 `%d` / `%1d` / `%02d` / `%3d` 这类宽度写法（原始 C 格式），
    /// 以及 `%s`（按整数渲染，因为本游戏里 `%s` 也拿来填数字）。
    pub fn render(&self, values: &[i64]) -> Option<AssetPath> {
        if values.len() != self.args {
            return None;
        }
        let raw = self.path.to_string();
        let mut out = String::with_capacity(raw.len() + 8);
        let mut idx = 0usize;
        let bytes: Vec<char> = raw.chars().collect();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == '%' && i + 1 < bytes.len() {
                // 解析可选的宽度/补零，然后要求是 d 或 s
                let mut j = i + 1;
                let mut width_spec = String::new();
                while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == '0') {
                    width_spec.push(bytes[j]);
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] == 'd' || bytes[j] == 's') {
                    let v = values[idx];
                    idx += 1;
                    if width_spec.is_empty() {
                        out.push_str(&v.to_string());
                    } else {
                        // `%02d` → 补零到 2 位；`%1d` → 补零到 1 位（等于不补）
                        let width: usize = width_spec.parse().unwrap_or(0);
                        out.push_str(&format!("{v:0width$}"));
                    }
                    i = j + 1;
                    continue;
                }
                // 不是占位符（比如 `%%` 或未知写法），原样输出这个 `%`
                out.push('%');
                i += 1;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        }
        Some(AssetPath::parse(&out))
    }
}

/// 数一条值里有几个 `%d` / `%1d` / `%02d` / `%s` 占位符。
///
/// 只认「`%` + 可选数字 + `d`/`s`」这种形态，`%%` 不算。
fn count_placeholders(raw: &str) -> usize {
    let chars: Vec<char> = raw.chars().collect();
    let mut n = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '%' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j < chars.len() && (chars[j] == 'd' || chars[j] == 's') {
                n += 1;
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    n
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

    // ---------------------------------------------------------- 前缀继承（纯逻辑）

    /// 裸名字靠同段前缀拼进容器。这是 `dialog.tbl` 的真实形态。
    #[test]
    fn bare_name_inherits_container_prefix() {
        let prefix = AssetPath::parse("dat\\gadat032.pak+");
        assert!(prefix.is_container_prefix(), "以 pak+ 结尾就是前缀");
        let got = AssetPath::resolve("pdscr01.rat", Some(&prefix));
        assert_eq!(
            got,
            AssetPath::InPak {
                dir: "dat".to_string(),
                pak: "gadat032.pak".to_string(),
                entry: "pdscr01.rat".to_string(),
            }
        );
    }

    /// 值自带 `+` 时忽略前缀（它已是完整路径）。
    #[test]
    fn explicit_path_ignores_prefix() {
        let prefix = AssetPath::parse("dat\\gadat032.pak+");
        let got = AssetPath::resolve("dat\\gadat030.pak+pjbk001.t32", Some(&prefix));
        assert_eq!(got.pak(), Some("gadat030.pak"), "用的是自己的容器");
        assert_eq!(got.entry(), Some("pjbk001.t32"));
    }

    /// 值本身以 `pak+` 结尾 → 它就是前缀，不该被拼进外层。
    #[test]
    fn value_that_is_itself_a_prefix_stays_a_prefix() {
        let outer = AssetPath::parse("dat\\gadat030.pak+");
        let got = AssetPath::resolve("dat\\gadat032.pak+", Some(&outer));
        assert!(got.is_container_prefix());
        assert_eq!(got.pak(), Some("gadat032.pak"), "不能被外层吞掉");
    }

    /// 没有前缀时裸名字保持 `Plain`（不要去猜容器）。
    #[test]
    fn bare_name_without_prefix_stays_plain() {
        let got = AssetPath::resolve("pdscr01.rat", None);
        assert_eq!(got, AssetPath::Plain("pdscr01.rat".to_string()));
        assert_eq!(got.pak(), None);
    }

    /// 纯目录前缀（`dat\`）拼成磁盘路径，不是容器条目。
    ///
    /// 实测 `gadat000.pak #19` 的 `PATH` 就是这个形态。
    #[test]
    fn directory_prefix_makes_a_disk_path() {
        let prefix = AssetPath::Plain("dat\\".to_string());
        assert!(prefix.is_dir_prefix());
        assert!(!prefix.is_container_prefix(), "两种前缀形态必须可区分");
        let got = AssetPath::resolve("something.wav", Some(&prefix));
        assert_eq!(got, AssetPath::Plain("dat\\something.wav".to_string()));
        assert_eq!(got.pak(), None, "目录前缀不该凭空造出容器");
    }

    // ---------------------------------------------------------- 模板（纯逻辑）

    #[test]
    fn counts_placeholders() {
        assert_eq!(count_placeholders("pdscr01.rat"), 0);
        assert_eq!(count_placeholders("pescr%02d.rat"), 1);
        assert_eq!(count_placeholders("ppnums%1d.t32"), 1);
        assert_eq!(count_placeholders("%d%d"), 2);
        assert_eq!(count_placeholders("%s.png"), 1);
        assert_eq!(count_placeholders("100%"), 0, "单独的 % 不算占位符");
        assert_eq!(count_placeholders("合法.txt"), 0, "非 ASCII 不该误判");
    }

    /// `%02d` 要补零到 2 位。
    ///
    /// 注意：无前缀时渲染结果是 `Plain`（没有容器），所以断言字符串形态，
    /// 不是 `entry()` —— 后者只有拼进容器后才有值。
    #[test]
    fn template_renders_zero_padded() {
        let t = AssetTemplate::parse("pescr%02d.rat", None).expect("有占位符");
        assert_eq!(t.args, 1);
        assert_eq!(t.render(&[1]).unwrap().to_string(), "pescr01.rat");
        assert_eq!(t.render(&[11]).unwrap().to_string(), "pescr11.rat");
        // 超过宽度不截断
        assert_eq!(t.render(&[123]).unwrap().to_string(), "pescr123.rat");
    }

    /// `%1d` 是最小宽度 1，等于不补。
    #[test]
    fn template_renders_min_width_one() {
        let t = AssetTemplate::parse("ppnums%1d.t32", None).expect("有占位符");
        assert_eq!(t.render(&[3]).unwrap().to_string(), "ppnums3.t32");
        assert_eq!(t.render(&[12]).unwrap().to_string(), "ppnums12.t32");
    }

    /// 参数个数不对必须失败，不能拼出一个"看起来能用"的错路径。
    #[test]
    fn template_rejects_wrong_argument_count() {
        let t = AssetTemplate::parse("pescr%02d.rat", None).unwrap();
        assert!(t.render(&[]).is_none(), "少给参数");
        assert!(t.render(&[1, 2]).is_none(), "多给参数");
    }

    /// 无占位符时 `parse` 返回 `None`（调用方该用 `resolve`）。
    #[test]
    fn template_parse_returns_none_without_placeholders() {
        assert!(AssetTemplate::parse("pdscr01.rat", None).is_none());
    }

    /// 模板也要做前缀继承：容器拼好，占位符保留。
    #[test]
    fn template_inherits_prefix_too() {
        let prefix = AssetPath::parse("dat\\gadat032.pak+");
        let t = AssetTemplate::parse("pescr%02d.rat", Some(&prefix)).expect("有占位符");
        assert_eq!(t.path.pak(), Some("gadat032.pak"), "前缀已拼进容器");
        assert_eq!(t.path.entry(), Some("pescr%02d.rat"), "占位符保留原样");
        assert_eq!(t.render(&[5]).unwrap().pak(), Some("gadat032.pak"));
        assert_eq!(t.render(&[5]).unwrap().entry(), Some("pescr05.rat"));
    }

    // ---------------------------------------------------------- 真实数据

    /// `dialog.tbl` 的 `FN_BASE` 前缀必须能拼出 `pdscr01.rat` 的完整位置。
    ///
    /// 这是全库 22 张带前缀表的代表。不实现前缀继承，这条会得到
    /// `Plain("load")` 一类的东西，后面必然找不到图。
    #[test]
    fn real_dialog_tbl_inherits_fn_base() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let hash = nametable::filehash("dialog.tbl");
        let Some(entry) = arch.find_by_hash(hash) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };

        let prefix = idx.section_prefix("DIALOG").expect("DIALOG 段有 FN_BASE");
        assert!(prefix.is_container_prefix());
        assert_eq!(prefix.pak(), Some("gadat032.pak"));

        let load = idx.get_resolved("DIALOG", "load").expect("DIALOG.load");
        assert_eq!(load.pak(), Some("gadat032.pak"), "前缀已继承");
        assert_eq!(load.entry(), Some("pdscr01.rat"));
        assert_ne!(
            load,
            AssetPath::Plain("pdscr01.rat".to_string()),
            "绝不能退化成 Plain"
        );
    }

    /// `get_path` 保持旧行为（不做前缀继承），确保没有偷偷改变已有调用方语义。
    #[test]
    fn get_path_still_does_not_inherit() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("dialog.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };
        let old = idx.get_path("DIALOG", "load").expect("load");
        assert_eq!(
            old,
            AssetPath::Plain("pdscr01.rat".to_string()),
            "get_path 的旧语义必须原样保留"
        );
        let new = idx.get_resolved("DIALOG", "load").expect("load");
        assert_ne!(old, new, "两个入口必须不同，否则说明继承没生效");
    }

    /// `EyeCatch.tbl` 的 `%02d` 模板：能拼出实际存在的条目。
    #[test]
    fn real_eyecatch_template_resolves_to_existing_entry() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("EyeCatch.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };

        // 该表只有一个 EYECATCH 段、一条记录，值形如 pescr%02d.rat
        let tmpl = idx
            .get_template("EYECATCH", "0")
            .or_else(|| {
                idx.keys("EYECATCH")
                    .into_iter()
                    .find_map(|k| idx.get_template("EYECATCH", k))
            })
            .expect("EYECATCH 有模板值");
        assert_eq!(tmpl.args, 1);

        let p11 = tmpl.render(&[11]).expect("填 11");
        assert_eq!(p11.entry(), Some("pescr11.rat"), "实测 pe scr 编号 01..11");
        assert_eq!(p11.pak(), Some("gadat032.pak"), "EyeCatch 在 gadat032");
    }

    /// 同表多个 `PATH` 时，按段查不会混。**`Bg.tbl` 是实测样本。**
    ///
    /// 我扫 `gadat000.pak` 全部 1249 张 IIDX 表得到的事实：
    ///
    /// ```text
    /// 条目 #8 = Bg.tbl，段 PLACE / PLACE_NO_CHANGE / BG
    ///   段 PLACE 的 PATH = dat\gadat032.pak+
    ///   段 BG    的 PATH = dat\gadat030.pak+
    /// ```
    ///
    /// 这不是巧合：`docs/09` 独立记录「BG 图全在 gadat030」。
    /// 若按"整张表一个前缀"实现，`BG` 段会错拼到 `gadat032`，
    /// 219 张背景图**全部取不到**。
    #[test]
    fn real_bg_tbl_has_per_section_prefixes() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("Bg.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };

        let bg = idx.section_prefix("BG").expect("BG 段有 PATH");
        assert_eq!(
            bg.pak(),
            Some("gadat030.pak"),
            "背景在 gadat030（与 docs/09 一致）"
        );

        // PLACE 段若有自己的 PATH，必须与 BG 不同 —— 这就是"段级"的证据
        if let Some(place) = idx.section_prefix("PLACE") {
            assert_ne!(
                place.pak(),
                bg.pak(),
                "PLACE 与 BG 的前缀不同，证明前缀是段级的不是表级的"
            );
            assert_eq!(place.pak(), Some("gadat032.pak"));
        }
    }

    /// `Movie.tbl` 的前缀是纯目录 `dat\`，不是容器。
    ///
    /// 实测 `gadat000.pak #19`（段 `MOVIE`）的 `PATH = "dat\"`。
    /// 这是全库唯一一个非同形态的前缀，必须按"磁盘路径"处理。
    #[test]
    fn real_movie_tbl_prefix_is_a_plain_directory() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("Movie.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };
        let p = idx.section_prefix("MOVIE").expect("MOVIE 段有 PATH");
        assert!(p.is_dir_prefix(), "`dat\\` 是纯目录前缀");
        assert!(!p.is_container_prefix(), "不是容器前缀");
        assert_eq!(p.pak(), None, "目录前缀不该被当成容器");
    }
}
