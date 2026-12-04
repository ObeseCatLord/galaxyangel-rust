//! RIFF/WAVE 解析（`fmt ` / `fact` / `data` 三个 chunk）。
//!
//! # 为什么单独一个模块
//!
//! 播放层需要知道三件事：**用什么格式解**（`fmt `）、**总共多少样本**
//! （`fact`）、**载荷在哪个字节范围**（`data`）。这三件事决定后，剩下的就是
//! 一块一块解 —— 所以解析和播放必须彻底分开，解析层只输出偏移和数字，
//! 不持有任何字节。
//!
//! # 为什么只认 4 个 chunk
//!
//! 原版 `IksSnd` 的 RIFF 解析器**只认 `WAVE` / `fmt ` / `fact` / `data`**
//! 四个 fcc（`docs/38` §4.6 有常量与地址：`0x45564157` / `0x20746D66` /
//! `0x74636166` / `0x61746164`，且 `smpl`/`cue `/`inst` 在 DLL 字节流里
//! 命中数为 **0**）。
//!
//! 所以本模块**也不认循环点**：原版的循环就是「读到 `data` 末尾跳回 `data` 起点」，
//! 没有 `smpl` 的 `dwStart/dwEnd`。多认 chunk 反而会引入原版没有的行为。
//!
//! # 容错边界
//!
//! 真实的游戏数据是好的，所以这里的容错只做**防越界**（不 panic），
//! 不做「猜一个合理值」—— 猜出来的值会让解码器看起来工作正常，
//! 而实际输出的是噪音，那种 bug 最难查。

use crate::ima::{WAVE_FORMAT_IMA_ADPCM, WAVE_FORMAT_PCM};
use crate::msadpcm::WAVE_FORMAT_MS_ADPCM;

/// `fmt ` chunk 里去掉 `cbSize` 之后的固定部分长度。
const FMT_BASE_LEN: usize = 16;

/// ADPCM 扩展区里系数表的**最大**项数（Microsoft 规范的 `wNumCoef` 上界）。
const MAX_NUM_COEF: usize = 7;

/// 解析后的 `fmt ` 信息。
///
/// 字段名刻意沿用 RIFF 规范原名（`wFormatTag` 等），因为要和
/// `docs/38` §6.2 那些反编译片段逐字对照，改名会让对照变难。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WavFormat {
    /// `WAVE_FORMAT_*`。本作实测只有两种：17（IMA ADPCM，37 首 BGM + 6 个音效）
    /// 与 2（MS ADPCM，全部语音 + 89 个音效）。
    pub format_tag: u16,
    /// 声道数。BGM/音效/语音实测**全部是 1 或 2**（IMA 的 BGM 是 2，
    /// MS 的语音与音效是 1）。
    pub channels: u16,
    /// 采样率。IMA 的 BGM 是 44100，MS 的语音是 44100、音效是 22050。
    pub sample_rate: u32,
    /// `nAvgBytesPerSec`，本作实测 44251 —— 注意它**不等于**
    /// `sample_rate * block_align`（ADPCM 是压缩格式，别拿它算时长）。
    pub avg_bytes_per_sec: u32,
    /// `nBlockAlign`，ADPCM 时是**块**大小。IMA 的 BGM 是 2048，
    /// MS 的语音是 1024、音效是 512。
    pub block_align: u16,
    /// 位深。ADPCM 时是 nibble 位深 4，不是解码后的 16。
    pub bits_per_sample: u16,
    /// `cbSize` 之后的扩展字节里的 `wSamplesPerBlock`（仅 ADPCM 有意义，
    /// 没有就为 0）。
    pub samples_per_block: u16,
    /// MS ADPCM 的 `wNumCoef`（系数表项数）。IMA / PCM 恒为 0。
    ///
    /// # 为什么要把它带出来
    ///
    /// MS ADPCM 的 `bPredictor` 合法范围是「系数表项数 - 1」，而
    /// **文件可以自带一张表**。实测本作 12872 个 tag=2 文件都是 7 项、
    /// 且与标准表逐字节相同 —— 但「实测相同」不等于「可以硬编码」：
    /// mod 换过数据后硬编码会**静默**解错，而这种错听起来只是「音质差」。
    pub num_coef: u16,
    /// MS ADPCM 的系数表（`num_coef` 对 `i16`，其余位置为 0）。
    ///
    /// 固定 7 项数组而不是 `Vec`：`WavFormat` 要能 `Copy`（上层到处按值传），
    /// 而 7 是规范的硬上界，不需要动态长度。
    pub coefs: [[i16; 2]; MAX_NUM_COEF],
}

impl WavFormat {
    /// 是否是 IMA ADPCM。
    pub const fn is_ima_adpcm(&self) -> bool {
        self.format_tag == WAVE_FORMAT_IMA_ADPCM
    }

    /// 是否是 MS ADPCM。
    pub const fn is_ms_adpcm(&self) -> bool {
        self.format_tag == WAVE_FORMAT_MS_ADPCM
    }

    /// 是否是线性 PCM。
    pub const fn is_pcm(&self) -> bool {
        self.format_tag == WAVE_FORMAT_PCM
    }

    /// 本层能解的分块 ADPCM 格式（IMA 或 MS）。
    pub const fn is_block_adpcm(&self) -> bool {
        self.is_ima_adpcm() || self.is_ms_adpcm()
    }

    /// MS ADPCM 的系数表切片（只有前 `num_coef` 项有效）。
    ///
    /// 返回空切片表示「文件没带表」—— 调用方应当回退到标准表
    /// （[`crate::msadpcm::Coefficients::STANDARD`]）。
    pub fn coef_slice(&self) -> &[[i16; 2]] {
        let n = (self.num_coef as usize).min(MAX_NUM_COEF);
        &self.coefs[..n]
    }
}

/// RIFF 解析结果。
///
/// 只存**偏移**，不存字节 —— 这样上层可以直接对着容器流做 `seek`，
/// 不必把整个 wav 读进内存（项目铁律：流式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WavInfo {
    /// `fmt ` 的内容。
    pub format: WavFormat,
    /// `fact` chunk 的 `dwSampleLength`（**每声道总样本数**）。
    ///
    /// 这是唯一可信的「总长度」来源：ADPCM 的 `data` 字节数除以
    /// `nBlockAlign` 得到的是**块数**，块里还有填充位，直接乘算会多出几百个样本。
    /// 原版也是这么算的（`docs/38` §6.2：`cksize = nBlockAlign *
    /// ceil(dwSampleLength / samplesPerBlock)`）。
    pub fact_samples: Option<u32>,
    /// `data` chunk 载荷在**整个 wav 缓冲**里的起始偏移。
    pub data_offset: usize,
    /// `data` chunk 载荷字节数。
    pub data_len: usize,
}

impl WavInfo {
    /// 时长（秒）。
    ///
    /// 用 `fact` 的样本数 / 采样率，**不用** `nAvgBytesPerSec` —— 后者在
    /// ADPCM 上是个被四舍五入过的近似值（44251 vs 真实 44100*2048/2041≈44251.6），
    /// 用它会算出毫秒级偏差。
    pub fn duration_secs(&self) -> f64 {
        let samples = match self.fact_samples {
            Some(s) => f64::from(s),
            None => self.derived_samples() as f64,
        };
        if self.format.sample_rate == 0 {
            return 0.0;
        }
        samples / f64::from(self.format.sample_rate)
    }

    /// 没有 `fact` 时，按块数 × 每块样本数推导（会有少量多余样本）。
    pub fn derived_samples(&self) -> u32 {
        if self.format.block_align == 0 {
            return 0;
        }
        let blocks = (self.data_len / usize::from(self.format.block_align)) as u64;
        // 最后一个不满的块也要算（原版 cksize 公式里的 ceil）。
        let blocks = if self.data_len % usize::from(self.format.block_align) != 0 {
            blocks + 1
        } else {
            blocks
        };
        let spb = u64::from(self.format.samples_per_block.max(1));
        // saturating：损坏数据不该让这里溢出 panic。
        blocks.saturating_mul(spb).min(u64::from(u32::MAX)) as u32
    }

    /// 需要多少个块（含不满的最后一块）。
    pub fn block_count(&self) -> usize {
        let ba = self.format.block_align as usize;
        if ba == 0 {
            return 0;
        }
        self.data_len.div_ceil(ba)
    }
}

/// RIFF 解析错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WavError {
    /// 长度不足以放下 RIFF 头（12 字节）。
    TooShort,
    /// 不是 `RIFF`。
    NotRiff,
    /// 不是 `WAVE`（可能是 `AVI` / `WEBP` 等同样基于 RIFF 的容器）。
    NotWave,
    /// 找不到 `fmt ` chunk。
    MissingFmt,
    /// `fmt ` 比 `WAVEFORMAT`（16 字节）还短，字段读不全。
    FmtTooShort,
    /// 找不到 `data` chunk。
    MissingData,
    /// `fmt ` 里的 `wFormatTag` 不是本层支持的值（只支持 1 和 17）。
    UnsupportedFormat(u16),
}

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort => write!(f, "数据短于 RIFF 头（12 字节）"),
            Self::NotRiff => write!(f, "不是 RIFF 容器（magic 不是 \"RIFF\"）"),
            Self::NotWave => write!(f, "是 RIFF 但不是 WAVE（form type 不是 \"WAVE\"）"),
            Self::MissingFmt => write!(f, "找不到 fmt  chunk"),
            Self::FmtTooShort => write!(f, "fmt  chunk 短于 16 字节"),
            Self::MissingData => write!(f, "找不到 data chunk"),
            Self::UnsupportedFormat(tag) => {
                write!(
                    f,
                    "不支持的 wFormatTag = {tag}（只支持 1=PCM / 17=IMA ADPCM）"
                )
            }
        }
    }
}

impl std::error::Error for WavError {}

#[inline]
fn u16le(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

#[inline]
fn u32le(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *b.get(at)?,
        *b.get(at + 1)?,
        *b.get(at + 2)?,
        *b.get(at + 3)?,
    ]))
}

/// 解析整个 RIFF/WAVE 头，返回格式信息和 `data` 的范围。
///
/// 只读 `fmt ` / `fact` / `data`，其余 chunk（`LIST` / `INFO` 等）跳过。
pub fn parse(buf: &[u8]) -> Result<WavInfo, WavError> {
    if buf.len() < 12 {
        return Err(WavError::TooShort);
    }
    if &buf[0..4] != b"RIFF" {
        return Err(WavError::NotRiff);
    }
    if &buf[8..12] != b"WAVE" {
        return Err(WavError::NotWave);
    }

    let mut format: Option<WavFormat> = None;
    let mut fact_samples: Option<u32> = None;
    let mut data: Option<(usize, usize)> = None;

    let mut pos = 12usize;
    // 顶层 chunk 是顺序排列的，一路走到文件尾（或走到 data 就够，但继续走能
    // 容忍 data 之后还有 chunk 的变体，也更接近「按规范解析」）。
    while pos + 8 <= buf.len() {
        let id = &buf[pos..pos + 4];
        let ck_size = match u32le(buf, pos + 4) {
            Some(v) => v as usize,
            None => break,
        };
        let body = pos + 8;
        // chunk 数据超出缓冲：截到缓冲尾。真实数据不会出现，这里只防越界。
        let available = buf.len().saturating_sub(body);
        let take = ck_size.min(available);

        match id {
            b"fmt " => {
                if take < FMT_BASE_LEN {
                    return Err(WavError::FmtTooShort);
                }
                let p = &buf[body..body + take];
                // wSamplesPerBlock 藏在 cbSize 之后：cbSize 是第 16..18 字节，
                // 紧接着的 2 字节才是 wSamplesPerBlock（ADPCM 专有）。
                // 这正是任务书提醒的「fmt 会多出 cbSize + wSamplesPerBlock」。
                let samples_per_block = if take >= 20 && u16le(p, 16).unwrap_or(0) >= 2 {
                    u16le(p, 18).unwrap_or(0)
                } else {
                    0
                };
                // MS ADPCM 还要再往后读：wNumCoef(2) + wNumCoef 对 (i16,i16)。
                //
                // 实测本作 tag=2 的 `fmt ` 长度恰好 **50 字节**
                // （16 固定 + 2 cbSize + 2 spb + 2 wNumCoef + 7·4 系数 = 50），
                // cbSize 声明 32 = 2 + 2 + 28，自洽。
                let tag = u16le(p, 0).ok_or(WavError::FmtTooShort)?;
                let mut num_coef = 0u16;
                let mut coefs = [[0i16; 2]; MAX_NUM_COEF];
                if tag == WAVE_FORMAT_MS_ADPCM && take >= 22 {
                    // 用 min 夹住：声明值可以比实际字节多（坏数据），
                    // 读不到的对保持 0（随后 `coef_slice` 只返回读到的部分）。
                    let declared = usize::from(u16le(p, 20).unwrap_or(0)).min(MAX_NUM_COEF);
                    let available = (take - 22) / 4;
                    let n = declared.min(available);
                    for (i, slot) in coefs.iter_mut().enumerate().take(n) {
                        let at = 22 + 4 * i;
                        // i16（有符号）：系数里有 -256 / -208 这类负值，
                        // 按 u16 读会把它们变成 65280 这种天文数字。
                        slot[0] = u16le(p, at).unwrap_or(0) as i16;
                        slot[1] = u16le(p, at + 2).unwrap_or(0) as i16;
                    }
                    num_coef = n as u16;
                }
                format = Some(WavFormat {
                    format_tag: tag,
                    channels: u16le(p, 2).ok_or(WavError::FmtTooShort)?,
                    sample_rate: u32le(p, 4).ok_or(WavError::FmtTooShort)?,
                    avg_bytes_per_sec: u32le(p, 8).ok_or(WavError::FmtTooShort)?,
                    block_align: u16le(p, 12).ok_or(WavError::FmtTooShort)?,
                    bits_per_sample: u16le(p, 14).ok_or(WavError::FmtTooShort)?,
                    samples_per_block,
                    num_coef,
                    coefs,
                });
            }
            b"fact" => {
                if take >= 4 {
                    fact_samples = u32le(buf, body);
                }
            }
            b"data" => {
                // 只取第一个 data（规范上一首歌只有一个）。
                if data.is_none() {
                    data = Some((body, take));
                }
            }
            _ => {}
        }

        // RIFF chunk 按 2 字节对齐：奇数长度后面有 1 字节填充。
        pos = body + ck_size + (ck_size & 1);
    }

    let format = format.ok_or(WavError::MissingFmt)?;
    let (data_offset, data_len) = data.ok_or(WavError::MissingData)?;
    if !format.is_block_adpcm() && !format.is_pcm() {
        return Err(WavError::UnsupportedFormat(format.format_tag));
    }

    Ok(WavInfo {
        format,
        fact_samples,
        data_offset,
        data_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个最小的 WAVE 缓冲，便于构造各种边界。
    fn build(fmt_body: &[u8], fact: Option<u32>, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&0u32.to_le_bytes()); // 大小占位，解析器不依赖它
        out.extend_from_slice(b"WAVE");

        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&(fmt_body.len() as u32).to_le_bytes());
        out.extend_from_slice(fmt_body);
        if fmt_body.len() % 2 == 1 {
            out.push(0);
        }

        if let Some(s) = fact {
            out.extend_from_slice(b"fact");
            out.extend_from_slice(&4u32.to_le_bytes());
            out.extend_from_slice(&s.to_le_bytes());
        }

        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
        out
    }

    fn ima_fmt() -> Vec<u8> {
        // tag=17 ch=2 sr=44100 avg=44251 block=2048 bits=4 cbSize=2 spb=2041
        let mut f = Vec::new();
        f.extend_from_slice(&17u16.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes());
        f.extend_from_slice(&44100u32.to_le_bytes());
        f.extend_from_slice(&44251u32.to_le_bytes());
        f.extend_from_slice(&2048u16.to_le_bytes());
        f.extend_from_slice(&4u16.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes()); // cbSize
        f.extend_from_slice(&2041u16.to_le_bytes()); // wSamplesPerBlock
        f
    }

    /// 真实数据的形状（`title.wav` 的 fmt 原样）。
    #[test]
    fn parses_real_world_fmt() {
        let buf = build(&ima_fmt(), Some(4414394), &[0u8; 2048]);
        let info = parse(&buf).expect("应能解析");
        assert_eq!(info.format.format_tag, 17);
        assert!(info.format.is_ima_adpcm());
        assert_eq!(info.format.channels, 2);
        assert_eq!(info.format.sample_rate, 44100);
        assert_eq!(info.format.avg_bytes_per_sec, 44251);
        assert_eq!(info.format.block_align, 2048);
        assert_eq!(info.format.bits_per_sample, 4);
        assert_eq!(info.format.samples_per_block, 2041);
        assert_eq!(info.fact_samples, Some(4414394));
        assert_eq!(info.data_len, 2048);
        assert_eq!(info.block_count(), 1);
        // 时长必须用 fact（4414394/44100 ≈ 100.1 秒），不能用 avg_bytes_per_sec
        let d = info.duration_secs();
        assert!((d - 100.099).abs() < 0.01, "时长 {d}");
    }

    /// `data` 偏移必须精确指向载荷首字节（这是流式读取能工作的前提）。
    #[test]
    fn data_offset_points_at_payload() {
        let payload = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let buf = build(&ima_fmt(), Some(9), &payload);
        let info = parse(&buf).unwrap();
        assert_eq!(
            &buf[info.data_offset..info.data_offset + info.data_len],
            payload
        );
    }

    /// 没有 `fact` 时走块数推导（比 fact 多，因为块内有填充位）。
    #[test]
    fn no_fact_falls_back_to_blocks() {
        let buf = build(&ima_fmt(), None, &vec![0u8; 2048 * 2]);
        let info = parse(&buf).unwrap();
        assert_eq!(info.fact_samples, None);
        assert_eq!(info.block_count(), 2);
        // 2 块 × 2041 = 4082 个「样本」，但真实一定比 fact 少
        assert_eq!(info.derived_samples(), 4082);
    }

    /// 不满的最后一块也要计入块数。
    #[test]
    fn partial_last_block_counts() {
        let buf = build(&ima_fmt(), Some(5000), &vec![0u8; 2048 + 100]);
        let info = parse(&buf).unwrap();
        assert_eq!(info.block_count(), 2);
    }

    /// 非 ADPCM / 非 PCM 的 tag 要明确报错，不能硬解。
    #[test]
    fn rejects_unknown_format_tag() {
        let mut f = ima_fmt();
        f[0] = 0x55; // 0x55 = MP3
        f[1] = 0x00;
        let buf = build(&f, None, &[0u8; 16]);
        assert_eq!(parse(&buf), Err(WavError::UnsupportedFormat(0x55)));
    }

    /// 各种畸形输入都必须返回错误而不是 panic。
    #[test]
    fn malformed_inputs_are_errors() {
        assert_eq!(parse(&[]), Err(WavError::TooShort));
        assert_eq!(parse(b"RIFF\x00\x00\x00\x00WAV"), Err(WavError::TooShort));
        assert_eq!(parse(b"XXXX\x00\x00\x00\x00WAVE"), Err(WavError::NotRiff));
        assert_eq!(parse(b"RIFF\x00\x00\x00\x00AVI "), Err(WavError::NotWave));

        // 只有 RIFF+WAVE，没有 fmt
        let mut only_riff = Vec::new();
        only_riff.extend_from_slice(b"RIFF");
        only_riff.extend_from_slice(&0u32.to_le_bytes());
        only_riff.extend_from_slice(b"WAVE");
        assert_eq!(parse(&only_riff), Err(WavError::MissingFmt));
    }

    /// chunk 长度声明超出缓冲时不许越界（截断处理）。
    #[test]
    fn oversized_chunk_size_is_clamped() {
        let mut buf = build(&ima_fmt(), Some(100), &[0u8; 32]);
        // 把 data 的 ckSize 改成天文数字
        let data_pos = buf.windows(4).position(|w| w == b"data").unwrap();
        buf[data_pos + 4..data_pos + 8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        let info = parse(&buf).expect("应能截断而不是 panic");
        assert_eq!(info.data_len, 32);
    }

    /// 未知 chunk（如 LIST）要跳过，且奇数长度要跳过 1 字节填充。
    #[test]
    fn skips_unknown_chunks_with_padding() {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"RIFF");
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(b"WAVE");
        // LIST，3 字节（奇数）+ 1 字节填充
        buf.extend_from_slice(b"LIST");
        buf.extend_from_slice(&3u32.to_le_bytes());
        buf.extend_from_slice(b"abc");
        buf.push(0);
        // 然后再来 fmt / data
        let rest = build(&ima_fmt(), Some(9), &[0u8; 8]);
        buf.extend_from_slice(&rest[12..]); // 跳过内层 RIFF/WAVE 头
        let info = parse(&buf).expect("应跳过 LIST 并继续解析");
        assert_eq!(info.format.channels, 2);
        assert_eq!(info.data_len, 8);
    }

    /// PCM 分支也要认（`docs/04` §7.1 的建议：tag 17 和 tag 1 都做分支）。
    #[test]
    fn accepts_pcm() {
        let mut f = Vec::new();
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&22050u32.to_le_bytes());
        f.extend_from_slice(&44100u32.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes());
        f.extend_from_slice(&16u16.to_le_bytes());
        let buf = build(&f, None, &[0u8; 100]);
        let info = parse(&buf).expect("PCM 应可解析");
        assert!(info.format.is_pcm());
        assert_eq!(info.format.samples_per_block, 0);
        assert_eq!(info.format.sample_rate, 22050);
    }
}
