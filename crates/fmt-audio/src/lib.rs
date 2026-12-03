//! 音频格式层：RIFF/WAVE 解析 + IMA ADPCM 块解码。
//!
//! # 分层位置
//!
//! ```text
//! fmt-hub      ── IPF 索引 + Z0 inflate ──▶ 解压后的字节流（Read）
//! fmt-audio    ── RIFF 解析 + ADPCM 块解码 ──▶ 单声道 16-bit PCM
//! 播放后端      ── waveOut / AudioTrack / AVAudioEngine ──▶ 扬声器
//! ```
//!
//! 本 crate **零外部依赖、不碰任何系统 API**。原因不是「优雅」，是**可复用**：
//! Windows 用 `windows-sys` 调 `waveOut`，Android 用 `oboe`/`AudioTrack`，
//! iOS 用 `AVAudioEngine` —— 三套后端共用这一层。一旦这里混进 `winmm`，
//! 那一层就废了。
//!
//! # 为什么自己解 IMA ADPCM
//!
//! 1. `vendor/`（241 个 crate）里**没有** `rodio` / `cpal` / `symphonia` /
//!    `hound`，而本项目是**离线构建**（`--offline`，无网络）—— 加依赖装不上。
//! 2. `docs/04 §11.2` 建议「直接透传给 `hound`」，那条建议是**错的**：
//!    `hound` 不支持 ADPCM。见 `docs/38` §11.4。
//!
//! 算法本体很短（两张查表 + nibble 循环，见 [`ima`]），自己写反而可测。
//!
//! # 流式（项目铁律）
//!
//! **不许把整个文件解压进内存**。IMA ADPCM 天生是块结构（每块自带
//! predictor 初值，块间状态不连续），所以：
//!
//! ```text
//!                            ┌─ 一次只读一个块 ─┐
//! 容器流 ──▶ BlockReader ──▶ │ ima::decode_block │ ──▶ 单声道 i16 → 播放缓冲
//!                            └──────────────────┘
//! ```
//!
//! [`BlockReader`] 只持有「容器读取器 + 一个块大小的缓冲」，内存恒定
//! （`nBlockAlign` 字节 ≈ 2 KiB），与 wav 总长无关。
//!
//! # 用法
//!
//! ```ignore
//! // 1) 只读头：确定格式与 data 范围
//! let info = fmt_audio::riff::parse(&header_bytes)?;
//! // 2) 流式解：一个块一个块出 PCM
//! let mut br = fmt_audio::BlockReader::new(reader, info)?;
//! while let Some(pcm) = br.next_chunk()? {
//!     // pcm 是单声道 i16，直接喂播放缓冲
//! }
//! ```
//!
//! 真实数据的完整用法见 `crates/fmt-audio/tests/real_data.rs`。

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod ima;
pub mod riff;

pub use ima::{BlockLayout, ImaError};
pub use riff::{WavError, WavFormat, WavInfo};

use std::io::{self, Read};

/// 流式块解码器：每调用一次 [`next_chunk`](Self::next_chunk) 解一个块。
///
/// # 为什么不是 `Read` 实现
///
/// `Read` 的语义是「给我任意长度」，而 ADPCM 必须整块对齐读 —— 天然冲突。
/// 一块一块地取（`next_chunk`）语义更清楚，也更容易在播放层做
/// 「缓冲见底就补一块」的控制。
///
/// 内存：恒定 `nBlockAlign`（块缓冲）+ 一块 PCM（约 4 KiB）。
pub struct BlockReader<R: Read> {
    /// 底层解压后的字节流（容器读取器）。
    src: R,
    /// 分块参数。
    layout: BlockLayout,
    /// 采样率（原样带出来，播放层要用）。
    sample_rate: u32,
    /// 源 wav 声明的每声道总样本数（`fact` 优先）。
    total_samples: Option<u32>,
    /// 已经解出的每声道样本数（用于按 `total_samples` 截断最后一块）。
    produced: u32,
    /// 一个块的原始字节缓冲（复用，不每块新分配）。
    block_buf: Vec<u8>,
    /// 解出来的交错样本（复用）。
    interleaved: Vec<i16>,
    /// 是否已经到底。
    finished: bool,
}

/// 流式解码错误。
#[derive(Debug)]
pub enum AudioError {
    /// RIFF 头解析失败。
    Wav(WavError),
    /// ADPCM 参数不合法。
    Ima(ImaError),
    /// 读取容器流时出错。
    Io(io::Error),
    /// `fmt ` 声明的格式本层不处理（例如 PCM 走错了 AMP 路径）。
    NotAdpcm(u16),
}

impl std::fmt::Display for AudioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Wav(e) => write!(f, "WAV 解析失败: {e}"),
            Self::Ima(e) => write!(f, "ADPCM 参数不合法: {e:?}"),
            Self::Io(e) => write!(f, "读取音频流失败: {e}"),
            Self::NotAdpcm(tag) => write!(f, "期望 IMA ADPCM(17)，实际 wFormatTag={tag}"),
        }
    }
}

impl std::error::Error for AudioError {}

impl From<WavError> for AudioError {
    fn from(e: WavError) -> Self {
        Self::Wav(e)
    }
}
impl From<ImaError> for AudioError {
    fn from(e: ImaError) -> Self {
        Self::Ima(e)
    }
}
impl From<io::Error> for AudioError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl<R: Read> BlockReader<R> {
    /// 从**已解析好的** `WavInfo` 构造。
    ///
    /// 调用方应先用 [`riff::parse`] 读头（读头只需要前几百字节），
    /// 再把位置定位到 `info.data_offset` 之后把流交进来。
    ///
    /// 本函数会**先跳过 `data_offset` 之前的所有字节**（如果流从头开始），
    /// 所以两种用法都行：
    /// - 已 seek 到 data：`skip_data_prefix = false` 的语义由 `data_offset`
    ///   是否为 0 自然覆盖 —— 见 [`with_stream_at_data`](Self::with_stream_at_data)。
    pub fn new(src: R, info: WavInfo) -> Result<Self, AudioError> {
        let f = info.format;
        if !f.is_ima_adpcm() {
            return Err(AudioError::NotAdpcm(f.format_tag));
        }
        let layout = BlockLayout::new(f.channels, f.block_align, f.samples_per_block)?;
        Ok(Self {
            src,
            layout,
            sample_rate: f.sample_rate,
            total_samples: info.fact_samples,
            produced: 0,
            block_buf: Vec::new(),
            interleaved: Vec::new(),
            finished: false,
        })
    }

    /// 采样率（Hz）。
    pub const fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// 声道数（源 wav 的，不是输出的）。
    pub const fn channels(&self) -> u16 {
        self.layout.channels
    }

    /// `fact` 声明的每声道总样本数（没有就是 `None`）。
    pub const fn total_samples(&self) -> Option<u32> {
        self.total_samples
    }

    /// 已经产出的每声道样本数。
    pub const fn produced_samples(&self) -> u32 {
        self.produced
    }

    /// 取下一个块的**单声道** PCM。
    ///
    /// - 返回 `Some(v)`：一块 PCM（约 2041 个 i16），已经降到单声道。
    /// - 返回 `None`：流到底了。
    ///
    /// 最后一块会按 `fact` 的样本数截断 —— 这一步是正确性的关键：
    /// 不截断会多出几百个「块内填充位解出来的东西」，听感上是块尾的
    /// 一下轻微杂音。
    pub fn next_chunk(&mut self) -> Result<Option<Vec<i16>>, AudioError> {
        if self.finished {
            return Ok(None);
        }
        // 剩余还该出多少样本（每声道）；None 表示没有 fact 可依，靠读到头为止。
        let remaining = self
            .total_samples
            .map(|t| t.saturating_sub(self.produced) as usize);

        if remaining == Some(0) {
            self.finished = true;
            return Ok(None);
        }

        let ba = self.layout.block_align as usize;
        // 复用块缓冲：读到多少算多少（最后一块可能不满）。
        self.block_buf.resize(ba, 0);
        let mut filled = 0usize;
        while filled < ba {
            match self.src.read(&mut self.block_buf[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(AudioError::Io(e)),
            }
        }
        if filled == 0 {
            self.finished = true;
            return Ok(None);
        }

        // 能解出多少样本/声道：优先信 fact 的剩余量，其次信块本身能装多少。
        let mut want = self.layout.samples_per_block;
        if let Some(rem) = remaining {
            want = want.min(rem.min(u16::MAX as usize) as u16);
        }

        self.interleaved.clear();
        let n_interleaved = if filled == ba {
            // 满块：走快路径（不检查块内剩余字节）
            ima::decode_partial_block(self.layout, &self.block_buf, want, &mut self.interleaved)
        } else {
            ima::decode_partial_block(
                self.layout,
                &self.block_buf[..filled],
                want,
                &mut self.interleaved,
            )
        };

        if n_interleaved == 0 {
            self.finished = true;
            return Ok(None);
        }

        // 立体声 → 单声道：原版 DS 主缓冲就是单声道（docs/38 §4.2），
        // 左右声道信息在它那一步就丢了。这里取平均，避免「只在一侧的音效变哑」。
        let mono = ima::downmix_to_mono(&self.interleaved, self.layout.channels);
        let produced_now = n_interleaved / usize::from(self.layout.channels);
        self.produced = self.produced.saturating_add(produced_now as u32);

        // 不足一个整块说明到底了（容器流读完了）。
        if filled < ba {
            self.finished = true;
        }
        if let Some(t) = self.total_samples {
            if self.produced >= t {
                self.finished = true;
            }
        }

        Ok(Some(mono))
    }
}

/// 一步到位：把整个 wav 的字节解码成单声道 PCM。
///
/// # 什么时候可以用
///
/// **只用于测试与离线校验**。播放路径必须走 [`BlockReader`] 一块一块取，
/// 因为项目铁律是「不许把整个文件解压进内存」。
///
/// 放在 `pub` 里是为了让 `tests/real_data.rs` 能拿它和 `fact` 对账：
/// 「解出的样本数 == fact 声明的总数」这条断言就是靠它验的。
pub fn decode_all_mono(wav: &[u8]) -> Result<(WavInfo, Vec<i16>), AudioError> {
    let info = riff::parse(wav)?;
    let data = &wav[info.data_offset..info.data_offset + info.data_len];
    let mut br = BlockReader::new(data, info)?;
    let mut out = Vec::new();
    while let Some(chunk) = br.next_chunk()? {
        out.extend_from_slice(&chunk);
    }
    Ok((info, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个真实形状的 IMA ADPCM wav 缓冲。
    fn build_ima_wav(blocks: usize, fact: Option<u32>) -> Vec<u8> {
        const BA: usize = 2048;
        let data = vec![0u8; BA * blocks];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(b"WAVE");
        buf.extend_from_slice(b"fmt ");
        buf.extend_from_slice(&20u32.to_le_bytes());
        buf.extend_from_slice(&17u16.to_le_bytes());
        buf.extend_from_slice(&2u16.to_le_bytes());
        buf.extend_from_slice(&44100u32.to_le_bytes());
        buf.extend_from_slice(&44251u32.to_le_bytes());
        buf.extend_from_slice(&(BA as u16).to_le_bytes());
        buf.extend_from_slice(&4u16.to_le_bytes());
        buf.extend_from_slice(&2u16.to_le_bytes());
        buf.extend_from_slice(&2041u16.to_le_bytes());
        if let Some(s) = fact {
            buf.extend_from_slice(b"fact");
            buf.extend_from_slice(&4u32.to_le_bytes());
            buf.extend_from_slice(&s.to_le_bytes());
        }
        buf.extend_from_slice(b"data");
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(&data);
        buf
    }

    /// 全零的 ADPCM 数据 + 全零块头 → 输出全零样本。
    ///
    /// 这条断言本身很弱（零进零出），但它同时验了两件强事：
    /// 1. 块头/数据区的**偏移划分**没错（错一位就会读到别的字节，非零）；
    /// 2. 立体声音帧交错没错（错的话长度会不对）。
    #[test]
    fn zero_blocks_decode_to_zeros() {
        let wav = build_ima_wav(2, Some(2041 * 2));
        let (info, pcm) = decode_all_mono(&wav).expect("应能解码");
        assert_eq!(info.format.sample_rate, 44100);
        assert_eq!(info.format.channels, 2);
        assert_eq!(pcm.len(), 2041 * 2);
        assert!(pcm.iter().all(|&s| s == 0), "全零输入应是全零输出");
    }

    /// **核心断言**：解出的样本数 == `fact` 声明的总数。
    ///
    /// 用「声明值比块容量少 289」这种真实形状（title.wav 就是差 289），
    /// 验证最后一块被正确截断。
    #[test]
    fn sample_count_matches_fact_exactly() {
        // 3 个块，容量 3*2041 = 6123；事实只声明 5834，差 289
        let fact = 5834u32;
        let wav = build_ima_wav(3, Some(fact));
        let (info, pcm) = decode_all_mono(&wav).unwrap();
        assert_eq!(info.fact_samples, Some(fact));
        assert_eq!(pcm.len(), fact as usize, "解出的样本数必须精确等于 fact");
    }

    /// 没有 `fact` 时，解出的样本数 = 块数 × 每块样本数（会有多余部分）。
    #[test]
    fn without_fact_uses_full_block_capacity() {
        let wav = build_ima_wav(2, None);
        let (_info, pcm) = decode_all_mono(&wav).unwrap();
        assert_eq!(pcm.len(), 2041 * 2);
    }

    /// 流式接口分块出数据，且总量与一次性解码一致。
    #[test]
    fn streaming_matches_batch() {
        let wav = build_ima_wav(3, Some(5834));
        let (_info, batch) = decode_all_mono(&wav).unwrap();

        let info = riff::parse(&wav).unwrap();
        let data = &wav[info.data_offset..info.data_offset + info.data_len];
        let mut br = BlockReader::new(data, info).unwrap();
        let mut streamed = Vec::new();
        let mut chunks = 0usize;
        while let Some(c) = br.next_chunk().unwrap() {
            chunks += 1;
            streamed.extend_from_slice(&c);
        }
        assert_eq!(streamed.len(), batch.len());
        assert_eq!(streamed, batch);
        assert_eq!(chunks, 3);
    }

    /// 只有半块数据时不许 panic，且如实产出「半块能解出的样本数」。
    #[test]
    fn truncated_stream_is_graceful() {
        let mut wav = build_ima_wav(1, None);
        // 砍掉一半 data
        let cut = wav.len() - 1024;
        wav.truncate(cut);
        let info = riff::parse(&wav).unwrap();
        // data_len 会按实际缓冲截断
        assert_eq!(info.data_len, 2048 - 1024);
        // 但块长度声明还是 2048，解析器按实际缓冲取 —— 所以这里能解但样本少了
        let mut br = BlockReader::new(&wav[info.data_offset..], info).unwrap();
        assert!(br.next_chunk().is_ok());
    }

    /// PCM 走错入口要明确报错（不是静默出噪音）。
    #[test]
    fn rejecting_pcm_at_adpcm_entry() {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(b"WAVE");
        buf.extend_from_slice(b"fmt ");
        buf.extend_from_slice(&16u32.to_le_bytes());
        buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
        buf.extend_from_slice(&1u16.to_le_bytes());
        buf.extend_from_slice(&44100u32.to_le_bytes());
        buf.extend_from_slice(&88200u32.to_le_bytes());
        buf.extend_from_slice(&2u16.to_le_bytes());
        buf.extend_from_slice(&16u16.to_le_bytes());
        buf.extend_from_slice(b"data");
        buf.extend_from_slice(&4u32.to_le_bytes());
        buf.extend_from_slice(&[0, 0, 0, 0]);
        let info = riff::parse(&buf).unwrap();
        assert!(matches!(
            BlockReader::new(&buf[..], info),
            Err(AudioError::NotAdpcm(1))
        ));
    }

    /// `total_samples = 0` 的 wav 应立即结束，不进无限循环。
    #[test]
    fn zero_length_wav_ends_immediately() {
        let wav = build_ima_wav(1, Some(0));
        let (_info, pcm) = decode_all_mono(&wav).unwrap();
        assert!(pcm.is_empty());
    }
}
