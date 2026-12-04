//! MS ADPCM（`WAVE_FORMAT_ADPCM`，`wFormatTag = 0x0002`）分块解码。
//!
//! # 为什么单独一个模块，而不是塞进 [`crate::ima`]
//!
//! IMA ADPCM（tag 17）和 MS ADPCM（tag 2）是**两套完全不同的算法**：
//! 前者只有「一个预测值 + 一个 step 索引」，后者有「两个历史采样 + 一个
//! delta + 一张系数表」。共用任何一段解码循环都会把两边的边界条件搅在一起，
//! 而 tag 17 现在**已经能播 37 首 BGM**，不能为加 tag 2 去动它。
//!
//! # 这个解码器的存在理由（实测数据）
//!
//! 全库 `D:\ga\Dat` 里的 wav 有 **12872 个是 tag 2**（见
//! `docs/51` 的扫描输出），而本 crate 之前只认 tag 17：
//!
//! | 资源 | tag | 数量 |
//! |---|---|---|
//! | `ADV_BGM` | 17（IMA） | 37 |
//! | `ADV_SE` | 17（IMA） | 6 |
//! | `ADV_SE` | **2（MS）** | **89** |
//! | 语音 | **2（MS）** | 全部 |
//!
//! 也就是说：**没有这个模块，全部语音和 91% 的的音效是哑的**。
//!
//! # 块结构（★ 与 `docs/51`/任务书里的说法**不同**，这里是实测结果）
//!
//! 本节的每个字段都**先在 ffmpeg 上逐样本对拍验证过**才写进来
//! （30 个真文件，maxdiff = 0；另外用 `ffmpeg -c:a adpcm_ms` 现造的
//! 立体声样本也 maxdiff = 0）。与任务书/常见误记的三处差异，逐条列在下面，
//! 因为写错任何一条都会解出「长度正确但内容全错」的噪音 —— 那种 bug
//! 用长度断言抓不住。
//!
//! ```text
//! 每块 = nBlockAlign 字节（本作实测 1024 / 512 两种）
//!
//! ┌─ 块头（每声道 7 字节，但**字段分主序**，不是每声道一组）──────────┐
//! │ [0        .. ch      ]  bPredictor × ch   —— 整个字节，不是高低 nibble │
//! │ [ch       .. 3ch     ]  iDelta     × ch   —— **i16 小端**，不是 4 位   │
//! │ [3ch      .. 5ch     ]  iSamp1     × ch   —— i16 小端                 │
//! │ [5ch      .. 7ch     ]  iSamp2     × ch   —— i16 小端                 │
//! └──────────────────────────────────────────────────────────────────┘
//! ┌─ 数据区：剩余字节，每字节 2 个 nibble ─────────────────────────┐
//! │ 字节内**高 4 位在前**（时间上较早），低 4 位在后                │
//! │ 立体声：nibble 在声道间**逐样本交错**（L,R,L,R…）               │
//! └──────────────────────────────────────────────────────────────┘
//! ```
//!
//! ## ⚠ 三处与任务书不同的地方（都以实测为准）
//!
//! 1. **`bPredictor` 是整整一个字节**（取值 0..=6），**不是「高 4 位 predictor
//!    | 低 4 位 delta」**。实测全部 12872 个文件、抽样 48220 个块头，
//!    该字节的值域恰好是 `0..=6`，且高 4 位**恒为 0**、低 4 位才是 predictor ——
//!    如果按任务书「高 4 位」读，所有块的 predictor 都会是 0，等于整段音频
//!    都用系数 (256,0) 硬解，听起来像被严重压限过的杂音。
//! 2. **`iDelta` 是独立的 i16**（在 `[ch]` 处），不是塞在 predictor 字节的低
//!    4 位里。实测 `iDelta` 初值范围 `16..=5743`，显然超过 4 位能表示的 15。
//! 3. **块头是「字段主序」而不是「每声道 7 字节一组」**：双声道时布局是
//!    `pred[L] pred[R] delta[L] delta[R] samp1[L] samp1[R] samp2[L] samp2[R]`
//!    （共 14 字节）。用 ffmpeg 现造的立体声样本对拍，两种解释只有这一种
//!    maxdiff = 0，另一种的解释会让 `bPredictor` 取到 210 之类的非法值。
//!
//! 这三条不是「本作私有变体」—— 它就是**微软标准 MS ADPCM 的布局**；
//! 任务书那段描述是把 `bPredictor`/`bDelta` 记混成了 IMA ADPCM 的写法。
//!
//! # 每块解出多少样本
//!
//! ```text
//! samples_per_block = 2 + (block_align - 7·channels) · 2 / channels
//! ```
//!
//! 实测核对（**以 `fmt ` 里声明的值为准，公式只用于自检**）：
//!
//! | channels | block_align | 声明 wSamplesPerBlock | 公式 |
//! |---:|---:|---:|---:|
//! | 1 | 1024 | 2036 | 2 + 1017·2 = 2036 ✓ |
//! | 1 | 512 | 1012 | 2 + 505·2 = 1012 ✓ |
//! | 2 | 1024 | 1012 | 2 + 1010·2/2 = 1012 ✓ |
//!
//! 二者不一致说明格式假设错了，应当**报错而不是硬解**（同 [`crate::ima`] 的做法）。
//!
//! # 前两个样本来自块头，且顺序是 `iSamp2` 在前
//!
//! 块头里的 `iSamp1` 是**时间上较晚**的那一个（新），`iSamp2` 是较老的那一个。
//! 所以第 0 个输出样本是 `iSamp2`、第 1 个是 `iSamp1`。
//! 实测证据：`gadat011.pak#0` 的块头 `02 10 00 01 00 ff ff`（单声道）-
//! `pred=2`、`iDelta=16`、`iSamp1=1`、`iSamp2=-1`，而 ffmpeg 解出的前两个
//! 样本正是 `[-1, 1]` —— 顺序反过来就会变成 `[1, -1]`。
//!
//! # 预测 / 自适应
//!
//! ```text
//! n = nibble >= 8 ? nibble - 16 : nibble      // 4 位**有符号**
//! predictor = (samp1·coef0 + samp2·coef1) / 256   // ★ 向零截断，不是 >>
//! samp      = clamp_i16(predictor + n · delta)
//! samp2 = samp1;  samp1 = samp
//! delta = (ADAPTATION_TABLE[nibble] · delta) / 256
//! if delta < 16 { delta = 16 }
//! ```
//!
//! **除法必须向零截断**（C 的 `/` 语义），不能用 `>> 8`
//! （Rust 的 `>>` 对负数是算术右移 = 向负无穷取整）。两者在
//! `(samp1·coef0 + samp2·coef1)` 为负时差 1，而这类项在真实语音里到处都是。
//! 实测：一个 23 万样本的文件上，把 `/256` 换成 `>>8`，最大绝对差
//! 从 **0 涨到 101**（平均 14.6）—— 偏差会随着 delta 自适应越滚越大。
//!
//! # 系数表：优先用文件自带的
//!
//! `fmt ` 的 `cbSize` 之后依次是 `wSamplesPerBlock(2)` / `wNumCoef(2)` /
//! `wNumCoef` 对 `i16`。**实测结论**：全部 12872 个 tag=2 文件都带
//! `wNumCoef = 7`，且**七对系数与标准表逐字节相同**（见 [`STANDARD_COEFS`]）。
//! 所以对本作数据而言「用文件的表」和「用标准表」结果一致 —— 但实现仍然
//! **优先用文件里的表**：万一将来遇到 mod 换过的数据，硬编码会静默解错。
//! 标准表只作为「文件没带表」时的回退。

use crate::ima::downmix_to_mono;

/// `fmt ` 的 `wFormatTag`：MS ADPCM。
pub const WAVE_FORMAT_MS_ADPCM: u16 = 0x0002;

/// 标准系数表（七对 `i16`），来自 Microsoft ADPCM 规范。
///
/// 实测本作 **12872/12872** 个 tag=2 文件里带的表与它**完全相同**，
/// 所以这里的每个数都有两份独立证据。
pub const STANDARD_COEFS: [[i16; 2]; 7] = [
    [256, 0],
    [512, -256],
    [0, 0],
    [192, 64],
    [240, 0],
    [460, -208],
    [392, -232],
];

/// `bPredictor` 合法取值上界（含）。等于 [`STANDARD_COEFS`] 的项数减一。
pub const MAX_PREDICTOR: u8 = 6;

/// delta 的自适应表（16 项）。
///
/// 下标是**无符号** nibble（0..=15），所以这张表对 nibble 的正负是**对称**的：
/// `[0]..[3]` 与 `[13]..[15]` 都是 230，中间 `[8]` 最大（768）。
/// 也就是说：幅度大的 nibble（不论正负）会让 delta 变大，幅度小的让它变小。
pub const ADAPTATION_TABLE: [i32; 16] = [
    230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230,
];

/// delta 的下界。规范要求每次自适应后 `delta >= 16`，否则会衰减到 0
/// 而让波形「卡死」在预测值上再也动不了。
pub const MIN_DELTA: i32 = 16;

/// 系数表（可能来自文件，也可能是标准表的回退）。
///
/// 单独成类型而不是裸 `&[[i16; 2]]`：`bPredictor` 的合法范围是
/// 「表长 - 1」，越界必须判坏块。把「表」和「合法性判定」绑在一起，
/// 调用方就没法忘了查。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coefficients {
    /// 实际使用的系数对（前 `count` 项有效）。
    table: [[i16; 2]; 7],
    /// 有效项数（1..=7）。
    count: u8,
}

impl Coefficients {
    /// 标准表（文件没带表时的回退）。
    pub const STANDARD: Self = Self {
        table: STANDARD_COEFS,
        count: 7,
    };

    /// 从 `fmt ` 里解析出的系数对构造。
    ///
    /// # 参数
    ///
    /// - `pairs`：`wNumCoef` 对 `(coef0, coef1)`。
    ///
    /// # 为什么超过 7 对要报错而不是截断
    ///
    /// 本作实测恒为 7。多于 7 说明我们读 `fmt ` 的偏移错了（比如把别的字段
    /// 当成了 `wNumCoef`）—— 那种情况下截到 7 会让解码器「看起来能跑」，
    /// 但用的是一张假表。宁可报错。
    pub fn new(pairs: &[[i16; 2]]) -> Result<Self, MsAdpcmError> {
        if pairs.is_empty() || pairs.len() > STANDARD_COEFS.len() {
            return Err(MsAdpcmError::BadCoefCount(pairs.len()));
        }
        let mut table = STANDARD_COEFS;
        table[..pairs.len()].copy_from_slice(pairs);
        Ok(Self {
            table,
            count: pairs.len() as u8,
        })
    }

    /// 有效项数。
    ///
    /// 叫 `count` 而不是 `len`：这张表**永远不为空**（构造时已拒绝 0 项），
    /// 所以配一个 `is_empty` 会是个恒 `false` 的假接口 —— clippy 的
    /// `len_without_is_empty` 在这里提的正是「你该有个 is_empty」，
    /// 而正确答案是「这个概念在这里没有意义」。
    pub const fn count(&self) -> usize {
        self.count as usize
    }

    /// 取第 `i` 对系数。`i` 必须已通过 [`Self::is_valid_predictor`] 检查。
    #[inline]
    fn get(&self, i: usize) -> [i16; 2] {
        self.table[i]
    }

    /// `predictor` 是否在这张表的合法范围内。
    pub const fn is_valid_predictor(&self, predictor: u8) -> bool {
        (predictor as usize) < self.count as usize
    }
}

impl Default for Coefficients {
    fn default() -> Self {
        Self::STANDARD
    }
}

/// 由 `fmt ` 字段算出的分块参数。
///
/// 与 [`crate::ima::BlockLayout`] 分开：两者的块头长度、每块样本数公式都不同，
/// 混用一个结构体会让「拿 IMA 的 layout 去解 MS 块」这种错误在类型上无法发现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MsAdpcmLayout {
    /// 声道数（本作实测恒为 1，立体声路径用 ffmpeg 现造样本验证）。
    pub channels: u16,
    /// 每块字节数（`fmt ` 的 `nBlockAlign`，本作实测 1024 / 512）。
    pub block_align: u16,
    /// 每块解出的**每声道**样本数（`fmt ` 的 `wSamplesPerBlock`，以文件声明为准）。
    pub samples_per_block: u16,
}

/// MS ADPCM 参数错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsAdpcmError {
    /// 声道数不是 1 或 2。
    UnsupportedChannels(u16),
    /// `nBlockAlign` 连块头都放不下，或块头之后放不下哪怕一个 nibble。
    BadBlockAlign {
        /// `fmt ` 里的 `nBlockAlign`。
        block_align: u16,
        /// 声道数。
        channels: u16,
    },
    /// `wSamplesPerBlock` 与 `nBlockAlign` 推出来的值不一致。
    ///
    /// 本作真实数据上**从未发生**（1024/2036、512/1012 全部吻合），
    /// 一旦出现就说明格式假设错了，应当报错而不是硬解出点什么。
    SamplesPerBlockMismatch {
        /// `fmt ` 里声明的值，0 表示没声明（只靠公式推）。
        declared: u16,
        /// 由 `nBlockAlign` 推出的值。
        derived: u16,
    },
    /// `wNumCoef` 不是 `1..=7`。
    BadCoefCount(usize),
    /// 块头的 `bPredictor` 超出系数表范围（坏块）。
    ///
    /// # 为什么是错误而不是「夹到合法范围」
    ///
    /// 夹一个值进去会解出**听起来像正常音频的噪音**，而错误信息能直接指出
    /// 「第几个块、哪个声道、值是多少」。原版遇到坏块的行为未确认
    /// （见报告的「未确认项」），这里选「明确报错」，因为静默产噪音更难查。
    BadPredictor {
        /// 块序号（0 = `data` 里的第一块）。
        block: u32,
        /// 声道号。
        channel: u16,
        /// 读到的原始字节。
        predictor: u8,
    },
}

impl std::fmt::Display for MsAdpcmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedChannels(ch) => write!(f, "MS ADPCM 不支持 {ch} 声道（只支持 1/2）"),
            Self::BadBlockAlign {
                block_align,
                channels,
            } => write!(
                f,
                "nBlockAlign={block_align} 放不下 {channels} 声道的块头（7·ch）加数据"
            ),
            Self::SamplesPerBlockMismatch { declared, derived } => write!(
                f,
                "wSamplesPerBlock 声明 {declared}，但由 nBlockAlign 推出 {derived}"
            ),
            Self::BadCoefCount(n) => write!(f, "wNumCoef={n} 不在 1..=7 范围内"),
            Self::BadPredictor {
                block,
                channel,
                predictor,
            } => write!(
                f,
                "块 {block} 的声道 {channel} 的 bPredictor={predictor} 超出系数表范围（坏块）"
            ),
        }
    }
}

impl std::error::Error for MsAdpcmError {}

impl MsAdpcmLayout {
    /// 由 `fmt ` 字段构造。
    ///
    /// `declared` 传 `fmt ` 里的 `wSamplesPerBlock`；传 0 表示没声明，
    /// 此时用公式推（本作文件都带声明值）。
    pub fn new(channels: u16, block_align: u16, declared: u16) -> Result<Self, MsAdpcmError> {
        if channels != 1 && channels != 2 {
            return Err(MsAdpcmError::UnsupportedChannels(channels));
        }
        let ch = u32::from(channels);
        let ba = u32::from(block_align);
        let header = 7 * ch;
        // 块头之后至少要能放 1 个字节（2 个 nibble），否则这块解不出任何
        // 新样本，「ADPCM 块」这个词就名不副实了。真实的最后一块可能不满，
        // 但 nBlockAlign 是**格式声明**，它必须自洽。
        if ba <= header {
            return Err(MsAdpcmError::BadBlockAlign {
                block_align,
                channels,
            });
        }
        let derived = (2 + (ba - header) * 2 / ch) as u16;
        if declared != 0 && declared != derived {
            return Err(MsAdpcmError::SamplesPerBlockMismatch { declared, derived });
        }
        Ok(Self {
            channels,
            block_align,
            samples_per_block: derived,
        })
    }

    /// 每块解出的**交错**样本个数（所有声道合计）。
    pub const fn interleaved_len(&self) -> usize {
        self.samples_per_block as usize * self.channels as usize
    }

    /// 一个块头占多少字节（每声道 7 字节）。
    pub const fn header_len(&self) -> usize {
        7 * self.channels as usize
    }
}

/// 一个声道的解码状态。只在**块内**累积（每块从块头重新装载）。
#[derive(Debug, Clone, Copy)]
struct ChannelState {
    /// 上一块内最新的样本（`iSamp1`）。
    samp1: i32,
    /// 更早的那个样本（`iSamp2`）。
    samp2: i32,
    /// 当前量化步长，恒 >= [`MIN_DELTA`]。
    delta: i32,
    /// [`Coefficients`] 里的下标。
    predictor: u8,
}

impl ChannelState {
    /// 吃掉一个 nibble，产出下一个样本。
    ///
    /// 这里的每一步都对应模块文档里的公式；**不要**把 `/ 256` 改成 `>> 8`，
    /// 也不要把 `delta` 的更新写成 `saturating`（本作实测 delta 最大 17888，
    /// 远小于 `i32` 上限，饱和只会在坏数据上改变行为 —— 而坏数据本来就该报错）。
    #[inline]
    fn step(&mut self, nibble: u8, coefs: &Coefficients) -> i16 {
        let [c0, c1] = coefs.get(usize::from(self.predictor));
        // ★ 向零截断的除法（C 语义）。i64 中转只为避免 `samp·coef` 在极端
        // 数据上溢出 i32 —— 真实数据下 i32 就够，但溢出 panic 比慢一点更糟。
        let acc = i64::from(self.samp1) * i64::from(c0) + i64::from(self.samp2) * i64::from(c1);
        let predictor = (acc / 256) as i32;

        // nibble 是 4 位**有符号**数：8..=15 表示 -8..=-1。
        let signed = i32::from((nibble as i8) << 4 >> 4);
        let sample = (predictor + signed * self.delta).clamp(i32::from(i16::MIN), i32::from(i16::MAX));

        self.samp2 = self.samp1;
        self.samp1 = sample;

        // 自适应：注意用的是**无符号** nibble 下标。
        let next = (ADAPTATION_TABLE[usize::from(nibble)] * self.delta) / 256;
        self.delta = next.max(MIN_DELTA);

        sample as i16
    }
}

/// 解一个块，把**交错** i16 追加到 `out`，返回追加的样本个数。
pub fn decode_block(
    layout: MsAdpcmLayout,
    coefs: &Coefficients,
    block: &[u8],
    out: &mut Vec<i16>,
) -> Result<usize, MsAdpcmError> {
    decode_partial_block(layout, coefs, block, layout.samples_per_block, out)
}

/// 解一个块，只取前 `samples_wanted` 个**每声道**样本。
///
/// # 为什么需要截断
///
/// 最后一块经常不满一整块。`fact` 声明的总样本数才是「真实的音频长度」
/// （`docs/38` §6.2），照 [`crate::BlockReader`] 的既有策略：
/// **用样本数截断，而不是用字节数截断**。
///
/// # 坏块
///
/// `bPredictor` 超出系数表范围时返回 [`MsAdpcmError::BadPredictor`]，
/// 不 panic、也不尝试「夹到合法值」继续解。
pub fn decode_partial_block(
    layout: MsAdpcmLayout,
    coefs: &Coefficients,
    block: &[u8],
    samples_wanted: u16,
    out: &mut Vec<i16>,
) -> Result<usize, MsAdpcmError> {
    decode_partial_block_numbered(layout, coefs, block, samples_wanted, 0, out)
}

/// 带块序号的版本：错误信息里能指出是第几块（诊断坏数据用）。
///
/// 单块解码不需要序号，但流式解码（[`crate::BlockReader`]）需要 ——
/// 「第 834 块坏了」和「某一块坏了」在查数据问题时是两件事。
pub fn decode_partial_block_numbered(
    layout: MsAdpcmLayout,
    coefs: &Coefficients,
    block: &[u8],
    samples_wanted: u16,
    block_index: u32,
    out: &mut Vec<i16>,
) -> Result<usize, MsAdpcmError> {
    let before = out.len();
    let ch = layout.channels as usize;
    let header = layout.header_len();
    if block.len() < header {
        // 连块头都读不全：这块解不出任何样本（不是错误，是最后一块被截断）。
        return Ok(0);
    }

    // ── 1) 块头：**字段主序**。见模块文档的三处差异说明。
    let mut state = [ChannelState {
        samp1: 0,
        samp2: 0,
        delta: MIN_DELTA,
        predictor: 0,
    }; 2];
    for (c, st) in state.iter_mut().enumerate().take(ch) {
        let predictor = block[c];
        if !coefs.is_valid_predictor(predictor) {
            return Err(MsAdpcmError::BadPredictor {
                block: block_index,
                channel: c as u16,
                predictor,
            });
        }
        st.predictor = predictor;
        st.delta = i32::from(i16::from_le_bytes([
            block[ch + 2 * c],
            block[ch + 2 * c + 1],
        ]));
        // 自适应下界对**初值**同样成立：块头里 delta 写 0 的话，nibble 增量
        // 恒为 0，波形会卡死在预测值上再也动不了。夹到 16 是规范行为
        // （实测 delta0=0 的块，ffmpeg 的输出会立刻开始动，说明它也夹了）。
        st.delta = st.delta.max(MIN_DELTA);
        st.samp1 = i32::from(i16::from_le_bytes([
            block[3 * ch + 2 * c],
            block[3 * ch + 2 * c + 1],
        ]));
        st.samp2 = i32::from(i16::from_le_bytes([
            block[5 * ch + 2 * c],
            block[5 * ch + 2 * c + 1],
        ]));
    }

    let wanted = usize::from(samples_wanted).min(usize::from(layout.samples_per_block));
    if wanted == 0 {
        return Ok(0);
    }

    // ── 2) 前两个样本：`iSamp2` 是**较早**的那个，所以先出它。
    //
    // 整帧一起写（双声道时 ch0/ch1 的同一时刻必须相邻）。
    for st in state.iter().take(ch) {
        out.push(st.samp2 as i16);
    }
    if wanted == 1 {
        return Ok(out.len() - before);
    }
    for st in state.iter().take(ch) {
        out.push(st.samp1 as i16);
    }
    if wanted == 2 {
        return Ok(out.len() - before);
    }

    // ── 3) 数据区：全局 nibble 流，**高 4 位在前**，逐样本按声道轮转。
    //
    // ★ 这里不能「先把 ch0 的字节全解完再解 ch1」：那样解出的长度一样、
    // 但每个声道的波形会被另一声道的编码数据带偏（实测最大绝对差 44803）。
    //
    // 用一个**全局 nibble 下标**遍历，而不是「每声道一个游标」：交错正是
    // 「所有声道共用一条 nibble 流」这件事的直接表达。每声道各走各的游标
    // 也能写出同样长度的输出，但那等于把交错规则重复了两遍。
    let data = &block[header..];
    let total_nibbles = data.len() * 2;
    let mut nib_index = 0usize;
    let mut produced = 2usize;
    while produced < wanted && nib_index + ch <= total_nibbles {
        for st in state.iter_mut().take(ch) {
            let byte = data[nib_index / 2];
            // 字节内**高 4 位在前**：偶数下标取高 4 位，奇数取低 4 位。
            let nibble = if nib_index % 2 == 0 {
                byte >> 4
            } else {
                byte & 0x0F
            };
            out.push(st.step(nibble, coefs));
            nib_index += 1;
        }
        produced += 1;
    }

    Ok(out.len() - before)
}

/// 把一个块直接解成**单声道**（立体声取平均）。
///
/// 只是 [`decode_partial_block`] + [`crate::ima::downmix_to_mono`] 的组合。
/// 保留它是因为「块 → 单声道」是播放层唯一需要的形状，而降混策略
/// （取平均 vs 丢右声道）属于播放语义、不属于 ADPCM 算法 —— 两处各写一份
/// 会让那条策略有两份真相。降混实现直接复用 IMA 那份。
pub fn decode_block_mono(
    layout: MsAdpcmLayout,
    coefs: &Coefficients,
    block: &[u8],
    samples_wanted: u16,
) -> Result<Vec<i16>, MsAdpcmError> {
    let mut interleaved = Vec::with_capacity(layout.interleaved_len());
    decode_partial_block(layout, coefs, block, samples_wanted, &mut interleaved)?;
    Ok(downmix_to_mono(&interleaved, layout.channels))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 单声道块头：`[pred][delta i16][samp1 i16][samp2 i16]`（ch=1 时字段主序
    /// 退化成 7 字节顺序排列，和「每声道一组」看起来一样 —— 这正是双声道
    /// 才暴露差异的地方）。
    fn mono_block(pred: u8, delta: i16, samp1: i16, samp2: i16, payload: &[u8]) -> Vec<u8> {
        let mut b = vec![pred];
        b.extend_from_slice(&delta.to_le_bytes());
        b.extend_from_slice(&samp1.to_le_bytes());
        b.extend_from_slice(&samp2.to_le_bytes());
        b.extend_from_slice(payload);
        b
    }

    /// ★ **手算向量 1**（已与 ffmpeg 逐样本核对，maxdiff = 0）。
    ///
    /// 块头：`pred=0`(系数 256,0)、`delta=100`、`samp1=1000`、`samp2=500`
    /// 数据：`0x17 0x03 0x88 0x00` → nibble 流（高 4 位在前）
    /// `1, 7, 0, 3, 8, 8, 0, 0`
    ///
    /// | # | nib | predictor = acc/256 | 有符号 | delta入 | samp | delta出 |
    /// |---|---|---|---|---|---|---|
    /// | 头 0 | — | — | — | 100 | **500** (=samp2) | 100 |
    /// | 头 1 | — | — | — | 100 | **1000** (=samp1) | 100 |
    /// | 1 | 1 | 1000 | +1 | 100 | **1100** | 89 |
    /// | 2 | 7 | 1100 | +7 | 89 | **1723** | 213 |
    /// | 3 | 0 | 1723 | 0 | 213 | **1723** | 191 |
    /// | 4 | 3 | 1723 | +3 | 191 | **2296** | 171 |
    /// | 5 | 8 | 2296 | **-8** | 171 | **928** | 513 |
    /// | 6 | 8 | 928 | **-8** | 513 | **-3176** | 1539 |
    /// | 7 | 0 | -3176 | 0 | 1539 | **-3176** | 1382 |
    /// | 8 | 0 | -3176 | 0 | 1382 | **-3176** | 1241 |
    ///
    /// 第 5/nibble=8 那步是这套向量最关键的地方：`8` 是 4 位有符号里的
    /// **-8**（不是 +8）。当成 +8 会算出 3664，整条波形符号全错。
    #[test]
    fn known_vector_mono_block() {
        let block = mono_block(0, 100, 1000, 500, &[0x17, 0x03, 0x88, 0x00]);
        // 7 字节块头 + 4 字节数据 = 11；每声道样本数 = 2 + 4*2 = 10
        let layout = MsAdpcmLayout::new(1, 11, 0).expect("单声道 11 字节块合法");
        assert_eq!(layout.samples_per_block, 10);

        let mut out = Vec::new();
        let n = decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(n, 10);
        assert_eq!(out, vec![500, 1000, 1100, 1723, 1723, 2296, 928, -3176, -3176, -3176]);
    }

    /// 单声道一个满块 → 样本数 **精确等于** `wSamplesPerBlock`。
    ///
    /// 用真实的 44100Hz 形状（ba=1024、spb=2036）：块头 7 字节 + 1017 字节数据
    /// → 2034 个 nibble → 2 + 2034 = 2036。
    #[test]
    fn mono_full_block_yields_samples_per_block() {
        let spb = 2036u16;
        let mut block = mono_block(0, 16, 0, 0, &[0u8; 1024 - 7]);
        assert_eq!(block.len(), 1024);
        // 让 nibble 全是 0（幅度 0），避免数值噪声干扰「数个数」这件事
        for b in block.iter_mut().skip(7) {
            *b = 0x00;
        }
        let layout = MsAdpcmLayout::new(1, 1024, spb).expect("真实形状");
        assert_eq!(layout.samples_per_block, spb);

        let mut out = Vec::new();
        let n = decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(n, usize::from(spb), "一块必须解出 wSamplesPerBlock 个样本");
        assert_eq!(out.len(), usize::from(spb));
    }

    /// ★ 双声道：每声道样本数正确 + **交错顺序**正确。
    ///
    /// 这个向量同样与 ffmpeg 逐样本核对过（maxdiff = 0）：
    ///
    /// ```text
    /// 块头（字段主序 14 字节）：
    ///   pred   = [0, 1]                    // ch0 用 (256,0)，ch1 用 (512,-256)
    ///   delta  = [50, 60]
    ///   samp1  = [2000, -3000]
    ///   samp2  = [1000, -1000]
    /// 数据 = 11 22 0F F0
    /// 期望交错（L,R 交替）：1000,-1000, 2000,-3000, 2050,-4940, 2138,-6774,
    ///                       2138,-8655, 2103,-10536
    /// ```
    ///
    /// # 为什么这条能抓住「交错写错」
    ///
    /// 两个声道的 predictor 系数**不同**（0 → 256,0；1 → 512,-256），
    /// 所以一旦把「ch0 的所有 nibble 用在 ch1 上」，两条波形会立刻跑偏。
    /// 若只是把输出顺序写成「先左后右」，`out[1]` 就不是 -1000。
    #[test]
    fn stereo_block_interleaves_l_r_per_frame() {
        let mut block = Vec::new();
        block.extend_from_slice(&[0u8, 1]); // bPredictor × 2
        block.extend_from_slice(&50i16.to_le_bytes()); // delta ch0
        block.extend_from_slice(&60i16.to_le_bytes()); // delta ch1
        block.extend_from_slice(&2000i16.to_le_bytes()); // samp1 ch0
        block.extend_from_slice(&(-3000i16).to_le_bytes()); // samp1 ch1
        block.extend_from_slice(&1000i16.to_le_bytes()); // samp2 ch0
        block.extend_from_slice(&(-1000i16).to_le_bytes()); // samp2 ch1
        block.extend_from_slice(&[0x11, 0x22, 0x0F, 0xF0]);
        assert_eq!(block.len(), 18);

        // spb = 2 + (18 - 14) * 2 / 2 = 6
        let layout = MsAdpcmLayout::new(2, 18, 0).expect("双声道 18 字节块合法");
        assert_eq!(layout.samples_per_block, 6);
        assert_eq!(layout.header_len(), 14);

        let mut out = Vec::new();
        let n = decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(n, 12, "6 个样本/声道 × 2 声道");
        assert_eq!(
            out,
            vec![
                1000, -1000, // 帧 0 = (samp2_L, samp2_R)
                2000, -3000, // 帧 1 = (samp1_L, samp1_R)
                2050, -4940, 2138, -6774, 2138, -8655, 2103, -10536,
            ]
        );

        // 逐声道拆开看：L 与 R 必须是两条**独立**的数列
        let left: Vec<i16> = out.iter().step_by(2).copied().collect();
        let right: Vec<i16> = out.iter().skip(1).step_by(2).copied().collect();
        assert_eq!(left, vec![1000, 2000, 2050, 2138, 2138, 2103]);
        assert_eq!(right, vec![-1000, -3000, -4940, -6774, -8655, -10536]);
        assert_eq!(left.len(), usize::from(layout.samples_per_block));
        assert_eq!(right.len(), usize::from(layout.samples_per_block));
    }

    /// **坏块**（`bPredictor` 超出系数表）→ 返回错误，不 panic。
    ///
    /// 实测所有 12872 个真文件的 `bPredictor` 都落在 `0..=6`，
    /// 所以 7 及更大值只可能来自损坏/伪造数据。ffmpeg 也是**直接报错**
    /// （`ERROR: block_predictor[0] = 7`），不尝试继续解。
    #[test]
    fn bad_predictor_is_an_error_not_a_panic() {
        let layout = MsAdpcmLayout::new(1, 11, 0).unwrap();
        for bad in [7u8, 8, 112, 255] {
            let block = mono_block(bad, 100, 0, 0, &[0; 4]);
            let mut out = Vec::new();
            let e = decode_block(layout, &Coefficients::STANDARD, &block, &mut out)
                .expect_err("bPredictor 越界必须报错");
            assert_eq!(
                e,
                MsAdpcmError::BadPredictor {
                    block: 0,
                    channel: 0,
                    predictor: bad
                }
            );
            assert!(out.is_empty(), "报错时不该往输出里塞半成品");
        }

        // 双声道时坏的是 ch1，错误里要能指出是哪个声道
        let mut block = Vec::new();
        block.extend_from_slice(&[0u8, 200]); // ch1 的 predictor 非法
        block.extend_from_slice(&[0u8; 12]);
        block.extend_from_slice(&[0x11]);
        let layout = MsAdpcmLayout::new(2, 15, 0).unwrap();
        let mut out = Vec::new();
        assert_eq!(
            decode_block(layout, &Coefficients::STANDARD, &block, &mut out),
            Err(MsAdpcmError::BadPredictor {
                block: 0,
                channel: 1,
                predictor: 200
            })
        );
    }

    /// **delta 下界钳到 16**（已与 ffmpeg 核对：`[0,0,0,16,32,48]`）。
    ///
    /// 构造：`delta` 初值 16（已经在下界上），nibble 流 `0,1,1,1`。
    /// 若**不**钳下界，nibble=0 会让 delta 走 `230·16/256 = 14`，
    /// 于是三个 +1 nibble 的增量是 `14,14,14` → 输出 `[...0, 14, 28, 42]`。
    /// 钳住之后是 `16,16,16` → `[...0, 16, 32, 48]`。
    ///
    /// 这条断言的价值：`MIN_DELTA` 是「波形会不会逐渐卡死」的分界线，
    /// 去掉它解码器**照样能跑**，只是长静音段之后的弱音会越来越小。
    #[test]
    fn delta_is_clamped_to_lower_bound() {
        // 数据 0x01 0x11 → nibble 0,1,1,1
        let block = mono_block(0, 16, 0, 0, &[0x01, 0x11]);
        let layout = MsAdpcmLayout::new(1, 9, 0).unwrap(); // spb = 2 + 4 = 6
        assert_eq!(layout.samples_per_block, 6);

        let mut out = Vec::new();
        decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(out, vec![0, 0, 0, 16, 32, 48]);
        assert_ne!(
            out,
            vec![0, 0, 0, 14, 28, 42],
            "不钳下界会得到这条（delta 衰减到 14）—— 说明 MIN_DELTA 失效了"
        );
    }

    /// 块头里 `delta` 初值小于 16 也要钳住（实测 delta0=0 / -1 的块，
    /// ffmpeg 的输出会立刻开始变化，说明它同样把初值夹到了下界）。
    #[test]
    fn initial_delta_below_floor_is_clamped() {
        let layout = MsAdpcmLayout::new(1, 9, 0).unwrap();
        let mut a = Vec::new();
        let mut b = Vec::new();
        // delta=0 与 delta=16 必须解出完全一样的结果
        decode_block(
            layout,
            &Coefficients::STANDARD,
            &mono_block(0, 0, 0, 0, &[0x11, 0x11]),
            &mut a,
        )
        .unwrap();
        decode_block(
            layout,
            &Coefficients::STANDARD,
            &mono_block(0, 16, 0, 0, &[0x11, 0x11]),
            &mut b,
        )
        .unwrap();
        assert_eq!(a, b, "delta 初值 0 必须与 16 等价（都夹到下界）");
    }

    /// 溢出必须 **clamp 到 i16**，不能回绕。
    ///
    /// 实测 ffmpeg 对同一个块给出 `[0, 0, 32767, 32767, -32768, -32768]`：
    /// 正向 nibble 7 一步就冲到上限并停住，负向 nibble 8 一步冲到下限。
    /// 若回绕，后两个样本会变成 `32767` 附近的正数。
    #[test]
    fn overflow_saturates_instead_of_wrapping() {
        let block = mono_block(0, 5000, 0, 0, &[0x77, 0x88]);
        let layout = MsAdpcmLayout::new(1, 9, 0).unwrap();
        let mut out = Vec::new();
        decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        // 0x77 → nibble 7 (+7)，0x88 → nibble 8 (-8 有符号)
        assert_eq!(out, vec![0, 0, 32767, 32767, -32768, -32768]);
    }

    /// **除法必须是向零截断**，不是算术右移。
    ///
    /// 构造 `pred=3`（系数 192,64）、`samp1=-3`、`samp2=-1`：
    /// `acc = -3·192 + (-1)·64 = -640`。
    ///
    /// - 向零截断：`-640 / 256 = -2`
    /// - 算术右移：`-640 >> 8 = -3`
    ///
    /// nibble=0 时 `samp = predictor + 0 = predictor`，所以第 3 个样本
    /// 直接暴露这个选择。实测 ffmpeg 给 `-2`（整个文件的输出是 `[-1,-3,-2,-2]`）。
    ///
    /// # 为什么这条很重要
    ///
    /// 差 1 本身听不出来，但 delta 的自适应会把它放大：实测在 23 万样本的
    /// 真实语音上，用 `>>8` 会让最大绝对差从 0 涨到 **101**、平均 14.6。
    #[test]
    fn division_truncates_toward_zero() {
        let block = mono_block(3, 16, -3, -1, &[0x00]);
        let layout = MsAdpcmLayout::new(1, 8, 0).unwrap(); // spb = 2 + 2 = 4
        assert_eq!(layout.samples_per_block, 4);
        let mut out = Vec::new();
        decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(out, vec![-1, -3, -2, -2]);
        assert_ne!(out[2], -3, "-3 说明用了算术右移而不是向零截断除法");
    }

    /// `samples_wanted` 能精确截断，且截断后仍保持**整帧**（不会切出半个立体声帧）。
    #[test]
    fn truncation_by_samples_wanted() {
        let block = mono_block(0, 100, 1000, 500, &[0x17, 0x03, 0x88, 0x00]);
        let layout = MsAdpcmLayout::new(1, 11, 0).unwrap();
        for want in 1..=10u16 {
            let mut out = Vec::new();
            decode_partial_block(layout, &Coefficients::STANDARD, &block, want, &mut out).unwrap();
            assert_eq!(out.len(), usize::from(want), "wanted={want}");
        }

        // 双声道：任何 wanted 都必须输出整帧（长度 = wanted × 2）
        let mut block = Vec::new();
        block.extend_from_slice(&[0u8, 1]);
        block.extend_from_slice(&[50i16.to_le_bytes(), 60i16.to_le_bytes()].concat());
        block.extend_from_slice(&[2000i16.to_le_bytes(), (-3000i16).to_le_bytes()].concat());
        block.extend_from_slice(&[1000i16.to_le_bytes(), (-1000i16).to_le_bytes()].concat());
        block.extend_from_slice(&[0x11, 0x22, 0x0F, 0xF0]);
        let layout = MsAdpcmLayout::new(2, 18, 0).unwrap();
        for want in 1..=6u16 {
            let mut out = Vec::new();
            decode_partial_block(layout, &Coefficients::STANDARD, &block, want, &mut out).unwrap();
            assert_eq!(out.len(), usize::from(want) * 2, "wanted={want}");
        }
    }

    /// 过短 / 空块不许 panic，返回 0（真实数据里最后一块可能不满）。
    #[test]
    fn short_block_is_not_a_panic() {
        let layout = MsAdpcmLayout::new(1, 1024, 2036).unwrap();
        let mut out = Vec::new();
        assert_eq!(
            decode_block(layout, &Coefficients::STANDARD, &[], &mut out).unwrap(),
            0
        );
        assert!(out.is_empty());
        // 只有半个块头
        assert_eq!(
            decode_block(layout, &Coefficients::STANDARD, &[0u8; 4], &mut out).unwrap(),
            0
        );
        assert!(out.is_empty());

        // 块头完整但数据区空：只能解出块头自带的那 2 个样本
        let block = mono_block(0, 16, 111, 222, &[]);
        let mut out = Vec::new();
        let n = decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(n, 2);
        assert_eq!(out, vec![222, 111], "iSamp2 在前、iSamp1 在后");
    }

    /// 数据区不满一整块时，能解多少解多少，**不许越界读**。
    #[test]
    fn partial_data_area_yields_what_it_can() {
        let layout = MsAdpcmLayout::new(1, 1024, 2036).unwrap();
        // 7 字节块头 + 2 字节数据 = 4 个 nibble → 2 + 4 = 6 个样本
        let block = mono_block(0, 16, 0, 0, &[0x11, 0x11]);
        let mut out = Vec::new();
        let n = decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();
        assert_eq!(n, 6);
    }

    /// 布局参数校验（与真实数据形状对照）。
    #[test]
    fn layout_validation() {
        assert_eq!(
            MsAdpcmLayout::new(3, 1024, 0),
            Err(MsAdpcmError::UnsupportedChannels(3))
        );
        assert_eq!(
            MsAdpcmLayout::new(0, 1024, 0),
            Err(MsAdpcmError::UnsupportedChannels(0))
        );
        // 块头都放不下
        assert!(matches!(
            MsAdpcmLayout::new(1, 6, 0),
            Err(MsAdpcmError::BadBlockAlign { .. })
        ));
        assert!(matches!(
            MsAdpcmLayout::new(2, 14, 0),
            Err(MsAdpcmError::BadBlockAlign { .. })
        ));

        // 真实形状 1：单声道 44100Hz（本作 12719 个文件）
        let l = MsAdpcmLayout::new(1, 1024, 2036).expect("语音的真实参数");
        assert_eq!(l.samples_per_block, 2036);
        assert_eq!(l.header_len(), 7);
        assert_eq!(l.interleaved_len(), 2036);

        // 真实形状 2：单声道 22050Hz（本作 153 个文件）
        let l = MsAdpcmLayout::new(1, 512, 1012).expect("音效的真实参数");
        assert_eq!(l.samples_per_block, 1012);

        // 立体声形状（ffmpeg 现造样本实测）
        let l = MsAdpcmLayout::new(2, 1024, 1012).expect("立体声形状");
        assert_eq!(l.samples_per_block, 1012);
        assert_eq!(l.header_len(), 14);

        // 声明值与公式不符 → 报错（真实数据不触发）
        assert_eq!(
            MsAdpcmLayout::new(1, 1024, 2035),
            Err(MsAdpcmError::SamplesPerBlockMismatch {
                declared: 2035,
                derived: 2036
            })
        );
    }

    /// 系数表：文件自带的优先，非法项数报错。
    #[test]
    fn coefficients_from_file_and_validation() {
        assert_eq!(Coefficients::new(&STANDARD_COEFS).unwrap(), Coefficients::STANDARD);

        // 4 对系数是合法的（predictor 合法范围随之变成 0..=3）
        let four = Coefficients::new(&STANDARD_COEFS[..4]).unwrap();
        assert_eq!(four.count(), 4);
        assert!(four.is_valid_predictor(3));
        assert!(!four.is_valid_predictor(4), "表只有 4 项时 4 必须越界");

        assert_eq!(Coefficients::new(&[]), Err(MsAdpcmError::BadCoefCount(0)));
        let eight = [[0i16; 2]; 8];
        assert_eq!(Coefficients::new(&eight), Err(MsAdpcmError::BadCoefCount(8)));
    }

    /// **文件自带的系数表真的被用上了**（不是摆设）。
    ///
    /// 把 `coef[0]` 从 `(256,0)` 改成 `(128,128)`：`predictor` 从 `samp1`
    /// 变成 `(samp1+samp2)/2`。同一个块解出的值必须不同。
    ///
    /// # 为什么要这条
    ///
    /// 本作 12872 个文件的表和标准表完全相同，所以「有没有用文件的表」
    /// 在真实数据上**看不出来** —— 只能用手造的表证明代码路径通。
    #[test]
    fn file_supplied_coefficients_are_actually_used() {
        let block = mono_block(0, 100, 1000, 500, &[0x17, 0x03, 0x88, 0x00]);
        let layout = MsAdpcmLayout::new(1, 11, 0).unwrap();

        let mut standard = Vec::new();
        decode_block(layout, &Coefficients::STANDARD, &block, &mut standard).unwrap();

        let custom_pairs = [[128i16, 128], [512, -256], [0, 0], [192, 64], [240, 0], [460, -208], [392, -232]];
        let custom = Coefficients::new(&custom_pairs).unwrap();
        let mut other = Vec::new();
        decode_block(layout, &custom, &block, &mut other).unwrap();

        assert_ne!(
            standard, other,
            "换了系数表必须改变输出 —— 相同说明文件自带的表没被用上"
        );
        // 标准表下第 3 个样本是 1100；自定义表下 predictor=(1000+500)/2=750 → 850
        assert_eq!(standard[2], 1100);
        assert_eq!(other[2], 850);
    }

    /// 降混成单声道：取平均（与 IMA 同一策略，避免只在一侧的音效变哑）。
    #[test]
    fn mono_downmix_averages_channels() {
        let mut block = Vec::new();
        block.extend_from_slice(&[0u8, 1]);
        block.extend_from_slice(&[50i16.to_le_bytes(), 60i16.to_le_bytes()].concat());
        block.extend_from_slice(&[2000i16.to_le_bytes(), (-3000i16).to_le_bytes()].concat());
        block.extend_from_slice(&[1000i16.to_le_bytes(), (-1000i16).to_le_bytes()].concat());
        block.extend_from_slice(&[0x11, 0x22, 0x0F, 0xF0]);
        let layout = MsAdpcmLayout::new(2, 18, 0).unwrap();

        let mono = decode_block_mono(layout, &Coefficients::STANDARD, &block, 6).unwrap();
        assert_eq!(mono.len(), 6);
        // 帧 0 = (1000, -1000) → 0；帧 1 = (2000, -3000) → -500
        assert_eq!(mono[0], 0);
        assert_eq!(mono[1], -500);
    }

    /// ★ **端到端立体声**：块头是「字段主序」，nibble 逐样本交错。
    ///
    /// # 这个向量的来历
    ///
    /// 本作真实数据里 **12872 个 MS ADPCM 文件全部是单声道**（实测），
    /// 所以立体声路径在真实数据上**根本走不到**。为了不留下一条
    /// 「从没被验证过」的代码，这个块是**喂给 ffmpeg 解出来的**：
    /// 手造下面这 18 字节块 → 包成最小 wav → `ffmpeg -i pipe:0 -f s16le`，
    /// 期望值**直接抄 ffmpeg 的输出**，不是我手算的。
    ///
    /// ```text
    /// 块（18 字节，字段主序）：
    ///   pred  = [0, 3]        delta = [40, 70]
    ///   samp1 = [1000, -2000] samp2 = [500, -800]
    ///   数据  = 13 26 0B F4   → nibble 1,3,2,6,0,B,F,4
    /// ffmpeg 输出（交错）：500,-800, 1000,-2000, 1040,-1490, 1110,-1245,
    ///                      1110,-1926, 1083,-963
    /// ```
    ///
    /// # 它同时钉住两件事
    ///
    /// 1. **交错**：帧 0 是 `(samp2_L, samp2_R) = (500, -800)`；
    ///    若写成「先解完 L 再解完 R」，`out[1]` 会是 1000。
    /// 2. **声道状态互不串**：两声道 predictor 不同（0 → 系数 256,0；
    ///    3 → 系数 192,64），L 走 500→1000→1040…，R 走 -800→-2000→-1490…，
    ///    两条序列形状明显不同。
    ///
    /// # 反证（换错布局会怎样）
    ///
    /// 若按任务书说的「每声道 7 字节一组」去读同一个块，ch1 的 `bPredictor`
    /// 会读到 **0x26 = 38**（非法值）→ 直接判坏块。也就是说这个块对
    /// **布局**也有区分力，不只是对交错顺序。
    #[test]
    fn stereo_path_matches_ffmpeg_output() {
        let mut block = Vec::new();
        block.extend_from_slice(&[0u8, 3]); // bPredictor × 2
        block.extend_from_slice(&40i16.to_le_bytes()); // iDelta ch0
        block.extend_from_slice(&70i16.to_le_bytes()); // iDelta ch1
        block.extend_from_slice(&1000i16.to_le_bytes()); // iSamp1 ch0
        block.extend_from_slice(&(-2000i16).to_le_bytes()); // iSamp1 ch1
        block.extend_from_slice(&500i16.to_le_bytes()); // iSamp2 ch0
        block.extend_from_slice(&(-800i16).to_le_bytes()); // iSamp2 ch1
        block.extend_from_slice(&[0x13, 0x26, 0x0B, 0xF4]);
        assert_eq!(block.len(), 18);
        // 布局自检：ch1 的 predictor 在第 2 个字节（不是第 8 个）
        assert_eq!(block[1], 3, "字段主序：pred 连续排在最前");
        assert_eq!(
            i16::from_le_bytes([block[2], block[3]]),
            40,
            "delta 段紧接 pred 段"
        );

        let layout = MsAdpcmLayout::new(2, 18, 0).unwrap();
        let mut out = Vec::new();
        decode_block(layout, &Coefficients::STANDARD, &block, &mut out).unwrap();

        assert_eq!(
            out,
            vec![
                500, -800, // 帧 0 = (samp2_L, samp2_R)
                1000, -2000, // 帧 1 = (samp1_L, samp1_R)
                1040, -1490, 1110, -1245, 1110, -1926, 1083, -963,
            ],
            "立体声交错的期望值来自 ffmpeg 的输出"
        );
        assert_eq!(out[1], -800, "out[1] 必须是右声道 —— 1100 说明没交错");

        let left: Vec<i16> = out.iter().step_by(2).copied().collect();
        let right: Vec<i16> = out.iter().skip(1).step_by(2).copied().collect();
        assert_eq!(left, vec![500, 1000, 1040, 1110, 1110, 1083]);
        assert_eq!(right, vec![-800, -2000, -1490, -1245, -1926, -963]);
        assert_ne!(left, right, "两声道必须解出不同波形（证明状态没共用）");
    }
}
