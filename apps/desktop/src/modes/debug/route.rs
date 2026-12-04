//! `--debug route N`：不开窗，只查「标题菜单按第 N 个按钮会去哪」（旧 `--route N`）。
//!
//! 实现仍在 [`crate::modes::title::print_route`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, DebugCmd};

/// 解析 `N`（位置参数）。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    // `route` 没有自己的开关，只收一个位置参数（按钮号）。
    check_no_unknown("route", args, &[], &[], 1)?;
    let Some(raw) = positional(args) else {
        return Err("--debug route 需要一个整数按钮号（1..5）".to_owned());
    };
    // 解析失败时报错（同 --tick 的理由：打错的按钮号会打印一条「没有这个按钮」的
    // 正常路径，看起来像功能没问题）。
    match raw.parse::<i32>() {
        Ok(v) => Ok(DebugCmd::Route(v)),
        Err(_) => Err(format!(
            "--route 需要一个整数按钮号（1..5），拿到的是 {raw:?}"
        )),
    }
}

/// 取第一个不以 `-` 开头的 token —— 这条命令唯一的位置参数就是它。
fn positional(args: &[String]) -> Option<String> {
    args.iter().find(|a| !a.starts_with('-')).cloned()
}

/// 执行。按钮号越界时 `print_route` 返回 FAILURE 并打印实测区间（行为未变）。
pub(super) fn run(button: i32) -> ExitCode {
    crate::modes::title::print_route(button)
}
