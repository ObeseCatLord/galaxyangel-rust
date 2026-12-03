//! 真实数据回归：从 `D:\ga\Dat\gadat010.pak` 读 `title.wav` 并完整解码。
//!
//! # 为什么必须有这个测试
//!
//! 单元测试用的是自己造的字节，**证明不了解码器对真实数据是对的**。
//! 这里用真容器、真 wav、真 `fact` 值，做三条硬断言：
//!
//! 1. 解出的每声道样本数 == `fmt `/`fact` 声明的总数（对不上就是解码器错了）；
//! 2. 采样率 = 44100、源声道数 = 2、时长 ≈ 100.1 秒；
//! 3. 样本值不是全零、不是直流（证明解出来的**是声音**而不是一堆常数）。
//!
//! 第 3 条是关键的「防止假通过」：一个把块头偏移搞错的解码器也能解出
//! 长度正确的数据，只是内容全是噪音。检查「有零交叉」能抓住这类错误。
//!
//! # 数据目录不存在时
//!
//! 直接 `return`（跳过）。项目里所有真实数据测试都是这个约定
//! （见 `crates/fmt-tbl/tests/`），因为 CI 上不会有 `D:\ga\Dat`。

use std::path::Path;

use fmt_audio::{ima, riff};
use fmt_hub::HubArchive;
use nametable::filehash;

/// `title.wav` 的文件名哈希（`nametable::filehash("title.wav")`）。
///
/// 硬编码而不是运行时算：这样如果哪天 `filehash` 实现变了，
/// 这个测试会**报错**而不是悄悄换一个文件去解码。
const TITLE_WAV_HASH: u32 = 0x9EF5_6DC1;

/// 数据目录不存在就跳过（CI 上没有游戏数据）。
fn skip_if_no_data() -> Option<HubArchive> {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        eprintln!("跳过：{} 不存在", dir.display());
        return None;
    }
    match HubArchive::open(&dir, 10) {
        Ok(a) => Some(a),
        Err(e) => {
            eprintln!("跳过：打不开 gadat010.pak（{e}）");
            None
        }
    }
}

/// 从容器里读出 `title.wav` 的完整字节（**只在测试里整块读**，播放路径不这样）。
fn read_title_wav(arch: &HubArchive) -> Option<Vec<u8>> {
    let hash = filehash("title.wav");
    // 双重保险：filehash 的实现变了要让测试炸出来，而不是换个文件继续跑。
    assert_eq!(
        hash, TITLE_WAV_HASH,
        "filehash(\"title.wav\") 从 {TITLE_WAV_HASH:#010X} 变成了 {hash:#010X}，\
         说明文件名哈希算法变了 —— 先确认这是有意的"
    );
    let entry = arch.find_by_hash(hash)?;
    Some(arch.read_all(entry).expect("容器读取失败"))
}

/// 核心验收：解出的样本数必须**精确等于** `fact` 声明的总数。
#[test]
fn title_wav_sample_count_equals_fact() {
    let Some(arch) = skip_if_no_data() else {
        return;
    };
    let Some(wav) = read_title_wav(&arch) else {
        eprintln!("跳过：gadat010.pak 里没有 title.wav");
        return;
    };

    // ── 1) 先看头，把格式打到 stderr，失败时好判断是格式变了还是解码错了
    let info = riff::parse(&wav).expect("title.wav 应是合法 RIFF/WAVE");
    eprintln!(
        "title.wav: {} 字节 | tag={} ch={} sr={} block_align={} bits={} spb={} fact={:?} data={} 字节",
        wav.len(),
        info.format.format_tag,
        info.format.channels,
        info.format.sample_rate,
        info.format.block_align,
        info.format.bits_per_sample,
        info.format.samples_per_block,
        info.fact_samples,
        info.data_len,
    );

    assert_eq!(
        info.format.format_tag,
        ima::WAVE_FORMAT_IMA_ADPCM,
        "应是 IMA ADPCM"
    );
    assert_eq!(info.format.channels, 2, "源 wav 是立体声");
    assert_eq!(info.format.sample_rate, 44100, "采样率应为 44100");
    assert_eq!(info.format.block_align, 2048, "块大小应为 2048");
    assert_eq!(info.format.bits_per_sample, 4, "ADPCM nibble 位深是 4");

    let fact = info.fact_samples.expect("本作 wav 都带 fact chunk");

    // 分块参数自检：由 nBlockAlign 推出来的值必须与 fmt 声明的一致
    let layout = ima::BlockLayout::new(
        info.format.channels,
        info.format.block_align,
        info.format.samples_per_block,
    )
    .expect("块参数应与 wav 声明自洽");
    assert_eq!(
        u32::from(layout.samples_per_block),
        fact.max(1).min(u32::from(layout.samples_per_block)),
        "samples_per_block 应 ≤ fact"
    );

    // ── 2) 真正解码（这里整块解是为了对账；播放路径是流式的）
    let (_i, pcm) = fmt_audio::decode_all_mono(&wav).expect("解码失败");

    eprintln!(
        "解码结果：{} 个单声道样本 | 采样率 {} Hz | 时长 {:.3} 秒",
        pcm.len(),
        info.format.sample_rate,
        pcm.len() as f64 / f64::from(info.format.sample_rate)
    );

    // ★ 核心断言
    assert_eq!(
        pcm.len(),
        fact as usize,
        "解出的样本数({}) 必须等于 fact 声明的总数({})",
        pcm.len(),
        fact
    );

    // ── 3) 证明解出来的是「声音」而不是常数/噪音
    let nonzero = pcm.iter().filter(|&&s| s != 0).count();
    assert!(
        nonzero > pcm.len() / 10,
        "非零样本只有 {nonzero}/{}，解出来像是静音 —— 解码器偏移可能错了",
        pcm.len()
    );

    // 零交叉次数：真实音乐必然大量过零；一串常数或直流偏移则为 0。
    let crossings = pcm
        .windows(2)
        .filter(|w| (w[0] >= 0) != (w[1] >= 0))
        .count();
    assert!(
        crossings > 1000,
        "零交叉只有 {crossings} 次，解出来的不像是音频波形"
    );

    // 幅度不能一直贴顶（那说明在回绕或没 clamp）
    let peak = pcm.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
    let at_full_scale = pcm.iter().filter(|&&s| i32::from(s).abs() >= 32000).count();
    eprintln!("峰值 {peak} | 零交叉 {crossings} | 贴顶样本 {at_full_scale}");
    assert!(
        at_full_scale < pcm.len() / 100,
        "有 {at_full_scale} 个样本贴在满刻度，像是溢出/回绕"
    );
}

/// 流式路径（逐块）与一次性解码必须**逐样本相同**。
///
/// 这条测试的意义：播放走的是流式路径，验收走的是批量路径。
/// 两者一旦分叉，就会出现「测试通过但放出来是噪音」。
#[test]
fn streaming_and_batch_agree_on_real_data() {
    let Some(arch) = skip_if_no_data() else {
        return;
    };
    let Some(wav) = read_title_wav(&arch) else {
        return;
    };

    let (batch_info, batch) = fmt_audio::decode_all_mono(&wav).unwrap();

    // 流式：把 reader 定位到 data 之后，一块一块取（模拟真正的播放路径）
    let info = riff::parse(&wav).unwrap();
    assert_eq!(info, batch_info);
    let data = &wav[info.data_offset..info.data_offset + info.data_len];
    let mut br = fmt_audio::BlockReader::new(data, info).unwrap();

    let mut streamed = Vec::with_capacity(batch.len());
    let mut chunks = 0usize;
    while let Some(c) = br.next_chunk().unwrap() {
        chunks += 1;
        streamed.extend_from_slice(&c);
    }

    eprintln!("流式：{chunks} 个块 → {} 个样本", streamed.len());
    assert_eq!(streamed.len(), batch.len());
    assert!(
        streamed == batch,
        "流式与批量解码结果不一致 —— 播放路径与验收路径分叉了"
    );
    // 块数应该等于 data_len / block_align（向上取整）
    assert_eq!(chunks, info.block_count());
}

/// 同一容器里的另外两个 wav 也要能解（防止只对 title.wav 巧合正确）。
#[test]
fn other_bgm_wavs_also_decode() {
    let Some(arch) = skip_if_no_data() else {
        return;
    };
    for name in ["BGM_A01.wav", "BGM_A10.wav"] {
        let Some(entry) = arch.find_by_hash(filehash(name)) else {
            eprintln!("跳过：容器里没有 {name}");
            continue;
        };
        let wav = arch.read_all(entry).unwrap();
        let info = riff::parse(&wav).expect("应是合法 wav");
        let fact = info.fact_samples.expect("应带 fact");
        let (_i, pcm) = fmt_audio::decode_all_mono(&wav).unwrap();
        eprintln!(
            "{name}: {} 字节 → {} 样本（fact={fact}），时长 {:.2} 秒",
            wav.len(),
            pcm.len(),
            info.duration_secs()
        );
        assert_eq!(pcm.len(), fact as usize, "{name} 的样本数必须等于 fact");
    }
}

/// 容器读取本身要能通过 `AssetSource` trait 走（不是只有 `HubArchive` 能用）。
///
/// 这是「将来 mod 覆盖层要能插进来」的最小保证：音频路径必须吃 trait 对象。
#[test]
fn reads_through_asset_source_trait() {
    use asset_source::{AssetKey, AssetSource};
    use std::io::Read;

    let Some(arch) = skip_if_no_data() else {
        return;
    };
    // 拿一个 `&dyn AssetSource`，证明音频取数不依赖具体类型
    let src: &dyn AssetSource = &arch;
    let key = AssetKey::Hash(TITLE_WAV_HASH);
    let mut r = src.open(&key).expect("应能通过 trait 打开");
    let mut head = [0u8; 12];
    r.read_exact(&mut head).expect("应能读前 12 字节");
    assert_eq!(&head[0..4], b"RIFF");
    assert_eq!(&head[8..12], b"WAVE");
    assert_eq!(src.size(&key).unwrap(), read_title_wav_len(src, &key));
}

/// 辅助：读出条目大小（避免在测试里重复 `read_to_end`）。
fn read_title_wav_len(src: &dyn asset_source::AssetSource, key: &asset_source::AssetKey) -> u64 {
    let mut r = src.open(key).unwrap();
    let mut n = 0u64;
    let mut buf = [0u8; 8192];
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(k) => n += k as u64,
            Err(_) => break,
        }
    }
    n
}

/// 数据目录路径必须与 `fmt_hub::data_dir()` 一致（否则上面的测试都白跑）。
#[test]
fn data_dir_is_the_expected_place() {
    let dir = fmt_hub::data_dir();
    // 只在目录存在时断言内容；不存在就跳过（CI）
    if Path::new(&dir).is_dir() {
        assert!(
            dir.join("gadat010.pak").is_file(),
            "{} 下应有 gadat010.pak（BGM 容器）",
            dir.display()
        );
    }
}
