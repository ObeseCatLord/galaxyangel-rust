//! 绝对时间截止点（[`Deadline`]）：给「长计时」用的时间源。
//!
//! # 为什么需要这个模块
//!
//! [`crate::window::MAX_FRAME_DT`] 把单帧 `dt` 截断到 0.1 秒。这对**动画**是
//! 对的（拖窗口 / 最小化 / 断点恢复时不该瞬移），但它与「用 `dt` 做长计时」
//! 直接冲突：
//!
//! * 一次 500 ms 卡顿被截成 100 ms → 基于 `dt` 累加的 1500 ms 计时**变慢 400 ms**；
//! * 连续掉帧时每帧只推进 100 ms、而真实时间过得更久 →
//!   **系统性偏慢，且偏慢量随时间累积**。
//!
//! 原版没有这个问题，因为自动翻页走的是**绝对时间**：
//!
//! | 原版 | 地址 | 做什么 |
//! |---|---|---|
//! | `Adv_AutoPage_StartTimer` | `0x424DE8` | `CMMTimer::SetTimerEvent(1500/2500/300, 0)` |
//! | `Adv_AutoPage_Poll` | `0x426650` | `WaitForSingleObject(handle, 0)` **零超时轮询** |
//! | `GlobalTimerMgr::PumpExpiry` | `0x6200BD10` | 1 kHz 线程按 QPC **绝对到期时间** `SetEvent` |
//! | `CTimer_QPC::GetAbsoluteTime` | `0x6200D570` | 原始计数 / 频率 |
//!
//! 完整推导见 `docs/39-Iks基础层核对.md` §5.4 / §5.5 / §8.6。
//!
//! # 为什么不是「复刻 `CMMTimer`」
//!
//! 原版的轮询是**零超时**的（`WaitForSingleObject(h, 0)`），它**不追求精确**，
//! 只要求「到点了就翻，晚一帧无所谓，但绝不能因为掉帧而越拖越慢」
//! （`docs/39` §5.4）。所以这里只需要「一个绝对到期时刻 + 每帧比一次」，
//! 不需要线程、不需要消息队列、不需要 1 kHz 心跳。
//!
//! # ⚠️ 消费即清除（本模块存在的第二个理由）
//!
//! 原版靠 Win32 **自动复位事件**（`CreateEventA(0, 0, ...)`，`bManualReset=0`）
//! 保证「只推进一次」：`WaitForSingleObject(handle, 0)` 返回 `WAIT_OBJECT_0`
//! 的同时就把事件清掉了（`docs/39` §5.4 末尾）。
//!
//! 如果只写 `now >= deadline` 而**忘了清除**，连续两帧都会判定为到期，
//! 于是**连推两次** —— 这个坑不会报错、不会崩，只会「偶尔多跳一句」，
//! 极难复现。所以本模块把两条路都显式摆出来：
//!
//! * [`Deadline::poll`] 是**消费式**的：返回 `true` 的同时清除，第二次问就是 `false`；
//! * [`Deadline::peek`] 只查询、不清除，**不要拿它做推进判定**
//!   （它存在的唯一目的是让这个坑可以被测试钉住）。
//!
//! # 什么时候**不要**用 `Deadline`
//!
//! 动画（`.rat` 淡入淡出、打字机）继续用 `on_frame` 的 `dt` 累加，
//! 原版也是这么做的（`docs/34-打字机.md`：`sub_62090EC0` 只吃 `dt`，
//! 根本不用计时器）。把这些也换成绝对时间，反而会让「卡顿后动画瞬移」回来。
//!
//! 判定表见 `docs/39-Iks基础层核对.md` §5.5。
//!
//! # 为什么 `App` 不持有它
//!
//! 直觉方案是「`App` 里放一个 `Deadline`，再暴露 `app.deadline()`」。
//! 这个方案在本 crate 的架构里**行不通**，原因不是偷懒：
//!
//! 1. `App::run` 会 `event_loop.run_app(&mut self)` **独占** `&mut self` 直到退出；
//! 2. 回调是 `Box<dyn FnMut>`，**拿不到** `&mut App`（拿到就是别名借用）；
//! 3. 所以 `app.deadline()` 永远只能在 `run()` 之外调用 —— 也就是
//!    **在需要它的那一帧里根本调不到**。
//!
//! 要让它可用，只能改 [`crate::FrameFn`] 的签名去多传一个参数，
//! 而那会波及 `apps/desktop/src/modes/*.rs` 的全部调用点。
//!
//! 代价对比很清楚：
//!
//! | 方案 | 改动面 | 状态归属 |
//! |---|---|---|
//! | 调用方自己持有 `Deadline` | **零**（签名不变） | 与别的 ADV 状态同处一地（本来就该在一起） |
//! | `App` 持有 + 传进 `on_frame` | 全部 5 个模式 | 时间状态被拆到两个地方 |
//!
//! 所以本模块给出的是「**调用方持有**」：`Deadline` 是 [`Copy`] 的，
//! 直接让 `on_frame` 的闭包捕获一个 `mut` 副本即可（见单测
//! `deadline_lives_inside_a_frame_callback_without_changing_app`）。
//! 这与 `rt-gfx` 现有分工一致 —— 本 crate 管「怎么画」，不管
//! 「游戏逻辑的进度走到哪了」。

use std::time::{Duration, Instant};

/// 绝对时间的到期判定。
///
/// # 为什么是 `Option<Instant>` 而不是 `(Instant, bool)`
///
/// 「未武装」是**正常状态**（自动翻页关掉时就是它），不是异常。
/// 用 `Option` 让「未武装」与「刚好到期」在类型上不可混淆 ——
/// 否则一个默认的 `Instant::now()` 会立刻被判定为到期，症状是
/// 「一开窗就自动翻页」。`is_armed()` 也就退化成「我没有骗自己」。
///
/// # 单调性
///
/// 只用 `Instant`（单调时钟），不用 `SystemTime`：玩家改系统时间
/// 不该让自动翻页卡住或者连翻十页。
///
/// # 复制语义
///
/// [`Copy`]，因为闭包里持有它是主要用法（`on_frame` 每帧调一次），
/// 借来借去会让调用方被迫写 `RefCell`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Deadline {
    /// 到期时刻；`None` = 未武装（永不触发）。
    at: Option<Instant>,
}

impl Deadline {
    /// 未武装的截止点：永远不到期。
    ///
    /// 对应原版「`[this+0x25E0] == 0`，即没有计时器句柄，轮询直接返回」。
    #[must_use]
    pub const fn idle() -> Self {
        Self { at: None }
    }

    /// 从**此刻**起 `delay` 之后到期。
    ///
    /// `delay` 为 0 时等价于「立刻到期」，下一帧 [`Self::poll`] 就返回 `true`。
    ///
    /// # 溢出
    ///
    /// `delay` 大到 `Instant` 装不下（量级是几百年）时退化为「未武装」，
    /// 不 panic —— 一个计时器不值得让进程挂掉。
    #[must_use]
    pub fn after(delay: Duration) -> Self {
        Self {
            at: Instant::now().checked_add(delay),
        }
    }

    /// 在**指定绝对时刻**到期。
    ///
    /// 单测里用它注入「现在」，不必真的等 1500 ms。
    #[must_use]
    pub fn at(instant: Instant) -> Self {
        Self { at: Some(instant) }
    }

    /// 从现在起重新挂一个 `delay` 的倒计时（覆盖原有的）。
    ///
    /// 对应原版每显示一段正文就 `SetTimerEvent` 一次
    /// （`0x424DE8`，`docs/39` §5.4）：旧的计时器先删、再建。
    pub fn arm(&mut self, delay: Duration) {
        *self = Self::after(delay);
    }

    /// 在指定绝对时刻重新挂倒计时（覆盖原有的）。
    pub fn arm_at(&mut self, at: Instant) {
        *self = Self::at(at);
    }

    /// 解除武装：此后永远不会到期。
    ///
    /// 对应原版 `DeleteTimerEvent`（`sub_4266C0`，`docs/39` §5.4）。
    pub fn clear(&mut self) {
        self.at = None;
    }

    /// 是否挂着一个倒计时（原版「有没有事件句柄」）。
    #[must_use]
    pub const fn is_armed(&self) -> bool {
        self.at.is_some()
    }

    /// 到期时刻；未武装时 `None`。
    #[must_use]
    pub fn due_at(&self) -> Option<Instant> {
        self.at
    }

    /// 距离到期还有多久；未武装时 `None`，已到期时 `Some(0)`。
    ///
    /// 饱和（`saturating_`）而不是回绕：`Instant` 相减在真机上不会为负，
    /// 但截断成 0 比「理论上不可能」的 panic 便宜得多。
    #[must_use]
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        self.at.map(|at| at.saturating_duration_since(now))
    }

    /// **消费式**到期判定：到期 → 返回 `true` 并**立刻清除**。
    ///
    /// # 这是唯一该用来做「推进」的接口
    ///
    /// 等价于 Win32 自动复位事件被 `WaitForSingleObject(handle, 0)` 取到：
    /// 返回 `WAIT_OBJECT_0` 的同一个动作把事件清零（`docs/39` §5.4）。
    /// 所以**一次武装最多推一次**，不会连推两次。
    ///
    /// # 边界
    ///
    /// 用 `>=`（`now >= at` 即到期），不是 `>`：定时器在「正好到点的那个
    /// 时刻」就该算到期，否则 60 Hz 下会随机晚一帧。
    pub fn poll(&mut self, now: Instant) -> bool {
        if !self.peek(now) {
            return false;
        }
        // 先判到期、再清除：这就是「自动复位事件」的语义
        self.at = None;
        true
    }

    /// **非消费式**到期判定：只回答「现在到期了吗」，不动武装状态。
    ///
    /// # ⚠️ 不要拿它做推进判定
    ///
    /// 连续两次 `peek` 在同一时刻都返回 `true` —— 这就是原版靠自动复位
    /// 事件避免的「连推两次」。它存在的目的是让那个坑可以被测试钉住
    /// （见本文件 `the_double_fire_pit_exists`），以及给 UI 做
    /// 「还在倒计时吗」这类**只读**查询。
    #[must_use]
    pub fn peek(&self, now: Instant) -> bool {
        self.at.is_some_and(|at| now >= at)
    }
}

/// 自动翻页的速度档（原版设置块 `*(*(this+4)+776)` 的 `dword[1]`）。
///
/// # 三个数值是硬证，标签是推断
///
/// `0x424DC6` 起的三个分支逐指令确证
/// （`docs/39-Iks基础层核对.md` §5.4）：
///
/// ```asm
/// 0x424DC6  mov eax, [esp+0x4c]      ; 速度档
/// 0x424DCA  dec eax
/// 0x424DCB  je  0x424DDE             ; 档 == 1
/// 0x424DCD  dec eax
/// 0x424DCE  je  0x424DD7             ; 档 == 2
/// 0x424DD0  mov eax, 0x12C           ; 其他 → 300 ms
/// 0x424DD7  mov eax, 0x9C4           ;       2500 ms
/// 0x424DDE  mov eax, 0x5DC           ;       1500 ms
/// ```
///
/// **注意极性**：档位 1 = 1500 ms，档位 2 = 2500 ms，其他 = 300 ms。
/// 这三档是**自动翻页**的间隔，别和打字机的 1500 / 4000 / 0 混用
/// （`docs/34-打字机.md` §2.1 明确提示过这一点）。
///
/// 「1 = 慢 / 2 = 中 / 其他 = 快」这层**标签**是推断：设置界面的单选框
/// 写入点没定位到。数值本身不需要推断，所以这里只做数值映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoPageSpeed {
    /// 档位 == 1：**1500 ms**。
    ///
    /// 名字只表达「档位 1」，不表达「慢/中/快」—— 后者是推断，见类型文档。
    Tier1,
    /// 档位 == 2：**2500 ms**。
    Tier2,
    /// 其他所有值：**300 ms**。最快，也是未设置时的默认。
    #[default]
    Other,
}

impl AutoPageSpeed {
    /// 原版档位字节 → 速度档。
    ///
    /// **只认 1 和 2**，其余全部落到 [`Self::Other`]（300 ms）——
    /// 这是原版 `dec/je` 链的真实行为，不是「保守兜底」。
    #[must_use]
    pub const fn from_byte(b: u32) -> Self {
        match b {
            1 => Self::Tier1,
            2 => Self::Tier2,
            _ => Self::Other,
        }
    }

    /// 该档的翻页间隔（毫秒）。数值见类型文档的反汇编。
    #[must_use]
    pub const fn delay_ms(self) -> u64 {
        match self {
            Self::Tier1 => 1500,
            Self::Tier2 => 2500,
            Self::Other => 300,
        }
    }

    /// 该档的翻页间隔。
    #[must_use]
    pub fn delay(self) -> Duration {
        Duration::from_millis(self.delay_ms())
    }
}

/// 自动翻页计时器：`Deadline` + 原版的三档速度 + 「自动模式开关」。
///
/// # 为什么把速度映射也放进 `rt-gfx`
///
/// 它**不是**图形逻辑，但它和 [`Deadline`] 是一对：分开放会逼调用方
/// 各写一遍 `match`，而这三档数值有反汇编证据（[`AutoPageSpeed`]），
/// 散落到 `apps/` 里就没人再核。放这里只需一处、可测、可复用。
///
/// # 为什么「开关」与「到期武装」是两个字段
///
/// 这是本类型唯一需要想清楚的地方。原版有**两个**独立状态：
///
/// | 原版 | 含义 |
/// |---|---|
/// | ADV 子态 == 3（`[esi+0x134]`） | 「自动模式开着，到点就翻」 |
/// | `[esi+0x25E4]` 事件句柄非空 | 「此刻挂着一个倒计时」 |
///
/// 推进后 `DeleteTimerEvent` 把句柄清掉，但**自动模式仍然开着** ——
/// 下一段正文来了要再挂一个。如果只用一个「是否武装」字段，
/// `poll` 消费掉之后就无法区分「自动模式关了」和「刚翻完一页、该重新计时」，
/// 于是 `restart` 会什么都不做，**自动翻页在第一页之后就停了**。
/// （这个坑是写测试时真的踩到的：`auto_page_timer_pages_at_configured_interval`
/// 只翻出 1 页。）
///
/// 所以 `enabled` 与 `deadline` 分开：前者是玩家的开关，后者是当前的闹钟。
///
/// # 用法（与 Win32 语义一一对应）
///
/// ```text
/// 显示一段正文      → timer.restart(now)                    （原版 SetTimerEvent 0x424DE8）
/// 每帧（on_frame）  → if timer.poll(now) { 推进(); timer.restart(now); }  （0x426650）
/// 关闭自动模式      → timer.stop()                          （原版 DeleteTimerEvent）
/// 打开自动模式      → timer.start(speed, now)
/// ```
///
/// `poll` 是**消费式**的（见 [`Deadline::poll`]），所以一次
/// `restart` 只会让正文推进**一次** —— 原版靠 Win32 自动复位事件做到的
/// 同一件事由类型保证。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AutoPageTimer {
    /// 自动模式开关（原版 ADV 子态 == 3）。`false` 时永不翻页。
    enabled: bool,
    /// 到期判定（原版 `[+0x25E4]` 事件句柄）
    deadline: Deadline,
    /// 当前速度档
    speed: AutoPageSpeed,
}

impl AutoPageTimer {
    /// 建一个**未启用**的自动翻页计时器（对应「自动模式关着」）。
    #[must_use]
    pub const fn off() -> Self {
        Self {
            enabled: false,
            deadline: Deadline::idle(),
            speed: AutoPageSpeed::Other,
        }
    }

    /// 打开自动模式，并从 `now` 起开始计时。
    ///
    /// # 为什么必须传 `now`
    ///
    /// 本类型的所有判定都接受「现在」这个参数（[`Self::poll`] /
    /// [`Self::remaining`]），arm 也必须接受 —— 否则「谁取样」就成了
    /// 隐式约定，单测里注入的时钟与实际到期时刻会对不上（差一个
    /// `Instant::now()` 到 `now` 的间隔）。这个不一致**真的踩过**：
    /// 用合成时钟写的三条测试全部失败。
    ///
    /// # 顺带修正原版的一个语义坑
    ///
    /// 原版 `0x424DE8` 建的是**周期型**计时器（`flags = ebx = 0`），
    /// 靠「推进后立刻 `DeleteTimerEvent`」收场（`docs/39` §5.4）。
    /// 这里等价地表达为「一次到期 → 消费 → 由调用方 `restart`」，
    /// 不需要周期概念。
    pub fn start(&mut self, speed: AutoPageSpeed, now: Instant) {
        self.enabled = true;
        self.speed = speed;
        self.deadline.arm_at(now + speed.delay());
    }

    /// 从 `now` 起重新计时（用当前速度档）。
    ///
    /// 每显示一段新正文、以及每次 `poll` 返回 `true` 之后，都该调一次。
    /// **自动模式关着时什么都不做** —— 否则会凭空把计时器重新武装起来，
    /// 症状是「关了自动还自己翻页」。
    pub fn restart(&mut self, now: Instant) {
        if self.enabled {
            self.deadline.arm_at(now + self.speed.delay());
        }
    }

    /// 关闭自动模式（当前挂着的倒计时一并作废）。
    ///
    /// 对应原版 `DeleteTimerEvent` + 子态离开 3。
    pub fn stop(&mut self) {
        self.enabled = false;
        self.deadline.clear();
    }

    /// 运行时改速度档（原版「玩家临时调速」不打断倒计时，见 `docs/39` §5.3）。
    ///
    /// 只改档位、**不动已经挂着的到期时刻**，所以调速不会让当前这一页
    /// 忽然提前或延后翻。下一次 `restart` 才用新档。
    pub fn set_speed(&mut self, speed: AutoPageSpeed) {
        self.speed = speed;
    }

    /// 当前速度档。
    #[must_use]
    pub const fn speed(&self) -> AutoPageSpeed {
        self.speed
    }

    /// 自动模式是否开着（原版 ADV 子态 == 3）。
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 此刻是否挂着一个倒计时（原版「有没有事件句柄」`[this+0x25E4]`）。
    ///
    /// `enabled == true` 时它也可能是 `false` —— 那就是「刚翻完一页、
    /// 还没 `restart`」的瞬间。
    #[must_use]
    pub const fn is_timing(&self) -> bool {
        self.deadline.is_armed()
    }

    /// **消费式**到期判定。到期返回 `true` 并清除武装。
    ///
    /// 返回 `true` 之后请**立刻** `restart(now)`（若自动模式仍开着），
    /// 否则计时器会停在「未武装」，自动翻页就此停住。
    pub fn poll(&mut self, now: Instant) -> bool {
        self.deadline.poll(now)
    }

    /// 距离下一次翻页还有多久（调试 / UI 用）。
    #[must_use]
    pub fn remaining(&self, now: Instant) -> Option<Duration> {
        self.deadline.remaining(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::MAX_FRAME_DT;

    /// 一帧的墙钟间隔（模拟严重掉帧：每帧真实间隔 500 ms）。
    const STALL_MS: u64 = 500;

    // -----------------------------------------------------------------------
    // 坑的存在性（这两条是 rev-base 特别点出来的，必须成对）
    // -----------------------------------------------------------------------

    /// ⚠️ **坑存在**：只做 `now >= deadline` 比较、不清除，就会连推两次。
    ///
    /// 这条测试是「反例」：它故意用两种不带清除的写法，证明这个坑真的存在。
    /// 修好之后的写法见下一条 `poll_consumes_so_it_fires_exactly_once`。
    #[test]
    fn the_double_fire_pit_exists() {
        /// 朴素实现：只有比较，没有清除（= 忘了自动复位事件）。
        struct NaiveTimer {
            at: Instant,
        }
        impl NaiveTimer {
            fn poll(&self, now: Instant) -> bool {
                now >= self.at
            }
        }

        let t0 = Instant::now();
        let naive = NaiveTimer { at: t0 };
        assert!(naive.poll(t0), "第一次：到期");
        assert!(
            naive.poll(t0),
            "第二次 poll 仍为 true —— 不清除就会连推两次（原版靠自动复位事件避免）"
        );

        // 同一个坑，换成本类型的 `peek`（只查询、不清除）也一样
        let deadline = Deadline::at(t0);
        assert!(deadline.peek(t0), "第一次 peek：到期");
        assert!(
            deadline.peek(t0),
            "第二次 peek 仍为 true —— 所以它不能用来推进"
        );
    }

    /// **修好了**：`poll` 消费即清除，第二次问就是 `false`。
    #[test]
    fn poll_consumes_so_it_fires_exactly_once() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0);

        assert!(deadline.poll(t0), "第一次：到期");
        assert!(!deadline.poll(t0), "消费后已清除 → 第二次必须是 false");
        assert!(!deadline.is_armed(), "清除后不再武装");
        assert!(!deadline.peek(t0), "peek 也看不到东西了");
    }

    /// 一次武装跨 60 帧最多推一次（对应「一秒 60 帧里只该翻一页」）。
    #[test]
    fn fires_at_most_once_per_arming() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0 + Duration::from_millis(100));

        let mut fires = 0;
        for frame in 0..60u64 {
            if deadline.poll(t0 + Duration::from_millis(frame * 16)) {
                fires += 1;
            }
        }
        assert_eq!(fires, 1, "一次武装只推一次，得到 {fires} 次");
    }

    // -----------------------------------------------------------------------
    // 核心：dt 被截断时，deadline 仍按**真实时间**到期
    // -----------------------------------------------------------------------

    /// 连续掉帧（每帧真实 500 ms，`dt` 被截到 100 ms）时，
    /// 基于 `dt` 累加的计时器严重偏慢，而 [`Deadline`] 准点到期。
    ///
    /// 这条同时钉住两件事：
    /// 1. `Deadline` 的时间源是墙钟，不是 `dt`；
    /// 2. 「用 dt 累加」到底偏慢多少（4 帧后只走了 0.4 s，真实已经 2 s）。
    #[test]
    fn dt_clamp_does_not_delay_deadline() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0 + Duration::from_millis(1500));

        let mut dt_sum = 0.0f32;
        let mut fired_at_ms = None;
        for frame in 0..4u64 {
            // 这一帧的墙钟时刻（模拟每帧都卡 500 ms）
            let now = t0 + Duration::from_millis(frame * STALL_MS);
            // 与 `FrameClock::tick` 完全相同的截断：真实 0.5 s → 只剩 0.1 s
            let dt = (STALL_MS as f32 / 1000.0).clamp(0.0, MAX_FRAME_DT);
            dt_sum += dt;
            if deadline.poll(now) {
                fired_at_ms = Some(frame * STALL_MS);
            }
        }

        assert_eq!(
            fired_at_ms,
            Some(1500),
            "deadline 必须按真实时间在 1500 ms 到期"
        );
        assert!(
            (dt_sum - 0.4).abs() < 1e-6,
            "dt 累加 4 帧只有 0.4 s（每帧被截成 0.1），得到 {dt_sum}"
        );
        assert!(
            dt_sum < 1.5,
            "用 dt 累加的话 4 帧后还没到 1500 ms —— 这就是要避免的系统性偏慢"
        );
    }

    /// `dt` 恒为 0（`Instant` 重复、或者根本没在推进动画）时，
    /// 绝对时间照样在走，该到期就到期。
    #[test]
    fn deadline_ignores_dt_entirely() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0 + Duration::from_millis(100));

        assert!(!deadline.poll(t0), "0 ms 时还没到期");
        assert!(
            deadline.poll(t0 + Duration::from_millis(100)),
            "100 ms 时到期"
        );
    }

    /// 端到端：**自动翻页**在多页 + 连续卡顿下的推进页数必须按真实时间算。
    ///
    /// 这是本模块存在的全部理由的一次性验证。设定：
    ///
    /// * 每页挂 1500 ms（原版档位 1，`0x424DDE mov eax, 0x5DC`）；
    /// * 帧的真实间隔参差（正常 16 ms，中间穿插 500 ms 卡顿）；
    /// * 用来比较的「朴素 dt 累加」实现**完全不截断**都追不上 ——
    ///   更别说被 `MAX_FRAME_DT` 截断之后。
    ///
    /// # 为什么允许 3 页而不是咬死 4 页
    ///
    /// 6 秒 / 1500 ms 的理想值是 4 页，但**每页都从 poll 到的时刻重新武装**，
    /// 所以每页最多吃一次「轮询晚到」的误差（≤ 一帧 16 ms）。这是原版行为，
    /// 不是实现缺陷：`docs/39` §5.4 明确写了「到点了就翻，晚一帧无所谓」。
    /// 真正要钉住的是**不累积**：误差不会随页数增长（每页重新计时）。
    #[test]
    fn auto_page_simulation_follows_wall_clock_not_dt() {
        // 帧间隔序列：16 ms × 20 帧，然后一次 500 ms 卡顿，循环
        let mut frames = vec![16u64; 20];
        frames.push(STALL_MS);
        let total_ms: u64 = 6000;
        let mut seq = Vec::new();
        while seq.len() < 1024 {
            seq.extend_from_slice(&frames);
        }

        let t0 = Instant::now();
        let page_ms = Duration::from_millis(1500);

        // ① 用 Deadline（正确）
        let mut deadline = Deadline::at(t0 + page_ms);
        let mut page_times: Vec<u64> = Vec::new();
        let mut last_fire = t0;
        // ② 用 dt 累加（现状；dt 已按 `FrameClock` 的规则截断）
        let mut acc = 0.0f32;
        let mut pages_by_dt = 0;

        let mut now_ms = 0u64;
        for &gap in &seq {
            now_ms += gap;
            let now = t0 + Duration::from_millis(now_ms);

            if deadline.poll(now) {
                page_times.push(now.saturating_duration_since(last_fire).as_millis() as u64);
                last_fire = now;
                deadline.arm_at(now + page_ms);
            }

            let dt = (gap as f32 / 1000.0).clamp(0.0, MAX_FRAME_DT);
            acc += dt;
            while acc >= 1.5 {
                acc -= 1.5;
                pages_by_dt += 1;
            }

            if now_ms >= total_ms {
                break;
            }
        }

        // 6 秒墙钟里，1500 ms 的节拍至少该走完 3 页（理想 4 页，差一页是
        // 「最后一页的到期时刻刚好越过 6000 ms 边界」的正常边界效应）
        assert!(
            page_times.len() >= 3,
            "6 秒 / 1500 ms 至少该翻 3 页，实际 {} 页：{page_times:?}",
            page_times.len()
        );
        assert!(
            page_times.len() <= 4,
            "也不该多翻（会连推）：{} 页 {page_times:?}",
            page_times.len()
        );

        // 每两页之间的间隔必须落在 [1500, 1500 + 一次最长轮询间隙]。上限取
        // `STALL_MS`（500 ms）是因为本例的帧间隔序列里有一处 500 ms 卡顿：
        // 如果正好卡在到期点上，轮询就会晚 500 ms 才看见 —— 这正是原版
        // 「到点了就翻，晚一帧无所谓」的语义（`docs/39` §5.4）。
        // 但**绝不允许**间隔短于 1500 ms：那意味着连推。
        for gap_ms in &page_times {
            assert!(
                *gap_ms >= 1500,
                "相邻两页不该短于 1500 ms（那是连推），得到 {gap_ms} ms"
            );
            assert!(
                *gap_ms <= 1500 + STALL_MS,
                "最多晚一次轮询间隙（{STALL_MS} ms），得到 {gap_ms} ms"
            );
        }

        // 对照：dt 累加在同一段时间里明显偏慢
        assert!(
            pages_by_dt < page_times.len(),
            "dt 累加（被截断后）必须明显偏慢：{pages_by_dt} 页 vs {} 页",
            page_times.len()
        );
        assert!(
            acc < 1.5,
            "dt 累加器里还欠着时间（这正是不该拿它做长计时的原因）"
        );
    }

    // -----------------------------------------------------------------------
    // 边界与状态迁移
    // -----------------------------------------------------------------------

    /// 正好到点算到期（`>=` 语义），早 1 ms 不算。
    #[test]
    fn due_boundary_is_inclusive() {
        let t0 = Instant::now();
        let deadline = Deadline::at(t0 + Duration::from_millis(500));

        assert!(
            !deadline.peek(t0 + Duration::from_millis(499)),
            "早 1 ms 不该算到期"
        );
        assert!(
            deadline.peek(t0 + Duration::from_millis(500)),
            "正好到点算到期（>= 语义），否则 60 Hz 下会随机晚一帧"
        );
    }

    /// 未武装的截止点永远不到期，`remaining` 也没有值。
    #[test]
    fn idle_never_fires() {
        let t0 = Instant::now();

        assert!(!Deadline::idle().is_armed());
        assert!(!Deadline::idle().peek(t0 + Duration::from_secs(86_400)));

        let mut deadline = Deadline::idle();
        assert!(!deadline.poll(t0 + Duration::from_secs(86_400)));
        assert_eq!(Deadline::idle().remaining(t0), None);
    }

    /// `clear` 之后永远不到期（对应原版 `DeleteTimerEvent`）。
    #[test]
    fn clear_disarms() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0);
        assert!(deadline.is_armed());

        deadline.clear();

        assert!(!deadline.is_armed());
        assert!(
            !deadline.poll(t0 + Duration::from_secs(3600)),
            "清除后一小时也不到期"
        );
    }

    /// 每翻一页重新武装（原版「每轮新建计时器」）：新的倒计时从头算。
    #[test]
    fn rearm_starts_a_fresh_countdown() {
        let t0 = Instant::now();
        let mut deadline = Deadline::at(t0 + Duration::from_millis(200));

        assert!(!deadline.poll(t0 + Duration::from_millis(199)));
        assert!(deadline.poll(t0 + Duration::from_millis(200)));

        // 下一页：从现在起再挂 200 ms
        deadline.arm_at(t0 + Duration::from_millis(400));
        assert!(
            !deadline.poll(t0 + Duration::from_millis(399)),
            "重新武装后从头算"
        );
        assert!(deadline.poll(t0 + Duration::from_millis(400)));
    }

    /// `remaining` 单调递减、到期饱和为 0（不是负、也不是 `None`）。
    #[test]
    fn remaining_counts_down_and_saturates() {
        let t0 = Instant::now();
        let deadline = Deadline::at(t0 + Duration::from_millis(1500));

        assert_eq!(deadline.remaining(t0), Some(Duration::from_millis(1500)));
        assert_eq!(
            deadline.remaining(t0 + Duration::from_millis(1000)),
            Some(Duration::from_millis(500))
        );
        assert_eq!(
            deadline.remaining(t0 + Duration::from_millis(1500)),
            Some(Duration::ZERO),
            "正好到期 → 0，不是 None"
        );
        assert_eq!(
            deadline.remaining(t0 + Duration::from_millis(9000)),
            Some(Duration::ZERO),
            "过期后饱和为 0"
        );
    }

    /// `after` / `arm` 是真的从「现在」起算（不是从某个固定基准）。
    #[test]
    fn after_and_arm_schedule_from_now() {
        let mut zero = Deadline::after(Duration::ZERO);
        assert!(zero.poll(Instant::now()), "0 延迟应当立刻到期");

        let mut armed = Deadline::idle();
        armed.arm(Duration::from_secs(60));
        assert!(armed.is_armed());
        assert!(!armed.peek(Instant::now()), "60 s 内不该到期");
    }

    /// 默认值就是「未武装」，且 [`Copy`]（闭包里持有它的前提）。
    #[test]
    fn default_is_idle_and_copyable() {
        let deadline = Deadline::default();
        assert_eq!(deadline, Deadline::idle());

        let copy = deadline;
        assert!(!copy.is_armed());
        assert_eq!(deadline, copy, "Copy 语义：复制之后两者独立，但值相同");
    }

    /// [`Deadline`] 能直接活在 [`FrameFn`] 闭包里 —— **`App` 的签名不用动**。
    ///
    /// 这条是编译期契约，只做类型检查、不调用回调：`Renderer` 在单测里
    /// 造不出来（它的 `new` 要 `Arc<Window>`），但「闭包能不能捕获一个可变的
    /// `Deadline` 并满足 `FnMut`」是能验证的 —— 而这恰好就是接线时唯一
    /// 有风险的环节（`Fn` 会编译失败，`FnMut` 不会）。
    ///
    /// 顺带钉住 API 形状：契约为
    /// `FnMut(f32, &mut Renderer) -> Vec<SpriteDraw>`，**没有**任何计时器参数。
    #[test]
    fn deadline_lives_inside_a_frame_callback_without_changing_app() {
        use crate::window::FrameFn;
        use std::time::Duration;

        let mut deadline = Deadline::idle();
        let frame: FrameFn = Box::new(move |_dt: f32, _renderer: &mut crate::Renderer| {
            // 每帧问一次：到期就推进并重新武装（消费式，不会连推）
            if deadline.poll(Instant::now()) {
                deadline.arm(Duration::from_millis(1500));
            }
            Vec::new()
        });

        // 只证明它构造得出来；真的调需要 GPU
        let _ = frame;
    }

    /// 极端 delay 不该 panic（`Instant` 溢出退化为未武装）。
    #[test]
    fn absurd_delay_does_not_panic() {
        let mut deadline = Deadline::idle();
        deadline.arm(Duration::from_secs(u64::MAX));
        // 溢出的结果允许是「未武装」或「很久以后」，唯一不允许的是 panic
        let _ = deadline.peek(Instant::now());
    }

    // -----------------------------------------------------------------------
    // 自动翻页：三档速度（`0x424DC6` 的 dec/je 链）
    // -----------------------------------------------------------------------

    /// 三档数值必须与原版反汇编一字不差。
    ///
    /// `0x424DC6` 起：档 1 → `0x5DC`=1500、档 2 → `0x9C4`=2500、
    /// 其他 → `0x12C`=300（`docs/39` §5.4）。
    #[test]
    fn auto_page_speed_matches_original_disassembly() {
        assert_eq!(AutoPageSpeed::Tier1.delay_ms(), 1500);
        assert_eq!(AutoPageSpeed::Tier2.delay_ms(), 2500);
        assert_eq!(AutoPageSpeed::Other.delay_ms(), 300);

        // 十六进制常量也钉一遍，防止有人「顺手调一下手感」
        assert_eq!(AutoPageSpeed::Tier1.delay_ms(), 0x5DC);
        assert_eq!(AutoPageSpeed::Tier2.delay_ms(), 0x9C4);
        assert_eq!(AutoPageSpeed::Other.delay_ms(), 0x12C);
    }

    /// 档位字节映射：只有 1 / 2 是特殊值，**其余全部 300 ms**。
    ///
    /// 包括 0、3、255 —— 原版是 `dec; je` 链，落到默认分支就是 300。
    #[test]
    fn auto_page_speed_byte_mapping_has_only_two_special_values() {
        assert_eq!(AutoPageSpeed::from_byte(1), AutoPageSpeed::Tier1);
        assert_eq!(AutoPageSpeed::from_byte(2), AutoPageSpeed::Tier2);

        for b in [0u32, 3, 4, 7, 255, u32::MAX] {
            assert_eq!(
                AutoPageSpeed::from_byte(b),
                AutoPageSpeed::Other,
                "档位 {b} 应当落到 Other(300 ms)"
            );
        }

        // 默认档就是未设置（0）对应的那一档
        assert_eq!(AutoPageSpeed::default(), AutoPageSpeed::Other);
    }

    /// 计时器未启用时 `poll` 恒 false、`restart` 不擅自启用。
    #[test]
    fn auto_page_timer_off_stays_off() {
        let t0 = Instant::now();
        let mut timer = AutoPageTimer::off();

        assert!(!timer.is_enabled());
        assert!(
            !timer.poll(t0 + Duration::from_secs(86_400)),
            "未启用时永不到期"
        );

        // 关键：restart 不能把一个关着的计时器打开
        timer.restart(t0);
        assert!(!timer.is_enabled(), "restart 不该把关着的计时器武装起来");
    }

    /// 启用 → 到期 → 消费 → restart，循环三页：每页间隔就是档位时长。
    #[test]
    fn auto_page_timer_pages_at_configured_interval() {
        let t0 = Instant::now();
        let mut timer = AutoPageTimer::off();
        timer.start(AutoPageSpeed::Tier1, t0); // 1500 ms
        assert!(timer.is_enabled());

        let mut pages = Vec::new();
        // 按 16 ms 一帧推进 5 秒
        for frame in 1..=312u64 {
            let now = t0 + Duration::from_millis(frame * 16);
            if timer.poll(now) {
                pages.push(frame * 16);
                timer.restart(now);
            }
        }

        assert_eq!(pages.len(), 3, "5 秒 / 1500 ms 应当翻 3 页，得到 {pages:?}");
        for (i, at) in pages.iter().enumerate() {
            let want = (i as u64 + 1) * 1500;
            assert!(
                *at >= want && *at <= want + 16,
                "第 {} 页应当在 {want}~{want}+16 ms 到期，实际 {at}",
                i + 1
            );
        }
    }

    /// 三档速度各自生效：同样 6 秒，300 ms 档翻得比 2500 ms 档多得多。
    #[test]
    fn faster_tier_pages_more_often() {
        fn count_pages(speed: AutoPageSpeed, total_ms: u64) -> usize {
            let t0 = Instant::now();
            let mut timer = AutoPageTimer::off();
            timer.start(speed, t0);
            let mut n = 0;
            for frame in 1..=(total_ms / 16) {
                let now = t0 + Duration::from_millis(frame * 16);
                if timer.poll(now) {
                    n += 1;
                    timer.restart(now);
                }
            }
            n
        }

        let slow = count_pages(AutoPageSpeed::Tier2, 6000); // 2500 ms
        let mid = count_pages(AutoPageSpeed::Tier1, 6000); // 1500 ms
        let fast = count_pages(AutoPageSpeed::Other, 6000); // 300 ms

        assert!(
            slow < mid,
            "2500 ms 档应当比 1500 ms 档翻得少：{slow} vs {mid}"
        );
        assert!(
            mid < fast,
            "1500 ms 档应当比 300 ms 档翻得少：{mid} vs {fast}"
        );

        // 2500 ms：6 秒内 2 页（第 3 页落在 7500 ms，越界）
        assert_eq!(slow, 2);
        // 1500 ms：6 秒内 3 页
        assert_eq!(mid, 3);
        // 300 ms：6 秒内 19 页，**不是理想的 20 页**。
        //
        // 原因是每次翻页都从「轮询看见到期的时刻」重新计时，而 300 ms
        // 不是 16 ms 帧长的整数倍，每页要多等最多一帧（→ 304 ms）。
        // 19 × 304 = 5776 ms，第 20 页要到 6080 ms 才到期，刚好越界。
        //
        // **这是原版行为，不是缺陷**：`docs/39` §5.4 记的 `0x426650`
        // 就是「零超时轮询 + 推进后立刻删定时器」，下一轮 `0x424DE8`
        // 从那一刻重新 SetTimerEvent —— 同样的量化误差。原版明确不追求
        // 精确（"晚一帧无所谓，但绝不能因为掉帧而越拖越慢"），
        // 而这里误差**不累积**：每页重新计时，不会越翻越慢。
        assert_eq!(
            fast, 19,
            "300 ms 档 6 秒内 19 页（每页量化到 304 ms 的累积后果）"
        );
    }

    /// `stop` 之后即使时间到了也不翻（原版删掉计时器）。
    #[test]
    fn auto_page_timer_stop_prevents_paging() {
        let t0 = Instant::now();
        let mut timer = AutoPageTimer::off();
        timer.start(AutoPageSpeed::Other, t0);
        timer.stop();

        assert!(!timer.is_enabled());
        assert!(
            !timer.poll(t0 + Duration::from_secs(10)),
            "停用后不该再翻页"
        );
    }

    /// 运行时调速**不打断**已挂着的倒计时（`docs/39` §5.3 的行为）。
    ///
    /// 原版「玩家临时调速」不重建计时器句柄，所以当前这一页的到期时刻不变，
    /// 新档从下一次 `restart` 起生效。
    #[test]
    fn changing_speed_does_not_disturb_pending_deadline() {
        let t0 = Instant::now();
        let mut timer = AutoPageTimer::off();
        timer.start(AutoPageSpeed::Tier1, t0); // 1500 ms

        // 中途改成 300 ms 档
        timer.set_speed(AutoPageSpeed::Other);
        assert_eq!(timer.speed(), AutoPageSpeed::Other);

        // 原定 1500 ms 的到期时刻没变
        assert!(
            !timer.poll(t0 + Duration::from_millis(1499)),
            "不该被新档提前"
        );
        assert!(
            timer.poll(t0 + Duration::from_millis(1500)),
            "应当在原定时刻到期"
        );

        // 重新计时后按新档走：从 1500 起 300 ms → 1800 到期
        timer.restart(t0 + Duration::from_millis(1500));
        assert!(
            !timer.poll(t0 + Duration::from_millis(1799)),
            "新档 300 ms，1799 时还没到"
        );
        assert!(timer.poll(t0 + Duration::from_millis(1800)), "1800 时到期");
    }

    /// 未启动过的计时器 `remaining` 是 `None`；启动后可读。
    #[test]
    fn auto_page_timer_remaining() {
        let t0 = Instant::now();
        let mut timer = AutoPageTimer::off();
        assert_eq!(timer.remaining(t0), None);

        timer.start(AutoPageSpeed::Tier1, t0);
        assert_eq!(timer.remaining(t0), Some(Duration::from_millis(1500)));
        assert_eq!(
            timer.remaining(t0 + Duration::from_millis(1000)),
            Some(Duration::from_millis(500))
        );
    }
}
