//! `--debug title`：开窗画一张 `.rat` 场景（旧 `--title` / `--scene` / `--tick` / `--play`）。
//!
//! 实现仍在 [`crate::modes::title::windowed_title`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{present, scan, value, DebugCmd};

/// 解析 `--scene NAME` / `--tick N` / `--play`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    scan("title", args, &["--scene", "--tick"], &["--play"], 0)?;

    let scene = value(args, "--scene")?;

    // `--tick N`：解析失败时**报错而不是静默忽略**：
    // 一个打错的 tick 会让画面停在淡入中途，而「少按钮」看起来太像解析 bug。
    // 错误文案与统一入口之前逐字相同（只是前缀多了 `--debug title`）。
    let tick = match value(args, "--tick")? {
        Some(raw) => match raw.parse::<u32>() {
            Ok(v) => Some(v),
            Err(_) => {
                return Err(format!("--tick 需要一个非负整数（tick 数），拿到的是 {raw:?}"));
            }
        },
        None => None,
    };

    let play = present(args, "--play");

    // `--play` 是 `--title` 专属的开关（别的子命令没有这个开关），这里不额外限制：
    // 与旧 CLI 一致 —— 旧 CLI 也不校验「--play 只能配 --title」。
    Ok(DebugCmd::Title { scene, tick, play })
}

/// 执行：直接调用迁移前 `main.rs` 里那一条分派。
///
/// # 为什么这里只要退出码
///
/// `--debug title` 是**调试入口**，用途是「开窗看一眼某张 `.rat`」，
/// 不是玩家入口。它上面没有任何「新游戏 → ADV」的衔接 ——
/// 真按了按钮 1 也应该只是关窗，而不是莫名其妙开始播剧情。
///
/// 所以这里把 [`TitleOutcome`] 直接折成退出码；`NewGame` 也当成功
/// （它确实成功关窗了），但**不**接着跑 ADV。
pub(super) fn run(scene: Option<String>, tick: Option<u32>, play: bool) -> ExitCode {
    crate::modes::title::windowed_title(scene.as_deref(), tick, play, None).exit_code()
}
