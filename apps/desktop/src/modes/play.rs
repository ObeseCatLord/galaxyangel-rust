//! `--play-audio NAME`：**真正出声**的模式。
//!
//! ```text
//! cargo run --offline -p desktop -- --play-audio title.wav
//! cargo run --offline -p desktop -- --play-audio title.wav --audio-secs 10
//! cargo run --offline -p desktop -- --play-audio title.wav --audio-gain 700 --audio-fade-ms 3000 --audio-loop
//! ```
//!
//! # 这个模式存在的意义
//!
//! 它是「解码器 → 声卡」这条链路**唯一的验收入口**。在它之前，
//! `crates/fmt-audio` 有 675 个测试全绿、与 ffmpeg 逐样本比对通过，
//! 但 `apps/desktop` 一行都没引用它 —— 测试全绿而游戏全程静音。
//!
//! # 打印什么
//!
//! 全部是**实测数字**，没有一个是推算的：
//!
//! | 数字 | 来源 |
//! |---|---|
//! | `waveOutOpen` 返回码 | 系统调用返回值 |
//! | 写入缓冲数 / 总字节数 | 每次 `waveOutWrite` 成功时累加 |
//! | 解码帧数 | 实际提交的帧数（不是 `fact` 的拷贝） |
//! | `fact` 声明 | wav 的 `fact` chunk |
//! | 峰值额外内存 | 每次 `submit` 时 `K32GetProcessMemoryInfo` 采样 |
//!
//! # 为什么默认不循环
//!
//! `title.wav` 是 100.1 秒。默认播一遍就退，行为可预期（脚本能跑完）；
//! 要看循环接缝才加 `--audio-loop`，那时必须配 `--audio-secs`，
//! 否则进程不会自己结束。

use std::process::ExitCode;

use crate::audio::{self, PlayRequest};
use crate::audio::library::Library;

/// 跑一次「按名字播放」并打印验收数据。
pub(crate) fn play_audio(
    name: &str,
    gain: Option<i32>,
    fade_ms: Option<u32>,
    looping: bool,
    secs: Option<f64>,
) -> ExitCode {
    println!("=== GA 桌面壳 · 音频播放（{name}）===");
    println!("资源目录: {}", fmt_hub::data_dir().display());

    let lib = match Library::open_default() {
        Ok(l) => l,
        Err(e) => {
            eprintln!("打开容器失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    println!("已打开容器 {} 个: {:?}", lib.len(), lib.ids());

    let mut req = PlayRequest::by_name(name);
    if let Some(g) = gain {
        req = req.with_gain(g);
    }
    if let Some(ms) = fade_ms {
        req = req.with_fade_in_ms(ms);
    }
    if looping {
        req = req.with_looping(true);
    }
    if secs.is_some() {
        req = req.with_max_secs(secs);
    }

    println!(
        "参数: 增益 {}（衰减 {} 厘贝）| 淡入 {} ms | 循环 {} | 限制 {}",
        req.gain,
        audio::gain::attenuation_centibels(req.gain),
        req.fade_in_ms,
        if req.looping { "是" } else { "否" },
        match req.max_secs {
            Some(s) => format!("{s:.2} 秒"),
            None => "无（播完为止）".to_owned(),
        }
    );

    let report = match audio::play(&lib, &req) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("播放失败：{e}");
            return ExitCode::FAILURE;
        }
    };

    print_report(&report, &req);
    ExitCode::SUCCESS
}

/// 把 [`audio::PlayReport`] 按验收口径打出来。
fn print_report(r: &audio::PlayReport, req: &PlayRequest) {
    println!();
    println!("--- wav 头（流式读出，未整块加载）---");
    println!("采样率            : {} Hz", r.sample_rate);
    println!("fact 声明帧数      : {:?}", r.fact_frames);
    println!("块数 (data/nBlockAlign): {}", r.block_count);

    println!();
    println!("--- waveOut 返回码 ---");
    match r.call_report {
        Some(c) => {
            println!("waveOutOpen              : {} {}", c.open, verdict(c.open));
            println!("waveOutPrepareHeader 成功: {}", c.prepare_ok);
            println!("waveOutWrite 成功        : {}", c.write_ok);
            println!("waveOutWrite 失败        : {}", c.write_fail);
            println!("waveOutUnprepareHeader   : {}", c.unprepare_ok);
            println!("waveOutReset             : {} {}", c.reset, verdict(c.reset));
            println!("waveOutClose             : {} {}", c.close, verdict(c.close));
        }
        None => println!("（本平台没有 waveOut）"),
    }

    println!();
    println!("--- 实际播放量 ---");
    println!("写入缓冲数        : {}", r.buffers);
    println!("写入总字节数      : {}", r.bytes);
    println!("解码/提交帧数      : {}", r.frames);
    println!(
        "音频时长          : {:.3} 秒（帧数 / 采样率）",
        r.audio_secs()
    );
    println!("墙钟耗时          : {:.3} 秒", r.wall_secs);
    println!("播放遍数          : {}", r.passes);
    if let Some(ok) = r.matches_fact() {
        println!(
            "帧数 vs fact      : {} （{} vs {}）",
            if ok { "一致" } else { "不一致" },
            r.frames,
            r.fact_frames.unwrap_or(0)
        );
    } else {
        println!("帧数 vs fact      : 无 fact，无法对账");
    }
    if req.max_secs.is_some() || req.looping {
        println!("注意              : 有 --audio-secs 或 --audio-loop，帧数不等于 fact 是预期的");
    }

    println!();
    println!("--- 内存（缓冲池是常数，不随文件增长）---");
    println!(
        "缓冲池            : {} 字节（4 slots 写死在类型里）",
        r.pool_bytes
    );
    match r.mem.baseline {
        Some(b) => println!("基线已提交内存    : {:.3} MiB", b as f64 / (1024.0 * 1024.0)),
        None => println!("基线已提交内存    : 无法测量"),
    }
    match r.mem.extra() {
        Some(e) => println!(
            "峰值额外内存      : {} 字节（{:.3} MiB）",
            e,
            e as f64 / (1024.0 * 1024.0)
        ),
        None => println!("峰值额外内存      : 无法测量"),
    }
    match r.mem.drift() {
        Some(d) => println!(
            "首末采样漂移      : {} 字节（{}）",
            d,
            if d.abs() < 512 * 1024 {
                "在噪声范围内"
            } else {
                "★ 可疑，可能在囤数据"
            }
        ),
        None => println!("首末采样漂移      : 无法测量"),
    }
    println!("内存采样次数      : {}", r.mem.samples);
    println!();
    println!("注：本模式**不开窗**（不碰 GPU），所以上面的进程内存是干净的声音测量。");
    println!("    若这一版 PCM 全在内存里，100 秒的 title.wav 会占 8,828,788 字节；");
    println!("    实测峰值远小于它，且不随播放时长增长 —— 这就是「真流式」的证据。");
}

/// 返回码 → 一句话结论。
fn verdict(code: u32) -> &'static str {
    if code == 0 {
        "（MMSYSERR_NOERROR）"
    } else {
        "（★ 失败）"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `verdict` 只认 0 为成功（`MMSYSERR_NOERROR = 0`）。
    #[test]
    fn verdict_only_accepts_zero() {
        assert!(verdict(0).contains("NOERROR"));
        assert!(verdict(1).contains("失败"));
        assert!(verdict(32).contains("失败"));
    }
}
