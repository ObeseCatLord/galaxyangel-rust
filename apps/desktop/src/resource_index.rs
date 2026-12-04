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
    /// 段名 → 编号 → 原始值（**ordinal 条目**，即那些只有编号、没有名字的记录）
    ///
    /// # 为什么要单独存一份
    ///
    /// IIDX 里有两类记录：
    /// * **具名**：`name_off != 0`，有字符串名字 —— 进 [`Self::entries`]
    /// * **ordinal**：`name_off == 0`，只有递增编号 —— 以前在解析时被**直接跳过**
    ///
    /// 跳过它们曾经是对的（那时没用到），但 `Album.tbl` 的鉴赏页正是靠它工作的
    /// （`docs/85` §7）：
    ///
    /// ```text
    /// ALBUM:ENTRY = "999"          ← 具名键，值是编号
    /// ALBUM 段 id=999 → "SELECT"   ← ★ ordinal 条目，值是【段名】
    /// SELECT:BASE = "pxscr02.rat"  ← 最终资源
    /// ```
    ///
    /// 把 ordinal 丢掉，这条链在第二环就断了。
    ///
    /// # 为什么不用 `HashMap<u32, String>` 的 Vec
    ///
    /// 编号是稀疏的（`ALBUM` 段是 180..185、194、999），用 map 查比按位置偏移省心。
    ordinals: HashMap<String, HashMap<u32, String>>,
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
        let mut ordinals: HashMap<String, HashMap<u32, String>> = HashMap::new();
        for sec in tbl.sections() {
            // TEX16 = 16 位低色深版本，整段丢弃（见上）
            if sec.eq_ignore_ascii_case("TEX16") {
                continue;
            }
            let mut m = HashMap::new();
            let mut ord = HashMap::new();
            for e in tbl.entries_in(sec) {
                // value 是 &[u8]，原版全是 ASCII/Latin-1 字符串
                let value = latin1_to_string(e.value);
                match e.name {
                    // 具名条目：进 name → value
                    Some(name) => {
                        m.insert(name.to_string(), value);
                    }
                    // ordinal 条目（只有编号）：进 id → value。
                    //
                    // 以前这里 `continue` 丢掉。`Album.tbl` 的鉴赏页要用它们
                    // （`ALBUM` 段 `id=999 → "SELECT"`，见 `docs/85` §7）。
                    None => {
                        ord.insert(e.id, value);
                    }
                }
            }
            entries.insert(sec.to_string(), m);
            if !ord.is_empty() {
                ordinals.insert(sec.to_string(), ord);
            }
        }

        Ok(Self {
            entries,
            ordinals,
            tex_bits: 32,
        })
    }

    /// 按**编号**取一个 ordinal 条目的值（原始字符串）。
    ///
    /// # 它解决什么问题
    ///
    /// `Album.tbl` 的鉴赏页是**两级间址**（`docs/85` §7.1）：
    ///
    /// ```text
    /// 1. ALBUM:ENTRY     → "999"       ← 具名键的值是【编号】
    /// 2. get_by_id(..., 999) → "SELECT" ← ★ 本函数，值是【段名】
    /// 3. SELECT:BASE     → "pxscr02.rat"
    /// ```
    ///
    /// 第 2 步以前做不到 —— ordinal 条目解析时就被跳过了。
    ///
    /// 段名大小写不敏感（与原版 `_strnicmp` 一致），编号必须精确匹配。
    pub fn get_by_id(&self, section: &str, id: u32) -> Option<&str> {
        let sec = self.ordinals.get(section).or_else(|| {
            self.ordinals
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(section))
                .map(|(_, v)| v)
        })?;
        sec.get(&id).map(|s| s.as_str())
    }

    /// 某一段里全部 ordinal 编号（升序）。诊断与测试用。
    pub fn ids(&self, section: &str) -> Vec<u32> {
        let Some(sec) = self.ordinals.get(section).or_else(|| {
            self.ordinals
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(section))
                .map(|(_, v)| v)
        }) else {
            return Vec::new();
        };
        let mut v: Vec<u32> = sec.keys().copied().collect();
        v.sort_unstable();
        v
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

    /// 原版启动画面：`BASE/ENTRY` → director 类型号（`docs/83`）。
    ///
    /// # 原版怎么用它
    ///
    /// `sub_40454C` 附近的启动序列（`docs/83` §2.6）：
    ///
    /// ```asm
    /// 004054BA  mov dword [esi], 8        ; 兜底 type=8
    /// 004054CC  mov edx, [0x4D3634]       ; "BASE"
    /// 004054D3  call [0x4D3314]           ; OpenSection("BASE")
    /// 004054DD  mov edx, [0x4D3654]       ; "ENTRY"
    /// 004054F3  call [0x4D32F0]           ; GetStrFromKey("ENTRY")
    /// 004054FE  call 0x41B240             ; 字符串 → 类型号
    /// 0040550A  mov [esi], eax            ; 直接当 type 用
    /// 0040550E  mov dword [esi], 8        ; 查不到 → 兜底 8
    /// 00405517  call 0x405C70             ; 创建 director
    /// ```
    ///
    /// ⇒ **`ENTRY` 的字符串经 [`entry_type_of`] 转成一个数，那个数直接就是
    /// director 的 type**，中间没有任何别的映射。
    ///
    /// # 本函数做什么、不做什么
    ///
    /// 只**读**并返回类型号 —— 它**不改变任何行为**（方案 C，`docs/83` §6）。
    /// 当前启动路径仍由命令行参数决定（`main.rs` 的 `Action::Default` 进标题），
    /// 与读到的值**恰好一致**（实测数据里 `ENTRY="title"` → 8 → 标题画面）。
    ///
    /// 之所以先做成「只观察」，是因为当前行为已经正确，改成「由它决定初始画面」
    /// 只会多一条可能失败的启动路径（见 `docs/83` §6 方案 A 的取舍）。
    ///
    /// 返回 `None` = 表里没有 `BASE/ENTRY` 键，或值不在 [`entry_type_of`] 表里。
    /// 调用方**不该**因此报错 —— 原版此时也是静默退回 type 8。
    pub fn entry_type(&self) -> Option<u8> {
        let raw = self.get("BASE", "ENTRY")?;
        entry_type_of(raw)
    }

    /// `BASE/ENTRY` 的原始字符串（不解释成类型号）。
    ///
    /// 与 [`entry_type`](Self::entry_type) 分开是因为：日志里想同时显示
    /// 「读了什么」和「解释成什么」，把两者压在同一个返回值里会让调用方
    /// 无法区分「键不存在」与「键存在但值不认识」。
    pub fn entry_raw(&self) -> Option<&str> {
        self.get("BASE", "ENTRY")
    }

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

/// `BASE/ENTRY` 字符串 → director 类型号（`docs/83` §2）。
///
/// # 数据来源
///
/// 原版 `sub_41B240` 是一张**线性查找表**（VA `0x4D43DC`，19 项 + 哨兵），
/// 每项 8 字节 = `{名字指针 u32, 值 u32}`。
///
/// ⚠ **`esi` 的初值是 `0x4D43DC`，而它指向「值」字段，不是项首**
/// （`docs/83` §2.2 记录了这段踩坑）。反汇编语义：
///
/// ```asm
/// 0041B259  mov esi, 0x4D43DC     ; 指向第一项的【值】
/// 0041B25E  mov eax, [esi - 4]    ; 名字 = esi-4（回退 4 字节）
/// 0041B26C  add esi, 8            ; 下一项
/// 0041B27B  mov eax, [edi*8 + 0x4D43DC]   ; 返回值 = esi
/// ```
///
/// 所以「基址」`0x4D43DC` **不是结构体开头** —— 按「基址=项首」去解读会把
/// 整张表读错位一格，得出「表里没有 `adv`」这种与三方证据都矛盾的结论。
///
/// # 为什么硬编码这张表
///
/// 它**不是游戏数据**，是引擎常量（编译进 `.exe` 的 `static` 数组）。
/// 数据侧只有 `ENTRY` 那个**字符串**是可配的；字符串→数字的映射属于代码。
/// 从 `.exe` 里读这张表需要随包分发游戏主程序，那是不该有的依赖。
///
/// # 与 `apps/desktop/src/adv_text.rs` 旧注释的交叉验证
///
/// 那里早就写着「`adv=1 map=5 slg=2 movie=9 new=11`」（`docs/29`）。
/// 本轮实测四者**全部吻合**，构成第三方独立验证。
///
/// # 匹配规则
///
/// 原版用 `strcmp`（`0x4D33A0`）—— **大小写敏感**。这里照做，
/// 不做 `eq_ignore_ascii_case`：数据里就是小写，放宽匹配会掩盖数据错误。
pub fn entry_type_of(name: &str) -> Option<u8> {
    // 顺序与原版表一致（`adv` 是第 0 项）。查找是线性的，与 `sub_41B240` 同构，
    // 这样「表里第几项」可以直接对照反汇编。
    const TABLE: [(&str, u8); 19] = [
        ("adv", 1),
        ("slg", 2),
        ("slg_result", 3),
        ("dialog", 4),
        ("map", 5),
        ("eyecatch", 6),
        ("chaptertitle", 7),
        ("title", 8),
        ("movie", 9),
        ("param", 10),
        ("new", 11),
        ("load", 12),
        ("save", 13),
        ("config", 14),
        ("appendix", 15),
        ("menu", 16),
        ("gameover", 17),
        ("ending", 18),
        ("test", 19),
    ];
    TABLE
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, v)| v)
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

    // ══════════════════════════════════════════════════════════════════
    // `BASE/ENTRY` → director 类型（`docs/83`）
    //
    // 这张表是从 `GA_chs.exe` 的 `sub_41B240`（表 @ `0x4D43DC`）逐条 dump 出来的，
    // 是引擎常量而不是游戏数据。下面这几条测试钉的是：
    //   * 表内容与反汇编一致（防止有人「顺手改一下」）
    //   * 匹配是**大小写敏感**的（原版用 strcmp）
    //   * 真实数据里 `ENTRY` 确实是 `title` 且解析成 8
    // ══════════════════════════════════════════════════════════════════

    /// 19 项表逐条核对（值来自反汇编，不是抄文档）。
    #[test]
    fn entry_type_table_matches_disassembly() {
        // 顺序即原版表顺序，索引也要对得上反汇编。
        let expect = [
            ("adv", 1u8),
            ("slg", 2),
            ("slg_result", 3),
            ("dialog", 4),
            ("map", 5),
            ("eyecatch", 6),
            ("chaptertitle", 7),
            ("title", 8),
            ("movie", 9),
            ("param", 10),
            ("new", 11),
            ("load", 12),
            ("save", 13),
            ("config", 14),
            ("appendix", 15),
            ("menu", 16),
            ("gameover", 17),
            ("ending", 18),
            ("test", 19),
        ];
        for (name, ty) in expect {
            assert_eq!(super::entry_type_of(name), Some(ty), "{name} 应为 {ty}");
        }
        // 19 项都在；编号 1..=19 连续无缺口。
        let mut seen: Vec<u8> = expect.iter().map(|&(_, v)| v).collect();
        seen.sort_unstable();
        assert_eq!(seen, (1..=19).collect::<Vec<u8>>(), "编号应为 1..=19 连续");
    }

    /// **`adv` 必须在表里且等于 1**。
    ///
    /// 这条单独写是因为它是本轮调研中**最容易搞错**的一格：
    /// 如果按「基址 = 项首」去读 `0x4D43DC` 那张表，会整张错位一格，
    /// 得出「表里没有 `adv`」——而那与 `docs/29`、`adv_text.rs` 的注释、
    /// 以及 `ENTRY="title"` 的实测三方都矛盾（`docs/83` §2.2）。
    #[test]
    fn adv_is_one_not_missing() {
        assert_eq!(super::entry_type_of("adv"), Some(1));
    }

    /// `title` = 8，且这正是「启动兜底 type」的值。
    ///
    /// 原版 `0x4054BA` 先写死 `type=8`，`0x40550A` 再用 `ENTRY` 解析结果覆盖，
    /// `0x40550E` 解析失败时又写回 8。`ENTRY="title"` ⇒ 正常值与兜底值相同，
    /// 所以「读表失败」和「读到 title」在原版里**表现一致**。
    #[test]
    fn title_is_eight_and_equals_fallback() {
        assert_eq!(super::entry_type_of("title"), Some(8));
    }

    /// 匹配**大小写敏感**（原版 `strcmp`）。
    #[test]
    fn entry_type_is_case_sensitive() {
        assert_eq!(super::entry_type_of("Title"), None);
        assert_eq!(super::entry_type_of("TITLE"), None);
        assert_eq!(super::entry_type_of("ADV"), None);
        // 未知值也必须是 None，而不是被猜成某个默认号。
        assert_eq!(super::entry_type_of(""), None);
        assert_eq!(super::entry_type_of("chaptertitle "), None, "尾空格不容错");
    }

    /// **真数据**：`ga_base.tbl` 的 `BASE/ENTRY` 是 `title`，解析成 8。
    ///
    /// 没有资源目录时跳过（与既有 `real_data` 测试同一策略）。
    #[test]
    fn real_data_entry_is_title_and_resolves_to_eight() {
        let Ok(assets) = crate::assets_source::Assets::open_default() else {
            return;
        };
        let Ok(bytes) = assets.read_hash(nametable::filehash("ga_base.tbl")) else {
            return;
        };
        let Ok(idx) = ResourceIndex::parse(&bytes) else {
            return;
        };

        assert_eq!(idx.entry_raw(), Some("title"), "实测 BASE/ENTRY 应为 title");
        assert_eq!(idx.entry_type(), Some(8), "title 应解析成 8");
    }

    /// 缺 `ENTRY` 键时 `entry_raw`/`entry_type` 都返回 `None`，**不 panic**。
    ///
    /// 调用方（`main.rs` 的启动日志）依赖「读不到 = None」这条契约
    /// 来做到「绝不因为诊断日志而中断启动」。
    #[test]
    fn missing_entry_is_none_not_panic() {
        // 构造一张只有别的段/键的最小 IIDX：复用真实表的字节太脆，
        // 直接测一个空 entries 的实例更直接。
        let idx = ResourceIndex {
            entries: Default::default(),
            ordinals: Default::default(),
            tex_bits: 32,
        };
        assert_eq!(idx.entry_raw(), None);
        assert_eq!(idx.entry_type(), None);
    }
}
