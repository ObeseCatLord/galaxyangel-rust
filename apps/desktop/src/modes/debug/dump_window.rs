//! `--debug dump-window KEY`：把单个 UI 窗口导出成 PNG（旧 `--dump-window KEY`）。
//!
//! 实现仍在 [`crate::modes::dump::dump_window`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, DebugCmd};

/// 解析 `KEY`（位置参数）。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown("dump-window", args, &[], &[], 1)?;
    match args.iter().find(|a| !a.starts_with('-')) {
        Some(key) => Ok(DebugCmd::DumpWindow(key.clone())),
        // 报错文案与旧 CLI 一致（前缀补上新的入口名）。
        None => Err("--debug dump-window 需要一个窗口键，例如 BS_WIN".to_owned()),
    }
}

/// 执行：与旧 `Action::DumpWindow` 的分派逐字符相同。
pub(super) fn run(key: &str) -> ExitCode {
    crate::modes::dump::dump_window(key)
}
