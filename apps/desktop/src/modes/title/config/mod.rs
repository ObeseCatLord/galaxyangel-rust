//! `CONFIG` 设置子模块：`poscr01..04.rat` 的 33 个按钮 → `GAS1` 设置块 + 真实读写盘。
//!
//! 依据：`docs/97-2D界面虚表与音效高亮逆向.md` §3（`CONFIG` 完整虚表、33 个按钮 ID
//! 映射、`GAS1` 144 字节读写）+ `docs/35` §3.6（互斥组值表）+ `docs/52`（`GAS1` 格式）。
//!
//! ```text
//! poscr01.rat  ┌ 游戏设置   10..=12  文字播放速度（三档）
//! (TEX32)      │            13..=15  自动点击速度（三档）
//!              │            16..=17  画面特效（两档）
//!              ├ 画面设置   18..=19  纹理位深（16 / 32）
//!              │            20..=22  3D 精细度（三档）
//!              ├ 音量设置   24..=29  BGM   静音 + 5 档
//!              │            30..=35  VOICE 静音 + 5 档
//!              │            36..=41  SE    静音 + 5 档
//!              └            42 确定 / 43 取消
//!                           （23 在 .rat 里不存在）
//! ```
//!
//! # 文件分工
//!
//! | 文件 | 职责 | 依赖 |
//! |---|---|---|
//! | `mapping.rs` | 33 个按钮 → 设置块字段的**唯一**映射表 + 「是否选中」判据 | 纯数据 |
//! | `gas1_io.rs` | `Z0 + GAS1` 真实读写（原子写盘） | `fmt-save` |
//! | `state.rs` | 编辑会话（备份 / 镜像 / 确定 / 取消 / 锁定态同步） | `mapping` + `rt-rat-scene` |
//! | `preview.rs` | 三路试听（非阻塞流式，无设备静默降级） | `crate::audio` |
//! | `tests.rs` | 上面的全部单元测试 | — |
//!
//! # 四张 `.rat` 变体
//!
//! `config.tbl` 的 `TEX32` 段有 4 条（`docs/97` §3.1）：
//!
//! | 键 | 文件 | 何时用 |
//! |---|---|---|
//! | `CONFIG` | `poscr01.rat` | 正常 |
//! | `DISABLE_V` | `poscr02.rat` | 禁用语音项 |
//! | `DISABLE_A` | `poscr03.rat` | 游戏内受限项 |
//! | `DISABLE_AV` | `poscr04.rat` | 双禁用 |
//!
//! `docs/35` §3.3.5 的结论是：决定走哪条的分支条件是 `VOICE` 试听样本能否加载
//! （对应 [`Restrictions::voice`]），以及是否从游戏内菜单进入
//! （对应 [`Restrictions::restricted_items`]，禁用 `20..=22`）。
//! 本模块提供 [`Restrictions`]、[`Restrictions::variant_for`] / [`Restrictions::key_for`]
//! 与 [`is_config_scene`]，供路由表和 `ConfigSession` 共用。
//!
//! # 本模块不负责
//!
//! * 读 `config.tbl` / 上传贴图 / 画按钮（`title::load` / `rt-rat-scene` / `rt-gfx`）
//! * 淡入淡出与 `0x4845` 消息（`title::state`）
//! * `GameData+0x00..+0x34` 的内存镜像（那是运行期全局，本模块只管 `GAS1` 文件那一份）
//
// Layer 2 集成已完成：`title/state.rs` 的 `enter_submode`（读 `GAS1` + 刷 `%sl`）、
// `on_config_button`（改档 / 试听 / 确定写盘 / 取消还原）、`request_cancel`
// 真的用上了本模块，所以模块级的 `dead_code` 放行已经删掉。

pub(crate) mod gas1_io;
pub(crate) mod mapping;
pub(crate) mod preview;
pub(crate) mod state;

#[cfg(test)]
mod tests;

/// `config.tbl` `TEX32` 段的 4 个键 → `.rat`（`docs/97` §3.1，**顺序即原表顺序**）。
///
/// 前两列是数据；第三列是「这张图在设计上禁用了什么」，来自键名本身
/// （`DISABLE_V` = 禁语音、`DISABLE_A` = 禁受限项），**不是**从代码推出来的。
const CONFIG_VARIANTS: [(&str, &str, Option<&str>); 4] = [
    ("CONFIG", "poscr01.rat", None),
    ("DISABLE_V", "poscr02.rat", Some("voice")),
    ("DISABLE_A", "poscr03.rat", Some("restricted")),
    ("DISABLE_AV", "poscr04.rat", Some("voice+restricted")),
];

const TEX16_VARIANTS: [&str; 4] = ["coscr01.rat", "coscr02.rat", "coscr03.rat", "coscr04.rat"];

/// `CONFIG` 界面的能力限制（对应 `config.tbl` 的 `CONFIG` / `DISABLE_V` / `DISABLE_A` / `DISABLE_AV`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Restrictions {
    /// `DISABLE_V`：VOICE 试听不可用时禁用语音行（按钮 `30..=35`）。
    pub voice: bool,
    /// `DISABLE_A`：游戏内（`ADV`）打开设置时禁用受限项（按钮 `20..=22`）。
    pub restricted_items: bool,
}

impl Restrictions {
    /// 无限制（标题菜单进入且语音试听可用）。
    pub(crate) const fn none() -> Self {
        Self {
            voice: false,
            restricted_items: false,
        }
    }

    /// 对应的 `config.tbl` `TEX32` 键名。
    pub(crate) const fn key_for(self) -> &'static str {
        match (self.voice, self.restricted_items) {
            (false, false) => "CONFIG",
            (true, false) => "DISABLE_V",
            (false, true) => "DISABLE_A",
            (true, true) => "DISABLE_AV",
        }
    }

    /// 对应的 `TEX32` 场景 `.rat` 文件名（`poscr01..04.rat`）。
    pub(crate) const fn variant_for(self) -> &'static str {
        match (self.voice, self.restricted_items) {
            (false, false) => CONFIG_VARIANTS[0].1,
            (true, false) => CONFIG_VARIANTS[1].1,
            (false, true) => CONFIG_VARIANTS[2].1,
            (true, true) => CONFIG_VARIANTS[3].1,
        }
    }
}

/// 根据 `.rat` 文件名判断是否属于 `DISABLE_V` / `DISABLE_AV` 变体（`poscr02`/`poscr04`/`coscr02`/`coscr04`）。
pub(crate) fn scene_disables_voice(name: &str) -> bool {
    let leaf = super::dialog::rat_leaf(name);
    leaf.eq_ignore_ascii_case("poscr02.rat")
        || leaf.eq_ignore_ascii_case("poscr04.rat")
        || leaf.eq_ignore_ascii_case("coscr02.rat")
        || leaf.eq_ignore_ascii_case("coscr04.rat")
}

/// 根据 `.rat` 文件名判断是否属于 `DISABLE_A` / `DISABLE_AV` 变体（`poscr03`/`poscr04`/`coscr03`/`coscr04`）。
pub(crate) fn scene_disables_restricted(name: &str) -> bool {
    let leaf = super::dialog::rat_leaf(name);
    leaf.eq_ignore_ascii_case("poscr03.rat")
        || leaf.eq_ignore_ascii_case("poscr04.rat")
        || leaf.eq_ignore_ascii_case("coscr03.rat")
        || leaf.eq_ignore_ascii_case("coscr04.rat")
}

/// 四张 `CONFIG` 变体的文件名（`poscr01..04.rat`）。
pub(crate) fn variant_rat_names() -> [&'static str; 4] {
    [
        CONFIG_VARIANTS[0].1,
        CONFIG_VARIANTS[1].1,
        CONFIG_VARIANTS[2].1,
        CONFIG_VARIANTS[3].1,
    ]
}

/// 这个 `.rat` 名是不是 `CONFIG` 界面（`poscr01..04.rat` 与 `TEX16` 的 `coscr01..04.rat`，**大小写不敏感**）。
///
/// 接受三种形态（与 `dialog::DialogKind::from_rat_name` 同一套宽容度）：
/// `poscr01.rat` / `COSCR01.RAT` / `dat\gadat032.pak+poscr01.rat`。
///
/// 只认这八张：`poscr` / `coscr` 后面还有别的号（`poscr00`、`coscr00`？）都不该被当成设置界面 ——
/// 认错的后果是把别的界面当成设置来画。
pub(crate) fn is_config_scene(name: &str) -> bool {
    let leaf = super::dialog::rat_leaf(name);
    CONFIG_VARIANTS
        .iter()
        .any(|(_, rat, _)| rat.eq_ignore_ascii_case(leaf))
        || TEX16_VARIANTS
            .iter()
            .any(|rat| rat.eq_ignore_ascii_case(leaf))
}

/// 某个键对应的 `.rat`（诊断/测试用；未知键返回 `None`）。
///
/// 生产路径只按**文件名**认界面（[`is_config_scene`]），键 → 文件这一步
/// 只有诊断与测试需要（`config.tbl` 的四个键名是数据，不该在代码里再查一遍）。
#[cfg(test)]
pub(crate) fn rat_for_key(key: &str) -> Option<&'static str> {
    CONFIG_VARIANTS
        .iter()
        .find(|(k, _, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, rat, _)| *rat)
}
