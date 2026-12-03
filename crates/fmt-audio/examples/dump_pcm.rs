//! 临时对账工具：把 `title.wav` 解出的单声道 PCM 按 s16le 写到 stdout，
//! 用来和系统解码器（ffmpeg）逐样本比对。
//!
//! **不是产品代码**：只在分析阶段用，确认解码器正确后即可删除。
//! 用法：`cargo run --offline -p fmt-audio --example dump_pcm -- title.wav > out.raw`

use std::io::Write;

use fmt_hub::HubArchive;
use nametable::filehash;

fn main() {
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "title.wav".into());
    let dir = fmt_hub::data_dir();
    let arch = HubArchive::open(&dir, 10).expect("打不开 gadat010.pak");
    let entry = arch
        .find_by_hash(filehash(&name))
        .unwrap_or_else(|| panic!("容器里没有 {name}"));
    let wav = arch.read_all(entry).expect("读容器失败");

    let (info, pcm) = fmt_audio::decode_all_mono(&wav).expect("解码失败");
    eprintln!(
        "{name}: sr={} ch={} fact={:?} -> {} 样本",
        info.format.sample_rate,
        info.format.channels,
        info.fact_samples,
        pcm.len()
    );

    let mut out = std::io::stdout().lock();
    let mut buf = Vec::with_capacity(pcm.len() * 2);
    for s in &pcm {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    out.write_all(&buf).unwrap();
}
