//! `--debug interactive`：开窗画 10 个窗口，键鼠可改画面（旧 `--interactive`
//! / `--hide` / `--by-priority`）。
//!
//! 实现仍在 [`crate::modes::interactive::windowed_interactive`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, order, values, DebugCmd};
use crate::ui_layout::DrawOrder;

/// 解析 `--hide KEY`（可重复）/ `--by-priority`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown("interactive", args, &["--hide"], &["--by-priority"], 0)?;
    Ok(DebugCmd::Interactive {
        hide: values(args, "--hide"),
        order: order(args),
    })
}

/// 执行：与旧 `Action::Interactive` 的分派逐字符相同。
pub(super) fn run(hide: &[String], order: DrawOrder) -> ExitCode {
    crate::modes::interactive::windowed_interactive(hide, order)
}
