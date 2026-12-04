//! 音量与淡入淡出 —— **纯函数，不碰设备**，所以能单测。
//!
//! # 为什么把这两件事单独拆出来
//!
//! 「gain → 衰减」「sin 包络」是**原版语义**（`docs/38` §3.2 / §4.7），
//! 它们跟 `waveOut` 无关，也跟容器无关。写成纯函数才能把
//! 「`-a3` 到底怎么变成振幅」「3000ms 淡入在第 1.5 秒是多少」这些
//! 只能靠听感验证的东西变成断言。
//!
//! # 原版的两个语义（都有地址证据）
//!
//! ## 1. `SetVolume` 的 mode 0 是**增益**，不是衰减
//!
//! `sub_62044640`（`0x62044640`）：
//!
//! ```c
//! if ( !a4 )            // mode == 0
//! {
//!   v8 = -a3;           // ★ 取负：增益 → DirectSound 的负分贝
//!   goto LABEL_8;
//! }
//! LABEL_8:
//! if ( v8 >= -4700 ) { if ( v8 > 0 ) v8 = 0; }   // clamp 上界 0
//! else                { v8 = -4700; }            // clamp 下界 -4700
//! ```
//!
//! 所以 `SetVolume(h, 700, 0, 0)` → DS 拿到 `-700` → `-7.0 dB`。
//! **数值越大声音越大**（屏幕滑块越往右，表里的值 3050→700 越小但音量越大，
//! 因为 700 的衰减量更小）。
//!
//! [`attenuation_centibels`] 就是这个取负 + clamp。
//!
//! ## 2. 淡变是 **sin 包络**，不是线性
//!
//! `sub_62042A00`（`0x62042A00`）存三个量：
//!
//! ```c
//! this[70] = now;                              // 起算时间
//! this[71] = a3 * 0.001 + this[70];            // 结束时间 = 起点 + 时长(秒)
//! this[72] = 3.1415926535 * 500.0 / a3;        // π·500 / 时长(ms)
//! ```
//!
//! `sub_62042CC0`（`0x62042CC0`）每 tick 重算：
//!
//! ```c
//! if ( this[71] > a2 )  v4 = sin((a2 - this[70]) * this[72]);
//! else                { v4 = 1.0; done = 1; }
//! if ( flag & 0x20 )     v4 = 1.0 - v4;        // 0x20 = 淡出方向
//! v5 = this[68] + (int)(this[69] * v4);        // 起点 + 距离 * 包络
//! ```
//!
//! 把单位对齐就看清楚了：`a2` / `this[70]` / `this[71]` 是**秒**（`a3*0.001`），
//! 所以 `this[72] = π·500/a3_ms = π/(2·dur_s)`，于是
//!
//! ```text
//! v4 = sin(π/2 · t / dur)        ← 0 → 1 的单调上升（四分之一周期）
//! ```
//!
//! 在 `t = dur` 时 `sin(π/2) = 1`，正好到位；淡出方向取 `1 - v4`，
//! 于是两个方向都是「先快后慢」的软曲线（比线性更贴听感）。
//!
//! > `docs/38` §4.7 的正文写「sin 半周期」，但**同一节的算式**推出来是
//! > 四分之一周期。以算式为准 —— 正文那句是措辞，算术是证据。
//! > [`Fade::level`] 就是那条算式。
//!
//! # 本文不改原版任何数值
//!
//! 默认音量 `700 / 179 / 658`（BGM / 语音 / 音效，`sub_40C650/660/670`）
//! 只作为常量暴露，**不做「听起来更响」的改写**。

/// `CDS::SetVolume` 的衰减下界（`-47.0 dB`，原版当作「无声」）。
///
/// 见 `docs/38` §3.2 的 `clamp [-4700, 0]` 与 §3.4 对「两个静音档」的解释：
/// `-4700` 是引擎定义的无声阈值，`-10000` 才是 DS 的硬件静音。
pub const MIN_ATTENUATION_CB: i32 = -4700;

/// 衰减上界（`0` = 满音量）。
pub const MAX_ATTENUATION_CB: i32 = 0;

/// BGM 默认增益（`sub_40C650` → `700`）。
///
/// 现在有两个真实调用方：[`crate::audio::PlayRequest::title_bgm`]（标题 BGM）、
/// 以及 [`crate::audio::adv_audio::Gains::DEFAULT`]（ADV 的 `\Bgm` 通道）。
#[allow(dead_code, reason = "原版配置块默认值；由 PlayRequest 与 adv_audio::Gains 引用")]
pub const DEFAULT_BGM_GAIN: i32 = 700;

/// 语音默认增益（`sub_40C660` → `179`）。
///
/// ⚠ **与任务书的说法相反**：任务书写「阶段 3 语音 658」，但 `docs/38`
/// 按地址抄下来的是 `sub_40C660() → 179` 对应配置块 `+28`（语音）。
/// 本仓采用 `docs/38` 的版本。依据见 [`crate::audio::adv_audio::Gains::DEFAULT`]。
#[allow(dead_code, reason = "原版配置块默认值；由 adv_audio::Gains::DEFAULT 引用")]
pub const DEFAULT_VOICE_GAIN: i32 = 179;

/// 音效默认增益（`sub_40C670` → `658`）。
///
/// ⚠ 同上，与任务书的「阶段 2 音效 179」相反。见
/// [`crate::audio::adv_audio::Gains::DEFAULT`]。
#[allow(dead_code, reason = "原版配置块默认值；由 adv_audio::Gains::DEFAULT 引用")]
pub const DEFAULT_SE_GAIN: i32 = 658;

/// 原版 `PlayWave` 的全局默认淡入时长（`0xBB8` = 3000 ms，exe 里出现 23 次）。
#[allow(dead_code, reason = "原版全局默认；阶段 3 的 BGM 接入会用到")]
pub const DEFAULT_FADE_IN_MS: u32 = 3000;

/// 增益 → DirectSound 衰减（**厘贝**，1 dB = 100 厘贝）。
///
/// 就是 `sub_62044640` 的 mode 0 分支：取负，然后夹到 `[-4700, 0]`。
///
/// ```
/// # use desktop::audio::gain::attenuation_centibels;
/// assert_eq!(attenuation_centibels(700), -700);   // 默认 BGM = -7.0 dB
/// assert_eq!(attenuation_centibels(0), 0);        // 0 = 满音量
/// assert_eq!(attenuation_centibels(-500), 0);     // 负增益 → 夹到 0
/// assert_eq!(attenuation_centibels(9000), -4700); // 超过 47dB → 夹到下界
/// ```
pub fn attenuation_centibels(gain: i32) -> i32 {
    // `saturating_neg`：`i32::MIN` 取负会溢出（debug 下 panic、release 下回绕成
    // 自己还是负数）。原版拿到的是一个普通 int，不会碰到 MIN，但我们的
    // 输入来自命令行，**必须**能安全处理任意 i32。
    gain.saturating_neg()
        .clamp(MIN_ATTENUATION_CB, MAX_ATTENUATION_CB)
}

/// 厘贝 → 线性振幅倍数（`1.0` = 满音量）。
///
/// 分贝的定义：`dB = 20·log10(amp)` ⇒ `amp = 10^(dB/20)`。
/// 厘贝是 1/100 dB，所以 `amp = 10^(cb/2000)`。
///
/// 用这个而不是「线性映射」：原版的音量轴本来就是 dB（DS 的 `SetVolume`
/// 单位就是厘贝），线性映射会让 `-4700` 变成「47% 音量」而不是「几乎没有」。
pub fn centibels_to_amplitude(cb: i32) -> f32 {
    let cb = cb.clamp(MIN_ATTENUATION_CB, MAX_ATTENUATION_CB);
    10f32.powf(cb as f32 / 2000.0)
}

/// 增益 → 线性振幅倍数（两步合一，播放层只调这个）。
pub fn gain_to_amplitude(gain: i32) -> f32 {
    centibels_to_amplitude(attenuation_centibels(gain))
}

/// 淡变方向。对应原版对象 flag 的 `0x20`（淡出）/ `0x10`（淡入）两位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeDirection {
    /// 淡入：包络 `sin(π/2·t/dur)`，0 → 1。
    In,
    /// 淡出：包络 `1 - sin(π/2·t/dur)`，1 → 0。
    Out,
}

/// 一次淡变（对应原版 `sub_62042A00` 存在对象里的那三个数）。
///
/// 用「时长 + 方向」表示，时间是调用方给的**相对秒数**（`elapsed_secs`），
/// 不自己读时钟 —— 这样能单测，也不会因为暂停/卡顿而漂移
/// （原版用绝对毫秒，但两者只用来算差值，等价）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// 淡变总时长（毫秒）。`0` 表示「不用淡变」——直接跳到终点。
    duration_ms: u32,
    /// 方向。
    direction: FadeDirection,
}

impl Fade {
    /// 造一个淡变。`duration_ms = 0` 时 [`Self::level`] 恒为终点值。
    pub const fn new(direction: FadeDirection, duration_ms: u32) -> Self {
        Self {
            duration_ms,
            direction,
        }
    }

    /// 淡入。
    pub const fn fade_in(duration_ms: u32) -> Self {
        Self::new(FadeDirection::In, duration_ms)
    }

    /// 淡出。
    ///
    /// 现在有真实调用方：[`crate::audio::player::PlayOptions::fade_out`]
    /// （换曲 / 关窗时的 100ms 收尾，对应原版 `StopWave` 的内置淡出）。
    /// 与淡入是**同一套 sin 包络的镜像**，这件事已被单测
    /// `fade_out_is_complement` 钉住。
    pub const fn fade_out(duration_ms: u32) -> Self {
        Self::new(FadeDirection::Out, duration_ms)
    }

    /// 时长（毫秒）。
    #[allow(dead_code, reason = "报告与测试用；播放路径自己算插值，不需要回读")]
    pub const fn duration_ms(&self) -> u32 {
        self.duration_ms
    }

    /// 方向。
    #[allow(dead_code, reason = "报告与测试用")]
    pub const fn direction(&self) -> FadeDirection {
        self.direction
    }

    /// 已经过了 `elapsed_secs` 秒时的包络值，范围 `[0, 1]`。
    ///
    /// 就是 `sub_62042CC0` 的那两行：
    ///
    /// ```text
    /// v4 = sin(elapsed * π·500 / duration_ms)      // elapsed 单位是秒
    /// if (淡出) v4 = 1 - v4
    /// ```
    ///
    /// `duration_ms == 0` 或 `elapsed >= duration` 时直接返回终点
    /// （1.0 淡入 / 0.0 淡出），与原版 `if (this[71] > a2) ... else { v4 = 1.0 }` 一致。
    ///
    /// `elapsed < 0` 按 0 处理（不返回负包络）：时长为 0 之外的负时间
    /// 只可能来自调用方算错，钳到起点是安全且可预期的。
    pub fn level(&self, elapsed_secs: f32) -> f32 {
        let elapsed = if elapsed_secs.is_finite() {
            elapsed_secs.max(0.0)
        } else {
            // NaN / ±inf 当作「已结束」：宁可直接到终点，也不要产出一个随机包络。
            f32::INFINITY
        };
        let done = self.duration_ms == 0 || elapsed >= self.duration_ms as f32 / 1000.0;

        // 起点：淡入从 0 开始（sin(0)），淡出从 1 开始（1 - sin(0)）。
        let curve = if done {
            1.0
        } else {
            let omega = std::f32::consts::PI * 500.0 / self.duration_ms as f32;
            (elapsed * omega).sin()
        };
        let v = match self.direction {
            FadeDirection::In => curve,
            FadeDirection::Out => 1.0 - curve,
        };
        v.clamp(0.0, 1.0)
    }
}

/// 把一块 `i16` 样本按 `amplitude` 缩放（原地），带**饱和**而不是回绕。
///
/// # 为什么必须饱和
///
/// 如果先算 `i16 * f32` 再 `as i16`，Rust 的 `as` 是饱和转换（这正是我们要的）；
/// 但若走 `transmute`/`wrapping` 之类，溢出会回绕成反相的大噪音。
/// 这里用 `clamp` + `round` 把语义钉死。
///
/// 振幅 `>= 1.0` 时直接返回（省一次乘法，也避免 `1.0000001` 造成的舍入噪音）。
///
/// # 为什么播放主路径不用它
///
/// 播放主路径用 [`write_pcm_ramped`]（带首尾插值，避免淡变出现台阶）。
/// 本函数是它的「无斜坡」等价物，用途有两个：
/// 1. 单测里当参照实现，证明 `write_pcm_ramped` 在无淡变时等价；
/// 2. 将来的静音/瞬时变音量（不需要插值的场合）。
#[allow(dead_code, reason = "斜坡版本的参照实现与单测基准；主路径用 write_pcm_ramped")]
pub fn apply_amplitude(samples: &mut [i16], amplitude: f32) {
    if amplitude >= 1.0 || !amplitude.is_finite() {
        return;
    }
    let a = amplitude.max(0.0);
    for s in samples.iter_mut() {
        let v = f32::from(*s) * a;
        *s = v.round().clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
    }
}

/// 把单声道 `i16` 写进小端 16-bit PCM 字节缓冲（`dst.len()` 必须正好 `samples.len()*2`）。
///
/// # 为什么单独有「带斜坡」的版本
///
/// 一个缓冲里可能装两块 PCM（缓冲 2048 帧 vs 块 2041 帧），
/// 如果整块用同一个音量值，淡变的曲线会变成**阶梯**：
/// 46ms 一步在 200ms 淡出里只有 4 级台阶，听感上是「咔」而不是「滑」。
///
/// [`write_pcm_ramped`] 在两次采样点之间做**线性插值**（不是逐样本算 sin），
/// 这样每块只需要 2 次 `sin`，但曲线是连续的。
///
/// 原版是每 8ms 更新一次音量（`docs/38` §4.3，`SetTimerEvent(..., 8u, ...)`），
/// 我们的插值粒度比它更细。
pub fn write_pcm_ramped(dst: &mut [u8], samples: &[i16], gain_amp: f32, start: f32, end: f32) {
    debug_assert_eq!(dst.len(), samples.len() * 2);
    let n = samples.len();
    if n == 0 {
        return;
    }
    // 只有两个端点相同时走快路径（绝大多数情况：没有淡变）。
    if (end - start).abs() < f32::EPSILON {
        let amp = gain_amp * start;
        if amp >= 1.0 {
            for (i, &s) in samples.iter().enumerate() {
                let b = s.to_le_bytes();
                dst[i * 2] = b[0];
                dst[i * 2 + 1] = b[1];
            }
            return;
        }
        let a = amp.max(0.0);
        for (i, &s) in samples.iter().enumerate() {
            let v = (f32::from(s) * a)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            let b = v.to_le_bytes();
            dst[i * 2] = b[0];
            dst[i * 2 + 1] = b[1];
        }
        return;
    }
    // 斜坡：用 `i/n` 的线性插值，避免 per-sample sin。
    let step = (end - start) / n as f32;
    let mut lvl = start;
    for (i, &s) in samples.iter().enumerate() {
        let amp = gain_amp * lvl;
        let v = if amp >= 1.0 {
            s
        } else {
            (f32::from(s) * amp.max(0.0))
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
        };
        let b = v.to_le_bytes();
        dst[i * 2] = b[0];
        dst[i * 2 + 1] = b[1];
        lvl += step;
        let _ = i;
    }
}

/// 把单声道 `i16` 追加成小端 16-bit PCM 字节。
///
/// 独立成函数是因为它是「解码输出 → 设备输入」的唯一格式转换点：
/// 原版 DS 主缓冲就是**单声道 16-bit**（`docs/38` §4.2），
/// 我们不做任何声道扩展，所以这里是 1:1 的样本数对应。
///
/// 主路径用 [`write_pcm_ramped`]（写进定长缓冲）；本函数是 `Vec` 版，
/// 单测里当「整块输出」的参照。
#[allow(dead_code, reason = "单测里当整块输出的参照；主路径写进定长缓冲")]
pub fn push_pcm_le16(out: &mut Vec<u8>, samples: &[i16]) {
    out.reserve(samples.len() * 2);
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认三路音量必须给出文档里那三个 dB 值。
    #[test]
    fn default_gains_match_documented_centibels() {
        assert_eq!(attenuation_centibels(DEFAULT_BGM_GAIN), -700);
        assert_eq!(attenuation_centibels(DEFAULT_VOICE_GAIN), -179);
        assert_eq!(attenuation_centibels(DEFAULT_SE_GAIN), -658);
    }

    /// clamp 两端都要生效（原版 `sub_62044640` 的两个分支）。
    #[test]
    fn attenuation_clamps_both_ends() {
        assert_eq!(attenuation_centibels(0), 0);
        assert_eq!(attenuation_centibels(-1), 0);
        assert_eq!(attenuation_centibels(i32::MIN), 0);
        assert_eq!(attenuation_centibels(4700), -4700);
        assert_eq!(attenuation_centibels(4701), -4700);
        assert_eq!(attenuation_centibels(i32::MAX), -4700);
    }

    /// dB → 线性振幅：几个可心算的锚点。
    #[test]
    fn centibels_to_amplitude_anchors() {
        assert!((centibels_to_amplitude(0) - 1.0).abs() < 1e-6, "0 dB = 1.0");
        // -6.0206 dB ≈ 0.5
        assert!((centibels_to_amplitude(-602) - 0.5).abs() < 1e-3, "-6dB ≈ 0.5");
        // -20 dB = 0.1
        assert!((centibels_to_amplitude(-2000) - 0.1).abs() < 1e-6, "-20dB = 0.1");
        // -47 dB ≈ 0.00447（原版的「静音」档，不是 0 —— 这点很重要）
        let silent = centibels_to_amplitude(MIN_ATTENUATION_CB);
        assert!(silent > 0.004 && silent < 0.005, "-47dB ≈ 0.0045，实际 {silent}");
    }

    /// 满音量时 `gain_to_amplitude(0) == 1.0`；默认 BGM 应该是 -7dB ≈ 0.447。
    #[test]
    fn gain_to_amplitude_for_default_bgm() {
        let a = gain_to_amplitude(DEFAULT_BGM_GAIN);
        assert!((a - 0.4467).abs() < 1e-3, "700 增益 = -7dB ≈ 0.4467，实际 {a}");
    }

    /// 淡入：0 → 1 单调上升，`t=dur` 恰好 1。**这就是 sin 包络的证据链**。
    #[test]
    fn fade_in_is_monotonic_quarter_period() {
        let f = Fade::fade_in(1000);
        assert!((f.level(0.0) - 0.0).abs() < 1e-6, "起点 0");
        // 半个时长：sin(π/4) = 1/√2 = 0.7071（线性会得到 0.5 —— 这就是能区分两者的断言）
        let mid = f.level(0.5);
        let quarter_wave_at_half = std::f32::consts::FRAC_1_SQRT_2;
        assert!(
            (mid - quarter_wave_at_half).abs() < 1e-3,
            "中点是 sin(π/4)={quarter_wave_at_half}，实际 {mid}"
        );
        // 四分之一时长：sin(π/8) = 0.3827
        let q = f.level(0.25);
        assert!((q - 0.38268).abs() < 1e-3, "1/4 点是 sin(π/8)=0.3827，实际 {q}");
        assert!((f.level(1.0) - 1.0).abs() < 1e-6, "终点 1");
        // 超过时长保持 1
        assert!((f.level(9.0) - 1.0).abs() < 1e-6, "超时保持 1");
        // 单调
        let mut prev = -1.0;
        for i in 0..=100 {
            let v = f.level(i as f32 / 100.0);
            assert!(v >= prev - 1e-6, "必须单调不减（t={i}）");
            prev = v;
        }
    }

    /// 淡出是淡入的镜像：1 → 0，两者互补。
    #[test]
    fn fade_out_is_complement() {
        let fin = Fade::fade_in(2000);
        let fout = Fade::fade_out(2000);
        assert!((fout.level(0.0) - 1.0).abs() < 1e-6, "淡出起点 1");
        for i in 0..=20 {
            let t = i as f32 / 20.0 * 2.0;
            let sum = fin.level(t) + fout.level(t);
            assert!((sum - 1.0).abs() < 1e-5, "两者互补（t={t}, sum={sum}）");
        }
        assert!((fout.level(2.0) - 0.0).abs() < 1e-6, "淡出终点 0");
    }

    /// 零时长 = 立刻到位（原版 `if (this[71] > a2)` 为假时直接给终点）。
    #[test]
    fn zero_duration_snaps() {
        assert!((Fade::fade_in(0).level(0.0) - 1.0).abs() < 1e-6);
        assert!((Fade::fade_out(0).level(0.0) - 0.0).abs() < 1e-6);
    }

    /// 3000ms 是原版全局默认（`0xBB8`）：第 1/3 处应该是 sin(π/6)=0.5。
    #[test]
    fn default_fade_matches_0xbb8() {
        let f = Fade::fade_in(DEFAULT_FADE_IN_MS);
        assert!(
            (f.level(1.0) - 0.5).abs() < 1e-3,
            "3s 淡入的第 1 秒 = sin(π/6) = 0.5"
        );
        assert_eq!(f.duration_ms(), 3000);
    }

    /// 饱和而不是回绕。
    #[test]
    fn apply_amplitude_saturates_not_wraps() {
        let mut s = [i16::MAX, i16::MIN, 0, 1000, -1000];
        apply_amplitude(&mut s, 1.0);
        assert_eq!(s, [i16::MAX, i16::MIN, 0, 1000, -1000], "1.0 不动");

        let mut s = [i16::MAX, i16::MIN];
        apply_amplitude(&mut s, 0.0);
        assert_eq!(s, [0, 0], "0.0 全静音");

        // 0.5 缩放后不能有负值溢出回绕
        let mut s = [i16::MIN, i16::MAX, -1, 1];
        apply_amplitude(&mut s, 0.5);
        assert!(s[0] < 0 && s[0] > -20000, "i16::MIN*0.5 仍是负的");
        assert!(s[1] > 16000, "i16::MAX*0.5 仍是正的");
    }

    /// 增益为 0 时电平不动（满音量不打折）。
    #[test]
    fn full_gain_leaves_samples_untouched() {
        let mut s = [12345i16, -23456, 0];
        let before = s;
        apply_amplitude(&mut s, gain_to_amplitude(0));
        assert_eq!(s, before);
    }

    /// `push_pcm_le16` 必须是小端 16-bit：1 个样本 = 2 字节。
    #[test]
    fn pcm_bytes_are_le16() {
        let mut out = Vec::new();
        push_pcm_le16(&mut out, &[0x0102i16, -2]);
        assert_eq!(out, vec![0x02, 0x01, 0xFE, 0xFF]);
    }

    /// 无淡变（start == end）时 `write_pcm_ramped` 必须与 `apply_amplitude` 等价。
    #[test]
    fn ramped_with_equal_endpoints_matches_plain() {
        let samples = [1000i16, -2000, 3000, -4000];
        let mut a = vec![0u8; 8];
        let mut b = vec![0u8; 8];
        write_pcm_ramped(&mut a, &samples, 0.5, 0.5, 0.5);
        let mut scaled = samples;
        apply_amplitude(&mut scaled, 0.25);
        let mut expect = Vec::new();
        push_pcm_le16(&mut expect, &scaled);
        assert_eq!(a, expect);
        // 满音量路径
        write_pcm_ramped(&mut b, &samples, 1.0, 1.0, 1.0);
        let mut expect2 = Vec::new();
        push_pcm_le16(&mut expect2, &samples);
        assert_eq!(b, expect2);
    }

    /// 斜坡必须**连续**：相邻样本的差值不能比「直算 sin」大太多。
    ///
    /// 这条是在验「不会出现阶梯」：如果把 46ms 的块当成一个音量台阶，
    /// 相邻样本之间会出现一次巨大的跳变。
    #[test]
    fn ramped_middle_is_smooth() {
        let n = 256;
        let samples: Vec<i16> = (0..n).map(|_| 10_000i16).collect();
        let mut dst = vec![0u8; n * 2];
        write_pcm_ramped(&mut dst, &samples, 1.0, 0.0, 1.0);
        let got: Vec<i16> = dst
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(got[0], 0, "起点 0");
        assert!(got[n - 1] > 9_900, "终点接近满幅，实际 {}", got[n - 1]);
        // 单调不减，且每步增量平缓（< 100）
        let mut prev = got[0];
        for (i, &v) in got.iter().enumerate().skip(1) {
            assert!(v >= prev, "斜坡必须单调（i={i}）");
            assert!((v - prev) <= 100, "台阶不能超过 100（i={i}，Δ={}）", v - prev);
            prev = v;
        }
    }
}
