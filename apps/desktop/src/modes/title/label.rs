//! 按钮文字：`buttonID` → 显示标签。
//!
//! 标题菜单的五个中文标签是**烘在贴图里**的点阵，数据里没有，
//! 所以这张表只对 `ptscr00.rat` 成立（换场景就退回贴图名）。

use crate::modes::router::{self, SaveLoadAction};

use super::DEFAULT_SCENE;

/// 标题菜单五个按钮的显示文字。
///
/// ⚠ **来源是像素，不是数据**：`.rat` 里没有任何文字字段，
/// 这五个中文标签是**烘进 `ptbtn00..04.t32` 的点阵**。
/// 也就是说这张表只对 `ptscr00.rat` 成立，换一张 `.rat` 就没有标签
/// （见 [`label_for`] 的兜底）。文字内容是照 `target/ptscr00_f59.png` 逐字读出的。
const TITLE_BUTTON_LABELS: [&str; 5] = ["新游戏", "从存档载入", "设置", "鉴赏", "退出"];

/// 按钮的显示文字。对标题菜单与存取档界面给人类可读标签，其余场景退回贴图名。
///
/// 见 [`TITLE_BUTTON_LABELS`] 与 `docs/95` §2.2。
pub(super) fn label_for(scene: &str, button_id: i32, texture: &str) -> String {
    if scene.eq_ignore_ascii_case(DEFAULT_SCENE) {
        let idx = button_id - 1;
        if let Some(label) = usize::try_from(idx)
            .ok()
            .and_then(|i| TITLE_BUTTON_LABELS.get(i))
        {
            return format!("{label}（{texture}）");
        }
    }
    if router::is_saveload_scene(scene) {
        if let Some(action) = router::saveload_button_target(button_id) {
            return match action {
                SaveLoadAction::LoadSlot { slot } => {
                    format!(
                        "读档槽 {} · {}（{texture}）",
                        u16::from(slot) + 1,
                        SaveLoadAction::save_filename(slot)
                    )
                }
                SaveLoadAction::SaveSlot { slot } => {
                    format!(
                        "存档槽 {} · {}（{texture}）",
                        u16::from(slot) + 1,
                        SaveLoadAction::save_filename(slot)
                    )
                }
                SaveLoadAction::Return => format!("返回上级（{texture}）"),
            };
        }
    }
    texture.to_owned()
}
