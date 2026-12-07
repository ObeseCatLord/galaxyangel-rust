//! 画面变换效果：`\gFade` / `\gCut` / `\gFlash` / `\gShakeStart` / `\gShakeOff`
//! 与 `\SceneChg` 的过渡淡变。
//!
//! # 为什么单独一个模块
//!
//! 这五条指令的效果**全部是时间行为**（alpha 斜坡、50 ms 闪烁节拍、按周期换
//! 抖动偏移），而 `mod.rs` 只该关心"这一帧画什么"。把时间轴抽出来之后：
//!
//! * 每个效果的推进都是**纯函数** `tick(dt)` → 状态变化，能单元测试；
//! * `mod.rs` 只在 `sprites()` 里问三句话：遮罩是什么颜色/多不透明、
//!   抖动偏移是多少、名条与叠加层该不该显示。
//!
//! # 与原版的对应
//!
//! | 原版 | 这里 |
//! |---|---|
//! | 全屏矩形对象 `adv+61780`（`sub_429C40` / `sub_429660` 各建一次） | [`Effects::overlay`] |
//! | `adv+61776` 颜色（只有淡出时查表写） | [`Effects::fade_color`] |
//! | `adv+61772` 叠加层/名条档位（`sub_429930` 写） | [`Effects::place_visible`] / [`Effects::adv_overlay_visible`] |
//! | `adv+61748/61752` 振幅、`adv+61764` 周期 | [`Shake`] |
//! | 定时器回调 `sub_429880` / `sub_4294E0` | [`Effects::tick`] |
//!
//! # ⚠ 一个对象、两种效果
//!
//! 原版闪屏和淡变**共用同一个全屏矩形**（`adv+61780`）：任一方开始都会
//! `CGMan::CloseGObj` 掉旧的（`sub_429660` 开头与 `sub_429C40` 里都有）。
//! 所以这里 [`Overlay`] 是**一个** `Option` 而不是两个 —— 同时挂两个遮罩
//! 是原版做不到的事，做成两个字段会凭空造出"淡变 + 闪屏叠加"的行为。

use std::time::{SystemTime, UNIX_EPOCH};

/// 全屏遮罩的颜色表（`sub_429C40` 的 `switch`，见 `docs/48abc` §1.1.2）。
///
/// # 为什么按这个顺序
///
/// 原版是"索引 → `-1` / `-65536` / …"的 switch：索引 `1` = 白、`2` = 红、
/// `3` = 蓝、`4` = 绿、`5` = 品红、`6` = 黄、`7` = 青，**其余（含 0）= 黑**。
/// 这里把这个表摊成一个下标就是颜色索引的数组，`0` 位放黑 —— 于是
/// `COLOR_TABLE[idx]` 直接可用，不需要再写一层 `match`（少一处可能与
/// 原版走偏的分支）。
///
/// 语料实测只用到 `0`（黑，大量）、`1`（白）、`4`（绿）：其余 4 个是
/// **代码存在但语料里 0 样本**的项，照抄而非删除。
const COLOR_TABLE: [[u8; 3]; 8] = [
    [0, 0, 0],       // 0 / 其他 → 黑（-16777216）
    [255, 255, 255], // 1 白（-1）
    [255, 0, 0],     // 2 红（-65536）
    [0, 0, 255],     // 3 蓝（-16776961）
    [0, 255, 0],     // 4 绿（-16711936）
    [255, 0, 255],   // 5 品红（-65281）
    [255, 255, 0],   // 6 黄（-256）
    [0, 255, 255],   // 7 青（-16711681）
];

/// 颜色索引 → 颜色表下标（负数、越界都折到 0 = 黑）。
///
/// 原版 `switch` 的 `default` 就是黑，所以"认不出的索引"与"索引 0"在
/// 画面上完全等价 —— 这里如实折成同一个值，而不是报错或跳过整条指令。
fn color_index(idx: i32) -> usize {
    match idx {
        1..=7 => idx as usize,
        _ => 0,
    }
}

/// 一条待播放的画面效果指令（驱动层排队，表现层执行）。
///
/// # 为什么排队而不是在驱动里直接执行
///
/// 与 `\Rat*` 的 `rat_commands` 完全同一条理由：驱动层「不碰文件、不碰 GPU」，
/// 也没有时间轴。它只把 `rt-vm` 交出来的动作翻成这个强类型队列，
/// 由 `mod.rs` 在拿到 `&mut Renderer` 的路径上取走执行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// `\gFade(方向, 颜色, atof秒)`：全屏色块淡变。**阻塞**。
    ///
    /// `ms` 来自 `rt-vm` 已换算好的毫秒（`秒 × 1000`）。
    Fade {
        /// `true` = 淡入（遮罩退去），`false` = 淡出（遮罩盖住）。
        fade_in: bool,
        /// 颜色索引。**只在淡出时生效**：淡入用的是上一次淡出设的颜色
        /// （原版 `sub_429C40` 只在 `a2 == 0` 时查表，见 [`Effects::fade_color`]）。
        color: i32,
        /// 时长（毫秒）。
        ms: u32,
    },
    /// `\gCut(档位)`：画面叠加层与名条显隐（`sub_427480` + `sub_427000`）。**不阻塞**。
    ///
    /// `1` = 显示，其余（`0` / `2` / …）= 隐藏。原版 `sub_427480` 只调 `Show`，
    /// `sub_427000` 同时控制两个叠加层 GObj（`adv+61572/61576`）的显隐。
    Cut { mode: i32 },
    /// `\gFlash(颜色, 次数, arg2)`：闪屏。**不阻塞**。
    Flash {
        color: i32,
        count: i32,
        /// 【未确认】原版无消费点，原样保留仅供核对。
        arg2: Option<i64>,
    },
    /// `\gShakeStart(振幅X, 振幅Y, 周期, atof秒)`：开始抖动。**不阻塞**。
    ShakeStart {
        amp_x: i32,
        amp_y: i32,
        period: i32,
        arg3_x10: Option<i64>,
    },
    /// `\gShakeOff()`：停止抖动并复位坐标。**不阻塞**。
    ShakeOff,
    /// `\SceneChg` 的黑场/白场过渡：新背景从整片 `color` 淡入到透明，600 ms。
    ///
    /// 由驱动层把 `transition ∈ {1,2}` 换算过来（`1` → 黑、`2` → 白，
    /// 依据 `sub_424010` 的 `sub_429C40(0, 600, v2 == 2)`：第 4 参在
    /// `transition == 2` 时是 `1`，而 `1` 在白场色表里）。
    ///
    /// ⚠ **与原版的差别（未确认）**：原版 `transition 1/2` 会先淡出
    /// 600 ms、换图、再淡入 600 ms（`sub_424010` 起淡出，`sub_424070` 起
    /// 淡入，两处都是 `sub_427AA0(600)`）。这里**只做可见的淡入那一半**，
    /// 不做"换图前先黑屏 600 ms" —— 因为我们换图是即时的，加一段
    /// "先盖住旧图"的等待会让换背景多停 600 ms，而这段时间没有被验证过。
    /// 宁可少做一个半程，也不编一个时序。
    SceneFade { color: i32 },
}

/// 全屏遮罩当前状态。
///
/// 对应原版那**一个** `adv+61780` 对象：闪屏与淡变互斥（见模块文档）。
#[derive(Debug, Clone, Copy, PartialEq)]
enum Overlay {
    /// 淡变进行中。`alpha` 从 0 涨到 255（淡出）或从 255 降到 0（淡入）。
    Fade {
        /// 颜色表索引（已折过，恒 `0..=7`）。
        color: usize,
        /// 起点 alpha（淡出 0 / 淡入 255）。
        from: f32,
        /// 终点 alpha（淡出 255 / 淡入 0）。
        to: f32,
        /// 总时长（毫秒）。`0` 不可能出现 —— 构造时已钳到 `>= 1`。
        total: f32,
        /// 已播（毫秒）。
        elapsed: f32,
    },
    /// 闪屏进行中。
    Flash {
        color: usize,
        /// 总闪烁次数（`adv+536`）。
        count: i32,
        /// 已走完的半拍数（原版 `adv+61792`，从 0 开始累加）。
        half_ticks: i32,
        /// 每个半拍的时长（毫秒；通常 50 ms，`time_scale_clamp` 时为 1 ms）。
        half_ms: f32,
        /// 当前半拍已播（毫秒）。
        elapsed: f32,
    },
}

/// 抖动的运行状态（原版 `adv+61740/61744/61748/61752/61764` 一组字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shake {
    /// 振幅 X（`max(arg0, 2)`）。
    amp_x: i32,
    /// 振幅 Y（`max(arg1, 2)`）。
    amp_y: i32,
    /// 换一次偏移的周期（毫秒，`max(100*arg2, 50)`）。
    period_ms: i32,
    /// 距上次换偏移已过（毫秒）。
    elapsed: i32,
    /// 当前偏移（原版每次 `CGMan::Move(bg, base + dx, base + dy)`）。
    offset: (i32, i32),
}

/// 画面效果的总状态机。
///
/// 全部字段都有"没有效果"的默认值，所以 [`Effects::new`] 之后立刻调用
/// `tick` / `overlay` / `shake_offset` 都是安全的，不需要 `Option<Effects>`。
pub struct Effects {
    /// 当前全屏遮罩（`None` = 不画）。
    overlay: Option<Overlay>,
    /// 淡出用过的颜色索引（原版 `adv+61776`）。
    ///
    /// **淡入复用它**：`sub_429C40` 只在 `a2 == 0`（淡出）时按颜色表写这个
    /// 字段，淡入路径的 `a4` 写死 0 且**不被读取** —— 也就是说原版的
    /// `\gFade(1, 颜色, 秒)` **颜色参数被丢弃**，淡入用的是上一次淡出设的颜色。
    /// 语料里 `\gFade(0,…)` → `\SceneChg` → `\gFade(1,…)` 这种配对
    /// （`docs/48abc` §1.2 的样本）正好靠这条语义才连贯。
    fade_color: i32,
    /// 名条显隐档位（原版 `adv+61772`）。
    ///
    /// 初值 `1`：`sub_42B0D0` 一类的初始化里写的就是 1（`32329` 行
    /// `*(this + 61772) = 1`），即**开局名条是显示的**。
    cut_mode: i32,
    /// 抖动状态（`None` = 没在抖）。
    shake: Option<Shake>,
    /// 抖动用的伪随机状态。
    ///
    /// 原版是 `srand(time(0))` + `rand() % amp - amp / 2`。这里是
    /// 32 位 xorshift：**行为上等价**（每周期给一个均匀的 `0..amp` 偏移），
    /// 但**数列必然不同** —— 原版的 `rand()` 是 MSVC 的 LCG，序列可复现，
    /// 而我们没有那份实现。抖动是纯视觉噪声，逐帧数值不同不影响观感，
    /// 所以不为此去复刻 MSVC 的 `rand()`；如实标在这里而不是假装一致。
    rng: u32,
    /// `sub_427AA0` 时长钳制（Ctrl 快进或关闭动画时，非零淡变/闪屏时长折为 1 ms）。
    time_scale_clamp: bool,
}

impl Default for Effects {
    fn default() -> Self {
        Self::new()
    }
}

impl Effects {
    /// 建一个"什么都没在播"的状态。
    pub fn new() -> Self {
        // 种子取纳秒：抖动不需要可复现（见 `rng` 字段的说明），
        // 只要两次运行不会永远走出同一条轨迹。
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() ^ d.as_secs() as u32)
            .unwrap_or(0x9E37_79B9);
        Self {
            overlay: None,
            fade_color: 0,
            cut_mode: 1,
            shake: None,
            rng: seed | 1,
            time_scale_clamp: false,
        }
    }

    /// 设置 `sub_427AA0` 时长钳制（`true` 时所有非零淡变与闪屏半拍时长折为 1 ms）。
    #[allow(dead_code, reason = "Step 3 Batch 2 D6 接线前预留")]
    pub(super) fn set_time_scale_clamp(&mut self, clamp: bool) {
        self.time_scale_clamp = clamp;
    }

    /// 推进一步效果指令。
    pub fn apply(&mut self, cmd: Command) {
        match cmd {
            Command::Fade {
                fade_in,
                color,
                ms,
            } => {
                // 淡出才记颜色；淡入沿用上一次（原版行为，见 `fade_color`）。
                if !fade_in {
                    self.fade_color = color;
                }
                let idx = color_index(self.fade_color);
                // `sub_429C40` 开头 `if (!a3) a3 = 1` —— 时长 0 被抬到 1 ms；
                // `sub_427AA0` 在 `time_scale_clamp` 时也把时长钳到 1 ms。
                let total = if self.time_scale_clamp {
                    1.0
                } else {
                    ms.max(1) as f32
                };
                self.overlay = Some(Overlay::Fade {
                    color: idx,
                    from: if fade_in { 255.0 } else { 0.0 },
                    to: if fade_in { 0.0 } else { 255.0 },
                    total,
                    elapsed: 0.0,
                });
            }
            Command::Cut { mode } => {
                // 不碰 `overlay`：原版的档位只是"名条该不该显示"，
                // 与全屏矩形无关（`sub_427480` 里是两段独立代码）。
                self.cut_mode = mode;
            }
            Command::Flash { color, count, .. } => {
                // D8：原版 `sub_429880` 判断 `(v4 >> 1) < count`；
                // `count <= 0` 时 `count.max(0)` 让第 1 个半拍结束即关闭遮罩。
                let count = count.max(0);
                let half_ms = if self.time_scale_clamp {
                    1.0
                } else {
                    FLASH_HALF_MS
                };
                self.overlay = Some(Overlay::Flash {
                    color: color_index(color),
                    count,
                    half_ticks: 0,
                    half_ms,
                    elapsed: 0.0,
                });
            }
            Command::ShakeStart {
                amp_x,
                amp_y,
                period,
                ..
            } => {
                // 三个钳制全部来自 `sub_429450`：
                //   adv+61748 = max(arg0, 2)
                //   adv+61752 = max(arg1, 2)
                //   adv+61764 = max(100 * arg2, 50)
                // 振幅下限 2 是因为 `rand() % 2 - 1` 才有非零取值；
                // 周期下限 50 是 20 Hz —— 再快就不是"抖"而是"闪"了。
                let amp_x = amp_x.max(2);
                let amp_y = amp_y.max(2);
                let period_ms = (period.max(0) * 100).max(50);
                self.shake = Some(Shake {
                    amp_x,
                    amp_y,
                    period_ms,
                    elapsed: 0,
                    offset: (0, 0),
                });
            }
            Command::ShakeOff => {
                // `sub_4295D0`：删定时器、清周期，再把背景与三个立绘复位到
                // 基准坐标。**幂等** —— 本来没在抖时只做"复位到 0"。
                self.shake = None;
            }
            Command::SceneFade { color } => {
                // 新背景从整片 `color` 淡入到透明。原版 `sub_424070` 走的就是
                // `sub_429C40(1, 600, v22)` —— 淡入分支，时长 600 ms。
                //
                // 600 ms 是 `sub_424010`/`sub_424070` 里写死的实参
                // （`sub_427AA0(600)`），不是猜的；但"关动画/Ctrl 时缩到 1 ms"
                // 的钳制（`sub_427AA0` 的另外两个分支）这里没做 ——
                // 那需要读配置与按键状态，属于表现层的后续工作。
                let total = if self.time_scale_clamp {
                    1.0
                } else {
                    SCENE_FADE_MS
                };
                self.overlay = Some(Overlay::Fade {
                    color: color_index(color),
                    from: 255.0,
                    to: 0.0,
                    total,
                    elapsed: 0.0,
                });
            }
        }
    }

    /// 推进一步时间（`dt_ms` 毫秒）。
    pub fn tick(&mut self, dt_ms: f32) {
        if !dt_ms.is_finite() || dt_ms <= 0.0 {
            return;
        }
        // 先把遮罩的下一步算成"新状态"，再一次性写回 `self.overlay`。
        //
        // # 为什么不能就地改
        //
        // 淡变到点时**可能整个消失**（淡入到 0），这时要替换 `self.overlay`
        // 而不是改它内部的字段。写成"先算出新值再赋值"让这条分支
        // 与"继续淡"共用同一个出口，避免在 `&mut` 借用里再去读
        // `self.overlay`（那正是借用检查器不允许的）。
        if let Some(ov) = self.overlay.take() {
            self.overlay = match ov {
                Overlay::Fade {
                    color,
                    from,
                    to,
                    total,
                    elapsed,
                } => {
                    let elapsed = elapsed + dt_ms;
                    if elapsed >= total {
                        // 到点：淡变是"一次性演完"，没有循环。
                        if to == 0.0 {
                            // 淡入到全透明 ⇒ 遮罩彻底消失（原版 CloseGObj）。
                            None
                        } else {
                            // 淡出到整片不透明 ⇒ 遮罩**继续存在**：
                            // 原版那个全屏矩形没有关闭，要等下一次 `\gFade`
                            // 或 `\gFlash` 才 `CloseGObj`。所以保留一个
                            // "已到终点"的状态，`overlay()` 仍报 255。
                            Some(Overlay::Fade {
                                color,
                                from: to,
                                to,
                                total,
                                elapsed: total,
                            })
                        }
                    } else {
                        Some(Overlay::Fade {
                            color,
                            from,
                            to,
                            total,
                            elapsed,
                        })
                    }
                }
                Overlay::Flash {
                    color,
                    count,
                    half_ticks,
                    half_ms,
                    elapsed,
                } => {
                    let mut elapsed = elapsed + dt_ms;
                    let mut half_ticks = half_ticks;
                    let mut alive = true;
                    // 每半拍 50 ms（`sub_429660` / `sub_429880` 的 `SetEffect(…,50,…)`），
                    // 若开启 `time_scale_clamp` 则为 1 ms。
                    while elapsed >= half_ms {
                        elapsed -= half_ms;
                        half_ticks += 1;
                        // 回调 `sub_429880`：`if ((*adv+61792 >> 1) < count)` 才继续。
                        // 即每个"整闪"占 2 个半拍，共 `2 * count` 个半拍。
                        if half_ticks >> 1 >= count {
                            alive = false;
                            break;
                        }
                    }
                    alive.then_some(Overlay::Flash {
                        color,
                        count,
                        half_ticks,
                        half_ms,
                        elapsed,
                    })
                }
            };
        }

        // 抖动：先把状态取出来（`Option::take`），算完再放回去。
        //
        // # 为什么不能就地改
        //
        // 换偏移要调 `self.next_rand()`（`&mut self`），而 `self.shake.as_mut()`
        // 已经借着 `self` —— 借用检查器不允许。先 `take` 出来就只剩
        // 一条 `&mut self` 的借用了。
        if let Some(mut shake) = self.shake.take() {
            shake.elapsed += dt_ms.round() as i32;
            // 一个周期换一次偏移（原版 `SetTimerEvent(period)` → 回调 `sub_4294E0`）。
            //
            // `while` 而不是 `if`：窗口被拖动/系统卡顿后一帧的 `dt` 可能远大于
            // 周期，单次 `if` 会让抖动"卡住不动"，而原版的定时器消息会补发。
            while shake.elapsed >= shake.period_ms {
                shake.elapsed -= shake.period_ms;
                let (amp_x, amp_y) = (shake.amp_x, shake.amp_y);
                let dx = self.next_rand() % amp_x as u32;
                let dy = self.next_rand() % amp_y as u32;
                // 原版：`rand() % amp - amp / 2` —— 偏移是**双极性**的，
                // 范围约 `[-amp/2, amp/2)`。
                shake.offset = (dx as i32 - amp_x / 2, dy as i32 - amp_y / 2);
            }
            self.shake = Some(shake);
        }
    }

    /// 32 位 xorshift（见 [`Self::rng`] 的说明）。
    fn next_rand(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// 全屏遮罩当前该用什么颜色、多不透明。`None` = 不画。
    ///
    /// 返回值是 `(颜色RGB, alpha)`，alpha `0..=255`。alpha 为 0 时
    /// 调用方仍然可以拿到 `Some`（极端情况下差一帧），所以调用方应自行
    /// 判断 `alpha > 0` 再 push 精灵 —— 见 `mod.rs` 的 `push_effects`。
    pub fn overlay(&self) -> Option<([u8; 3], u8, usize)> {
        match self.overlay.as_ref()? {
            Overlay::Fade {
                color,
                from,
                to,
                total,
                elapsed,
            } => {
                let t = if *total <= 0.0 {
                    1.0
                } else {
                    (elapsed / total).clamp(0.0, 1.0)
                };
                let a = from + (to - from) * t;
                Some((COLOR_TABLE[*color], a.round().clamp(0.0, 255.0) as u8, *color))
            }
            Overlay::Flash {
                color,
                half_ticks,
                half_ms,
                elapsed,
                ..
            } => {
                // 当前半拍内的相位。`half_ticks` 为偶数 → 这一段是"淡出"
                // （`(v4 & 1) + 1`，`v4` 从 1 起算，所以 tick 1 = 淡入 2、
                // tick 2 = 淡出 1；这里按"第 0 个半拍是淡出"对齐
                // `sub_429660` 开头那次无条件的 `SetEffect(obj, 1, 50)`）。
                let phase = (elapsed / half_ms).clamp(0.0, 1.0);
                let a = if half_ticks % 2 == 0 {
                    phase * 255.0
                } else {
                    (1.0 - phase) * 255.0
                };
                Some((COLOR_TABLE[*color], a.round().clamp(0.0, 255.0) as u8, *color))
            }
        }
    }

    /// 抖动当前的像素偏移（`(dx, dy)`）。没在抖时是 `(0, 0)`。
    pub fn shake_offset(&self) -> (i32, i32) {
        self.shake.map_or((0, 0), |s| s.offset)
    }

    /// 名条该不该显示（`\gCut` 的档位判据）。
    ///
    /// # 只有 `1` 显示，其余都是隐藏
    ///
    /// `sub_427480` 的唯二判据是：
    ///
    /// ```c
    /// v22 = *(this + 61772);              // \gCut 写的档位
    /// if ( !*(this + 61768) ) v22 = 0;    // 空格键的 UI 总开关关掉 ⇒ 视为 0
    /// ...
    /// if ( v22 == 1 ) v12 = a2; else v12 = 0;   // ← 只有 ==1 显示
    /// ```
    ///
    /// 所以 `0` 与 `2` 在**画面上**完全等价。
    ///
    /// # `2` 确实被语料用到（全库统计）
    ///
    /// `\gCut` 全库 355 次静态出现（244 个脚本）：
    ///
    /// | 实参 | 次数 | 占比 |
    /// |---:|---:|---:|
    /// | `0` | 243 | 68.5% |
    /// | `1` | 109 | 30.7% |
    /// | `2` | **3** | 0.8% |
    ///
    /// 那 3 次 `\gCut(2)` **全部**紧邻 `\SceneChg`（`0x390EAA9D` 里的
    /// `@703` / `@1852` / `@6958`，下一条指令分别是
    /// `\SceneChg(3,530,0,0,0,0,0)` / `\SceneChg(1,696,…)` / `\SceneChg(3,301,…)`）。
    ///
    /// ⇒ `2` 是**「换景专用」的隐藏档位**：换背景前把名条收掉，
    /// 免得旧场景的名字停在新背景上。这与 `0`（一般隐藏）表现相同、
    /// 用途不同，但**代码里没有任何区别** —— 所以这里仍按「非 1 即隐藏」判，
    /// 不为 `2` 编一个没人验证过的额外行为。
    pub fn place_visible(&self) -> bool {
        self.cut_mode == 1
    }

    /// 名条与 `PLACE_WIN` 底框叠加层是否可见（`\gCut(1)` 为真，其余隐藏；不影响背景与立绘）。
    pub(super) fn adv_overlay_visible(&self) -> bool {
        self.cut_mode == 1
    }

    /// 是否有"阻塞脚本推进"的淡变还没演完。
    ///
    /// 只对 `\gFade` 有意义：原版它的 handler 返回非 0 状态码，
    /// `sub_421D00` 的 `case '\\'` 因此 `return 0`（本帧不再取指）。
    /// `\gFlash` / `\gShake*` / `\gCut` 都是**异步**的，不该阻塞。
    ///
    /// 表现层用它作为「过渡结束」的**判据**，而不是只依赖驱动层给的 `ms`：
    /// 两者应该同时到，但如果渲染掉帧让 `Effects` 的时间轴落后，
    /// 以效果自身的状态为准才不会出现"脚本已经往下走、画面还在淡"的撕裂。
    ///
    /// # 🔴 必须排除「已经淡完」的遮罩
    ///
    /// [`Effects::tick`] 在淡出（`to == 255`）到点后**故意保留**那个遮罩：
    /// 原版那个全屏矩形没有 `CloseGObj`，要等下一次 `\gFade` / `\gFlash`
    /// 才关掉。所以「`overlay` 里有个 `Fade`」**不等于**「还在淡」。
    ///
    /// 曾经这里写的是 `matches!(self.overlay, Some(Overlay::Fade { .. }))`，
    /// 于是桌面壳 `modes/adv/mod.rs` 的 `tick()` 里那个
    /// `transition_left <= 0.0 && !fade_running()` 判据**永远不成立** ——
    /// 只要遇到一次 `\gfade(0,0,0.5)`（淡出到黑），脚本就再也不自己往前走了，
    /// 只能靠玩家按回车硬推。
    ///
    /// 实机现象：`--adv` 从新游戏起点启动后，日志停在
    /// `[画面过渡] 脚本暂停 5000 ms` 之后一行不动，画面全黑。
    /// 这正是 `0110.scn` 的第一条指令 `\gfade(0,0,0.5)` 造出来的。
    ///
    /// 判据改成「在淡 **且** 还没到点」：`elapsed < total`。
    pub fn fade_running(&self) -> bool {
        matches!(
            self.overlay,
            Some(Overlay::Fade {
                elapsed,
                total,
                ..
            }) if elapsed < total
        )
    }
}

/// `\SceneChg` 过渡淡变的时长（毫秒）。
///
/// `sub_424010` 与 `sub_424070` 都写死 `sub_427AA0(600)`。
/// 放成常量而不是散在两处，是为了让"改 600"只有一处需要改
/// （`sub_427AA0` 的 `config[2]` / Ctrl 钳制尚未实现，见 `Command::SceneFade`）。
const SCENE_FADE_MS: f32 = 600.0;

/// 闪屏的半个节拍（毫秒）：50 ms 淡出 + 50 ms 淡入 = 一次闪 100 ms。
const FLASH_HALF_MS: f32 = 50.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// 走 `ms` 毫秒，用 16 ms 一帧（60 fps）模拟真实 `on_frame`。
    fn advance_time(fx: &mut Effects, ms: f32) {
        let mut left = ms;
        while left > 0.0 {
            let step = left.min(16.0);
            fx.tick(step);
            left -= step;
        }
    }

    #[test]
    fn fade_out_ramps_from_transparent_to_opaque() {
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: false,
            color: 0,
            ms: 1000,
        });
        // 起点：alpha 0（还没盖住）
        assert_eq!(fx.overlay().map(|(_, a, _)| a), Some(0));
        // 中点：**既不是全黑也不是全亮** —— 这正是动画过程的证据
        advance_time(&mut fx, 500.0);
        let mid = fx.overlay().expect("淡变中应当有遮罩").1;
        assert!(
            (100..=160).contains(&mid),
            "1000 ms 淡出走到一半，alpha 应在 128 附近，实际 {mid}"
        );
        // 终点：255（整片盖住）
        advance_time(&mut fx, 600.0);
        assert_eq!(fx.overlay().map(|(_, a, _)| a), Some(255));
    }

    #[test]
    fn fade_in_uses_the_color_remembered_from_the_last_fade_out() {
        let mut fx = Effects::new();
        // 淡出用白色（索引 1）
        fx.apply(Command::Fade {
            fade_in: false,
            color: 1,
            ms: 100,
        });
        advance_time(&mut fx, 200.0);
        assert_eq!(fx.overlay().unwrap().0, [255, 255, 255], "应当是白色遮罩");

        // 淡入时脚本传了个绿色（4），但原版**丢弃**它，沿用上一次的白色。
        // 这是 `sub_429C40` 只在 `a2 == 0` 时查表的直接后果。
        fx.apply(Command::Fade {
            fade_in: true,
            color: 4,
            ms: 100,
        });
        assert_eq!(
            fx.overlay().unwrap().0,
            [255, 255, 255],
            "淡入必须沿用上一次淡出的颜色，不能采信本次的颜色参数"
        );
        // 而且是从不透明往透明走
        assert_eq!(fx.overlay().unwrap().1, 255);
        advance_time(&mut fx, 200.0);
        assert_eq!(fx.overlay(), None, "淡入到 0 之后遮罩应当消失");
    }

    #[test]
    fn fade_with_zero_duration_is_clamped_to_one_ms() {
        // `sub_429C40` 开头 `if (!a3) a3 = 1`
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: false,
            color: 0,
            ms: 0,
        });
        advance_time(&mut fx, 16.0);
        assert_eq!(
            fx.overlay().map(|(_, a, _)| a),
            Some(255),
            "0 ms 应当被抬到 1 ms 并立刻到终点，而不是永远停在 0"
        );
    }

    #[test]
    fn flash_blinks_count_times_at_100ms_each() {
        let mut fx = Effects::new();
        fx.apply(Command::Flash {
            color: 1,
            count: 2,
            arg2: Some(1),
        });
        // 起点 alpha 0，逐渐变亮
        advance_time(&mut fx, 25.0);
        let a = fx.overlay().expect("闪屏中应有遮罩").1;
        assert!((100..=160).contains(&a), "半个 50 ms 半拍后 alpha≈128，实际 {a}");

        // 2 次闪 = 4 个半拍 = 200 ms；再走完就该消失
        advance_time(&mut fx, 200.0);
        assert_eq!(fx.overlay(), None, "闪完之后遮罩必须消失（原版会 CloseGObj）");
    }

    #[test]
    fn flash_and_fade_share_one_overlay() {
        // 原版两者共用 `adv+61780` 一个对象：谁后开始谁把前者关掉。
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: false,
            color: 0,
            ms: 1000,
        });
        advance_time(&mut fx, 100.0);
        fx.apply(Command::Flash {
            color: 1,
            count: 1,
            arg2: None,
        });
        assert_eq!(
            fx.overlay().unwrap().0,
            [255, 255, 255],
            "闪屏应当接管遮罩（白色），而不是与淡变的黑色叠加"
        );
    }

    #[test]
    fn cut_toggles_place_visibility_and_does_not_touch_overlay() {
        let mut fx = Effects::new();
        // 开局名条是显示的（`adv+61772` 初值 1）
        assert!(fx.place_visible(), "开局名条应当显示");

        fx.apply(Command::Cut { mode: 2 });
        assert!(!fx.place_visible(), "`\\gCut(2)` = 隐藏名条");
        assert_eq!(fx.overlay(), None, "`\\gCut` 不该产生全屏遮罩");

        fx.apply(Command::Cut { mode: 0 });
        assert!(!fx.place_visible(), "`\\gCut(0)` 与 2 一样是隐藏");

        fx.apply(Command::Cut { mode: 1 });
        assert!(fx.place_visible(), "`\\gCut(1)` = 显示名条");
        assert_eq!(fx.overlay(), None);
    }

    #[test]
    fn shake_clamps_amplitude_to_2_and_period_to_50ms() {
        let mut fx = Effects::new();
        // 语料里 `\gShakeStart(1,1,0,0.5)` 真实存在 —— 振幅 1 必须被抬到 2
        fx.apply(Command::ShakeStart {
            amp_x: 1,
            amp_y: 1,
            period: 0,
            arg3_x10: Some(5),
        });
        // 还没到一个周期：偏移必须是 (0,0)
        assert_eq!(fx.shake_offset(), (0, 0));
        advance_time(&mut fx, 60.0);
        let (dx, dy) = fx.shake_offset();
        // 振幅 2 ⇒ `rand()%2` ∈ {0,1} ⇒ 偏移 ∈ {-1, 0}
        assert!(
            (-1..=0).contains(&dx) && (-1..=0).contains(&dy),
            "振幅 2 的偏移必须在 -1..=0，实际 ({dx},{dy})"
        );
    }

    #[test]
    fn shake_offsets_stay_inside_the_amplitude_window() {
        let mut fx = Effects::new();
        fx.apply(Command::ShakeStart {
            amp_x: 32,
            amp_y: 32,
            period: 0,
            arg3_x10: Some(5),
        });
        // 跑 2 秒，逐帧检查偏移始终落在 [-16, 16)
        for _ in 0..125 {
            fx.tick(16.0);
            let (dx, dy) = fx.shake_offset();
            assert!(
                (-16..16).contains(&dx) && (-16..16).contains(&dy),
                "振幅 32 的偏移必须落在 [-16,16)，实际 ({dx},{dy})"
            );
        }
    }

    #[test]
    fn shake_off_restores_zero_offset_and_is_idempotent() {
        let mut fx = Effects::new();
        fx.apply(Command::ShakeStart {
            amp_x: 32,
            amp_y: 32,
            period: 0,
            arg3_x10: Some(5),
        });
        advance_time(&mut fx, 60.0);
        _ = fx.shake_offset();

        fx.apply(Command::ShakeOff);
        assert_eq!(fx.shake_offset(), (0, 0), "停抖后偏移必须归零（复位坐标）");
        // 幂等：再停一次仍然不 panic、仍然是 0
        fx.apply(Command::ShakeOff);
        assert_eq!(fx.shake_offset(), (0, 0));
        // 而且之后 tick 也不会再抖
        advance_time(&mut fx, 500.0);
        assert_eq!(fx.shake_offset(), (0, 0));
    }

    #[test]
    fn period_argument_maps_to_100ms_units_with_a_50ms_floor() {
        // `max(100 * arg2, 50)`：arg2 = 0 → 50 ms；arg2 = 1 → 100 ms。
        let mut fx = Effects::new();
        fx.apply(Command::ShakeStart {
            amp_x: 32,
            amp_y: 32,
            period: 1,
            arg3_x10: None,
        });
        // 50 ms 时还没到周期（周期是 100 ms）
        advance_time(&mut fx, 60.0);
        assert_eq!(fx.shake_offset(), (0, 0), "周期 100 ms，60 ms 时还不该换偏移");
        advance_time(&mut fx, 60.0);
        assert_ne!(fx.shake_offset(), (0, 0), "过了 100 ms 必须换过一次偏移");
    }

    /// 淡出**演完之后**不能再报 `fade_running() == true`。
    ///
    /// # 这条测试保护的是一个真实卡死
    ///
    /// `tick()` 在淡出（`to == 255`）到点后故意把遮罩留着（原版那个全屏矩形
    /// 没有 `CloseGObj`）。曾经 `fade_running()` 只看「有没有 `Fade`」，
    /// 于是淡出到黑之后它**永真**；桌面壳 `modes/adv/mod.rs::tick()` 里
    ///
    /// ```text
    /// if self.transition_left <= 0.0 && !self.effects.fade_running() {
    ///     self.transition_pending = false; self.advance();
    /// }
    /// ```
    ///
    /// 这个判据就再也不成立 ⇒ **脚本停下，只能靠玩家按回车硬推**。
    /// 实机现象：`--adv` 一进 `0110.scn`（第一条指令就是 `\gfade(0,0,0.5)`）
    /// 画面全黑、日志不再增长。
    ///
    /// 断言分三段，缺一不可：
    /// 1. 淡出**过程中**必须报 `true`（否则过渡等待形同虚设）
    /// 2. 淡出**到点后**必须报 `false`（否则就是上面那个卡死）
    /// 3. 遮罩**仍然存在**（原版行为，不能为了修 bug 把它删掉）
    #[test]
    fn fade_running_is_false_once_fade_out_reaches_its_end() {
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: false,
            color: 0,
            ms: 1000,
        });

        // ① 淡出过程中：真的在淡
        advance_time(&mut fx, 500.0);
        assert!(
            fx.fade_running(),
            "淡出走到一半必须报「还在淡」，否则过渡等待没有意义"
        );

        // ② 淡出到点：不能再报「还在淡」
        advance_time(&mut fx, 600.0);
        assert!(
            !fx.fade_running(),
            "淡出已经到点（alpha 255），不该再阻塞脚本 —— \
             否则 `modes/adv` 的过渡判据永真，脚本永远不自己往下走"
        );

        // ③ 遮罩仍在（这是原版行为，不是 bug）
        assert_eq!(
            fx.overlay().map(|(_, a, _)| a),
            Some(255),
            "淡出到点后遮罩要保留在整片不透明（原版不 CloseGObj）"
        );
    }

    /// 淡入到点后遮罩被**移除**，`fade_running()` 自然为 `false`。
    ///
    /// 与上一条配对：淡入是「消失」，淡出是「留着」—— 两条路都不能让
    /// `fade_running()` 永真。
    #[test]
    fn fade_running_is_false_after_fade_in_completes() {
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: true,
            color: 0,
            ms: 500,
        });
        advance_time(&mut fx, 600.0);
        assert!(!fx.fade_running(), "淡入到点后不该还在淡");
        assert_eq!(fx.overlay(), None, "淡入到点应当移除遮罩");
    }

    /// `\gFlash` 不阻塞脚本 —— `fade_running()` 不能被闪屏点亮。
    ///
    /// 依据：只有 `\gFade` 的 handler 返回非 0 让 `sub_421D00` 停止取指；
    /// `\gFlash` 是异步的（见 [`Effects::fade_running`] 的文档）。
    #[test]
    fn flash_does_not_count_as_blocking_fade() {
        let mut fx = Effects::new();
        fx.apply(Command::Flash {
            color: 0,
            count: 2,
            arg2: None,
        });
        assert!(
            !fx.fade_running(),
            "闪屏是异步的，不该让脚本停住等它"
        );
    }

    #[test]
    fn scene_fade_goes_from_opaque_black_to_transparent_over_600ms() {
        let mut fx = Effects::new();
        fx.apply(Command::SceneFade { color: 0 });
        assert_eq!(fx.overlay().unwrap().1, 255, "换背景时先整片盖住");
        advance_time(&mut fx, 300.0);
        let mid = fx.overlay().expect("淡变中应当有遮罩").1;
        assert!(
            (100..=160).contains(&mid),
            "600 ms 走到一半，alpha 应在 128 附近，实际 {mid}"
        );
        advance_time(&mut fx, 400.0);
        assert_eq!(fx.overlay(), None);
    }

    #[test]
    fn scene_fade_transition_2_is_white() {
        // `sub_424010` 的 `sub_429C40(0, 600, v2 == 2)`：transition 2 → 颜色 1 = 白
        let mut fx = Effects::new();
        fx.apply(Command::SceneFade { color: 1 });
        assert_eq!(fx.overlay().unwrap().0, [255, 255, 255]);
    }

    #[test]
    fn unknown_color_index_falls_back_to_black() {
        // 原版 `switch` 的 `default` 是黑：索引 0、8、-1 全都是黑。
        for idx in [0i32, 8, -1, 99] {
            let mut fx = Effects::new();
            fx.apply(Command::Fade {
                fade_in: false,
                color: idx,
                ms: 100,
            });
            assert_eq!(
                fx.overlay().unwrap().0,
                [0, 0, 0],
                "颜色索引 {idx} 应当折成黑"
            );
        }
    }

    #[test]
    fn tick_ignores_non_positive_or_non_finite_dt() {
        let mut fx = Effects::new();
        fx.apply(Command::Fade {
            fade_in: false,
            color: 0,
            ms: 1000,
        });
        fx.tick(0.0);
        fx.tick(-16.0);
        fx.tick(f32::NAN);
        assert_eq!(fx.overlay().map(|(_, a, _)| a), Some(0), "非法 dt 不该推进时间");
    }

    /// D6：`set_time_scale_clamp(true)` 把非零淡变与闪屏时长钳制为 1 ms。
    #[test]
    fn time_scale_clamp_forces_1ms() {
        let mut fx = Effects::new();
        fx.set_time_scale_clamp(true);
        fx.apply(Command::Fade {
            fade_in: true,
            color: 0,
            ms: 600,
        });
        assert!(fx.fade_running());
        fx.tick(1.0);
        assert!(!fx.fade_running(), "钳制到 1 ms 后，1 ms 即结束");
        assert_eq!(fx.overlay(), None);

        fx.apply(Command::SceneFade { color: 1 });
        assert!(fx.overlay().is_some());
        fx.tick(1.0);
        assert_eq!(fx.overlay(), None, "SceneFade 钳制后 1 ms 即结束");

        fx.apply(Command::Flash {
            color: 1,
            count: 1,
            arg2: None,
        });
        assert!(fx.overlay().is_some());
        fx.tick(2.0);
        assert_eq!(fx.overlay(), None, "Flash 钳制后 2 个 1 ms 半拍即结束");
    }

    /// D8：`count == 0` 的闪屏在第 1 个半拍结束时即收掉遮罩。
    #[test]
    fn flash_count_zero_finishes_on_first_half_tick() {
        let mut fx = Effects::new();
        fx.apply(Command::Flash {
            color: 1,
            count: 0,
            arg2: None,
        });
        assert!(fx.overlay().is_some());
        fx.tick(50.0);
        assert_eq!(fx.overlay(), None, "count=0 应在首个 50 ms 半拍结束");
    }

    /// 实证核对 `sub_429880`（`GA_chs_window.c:31678-31680`）：
    /// `v4 = *(this+61792) + 1; if (v4 >> 1 < v3)` —— `count = 1` 在 50 ms 时 `1 >> 1 == 0 < 1`
    /// 仍继续淡回，在 100 ms（`2 >> 1 == 1`）才 `CloseGObj`，即 `2 * count` 个半拍。
    #[test]
    fn flash_count_1_lasts_100ms_matching_sub_429880() {
        let mut fx = Effects::new();
        fx.apply(Command::Flash {
            color: 1,
            count: 1,
            arg2: None,
        });
        fx.tick(50.0);
        assert!(fx.overlay().is_some(), "count=1 在 50ms 时 (1 >> 1) < 1，仍应处于淡回阶段");
        fx.tick(50.0);
        assert_eq!(fx.overlay(), None, "count=1 在 100ms 时 (2 >> 1) >= 1，应结束并清除遮罩");
    }
}
