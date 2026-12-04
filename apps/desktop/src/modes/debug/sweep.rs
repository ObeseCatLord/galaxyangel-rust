//! `--debug sweep [--limit N] [--verbose]`：批量跑含台词的脚本，统计剧情完成度
//! （旧 `--sweep` / `--limit` / `--verbose`）。
//!
//! 实现仍在 [`crate::modes::sweep::sweep`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, present, value, DebugCmd};

/// 解析 `--limit N` / `--verbose`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown("sweep", args, &["--limit"], &["--verbose"], 0)?;

    // `--limit N`：解析失败报错而不是静默忽略（理由同 --tick/--route：
    // 一个打错的数字会让批量统计悄悄只跑一部分，而百分比看起来仍然"正常"）。
    let limit = match value(args, "--limit")? {
        Some(raw) => match raw.parse::<usize>() {
            Ok(v) => Some(v),
            Err(_) => return Err(format!("--limit 需要一个正整数，拿到的是 {raw:?}")),
        },
        None => None,
    };

    Ok(DebugCmd::Sweep {
        limit,
        verbose: present(args, "--verbose"),
    })
}

/// 执行：与旧 `Action::Sweep` 的分派逐字符相同。
pub(super) fn run(limit: Option<usize>, verbose: bool) -> ExitCode {
    crate::modes::sweep::sweep(limit, verbose)
}
