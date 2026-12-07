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
//! * 按规则去真正的表里取值，得到 [`AssetPath`](crate::resource_index::AssetPath)
//!
//! # 本模块不负责
//!
//! * `.rat` 的解析与绘制（[`fmt_rat`] / [`rt_rat_scene`] / [`rt_gfx`]）
//! * 场景生命周期的切换（谁销毁谁、什么时候销毁）—— 见
//!   [`crate::modes::title::SceneState::apply_pending`]
//! * 输入映射（在 [`crate::modes::title`]）

// 子模块：一个文件一个职责，见各自文件头的说明。
mod dialog;
mod error;
mod kind;
mod request;
mod rule;
mod table;

#[cfg(test)]
mod tests;

// 对 crate 内其它模块的入口，全部在这里转出 —— 外部路径仍是 `modes::router::X`，
// 与拆分前一致。
//
// `unused_imports` 是拆分带来的：这些项在拆分前是**同一个文件里的定义**，
// 测试模块直接看得见；现在它们变成了转出，而一部分只被 `tests` 用
// （`cfg(test)` 下才编进来），非测试构建里就成了「导入了没人用」。
// 保留转出是为了不改变 `modes::router::X` 这个路径本身，所以这里放行这一条语句。
#[allow(unused_imports, reason = "拆分后的转出入口，部分只被 cfg(test) 用")]
pub(crate) use self::{
    dialog::DialogVariant,
    error::RouteError,
    kind::{SceneKind, SCENE_KIND_TABLE},
    request::{
        is_saveload_scene, saveload_button_target, title_button_target, SaveLoadAction,
        SceneRequest, TITLE_BUTTON_FORWARD,
    },
    rule::{rule_for, RouteRule, SecondLevel, TableRef, TemplateArg},
    table::{
        open_base, probe, resolve, resolve_startup, resolve_with_base, startup_scene,
        title_button_rat, Existence, RouteProbe,
    },
};
