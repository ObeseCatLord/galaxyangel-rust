//! 从容器流里取出 wav 的「头」与「可重开的 data 流」——**本文件不碰任何系统 API**。
//!
//! # 为什么单独一层
//!
//! 播放要做两件跟平台无关的事，跟 `waveOut` 一点关系都没有：
//!
//! 1. **只读头**：`riff::parse` 需要一个从 `RIFF` 到 `data` 块头为止的字节前缀。
//!    `title.wav` 的 `data` 有 4.4 MB，把整个文件读进来再解析就违背了流式铁律。
//! 2. **把流定位到 `data` 起点**：`fmt_audio::BlockReader` 只按 `nBlockAlign`
//!    一块一块读，**它不会自己跳过 `data_offset`**（见 [`WavSource::reopen`] 的注释）。
//!
//! 这两件事能单测，播放层就只剩「给系统喂缓冲」这点系统相关代码。
//!
//! # 与 `Assets` 的关系
//!
//! 本层只吃 `&dyn AssetSource`，不认识 `HubArchive`，也不认识 `Assets`。
//! 原因：`apps/desktop/src/assets_source.rs` 的 `Assets` 目前只暴露
//! `read_path` / `read_hash`（整块读），而音频必须走 `AssetSource::open`
//! 的**流式**读取器。等 `Assets` 补上 `open`，把 `&dyn AssetSource` 换掉即可，
//! 本文件其余代码一行不用改。

use std::io::{self, Read};

use asset_source::{AssetKey, AssetSource};
use fmt_audio::{riff, AudioError, BlockReader, WavInfo};

/// 探测 wav 头时允许读的最大字节数。
///
/// 真实 wav 的头（`RIFF` + `fmt ` + `fact ` + `data` 头）只有 64 字节；
/// 给 64 KiB 是给「`data` 前面还塞了 `LIST`/`INFO` 之类大 chunk」留余量，
/// 同时它又是个**硬上限** —— 超过就报错，而不是把整个文件读进来。
pub const HEADER_PROBE_LIMIT: usize = 64 * 1024;

/// 跳过容器前缀时用的中转缓冲大小（4 KiB）。恒定内存，与 wav 大小无关。
const SKIP_BUF: usize = 4 * 1024;

/// 一次播放所需的 wav 源：格式信息 + 能反复重开的 `data` 流。
///
/// 生命周期参数 `'a` 指向容器（`HubArchive`）：容器必须比播放活得久，
/// 因为每一次循环都要重新向它要一条流。
pub struct WavSource<'a> {
    /// 容器层（只做流式打开）。
    src: &'a dyn AssetSource,
    /// 资源键（按名字或 hash）。
    key: AssetKey,
    /// 解析出来并校正过的 RIFF 头信息。
    info: WavInfo,
}

/// `BlockReader` 在这条路径上的具体读取器类型。
///
/// 就是容器给的流本身（已定位到 `data` 起点）。
///
/// # 为什么不再是 `Chain<Cursor, _>`（曾经的真 bug）
///
/// 早期版本把「探测头时多读的 0~7 字节」缓存在 `probe_tail` 里，再 `chain`
/// 到流前面。那在「复用探测那条流」的设计下是对的；但 [`WavSource::reopen`]
/// 每次都会 `src.open()` 起一条**新流**并精确跳过 `data_offset`，
/// 此时再拼 `probe_tail` 就把那几个字节**读了两遍**，整个 data 段错位。
///
/// 详见 [`WavSource::reopen`] 的注释（含实测数据与影响范围）。
pub type DataStream<'a> = Box<dyn Read + 'a>;

impl<'a> WavSource<'a> {
    /// 打开一个 wav：读头（流式、只读前缀）并校正 `data_len`。
    pub fn open(src: &'a dyn AssetSource, key: AssetKey) -> Result<Self, AudioError> {
        // 资源总长度是**不可信输入**，只用来做 `data_len` 的上界。
        // 拿不到（`size()` 失败）时退回「信 `data` 块自己声明的长度」，
        // 因为 `BlockReader` 在流提前结束时会正常收尾（`filled < ba` → finished），
        // 信错了最多是提前结束，不会越界。
        let logical = src.size(&key).ok();

        let mut stream = src.open(&key).map_err(asset_err)?;
        let (prefix, mut info) = probe_header(&mut stream)?;
        fixup_data_len(&prefix, &mut info, logical);
        // `prefix` 到这里就没用了：`reopen` 会另起一条新流并自己跳过
        // `data_offset`，不依赖探测阶段读多了多少字节。
        drop(prefix);

        Ok(Self { src, key, info })
    }

    /// 解析出来的头信息（`data_len` 已按容器真实长度校正）。
    ///
    /// 播放路径不直接用它（走 `sample_rate` / `fact_frames` / `block_count`
    /// 这三个窄接口），但**单测必须用它**来断言「流式读头 == 整块解析」。
    #[allow(dead_code, reason = "单测的对账接口：证明流式读头等价于 riff::parse 整块")]
    pub const fn info(&self) -> WavInfo {
        self.info
    }

    /// 采样率（Hz）。
    pub const fn sample_rate(&self) -> u32 {
        self.info.format.sample_rate
    }

    /// `fact` 声明的每声道总帧数（没有 `fact` 就是 `None`）。
    pub const fn fact_frames(&self) -> Option<u32> {
        self.info.fact_samples
    }

    /// 源 wav 的块数（`data_len / nBlockAlign` 向上取整）。
    pub fn block_count(&self) -> usize {
        self.info.block_count()
    }

    /// 重新打开一条**定位在 `data` 起点**的流，交给 [`BlockReader`]。
    ///
    /// # 为什么必须自己跳过 `data_offset`
    ///
    /// `fmt_audio::BlockReader` 的模块文档与 `new()` 的注释都说「会先跳过
    /// `data_offset` 之前的所有字节」，但 `crates/fmt-audio/src/lib.rs` 的实现里
    /// **没有这段跳过逻辑** —— `next_chunk` 直接从 `src` 读 `nBlockAlign` 字节。
    /// `crates/fmt-audio/tests/real_data.rs` 同样是先自己切出
    /// `&wav[info.data_offset..]` 再构造的，说明真实约定是「调用方负责定位」。
    /// 本函数就承担这件事。**没有改 `crates/fmt-audio`**，只在报告里记录这条文档漂移。
    ///
    /// # 为什么每次循环都重开
    ///
    /// 原版的循环就是「读到 `data` 末尾把文件指针 seek 回 `data` 起点」
    /// （`docs/38` §4.6，`sub_62041FC0` 里 `this[2] % v5` 取模），**没有 loop 点元数据**。
    /// 对我们来说「重开一条流」就是同一件事，而且不需要缓存任何样本。
    ///
    /// 代价：`Z0` 压缩条目每次重开都要重新解压（`fmt-hub` 的 `open()` 会把
    /// **压缩后**的字节读进内存，实测全库最大 0.72 MiB）。`title.wav` 是 Raw 存储，
    /// 重开是零拷贝。
    pub fn reopen(&self) -> Result<BlockReader<DataStream<'a>>, AudioError> {
        // **注意：这里起的是全新的一条流**，从头开始读，然后精确跳过
        // `data_offset` 字节到 `data` 起点。
        //
        // # 为什么不能再把 `probe_tail` 拼在前面（曾经的真 bug）
        //
        // `probe_tail` 的意思是「探测头时多读过去的那几个字节」。当初的
        // 设计是复用探测用的**同一条**流，于是这些字节必须补回来。
        //
        // 但本函数用的是 `src.open()` —— 一条**新流**，它在 0 位置，
        // `skip_exact(data_offset)` 之后正好停在 `data` 起点。此时再把
        // `probe_tail` 拼到前面，就等于把这几个字节**又读了一遍**。
        //
        // 后果是**整个 data 段错位 `probe_tail.len()` 个字节**。
        // 实测：`data_offset = 90` 的文件（所有 SE、所有语音）探测步长是 8，
        // 于是 `probe_len = 92`、`probe_tail = 2` —— 每一块都错位 2 字节。
        //
        // * MS ADPCM：块头 7 字节里有 `bPredictor`，错位后读到 229 这种
        //   非法值，直接报「坏块」（这就是语音放不出来的原因）；
        // * IMA ADPCM：块头没有自校验，错位后**不报错**，但解出来是噪音 ——
        //   更危险，因为「没报错」会被当成「正常」。
        //
        // `title.wav` / `BGM_A20.wav` 的 `data_offset = 60` 正好能被 8 整除，
        // `probe_tail` 为空，所以 BGM 一直是对的 —— 这也是这个 bug 藏了
        // 这么久的原因：**只有 data_offset 不被 8 整除的文件才会坏**。
        let mut stream = self.src.open(&self.key).map_err(asset_err)?;
        skip_exact(&mut stream, self.info.data_offset as u64)?;
        BlockReader::new(stream, self.info)
    }
}

/// 容器层错误 → 音频层错误。
fn asset_err(e: asset_source::AssetError) -> AudioError {
    AudioError::Io(io::Error::other(e.to_string()))
}

/// 跳过 `n` 字节，恒定内存（4 KiB 中转缓冲，循环读）。
fn skip_exact<R: Read>(r: &mut R, n: u64) -> Result<(), AudioError> {
    let mut buf = [0u8; SKIP_BUF];
    let mut left = n;
    while left > 0 {
        let want = usize::try_from(left.min(SKIP_BUF as u64)).unwrap_or(SKIP_BUF);
        match r.read(&mut buf[..want]) {
            Ok(0) => {
                return Err(AudioError::Io(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    format!("wav 流提前结束：还应跳过 {left} 字节才到 data"),
                )));
            }
            Ok(k) => left -= k as u64,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(AudioError::Io(e)),
        }
    }
    Ok(())
}

/// 流式读 wav 头：**按需增长**前缀，直到 `riff::parse` 成功为止。
///
/// # 为什么不一次读固定长度
///
/// 读 64 KiB 再解析会在 `data` 处多读约 64 KiB 的 PCM 数据，而 `BlockReader`
/// 不接受「先读后归还」。所以这里以 8 字节为步长（chunk 头最小单元）增长，
/// 一旦 `riff::parse` 成功就停 —— 此时已读字节数恰好 ≥ `data` 块头末尾，
/// 多读的部分最多 7 字节，由 [`WavSource::open`] 留给 `probe_tail` 拼回去。
fn probe_header<R: Read>(r: &mut R) -> Result<(Vec<u8>, WavInfo), AudioError> {
    let mut buf = vec![0u8; 12];
    let filled = read_fill(r, &mut buf)?;
    buf.truncate(filled);
    if buf.is_empty() {
        return Err(AudioError::Io(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "wav 流是空的",
        )));
    }

    loop {
        // 解析错误有两种，**必须分开**：
        //
        // * **「头还没读全」**（TooShort / MissingFmt / MissingData）——
        //   继续读就是了；
        // * **「这个文件就是不支持」**（NotRiff / NotWave / FmtTooShort /
        //   UnsupportedFormat）—— 再读 64 KiB 也不会有用。
        //
        // 早期版本把两者一律当「没读全」，于是遇到 MS ADPCM（wFormatTag=2）
        // 的 wav 时会一路读到 64 KiB 上限，报出
        // 「wav 头超过 65536 字节仍未解析出 data 块」——
        // **完全误导**：那个文件的头只有 82 字节，问题在格式不是长度。
        // 实测 `ADV_SE` 有 89/97 个、语音 100% 是这个格式，
        // 所以这条错误信息曾经把「缺解码器」伪装成「文件损坏」。
        match riff::parse(&buf) {
            Ok(info) if info.data_offset <= buf.len() => return Ok((buf, info)),
            Ok(_) => {} // data 块头还没读全，继续
            Err(e) if is_definitive(&e) => {
                return Err(AudioError::Wav(e));
            }
            Err(_) => {} // 只是没读全，继续
        }
        if buf.len() >= HEADER_PROBE_LIMIT {
            return Err(AudioError::Io(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("wav 头超过 {HEADER_PROBE_LIMIT} 字节仍未解析出 data 块"),
            )));
        }
        let before = buf.len();
        buf.resize((before + 8).min(HEADER_PROBE_LIMIT), 0);
        let n = read_some(r, &mut buf[before..])?;
        buf.truncate(before + n);
        if n == 0 {
            return Err(AudioError::Io(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!("wav 流在 {} 字节处结束，但没有找到完整的 data 块", buf.len()),
            )));
        }
    }
}

/// 这个解析错误是「文件本质不支持」还是「还没读全」？
///
/// 判据：**多读几个字节有没有可能让它变好**。
///
/// # `FmtTooShort` **不在**这一类里（踩过一次）
///
/// `riff::parse` 算 `fmt ` 的 `take = min(ck_size, available)`；
/// 当头只读到一部分时，`take < 16` 就会返回 `FmtTooShort`。
/// 也就是说它**绝大多数情况正是「还没读全」**。
/// 把它归成「确定不支持」会让所有正常 wav 在头没读全时立刻失败 ——
/// 实测这条一改，`source.rs` 自己的 4 条测试全红（`Wav(FmtTooShort)`）。
fn is_definitive(e: &fmt_audio::WavError) -> bool {
    use fmt_audio::WavError as W;
    matches!(
        e,
        // 12 字节 magic 已经读到，错就是错。
        W::NotRiff | W::NotWave
        // `riff::parse` 只在 fmt 与 data 都找到之后才判格式，所以这条是终局。
        | W::UnsupportedFormat(_)
    )
}

/// 按 `riff::parse` 的口径校正 `data_len`。
///
/// `riff::parse` 算的是 `min(data 块声明长度, 传入缓冲里还剩多少字节)`；
/// 我们只喂了一个「刚好到头」的前缀，所以它算出来的 `data_len` 通常是 0。
/// 这里用**同一个 min 语义**，但把上界换成资源真实长度（`AssetSource::size`）。
///
/// 声明长度从 `data_offset - 4` 取 —— 正是 `riff::parse` 读的那 4 个字节。
fn fixup_data_len(prefix: &[u8], info: &mut WavInfo, logical: Option<u64>) {
    let Some(at) = info.data_offset.checked_sub(4) else {
        return;
    };
    let Some(raw) = prefix.get(at..at + 4) else {
        return;
    };
    let declared = u64::from(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]));
    let len = match logical {
        // 有可信上界：按 min 语义夹住（容器被截断时不能声称更多）。
        Some(total) => declared.min(total.saturating_sub(info.data_offset as u64)),
        // 没有上界：信声明值（`BlockReader` 遇到短流会正常收尾）。
        None => declared,
    };
    info.data_len = usize::try_from(len).unwrap_or(usize::MAX);
}

/// 尽量读满给定缓冲，返回**实际读到的字节数**（EOF 时小于 `buf.len()`）。
///
/// 返回长度而不是改 `buf`：调用方要能区分「读满」与「提前结束」。
fn read_fill<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<usize, AudioError> {
    let mut filled = 0usize;
    while filled < buf.len() {
        let n = read_some(r, &mut buf[filled..])?;
        if n == 0 {
            break;
        }
        filled += n;
    }
    Ok(filled)
}

/// 一次 `read`，把 `Interrupted` 吃掉。
fn read_some<R: Read>(r: &mut R, buf: &mut [u8]) -> Result<usize, AudioError> {
    loop {
        match r.read(buf) {
            Ok(n) => return Ok(n),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(AudioError::Io(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个真实形状的 IMA ADPCM wav（同 `crates/fmt-audio/src/lib.rs` 的测试）。
    ///
    /// 数据区填**递增字节**而不是 0：这样「跳过 data_offset 时错位」会让解码结果
    /// 明显变化，测试才抓得住定位错误。
    fn build_ima_wav(blocks: usize, fact: Option<u32>) -> Vec<u8> {
        const BA: usize = 2048;
        let mut data = vec![0u8; BA * blocks];
        for (i, b) in data.iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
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

    /// 用内存里的字节冒充一个 `AssetSource`：只有 `open`/`size` 有真实语义。
    struct MemSource(Vec<u8>);

    impl AssetSource for MemSource {
        fn open(&self, _key: &AssetKey) -> asset_source::Result<Box<dyn Read + '_>> {
            Ok(Box::new(io::Cursor::new(self.0.clone())))
        }
        fn size(&self, _key: &AssetKey) -> asset_source::Result<u64> {
            Ok(self.0.len() as u64)
        }
        fn resolve_hash(&self, _key: &AssetKey) -> Option<u32> {
            Some(0)
        }
    }

    /// 头探测必须解出与 `riff::parse` 整块解析**完全相同**的 `fmt`/`fact`。
    #[test]
    fn header_probe_matches_full_parse() {
        let wav = build_ima_wav(3, Some(5834));
        let src = MemSource(wav.clone());
        let s = WavSource::open(&src, AssetKey::Hash(0)).expect("应能读头");

        let full = riff::parse(&wav).unwrap();
        assert_eq!(s.info().format, full.format, "fmt 必须一致");
        assert_eq!(s.info().fact_samples, full.fact_samples, "fact 必须一致");
        assert_eq!(s.info().data_offset, full.data_offset, "data 起点必须一致");
        assert_eq!(s.info().data_len, full.data_len, "data 长度必须一致");
        assert_eq!(s.block_count(), 3, "3 个块");
    }

    /// 流式解码总样本数必须等于整块解码 —— 证明「定位到 data」没差字节。
    #[test]
    fn streamed_samples_match_batch() {
        let wav = build_ima_wav(3, Some(5834));
        let (_, batch) = fmt_audio::decode_all_mono(&wav).unwrap();

        let src = MemSource(wav);
        let s = WavSource::open(&src, AssetKey::Hash(0)).unwrap();
        let mut br = s.reopen().unwrap();
        let mut streamed = Vec::new();
        while let Some(chunk) = br.next_chunk().unwrap() {
            streamed.extend_from_slice(&chunk);
        }
        assert_eq!(streamed.len(), batch.len(), "样本数必须一致");
        assert!(streamed == batch, "逐样本必须一致");
    }

    /// **重开两次必须给出相同的流** —— 循环播放靠这条。
    ///
    /// `probe_tail` 如果没拼回去，第二遍就会比第一遍少几个字节，
    /// 块边界整体错位（听感上是循环接缝处爆一下）。
    #[test]
    fn reopen_is_repeatable() {
        let wav = build_ima_wav(2, Some(4000));
        let src = MemSource(wav);
        let s = WavSource::open(&src, AssetKey::Hash(0)).unwrap();

        let read_all = |s: &WavSource<'_>| {
            let mut br = s.reopen().unwrap();
            let mut out = Vec::new();
            while let Some(c) = br.next_chunk().unwrap() {
                out.extend_from_slice(&c);
            }
            out
        };
        let first = read_all(&s);
        let second = read_all(&s);
        assert_eq!(first.len(), 4000, "fact 声明的帧数");
        assert!(first == second, "两次重开的 PCM 必须逐样本相同");
    }

    /// `data` 前面塞一个大 `LIST` chunk 时，也必须正确定位。
    ///
    /// 步长 8 字节 + 增长式探测在这里会发生「探测跨过 data 起点」，
    /// `probe_tail` 就是为这种情况准备的。
    #[test]
    fn skips_large_chunk_before_data() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&0u32.to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&20u32.to_le_bytes());
        wav.extend_from_slice(&17u16.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&44100u32.to_le_bytes());
        wav.extend_from_slice(&44251u32.to_le_bytes());
        wav.extend_from_slice(&2048u16.to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&2041u16.to_le_bytes());
        // 一个 37 字节的 LIST（奇数长度，按 RIFF 规则后面有 1 字节填充）
        wav.extend_from_slice(b"LIST");
        wav.extend_from_slice(&37u32.to_le_bytes());
        wav.extend_from_slice(&[0xABu8; 37]);
        wav.push(0);
        // 然后才是 fact + data
        wav.extend_from_slice(b"fact");
        wav.extend_from_slice(&4u32.to_le_bytes());
        wav.extend_from_slice(&1000u32.to_le_bytes());
        let data = vec![0x5Au8; 2048];
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
        wav.extend_from_slice(&data);

        let full = riff::parse(&wav).unwrap();
        let src = MemSource(wav);
        let s = WavSource::open(&src, AssetKey::Hash(0)).unwrap();
        assert_eq!(s.info().data_offset, full.data_offset, "必须跳过 LIST");
        assert_eq!(s.info().data_len, 2048, "data 长度");

        let mut br = s.reopen().unwrap();
        let mut n = 0usize;
        while let Some(c) = br.next_chunk().unwrap() {
            n += c.len();
        }
        assert_eq!(n, 1000, "按 fact 截断到 1000 帧");
    }

    /// 头部数据坏掉（永远解不出 data）时必须**报错而不是无限读**。
    #[test]
    fn garbage_header_stops_at_limit() {
        let src = MemSource(vec![0x00u8; 200 * 1024]);
        let e = WavSource::open(&src, AssetKey::Hash(0));
        assert!(e.is_err(), "全零字节不是 RIFF，必须报错");
    }

    /// 空流必须报错，不能 panic。
    #[test]
    fn empty_stream_is_an_error() {
        let src = MemSource(Vec::new());
        let e = WavSource::open(&src, AssetKey::Hash(0));
        assert!(e.is_err(), "空流必须报错");
    }
}
