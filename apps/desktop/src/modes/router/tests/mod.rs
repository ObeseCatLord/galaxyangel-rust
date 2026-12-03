//! `router` 的单元测试，按主题分成三个子模块（合起来约 690 行，拆开更清楚）。
//!
//! * `kinds`   —— 19 种场景类型 / 6 个 dialog 变体 / 5 个按钮的编号换算
//! * `rules`   —— `rule_for` 的覆盖范围与每条规则的段/键
//! * `resolve` —— 引擎裸整数还原、真实表链路、启动入口

use super::*;

use crate::assets_source::Assets;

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

mod kinds;
mod resolve;
mod rules;
