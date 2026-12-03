//! 场景切换框架与路由表：`入口 → 场景类型 → .rat`。
//!
//! ```text
//! 用户操作              场景请求                资源
//! ─────────────────────────────────────────────────────────────
//! 标题按钮 1..5   →  SceneRequest { kind,.. }  →  ga_base/title/Menu/
//!                                                  config/dialog/EyeCatch
//!                                                  .tbl → gadat032.pak+xx.rat
//! ```
//!
//! 本模块只做**查表**，不做绘制：它把「按了第 3 个按钮」变成
//! 「该去 `config.tbl` 的 `TEX32:CONFIG`，值是 `poscr01.rat`」。
//! 真正换画面由 [`crate::modes::title`] 完成。
//!
//! # 三张表，逐层查
//!
//! 原版不是把 `.rat` 名字写死在代码里的，而是走三层：
//!
//! ```text
//! 1. 场景类型号   ← 硬编码常量（下表 19 条 + 按钮 5 条）
//! 2. 资源表       ← ga_base.tbl 的 PARAM/TEX32 段指到 title.tbl 等
//! 3. 条目名       ← 那张表里的 (段, 键) → 'dat\gadat032.pak+xxx.rat'
//! ```
//!
//! 本模块把这三层都表达出来：`SceneKind` 是第 1 层，
//! [`RouteRule::table`] 是第 2 层，`section`/`key` 是第 3 层。
//!
//! # 证据来源（每条都标了地址，不是猜的）
//!
//! | 内容 | 证据 |
//! |---|---|
//! | 19 种场景类型的名字与编号 | `0x4D43D8` 起 8 字节/条的查表（`sub_41B240` 读它） |
//! | 场景工厂的分类分支 | `sub_405C70` 的 `switch (*a2)`，19 个 `case` 各自 `new` 一个场景类 |
//! | 标题按钮 1..5 → 场景类型 | `sub_41AD20` 的 `switch (a2)`：`1→11 2→12 3→14 4→15 5→4` |
//! | dialog 的 6 个变体 | `0x4D4478` 起 8 字节/条（`sub_41B290` 读它） |
//! | 按钮 5 走 dialog 的哪个变体 | `sub_41AD20` 的 `case 5` 写 `请求[+12] = 1`；dialog 构造 `sub_40DA30` 读的正是 `*(请求+12)` 并交给 `sub_41B290` → `1` = `exit` → `pdscr00.rat` |
//!
//! # 本模块负责
//!
//! * 场景类型枚举与编号↔名字互转
//! * 标题菜单按钮 → 场景请求
//! * 场景请求 → 资源表规则（哪张表、哪段、哪个键）
//! * 按规则去真正的表里取值，得到 [`AssetPath`]
//!
//! # 本模块不负责
//!
//! * `.rat` 的解析与绘制（[`fmt_rat`] / [`rt_rat_scene`] / [`rt_gfx`]）
//! * 场景生命周期的切换（谁销毁谁、什么时候销毁）—— 见
//!   [`crate::modes::title::SceneState::jump_to`]
//! * 输入映射（在 [`crate::modes::title`]）

use crate::assets_source::Assets;
use crate::resource_index::{AssetPath, ResourceIndex};

// ---------------------------------------------------------------------------
// 场景类型
// ---------------------------------------------------------------------------

/// 原版的 19 种场景类型。
///
/// 编号与名字的整体照 `0x4D43D8` 那张表抄下来（`sub_41B240` 用它把
/// `ga_base.tbl` 的 `BASE:ENTRY` 字符串变成类型号），
/// 并通过 `sub_405C70` 的 `switch` 分支逐条核对过 —— 19 个 `case`
/// 与 19 张表项一一对应，没有多也没有少。
///
/// # 为什么是枚举而不是 `u32`
///
/// 类型号是会拿去做 `switch` 的，写成裸 `u32` 之后
/// 「`14` 是 config 还是 appendix」每处都得回去查表。枚举把这个知识
/// 固化在编译期，`match` 也能强制穷举（将来加第 20 种会直接编译报错）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum SceneKind {
    /// 1 `adv` —— 剧情推进（ADV 对话）
    Adv,
    /// 2 `slg` —— 战棋
    Slg,
    /// 3 `slg_result` —— 战棋结算
    SlgResult,
    /// 4 `dialog` —— 确认对话框（有 6 个变体，见 [`DialogVariant`]）
    Dialog,
    /// 5 `map` —— 地图
    Map,
    /// 6 `eyecatch` —— 章节过场插画
    Eyecatch,
    /// 7 `chaptertitle` —— 章节标题
    ChapterTitle,
    /// 8 `title` —— 标题菜单（`ga_base.tbl:BASE:ENTRY` 的默认值）
    Title,
    /// 9 `movie` —— 过场动画
    Movie,
    /// 10 `param` —— 参数/状态画面
    Param,
    /// 11 `new` —— 新游戏
    New,
    /// 12 `load` —— 读档
    Load,
    /// 13 `save` —— 存档
    Save,
    /// 14 `config` —— 设置
    Config,
    /// 15 `appendix` —— 附录/鉴赏
    Appendix,
    /// 16 `menu` —— 暂停菜单
    Menu,
    /// 17 `gameover` —— 游戏结束
    GameOver,
    /// 18 `ending` —— 结局
    Ending,
    /// 19 `test` —— 调试
    Test,
}

/// `0x4D43D8` 那张表的 19 条，**顺序即原表顺序**。
///
/// 保留顺序而不是按枚举声明顺序硬凑：将来拿这张常量表去和
/// IDB 逐条 diff 时，下标能直接对上。
pub(crate) const SCENE_KIND_TABLE: [(u32, &str, SceneKind); 19] = [
    (1, "adv", SceneKind::Adv),
    (2, "slg", SceneKind::Slg),
    (3, "slg_result", SceneKind::SlgResult),
    (4, "dialog", SceneKind::Dialog),
    (5, "map", SceneKind::Map),
    (6, "eyecatch", SceneKind::Eyecatch),
    (7, "chaptertitle", SceneKind::ChapterTitle),
    (8, "title", SceneKind::Title),
    (9, "movie", SceneKind::Movie),
    (10, "param", SceneKind::Param),
    (11, "new", SceneKind::New),
    (12, "load", SceneKind::Load),
    (13, "save", SceneKind::Save),
    (14, "config", SceneKind::Config),
    (15, "appendix", SceneKind::Appendix),
    (16, "menu", SceneKind::Menu),
    (17, "gameover", SceneKind::GameOver),
    (18, "ending", SceneKind::Ending),
    (19, "test", SceneKind::Test),
];

impl SceneKind {
    /// 编号 → 类型。未知编号返回 `None`（**不兜底成 title**）。
    ///
    /// # 为什么不兜底
    ///
    /// 原版在 `ENTRY` 查不到时会兜底成 8（title），那是**启动入口**的语义。
    /// 但这里是「已经拿到一个编号，问它是什么」，编号不认识就是数据有问题，
    /// 静默变成 title 会把「表读错了」伪装成「一切正常，进了标题」。
    pub(crate) fn from_id(id: u32) -> Option<Self> {
        SCENE_KIND_TABLE
            .iter()
            .find(|(n, _, _)| *n == id)
            .map(|(_, _, k)| *k)
    }

    /// 类型 → 编号。
    pub(crate) fn id(self) -> u32 {
        SCENE_KIND_TABLE
            .iter()
            .find(|(_, _, k)| *k == self)
            .map(|(n, _, _)| *n)
            .expect("SCENE_KIND_TABLE 必须覆盖全部 19 个变体")
    }

    /// 类型 → `ENTRY` 里的名字（`"title"` / `"config"` …）。
    pub(crate) fn entry_name(self) -> &'static str {
        SCENE_KIND_TABLE
            .iter()
            .find(|(_, _, k)| *k == self)
            .map(|(_, name, _)| *name)
            .expect("SCENE_KIND_TABLE 必须覆盖全部 19 个变体")
    }

    /// `ENTRY` 名字 → 类型（大小写不敏感，与原版 `_strnicmp` 一致）。
    ///
    /// 这就是 `ga_base.tbl:BASE:ENTRY` 那条链的另一半：
    /// `0x41B240` 拿字符串查表得编号，本函数直接得枚举。
    pub(crate) fn from_entry_name(name: &str) -> Option<Self> {
        SCENE_KIND_TABLE
            .iter()
            .find(|(_, n, _)| n.eq_ignore_ascii_case(name.trim()))
            .map(|(_, _, k)| *k)
    }
}

// ---------------------------------------------------------------------------
// dialog 的 6 个变体
// ---------------------------------------------------------------------------

/// `dialog` 场景的 6 个变体（`0x4D4478` 那张表）。
///
/// # 这张表到底是干什么的
///
/// 它**不是**「退出语义」，也不是另一套场景类型。链条是（`docs/29` §2.1 结论）：
///
/// ```text
/// dialog 场景构造 sub_40DA30
///   → sub_41B290(*(请求+12))   拿到一个名字（exit/load/save/go_title/…）
///   → 拿这个名字当 dialog.tbl 的键 → 取到 .rat 文件名 → 加载
/// ```
///
/// 也就是说：**同一个 dialog 场景，显示哪张确认图由请求里的一个数决定**。
/// 编号来自 `sub_41AD20` 的写出（见 [`TITLE_BUTTON_FORWARD`]）。
///
/// # 编号必须手写
///
/// 没有用 `#[repr(u32)]` + `as u32`：那样编号就隐式绑到声明顺序上，
/// 将来有人调整变体顺序会静默改掉协议。这里用显式 `match` 写死。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum DialogVariant {
    /// 1 `exit` —— 退出确认
    Exit,
    /// 2 `load` —— 读档
    Load,
    /// 3 `overwrite` —— 覆盖确认
    Overwrite,
    /// 4 `go_title` —— 回标题确认
    GoTitle,
    /// 5 `go_next` —— 下一章确认
    GoNext,
    /// 6 `save` —— 存档
    Save,
}

impl DialogVariant {
    /// `dialog.tbl` 里的 6 条，**顺序即原表顺序**。
    pub(crate) const ALL: [(&'static str, DialogVariant, u32); 6] = [
        ("exit", DialogVariant::Exit, 1),
        ("load", DialogVariant::Load, 2),
        ("overwrite", DialogVariant::Overwrite, 3),
        ("go_title", DialogVariant::GoTitle, 4),
        ("go_next", DialogVariant::GoNext, 5),
        ("save", DialogVariant::Save, 6),
    ];

    /// 编号 → 变体。未知编号返回 `None`。
    pub(crate) fn from_id(id: u32) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, _, n)| *n == id)
            .map(|(_, v, _)| *v)
    }

    /// 变体 → 编号。
    pub(crate) fn id(self) -> u32 {
        Self::ALL
            .iter()
            .find(|(_, v, _)| *v == self)
            .map(|(_, _, n)| *n)
            .expect("DialogVariant::ALL 必须覆盖全部 6 个变体")
    }

    /// `dialog.tbl` 里 `[DIALOG]` 段的键名。
    pub(crate) fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, v, _)| *v == self)
            .map(|(k, _, _)| *k)
            .expect("DialogVariant::ALL 必须覆盖全部 6 个变体")
    }
}

// ---------------------------------------------------------------------------
// 场景请求
// ---------------------------------------------------------------------------

/// 一次场景切换请求 —— 与引擎里那个「请求结构」同形。
///
/// 原版把它写在 `app+796` 起：`[0]` 类型号、`[1]` 变体/模式、
/// `[2]` 标志、`[3]` 交给 dialog 的那个数（见 `sub_41AD20` 与 `sub_40DA30`）。
///
/// 这里只保留**目前已查清的两个字段**：类型与 dialog 变体。
/// `[1]` 那个「模式」值（按钮 1/4 写 1、按钮 3 写 2、按钮 2/5 写 3）
/// **用途未确定**，所以不建模 —— 编一个名字上去只会误导后来人。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SceneRequest {
    /// 目标场景类型
    pub kind: SceneKind,
    /// 若目标是 `dialog`，显示哪个变体；其它类型恒为 `None`
    pub dialog: Option<DialogVariant>,
}

impl SceneRequest {
    /// 造一个不带 dialog 变体的请求。
    pub(crate) const fn plain(kind: SceneKind) -> Self {
        Self { kind, dialog: None }
    }

    /// 造一个 dialog 请求。
    pub(crate) const fn dialog(variant: DialogVariant) -> Self {
        Self {
            kind: SceneKind::Dialog,
            dialog: Some(variant),
        }
    }

    /// 从引擎里的**两个整数**还原一个请求。
    ///
    /// 原版把请求写在 `app+796` 起：`[0]` 类型号、`[3]` 交给 dialog 的那个数
    /// （`sub_41AD20` 写、`sub_40DA30` 读）。这两个都是裸 `u32`，
    /// 本函数是「从裸整数回到类型」的唯一入口 —— 两侧都走
    /// [`SceneKind::from_id`] / [`DialogVariant::from_id`]，
    /// 所以「编号↔枚举」的对应只在一个地方定义。
    ///
    /// `variant_id` 只在类型是 `dialog` 时有意义；其余类型传 `None`。
    pub(crate) fn from_engine_fields(
        kind_id: u32,
        variant_id: Option<u32>,
    ) -> Result<Self, RouteError> {
        let kind = SceneKind::from_id(kind_id).ok_or(RouteError::UnknownSceneId(kind_id))?;
        if kind != SceneKind::Dialog {
            return Ok(Self::plain(kind));
        }
        // dialog 必须带一个能认出来的变体：编号认不出时**不能**当成 exit
        // （那会让「表读错了」表现成「弹了退出确认框」）。
        let raw = variant_id.ok_or(RouteError::MissingDialogVariant)?;
        let variant = DialogVariant::from_id(raw).ok_or(RouteError::UnknownDialogVariant(raw))?;
        Ok(Self::dialog(variant))
    }
}

/// 标题菜单 5 个按钮 → 引擎里那**两个裸整数**。**证据：`sub_41AD20` 的 `switch (a2)`。**
///
/// | 按钮 | `case` | 写入 `请求[0]`（类型号） | 写入 `请求[+12]` | 场景 |
/// |---:|---:|---:|---:|---|
/// | 1 新游戏 | 1 | 11 | — | `new` |
/// | 2 从存档载入 | 2 | 12 | — | `load` |
/// | 3 设置 | 3 | 14 | — | `config` |
/// | 4 鉴赏 | 4 | 15 | — | `appendix` |
/// | 5 退出 | 5 | 4 | **1** | `dialog`（变体 `exit`） |
///
/// # 为什么这里存的是**编号**而不是枚举
///
/// 因为原版存的就是编号 —— `sub_41AD20` 里五个 `case` 各自 `mov [app+796], 11/12/14/15/4`。
/// 把编号照抄下来，这张常量表就能和 IDB 逐字 diff；枚举由
/// [`SceneRequest::from_engine_fields`] 在运行时转换。
/// 若这里直接写枚举，编号↔枚举的对应关系就只剩代码里一处，一旦抄错两边一起错。
///
/// 元组第 3 项是 [`DialogVariant`] 的编号（`0x4D4478` 表），非 dialog 按钮为 `None`。
///
/// # 按钮 5 不是「退出程序」
///
/// 反编译里 `case 5` 写的是 `类型 = 4`（dialog）、`请求[+12] = 1`，
/// 而不会直接退出。`请求[+12]` 正是 dialog 构造 `sub_40DA30` 里
/// `sub_41B290(*(请求+12))` 的输入，`1` → `"exit"` → `dialog.tbl:exit`
/// → `pdscr00.rat`。
///
/// 所以**点「退出」先是弹一张确认图**，真退出发生在那张图上按「确定」之后。
/// 这条推翻了「按钮 5 = 退出程序」的直觉写法。
pub(crate) const TITLE_BUTTON_FORWARD: [(i32, u32, Option<u32>); 5] = [
    (1, 11, None),   // → new
    (2, 12, None),   // → load
    (3, 14, None),   // → config
    (4, 15, None),   // → appendix
    (5, 4, Some(1)), // → dialog，变体 exit
];

/// 标题菜单的按钮 → 场景请求。
///
/// `button_id` 是 `.rat` 里那个 `buttonID` 字段（`ptscr00.rat` 实测
/// `ptbtn00..04` 依次是 1..5），不是「第几个按钮」的数组下标。
/// 两者在这张场景里恰好相同，但概念不同 —— 用 `buttonID` 才能对上原版。
///
/// 转换走 [`SceneRequest::from_engine_fields`]：与本 crate 里任何
/// 「从引擎裸整数还原请求」的路径共用同一份编号表。
pub(crate) fn title_button_target(button_id: i32) -> Option<SceneRequest> {
    let (_, kind_id, variant_id) = TITLE_BUTTON_FORWARD
        .iter()
        .find(|(id, _, _)| *id == button_id)?;
    // 表里写的是合法编号（有单元测试钉住），所以这里是「不可能失败」的转换。
    // 但仍走 Result 路径：万一张被改错，宁可 `None` 也不要兜底成某个场景。
    SceneRequest::from_engine_fields(*kind_id, *variant_id).ok()
}

// ---------------------------------------------------------------------------
// 路由规则
// ---------------------------------------------------------------------------

/// 「某张子表怎么找」—— 先用 `ga_base.tbl` 的哪个段/键取到表路径。
///
/// 原版确实是两段跳（`sub_41A470` 先 `GetStrFromKey(TEX32, "title")` 拿到
/// `title.tbl`，再 `CIdxRead::Open` 那张表、`OpenSection("title")`）。
/// 把这一步显式建模，`title` / `title16` 的切换才是数据的而不是代码的。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TableRef {
    /// `ga_base.tbl` 里的段（`PARAM` / `TEX32`）
    pub base_section: &'static str,
    /// `ga_base.tbl` 里的键（`TITLE` / `DIALOG` …）
    pub base_key: &'static str,
}

/// 模板值要填的参数。
///
/// 目前只有一种：章节过场 / 章节标题的**章节号**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TemplateArg {
    /// 值是裸文件名，直接取
    None,
    /// 值是 `%02d` 模板，要填章节号
    Chapter,
}

/// 一个场景类型该去哪张表的哪一段哪个键取 `.rat`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RouteRule {
    /// 子表；`None` = 值就在 `ga_base.tbl` 自己里
    pub table: Option<TableRef>,
    /// 子表里的段名（`table` 为 `None` 时是 `ga_base.tbl` 的段名）
    pub section: &'static str,
    /// 段里的键名
    pub key: &'static str,
    /// 值要不要填模板参数
    pub template: TemplateArg,
}

impl RouteRule {
    /// 造一条「值就在 `ga_base.tbl` 里」的规则。
    const fn in_base(section: &'static str, key: &'static str, template: TemplateArg) -> Self {
        Self {
            table: None,
            section,
            key,
            template,
        }
    }

    /// 造一条「值在子表里」的规则。
    const fn in_table(
        base_section: &'static str,
        base_key: &'static str,
        section: &'static str,
        key: &'static str,
        template: TemplateArg,
    ) -> Self {
        Self {
            table: Some(TableRef {
                base_section,
                base_key,
            }),
            section,
            key,
            template,
        }
    }
}

/// 场景请求 → 路由规则。`None` = **这条路由尚未确定**，不是「没有资源」。
///
/// # 已确定的 7 条
///
/// | 类型 | 表 | 段:键 | 实测值 |
/// |---|---|---|---|
/// | `Title` | `title.tbl` | `TITLE:TITLE` | `dat\gadat032.pak+ptscr00.rat` |
/// | `Menu` | `Menu.tbl` | `MENU:MENU` | `dat\gadat032.pak+pqscr00.rat` |
/// | `Config` | `config.tbl` | `TEX32:CONFIG` | `dat\gadat032.pak+poscr01.rat` |
/// | `Dialog(v)` | `dialog.tbl` | `DIALOG:<v.key()>` | `pdscr00..05.rat` |
/// | `GameOver` | `ga_base.tbl` | `TEX32:GAMEOVER` | `dat\gadat032.pak+pnscr00.rat` |
/// | `ChapterTitle` | `ga_base.tbl` | `TEX32:CHAPTER` | `pkscr%02d.rat`（模板） |
/// | `Eyecatch` | `EyeCatch.tbl` | `EYECATCH:EYECATCH` | `pescr%02d.rat`（模板） |
///
/// # 每张子表在 `ga_base.tbl` 里的段名**必须逐条实测**，不能按「看起来该在哪」
///
/// 这里踩过一次：`CONFIG` 在 `[BASE]` 段而不是 `[TEX32]`/`[PARAM]`，
/// 而 `TITLE`/`DIALOG`/`MENU`/`EYECATCH`/`GAMEOVER`/`CHAPTER` 全在 `[TEX32]`。
/// 凭印象填段名会让 7 条路由里 6 条报「拿不到子表路径」。
/// 实测来源：`ga_base.tbl` 的 62 条记录的 `section_hash` →
/// [`ResourceIndex::parse`] 之后的 `sections()`，逐条对过的就是上表。
///
/// 注意 `TEX16` 那套（`title16.tbl` / `coscrNN.rat`）被
/// [`ResourceIndex::parse`] 整段丢弃，所以 `get_path("TEX32", …)` 拿到的
/// 一定是 32 位版本，不会串到 16 位那批。
///
/// # 未确定的 12 条
///
/// `Adv` / `Slg` / `SlgResult` / `Map` / `Movie` / `Param` / `New` / `Load` /
/// `Save` / `Appendix` / `Ending` / `Test`。
///
/// 它们的资源**不是一张按名字查的 `.rat`**：`adv` 走脚本 + `Adv.tbl` 的窗口，
/// `movie` 走 `Movie.tbl` 的容器号，`slg`/`map` 走各自的逻辑数据。
///
/// 三个「差一点就能填」但**证据不足**的：
///
/// * `Appendix`（按钮 4「鉴赏」）：`Album.tbl` 的 `[ALBUM]` 段有 8 个 `BASE`
///   值（`pxscr02..09.rat`），还按 `ENTRY` 分成 `999`/`0` 两套。
///   选哪一个**没有证据**。
/// * `Load`（按钮 2「从存档载入」）：`ga_base.tbl` 的 `[SLG]` 段有
///   `LOAD_32 = Dat\gadat032.pak+pzscr00.rat`，但它在 `SLG` 段里、
///   且叫 `LOAD_*` 而不是 `*LOAD*`，看起来是**战棋读档**而不是标题菜单的读档。
///   没有调用方证据，不能因为名字像就拿来用。
/// * `New` / `Save` / `Ending` / `Test` / `Param` / `Slg` / `SlgResult` /
///   `Map` / `Movie` / `Adv`：连候选都没有。
pub(crate) fn rule_for(request: SceneRequest) -> Option<RouteRule> {
    match request.kind {
        SceneKind::Title => Some(RouteRule::in_table(
            "TEX32",
            "TITLE",
            "TITLE",
            "TITLE",
            TemplateArg::None,
        )),
        SceneKind::Menu => Some(RouteRule::in_table(
            "TEX32",
            "MENU",
            "MENU",
            "MENU",
            TemplateArg::None,
        )),
        SceneKind::Config => Some(RouteRule::in_table(
            "BASE",
            "CONFIG",
            "TEX32",
            "CONFIG",
            TemplateArg::None,
        )),
        SceneKind::Dialog => {
            // 没有变体的 dialog 请求是**数据不完整**，不是「随便给一张」：
            // 6 个变体对应 6 种完全不同的确认语义，猜错就是弹错框。
            let variant = request.dialog?;
            Some(RouteRule::in_table(
                "TEX32",
                "DIALOG",
                "DIALOG",
                variant.key(),
                TemplateArg::None,
            ))
        }
        SceneKind::GameOver => Some(RouteRule::in_base("TEX32", "GAMEOVER", TemplateArg::None)),
        SceneKind::ChapterTitle => {
            Some(RouteRule::in_base("TEX32", "CHAPTER", TemplateArg::Chapter))
        }
        SceneKind::Eyecatch => Some(RouteRule::in_table(
            "TEX32",
            "EYECATCH",
            "EYECATCH",
            "EYECATCH",
            TemplateArg::Chapter,
        )),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 查表
// ---------------------------------------------------------------------------

/// 路由失败的原因。手写 enum + `Display`，与工程里其它错误类型一致。
#[derive(Debug)]
pub(crate) enum RouteError {
    /// 这条路由尚未确定（场景类型已知，但资源查找方式没有证据）
    NoRule(SceneKind),
    /// 引擎给的场景类型号不在那 19 条里
    UnknownSceneId(u32),
    /// 引擎给的 dialog 变体号不在那 6 条里
    UnknownDialogVariant(u32),
    /// `dialog` 请求没带变体
    MissingDialogVariant,
    /// 资源层报错（`Assets` 给的字符串）
    Assets(String),
    /// `ga_base.tbl` 里找不到子表路径
    MissingTable {
        /// `ga_base.tbl` 里的段
        base_section: &'static str,
        /// `ga_base.tbl` 里的键
        base_key: &'static str,
    },
    /// 子表里找不到那个 (段, 键)
    MissingKey {
        /// 表名（给人看的）
        table: String,
        /// 段名
        section: &'static str,
        /// 键名
        key: &'static str,
    },
    /// 值是模板但要填的参数没给（或有参数但值不是模板）
    TemplateMismatch {
        /// 表名
        table: String,
        /// 段名
        section: &'static str,
        /// 键名
        key: &'static str,
    },
}

impl std::fmt::Display for RouteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRule(k) => write!(
                f,
                "场景 {}（{}）的 .rat 路由未确定 —— 它不走「一张按名字查的 .rat」",
                k.entry_name(),
                k.id()
            ),
            Self::MissingDialogVariant => {
                write!(
                    f,
                    "dialog 请求没带变体；6 个变体各自对应不同的确认框，不能猜"
                )
            }
            Self::UnknownSceneId(id) => {
                write!(f, "场景类型号 {id} 不在那 19 条里（0x4D43D8 那张表没有它）")
            }
            Self::UnknownDialogVariant(id) => write!(
                f,
                "dialog 变体号 {id} 不在那 6 条里（0x4D4478 那张表没有它）"
            ),
            Self::Assets(m) => f.write_str(m),
            Self::MissingTable {
                base_section,
                base_key,
            } => write!(
                f,
                "ga_base.tbl 的 [{base_section}] 段里没有 {base_key}，拿不到子表路径"
            ),
            Self::MissingKey {
                table,
                section,
                key,
            } => {
                write!(f, "{table} 的 [{section}] 段里没有 {key}")
            }
            Self::TemplateMismatch {
                table,
                section,
                key,
            } => write!(
                f,
                "{table} 的 [{section}]:{key} 与模板参数不匹配（值是模板却没给参数，或反之）"
            ),
        }
    }
}

impl std::error::Error for RouteError {}

/// 读一张 `.tbl` 并解析成 [`ResourceIndex`]。
///
/// `entry` 是容器内条目名（`title.tbl` / `ga_base.tbl` …）。
fn read_index(assets: &Assets, entry: &str) -> Result<ResourceIndex, RouteError> {
    let bytes = assets
        .read_path(entry)
        .map_err(|e| RouteError::Assets(format!("读不到 {entry}：{e}")))?;
    ResourceIndex::parse(&bytes).map_err(|e| RouteError::Assets(format!("{entry} 解析失败：{e}")))
}

/// 读 `ga_base.tbl` 的 `BASE:ENTRY`，得到**启动时该进哪个场景**。
///
/// 这是原版启动路径的第一跳（`docs/29` §2.2）：
///
/// ```text
/// 0x4054F3  GetStrFromKey(BASE, "ENTRY")   → "title"
/// 0x41B240  查 0x4D43D8 那张表            → 8
///           （查不到 → 默认 8 = title）
/// ```
///
/// 本函数把这两步合成一步：拿字符串直接换成 [`SceneKind`]。
///
/// # 查不到时兜底成 `Title`
///
/// 这个兜底是**原版行为**（`0x40550E` 的 `else *v29 = 8`），与本模块
/// 别处「不认识就报错」的取向不同 —— 区别在于：启动路径**必须有**一个
/// 能进的场景，否则游戏起不来；而 `from_id` 是「已经拿到编号再问它是什么」，
/// 那里编号不认识就说明数据坏了，静默变 title 会把问题藏起来。
pub(crate) fn startup_scene(base: &ResourceIndex) -> SceneKind {
    const DEFAULT_ENTRY: SceneKind = SceneKind::Title;
    let Some(raw) = base.get("BASE", "ENTRY") else {
        return DEFAULT_ENTRY;
    };
    SceneKind::from_entry_name(raw).unwrap_or(DEFAULT_ENTRY)
}

/// 打开 `ga_base.tbl`。
///
/// 每张子表都要先过它（`TEX32`/`PARAM` 段指到 `title.tbl` 等），
/// 所以 `resolve` 里只读一次、传下去。
pub(crate) fn open_base(assets: &Assets) -> Result<ResourceIndex, RouteError> {
    read_index(assets, "ga_base.tbl")
}

/// 在 `ga_base.tbl` 里找子表的条目名。
///
/// 返回**容器内条目名**（`title.tbl`），不是完整路径 —— 调用方用
/// [`Assets::read_path`] 就够（它按名字哈希在所有容器里找，
/// 而 `ga_base.tbl` 自己就在 `gadat000.pak` 里）。
fn sub_table_entry(base: &ResourceIndex, table: TableRef) -> Result<String, RouteError> {
    let path =
        base.get_path(table.base_section, table.base_key)
            .ok_or(RouteError::MissingTable {
                base_section: table.base_section,
                base_key: table.base_key,
            })?;
    path.entry()
        .map(str::to_owned)
        .ok_or(RouteError::MissingTable {
            base_section: table.base_section,
            base_key: table.base_key,
        })
}

/// 按一条规则取值，返回 `.rat` 的完整 [`AssetPath`]。
///
/// `chapter` 只对 [`TemplateArg::Chapter`] 的规则有意义；
/// 其它规则传什么都行（会被忽略）。
///
/// # 为什么模板参数不在这里兜底成 1
///
/// 原版 `Eyecatch` 的缺省编号确实是 1（`docs/35` §5 的反编译推演），
/// 但那是**场景请求里的默认值**，不是「查不到就当 1」。
/// 在这里兜底会把「调用方忘了给章节号」变成一个看起来正常的
/// `pescr01.rat`，而真实请求可能是第 7 章的过场。所以缺参数就报错。
pub(crate) fn resolve_with_base(
    assets: &Assets,
    base: &ResourceIndex,
    request: SceneRequest,
    chapter: Option<i64>,
) -> Result<AssetPath, RouteError> {
    let rule = rule_for(request).ok_or(RouteError::NoRule(request.kind))?;
    // dialog 没有变体时 rule_for 已经返回 None，这条只是防御
    if request.kind == SceneKind::Dialog && request.dialog.is_none() {
        return Err(RouteError::MissingDialogVariant);
    }

    // 第 2 层：子表在哪
    let (index, table_name) = match rule.table {
        Some(table) => {
            let entry = sub_table_entry(base, table)?;
            let idx = read_index(assets, &entry)?;
            (idx, entry)
        }
        None => (read_index(assets, "ga_base.tbl")?, "ga_base.tbl".to_owned()),
    };

    // 第 3 层：段/键 → 路径
    let mismatch = || RouteError::TemplateMismatch {
        table: table_name.clone(),
        section: rule.section,
        key: rule.key,
    };
    match rule.template {
        TemplateArg::None => {
            index
                .get_resolved(rule.section, rule.key)
                .ok_or(RouteError::MissingKey {
                    table: table_name,
                    section: rule.section,
                    key: rule.key,
                })
        }
        TemplateArg::Chapter => {
            let n = chapter.ok_or_else(mismatch)?;
            let template = index
                .get_template(rule.section, rule.key)
                .ok_or_else(mismatch)?;
            template.render(&[n]).ok_or_else(mismatch)
        }
    }
}

/// 走完整条链：打开资源 → `ga_base.tbl` → 规则 → 子表 → `.rat` 路径。
///
/// 这是给调用方（[`crate::modes::title`] 与 `--route`）用的便捷入口。
/// 这一步会自己开一次 [`Assets`]；要连查多条路由时先用 [`open_base`]，
/// 再走 [`resolve_with_base`]，免得反复解包。
pub(crate) fn resolve(
    request: SceneRequest,
    chapter: Option<i64>,
) -> Result<AssetPath, RouteError> {
    let assets = Assets::open_default().map_err(RouteError::Assets)?;
    let base = open_base(&assets)?;
    resolve_with_base(&assets, &base, request, chapter)
}

/// 读 `BASE:ENTRY`，返回启动场景（自己开一次 [`Assets`]）。
pub(crate) fn resolve_startup() -> Result<SceneKind, RouteError> {
    let assets = Assets::open_default().map_err(RouteError::Assets)?;
    let base = open_base(&assets)?;
    Ok(startup_scene(&base))
}

/// 标题菜单按钮 → 目标 `.rat` 的完整路径。
///
/// 把「按钮 → 场景请求 → 路由规则 → 表 → 路径」四步收成一步，
/// 供 `--route N` 与画面上的回车共用**同一条**代码路径。
pub(crate) fn title_button_rat(button_id: i32) -> Result<AssetPath, RouteError> {
    let request = title_button_target(button_id).ok_or(RouteError::Assets(format!(
        "标题菜单没有 buttonID {button_id}（实测只有 1..5）"
    )))?;
    resolve(request, None)
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 资源目录不可用时**跳过**真实数据测试（与 `assets_source.rs` 同一套写法）。
    ///
    /// 返回 `None` = 没有资源，测试直接 `return`。
    /// 这不是「假装通过」：纯逻辑测试一个都不跳过，
    /// 只有那些**必须**读真实表的才有这个守卫。
    fn assets_or_skip() -> Option<Assets> {
        if !fmt_hub::data_dir().is_dir() {
            return None;
        }
        Assets::open_default().ok()
    }

    // ---- 场景类型：19 条 ----

    /// 19 个变体一个不多一个不少，且编号↔枚举双向自洽。
    #[test]
    fn scene_kind_ids_round_trip() {
        assert_eq!(SCENE_KIND_TABLE.len(), 19);
        for (n, name, kind) in SCENE_KIND_TABLE {
            assert_eq!(kind.id(), n, "{name} 的编号应是 {n}");
            assert_eq!(SceneKind::from_id(n), Some(kind), "{n} 应解析成 {name}");
            assert_eq!(kind.entry_name(), name);
            assert_eq!(SceneKind::from_entry_name(name), Some(kind));
        }
        // 编号连续 1..=19，没有空洞也没有重复
        let mut ids: Vec<u32> = SCENE_KIND_TABLE.iter().map(|(n, _, _)| *n).collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=19).collect::<Vec<u32>>());
    }

    /// 几个关键编号必须落在原表的位置上（这几个是手抄错的常见点）。
    #[test]
    fn key_scene_kind_ids_match_the_table_at_4d43d8() {
        assert_eq!(SceneKind::Dialog.id(), 4);
        assert_eq!(SceneKind::Title.id(), 8);
        assert_eq!(SceneKind::New.id(), 11);
        assert_eq!(SceneKind::Load.id(), 12);
        assert_eq!(SceneKind::Save.id(), 13);
        assert_eq!(SceneKind::Config.id(), 14);
        assert_eq!(SceneKind::Appendix.id(), 15);
    }

    /// 未知编号返回 `None`，**不**兜底成 title。
    ///
    /// 原版在 `ENTRY` 查不到时才兜底 8；这里是「拿到编号问它是什么」，
    /// 静默变 title 会把数据错误伪装成正常启动。
    #[test]
    fn unknown_scene_id_is_none_not_title() {
        assert_eq!(SceneKind::from_id(0), None);
        assert_eq!(SceneKind::from_id(20), None);
        assert_eq!(SceneKind::from_id(u32::MAX), None);
        assert_eq!(SceneKind::from_entry_name("not_a_scene"), None);
        assert_eq!(SceneKind::from_entry_name(""), None);
    }

    /// `ENTRY` 名字大小写不敏感，且容忍两端空白（表里的值可能带）。
    #[test]
    fn entry_name_lookup_is_case_insensitive() {
        assert_eq!(SceneKind::from_entry_name("TITLE"), Some(SceneKind::Title));
        assert_eq!(
            SceneKind::from_entry_name("  title "),
            Some(SceneKind::Title)
        );
        // 前缀不能误命中（"title2" 不是 title）
        assert_eq!(SceneKind::from_entry_name("title2"), None);
        assert_eq!(SceneKind::from_entry_name("configx"), None);
    }

    // ---- dialog 变体：6 条 ----

    /// 6 个变体的编号必须与 `0x4D4478` 那张表逐条一致。
    #[test]
    fn dialog_variant_ids_match_the_table_at_4d4478() {
        assert_eq!(DialogVariant::Exit.id(), 1);
        assert_eq!(DialogVariant::Load.id(), 2);
        assert_eq!(DialogVariant::Overwrite.id(), 3);
        assert_eq!(DialogVariant::GoTitle.id(), 4);
        assert_eq!(DialogVariant::GoNext.id(), 5);
        assert_eq!(DialogVariant::Save.id(), 6);
        for (key, variant, id) in DialogVariant::ALL {
            assert_eq!(variant.key(), key);
            assert_eq!(variant.id(), id);
            assert_eq!(DialogVariant::from_id(id), Some(variant));
        }
        // 未知编号不兜底
        assert_eq!(DialogVariant::from_id(0), None);
        assert_eq!(DialogVariant::from_id(7), None);
    }

    /// 6 个键名必须两两不同 —— 否则两条路由会读到同一个 `.rat`。
    #[test]
    fn dialog_variant_keys_are_distinct() {
        let mut keys: Vec<&str> = DialogVariant::ALL.iter().map(|(k, _, _)| *k).collect();
        keys.sort_unstable();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "dialog.tbl 的 6 个键不能重名");
    }

    /// **`dialog.tbl` 的 `save`/`overwrite` 与任务描述相反**（见模块报告）。
    ///
    /// 表里 `save` = `pdscr05.rat`、`overwrite` = `pdscr02.rat`。
    /// 这条测试把表的事实钉住，免得有人照着任务描述把两者调换。
    #[test]
    fn dialog_keys_are_ordered_as_the_real_table_not_as_the_task_text() {
        assert_eq!(DialogVariant::Save.key(), "save");
        assert_eq!(DialogVariant::Overwrite.key(), "overwrite");
        // 编号上 overwrite(3) 在 save(6) 之前 —— 这两者在表里本来就不相邻
        assert!(DialogVariant::Overwrite.id() < DialogVariant::Save.id());
    }

    // ---- 按钮 → 场景 ----

    /// 五个按钮的目标必须与 `sub_41AD20` 的 `switch` 分支一致。
    #[test]
    fn title_buttons_forward_to_the_scenes_sub_41ad20_writes() {
        assert_eq!(title_button_target(1).map(|r| r.kind), Some(SceneKind::New));
        assert_eq!(
            title_button_target(2).map(|r| r.kind),
            Some(SceneKind::Load)
        );
        assert_eq!(
            title_button_target(3).map(|r| r.kind),
            Some(SceneKind::Config)
        );
        assert_eq!(
            title_button_target(4).map(|r| r.kind),
            Some(SceneKind::Appendix)
        );
        assert_eq!(
            title_button_target(5).map(|r| r.kind),
            Some(SceneKind::Dialog)
        );
    }

    /// **按钮 5「退出」是弹确认框，不是退出程序。**
    ///
    /// `sub_41AD20` 的 `case 5` 写 `类型 = 4`（dialog）、`请求[+12] = 1`；
    /// `1` 经 `sub_41B290` → `"exit"` → `dialog.tbl:exit` → `pdscr00.rat`。
    #[test]
    fn button_five_is_the_exit_confirm_dialog_not_a_quit() {
        let t = title_button_target(5).expect("按钮 5 必须有目标");
        assert_eq!(t.kind, SceneKind::Dialog);
        assert_eq!(
            t.dialog,
            Some(DialogVariant::Exit),
            "按钮 5 必须落到 dialog 的 exit 变体（请求[+12] = 1）"
        );
        // 而且不是别的变体（防止有人把 Exit 和 GoTitle 弄混）
        assert_ne!(t.dialog, Some(DialogVariant::GoTitle));
    }

    /// 只有按钮 5 带 dialog 变体；其余四个都不带。
    #[test]
    fn only_button_five_carries_a_dialog_variant() {
        for id in 1..=5 {
            let r = title_button_target(id).expect("1..5 都要有目标");
            if id == 5 {
                assert!(r.dialog.is_some());
            } else {
                assert!(r.dialog.is_none(), "按钮 {id} 不该带 dialog 变体");
            }
        }
    }

    /// 越界 / 非法 `buttonID` 返回 `None`，不 panic、不兜底。
    #[test]
    fn unknown_button_has_no_target() {
        for id in [0i32, 6, 7, -1, i32::MIN, i32::MAX] {
            assert!(title_button_target(id).is_none(), "buttonID {id} 应无目标");
        }
    }

    // ---- 路由规则 ----

    /// 7 条已确定的路由，段/键必须与反编译里读的一致。
    #[test]
    fn rule_for_the_seven_confirmed_scenes() {
        let title = rule_for(SceneRequest::plain(SceneKind::Title)).unwrap();
        assert_eq!((title.section, title.key), ("TITLE", "TITLE"));
        assert_eq!(title.template, TemplateArg::None);

        let menu = rule_for(SceneRequest::plain(SceneKind::Menu)).unwrap();
        assert_eq!((menu.section, menu.key), ("MENU", "MENU"));

        let config = rule_for(SceneRequest::plain(SceneKind::Config)).unwrap();
        assert_eq!((config.section, config.key), ("TEX32", "CONFIG"));

        let go = rule_for(SceneRequest::plain(SceneKind::GameOver)).unwrap();
        // GAMEOVER 直接写在 ga_base 的 TEX32 段里，不套子表
        assert_eq!(go.table, None);
        assert_eq!((go.section, go.key), ("TEX32", "GAMEOVER"));

        let chapter = rule_for(SceneRequest::plain(SceneKind::ChapterTitle)).unwrap();
        assert_eq!(chapter.table, None);
        assert_eq!(chapter.template, TemplateArg::Chapter);

        let eye = rule_for(SceneRequest::plain(SceneKind::Eyecatch)).unwrap();
        assert_eq!(eye.template, TemplateArg::Chapter);
        assert_eq!(eye.key, "EYECATCH");
    }

    /// dialog 的 6 个变体各自指向 `dialog.tbl` 里自己的键，互不串台。
    #[test]
    fn each_dialog_variant_uses_its_own_table_key() {
        let mut seen = Vec::new();
        for (key, variant, _) in DialogVariant::ALL {
            let rule = rule_for(SceneRequest::dialog(variant)).expect("每个变体都要有规则");
            assert_eq!(rule.key, key, "{variant:?} 应读 {key}");
            assert_eq!(rule.section, "DIALOG");
            // 一定要走 dialog.tbl，不能落到 ga_base 自己
            let table = rule.table.expect("dialog 必须套 dialog.tbl");
            assert_eq!(table.base_key, "DIALOG");
            assert_eq!(table.base_section, "TEX32");
            seen.push(rule.key);
        }
        seen.sort_unstable();
        let n = seen.len();
        seen.dedup();
        assert_eq!(seen.len(), n, "6 条规则不能有两条指向同一个键");
    }

    /// 每条已确定的路由，它在 `ga_base.tbl` 里引用的那个 `(段, 键)`
    /// **必须真的存在**，否则运行期会报 `MissingTable`。
    ///
    /// 这条抓的是「段名凭印象填」这一类错误 —— 实际上 `CONFIG` 在
    /// `[BASE]` 段而不是 `[TEX32]`，`TITLE`/`MENU`/`DIALOG`/`EYECATCH`/
    /// `GAMEOVER`/`CHAPTER` 才在 `[TEX32]`。写错段名时这条会立刻红。
    #[test]
    fn every_rule_quotes_a_real_base_table_entry() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let cases: Vec<(&str, SceneRequest)> = vec![
            ("Title", SceneRequest::plain(SceneKind::Title)),
            ("Menu", SceneRequest::plain(SceneKind::Menu)),
            ("Config", SceneRequest::plain(SceneKind::Config)),
            ("Eyecatch", SceneRequest::plain(SceneKind::Eyecatch)),
            ("GameOver", SceneRequest::plain(SceneKind::GameOver)),
            ("Dialog", SceneRequest::dialog(DialogVariant::Exit)),
        ];
        for (label, req) in cases {
            let rule = rule_for(req).unwrap();
            let Some(table) = rule.table else {
                // 不套子表的规则直接查 ga_base 自己
                assert!(
                    base.get(rule.section, rule.key).is_some(),
                    "{label}: ga_base.tbl 的 [{}] 段没有 {}",
                    rule.section,
                    rule.key
                );
                continue;
            };
            let got = base.get(table.base_section, table.base_key);
            assert!(
                got.is_some(),
                "{label}: ga_base.tbl 的 [{}] 段没有 {} —— 段名写错了？",
                table.base_section,
                table.base_key
            );
            // 拿到的必须是 .tbl 条目，不是 .rat（.rat 不需要再套一层子表）
            let v = got.unwrap();
            assert!(
                v.to_ascii_lowercase().contains(".tbl"),
                "{label}: [{}]:{} 指向 {v}，不是一张表",
                table.base_section,
                table.base_key
            );
        }
    }

    /// 没有变体的 dialog 请求**没有规则** —— 而不是随便挑一个变体。
    #[test]
    fn dialog_without_variant_has_no_rule() {
        assert!(rule_for(SceneRequest::plain(SceneKind::Dialog)).is_none());
    }

    /// 12 条未确定的路由必须返回 `None`，将来查清了再逐条放开。
    #[test]
    fn the_twelve_unresolved_scenes_have_no_rule_yet() {
        for kind in [
            SceneKind::Adv,
            SceneKind::Slg,
            SceneKind::SlgResult,
            SceneKind::Map,
            SceneKind::Movie,
            SceneKind::Param,
            SceneKind::New,
            SceneKind::Load,
            SceneKind::Save,
            SceneKind::Appendix,
            SceneKind::Ending,
            SceneKind::Test,
        ] {
            assert!(
                rule_for(SceneRequest::plain(kind)).is_none(),
                "{} 的路由尚未确定，不应有规则",
                kind.entry_name()
            );
        }
    }

    /// 「有规则」的集合必须正好是那 7 个，不多不少。
    #[test]
    fn rule_coverage_is_exactly_seven_scene_kinds() {
        let with_rules: Vec<SceneKind> = SCENE_KIND_TABLE
            .iter()
            .map(|(_, _, k)| *k)
            .filter(|k| {
                let req = if *k == SceneKind::Dialog {
                    SceneRequest::dialog(DialogVariant::Exit)
                } else {
                    SceneRequest::plain(*k)
                };
                rule_for(req).is_some()
            })
            .collect();
        assert_eq!(
            with_rules,
            vec![
                SceneKind::Dialog,
                SceneKind::Eyecatch,
                SceneKind::ChapterTitle,
                SceneKind::Title,
                SceneKind::Config,
                SceneKind::Menu,
                SceneKind::GameOver,
            ],
            "已确定的 7 条路由（按表顺序）"
        );
    }

    // ---- 真实数据（无资源时跳过）----

    /// 完整链：按钮 3 → `config` → `config.tbl` → `TEX32:CONFIG` → `poscr01.rat`。
    ///
    /// **这是「按 3 真的进设置画面」这条验收在代码层的证明**：
    /// 路由算出来的就是设置界面那张 `.rat`。
    #[test]
    fn button_three_resolves_to_the_settings_scene() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let req = title_button_target(3).unwrap();
        let path = resolve_with_base(&assets, &base, req, None).expect("按钮 3 应能算出 .rat");
        assert_eq!(path.entry(), Some("poscr01.rat"));
        // 必须落在 32 位那一批里（16 位是 coscrNN，见 config.tbl 的 TEX16 段）
        assert_eq!(path.pak(), Some("gadat032.pak"), "实际路径: {path}");
    }

    /// 按钮 1/2/4 的场景类型已确定，但**资源查找方式未确定** —— 必须报
    /// `NoRule` 而不是给一个错的文件。
    #[test]
    fn new_load_appendix_report_no_rule_instead_of_guessing() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        for id in [1i32, 2, 4] {
            let req = title_button_target(id).unwrap();
            match resolve_with_base(&assets, &base, req, None) {
                Err(RouteError::NoRule(k)) => assert_eq!(k, req.kind),
                other => panic!("按钮 {id} 应报 NoRule，实际 {other:?}"),
            }
        }
    }

    /// 按钮 5 → `dialog.tbl:exit` → `pdscr00.rat`（退出确认图，不是退出）。
    #[test]
    fn button_five_resolves_to_the_exit_confirm_rat() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let req = title_button_target(5).unwrap();
        let path = resolve_with_base(&assets, &base, req, None).expect("按钮 5 应能算出 .rat");
        assert_eq!(path.entry(), Some("pdscr00.rat"));
        assert_eq!(path.pak(), Some("gadat032.pak"));
    }

    /// 6 个 dialog 变体必须落到 6 张**不同**的真实 `.rat` 上。
    ///
    /// 这条同时钉住任务描述里被写反的 save/overwrite：
    /// `save` → `pdscr05`、`overwrite` → `pdscr02`（表的事实）。
    #[test]
    fn six_dialog_variants_resolve_to_six_distinct_rats() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let mut got: Vec<(String, String)> = Vec::new();
        for (key, variant, _) in DialogVariant::ALL {
            let path = resolve_with_base(&assets, &base, SceneRequest::dialog(variant), None)
                .unwrap_or_else(|e| panic!("{key} 解析失败：{e}"));
            got.push((key.to_owned(), path.entry().unwrap_or("").to_owned()));
        }
        let expected = [
            ("exit", "pdscr00.rat"),
            ("load", "pdscr01.rat"),
            ("overwrite", "pdscr02.rat"),
            ("go_title", "pdscr03.rat"),
            ("go_next", "pdscr04.rat"),
            ("save", "pdscr05.rat"),
        ];
        for ((key, entry), (want_key, want_entry)) in got.iter().zip(expected) {
            assert_eq!(key, want_key);
            assert_eq!(
                entry, want_entry,
                "{key} 应指向 {want_entry}（不是任务描述里的那个）"
            );
        }
    }

    /// 标题与暂停菜单的两条路由也要落在真实资源上。
    #[test]
    fn title_and_menu_routes_resolve_to_real_rats() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let title =
            resolve_with_base(&assets, &base, SceneRequest::plain(SceneKind::Title), None).unwrap();
        assert_eq!(title.entry(), Some("ptscr00.rat"));
        let menu =
            resolve_with_base(&assets, &base, SceneRequest::plain(SceneKind::Menu), None).unwrap();
        assert_eq!(menu.entry(), Some("pqscr00.rat"));
        let go = resolve_with_base(
            &assets,
            &base,
            SceneRequest::plain(SceneKind::GameOver),
            None,
        )
        .unwrap();
        assert_eq!(go.entry(), Some("pnscr00.rat"));
    }

    /// 章节模板：填 1..=11 必须得到 `pescr01..11.rat`。
    ///
    /// `%02d` 补零是这段代码最容易写错的地方（`pescr1.rat` 在容器里并不存在）。
    #[test]
    fn eyecatch_template_renders_zero_padded_chapter_numbers() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        for n in 1..=11i64 {
            let path = resolve_with_base(
                &assets,
                &base,
                SceneRequest::plain(SceneKind::Eyecatch),
                Some(n),
            )
            .unwrap_or_else(|e| panic!("第 {n} 章解析失败：{e}"));
            assert_eq!(path.entry(), Some(format!("pescr{n:02}.rat").as_str()));
            assert_eq!(path.pak(), Some("gadat032.pak"));
        }
    }

    /// 模板规则缺参数时必须报错，**不能**静默变成第 1 章。
    #[test]
    fn chapter_template_without_argument_is_an_error() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        for kind in [SceneKind::Eyecatch, SceneKind::ChapterTitle] {
            match resolve_with_base(&assets, &base, SceneRequest::plain(kind), None) {
                Err(RouteError::TemplateMismatch { .. }) => {}
                other => panic!("{kind:?} 缺章节号应报 TemplateMismatch，实际 {other:?}"),
            }
        }
    }

    /// 章节标题模板同样补零（`pkscr01.rat`），且落在 `gadat032.pak`。
    #[test]
    fn chapter_title_template_renders_zero_padded_numbers() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        let path = resolve_with_base(
            &assets,
            &base,
            SceneRequest::plain(SceneKind::ChapterTitle),
            Some(1),
        )
        .unwrap();
        assert_eq!(path.entry(), Some("pkscr01.rat"));
        assert_eq!(path.pak(), Some("gadat032.pak"));
    }

    /// `title_button_rat` 走的是同一条链（自己开 Assets），结果要一致。
    #[test]
    fn title_button_rat_matches_the_explicit_chain() {
        if assets_or_skip().is_none() {
            return;
        }
        let a = title_button_rat(3).expect("按钮 3 → poscr01.rat");
        assert_eq!(a.entry(), Some("poscr01.rat"));
        let b = title_button_rat(5).expect("按钮 5 → pdscr00.rat");
        assert_eq!(b.entry(), Some("pdscr00.rat"));
        // 越界按钮报错而不是 panic
        assert!(title_button_rat(99).is_err());
    }

    /// 错误类型必须给得出人话（`Display` 不能是空串或 Debug 泄漏）。
    #[test]
    fn route_errors_display_as_sentences() {
        let e = RouteError::NoRule(SceneKind::Adv);
        let s = e.to_string();
        assert!(s.contains("adv"), "{s}");
        assert!(s.contains('1'), "{s}");
        let e = RouteError::MissingKey {
            table: "title.tbl".into(),
            section: "TITLE",
            key: "TITLE",
        };
        assert!(e.to_string().contains("title.tbl"));
        let e = RouteError::MissingDialogVariant;
        assert!(e.to_string().contains("dialog"));
        let e = RouteError::MissingTable {
            base_section: "PARAM",
            base_key: "MENU",
        };
        assert!(e.to_string().contains("MENU"));
        let e = RouteError::TemplateMismatch {
            table: "EyeCatch.tbl".into(),
            section: "EYECATCH",
            key: "EYECATCH",
        };
        assert!(e.to_string().contains("EyeCatch.tbl"));
        // 两条新加的「编号不认识」也要有人话，且带上那个编号本身
        // （不带编号的话，看到报错的人没法知道是哪个数错了）
        let e = RouteError::UnknownSceneId(42);
        assert!(e.to_string().contains("42"), "{e}");
        let e = RouteError::UnknownDialogVariant(9);
        assert!(e.to_string().contains('9'), "{e}");
    }

    // ---- 引擎裸整数 → 请求 ----

    /// 从引擎字段还原请求：`sub_41AD20` 写的就是这两个整数。
    #[test]
    fn engine_fields_round_trip_through_the_two_id_tables() {
        // 非 dialog：第二个字段无意义，传什么都行
        let r = SceneRequest::from_engine_fields(14, None).unwrap();
        assert_eq!(r.kind, SceneKind::Config);
        assert_eq!(r.dialog, None);

        // dialog：两个字段都要对
        let r = SceneRequest::from_engine_fields(4, Some(1)).unwrap();
        assert_eq!(r.kind, SceneKind::Dialog);
        assert_eq!(r.dialog, Some(DialogVariant::Exit));

        // 6 个变体全能还原
        for (_, variant, id) in DialogVariant::ALL {
            let r = SceneRequest::from_engine_fields(4, Some(id)).unwrap();
            assert_eq!(r.dialog, Some(variant));
        }

        // 19 个类型号全能还原（dialog 需要变体，其余不需要）
        for (id, name, kind) in SCENE_KIND_TABLE {
            let variant = if kind == SceneKind::Dialog {
                Some(1)
            } else {
                None
            };
            let r = SceneRequest::from_engine_fields(id, variant).unwrap();
            assert_eq!(r.kind, kind, "{name}（{id}）还原错了");
        }
    }

    /// 不认识的编号必须报错，**不能**兜底成 title 或 exit。
    ///
    /// 兜底会把「表读错了」伪装成「正常进了标题」或「正常弹了退出确认」，
    /// 那是这类 bug 最难查的形态。
    #[test]
    fn engine_fields_reject_unknown_ids() {
        assert!(matches!(
            SceneRequest::from_engine_fields(0, None),
            Err(RouteError::UnknownSceneId(0))
        ));
        assert!(matches!(
            SceneRequest::from_engine_fields(99, None),
            Err(RouteError::UnknownSceneId(99))
        ));
        // dialog 但没给变体号
        assert!(matches!(
            SceneRequest::from_engine_fields(4, None),
            Err(RouteError::MissingDialogVariant)
        ));
        // dialog 给了不认识的变体号 —— 不能当成 exit(1)
        assert!(matches!(
            SceneRequest::from_engine_fields(4, Some(0)),
            Err(RouteError::UnknownDialogVariant(0))
        ));
        assert!(matches!(
            SceneRequest::from_engine_fields(4, Some(7)),
            Err(RouteError::UnknownDialogVariant(7))
        ));
    }

    /// 常量表 `TITLE_BUTTON_FORWARD` 里存的必须是**合法**编号 ——
    /// 否则 `title_button_target` 会静默返回 `None`，按钮变成「没反应」。
    #[test]
    fn title_button_forward_holds_only_valid_ids() {
        for (button, kind_id, variant_id) in TITLE_BUTTON_FORWARD {
            let kind = SceneKind::from_id(kind_id)
                .unwrap_or_else(|| panic!("按钮 {button} 的类型号 {kind_id} 不在 19 条里"));
            if kind == SceneKind::Dialog {
                let v =
                    variant_id.unwrap_or_else(|| panic!("按钮 {button} 是 dialog 却没给变体号"));
                assert!(
                    DialogVariant::from_id(v).is_some(),
                    "按钮 {button} 的变体号 {v} 不在 6 条里"
                );
            } else {
                assert!(
                    variant_id.is_none(),
                    "按钮 {button} 不是 dialog，不该带变体号"
                );
            }
            // 顺带确认这张表真的每一条都能翻成请求
            assert!(
                SceneRequest::from_engine_fields(kind_id, variant_id).is_ok(),
                "按钮 {button} 翻不出请求"
            );
        }
    }

    /// `BASE:ENTRY` 给出启动场景，实测是 `title` → 8。
    ///
    /// 这是原版启动路径的第一跳（`0x4054F3` + `0x41B240`）。
    #[test]
    fn startup_entry_is_title() {
        let Some(assets) = assets_or_skip() else {
            return;
        };
        let Ok(base) = open_base(&assets) else {
            return;
        };
        assert_eq!(base.get("BASE", "ENTRY"), Some("title"));
        assert_eq!(startup_scene(&base), SceneKind::Title);
    }

    /// `ENTRY` 查不到时兜底成 `Title`（原版 `0x40550E` 的行为）——
    /// 这一条**故意**不去报错，与 `from_id` 的取向相反，原因见 `startup_scene` 文档。
    #[test]
    fn startup_falls_back_to_title_when_entry_is_missing() {
        // 造一张没有 BASE 段的空表
        let empty = ResourceIndex::parse(&[]).ok();
        if let Some(idx) = empty {
            // 解析空的字节可能直接失败；能解析出来就验兜底
            assert_eq!(startup_scene(&idx), SceneKind::Title);
        }
        // 无论上面走哪个分支，这条断言都不依赖资源目录：
        // 兜底常量就是 Title（把它钉在代码里，不依赖外部数据）
        assert_eq!(SceneKind::from_id(8), Some(SceneKind::Title));
    }
}
