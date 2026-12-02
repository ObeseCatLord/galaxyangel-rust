//! RFC 1951 raw deflate 解压器（`windowBits = -15`，无 zlib 头与校验尾）。
//!
//! 项目零依赖（见 workspace `Cargo.toml`），因此这里从零实现，只用标准库。
//!
//! # 支持范围
//!
//! | 块类型 | 说明 | 状态 |
//! |---|---|---|
//! | `BTYPE=00` 存储块 | 4 字节对齐后的 `LEN` / `!LEN` + 原始字节 | ✅ |
//! | `BTYPE=01` 固定 Huffman | 固定的 lit/len 与距离码表 | ✅ |
//! | `BTYPE=10` 动态 Huffman | 块内自带码长表（含 16/17/18 游程码） | ✅ |
//! | `BTYPE=11` | RFC 1951 定义为「保留，必须报错」 | ✅ 返回 `Err` |
//!
//! LZ77 回溯窗口固定 32 KiB（deflate 上限），长度/距离码表按 RFC 1951 §3.2.5。
//!
//! # 流式设计
//!
//! 解压器是一个**可暂停的状态机**（[`Inflater`]）：每次 [`Inflater::pump`] 只解到
//! 「攒够 N 字节」就停，块内的 Huffman 码表随状态保留，下次接着解。
//! 这样上层可以用恒定的内存读一条几百 KB 的资源：
//!
//! - 整块解压：[`inflate_raw`] / [`inflate`]
//! - 只取开头若干字节：[`inflate_prefix`]（类型嗅探用）
//! - 按需流式：[`Inflater`] 配合 [`Inflater::read_into`]
//!
//! # 正确性约定
//!
//! - **任何畸形输入都返回 `Err`，不会 panic、不会无限循环、不会越过输出上限。**
//! - 所有下标都来自已校验过的值；不使用 `unsafe`。
//! - 位流按 RFC 规定为 **LSB 优先**（每字节低位先出），与 `windowBits=-15` 一致。
//!
//! # 为什么不照着 Z0 头解
//!
//! `Z0` 头的字段划分有两种等价说法（`docs/06` §1 裁决 2），所以解压器只负责
//! 「把这段比特流解出来」，长度与 CRC 的判定交给上层用**实际结果**去做。

use std::fmt;

/// deflate 的 LZ77 窗口上限。
pub const WINDOW_SIZE: usize = 32 * 1024;

/// 单次解压的默认输出上限（256 MiB）。
///
/// 用途是挡住畸形流的「解压炸弹」。本作实测最大单条目解压后 1.2 MiB
/// （`gadat032`），离上限很远。
pub const DEFAULT_MAX_OUTPUT: usize = 256 * 1024 * 1024;

/// Huffman 码的最大位宽（RFC 1951 规定长度/距离码 ≤ 15 位）。
const MAX_BITS: usize = 15;

/// 解码错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InflateError {
    /// 输入在块边界之前就结束了。
    Truncated,
    /// 存储块的 `LEN` 与 `!LEN` 不互补。
    StoredLenMismatch { len: u16, nlen: u16 },
    /// Huffman 码表超订（码字数量超过该位宽能容纳的上限）。
    OverSubscribed,
    /// 出现了码表中不存在的比特序列。
    InvalidCode,
    /// 码长字段非法（> 15）。
    InvalidCodeLength(u8),
    /// 使用了 RFC 定义的保留块类型 `BTYPE=11`。
    ReservedBlockType,
    /// 动态头里的 lit/len 码表为空，无法表示块结束。
    EmptyLitLenTable,
    /// 16 号游程码出现在「没有任何前驱码长」的时候。
    RepeatWithoutPrevious,
    /// 码长数组被游程码写溢出。
    CodeLengthOverflow,
    /// 回溯距离为 0，或超出窗口/已有输出。
    InvalidDistance(u32),
    /// 解出了非法长度码（286/287）。
    InvalidLengthCode(u16),
    /// 解出了非法距离码（30/31）。
    InvalidDistanceCode(u16),
    /// 输出超过给定的上限。
    OutputLimitExceeded { limit: usize },
}

impl fmt::Display for InflateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "deflate 流被截断"),
            Self::StoredLenMismatch { len, nlen } => {
                write!(f, "存储块 LEN({len:#06X}) 与 !LEN({nlen:#06X}) 不互补")
            }
            Self::OverSubscribed => write!(f, "Huffman 码表超订"),
            Self::InvalidCode => write!(f, "Huffman 码字非法"),
            Self::InvalidCodeLength(n) => write!(f, "Huffman 码长 {n} 超过 15"),
            Self::ReservedBlockType => write!(f, "保留块类型 BTYPE=11"),
            Self::EmptyLitLenTable => write!(f, "lit/len 码表为空"),
            Self::RepeatWithoutPrevious => write!(f, "游程码 16 没有前驱码长"),
            Self::CodeLengthOverflow => write!(f, "码长数组被游程码写溢出"),
            Self::InvalidDistance(d) => write!(f, "非法回溯距离 {d}"),
            Self::InvalidLengthCode(c) => write!(f, "非法长度码 {c}"),
            Self::InvalidDistanceCode(c) => write!(f, "非法距离码 {c}"),
            Self::OutputLimitExceeded { limit } => write!(f, "解压输出超过上限 {limit} 字节"),
        }
    }
}

impl std::error::Error for InflateError {}

// ---------------------------------------------------------------------------
// 一次性接口
// ---------------------------------------------------------------------------

/// 解压一段 raw deflate 流，`max_output` 是硬性输出上限。
///
/// `hint` 只用于预分配（一般传 `Z0` 头里的原始大小），不参与正确性判断。
pub fn inflate_raw(input: &[u8], hint: usize, max_output: usize) -> Result<Vec<u8>, InflateError> {
    let mut inf = Inflater::new(input, max_output);
    let mut out = Vec::with_capacity(hint.min(max_output).min(1 << 20));
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = inf.read_into(&mut buf)?;
        if n == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buf[..n]);
    }
}

/// 用默认输出上限（[`DEFAULT_MAX_OUTPUT`]）解压。
pub fn inflate(input: &[u8], hint: usize) -> Result<Vec<u8>, InflateError> {
    inflate_raw(input, hint, DEFAULT_MAX_OUTPUT)
}

/// 流式解压：把 raw deflate 数据一边解一边写进 `out`，返回写出的字节数。
///
/// 内存占用恒定（内部只有 32 KiB 窗口 + 调用方缓冲），适合大资源。
/// `max_output` 是硬性上限，超过即 `Err`。
pub fn inflate_to_writer<W: std::io::Write>(
    input: &[u8],
    out: &mut W,
    max_output: usize,
) -> std::io::Result<u64> {
    let mut inf = Inflater::new(input, max_output);
    let mut total = 0u64;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = inf
            .read_into(&mut buf)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        total += n as u64;
    }
    Ok(total)
}

/// 只解出前 `want` 个字节就停（类型嗅探用）。
///
/// 不会为了看一眼魔数把整条资源摊开。流本身比 `want` 短时返回全部。
pub fn inflate_prefix(input: &[u8], want: usize) -> Result<Vec<u8>, InflateError> {
    let mut inf = Inflater::new(input, DEFAULT_MAX_OUTPUT);
    let mut out = vec![0u8; want];
    let mut got = 0usize;
    while got < want {
        let n = inf.read_into(&mut out[got..])?;
        if n == 0 {
            break;
        }
        got += n;
    }
    out.truncate(got);
    Ok(out)
}

// ---------------------------------------------------------------------------
// 可暂停的解压器
// ---------------------------------------------------------------------------

/// 解压器当前所处的阶段。
///
/// 必须能在两次 [`Inflater::read_into`] 之间保存下来 —— Huffman 码表一旦读出来
/// 就不能重读（比特流已经走过去了），所以整块状态放进这里。
enum Phase {
    /// 等下一个块的 `BFINAL` + `BTYPE`
    BlockHeader,
    /// 存储块进行中，还剩 `remaining` 字节没搬
    Stored { remaining: usize },
    /// Huffman 块进行中，码表常驻
    Huffman {
        lit: Box<Huffman>,
        dist: Box<Huffman>,
    },
    /// 已读完末块
    Done,
}

/// 可暂停的 raw deflate 解压器。
///
/// 解压器内部维护两份缓冲：
///
/// - `history`：最近 32 KiB 的**已输出**字节，供 LZ77 回溯引用；
/// - `pending`：已解出但**还没交给调用方**的字节。
///
/// `pending` 是「不丢数据」的关键：一次解码动作（比如一个最长 258 字节的回溯）
/// 可能超出调用方当前的缓冲容量，多出来的部分必须留住等下次交付。
///
/// 典型用法：
///
/// ```
/// use fmt_hub::inflate::Inflater;
///
/// # fn demo(stream: &[u8]) -> Result<(), fmt_hub::inflate::InflateError> {
/// let mut inf = Inflater::new(stream, 1 << 20);
/// let mut buf = [0u8; 4096];
/// let mut total = 0usize;
/// loop {
///     let n = inf.read_into(&mut buf)?;
///     if n == 0 {
///         break;
///     }
///     total += n;
/// }
/// assert!(inf.is_finished());
/// # Ok(())
/// # }
/// ```
pub struct Inflater {
    br: BitReader,
    phase: Phase,
    /// 最近 32 KiB 已输出字节（LZ77 窗口）
    history: Vec<u8>,
    /// 已解出、待交付的字节
    pending: Vec<u8>,
    /// 本次是否有末块标记待生效
    final_pending: bool,
    /// 累计已解出的字节总数
    produced: u64,
    /// 硬性输出上限
    limit: usize,
}

impl Inflater {
    /// 用一段完整（已全部读入内存）的 deflate 流建解压器。
    ///
    /// 流被复制进解压器，这样解压器可以**活着跨越**调用方的读取循环而不带生命周期。
    /// 压缩数据远小于解压后数据，这份拷贝的开销可以忽略。
    pub fn new(input: &[u8], limit: usize) -> Self {
        Self {
            br: BitReader::new(input.to_vec()),
            phase: Phase::BlockHeader,
            history: Vec::new(),
            pending: Vec::new(),
            final_pending: false,
            produced: 0,
            limit,
        }
    }

    /// 是否已经读完末块（`BFINAL` 置位的块已结束）。
    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Done)
    }

    /// 累计已解出的字节总数（含 `pending` 里尚未交付的部分）。
    pub const fn produced(&self) -> u64 {
        self.produced
    }

    /// 流式读取：把至多 `buf.len()` 字节写进 `buf`，返回写入量（0 表示读完）。
    ///
    /// **不会丢数据**：解出来的多余字节留在内部 `pending` 里，下次继续交付。
    pub fn read_into(&mut self, buf: &mut [u8]) -> Result<usize, InflateError> {
        if buf.is_empty() {
            return Ok(0);
        }
        // 攒够一批再交付，避免每字节一次函数调用
        let want = buf.len();
        self.decode_until(want)?;

        let n = self.pending.len().min(want);
        buf[..n].copy_from_slice(&self.pending[..n]);
        self.pending.drain(..n);
        Ok(n)
    }

    /// 解压到「`pending` 里至少 `want` 字节」或流结束为止。
    fn decode_until(&mut self, want: usize) -> Result<(), InflateError> {
        while self.pending.len() < want {
            match &mut self.phase {
                Phase::Done => break,

                Phase::BlockHeader => {
                    let bfinal = self.br.bits(1)?;
                    let btype = self.br.bits(2)?;
                    self.final_pending = bfinal == 1;
                    match btype {
                        0 => {
                            self.br.align_to_byte()?;
                            let len = self.br.bits(16)? as u16;
                            let nlen = self.br.bits(16)? as u16;
                            if len != !nlen {
                                return Err(InflateError::StoredLenMismatch { len, nlen });
                            }
                            self.phase = if len == 0 {
                                self.finish_block_phase()
                            } else {
                                Phase::Stored {
                                    remaining: len as usize,
                                }
                            };
                        }
                        1 => {
                            let (lit, dist) = fixed_tables();
                            self.phase = Phase::Huffman {
                                lit: Box::new(lit),
                                dist: Box::new(dist),
                            };
                        }
                        2 => {
                            let (lit, dist) = read_dynamic_tables(&mut self.br)?;
                            self.phase = Phase::Huffman {
                                lit: Box::new(lit),
                                dist: Box::new(dist),
                            };
                        }
                        _ => return Err(InflateError::ReservedBlockType),
                    }
                }

                Phase::Stored { remaining } => {
                    let take = (*remaining).min(4096);
                    if self.produced + take as u64 > self.limit as u64 {
                        return Err(InflateError::OutputLimitExceeded { limit: self.limit });
                    }
                    let bytes = self.br.take_bytes(take)?;
                    self.pending.extend_from_slice(bytes);
                    self.history.extend_from_slice(bytes);
                    self.produced += take as u64;
                    *remaining -= take;
                    if *remaining == 0 {
                        self.phase = self.finish_block_phase();
                    }
                }

                Phase::Huffman { lit, dist } => {
                    let sym = lit.decode(&mut self.br)?;
                    if sym < 256 {
                        if self.produced + 1 > self.limit as u64 {
                            return Err(InflateError::OutputLimitExceeded { limit: self.limit });
                        }
                        self.pending.push(sym as u8);
                        self.history.push(sym as u8);
                        self.produced += 1;
                        continue;
                    }
                    if sym == 256 {
                        self.phase = self.finish_block_phase();
                        continue;
                    }

                    // 长度码 257..=285
                    let li = (sym - 257) as usize;
                    if li >= LENGTH_BASE.len() {
                        return Err(InflateError::InvalidLengthCode(sym));
                    }
                    let extra = self.br.bits(LENGTH_EXTRA[li] as u32)? as usize;
                    let length = LENGTH_BASE[li] as usize + extra;

                    // 距离码 0..=29
                    let dsym = dist.decode(&mut self.br)? as usize;
                    if dsym >= DIST_BASE.len() {
                        return Err(InflateError::InvalidDistanceCode(dsym as u16));
                    }
                    let dextra = self.br.bits(DIST_EXTRA[dsym] as u32)? as usize;
                    let distance = DIST_BASE[dsym] as usize + dextra;

                    // 距离只能引用**已经输出过**的字节，且不超过 32 KiB 窗口
                    if distance == 0 || distance > WINDOW_SIZE || distance > self.history.len() {
                        return Err(InflateError::InvalidDistance(distance as u32));
                    }
                    if self.produced + length as u64 > self.limit as u64 {
                        return Err(InflateError::OutputLimitExceeded { limit: self.limit });
                    }

                    self.copy_match(distance, length);
                    self.produced += length as u64;
                }
            }

            // 每解一小段就裁剪一次窗口，保证长时间流式读取内存恒定
            self.trim_history();
        }
        Ok(())
    }

    /// LZ77 回溯复制：从 `history` 末尾往前 `distance` 处取 `length` 字节，
    /// 同时写进 `history` 与 `pending`。
    ///
    /// `distance < length` 时源与目标重叠，必须分段推进（每轮最多 `distance` 字节），
    /// 这正是「重复模式」的编码方式。
    fn copy_match(&mut self, distance: usize, length: usize) {
        debug_assert!(distance > 0 && distance <= self.history.len());
        let base = self.pending.len();
        let mut remain = length;
        while remain > 0 {
            let start = self.history.len() - distance;
            let take = distance.min(remain);
            self.history.extend_from_within(start..start + take);
            remain -= take;
        }
        // 刚追加进 history 的那 `length` 字节就是要交付的部分
        let from = self.history.len() - length;
        self.pending.reserve(length);
        self.pending.extend_from_slice(&self.history[from..]);
        debug_assert_eq!(self.pending.len(), base + length);
    }

    /// 当前块结束后应进入的阶段。
    fn finish_block_phase(&self) -> Phase {
        if self.final_pending {
            Phase::Done
        } else {
            Phase::BlockHeader
        }
    }

    /// 把 `history` 裁到最多 32 KiB（保留最近的部分）。
    ///
    /// 裁剪后 `history` 里最老的字节就是「32 KiB 窗口的左边界」。
    /// deflate 规定距离 ≤ 32 KiB，因此距离校验等价于对全量输出做判定。
    fn trim_history(&mut self) {
        if self.history.len() > WINDOW_SIZE {
            let drop = self.history.len() - WINDOW_SIZE;
            self.history.drain(..drop);
        }
    }
}
// ---------------------------------------------------------------------------
// 位读取
// ---------------------------------------------------------------------------

/// LSB 优先的位读取器。
///
/// 内部维护一个 64 位缓冲，每次尽量装满。是否读到流末尾由 `consumed` 与
/// `total_bits` 的比较把关，因此填充的 0 位不会被误当成真实数据。
struct BitReader {
    /// 自有输入（见 [`Inflater::new`] 的说明）
    data: Vec<u8>,
    /// 下一个待加载字节的下标
    pos: usize,
    /// 位缓冲（高位恒 0）
    buf: u64,
    /// 缓冲里的有效位数
    cnt: u32,
    /// 已消耗位数
    consumed: u64,
    /// 输入总位数
    total_bits: u64,
}

impl BitReader {
    fn new(data: Vec<u8>) -> Self {
        let total_bits = (data.len() as u64) * 8;
        Self {
            data,
            pos: 0,
            buf: 0,
            cnt: 0,
            consumed: 0,
            total_bits,
        }
    }

    /// 尽量把缓冲装满（最多 64 位）。
    #[inline]
    fn refill(&mut self) {
        while self.cnt <= 56 && self.pos < self.data.len() {
            let b = self.data[self.pos];
            self.buf |= (b as u64) << self.cnt;
            self.pos += 1;
            self.cnt += 8;
        }
    }

    /// 读取 `n` 位（`n <= 32`），结果右对齐、低位在前。
    #[inline]
    fn bits(&mut self, n: u32) -> Result<u32, InflateError> {
        debug_assert!(n <= 32);
        if n == 0 {
            return Ok(0);
        }
        if self.consumed + n as u64 > self.total_bits {
            return Err(InflateError::Truncated);
        }
        self.refill();
        let v = (self.buf & ((1u64 << n) - 1)) as u32;
        self.drop_bits(n);
        Ok(v)
    }

    /// 丢掉 `n` 个已消费的位（调用方保证 `n <= cnt`）。
    #[inline]
    fn drop_bits(&mut self, n: u32) {
        debug_assert!(n <= self.cnt);
        self.buf >>= n;
        self.cnt -= n;
        self.consumed += n as u64;
    }

    /// 跳到下一个字节边界（存储块头需要）。
    fn align_to_byte(&mut self) -> Result<(), InflateError> {
        let r = (self.consumed % 8) as u32;
        if r == 0 {
            return Ok(());
        }
        let skip = 8 - r;
        if self.consumed + skip as u64 > self.total_bits {
            return Err(InflateError::Truncated);
        }
        self.refill();
        if self.cnt < skip {
            return Err(InflateError::Truncated);
        }
        self.drop_bits(skip);
        Ok(())
    }

    /// 按字节读取（存储块体）。要求已对齐。
    fn take_bytes(&mut self, n: usize) -> Result<&[u8], InflateError> {
        debug_assert_eq!(self.consumed % 8, 0);
        if n == 0 {
            return Ok(&[]);
        }
        // 把缓冲里攒着的整字节退回，直接从 data 切片更快
        self.pos -= (self.cnt / 8) as usize;
        self.buf = 0;
        self.cnt = 0;

        let start = self.pos;
        let end = start.checked_add(n).ok_or(InflateError::Truncated)?;
        if end > self.data.len() {
            return Err(InflateError::Truncated);
        }
        self.pos = end;
        self.consumed += (n as u64) * 8;
        Ok(&self.data[start..end])
    }
}

// ---------------------------------------------------------------------------
// Huffman 表
// ---------------------------------------------------------------------------

/// 单层查表式 Huffman 解码表。
///
/// 表项编码 `(符号 << 4) | 码长`；`码长 == 0` 表示该比特序列非法。
/// 表大小 `2^max_bits`，最大 32768 项 × 2 字节 = 64 KiB。
struct Huffman {
    table: Vec<u16>,
    max_bits: u32,
}

impl Huffman {
    /// 用码长数组建表。`lengths[i]` 是符号 `i` 的码长，0 表示该符号不出现。
    ///
    /// 允许**不完整**码表（位空间没用满），只在真正解到非法码字时报错；
    /// 这比 zlib 宽松，能容忍一些编码器产出的偏短码表（RFC 1951 §3.2.7 允许
    /// 不完整码表）。**超订**（码字互相冲突）直接报错。
    fn build(lengths: &[u8]) -> Result<Self, InflateError> {
        let mut count = [0u32; MAX_BITS + 1];
        let mut max_bits = 0u32;
        for &l in lengths {
            if l as usize > MAX_BITS {
                return Err(InflateError::InvalidCodeLength(l));
            }
            count[l as usize] += 1;
            max_bits = max_bits.max(l as u32);
        }

        // 超订检查：从短码开始，每加一层位空间翻倍，减去该层用掉的码字数
        let mut left: i32 = 1;
        for &used in count.iter().take(max_bits as usize + 1).skip(1) {
            left <<= 1;
            left -= used as i32;
            if left < 0 {
                return Err(InflateError::OverSubscribed);
            }
        }

        if max_bits == 0 {
            // 没有任何码字：任何查询都会落在 code_len = 0 的表项，即报 InvalidCode
            return Ok(Self {
                table: vec![0],
                max_bits: 0,
            });
        }

        let table_size = 1usize << max_bits;
        let mut table = vec![0u16; table_size];

        // 生成规范码（MSB 语义），再逐位反转成 LSB 优先的索引
        let mut next_code = [0u32; MAX_BITS + 2];
        let mut code = 0u32;
        for bits in 1..=max_bits as usize {
            code = (code + count[bits - 1]) << 1;
            next_code[bits] = code;
        }
        for (sym, &len) in lengths.iter().enumerate() {
            let len = len as u32;
            if len == 0 {
                continue;
            }
            let idx = next_code[len as usize];
            next_code[len as usize] = idx + 1;

            let rev = reverse_bits(idx, len) as usize;
            let entry = ((sym as u16) << 4) | (len as u16);
            let step = 1usize << len;
            let mut i = rev;
            while i < table_size {
                table[i] = entry;
                i += step;
            }
        }

        Ok(Self { table, max_bits })
    }

    /// 解出一个符号。
    #[inline]
    fn decode(&mut self, br: &mut BitReader) -> Result<u16, InflateError> {
        if self.max_bits == 0 {
            return Err(InflateError::InvalidCode);
        }
        br.refill();
        let mask = (1u64 << self.max_bits) - 1;
        // 缓冲高位填的是 0：真实位不足时可能命中一个「0 前缀」的码字，
        // 下面的 consumed 检查会把这种幻影码拦下来变成 Truncated。
        let idx = (br.buf & mask) as usize;
        let entry = self.table[idx];
        let len = (entry & 0xF) as u32;
        if len == 0 {
            return Err(InflateError::InvalidCode);
        }
        if br.consumed + len as u64 > br.total_bits {
            return Err(InflateError::Truncated);
        }
        br.drop_bits(len);
        Ok(entry >> 4)
    }
}

/// 把 `len` 位的 `code` 按位反转（LSB 优先读法需要）。
fn reverse_bits(code: u32, len: u32) -> u32 {
    let mut out = 0u32;
    let mut c = code;
    for _ in 0..len {
        out = (out << 1) | (c & 1);
        c >>= 1;
    }
    out
}

/// 固定 Huffman 码表（RFC 1951 §3.2.6）。
fn fixed_tables() -> (Huffman, Huffman) {
    let mut lit_len = [0u8; 288];
    for (i, l) in lit_len.iter_mut().enumerate() {
        *l = match i {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    // RFC 1951 §3.2.6：固定距离树是 32 个 5 位码（0..=31）。
    // 其中 30/31 是保留码，会解码成功后由 `dsym >= DIST_BASE.len()` 拒绝，
    // 这样报出的是「非法距离码」而不是含糊的「码字非法」。
    let dist_len = [5u8; 32];

    // 固定码表由 RFC 保证合法；真出错也只可能是内部错误，退化成必然报错的空表
    let lit = Huffman::build(&lit_len).unwrap_or(Huffman {
        table: vec![0],
        max_bits: 0,
    });
    let dist = Huffman::build(&dist_len).unwrap_or(Huffman {
        table: vec![0],
        max_bits: 0,
    });
    (lit, dist)
}

/// 读动态块头并建出 lit/len 与距离码表（`BTYPE=10`）。
fn read_dynamic_tables(br: &mut BitReader) -> Result<(Huffman, Huffman), InflateError> {
    let hlit = br.bits(5)? as usize + 257;
    let hdist = br.bits(5)? as usize + 1;
    let hclen = br.bits(4)? as usize + 4;

    // 码长字母表按 RFC 规定的顺序排列
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let mut cl_lengths = [0u8; 19];
    for i in 0..hclen {
        // hclen <= 19（4 位 + 4），ORDER 也正好 19 项，不会越界
        cl_lengths[ORDER[i]] = br.bits(3)? as u8;
    }
    let mut cl = Huffman::build(&cl_lengths)?;

    let total = hlit + hdist;
    let mut lengths = vec![0u8; total];
    let mut i = 0usize;
    while i < total {
        let sym = cl.decode(br)?;
        match sym {
            0..=15 => {
                lengths[i] = sym as u8;
                i += 1;
            }
            16 => {
                // 复制上一个码长 3..=6 次
                if i == 0 {
                    return Err(InflateError::RepeatWithoutPrevious);
                }
                let prev = lengths[i - 1];
                let rep = 3 + br.bits(2)? as usize;
                if i + rep > total {
                    return Err(InflateError::CodeLengthOverflow);
                }
                for _ in 0..rep {
                    lengths[i] = prev;
                    i += 1;
                }
            }
            17 => {
                // 重复 0 共 3..=10 次
                let rep = 3 + br.bits(3)? as usize;
                if i + rep > total {
                    return Err(InflateError::CodeLengthOverflow);
                }
                i += rep; // 初值已是 0
            }
            18 => {
                // 重复 0 共 11..=138 次
                let rep = 11 + br.bits(7)? as usize;
                if i + rep > total {
                    return Err(InflateError::CodeLengthOverflow);
                }
                i += rep;
            }
            _ => return Err(InflateError::InvalidCode),
        }
    }

    let (lit_lengths, dist_lengths) = lengths.split_at(hlit);
    let lit = Huffman::build(lit_lengths)?;
    // 距离码表可能全为 0（该块不含回溯）；建出空表，真用到距离时报 InvalidCode
    let dist = Huffman::build(dist_lengths)?;

    if lit.max_bits == 0 {
        return Err(InflateError::EmptyLitLenTable);
    }

    Ok((lit, dist))
}

// RFC 1951 §3.2.5 的长度码与距离码基准值/附加位数
const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// 把十六进制字符串转成字节（测试用，输入均为偶数长度字面量）。
    fn hex(s: &str) -> Vec<u8> {
        let b = s.as_bytes();
        assert!(b.len() % 2 == 0, "十六进制字面量长度必须为偶数");
        let val = |c: u8| -> u8 {
            match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => panic!("非法十六进制字符"),
            }
        };
        b.chunks(2).map(|p| (val(p[0]) << 4) | val(p[1])).collect()
    }

    /// 断言一段流首块的块类型（bit1..bit2，LSB 优先）。
    fn first_block_type(stream: &[u8]) -> u32 {
        ((stream[0] >> 1) & 3) as u32
    }

    // 参考流均由 Python `zlib.compressobj(level, DEFLATED, -15)` 生成，
    // 期望明文由词面直接给出，不是拿自己的实现自证。

    /// BTYPE=00 存储块：`"Hello, deflate!"`
    #[test]
    fn stored_block() {
        let stream = hex("010f00f0ff48656c6c6f2c206465666c61746521");
        assert_eq!(first_block_type(&stream), 0, "样本必须是存储块");
        let out = inflate(&stream, 64).expect("存储块应当解压成功");
        assert_eq!(out, b"Hello, deflate!");
    }

    /// BTYPE=01 固定 Huffman：`"ABCABCABCABC"`（含一次 LZ77 回溯）
    #[test]
    fn fixed_huffman_block() {
        let stream = hex("737472862300");
        assert_eq!(first_block_type(&stream), 1, "样本必须是固定 Huffman 块");
        let out = inflate(&stream, 64).expect("固定 Huffman 块应当解压成功");
        assert_eq!(out, b"ABCABCABCABC");
    }

    /// BTYPE=10 动态 Huffman：偏斜字频的 9100 字节文本，覆盖 16/17/18 游程码
    #[test]
    fn dynamic_huffman_block() {
        let stream = hex(concat!(
            "edc94b0a84301040c1abf4d5e2d8d1c004073ff73730677021d4db3daa947fd3e833",
            "9a4799596b5d96756dad70ce39e79c73ce39e79c73ce39e79cbfccbfdb9e3ddaefb8",
            "7accdbb838da19a5e7190821841042083d4a37"
        ));
        assert_eq!(first_block_type(&stream), 2, "样本必须是动态 Huffman 块");

        let mut expect = Vec::new();
        for _ in 0..200 {
            expect.extend_from_slice(b"aaaaaaaabbbbccccddddeeefffgghhii");
        }
        for _ in 0..100 {
            expect.extend_from_slice(b"lorem ipsum dolor sit amet ");
        }
        assert_eq!(expect.len(), 9100);

        let out = inflate(&stream, 9100).expect("动态 Huffman 块应当解压成功");
        assert_eq!(out, expect);
    }

    /// 另一个动态块样本：5163 字节的字典词流，覆盖更大的码表与更长的距离码。
    ///
    /// 明文用与生成该流时**完全相同的 LCG** 在测试里重建，因此校验是逐字节的。
    #[test]
    fn dynamic_huffman_words() {
        let stream = hex(concat!(
            "85585b8edb300cbc4aae662246b740b65da0f9e2e9b7889c645ef4fe3889444bd49033a4",
            "72dd6ff7edb2ddbe3eb6cbf5f17dfffaf7fbf6f7cf65fffffdd7f6f9b95dee1ffbcb663d",
            "d748ef687e7c2e037d1917edf76a8fa9e7d0b25fcfc7c0f2871758d3fb6bbc5eafc3ef7a",
            "ae0bbf8ef75bb67b8eafbde28978b5b5cd7a3260e82e029a6cc1d935517c982b84c5df5e",
            "e380a3c729446819a550e3222d3eb54188713a3c14c420c084a163bddc5c6b79b038f468",
            "bb96008f716b7e4d412d85edec24b0c32b0d600c43bb16102b38ea0179b22f8b15b88aee",
            "a1dbf5739ea8c5018c8c62f210fc2984365d4228e447bb4bca5f4865f449c0c4706bb2b0",
            "97b6bd672e9a9046b13ba51bd7280e306fc46699c15d3126498c4cb64a9505019918dae2",
            "20c3a5e1c0759352787e45f9f6634a9e5bc0d77717cc92703a0f824b96fe3f897671fc85",
            "c41af39ea730a6ce311fc97a43acf68a510a84d18fab60cbc9bc4479be46710baa6802c7",
            "f00ef276527595de91752e959a6568c940ec2181a5e0849264ba3269b66a4bebdb32f57e",
            "ab6d4555148c48ee20e2019c934d6874ee92882ef7d06f0c6c3570253746e4589306426b",
            "d5e1541fba3f14f090e392a5161de49a31ae34e2d249c82cb2ccd5367434d622f129fc49",
            "c7a71e3ac16144b564402fa5b08eb2d067a5aaa67e987f717e0e7d8537dd1d74bc38ea4e",
            "88d40fe306e9a0980fb14438a1912b62127aa50e491e6af83e778a41f9281b00ce1e588c",
            "1939f53f5655a8c4a5eb5f2a4bb424c67568b5dfca54736d894172b56418d295d3425749",
            "dbb4f18c6db1e23f5ce786aecacfe5d7189650e721f94156c35570e8d73cd7240843250c",
            "89adba3e96a24448bdf7ba2a7029ab3129e395fc443e533d8678b6d7a20e2d44a5e60281",
            "6ee5b78039b5bc2ac63d88412c90811e0872e5cea9f3bde9f422cf9cc503a8685bbf0a79",
            "f38eb4e7e83e3659ad440c1351de633b97cb71eff9df9bd4f874ba87e6ffa22662238cda",
            "d10cffcd28cee1dafa0d"
        ));
        assert_eq!(first_block_type(&stream), 2, "样本必须是动态 Huffman 块");

        // 与生成流时相同的 LCG：s = s*1664525 + 1013904223
        const WORDS: [&[u8]; 8] = [
            b"alpha", b"beta", b"gamma", b"delta", b"epsilon", b"zeta", b"eta", b"theta",
        ];
        let mut s: u32 = 0x1234_5678;
        let mut expect = Vec::new();
        for i in 0..900 {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if i > 0 {
                expect.push(b' ');
            }
            expect.extend_from_slice(WORDS[((s >> 16) % 8) as usize]);
        }
        assert_eq!(expect.len(), 5163);

        let out = inflate(&stream, 5202).expect("动态 Huffman 块应当解压成功");
        assert_eq!(out, expect);
    }

    /// 多块流：固定块 + 空存储块（对齐用）+ 另一个固定块，BFINAL 只在最后置位。
    #[test]
    fn multi_block_stream() {
        let stream = hex(concat!(
            "4acc29c84854484a2d4954484fcccd4d54481c1518151815205f00000000ffff63606462",
            "66616563e7e0e4e2e6e1e5e3171014121611151397909492969195935750545256515553",
            "d7d0d4d2d6d1d5d33730343236313533b7b0b4b2b6b1b5b37770747276717573f7f0f4",
            "f2f6f1f5f30f080c0a0e090d0b8f888c8a8e898d8b4f484c4a4e494d4bcfc8cccacec9",
            "cdcb2f282c2a2e292d2bafa8acaaaea9adab6f686c6a6e696d6befe8eceaeee9edeb9f",
            "3071d2e42953a74d9f3173d6ec3973e7cd5fb070d1e2254b972d5fb172d5ea356bd7",
            "addfb071d3e62d5bb76ddfb173d7ee3d7bf7ed3f70f0d0e123478f1d3f71f2d4e93367",
            "cf9dbf70f1d2e52b57af5dbf71f3d6ed3b77efdd7ff0f0d1e3274f9f3d7ff1f2d5eb37",
            "6fdfbdfff0f1d3e72f5fbf7dfff1f3d7ef3f7ffffd1ff5ffa8ff47b2ff01"
        ));
        assert_eq!(stream[0] & 1, 0, "样本必须是多块流");

        let mut expect = Vec::new();
        for _ in 0..50 {
            expect.extend_from_slice(b"alpha beta gamma ");
        }
        for _ in 0..4 {
            expect.extend(0u8..=255);
        }
        assert_eq!(expect.len(), 1874);

        let out = inflate(&stream, 2048).expect("多块流应当解压成功");
        assert_eq!(out, expect);
    }

    /// 前缀模式：只解够 want 字节就停，且结果与全量解压的前缀一致。
    #[test]
    fn prefix_mode_matches_full() {
        let stream = hex(concat!(
            "edc94b0a84301040c1abf4d5e2d8d1c004073ff73730677021d4db3daa947fd3e833",
            "9a4799596b5d96756dad70ce39e79c73ce39e79c73ce39e79cbfccbfdb9e3ddaefb8",
            "7accdbb838da19a5e7190821841042083d4a37"
        ));
        let full = inflate(&stream, 9100).expect("全量解压");
        for want in [1usize, 4, 16, 100, 9100] {
            let pre = inflate_prefix(&stream, want).expect("前缀解压");
            assert_eq!(pre.len(), want.min(full.len()), "want={want}");
            assert_eq!(pre, full[..pre.len()], "want={want} 的前缀内容不符");
        }
    }

    /// 流式读取：分很多次小块读，结果必须与一次性解压完全一致。
    #[test]
    fn streaming_reads_match_oneshot() {
        let stream = hex(concat!(
            "edc94b0a84301040c1abf4d5e2d8d1c004073ff73730677021d4db3daa947fd3e833",
            "9a4799596b5d96756dad70ce39e79c73ce39e79c73ce39e79cbfccbfdb9e3ddaefb8",
            "7accdbb838da19a5e7190821841042083d4a37"
        ));
        let full = inflate(&stream, 9100).expect("全量解压");

        for chunk in [1usize, 3, 17, 256, 4096] {
            let mut inf = Inflater::new(&stream, DEFAULT_MAX_OUTPUT);
            let mut got = Vec::new();
            let mut buf = vec![0u8; chunk];
            loop {
                let n = inf.read_into(&mut buf).expect("流式解压失败");
                if n == 0 {
                    break;
                }
                got.extend_from_slice(&buf[..n]);
            }
            assert_eq!(got, full, "chunk={chunk} 的流式结果与全量不一致");
            assert!(inf.is_finished(), "chunk={chunk} 应当正常结束");
        }
    }

    /// 故意改坏存储块的 `!LEN`，必须报错而不是解出垃圾。
    #[test]
    fn stored_len_mismatch_is_error() {
        let mut stream = hex("010f00f0ff48656c6c6f2c206465666c61746521");
        stream[3] ^= 0xFF; // 改坏 !LEN 的第二个字节
        assert!(matches!(
            inflate(&stream, 64),
            Err(InflateError::StoredLenMismatch { .. })
        ));
    }

    /// 截断输入必须报 `Truncated`。
    #[test]
    fn truncated_is_error() {
        let stream = hex("edc94b0a84301040c1abf4d5e2d8d1c004073ff73730677021d4db3daa947fd3");
        assert_eq!(inflate(&stream, 9100), Err(InflateError::Truncated));
    }

    /// 保留块类型 BTYPE=11 必须报错。
    #[test]
    fn reserved_block_type_is_error() {
        // 0b111 = bfinal=1, btype=11
        assert_eq!(inflate(&[0x07], 16), Err(InflateError::ReservedBlockType));
    }

    /// 空输入必须报错而不是返回空。
    #[test]
    fn empty_input_is_error() {
        assert_eq!(inflate(&[], 16), Err(InflateError::Truncated));
    }

    /// 输出上限生效（防解压炸弹）。
    #[test]
    fn output_limit_is_enforced() {
        let stream = hex("737472862300");
        assert!(matches!(
            inflate_raw(&stream, 12, 4),
            Err(InflateError::OutputLimitExceeded { limit: 4 })
        ));
    }

    /// 回溯距离超出已有输出时必须报错（否则会读到别的内存）。
    #[test]
    fn distance_beyond_output_is_error() {
        // 固定块：先输出 1 个字节 'A'，然后引用距离 129（越过已有输出长度）
        let mut bw = BitWriter::new();
        bw.write(1, 1); // BFINAL
        bw.write(1, 2); // BTYPE=01 固定
        bw.write_fixed_literal(b'A');
        bw.write_fixed_len(257); // 长度码 257 = 长度 3
        bw.write_code(14, 5); // 距离码 14 → 基准 129
        bw.write(0, 7); // 7 位附加位全 0 → 距离 129
        let stream = bw.finish();

        match inflate(&stream, 16) {
            Err(InflateError::InvalidDistance(d)) => assert_eq!(d, 129),
            other => panic!("期望 InvalidDistance(129)，实际 {other:?}"),
        }
    }

    /// 非法长度码 286/287 必须报错。
    #[test]
    fn invalid_length_code_is_error() {
        let mut bw = BitWriter::new();
        bw.write(1, 1);
        bw.write(1, 2);
        bw.write_fixed_literal(b'A');
        bw.write_fixed_len(286); // 286 是保留码
        let stream = bw.finish();
        assert_eq!(
            inflate(&stream, 16),
            Err(InflateError::InvalidLengthCode(286))
        );
    }

    /// 非法距离码 30/31 必须报错。
    #[test]
    fn invalid_distance_code_is_error() {
        let mut bw = BitWriter::new();
        bw.write(1, 1);
        bw.write(1, 2);
        bw.write_fixed_literal(b'A');
        bw.write_fixed_len(257); // 长度 3
        bw.write_code(30, 5); // 距离码 30 是保留码
        let stream = bw.finish();
        assert_eq!(
            inflate(&stream, 16),
            Err(InflateError::InvalidDistanceCode(30))
        );
    }

    /// 固定码表自检：0..=287 每个符号编码后都能解回原值。
    #[test]
    fn fixed_table_roundtrip() {
        let (mut lit, _) = fixed_tables();
        for sym in 0u16..288 {
            let (code, len) = fixed_code_for(sym);
            let mut bw = BitWriter::new();
            bw.write_code(code, len);
            bw.write(0, 8); // 补 8 位，保证缓冲足够，避免误判截断
            let bytes = bw.finish();
            let mut br = BitReader::new(bytes);
            let got = lit.decode(&mut br).expect("固定码表解码失败");
            assert_eq!(got, sym, "固定码表符号 {sym} 解码错误");
        }
    }

    /// 建表时超订必须被拒绝。
    #[test]
    fn oversubscribed_table_rejected() {
        // 2 个 1 位码已经占满，再来一个 1 位码就超订
        let lengths = [1u8, 1, 1];
        assert_eq!(
            Huffman::build(&lengths).err(),
            Some(InflateError::OverSubscribed)
        );
    }

    /// 码长 > 15 必须被拒绝。
    #[test]
    fn too_long_code_rejected() {
        assert_eq!(
            Huffman::build(&[16u8]).err(),
            Some(InflateError::InvalidCodeLength(16))
        );
    }

    /// 反转位序的实现自检。
    #[test]
    fn reverse_bits_works() {
        assert_eq!(reverse_bits(0b001, 3), 0b100);
        assert_eq!(reverse_bits(0b1011, 4), 0b1101);
        assert_eq!(reverse_bits(0, 5), 0);
    }

    /// 回溯复制：距离小于长度（重叠）时也要正确。
    ///
    /// 直接用真实解压器验证，避免测试复制一份实现。
    #[test]
    fn copy_match_handles_overlap() {
        // 固定块：输出 "ab" 后再引用距离 2、长度 6 → "abababab"
        let mut bw = BitWriter::new();
        bw.write(1, 1); // BFINAL
        bw.write(1, 2); // BTYPE=01 固定
        bw.write_fixed_literal(b'a');
        bw.write_fixed_literal(b'b');
        // 长度码 260 = 长度 6（RFC 1951 §3.2.5：257→3, 258→4, 259→5, 260→6，均无附加位）
        bw.write_fixed_len(260);
        bw.write_code(1, 5); // 距离码 1 → 基准 2
        bw.write_fixed_len(256); // 块结束
        let stream = bw.finish();

        let out = inflate(&stream, 32).expect("应当解压成功");
        assert_eq!(out, b"abababab");

        // 距离 1、长度 5 → 单字节游程
        let mut bw = BitWriter::new();
        bw.write(1, 1);
        bw.write(1, 2);
        bw.write_fixed_literal(b'x');
        bw.write_fixed_len(259); // 长度码 259 = 长度 5，无附加位
        bw.write_code(0, 5); // 距离码 0 → 距离 1
        bw.write_fixed_len(256);
        let stream = bw.finish();

        let out = inflate(&stream, 32).expect("应当解压成功");
        assert_eq!(out, b"xxxxxx");
    }

    /// 随机输入不得 panic（只允许返回 Err）。
    #[test]
    fn random_input_does_not_panic() {
        // 固定种子的简易 LCG，保证测试可复现（不引入外部 crate）
        let mut state: u32 = 0x1234_5678;
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state
        };
        for _ in 0..400 {
            let len = (next() % 64) as usize;
            let data: Vec<u8> = (0..len).map(|_| (next() >> 16) as u8).collect();
            // 结果无关紧要，只要不 panic、不挂死
            let _ = inflate_raw(&data, 0, 4096);
            let _ = inflate_prefix(&data, 4);
        }
    }

    // ---- 测试辅助：固定码表的码字与比特写入器 ----

    /// 固定 Huffman 码表中某个符号的 `(码字, 位宽)`，MSB 语义。
    fn fixed_code_for(sym: u16) -> (u32, u32) {
        match sym {
            0..=143 => (0x30 + sym as u32, 8),            // 00110000..10111111
            144..=255 => (0x190 + (sym as u32 - 144), 9), // 110010000..
            256..=279 => (sym as u32 - 256, 7),           // 0000000..0010111
            _ => (0xC0 + (sym as u32 - 280), 8),          // 11000000..11000111
        }
    }

    struct BitWriter {
        out: Vec<u8>,
        acc: u64,
        n: u32,
    }

    impl BitWriter {
        fn new() -> Self {
            Self {
                out: Vec::new(),
                acc: 0,
                n: 0,
            }
        }

        /// 按 LSB 优先写入 `count` 位。
        fn write(&mut self, value: u32, count: u32) {
            self.acc |= (value as u64) << self.n;
            self.n += count;
            while self.n >= 8 {
                self.out.push((self.acc & 0xFF) as u8);
                self.acc >>= 8;
                self.n -= 8;
            }
        }

        /// 写入一个 MSB 语义的 Huffman 码字（反转后放进 LSB 优先的流里）。
        fn write_code(&mut self, code: u32, len: u32) {
            self.write(reverse_bits(code, len), len);
        }

        fn write_fixed_literal(&mut self, b: u8) {
            let (c, l) = fixed_code_for(b as u16);
            self.write_code(c, l);
        }

        fn write_fixed_len(&mut self, sym: u16) {
            let (c, l) = fixed_code_for(sym);
            self.write_code(c, l);
        }

        fn finish(mut self) -> Vec<u8> {
            if self.n > 0 {
                self.out.push((self.acc & 0xFF) as u8);
            }
            self.out
        }
    }
}
