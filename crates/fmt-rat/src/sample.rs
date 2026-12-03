//! 关键帧采样（在相邻两帧之间线性插值）。
//!
//! # 哪些字段插值、哪些不插 —— 这是本模块唯一需要判断的地方
//!
//! `docs/28` 只说了「key 有 10 个字段、`pos` 是时间」，**没有**说原版怎么在
//! 两帧之间过渡。所以这里的划分标准是「该字段是否是连续的量」+「有没有证据」，
//! 证据不足的一律**取前一帧原值**，并在这个文档里写明为什么 —— 猜一个好看的
//! 插值规则会让画面「看起来对」但与原版不符，那比不动更糟。
//!
//! | 字段 | 处理 | 理由 |
//! |---|---|---|
//! | `pt_x` / `pt_y` | **插值** | 屏幕坐标是连续量。不插值的话移动动画会跳格（60fps 下每帧 16ms，肉眼可见） |
//! | `stretch_x` / `stretch_y` | **插值** | 缩放百分比是连续量。`pqscr00` 的按钮展开 `(150,0)→(250,20)→(100,100)` 只有插值才平滑 |
//! | `diffuse` | **按 A/R/G/B 四通道分别插值** | 若把 `0xAARRGGBB` 当整数插值，`0x00FFFFFF → 0xFFFFFFFF` 会顺带改变 R/G/B（通道进位串位）。实测 38393 对相邻帧里 RGB **从不变化**、只有 A 在变，所以只有分通道插值才和原版一致 |
//! | `yaw` / `pitch` / `roll` | **不插值**（取前一帧） | 角度是模 360 的量，线性插值要先知道转向（`45 → 180` 是走 +135 还是 -225？）。原版转向**没有证据**，`docs/28` 把这三个字段标成 `[C]` 语义未验证 |
//! | `sound_id` | **不插值**（取前一帧） | 它是编号不是量，`301` 与 `303` 插值出 `302` 是错的声音 |
//! | `pos` | 取**前一帧**的 `pos` | 采样结果代表「`t` 时刻的状态」，时间戳保持为左侧关键帧更诚实；这样 `sample(t).pos <= t` 恒成立，可用于判「有没有越过下一个关键帧」 |
//!
//! 另外：`t` **恰好落在某个关键帧上**时直接返回该帧原值（不插值），
//! 保证采样在关键帧处与文件内容逐字节一致。

use crate::{Key, Rat};

/// 在 `a` 与 `b` 之间按 `num/den` 线性插值，**四舍五入到最近整数**。
///
/// 用 `i128` 算中间值而不是 `f64`：
/// * `f64` 只有 53 位尾数，`delta * num / den` 在极端值（`i32::MIN..MAX` 两端相距
///   `2^32`）上会丢精度，且不同平台/优化级别可能给出不同结果 —— 这是要进画面的数值，
///   不接受「差不多」；
/// * `i64` 也不够：`delta` 可达 `2^32`，乘上 `num`（可达 `u32::MAX`）就是 `2^64` 量级。
///
/// `den <= 0`（畸形轨道：两帧同 `pos`）或 `num <= 0` 时返回 `a`；
/// `num >= den` 时返回 `b`。调用方传进来的权重本来就落在 `[0, den]`。
pub fn lerp_i32(a: i32, b: i32, num: i64, den: i64) -> i32 {
    if den <= 0 || num <= 0 {
        return a;
    }
    if num >= den {
        return b;
    }
    let delta = i128::from(b) - i128::from(a);
    let scale = i128::from(den);
    let scaled = delta * i128::from(num);
    // 对称的四舍五入（负数不能直接截断，否则 -0.4 会变成 -1 而 0.4 变成 0）
    let rounded = if scaled >= 0 {
        (scaled + scale / 2) / scale
    } else {
        -((-scaled + scale / 2) / scale)
    };
    let v = i128::from(a) + rounded;
    // 权重在 [0,1] 内，结果必然落在两端之间；clamp 只是让类型转换不可能 panic
    v.clamp(i128::from(i32::MIN), i128::from(i32::MAX)) as i32
}

/// `0xAARRGGBB` 的四通道插值。
///
/// 分通道算，**不要**把整个 u32 当整数插值（那会在通道边界上进位串色）。
fn lerp_diffuse(a: u32, b: u32, num: i64, den: i64) -> u32 {
    let ch = |shift: u32| -> u32 {
        let x = ((a >> shift) & 0xFF) as i32;
        let y = ((b >> shift) & 0xFF) as i32;
        (lerp_i32(x, y, num, den) as u32) & 0xFF
    };
    (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

impl Rat {
    /// 取「tick `t` 时生效的那一帧」的**原值**（不插值）。
    ///
    /// 语义同 `tools/probe_rat.py` 的 `key_at()`：返回最后一个 `pos <= t` 的帧；
    /// `t` 早于首帧时返回首帧（场景开始前就摆在那里，而不是「不显示」）。
    /// 轨道为空时返回 `None`。
    pub fn key_at(&self, obj_index: usize, t: i64) -> Option<&Key> {
        let obj = self.objects.get(obj_index)?;
        obj.key_index_at(t).map(|i| &obj.keys[i])
    }

    /// 采样对象 `obj_index` 在 tick `t` 时的状态，**在相邻两帧之间线性插值**。
    ///
    /// 越界对象返回 `None`；轨道为空也返回 `None`（真实数据里 6440/6440 条轨道
    /// 都至少 1 帧，所以这条分支只有防御意义）。
    ///
    /// 各字段插不插值的理由见模块文档。`t` 早于首帧时返回首帧，
    /// 晚于末帧时返回末帧（**保持**而不是消失：`fade_out` 之后的事归调用方管）。
    pub fn sample(&self, obj_index: usize, t: u32) -> Option<Key> {
        let obj = self.objects.get(obj_index)?;
        let t = i64::from(t);

        let left_i = obj.key_index_at(t)?;
        let left = obj.keys[left_i];
        if i64::from(left.pos) == t {
            // 恰好命中关键帧：原样返回（与文件逐字节一致）
            return Some(left);
        }
        let Some(right) = obj.keys.get(left_i + 1) else {
            // 已越过末帧：保持末帧
            return Some(left);
        };

        let span = i64::from(right.pos) - i64::from(left.pos);
        let into = t - i64::from(left.pos);
        Some(Key {
            pos: left.pos,
            diffuse: lerp_diffuse(left.diffuse, right.diffuse, into, span),
            // 角度：转向未知，取前一帧（见模块文档）
            yaw: left.yaw,
            pitch: left.pitch,
            roll: left.roll,
            stretch_x: lerp_i32(left.stretch_x, right.stretch_x, into, span),
            stretch_y: lerp_i32(left.stretch_y, right.stretch_y, into, span),
            // 音效是编号，不是量
            sound_id: left.sound_id,
            pt_x: lerp_i32(left.pt_x, right.pt_x, into, span),
            pt_y: lerp_i32(left.pt_y, right.pt_y, into, span),
        })
    }
}
