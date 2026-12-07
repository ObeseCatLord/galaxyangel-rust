//! `Album.tbl` 的解析：6 个分类页 + 每页的 CG/Movie 条目 + 41 首 BGM。
//!
//! # 数据形状（`docs/85` §7 / `docs/97` §4.1，实测 `gadat000.pak #16`）
//!
//! ```text
//! [ALBUM]   ENTRY=999  NUM_BGM=pxnum2%01d.t32  NUM_CGL=pxnum0%01d.t32
//!           NUM_CGS=pxnum1%01d.t32  PATH=Dat\gadat032.pak+
//!           #180="MILLEFEUILLE"  #181="RANPHA"  #182="MINT"
//!           #183="FORTE"         #184="VANILLA"  #185="OTHER"
//!           #194="SELECT2"       #999="SELECT"
//! [SELECT]  BASE=pxscr02.rat          [SELECT2] BASE=pxscr09.rat
//! [MILLEFEUILLE] PARTS=MIL%03d  BASE=pxscr03.rat      （其余 5 个同理）
//! [BASE]    #0=pxscr00.rat  #1=pxscr01.rat  BASE=2
//! [MIL000]  #0=500  #1=501  THUMB=pxt2_01.tbm
//! [MIL015]  MOVIE=6          THUMB=pxtm06.tbm          ← Movie 条目（无 CG 图）
//! [BGM]     ENTRY=0  PARTS=BGM%03d  PATH=Dat\gadat010.pak+
//! [BGM000]  BGM=BGM_S07.wav  THUMB=pxmn01.t32
//! [POINTS]  THUMB={058,074}{058,210}...  ← 缩略图 6 格坐标
//! ```
//!
//! # 三处必须按「数据」读、不能硬编码的地方
//!
//! 1. **分类名**来自 `ALBUM` 段的 ordinal `180..=185`。写死 6 个字符串看起来一样，
//!    但那样「按钮 180 → 哪个分类」就变成代码里的表，与原版的
//!    `impl_GetStrFromIdx(GetIntFromKey("ENTRY"))` 两级间址脱节。
//! 2. **分类页 `.rat`** 来自该分类段的 `BASE`，**条目前缀**来自 `PARTS`
//!    （`MIL%03d`）—— 用 `PARTS` 拼段名，比 `format!("MIL{:03}", i)` 更诚实：
//!    前缀改了数据也跟着改。
//! 3. **CG 原图**不在 `Album.tbl` 里：条目只有编号（`500`），
//!    编号由 `Bg.tbl` 的 `BG` 段映射到贴图（`pjc2_01a.tbm`）。
//!    所以 [`AlbumTable::load`] 会顺带读 `Bg.tbl`；读不到时
//!    `cg_assets` 全为 `None`，**不 panic**（只有缩略图也能翻页）。
//!
//! # 流式与只读
//!
//! 全部经 [`crate::assets_source::Assets`]（`AssetSource` 链）按名字读，
//! 不落盘、不解包。`Album.tbl` 解压后实测 16710 字节、`Bg.tbl` 17525 字节，
//! 都是表而不是像素数据，整块读入是合理量级（贴图/音频才必须流式）。

use fmt_save::Gas1;
use fmt_tbl::Iidx;

use crate::assets_source::Assets;

/// 表里的容器名（`Album.tbl` 在 `gadat000.pak` 里，`docs/85` §3.1）。
const ALBUM_TABLE: &str = "Album.tbl";

/// CG 原图编号 → 贴图的映射表（`Bg.tbl` 的 `BG` 段，`gadat000.pak #8`）。
const BG_TABLE: &str = "Bg.tbl";

/// 每页的缩略图格数（`pxtbtn0..5` / 按钮 `186..=191`，`docs/97` §4.2）。
pub(crate) const SLOTS_PER_PAGE: usize = 6;

/// 分类页的按钮基数：`button_id - CATEGORY_BUTTON_BASE` = 分类下标。
pub(crate) const CATEGORY_BUTTON_BASE: i32 = 180;

/// 缩略图按钮基数：`button_id - THUMB_BUTTON_BASE` = 格内下标（`0xBA`）。
pub(crate) const THUMB_BUTTON_BASE: i32 = 186;

/// 一个分类（角色）的全部鉴赏条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlbumCategory {
    /// 段名（`MILLEFEUILLE`），也是 `ALBUM` 段 ordinal `180..185` 的值。
    pub segment: String,
    /// 条目段名前缀（`PARTS`，例如 `MIL%03d`）。
    pub parts: String,
    /// 分类页 `.rat`（`BASE`，例如 `pxscr03.rat`）。
    pub page_rat: String,
    /// 本页条目，按段名编号升序（`MIL000` → `MIL017`）。
    pub entries: Vec<AlbumEntry>,
}

impl AlbumCategory {
    /// 总页数（向上取整；0 条目时是 0 页）。
    ///
    /// 原版 `[+0xc]` 的算法是 `(count + 6 - 1) / 6`（`0x4086BC` 的
    /// `lea eax,[ecx+esi-1]; idiv ecx`，`ecx` = 每页 6 格）。
    pub(crate) fn page_count(&self) -> usize {
        self.entries.len().div_ceil(SLOTS_PER_PAGE)
    }

    /// 最后一页的下标；0 条目时是 0（只有一页「空的」，翻页在原地打转）。
    pub(crate) fn max_page(&self) -> usize {
        self.page_count().saturating_sub(1)
    }

    /// 某一页的 6 个槽位（不足 6 个的尾部是 `None`）。
    pub(crate) fn page_slots(&self, page: usize) -> [Option<&AlbumEntry>; SLOTS_PER_PAGE] {
        let mut out: [Option<&AlbumEntry>; SLOTS_PER_PAGE] = Default::default();
        let start = page.saturating_mul(SLOTS_PER_PAGE);
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.entries.get(start + i);
        }
        out
    }

    /// 第 `index` 个条目（整页编号，不是页内偏移）。越界 `None`。
    pub(crate) fn entry(&self, index: usize) -> Option<&AlbumEntry> {
        self.entries.get(index)
    }

    /// 本分类已解锁的条目数（原版 `sub_4083B0` 的 `v21[4]` / `sub_407D10` `CG` 计数）。
    #[allow(dead_code, reason = "待 title/state.rs 接线")]
    pub(crate) fn unlocked_count(&self, gas1: &Gas1) -> usize {
        self.entries.iter().filter(|e| e.is_unlocked(gas1)).count()
    }
}

/// 一个鉴赏条目：一张 CG 或一段 Movie。
///
/// # 为什么 `cg_ids` 是 `Vec`
///
/// 一个条目可以有多张原图：实测 `VAN011` 有 `#0=632 #1=633 #2=634`
/// （同一张 CG 的三个差分），`MIL000` 有 `#0=500 #1=501`。
/// 只留第一张会静默丢图，所以整组都留着，由上层决定放大后翻哪一张。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlbumEntry {
    /// 条目段名（`MIL000`），也是数据里的条目编号来源。
    pub section: String,
    /// 缩略图贴图（`THUMB`），例如 `pxt2_01.tbm`。
    pub thumb: String,
    /// 原图编号（ordinal 条目的值，升序），例如 `[500, 501]`。
    pub cg_ids: Vec<u32>,
    /// 与 [`Self::cg_ids`] 同序的原图贴图名；`Bg.tbl` 里查不到时是 `None`。
    pub cg_assets: Vec<Option<String>>,
    /// Movie 编号（`MOVIE` 键，`movie.tbl` 的 ordinal 编号）。
    pub movie_id: Option<u32>,
}

impl AlbumEntry {
    /// 是不是 Movie 条目（`MOVIE` 键存在）。
    ///
    /// 原版走 `0x00407E4C..0x00407E6B` 的分支：Movie 条目既不加载 CG 也不进
    /// 放大看图，而是 `RequestSceneChange(9, 2, 0x10000 | movie_id)`
    /// （`docs/97` §4.2 的按钮 `186..191` 一行）。
    #[cfg(test)]
    pub(crate) fn is_movie(&self) -> bool {
        self.movie_id.is_some()
    }

    /// 第 `index` 张原图的贴图名（查不到 / 越界 → `None`）。
    pub(crate) fn cg_asset(&self, index: usize) -> Option<&str> {
        self.cg_assets
            .get(index)
            .and_then(|a| a.as_deref())
            .filter(|a| !a.is_empty())
    }

    /// 放大看图时该显示哪张图：第一张查得到的原图，退化到缩略图。
    ///
    /// 退化的理由：`Bg.tbl` 缺失（容器不全 / mod 覆盖）时仍要能看**某张**图，
    /// 而不是一片空白。原版不会遇到这种情况，但我们的资源层允许 mod 少表。
    pub(crate) fn zoom_asset(&self) -> &str {
        for i in 0..self.cg_ids.len() {
            if let Some(a) = self.cg_asset(i) {
                return a;
            }
        }
        &self.thumb
    }

    /// 该条目是否已解锁（原版 `sub_4083B0` `0x004083B0` 的双位图判定）。
    ///
    /// * CG 位图：对 `cg_ids` 中每个 `id`，检查 `(id - 500)` 落在 `Gas1`
    ///   `+0x50..=+0x8F`（`unknown_50` + `unknown_70`，共 16 个 u32 = 512 位）的对应位；
    /// * Movie 位图：对 `movie_id`，检查 `(movie_id - 1)` 落在 `Gas1`
    ///   `+0x40..=+0x4F`（`unknown_40` + `unknown_44`，共 4 个 u32 = 128 位）的对应位。
    #[allow(dead_code, reason = "待 title/state.rs 接线")]
    pub(crate) fn is_unlocked(&self, gas1: &Gas1) -> bool {
        let cg_unlocked = self.cg_ids.iter().any(|&id| is_cg_unlocked(id, gas1));
        let movie_unlocked = self
            .movie_id
            .is_some_and(|id| is_movie_unlocked(id, gas1));
        cg_unlocked || movie_unlocked
    }
}

/// 判定单张 CG（`id >= 500`）在 `Gas1` 位图中是否已解锁。
///
/// 依据 `GA_chs_window.c` `sub_4083B0`：`div(id - 500, 32)`，
/// `quot >= 0x10u` 放行，否则测 `*(_DWORD *)(gas1 + 4 * quot + 80)` 的 `1 << rem` 位。
pub(crate) fn is_cg_unlocked(cg_id: u32, gas1: &Gas1) -> bool {
    let Some(bit_idx) = cg_id.checked_sub(500) else {
        return true;
    };
    let dword_idx = (bit_idx / 32) as usize;
    let bit = bit_idx % 32;
    if dword_idx >= 16 {
        true
    } else if dword_idx < 8 {
        (gas1.settings.unknown_50[dword_idx] & (1 << bit)) != 0
    } else {
        (gas1.settings.unknown_70[dword_idx - 8] & (1 << bit)) != 0
    }
}

/// 判定单个 Movie（`movie_id >= 1`）在 `Gas1` 位图中是否已解锁。
///
/// 依据 `GA_chs_window.c` `sub_4083B0`：`div(movie_id - 1, 32)`，
/// `quot >= 4u` 放行，否则测 `*(_DWORD *)(gas1 + 4 * quot + 64)` 的 `1 << rem` 位。
pub(crate) fn is_movie_unlocked(movie_id: u32, gas1: &Gas1) -> bool {
    let Some(bit_idx) = movie_id.checked_sub(1) else {
        return false;
    };
    let dword_idx = (bit_idx / 32) as usize;
    let bit = bit_idx % 32;
    if dword_idx >= 4 {
        true
    } else if dword_idx == 0 {
        (gas1.settings.unknown_40 & (1 << bit)) != 0
    } else {
        (gas1.settings.unknown_44[dword_idx - 1] & (1 << bit)) != 0
    }
}

/// 一首 BGM。（`BGM000..BGM040`，`docs/97` §4.1）
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlbumBgmTrack {
    /// 曲目下标 `0..=40`（= 段名里的三位数）。
    pub index: usize,
    /// 段名（`BGM000`）。原版用 `BGM:PARTS = "BGM%03d"` 拼它。
    pub section: String,
    /// wav 文件名（`BGM_S07.wav`，在 `BGM:PATH` 的容器 `gadat010.pak` 里）。
    pub wav: String,
    /// 曲名贴图（`pxmn01.t32`）。**原版把曲名画在这张贴图里**，
    /// `Album.tbl` 里没有文字曲名（有的是 `ad…` 之外的音频表也没有曲名）。
    pub thumb: String,
    /// 显示名。数据里唯一的「名字」就是段名，所以这里就是 `BGM000`。
    ///
    /// # 为什么不编一个「像曲名」的字符串
    ///
    /// 编出来的名字会让日志看起来「有曲名」，而玩家看到的曲名来自
    /// [`Self::thumb`] 那张贴图 —— 两者一旦不一致，排查「为什么列表里
    /// 第三首名字不对」会先怀疑代码，实际上该去看数据。所以这里只暴露
    /// **数据里真实存在的标识**，把「显示」明确交给贴图。
    pub label: String,
}

/// `POINTS` 段解析出来的界面坐标（`docs/97` §4.2 的底部栏 / 6 格缩略图）。
///
/// 值形如 `{058,074}{058,210}`：一个键可以有**多个**点（重复贴图）。
/// 本模块只解析成坐标表，不判断「哪个点该画哪个对象」——
/// 那要看 `.rat` 自己的 `pt`，不在这一层的职责里。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AlbumPoints {
    entries: std::collections::BTreeMap<String, Vec<(i32, i32)>>,
}

impl AlbumPoints {
    /// 某个键的坐标表（没有该键时返回空切片）。
    #[cfg(test)]
    pub(crate) fn get(&self, key: &str) -> &[(i32, i32)] {
        self.entries.get(key).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// 6 格缩略图的坐标（`THUMB`）。上层要把缩略图叠在 `pxtbtn0..5` 位置上时用它。
    #[cfg(test)]
    pub(crate) fn thumb_slots(&self) -> &[(i32, i32)] {
        self.get("THUMB")
    }

    /// 全部键（诊断用）。
    #[cfg(test)]
    pub(crate) fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(|s| s.as_str())
    }
}

/// `Album.tbl` 解析失败的原因。
///
/// **不 panic**：容器缺失、表坏了、段缺键，全部从这里出去 ——
/// 上层的「鉴赏按钮点不动」应该是一行可读的错误，而不是进程崩掉。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AlbumTableError {
    /// `IIDX` 结构本身解析失败。
    Iidx(String),
    /// 段不存在。
    ///
    /// 当前解析器对「段缺失」一律报 [`Self::MissingKey`]（`Iidx::get_*` 的
    /// 返回值分不出这两种情况）。保留它是因为「整段都没有」与「这一条没有」
    /// 对玩家的含义不同（前者是数据装错，后者是数据缺项）——
    /// 等 `fmt-tbl` 能给出区分时直接用，不必再加变体。
    #[allow(
        dead_code,
        reason = "为「整段缺失」预留的诊断变体（当前解析器只能报 MissingKey）"
    )]
    MissingSection(String),
    /// 段里没有这个键 / 这个 ordinal 编号。
    MissingKey {
        /// 段名
        section: String,
        /// 键名（或 `#编号`）
        key: String,
    },
    /// 该是数字的值不是数字。
    BadInt {
        /// 段名
        section: String,
        /// 键名
        key: String,
        /// 原始值
        value: String,
    },
    /// 段存在但一个条目都没有 —— 这样的鉴赏界面没有意义。
    Empty(String),
}

impl std::fmt::Display for AlbumTableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Iidx(m) => write!(f, "{ALBUM_TABLE} 解析失败：{m}"),
            Self::MissingSection(s) => write!(f, "{ALBUM_TABLE} 缺少段 [{s}]"),
            Self::MissingKey { section, key } => {
                write!(f, "{ALBUM_TABLE} 的 [{section}] 缺少键 {key}")
            }
            Self::BadInt {
                section,
                key,
                value,
            } => write!(f, "{ALBUM_TABLE} 的 [{section}]:{key} 不是数字：{value:?}"),
            Self::Empty(what) => write!(f, "{ALBUM_TABLE} 的 {what} 一个条目都没有"),
        }
    }
}

impl std::error::Error for AlbumTableError {}

/// 解析后的 `Album.tbl`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlbumTable {
    /// `BASE` 段的底栏底图（`#0`，实测 `pxscr00.rat`）。
    pub base_rat: String,
    /// `BASE` 段的遮罩层（`#1`，实测 `pxscr01.rat`）。
    pub mask_rat: String,
    /// 选人页（`SELECT:BASE`，`pxscr02.rat`）。
    pub select_rat: String,
    /// 二级页（`SELECT2:BASE`，`pxscr09.rat`）。
    pub select2_rat: String,
    /// `ALBUM:ENTRY` 三级间址得到的段名（实测 `"SELECT"`）。
    pub entry_segment: String,
    /// 6 个分类，顺序 = `ALBUM` 段 ordinal `180..=185`（= 按钮 `180..=185`）。
    pub categories: Vec<AlbumCategory>,
    /// 41 首 BGM（`BGM000..BGM040`，按编号升序）。
    pub tracks: Vec<AlbumBgmTrack>,
    /// 界面坐标（`POINTS` 段）。
    pub points: AlbumPoints,
    /// `ALBUM:PATH`（贴图容器前缀，`Dat\gadat032.pak+`）。
    pub album_root: String,
    /// `BGM:PATH`（音频容器前缀，`Dat\gadat010.pak+`）。
    pub bgm_root: String,
}

impl AlbumTable {
    /// 从容器读取并解析（只读、经 [`Assets`]）。
    ///
    /// `Bg.tbl` 是「原图编号 → 贴图名」的映射，缺它不影响分类/条目/翻页，
    /// 只让放大看图退化成缩略图 —— 所以它的失败**不算**整表失败，
    /// 只在 `cg_assets` 里留 `None`。
    pub(crate) fn load(assets: &Assets) -> Result<Self, AlbumTableError> {
        let album = assets
            .read_path(ALBUM_TABLE)
            .map_err(AlbumTableError::Iidx)?;
        // `Bg.tbl` 可选：读不到就用空表（见上）。
        let bg = assets.read_path(BG_TABLE).ok();
        Self::parse(&album, bg.as_deref())
    }

    /// 从原始字节解析。
    ///
    /// `bg_tbl` 为 `None` 时 CG 原图名全部解析不出来（`cg_assets` 是 `None`）。
    pub(crate) fn parse(album_tbl: &[u8], bg_tbl: Option<&[u8]>) -> Result<Self, AlbumTableError> {
        let tbl = Iidx::parse(album_tbl).map_err(|e| AlbumTableError::Iidx(e.to_string()))?;
        Self::parse_iidx(&tbl, bg_tbl)
    }

    /// 解析已打开的 `Iidx`（`load` / `parse` 共用的实现）。
    fn parse_iidx(tbl: &Iidx<'_>, bg_tbl: Option<&[u8]>) -> Result<Self, AlbumTableError> {
        // ---- ALBUM:ENTRY 的两级间址（`docs/85` §7.1）----------------------
        //
        //   ALBUM:ENTRY = "999"      ← 编号
        //   ALBUM #999   = "SELECT"  ← 段名（ordinal 条目，不是 named）
        //   SELECT:BASE  = pxscr02.rat
        //
        // 第二级必须走 `get_by_id`：`get("ALBUM", "SELECT")` 会去找
        // **名为 SELECT 的键**，而那条记录根本没有名字。
        let entry_id = int_key(tbl, "ALBUM", "ENTRY")?;
        let entry_id = u32::try_from(entry_id).map_err(|_| AlbumTableError::BadInt {
            section: "ALBUM".into(),
            key: "ENTRY".into(),
            value: entry_id.to_string(),
        })?;
        let entry_segment = tbl
            .get_by_id_str("ALBUM", entry_id)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AlbumTableError::MissingKey {
                section: "ALBUM".into(),
                key: format!("#{entry_id}"),
            })?;

        // ---- 底栏两层（BASE 段 #0 / #1）----------------------------------
        let base_rat = ordinal_str(tbl, "BASE", 0)?;
        let mask_rat = ordinal_str(tbl, "BASE", 1)?;
        let select_rat = str_key(tbl, &entry_segment, "BASE")?;

        // SELECT2 是 `ALBUM` 段 ordinal 194 的值（按钮 194 的落点）。
        let select2_segment = tbl
            .get_by_id_str("ALBUM", 194)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AlbumTableError::MissingKey {
                section: "ALBUM".into(),
                key: "#194".into(),
            })?;
        let select2_rat = str_key(tbl, &select2_segment, "BASE")?;

        // ---- 6 个分类：ALBUM 段 ordinal 180..=185 -------------------------
        let bg = match bg_tbl {
            Some(bytes) => Some(
                Iidx::parse(bytes)
                    .map_err(|e| AlbumTableError::Iidx(format!("{BG_TABLE}: {e}")))?,
            ),
            None => None,
        };
        let mut categories = Vec::with_capacity(SLOTS_PER_PAGE);
        for id in 0..SLOTS_PER_PAGE as u32 {
            let button = CATEGORY_BUTTON_BASE as u32 + id;
            let segment = tbl
                .get_by_id_str("ALBUM", button)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| AlbumTableError::MissingKey {
                    section: "ALBUM".into(),
                    key: format!("#{button}"),
                })?
                .to_string();
            let parts = str_key(tbl, &segment, "PARTS")?;
            let page_rat = str_key(tbl, &segment, "BASE")?;
            let entries = collect_entries(tbl, &segment, &parts, bg.as_ref())?;
            if entries.is_empty() {
                return Err(AlbumTableError::Empty(format!("[{segment}]")));
            }
            categories.push(AlbumCategory {
                segment,
                parts,
                page_rat,
                entries,
            });
        }

        // ---- 41 首 BGM（BGM000..BGM040）----------------------------------
        let tracks = collect_tracks(tbl)?;
        if tracks.is_empty() {
            return Err(AlbumTableError::Empty("[BGM]".into()));
        }

        let points = parse_points(tbl);
        let album_root = tbl.get_str("ALBUM", "PATH").unwrap_or_default();
        let bgm_root = tbl.get_str("BGM", "PATH").unwrap_or_default();

        Ok(Self {
            base_rat,
            mask_rat,
            select_rat,
            select2_rat,
            entry_segment,
            categories,
            tracks,
            points,
            album_root,
            bgm_root,
        })
    }

    /// 测试构造器：直接给定分类与曲目，不经容器。
    ///
    /// # 为什么需要它
    ///
    /// 无数据环境（CI、新克隆的机器）里必须还能测状态机与 BGM 索引回绕 ——
    /// 那些逻辑与 `Album.tbl` 的字节无关。这比「没有数据就 skip 全组测试」
    /// 强：至少状态机永远有断言。
    #[cfg(test)]
    pub(crate) fn from_parts(categories: Vec<AlbumCategory>, tracks: Vec<AlbumBgmTrack>) -> Self {
        Self {
            base_rat: "pxscr00.rat".to_string(),
            mask_rat: "pxscr01.rat".to_string(),
            select_rat: "pxscr02.rat".to_string(),
            select2_rat: "pxscr09.rat".to_string(),
            entry_segment: "SELECT".to_string(),
            categories,
            tracks,
            points: AlbumPoints::default(),
            album_root: "Dat\\gadat032.pak+".to_string(),
            bgm_root: "Dat\\gadat010.pak+".to_string(),
        }
    }

    /// 第 `index` 个分类（= 按钮 `180 + index`）。越界 `None`。
    pub(crate) fn category(&self, index: usize) -> Option<&AlbumCategory> {
        self.categories.get(index)
    }

    /// 第 `index` 首曲目。越界 `None`。
    pub(crate) fn track(&self, index: usize) -> Option<&AlbumBgmTrack> {
        self.tracks.get(index)
    }

    /// 曲目数（实测 41）。
    pub(crate) fn track_count(&self) -> usize {
        self.tracks.len()
    }

    /// 分类数（实测 6）。
    pub(crate) fn category_count(&self) -> usize {
        self.categories.len()
    }

    /// 全部分类的条目总数（实测 122：18+18+19+18+18+31）。
    pub(crate) fn entry_count(&self) -> usize {
        self.categories.iter().map(|c| c.entries.len()).sum()
    }
}

// ---------------------------------------------------------------------------
// 取值小工具（把「缺键 = 错误」这条规则收在一处）
// ---------------------------------------------------------------------------

/// 按名字取字符串键，缺失即错误。
///
/// # 为什么返回 `String` 而不是 `&str`
///
/// `fmt_tbl::Iidx::get_str` 的签名是 `Option<String>`（值在解压后的池里，
/// 由它自己决定生命周期）。本模块只需要「读一次、拷贝一次」，
/// 强行改成借用在调用点会多出一堆生命周期参数，换不到任何东西。
fn str_key(tbl: &Iidx<'_>, section: &str, key: &str) -> Result<String, AlbumTableError> {
    tbl.get_str(section, key)
        .ok_or_else(|| AlbumTableError::MissingKey {
            section: section.to_string(),
            key: key.to_string(),
        })
}

/// 按名字取整数键，缺失或非数字即错误。
fn int_key(tbl: &Iidx<'_>, section: &str, key: &str) -> Result<i64, AlbumTableError> {
    let raw = str_key(tbl, section, key)?;
    raw.trim()
        .parse::<i64>()
        .map_err(|_| AlbumTableError::BadInt {
            section: section.to_string(),
            key: key.to_string(),
            value: raw.to_string(),
        })
}

/// 按 ordinal 编号取字符串值，缺失即错误。
fn ordinal_str(tbl: &Iidx<'_>, section: &str, id: u32) -> Result<String, AlbumTableError> {
    tbl.get_by_id_str(section, id)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AlbumTableError::MissingKey {
            section: section.to_string(),
            key: format!("#{id}"),
        })
}

/// 一个分类段的全部条目。
///
/// 段名 = `PARTS` 模板按三位编号展开（`MIL%03d` → `MIL000`）。
/// 用「扫全表 + 前缀+三位数字匹配」而不是 `for i in 0..N { format!() }`：
/// 前者对稀疏编号（实测有的分类不连续）也成立，后者会在第一个空洞停下。
fn collect_entries(
    tbl: &Iidx<'_>,
    category: &str,
    parts: &str,
    bg: Option<&Iidx<'_>>,
) -> Result<Vec<AlbumEntry>, AlbumTableError> {
    let stem = parts_prefix_stem(parts);
    if stem.is_empty() {
        return Err(AlbumTableError::MissingKey {
            section: category.to_string(),
            key: "PARTS".to_string(),
        });
    }
    // (编号, 段名)
    let mut sections: Vec<(u32, String)> = tbl
        .sections()
        .into_iter()
        .filter_map(|name| {
            let digits = name.strip_prefix(stem)?;
            if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some((digits.parse::<u32>().ok()?, name.to_string()))
        })
        .collect();
    sections.sort_by_key(|(n, _)| *n);

    let mut out = Vec::with_capacity(sections.len());
    for (_, section) in sections {
        // 原图编号：该段的全部 ordinal 值，按编号升序。
        let mut cg_ids: Vec<u32> = tbl
            .ids_in(&section)
            .into_iter()
            .filter_map(|id| {
                tbl.get_by_id(&section, id)
                    .and_then(|v| std::str::from_utf8(v).ok())
                    .and_then(|s| s.trim().parse::<u32>().ok())
            })
            .collect();
        cg_ids.sort_unstable();

        let cg_assets: Vec<Option<String>> =
            cg_ids.iter().map(|id| resolve_bg_asset(bg, *id)).collect();

        let movie_id = tbl
            .get_str(&section, "MOVIE")
            .and_then(|s| s.trim().parse::<u32>().ok());
        // 缩略图缺失是致命问题（那一格什么都画不出来），所以要求存在；
        // Movie 条目也有 THUMB（`pxtm06.tbm`），实测 122/122 条都有。
        let thumb = str_key(tbl, &section, "THUMB")?;
        out.push(AlbumEntry {
            section,
            thumb,
            cg_ids,
            cg_assets,
            movie_id,
        });
    }
    Ok(out)
}

/// `PARTS = "MIL%03d"` → `"MIL"`。
///
/// 只切在第一个 `%` 上：模板的后缀由原版用 `wsprintf` 展开，本模块只需要
/// 「段名以什么开头」这一半信息。没有 `%` 时按整串当前缀（数据坏了也不 panic，
/// 只是匹配不到任何段，最终由 [`AlbumTableError::Empty`] 报出来）。
fn parts_prefix_stem(parts: &str) -> &str {
    parts.split_once('%').map(|(stem, _)| stem).unwrap_or(parts)
}

/// `Bg.tbl` 的 `BG` 段：编号 → 贴图名。
fn resolve_bg_asset(bg: Option<&Iidx<'_>>, id: u32) -> Option<String> {
    let tbl = bg?;
    // 实测 `Bg.tbl` 的 `BG` 段是 **named** 条目，名字是三位数字
    // （`000` / `500` / `530`…）。先按名字查，名字形式不成立时按 ordinal 兜底 ——
    // 这样 16 位版（`Bg16.tbl`）或改过的数据也能用。
    if let Some(v) = tbl.get_str("BG", &format!("{id:03}")) {
        if !v.is_empty() {
            return Some(v);
        }
    }
    tbl.get_by_id_str("BG", id).filter(|s| !s.is_empty())
}

/// 41 首 BGM。
fn collect_tracks(tbl: &Iidx<'_>) -> Result<Vec<AlbumBgmTrack>, AlbumTableError> {
    let parts = tbl.get_str("BGM", "PARTS").unwrap_or_default();
    let stem = {
        let s = parts_prefix_stem(&parts);
        if s.is_empty() {
            "BGM"
        } else {
            s
        }
    };
    let mut sections: Vec<(u32, String)> = tbl
        .sections()
        .into_iter()
        .filter_map(|name| {
            let digits = name.strip_prefix(stem)?;
            if digits.len() != 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some((digits.parse::<u32>().ok()?, name.to_string()))
        })
        .collect();
    sections.sort_by_key(|(n, _)| *n);

    let mut out = Vec::with_capacity(sections.len());
    for (index, section) in sections {
        let wav = str_key(tbl, &section, "BGM")?;
        let thumb = str_key(tbl, &section, "THUMB")?;
        out.push(AlbumBgmTrack {
            index: index as usize,
            // 显示名 = 数据里的曲目标识（段名），见字段文档。
            label: section.clone(),
            section,
            wav,
            thumb,
        });
    }
    Ok(out)
}

/// `POINTS` 段的坐标表。
///
/// 值形如 `{058,074}{058,210}`。解析失败的点**跳过**而不是整表失败：
/// 坐标只是「画在哪」的提示，缺了它界面仍然能用 `.rat` 自带的 `pt`。
fn parse_points(tbl: &Iidx<'_>) -> AlbumPoints {
    let mut entries = std::collections::BTreeMap::new();
    for entry in tbl.entries_in("POINTS") {
        if let Some(name) = entry.name {
            let points = parse_point_list(entry.value_latin1().as_str());
            if !points.is_empty() {
                entries.insert(name.to_string(), points);
            }
        }
    }
    AlbumPoints { entries }
}

/// `{058,074}{058,210}` → `[(58, 74), (58, 210)]`。
fn parse_point_list(raw: &str) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for group in raw.split('}') {
        let Some(body) = group.trim().strip_prefix('{') else {
            continue;
        };
        let Some((x, y)) = body.split_once(',') else {
            continue;
        };
        let (Ok(x), Ok(y)) = (x.trim().parse::<i32>(), y.trim().parse::<i32>()) else {
            continue;
        };
        out.push((x, y));
    }
    out
}
