//! 场景请求：目标类型 + dialog 变体，以及「标题按钮 → 请求」的换算表。
//!
//! `TITLE_BUTTON_FORWARD` 存的是引擎里的**裸编号**（`sub_41AD20` 写的那两个整数），
//! 这样这张表能和反编译逐字对照。

use crate::modes::title::config::Restrictions;

use super::dialog::DialogVariant;
use super::error::RouteError;
use super::kind::SceneKind;

/// 一次场景切换请求 —— 与引擎里那个「请求结构」同形。
///
/// 原版把它写在 `app+796` 起：`[0]` 类型号、`[1]` 变体/模式、
/// `[2]` 标志、`[3]` 交给 dialog 的那个数（见 `sub_41AD20` 与 `sub_40DA30`）。
///
/// ## 已知四元组（`docs/95` §1.4 & `sub_41AD20`）
/// - 标题菜单 `sub_41AD20`：`[1]` 为 `1`（按钮 1/4）、`2`（按钮 3）、`3`（按钮 2/5）
/// - ADV 菜单 `sub_412C00`：`CONFIG`（按钮 93）写 `{14, 2, 1, 1}`，`[1]=2, [2]=1`（挂起父场景并在返回时重放 `SetEffect(1)`）；
///   `GoTitle`（按钮 94）写 `{4, 3, 1, 4}`，`[1]=3, [2]=1`（挂起父场景，`[3]=4` 为 `go_title` dialog）
/// - ADV `Esc` 菜单：`{16, 3, 1, 6|7}`，`[1]=3, [2]=1`
/// - `GoTitle` 确认（`110`）：`{8, 1, 1, 1}`，切 `TITLE`（`8`）并清栈
///
/// 这里保留目前已明确使用的三个载荷字段：`kind`、`dialog` 与 `config`（`DISABLE_V`/`DISABLE_A`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SceneRequest {
    /// 目标场景类型
    pub kind: SceneKind,
    /// 若目标是 `dialog`，显示哪个变体；其它类型恒为 `None`
    pub dialog: Option<DialogVariant>,
    /// 若目标是 `config`，附加的限制标志（`CONFIG`/`DISABLE_V`/`DISABLE_A`/`DISABLE_AV`）
    pub config: Option<Restrictions>,
}

impl SceneRequest {
    /// 造一个不带 dialog 变体与 config 限制的请求。
    pub(crate) const fn plain(kind: SceneKind) -> Self {
        Self {
            kind,
            dialog: None,
            config: None,
        }
    }

    /// 造一个带 `DISABLE_V` / `DISABLE_A` 限制的 `config` 请求。
    pub(crate) const fn config(restrictions: Restrictions) -> Self {
        Self {
            kind: SceneKind::Config,
            dialog: None,
            config: Some(restrictions),
        }
    }

    /// 造一个 dialog 请求。
    pub(crate) const fn dialog(variant: DialogVariant) -> Self {
        Self {
            kind: SceneKind::Dialog,
            dialog: Some(variant),
            config: None,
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

/// `SAVELOAD` 界面（`pfscr00.rat` LOAD / `pfscr10.rat` SAVE）的按钮动作。
///
/// 证据：`docs/95-菜单动画与存取档按钮逆向.md` §2.2（`sub_415F70` @ `0x00415F70..0x00416021`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveLoadAction {
    /// `210..=220`（`0xD2..=0xDC`）：LOAD 槽位 `0..=10`（`ga01.sav..ga11.sav`），原版弹 `dialog(2)` (`load`)。
    LoadSlot { slot: u8 },
    /// `230..=240`（`0xE6..=0xF0`）：SAVE 槽位 `0..=10`（`ga01.sav..ga11.sav`），原版弹 `dialog(3/6)`。
    SaveSlot { slot: u8 },
    /// `222`（`0xDE`, LOAD）/ `242`（`0xF2`, SAVE）：关闭存取档界面并返回上级场景（Title 或 MENU）。
    Return,
}

impl SaveLoadAction {
    /// 槽位对应的存档文件名（`slot 0..=10` → `ga01.sav..ga11.sav`）。
    pub(crate) fn save_filename(slot: u8) -> String {
        format!("ga{:02}.sav", u16::from(slot) + 1)
    }
}

/// 判断给定 `.rat` 文件名是否属于 `SAVELOAD` 界面（`pfscr00.rat` / `pfscr10.rat`）。
pub(crate) fn is_saveload_scene(scene_name: &str) -> bool {
    scene_name.eq_ignore_ascii_case("pfscr00.rat") || scene_name.eq_ignore_ascii_case("pfscr10.rat")
}

/// `SAVELOAD` 界面的按钮 → 动作（覆盖 `210..=220`、`222`、`230..=240`、`242`）。
pub(crate) fn saveload_button_target(button_id: i32) -> Option<SaveLoadAction> {
    match button_id {
        210..=220 => Some(SaveLoadAction::LoadSlot {
            slot: (button_id - 210) as u8,
        }),
        230..=240 => Some(SaveLoadAction::SaveSlot {
            slot: (button_id - 230) as u8,
        }),
        222 | 242 => Some(SaveLoadAction::Return),
        _ => None,
    }
}
