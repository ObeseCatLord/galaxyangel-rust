//! `--debug headless [--ui] [--by-priority]`：不开窗，只验「容器 → 解码 → 尺寸」
//! 这条链（旧 `--headless` / `--ui` / `--by-priority`）。
//!
//! 实现仍在 [`crate::modes::headless::headless`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, order, present, DebugCmd};
use crate::ui_layout::DrawOrder;

/// 解析 `--ui` / `--by-priority`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown("headless", args, &[], &["--ui", "--by-priority"], 0)?;
    Ok(DebugCmd::Headless {
        // 旧 CLI 里 `--ui` 是全局 bool，`--headless --ui` 才走 10 窗口那条路。
        ui: present(args, "--ui"),
        order: order(args),
    })
}

/// 执行：与旧 `Action::Headless` 的分派逐字符相同。
pub(super) fn run(ui: bool, order: DrawOrder) -> ExitCode {
    crate::modes::headless::headless(ui, order)
}
