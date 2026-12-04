//! `--debug play-audio NAME`：把容器里的 wav 真正播出来（旧 `--play-audio NAME`
//! 及其 `--audio-*` 伴生开关）。
//!
//! 实现仍在 [`crate::modes::play::play_audio`]，本文件只做参数搬运。

use std::process::ExitCode;

use super::{check_no_unknown, present, value, DebugCmd};

/// 解析 `NAME` 与 `--audio-*` 四个开关。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    check_no_unknown(
        "play-audio",
        args,
        &["--audio-gain", "--audio-fade-ms", "--audio-secs"],
        &["--audio-loop"],
        1,
    )?;

    // `NAME`：要播的资源名。
    //
    // 解析失败时报错而不是静默忽略（同 --tick/--route 的理由：一个打错的名字会走
    // 「找不到资源 → 播失败」的正常错误路径，看起来像「这个文件本来就不存在」
    // 而不是「参数写错了」）。
    let Some(name) = args.iter().find(|a| !a.starts_with('-')).cloned() else {
        return Err(
            "--debug play-audio 需要一个资源名，例如 --debug play-audio title.wav".to_owned(),
        );
    };

    // `--audio-gain N`：原版 SetVolume 的增益语义（数值越大越响，0 = 满）。
    let gain = match value(args, "--audio-gain")? {
        Some(raw) => Some(parse_i32("--audio-gain", &raw)?),
        None => None,
    };

    // `--audio-fade-ms N`：sin() 淡入时长。
    let fade_ms = match value(args, "--audio-fade-ms")? {
        Some(raw) => {
            let v = parse_i32("--audio-fade-ms", &raw)?;
            if v < 0 {
                return Err(format!("--audio-fade-ms 不能是负数，拿到的是 {v}"));
            }
            Some(v as u32)
        }
        None => None,
    };

    let looping = present(args, "--audio-loop");

    // `--audio-secs F`：只播 F 秒后退出。必须大于 0 —— 0 会让「播 0 秒」变成
    // 「立刻返回」，看起来像播放失败。
    let secs = match value(args, "--audio-secs")? {
        Some(raw) => match raw.parse::<f64>() {
            Ok(v) if v > 0.0 => Some(v),
            Ok(v) => return Err(format!("--audio-secs 必须大于 0，拿到的是 {v}")),
            Err(_) => {
                return Err(format!(
                    "--audio-secs 需要一个正的小数秒数，拿到的是 {raw:?}"
                ));
            }
        },
        None => None,
    };

    Ok(DebugCmd::PlayAudio {
        name,
        gain,
        fade_ms,
        looping,
        secs,
    })
}

/// `--flag N` 形式的整数解析（错误文案与旧 `parse_i32_arg` 一致）。
fn parse_i32(flag: &str, raw: &str) -> Result<i32, String> {
    raw.parse::<i32>()
        .map_err(|_| format!("{flag} 需要一个整数，拿到的是 {raw:?}"))
}

/// 执行：与旧 `Action::PlayAudio` 的分派逐字符相同。
pub(super) fn run(
    name: &str,
    gain: Option<i32>,
    fade_ms: Option<u32>,
    looping: bool,
    secs: Option<f64>,
) -> ExitCode {
    crate::modes::play::play_audio(name, gain, fade_ms, looping, secs)
}
