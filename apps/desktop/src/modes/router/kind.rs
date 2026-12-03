//! 场景类型：原版那 19 种，以及编号 ↔ 名字 ↔ 枚举的互转。
//!
//! 编号照 `0x4D43D8` 那张表抄下来，顺序即原表顺序，便于和 IDB 逐条 diff。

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
    /// 4 `dialog` —— 确认对话框（有 6 个变体，见 [`DialogVariant`](super::dialog::DialogVariant)）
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
