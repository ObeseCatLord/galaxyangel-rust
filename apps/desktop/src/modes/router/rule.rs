//! 路由规则：某个场景类型该去哪张表的哪一段哪个键取 `.rat`。
//!
//! `TableRef` 是「子表怎么找」，`TemplateArg` 是「值要不要填参数」，
//! `rule_for` 是唯一那张「类型 → 规则」的映射表。

use super::kind::SceneKind;
use super::request::SceneRequest;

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
/// [`ResourceIndex::parse`](crate::resource_index::ResourceIndex::parse) 之后的 `sections()`，
/// 逐条对过的就是上表。
///
/// 注意 `TEX16` 那套（`title16.tbl` / `coscrNN.rat`）被
/// [`ResourceIndex::parse`](crate::resource_index::ResourceIndex::parse) 整段丢弃，
/// 所以 `get_path("TEX32", …)` 拿到的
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
