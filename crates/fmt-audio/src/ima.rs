//! IMA ADPCM（`WAVE_FORMAT_IMA_ADPCM`，`wFormatTag = 0x11`）分块解码。
//!
//! # 为什么自己写，不用现成库
//!
//! 1. `vendor/` 里**没有任何**音频 crate（本项目离线构建，加依赖会直接卡死）。
//! 2. `docs/04 §11.2` 曾建议「直接透传给 `hound`」—— 那条建议是**错的**：
//!    `hound` 不支持 ADPCM。见 `docs/38` §11.4 的勘误。
//!
//! 算法本身很短（两张查表 + 一个 nibble 循环），自己写反而可控、可测。
//!
//! # 块结构（★ 立体声按 **4 字节整组** 交错，不是按样本交错）
//!
//! ```text
//! 块 = nBlockAlign 字节（本作实测全部 2048）
//!
//! ┌─ 块头：每个声道 4 字节 ─────────────────────────────────┐
//! │ ch0: [0..2]=初始样本 i16LE  [2]=step 索引 u8  [3]=保留     │
//! │ ch1: [4..6]=初始样本 i16LE  [6]=step 索引 u8  [7]=保留     │
//! └────────────────────────────────────────────────────────┘
//! ┌─ 数据区：每 4 字节 = 8 个样本 ──────────────────────────┐
//! │ 立体声：ch0 的 4 字节 → ch1 的 4 字节 → ch0 的 4 字节 → … │
//! │（**不是** L,R,L,R 逐样本交错 —— 这里是最容易写错的地方）    │
//! └────────────────────────────────────────────────────────┘
//! ```
//!
//! 每字节内**低 nibble 在前**（先出偶数号样本，再出奇数号样本）。
//!
//! # 一个块出多少样本
//!
//! `samples_per_block = (nBlockAlign - 4·nChannels) · 2 / nChannels + 1`
//!
//! 实测 `title.wav`：`(2048 - 8) · 2 / 2 + 1 = 2041`，与 `fmt ` 里的
//! `wSamplesPerBlock = 2041` 完全一致 —— 这条公式可以直接当自检用。
//!
//! # 每块独立重置
//!
//! IMA 的 predictor/step 状态**每块从块头重新装载**，所以解码器不需要跨块
//! 保存状态。这让「按块流式解码」天然成立，也是原版能一边读一边喂
//! DirectSound 的原因（`docs/38` §4.6 的 `sub_62041FC0`）。

/// `fmt ` 的 `wFormatTag`：IMA ADPCM。
pub const WAVE_FORMAT_IMA_ADPCM: u16 = 0x11;
/// `fmt ` 的 `wFormatTag`：线性 PCM。本作资源里没见到，但保留分支以防混入。
pub const WAVE_FORMAT_PCM: u16 = 0x01;

/// 规范里的 nibble → step 索引增量表。
///
/// 前后半区是**镜像**的：nibble 的 bit3 是符号位，低 3 位才是幅度档，
/// 所以 `[0..8]` 与 `[8..16]` 逐项相同。
const INDEX_TABLE: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];

/// 规范里的 89 级 step 表（对数刻度，每级约 1.1 倍）。
const STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

/// 一个声道的解码状态。
///
/// 只在**块内**累积；每块开头从块头重新装载，所以不需要跨块保存。
#[derive(Debug, Clone, Copy)]
struct ChannelState {
    /// 当前预测值（上一个样本）。
    predictor: i32,
    /// [`STEP_TABLE`] 的下标，0..=88。
    index: i32,
}

impl ChannelState {
    /// 吃掉一个 nibble，产出下一个样本。
    #[inline]
    fn step(&mut self, nibble: u8) -> i16 {
        let step = STEP_TABLE[self.index as usize];

        // 增量按位拼：低位 → step/8，然后 step/4、step/2、step。
        // 每一项都先做**整数右移**（规范如此），不是浮点乘。
        let mut diff = step >> 3;
        if nibble & 0x1 != 0 {
            diff += step >> 2;
        }
        if nibble & 0x2 != 0 {
            diff += step >> 1;
        }
        if nibble & 0x4 != 0 {
            diff += step;
        }
        // bit3 是符号位：置位表示往负方向走。
        if nibble & 0x8 != 0 {
            self.predictor -= diff;
        } else {
            self.predictor += diff;
        }
        // 必须夹回 i16：规范里预测值是 16 位有符号，累加可能溢出。
        self.predictor = self.predictor.clamp(i16::MIN as i32, i16::MAX as i32);

        // step 索引随 nibble 档位滑动，再夹回表范围。
        self.index = (self.index + INDEX_TABLE[nibble as usize]).clamp(0, 88);

        self.predictor as i16
    }
}

/// 由 `fmt ` 字段算出的分块参数。
///
/// 单独成结构体而不是裸数字：播放层要拿 `samples_per_block` 估循环缓冲尺寸，
/// 这里算错一次整条链就都错。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockLayout {
    /// 声道数（本作为 2）。
    pub channels: u16,
    /// 每块字节数（`fmt ` 的 `nBlockAlign`）。
    pub block_align: u16,
    /// 每块解出的**每声道**样本数。
    pub samples_per_block: u16,
}

/// 解码参数错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImaError {
    /// 声道数不是 1 或 2。
    UnsupportedChannels(u16),
    /// `nBlockAlign` 连块头都放不下，或块头之后不是 4 的倍数。
    BadBlockAlign {
        /// `fmt ` 里的 `nBlockAlign`。
        block_align: u16,
        /// 声道数。
        channels: u16,
    },
    /// `wSamplesPerBlock` 与 `nBlockAlign` 推出来的值不一致。
    ///
    /// 本作真实数据上**从未发生**（`title.wav` 等全部吻合），所以一旦出现
    /// 就说明格式假设错了，应当直接报错，而不是「硬解出点什么」。
    SamplesPerBlockMismatch {
        /// `fmt ` 里声明的值，0 表示没声明（只靠公式推）。
        declared: u16,
        /// 由 `nBlockAlign` 推出的值。
        derived: u16,
    },
}

impl BlockLayout {
    /// 由 `fmt ` 字段构造。
    ///
    /// `declared` 传 `fmt ` 里的 `wSamplesPerBlock`；没有这个字段（`cbSize` 为 0）
    /// 就传 0，表示只信公式。
    pub fn new(channels: u16, block_align: u16, declared: u16) -> Result<Self, ImaError> {
        if channels != 1 && channels != 2 {
            return Err(ImaError::UnsupportedChannels(channels));
        }
        let header = 4u32 * u32::from(channels);
        // 块头之后必须是 4 字节的倍数（每 4 字节 = 8 个样本/声道）。
        if u32::from(block_align) < header + 4 || (u32::from(block_align) - header) % 4 != 0 {
            return Err(ImaError::BadBlockAlign {
                block_align,
                channels,
            });
        }
        let derived = ((u32::from(block_align) - header) * 2 / u32::from(channels) + 1) as u16;
        if declared != 0 && declared != derived {
            return Err(ImaError::SamplesPerBlockMismatch {
                declared,
                derived,
            });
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

    /// 一个块头占多少字节。
    pub const fn header_len(&self) -> usize {
        4 * self.channels as usize
    }
}

/// 解一个块，把**交错** i16 追加到 `out`，返回追加的样本个数。
///
/// # 参数
///
/// - `block`：长度可以小于 `block_align`（最后一块常常不满，见
///   [`decode_partial_block`]）。绝不越界读。
/// - `out`：交错写的输出（`决定` 帧序：第 k 帧 = `out[(k*ch)..(k*ch+ch)]`）。
///
/// 结算后的样本数 = `min(samples_per_block, 这块实际能解出的样本数) * channels`。
pub fn decode_block(layout: BlockLayout, block: &[u8], out: &mut Vec<i16>) -> usize {
    let before = out.len();
    decode_partial_block(layout, block, layout.samples_per_block, out);
    out.len() - before
}

/// 解一个块，只取前 `samples_wanted` 个**每声道**样本。
///
/// # 为什么需要这个函数
///
/// 最后一块经常不满一整块。`title.wav` 的 `fact` 说总共 4414394 个样本，
/// 而 2163 个满块能装 4414683 个 —— 多出来 289 个不是音频，是块里的填充位。
/// 原版靠 `fact.dwSampleLength` 决定读多少（`docs/38` §6.2 的 `cksize` 计算），
/// 这里照做：**用样本数截断，而不是用字节数截断**。
pub fn decode_partial_block(
    layout: BlockLayout,
    block: &[u8],
    samples_wanted: u16,
    out: &mut Vec<i16>,
) -> usize {
    let before = out.len();
    let ch = layout.channels as usize;
    let header = layout.header_len();
    if block.len() < header {
        return 0;
    }

    // ── 1) 块头：每声道 4 字节（初始样本 i16LE + step 索引 u8 + 保留 u8）
    //
    // ★ 字段顺序是**微软标准**的 `predictor(i16LE) + index(u8) + reserved(u8)`，
    // 不是「index 在前」的变体。这条曾把整个解码器带偏：把 `[0]` 当 index 后，
    // 读到的其实是 predictor 的低字节（0..255），远超出 `[0, 88]` 的表范围，
    // 被 clamp 到 88 后 step 恒为 32767，每 nibble 增量上千 —— 一块之内就冲到
    // 满刻度并一直贴顶（`title.wav` 上 15.5% 的样本贴顶）。反过来把 `[2..4]`
    // 当 predictor，读到的是 index+reserved 两个小字节拼出的假初值，
    // 于是每块都从接近 0 起步、整段波形完全走形。
    let mut state = [ChannelState {
        predictor: 0,
        index: 0,
    }; 2];
    for (c, st) in state.iter_mut().enumerate().take(ch) {
        let base = c * 4;
        st.predictor = i16::from_le_bytes([block[base], block[base + 1]]) as i32;
        // 索引越界只可能出现在流损坏时：夹到合法范围，不 panic。
        st.index = i32::from(block[base + 2]).clamp(0, 88);
    }

    // 块头里那个初始样本本身就是**第 0 帧**，要先写出去（整帧一起写）。
    let wanted = usize::from(samples_wanted).min(usize::from(layout.samples_per_block));
    if wanted == 0 {
        return 0;
    }
    for st in state.iter().take(ch) {
        out.push(st.predictor as i16);
    }
    if wanted == 1 {
        return out.len() - before;
    }

    // ── 2) 数据区：每个声道 4 字节 → 8 个样本，整组按声道交错
    //
    // 关键：必须先把这个声道的 8 个样本全解出来，再和另一个声道的 8 个样本
    // 按帧交错。直接边解边 push 会把顺序写成
    // [ch0 s1..s8, ch1 s1..s8]，那是错的（会变成"先左后右"而不是"左右左右"）。
    let data = &block[header..];
    let groups_available = data.len() / (4 * ch);

    let mut produced = 1usize; // 已产出的每声道样本数（头样本算 1）
    let mut scratch = [[0i16; 8]; 2];
    for group in 0..groups_available {
        if produced >= wanted {
            break;
        }
        for c in 0..ch {
            let base = group * 4 * ch + c * 4;
            let mut st = state[c];
            for b in 0..4 {
                let byte = data[base + b];
                // 低 nibble 先出（偶数号样本），再出高 nibble。
                scratch[c][b * 2] = st.step(byte & 0x0F);
                scratch[c][b * 2 + 1] = st.step(byte >> 4);
            }
            state[c] = st;
        }
        // 按帧交错写出，并且按 wanted 截断（最后一块可能只用前几帧）。
        for k in 0..8 {
            if produced >= wanted {
                break;
            }
            for sc in scratch.iter().take(ch) {
                out.push(sc[k]);
            }
            produced += 1;
        }
    }

    out.len() - before
}

/// 把一个块的数据区**按声道拆成单声道**（立体声 → 取平均），生成单声道 i16。
///
/// # 为什么默认做「混成单声道」
///
/// 原版的 DirectSound 主缓冲就是**单声道 16-bit**（`docs/38` §4.2），
/// 并且 `acmStreamOpen` 的目标格式写死单声道 —— 也就是说**原版根本不出立体声**，
/// 左右声道信息在 ACM 那一步就被丢了。
///
/// 这里用一个更温和的做法：**取两声道平均**而不是直接丢右声道。
/// 理由：丢弃右声道会让某些「只在一侧」的音效变哑，而平均不会。
/// 听感差异在原版单声道输出下本来就不存在，本函数只是避免信息损失。
pub fn downmix_to_mono(interleaved: &[i16], channels: u16) -> Vec<i16> {
    match channels {
        0 | 1 => interleaved.to_vec(),
        ch => {
            let ch = ch as usize;
            let mut out = Vec::with_capacity(interleaved.len() / ch);
            for frame in interleaved.chunks_exact(ch) {
                let sum: i32 = frame.iter().map(|&s| i32::from(s)).sum();
                out.push((sum / ch as i32) as i16);
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一张**手算**的向量：单声道、1 个块、块头 + 4 字节。
    ///
    /// 手算过程（每步都列出来，方便对照查表实现有没有错）：
    ///
    /// | # | nibble | 当前 index → step | diff 组成 | predictor | 新 index |
    /// |---|---|---|---|---|---|
    /// | 0 | —（块头） | — | — | **0** | 0 |
    /// | 1 | 0x0 | 0 → 7 | 7>>3=0 | 0 | 0（+(-1) 夹到 0） |
    /// | 2 | 0x1 | 0 → 7 | 0 + 7>>2=1 | 1 | 0 |
    /// | 3 | 0x2 | 0 → 7 | 0 + 7>>1=3 | 4 | 0 |
    /// | 4 | 0x4 | 0 → 7 | 0 + 7=7 | **11** | 2 |
    /// | 5 | 0x8 | 2 → 9 | 9>>3=1，符号位 → 减 | **10** | 1 |
    /// | 6 | 0x0 | 1 → 8 | 8>>3=1 | **11** | 0 |
    /// | 7 | 0x0 | 0 → 7 | 7>>3=0 | **11** | 0 |
    /// | 8 | 0x0 | 0 → 7 | 7>>3=0 | **11** | 0 |
    ///
    /// 第 5 步是这套向量最有价值的地方：nibble `0x8` 只有符号位、没有幅度位，
    /// 所以 diff 只来自 `step>>3`，且方向为负 —— 写错符号位处理的话这一步就会变成 12。
    #[test]
    fn known_vector_mono_block() {
        // 块头（标准 IMA 布局）：初始样本 = 0x0000（i16LE）, index=0, reserved=0
        // 数据：0x10 → nibble [0x0, 0x1]；0x42 → [0x2, 0x4]；
        //       0x08 → [0x8, 0x0]；0x00 → [0x0, 0x0]
        let block = [0x00u8, 0x00, 0, 0, 0x10, 0x42, 0x08, 0x00];
        let layout = BlockLayout::new(1, 8, 0).expect("1 声道 8 字节块合法");
        assert_eq!(layout.samples_per_block, 9); // (8-4)*2/1+1

        let mut out = Vec::new();
        let n = decode_block(layout, &block, &mut out);
        assert_eq!(n, 9);
        assert_eq!(out, vec![0, 0, 1, 4, 11, 10, 11, 11, 11]);
    }

    /// 空数据 / 过短块不 panic，返回 0。
    #[test]
    fn short_block_is_not_a_panic() {
        let layout = BlockLayout::new(2, 16, 0).unwrap();
        let mut out = Vec::new();
        assert_eq!(decode_block(layout, &[], &mut out), 0);
        assert!(out.is_empty());
        // 只有一半块头
        assert_eq!(decode_block(layout, &[0u8; 4], &mut out), 0);
        assert!(out.is_empty());
    }

    /// `samples_wanted` 能正确截断（最后一块不满的核心）。
    #[test]
    fn truncation_by_samples_wanted() {
        let block = [0x00u8, 0x00, 0, 0, 0x10, 0x42, 0x08, 0x00];
        let layout = BlockLayout::new(1, 8, 0).unwrap();
        for want in 1..=9u16 {
            let mut out = Vec::new();
            decode_partial_block(layout, &block, want, &mut out);
            assert_eq!(out.len(), want as usize, "wanted={want}");
        }
    }

    /// 立体声：帧序必须是 (L,R),(L,R)…，而不是先 L 全排列再 R。
    ///
    /// 构造法：让 L 声道恒定输出 0（全 nibble=0x8、初值 0、step 递减到底），
    /// 让 R 声道从初值 1000 开始。若交错写错，`out[1]` 不会是 R 的第 1 个样本。
    #[test]
    fn stereo_is_interleaved_by_frame() {
        // 块头（标准布局）：ch0 初值 0, index=0；ch1 初值 -1000, index=0
        let init_r: i16 = -1000;
        let r = init_r.to_le_bytes();
        let mut block = vec![0x00u8, 0x00, 0, 0, r[0], r[1], 0, 0];
        // 4 字节 ch0（全 0x88 → 全负向小步，L 会往负走但起点 0）
        block.extend_from_slice(&[0x88, 0x88, 0x88, 0x88]);
        // 4 字节 ch1（全 0x77 → 全正向大步）
        block.extend_from_slice(&[0x77, 0x77, 0x77, 0x77]);
        let layout = BlockLayout::new(2, 16, 0).expect("2 声道 16 字节");
        assert_eq!(layout.samples_per_block, (16 - 8) * 2 / 2 + 1); // 9

        let mut out = Vec::new();
        decode_block(layout, &block, &mut out);
        assert_eq!(out.len(), 9 * 2);
        // 第 0 帧 = 两个声道的头样本
        assert_eq!(out[0], 0);
        assert_eq!(out[1], init_r);
        // 每个偶数下标属于 L（起点 0，只会往下），每个奇数下标属于 R（起点 -1000，往上）
        for k in 1..9 {
            let l = out[k * 2];
            let rr = out[k * 2 + 1];
            assert!(l <= 0, "L 只能往负走，k={k} 得到 {l}");
            assert!(rr >= init_r, "R 只会往上走，k={k} 得到 {rr}");
        }
        // 且 L/R 数列各自单调（同方向 nibble 单调）
        let ls: Vec<i16> = (0..9).map(|k| out[k * 2]).collect();
        let rs: Vec<i16> = (0..9).map(|k| out[k * 2 + 1]).collect();
        assert!(ls.windows(2).all(|w| w[1] <= w[0]), "L 应单调不增: {ls:?}");
        assert!(rs.windows(2).all(|w| w[1] >= w[0]), "R 应单调不减: {rs:?}");
    }

    /// ★ **块头字段顺序**的回归测试 —— 本 crate 历史上最贵的一个 bug。
    ///
    /// 标准微软 IMA ADPCM 的每声道块头是 4 字节：
    ///
    /// ```text
    /// [0..2] = 初始样本 predictor（i16 小端）
    /// [2]    = step 索引（u8，合法范围 0..=88）
    /// [3]    = reserved（u8，恒 0）
    /// ```
    ///
    /// 曾经被错写成 `[0]=index, [1]=reserved, [2..4]=predictor`。这个顺序在
    /// **全零块**上完全看不出来（两种解释都得到 index=0、predictor=0），
    /// 所以零块测试一路绿灯，直到真实数据才炸。
    ///
    /// 这里刻意构造一个**两种解释会得出不同结果**的块：
    /// - 正确解释：predictor = 0x1234（4660）、index = 0x20（32）
    /// - 错误解释：predictor = 0x0020（32）、index = 0x34（52）
    ///
    /// 断言第一个样本就是 4660 —— 一旦有人再把顺序写反，这条会立刻红。
    #[test]
    fn block_header_is_predictor_then_index() {
        // predictor = 0x1234（i16LE → [0x34, 0x12]）, index = 0x20, reserved = 0
        let mut block = vec![0x34u8, 0x12, 0x20, 0x00];
        // 4 字节数据区（nibble 全 0 → 每步只加 step>>3，幅度极小）
        block.extend_from_slice(&[0x00; 4]);
        let layout = BlockLayout::new(1, 8, 0).unwrap();

        let mut out = Vec::new();
        decode_block(layout, &block, &mut out);
        assert_eq!(
            out[0], 0x1234,
            "第 0 个样本必须是块头 [0..2] 的 i16LE predictor"
        );

        // index 读的是 [2]=0x20=32，step 表第 32 项 = 157。
        // nibble 0x0 的增量 = 157>>3 = 19，且 nibble 全 0 时 index 每步 -1。
        // 若误把 [0]=0x34=52 当 index，step 表第 52 项 = 1060，增量就是 132 —— 差 7 倍。
        assert_eq!(
            out[1],
            0x1234 + 19,
            "index 应取 [2]=32 → step=157 → 增量 19"
        );
        assert_ne!(
            out[1],
            0x1234 + 132,
            "不该把 [0]=0x34=52 当 index（那是 bug 的特征）"
        );
    }

    /// `BlockLayout` 的参数校验。
    #[test]
    fn layout_validation() {
        assert_eq!(
            BlockLayout::new(3, 2048, 0),
            Err(ImaError::UnsupportedChannels(3))
        );
        assert!(matches!(
            BlockLayout::new(2, 8, 0),
            Err(ImaError::BadBlockAlign { .. })
        ));
        assert!(matches!(
            BlockLayout::new(1, 3, 0),
            Err(ImaError::BadBlockAlign { .. })
        ));
        // 声明值与公式不符 → 报错（本作真实数据不会触发）
        assert_eq!(
            BlockLayout::new(2, 2048, 2040),
            Err(ImaError::SamplesPerBlockMismatch {
                declared: 2040,
                derived: 2041
            })
        );
        // 真实数据形状
        let l = BlockLayout::new(2, 2048, 2041).expect("title.wav 的真实参数");
        assert_eq!(l.samples_per_block, 2041);
        assert_eq!(l.interleaved_len(), 4082);
        assert_eq!(l.header_len(), 8);
    }

    /// 降到单声道：取平均，不是丢一路。
    #[test]
    fn downmix_averages_channels() {
        assert_eq!(downmix_to_mono(&[1, 3, -4, 4], 2), vec![2, 0]);
        assert_eq!(downmix_to_mono(&[1, 2, 3], 1), vec![1, 2, 3]);
        // 单边有声时不应该变哑（这正是「取平均」优于「丢右声道」的理由）
        assert_eq!(downmix_to_mono(&[100, 0], 2), vec![50]);
    }

    /// 解码器不会因为初值极端而溢出：块头塞 i16::MIN、index 拉满后照样待在 i16 里。
    ///
    /// 这里的关键不是「数值多大」而是「**没有回绕**」：i32 累加若不 clamp，
    /// 越过 32767 会变成负的极大值，听感上是刺耳的爆音。
    /// 断言「一路单调不减并最终顶在 32767」就同时证明了 clamp 生效。
    #[test]
    fn extreme_predictor_saturates_without_wrapping() {
        // 标准布局：predictor(i16LE, = i16::MIN) + index(88 = 最大 step 32767) + reserved
        let mut block = i16::MIN.to_le_bytes().to_vec();
        block.extend_from_slice(&[88u8, 0]);
        block.extend_from_slice(&[0x77; 4]); // 全正向大步（0x7 = 幅度拉满 + 符号位为 0）
        let layout = BlockLayout::new(1, 8, 0).unwrap();
        let mut out = Vec::new();
        decode_block(layout, &block, &mut out);
        assert_eq!(out.len(), 9);
        // 起点是 i16::MIN
        assert_eq!(out[0], i16::MIN);
        // 全程单调不减（正向 nibble 只加不减）
        assert!(
            out.windows(2).all(|w| w[1] >= w[0]),
            "应单调不减: {out:?}"
        );
        // 顶到上限后**停住**而不是回绕成负数
        assert_eq!(*out.last().unwrap(), i16::MAX, "应饱和在 i16::MAX: {out:?}");
    }
}
