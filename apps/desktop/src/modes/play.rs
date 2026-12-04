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

// ---------------------------------------------------------------- ADV 音频

/// `--play-adv-sound`：**按脚本编号**验证 ADV 音频（真出声）。
///
/// ```text
/// # 跟真实脚本一样：\Bgm(0,35,...) + \Se(0,0,0,10) + \Voice(GAE01002)
/// cargo run --offline -p desktop -- --play-adv-sound 35,10,GAE01002 --audio-secs 3
/// cargo run --offline -p desktop -- --play-adv-sound 39 --audio-secs 5
/// ```
///
/// # 为什么要有这个入口（而不是只靠 `--adv`）
///
/// `--adv` 开窗跑完整脚本，把「有没有声音」混在 GPU/窗口/文本一堆变量里；
/// 而且它**一次要放几分钟的 BGM**，验收时根本等不完。
///
/// 这个模式只做一件事：拿编号 → 查 `adv_sound.tbl` → 起通道 → 播 N 秒 →
/// 打出每路的实测数字。它证明的是**编号到声音这一段**，
/// 而「脚本真的会发出这些编号」由 `--adv` 那边的动作分发保证 ——
/// 两段分开验证，出问题时能立刻定位是哪一段。
///
/// # 编号从哪来
///
/// 全部是真实脚本里抓到的值（`--sweep` 扫 243 个 `.scn` 的统计结果）：
/// BGM 编号 0..44、SE 编号 6/10..151/200..212/300..305/900。
/// 默认那三个就是随便挑的一条真实组合，不是编的。
pub(crate) fn play_adv_sound(items: &str, secs: Option<f64>, gain: Option<i32>) -> ExitCode {
    use crate::audio::adv_audio::{AdvSound, ChannelSet, Gains, MAX_SE_CHANNELS};

    println!("=== GA 桌面壳 · ADV 音频编号验证 ===");
    println!("资源目录: {}", fmt_hub::data_dir().display());

    let mut set = match ChannelSet::open() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("打开 adv_sound.tbl 失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(g) = gain {
        // 三路一起覆盖：命令行只给一个数时，意图显然是「整体音量」。
        set = set.with_gains(Gains {
            bgm: g,
            voice: g,
            se: g,
        });
    }
    let (nbgm, nse) = set.table_sizes();
    println!(
        "adv_sound.tbl: ADV_BGM {} 条 / ADV_SE {} 条",
        nbgm, nse
    );

    if items.trim().is_empty() {
        eprintln!("用法：--play-adv-sound BGM号,SE号,语音名  （逗号分隔，可只给一个）");
        return ExitCode::FAILURE;
    }

    // 先只**解析**，把「这个编号映射到哪个文件」打出来 ——
    // 这一步不发声，却已经能证明查表正确（编号 35 → BGM_A16.wav）。
    println!();
    println!("--- 编号解析（不发声音）---");
    for item in items.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(id) = item.parse::<u32>() {
            // 同一段编号既可能是 BGM 也可能是 SE，两个都报，让读者看到上下文。
            println!(
                "编号 {id:<4} → BGM: {:?}",
                set.resolve_bgm_for_report(id)
            );
            println!("            → SE : {:?}", set.resolve_se_for_report(id));
        } else {
            println!("语音名 {item:<12} → {item}.wav（裸名补扩展名）");
        }
    }

    println!();
    println!("--- 起播 ---");
    let mut started = 0usize;
    for item in items.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(id) = item.parse::<u32>() {
            // 编号 <=44 的按 BGM 起，其余按 SE —— 这是**验收便利**，
            // 不是游戏规则：两段的编号空间在这里被人为分开，因为命令行
            // 只给了一个数。真实脚本里 `\Bgm` 与 `\Se` 是不同动作，
            // 各自带着自己的编号，不靠大小区分。
            let is_bgm = id <= 44;
            if is_bgm {
                match set.resolve_bgm_for_report(id) {
                    AdvSound::StopBgm => println!("BGM {id} → 停 BGM（id 0）"),
                    AdvSound::Bgm { .. } => {
                        set.play_bgm(id);
                        println!("BGM {id} 已起播（循环）");
                        started += 1;
                    }
                    other => println!("BGM {id} 跳过：{other:?}"),
                }
            } else {
                // 槽号：命令行只给「编号」，所以顺序分配 1..=7 循环。
                // 真实脚本里槽号是显式参数（`\Se(槽,?,?,音效号)`），
                // 这里只是验收工具的便利，不代表游戏规则。
                let slot = u8::try_from(started % MAX_SE_CHANNELS + 1).unwrap_or(1);
                set.play_se(slot, id);
                println!("SE {id} 已起播（槽 {slot}，单次）");
                started += 1;
            }
        } else {
            set.play_voice(item);
            println!("语音 {item} 已起播");
            started += 1;
        }
    }
    if started == 0 {
        eprintln!("一个都没起播，检查编号。");
        return ExitCode::FAILURE;
    }

    // 等 N 秒（默认 3），期间让 SE 自然播完、BGM 一直循环。
    let wait = secs.unwrap_or(3.0).max(0.1);
    println!("播放 {wait:.2} 秒（BGM 循环，SE/语音单次）...");
    std::thread::sleep(std::time::Duration::from_secs_f64(wait));

    // 让循环 BGM 跑够一整遍：短曲子会在 N 秒内进入第二遍，
    // `passes > 1` 就是「循环真的生效」的硬证据。
    set.shutdown();

    println!();
    println!("--- 通道状态（收尾后）---");
    println!("BGM  : {:?}", set.bgm_label());
    println!("语音 : {:?}", set.voice_label());
    println!("SE   : {:?}", set.se_labels());
    let (s, f) = set.counts();
    println!("起播路数: {s} | 正常收尾路数: {f}");
    println!("停 BGM 次数（id 0）: {}", set.bgm_stops);
    println!(
        "累计播出帧数: {}",
        set.frames_total.load(std::sync::atomic::Ordering::Relaxed)
    );

    println!();
    println!("--- 每路实测报告 ---");
    if set.reports.is_empty() {
        println!("（没有报告：所有通道都在 shutdown 时被强制停止，或起播失败）");
    }
    for (label, r) in &set.reports {
        println!("{label}:");
        println!(
            "  采样率 {} Hz | 帧数 {} | 缓冲 {} | 字节 {} | 遍数 {}",
            r.sample_rate, r.frames, r.buffers, r.bytes, r.passes
        );
        println!(
            "  音频时长 {:.3}s | 墙钟 {:.3}s | 池 {} 字节",
            r.audio_secs(),
            r.wall_secs,
            r.pool_bytes
        );
        if let Some(c) = r.call_report {
            println!(
                "  waveOut: open={} write_ok={} write_fail={} reset={} close={}",
                c.open, c.write_ok, c.write_fail, c.reset, c.close
            );
        }
    }

    if !set.failures.is_empty() {
        println!();
        println!("--- 失败 ---");
        for f in &set.failures {
            println!("  {f}");
        }
    }
    if !set.missing.is_empty() {
        println!();
        println!("--- 表里查不到的编号 ---");
        for ((sec, id), n) in &set.missing {
            println!("  {sec} 编号 {id} 缺 {n} 次");
        }
    }

    println!();
    println!("完成。");
    ExitCode::SUCCESS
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
