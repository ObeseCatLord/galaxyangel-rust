//! 真实数据回归：MS ADPCM（`wFormatTag = 2`）从真容器解到真 PCM。
//!
//! # 为什么必须有这个测试
//!
//! 单元测试用的是自己造的字节，**证明不了解码器对真实数据是对的**。
//! 而 MS ADPCM 是本作**语音 100% + 音效 89/97** 的格式 —— 这条链一断，
//! 游戏里一句台词都放不出来。
//!
//! # 这里的数字是怎么来的（全部独立验证过）
//!
//! 每个断言值都同时满足两条来源，任一条都能单独发现错误：
//!
//! 1. **ffmpeg 逐样本对拍**：用 `ffmpeg -i pipe:0 -f s16le` 解同一个 wav，
//!    与本 crate 的解码结果逐样本比较，4 个文件的**最大绝对差 = 0**
//!    （即逐字节完全一致）。
//! 2. **结构自洽**：`fact`（声明总样本数）vs 块容量
//!    （`块数 × wSamplesPerBlock` 加上不满整块的余量）——
//!    真实文件里两者经常差几个到几百个，这正是「最后一块带编码器填充」
//!    的表现，也是解码器必须按 `fact` 截断的原因（见 [`EXPECTED`] 的 `cap` 列）。
//!
//! # 数据目录不存在时
//!
//! 直接 `return`（跳过）。项目里所有真实数据测试都是这个约定，
//! 因为 CI 上不会有 `D:\ga\Dat`。

use std::io::{Read, Write};

use fmt_audio::{msadpcm, riff};
use fmt_hub::HubArchive;

/// 4 个必测样本：2 个 `ADV_SE`（22050Hz）+ 2 个语音（44100Hz）。
///
/// `fact` / `cap` / `expected` 三列都是**实测值**：
///
/// | 文件 | 容器 | fact | cap（块容量） | 解出 |
/// |---|---|---:|---:|---:|
/// | 语音 `gae01002.wav` | gadat011 | 355040 | 355040 | 355040 |
/// | 语音 `ga101003.wav` | gadat011 | 1795779 | 1795778 | 1795778 |
/// | `ADV_SE` #4 | gadat012 | 7615 | 8096 | 7615 |
/// | `ADV_SE` #0 | gadat012 | 28139 | 28336 | 28139 |
///
/// 第 2 行那 `fact = cap + 1` 是**真实存在的**：`ga101003.wav` 的 `fact`
/// 比物理容量多 1。这种情况只能解出 `cap` 个 —— ffmpeg 也停在 1795778。
/// 所以断言用的是 `min(fact, cap)`，而不是无条件信 `fact`。
///
/// 第 3、4 行是 `fact < cap`：多出来的是最后一块里编码器的填充，
/// 必须按 `fact` 截掉（与 `docs/38` §6.2 和 IMA 那条路径的策略一致）。
const EXPECTED: &[Sample] = &[
    Sample {
        label: "语音 gae01002.wav",
        pak_id: 11,
        hash: 0x9C67_95CC,
        sample_rate: 44100,
        block_align: 1024,
        samples_per_block: 2036,
        fact: 355_040,
        cap: 355_040,
    },
    Sample {
        label: "语音 ga101003.wav",
        pak_id: 11,
        hash: 0x69A0_5E33,
        sample_rate: 44100,
        block_align: 1024,
        samples_per_block: 2036,
        fact: 1_795_779,
        cap: 1_795_778,
    },
    Sample {
        label: "ADV_SE #4",
        pak_id: 12,
        hash: 0xD614_A56A,
        sample_rate: 22050,
        block_align: 512,
        samples_per_block: 1012,
        fact: 7615,
        cap: 8096,
    },
    Sample {
        label: "ADV_SE #0",
        pak_id: 12,
        hash: 0x1F5F_2371,
        sample_rate: 22050,
        block_align: 512,
        samples_per_block: 1012,
        fact: 28_139,
        cap: 28_336,
    },
];

/// 一个期望样本的全部实测参数。
struct Sample {
    label: &'static str,
    pak_id: u32,
    hash: u32,
    sample_rate: u32,
    block_align: u16,
    samples_per_block: u16,
    fact: u32,
    cap: u32,
}

/// 数据目录不存在就跳过（CI 上没有游戏数据）。
fn skip_if_no_data() -> Option<std::path::PathBuf> {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        eprintln!("跳过：{} 不存在", dir.display());
        return None;
    }
    Some(dir)
}

/// 从容器里读出整个 wav 的字节。**只在测试里整块读**，播放路径是流式的。
fn read_entry(dir: &std::path::Path, pak_id: u32, hash: u32) -> Option<Vec<u8>> {
    let arch = match HubArchive::open(dir, pak_id) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("跳过：打不开 gadat{pak_id:03}.pak（{e}）");
            return None;
        }
    };
    let entry = arch.find_by_hash(hash)?;
    Some(arch.read_all(entry).expect("容器读取失败"))
}

/// 把整个 `data` 解成单声道 PCM（走**生产路径** `BlockReader`，不是特殊测试路径）。
fn decode_streamed(wav: &[u8], info: riff::WavInfo) -> Vec<i16> {
    // `riff::parse` 已经把 data_len 按「传入缓冲剩余量」夹过了，这里整块传入，
    // 所以 data_len 就是真实载荷长度（与 `apps/desktop/.../source.rs` 的修正等价）。
    let data = &wav[info.data_offset..info.data_offset + info.data_len];
    let mut br = fmt_audio::BlockReader::new(data, info).expect("应能构造 BlockReader");
    let mut out = Vec::new();
    while let Some(chunk) = br.next_chunk().expect("解码失败") {
        out.extend_from_slice(&chunk);
    }
    out
}

/// **核心断言**：4 个真实文件都能解，且样本数 = `min(fact, 块容量)`。
///
/// 这条同时钉住三件事：
/// 1. tag 2 真的被分发到 [`msadpcm`]（不是报 `UnsupportedFormat`）；
/// 2. 块参数（`ba`/`spb`/声道）解析正确 —— 错了 `BlockReader` 会直接报错；
/// 3. 截断策略与 ffmpeg 一致（ffmpeg 解出的是 `cap`，我们按 `fact` 截）。
#[test]
fn real_ms_adpcm_files_decode_to_expected_lengths() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    let mut checked = 0usize;

    for s in EXPECTED {
        let Some(wav) = read_entry(&dir, s.pak_id, s.hash) else {
            eprintln!("跳过 {}：容器 gadat{:03}.pak 里没有它", s.label, s.pak_id);
            continue;
        };
        let info = riff::parse(&wav).expect("应是合法 RIFF/WAVE");

        // ── 1) 格式字段必须与实测一致
        assert_eq!(
            info.format.format_tag, 2,
            "{} 应是 MS ADPCM（tag 2）；若变了，整个解码器都要重新评估",
            s.label
        );
        assert!(info.format.is_ms_adpcm());
        assert!(!info.format.is_ima_adpcm());
        assert_eq!(info.format.channels, 1, "{} 实测单声道", s.label);
        assert_eq!(info.format.sample_rate, s.sample_rate, "{}", s.label);
        assert_eq!(info.format.block_align, s.block_align, "{}", s.label);
        assert_eq!(
            info.format.samples_per_block, s.samples_per_block,
            "{} 的 wSamplesPerBlock 必须与实测一致",
            s.label
        );
        assert_eq!(info.format.bits_per_sample, 4, "ADPCM nibble 位深是 4");

        // ── 2) 块参数自洽（用文件的声明值构造，公式只作自检）
        let layout = msadpcm::MsAdpcmLayout::new(
            info.format.channels,
            info.format.block_align,
            info.format.samples_per_block,
        )
        .expect("块参数应与 wav 声明自洽");
        assert_eq!(layout.samples_per_block, s.samples_per_block);

        // ── 3) ★ 文件自带系数表，且与标准表**逐项相同**（本作实测 12872/12872）
        //
        // 这条不是「顺便验一下」：`wNumCoef` 读错偏移会让系数表变成垃圾，
        // 而垃圾系数解出的音频**长度照样对**，只是内容全错 —— 必须有断言。
        assert_eq!(
            info.format.num_coef, 7,
            "{} 的 wNumCoef 实测是 7",
            s.label
        );
        assert_eq!(
            info.format.coef_slice(),
            &msadpcm::STANDARD_COEFS[..],
            "{} 文件自带的系数表应等于标准表",
            s.label
        );

        // ── 4) ★ 样本数 = min(fact, 容量)
        let fact = info.fact_samples.expect("本作 wav 都带 fact");
        assert_eq!(fact, s.fact, "{} 的 fact 实测值", s.label);
        let expect_len = usize::try_from(fact.min(s.cap)).expect("样本数能放进 usize");

        let pcm = decode_streamed(&wav, info);
        assert_eq!(
            pcm.len(),
            expect_len,
            "{} 解出 {} 个样本，期望 min(fact={}, cap={}) = {}",
            s.label,
            pcm.len(),
            s.fact,
            s.cap,
            expect_len
        );

        // ── 5) 解出来的必须是**声音**，不是常数/噪音
        let nonzero = pcm.iter().filter(|&&x| x != 0).count();
        assert!(
            nonzero > pcm.len() / 10,
            "{}: 非零样本只有 {nonzero}/{}，像是静音 —— 块头偏移可能错了",
            s.label,
            pcm.len()
        );
        let crossings = pcm
            .windows(2)
            .filter(|w| (w[0] >= 0) != (w[1] >= 0))
            .count();
        assert!(
            crossings > 10,
            "{}: 零交叉只有 {crossings} 次，不像是音频波形",
            s.label
        );
        let peak = pcm.iter().map(|&x| i32::from(x).abs()).max().unwrap_or(0);
        let at_full_scale = pcm.iter().filter(|&&x| i32::from(x).abs() >= 32000).count();
        eprintln!(
            "{}: {} 样本（fact={} cap={}）| 采样率 {} | 时长 {:.3}s | \
             非零 {nonzero} | 零交叉 {crossings} | 峰值 {peak} | 贴顶 {at_full_scale}",
            s.label,
            pcm.len(),
            s.fact,
            s.cap,
            s.sample_rate,
            pcm.len() as f64 / f64::from(s.sample_rate)
        );
        assert!(
            at_full_scale < pcm.len() / 100,
            "{}: 有 {at_full_scale} 个样本贴在满刻度，像是溢出/回绕",
            s.label
        );
        checked += 1;
    }

    assert!(checked >= 4, "应至少验证 4 个真实文件，实际 {checked}");
}

/// 流式（逐块）与一次性解码必须**逐样本相同**。
///
/// # 为什么这条单独存在
///
/// 播放走的是流式路径（`BlockReader::next_chunk` 一块一块取）。
/// 它与批量路径一分叉，就会出现「测试通过但放出来是噪音」。
/// `crates/fmt-audio/examples/dump_pcm_any.rs` 走的就是流式路径，
/// 它的输出已与 ffmpeg 逐样本比对过（maxdiff = 0）—— 这条测试把那个
/// 比对结果的**等价性**钉在 CI 里（不依赖 ffmpeg 可执行文件存在）。
#[test]
fn streaming_matches_batch_on_ms_adpcm() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    for s in EXPECTED {
        let Some(wav) = read_entry(&dir, s.pak_id, s.hash) else {
            continue;
        };
        let info = riff::parse(&wav).unwrap();

        let streamed = decode_streamed(&wav, info);
        let (_i, batch) = fmt_audio::decode_all_mono(&wav).expect("批量解码失败");
        assert_eq!(
            streamed.len(),
            batch.len(),
            "{}: 流式与批量样本数不一致",
            s.label
        );
        assert!(
            streamed == batch,
            "{}: 流式与批量解码结果不一致 —— 播放路径与验收路径分叉了",
            s.label
        );
    }
}

/// **奇数长度 `data` chunk 的填充字节不能被当成音频**（真实数据暴露的 bug）。
///
/// # 这个 bug 长什么样
///
/// RIFF 规定奇数长度的 chunk 后面补 1 字节填充。`ga101003.wav` 的
/// `data` 的 `ckSize` 就是 **903187（奇数）**，文件里那个填充字节排在
/// `data` 之后。早期实现「读到流结束为止」，于是最后一块多读了 1 个字节
/// → 多出 2 个 nibble → **多解 1 个样本**：
///
/// | | 样本数 |
/// |---|---:|
/// | `fact` 声明 | 1795779 |
/// | 块容量（真值，ffmpeg 也这么解） | 1795778 |
/// | 不记账的实现 | 1795778 + 1 = 1795779 |
///
/// 巧的是它刚好等于 `fact`，所以「样本数 == fact」这条断言**不会报错** ——
/// 这就是为什么要在这里显式钉住「多出来的填充字节不参与解码」。
#[test]
fn odd_data_chunk_padding_is_not_decoded() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    // ga101003.wav：data ckSize 是奇数，且 fact = cap + 1
    let Some(wav) = read_entry(&dir, 11, 0x69A0_5E33) else {
        return;
    };
    let info = riff::parse(&wav).unwrap();
    let declared = {
        let at = info.data_offset - 4;
        u32::from_le_bytes([wav[at], wav[at + 1], wav[at + 2], wav[at + 3]])
    };
    assert_eq!(
        declared % 2,
        1,
        "这条测试的前提是 data 声明长度为奇数（实测 903187）"
    );
    assert_eq!(
        declared as usize,
        info.data_len,
        "data_len 应等于声明长度（载荷没被容器截断）"
    );

    // 解码结果必须**不是** fact(1795779)，而是块容量的 1795778
    let pcm = decode_streamed(&wav, info);
    assert_eq!(
        pcm.len(),
        1_795_778,
        "填充字节被当成音频了：应解出块容量 1795778，而不是 fact 的 1795779"
    );
    // 整块容量核算：882 个满块 × 2036 + 最后一块 19 字节的余量
    // 最后一块的样本数 = 2（块头自带）+ (19 - 7) 字节 × 2 nibble = 26
    let full = info.data_len / usize::from(info.format.block_align);
    let rem = info.data_len % usize::from(info.format.block_align);
    let header = msadpcm::MsAdpcmLayout::new(
        info.format.channels,
        info.format.block_align,
        info.format.samples_per_block,
    )
    .unwrap()
    .header_len();
    let cap = full * usize::from(info.format.samples_per_block)
        + if rem > header {
            2 + (rem - header) * 2 / usize::from(info.format.channels)
        } else {
            0
        };
    assert_eq!(cap, 1_795_778, "按字节数算出的块容量");
    assert_eq!(pcm.len(), cap, "解出的样本数必须等于块容量");
}

/// 播放路径的**真流式**读取也要能解（不看 `fact`、只看块容量）。
///
/// 关掉 `fact` 截断之后，解出的必须是**整块容量**，与 ffmpeg 的样本数
/// 完全一致。这条把「ffmpeg 对拍里 Rust 数 == ffmpeg 数」这个结论
/// 在 CI 里固定下来（不依赖 ffmpeg 可执行文件）。
#[test]
fn without_fact_decodes_full_block_capacity() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    for s in EXPECTED {
        let Some(wav) = read_entry(&dir, s.pak_id, s.hash) else {
            continue;
        };
        let mut info = riff::parse(&wav).unwrap();
        // 抹掉 fact：此时解码器只能靠「读到 data 结束」，解出的就是块容量。
        info.fact_samples = None;

        let pcm = decode_streamed(&wav, info);
        assert_eq!(
            pcm.len() as u32,
            s.cap,
            "{}: 无 fact 时解出的样本数应等于块容量 {}（ffmpeg 也是这个数）",
            s.label,
            s.cap
        );
    }
}

/// 通过 `AssetSource` trait 读也算一遍（证明不依赖 `read_all` 的特权路径）。
///
/// 项目铁律是「不许把整个文件解压进内存」。虽然测试里整块读是可接受的，
/// 但**至少有一条**要走和播放层一样的 `open_reader` 流式路径，
/// 否则「顺序读一条流」这件事从来没被真实数据验证过。
#[test]
fn decodes_through_streaming_asset_source() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    let arch = match HubArchive::open(&dir, 12) {
        Ok(a) => a,
        Err(_) => return,
    };
    let Some(entry) = arch.find_by_hash(0xD614_A56A) else {
        return;
    };

    // 先读头（只读前缀，不是整块）
    let mut head = Vec::new();
    {
        let mut r = arch.open_reader(entry).expect("打不开条目");
        let mut buf = [0u8; 512];
        let n = r.read(&mut buf).unwrap();
        head.extend_from_slice(&buf[..n]);
    }
    let mut info = riff::parse(&head).expect("解析头失败");
    // 修正 data_len（与 `source.rs::fixup_data_len` 同一件事）
    let logical = arch.logical_size(entry).unwrap();
    let at = info.data_offset - 4;
    let declared = u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    info.data_len =
        usize::try_from(u64::from(declared).min(logical - info.data_offset as u64)).unwrap();

    // 定位到 data 起点
    let mut stream = arch.open_reader(entry).expect("打不开条目");
    let mut left = info.data_offset as u64;
    let mut sink = [0u8; 4096];
    while left > 0 {
        let want = left.min(4096) as usize;
        let n = stream.read(&mut sink[..want]).unwrap();
        assert!(n > 0);
        left -= n as u64;
    }

    let mut br = fmt_audio::BlockReader::new(stream, info).expect("构造 BlockReader");
    let mut total = 0usize;
    while let Some(c) = br.next_chunk().expect("流式解码失败") {
        total += c.len();
    }
    assert_eq!(total, 7615, "应解出 fact 声明的 7615 个样本");
}

/// 把解出的 PCM 按 s16le 写出来，供人工用播放器确认（`--ignored`）。
///
/// 写 `target/` 下，不碰 `D:\ga`。
#[test]
#[ignore = "会写 target/ 下的 wav 文件供人工试听"]
fn write_decoded_wav_for_listening() {
    let Some(dir) = skip_if_no_data() else {
        return;
    };
    let s = &EXPECTED[0];
    let Some(wav) = read_entry(&dir, s.pak_id, s.hash) else {
        return;
    };
    let info = riff::parse(&wav).unwrap();
    let pcm = decode_streamed(&wav, info);

    let mut out: Vec<u8> = Vec::new();
    let data_len = (pcm.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&info.format.sample_rate.to_le_bytes());
    out.extend_from_slice(&(info.format.sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for x in &pcm {
        out.extend_from_slice(&x.to_le_bytes());
    }

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("msadpcm_decoded.wav");
    std::fs::File::create(&path)
        .and_then(|mut f| f.write_all(&out))
        .expect("写 wav 失败");
    eprintln!("已写出 {}（{} 样本）", path.display(), pcm.len());
}
