//! `--debug windows`（别名 `ui`）：开窗画 10 个 ADV 窗口（旧 `--ui` /
//! `--hide` / `--by-priority`）。
//!
//! 实现仍在 [`crate::modes::ui::windowed_ui`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, order, values, DebugCmd};
use crate::ui_layout::DrawOrder;

/// 解析 `--hide KEY`（可重复）/ `--by-priority`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown(
        "windows",
        args,
        &["--hide"],
        &["--by-priority"],
        0,
    )?;
    Ok(DebugCmd::Windows {
        hide: values(args, "--hide"),
        order: order(args),
    })
}

/// 执行：与旧 `Action::Ui` 的分派逐字符相同。
pub(super) fn run(hide: &[String], order: DrawOrder) -> ExitCode {
    crate::modes::ui::windowed_ui(hide, order)
}
