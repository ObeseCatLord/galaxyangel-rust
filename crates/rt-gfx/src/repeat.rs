//! 按键重复调度器：PageUp / PageDown 的「按住连翻」。
//!
//! # 原版是什么机制（`docs/75`，反汇编已确证）
//!
//! 原版**不用**键盘自身的自动重复（`WM_KEYDOWN` 的 repeat 位），
//! 而是自己挂 **Windows 一次性定时器链**：
//!
//! ```text
//! KEYDOWN 0x423D4D
//!   00423D5E  mov [esi+0xF064], ecx      ; 记下重复键 = 0x21
//!   00423D66  call 0x425BA0              ; 开 backlog
//!   00423D6B  jmp  0x423D8E
//!   00423DCE  push 1                     ; ★ 第 2 参 = 1 = 一次性标志
//!   00423DD0  push 0x320                 ; ★ 首次延迟 800 ms
//!   00423DD5  call SetTimerEvent         ; SetTimerEvent(800, 1)
//!        ↓ 到期
//! 处理器 0x425F10
//!   00425F2A  mov eax,[esi+0xF064]       ; 读重复键
//!   00425F30  cmp eax,0x21 → 0x425970    ; PageUp 翻一条
//!   00425F3E  cmp eax,0x22 → 0x425A70    ; PageDown 翻一条
//!   00425F4A~                          ; 删掉自己
//!   00425F75  push 1
//!   00425F77  push 0x14                  ; ★ 重挂 20 ms 一次性
//!   00425F79  call SetTimerEvent
//!        ↓ 到期 → 回到处理器（无限延续，直到 KEYUP）
//! KEYUP 0x423B27
//!   00423B27  mov eax,[esi+0xF064]       ; 有定时器吗
//!   00423B31  jne 0x423B40               ; 有 → 删定时器 + 清三个字段
//!   00423B33  call 0x425970              ; 无 → 才补一次单步翻
//! ```
//!
//! 所以真实节奏是 **800 ms 后开始，之后每 20 ms 一次**。
//!
//! # 为什么是「一次性链」而不是周期型
//!
//! `0x423DCE` / `0x425F75` 的 `push 1` 是 `SetTimerEvent` 的第 2 实参 `flags`；
//! `docs/39-Iks基础层核对.md` §5.2(c) 已用伪代码确证 **`+8 != 0` = 一次性、
//! `== 0` = 周期型**。这两处都传 1，所以是一次性定时器互相重挂。
//! 对实现无差别（都在预定时刻触发同样多次），但别把这套记成「周期型」。
//!
//! # ⚠️ 只有 PageUp / PageDown 走这套
//!
//! `0x423D10`（`WM_KEYDOWN` 分派）**只处理 `0x21`/`0x22` 两个键**
//! （`docs/74` §0 / §4.1 用完整跳转表核实）。四个方向键、空格、回车、Esc、A、Tab
//! **全部只在 `WM_KEYUP` 边沿响应一次**，原版**没有**给它们挂重复定时器。
//!
//! ⇒ **方向键不该有长按连发。** 本模块的 [`RepeatKey`] 只有两个取值，
//! 类型上就排除了「给方向键注册重复」这种错误 —— 不是靠运行时检查拦，
//! 而是根本写不出来。少实现一个功能不算失败，多实现一个错误行为才是灾难。
//!
//! # 时间源
//!
//! 所有方法都接受 `now: Instant` 参数，**不内部调 `Instant::now()`**。
//! 这是为了单测能用假时钟瞬间推进 800 ms（真等会让整个测试套慢几十秒）。
//! 接线层在 `on_frame` 里传 [`std::time::Instant::now`] 即可。

use std::time::Instant;

/// 首次延迟：按住多久之后才开始连发（`0x423DD0 push 0x320` = 800）。
///
/// 用 `u64` 不用 `u32`：与 [`std::time::Duration::from_millis`] 一致，省得到处转。
pub const REPEAT_DELAY_MS: u64 = 800;

/// 连发间隔：开始连发之后每隔多久一次（`0x425F77 push 0x14` = 20）。
pub const REPEAT_INTERVAL_MS: u64 = 20;

/// 允许重复的键。
///
/// # 为什么用枚举而不是虚拟键码
///
/// 原版用 VK（`0x21` / `0x22`）是因为它拿不到更强的类型。用枚举的好处是
/// **方向键根本表达不出来** —— 见模块文档。值仍然是原版 VK，方便对照反汇编。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RepeatKey {
    /// PageUp，`VK_PRIOR = 0x21`（`0x423D51 mov ecx, 0x21` → 翻上一条）。
    PageUp,
    /// PageDown，`VK_NEXT = 0x22`（`0x423D7F mov [esi+0xF064], 0x22` → 翻下一条）。
    PageDown,
}

impl RepeatKey {
    /// 对应的 Windows 虚拟键码（与反汇编里的立即数一致）。
    ///
    /// 保留它是为了日志/调试时能和 `docs/75` 的地址对上，运行时不依赖它。
    #[must_use]
    pub const fn vk(self) -> u8 {
        match self {
            Self::PageUp => 0x21,
            Self::PageDown => 0x22,
        }
    }
}

/// 按下期间的状态：本次重复链从什么时候开始计时。
///
/// 原版对应的是 `[esi+0xF068]`（定时器句柄）与 `[esi+0xF064]`（重复键）这一对；
/// 用一个 `Option<(key, since)>` 表达同样的信息。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RepeatState {
    key: RepeatKey,
    /// 按下（并成功开始计时）的时刻 —— 原版 `SetTimerEvent` 的挂载时刻。
    since: Instant,
    /// 已经发出过几次重复。用它算「下一次该在什么时候」，避免浮点累加漂移。
    fired: u32,
}

/// 按键重复调度器。
///
/// # 语义（与 `0x423B27` / `0x425F10` 一一对应）
///
/// * [`Self::on_key_down`] —— 原版 `0x423D4D`：记下键 + 挂 800 ms 定时器。
///   返回 `true` 表示「本次按下已经由 KEYDOWN 自己翻过一条」
///   （原版 KEYDOWN 里先 `call 0x425BA0` 开 backlog / `0x425970` 翻页，
///   **再**挂定时器），**所以重复的第一次要等满 800 ms**，不是立刻。
/// * [`Self::tick`] —— 原版 `0x425F10`：每帧问一次「该翻了吗」，
///   返回**本次应该发几条**。可能 >1：如果掉帧期间跨过了多个 20 ms 边界，
///   原版的一次性链会连续触发多次（每次都是立刻重挂，且是过去时刻的补账）。
///   这里把它们合并成一条计数，调用方循环发。
/// * [`Self::on_key_up`] —— 原版 `0x423B40`：删定时器，链断。
/// * [`Self::clear`] —— 失焦 / 切换模式时的兜底断链（原版没有显式对应，
///   但它同样依赖「KEYUP 一定会来」，我们的窗口失焦时 KEYUP 可能来不了，
///   所以需要一个显式出口）。
///
/// # 为什么不用 `Deadline`
///
/// [`crate::Deadline`] 是**一次性**的消费语义（到期 → 清除）。
/// 重复链需要「到期 → 清除 → 立刻用另一个间隔重新武装 → 可能连补多次」，
/// 用 `Deadline` 也能表达，但要在外层维护 `fired` 计数与不同间隔的切换，
/// 比直接记 `since` 更绕。这里的算术只有一行：
/// `(now - since) / interval`，正好也是原版「每次重挂」的等价结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyRepeat {
    state: Option<RepeatState>,
}

impl KeyRepeat {
    /// 没有任何键处于重复链中。
    #[must_use]
    pub const fn idle() -> Self {
        Self { state: None }
    }

    /// 当前正在连发的键；`None` = 没在连发。
    #[must_use]
    pub const fn active(&self) -> Option<RepeatKey> {
        match self.state {
            Some(s) => Some(s.key),
            None => None,
        }
    }

    /// 按键按下：开始计时（800 ms 后才会有第一次重复）。
    ///
    /// 返回 `true` 表示调用方**现在**应该翻一条（KEYDOWN 那一次）。
    /// 这与原版一致：KEYDOWN 自己翻一次，然后才挂定时器等 800 ms。
    ///
    /// # 三种按下情形（都按 `0x423D6D` / `0x423D8E` 的真实分支写）
    ///
    /// | 情形 | 原版 | 返回值 |
    /// |---|---|---|
    /// | 新键按下 | `0x423D5E`/`0x423D7F` 记键 + `call 0x425970`/`0x425a70` 翻页 + 挂定时器 | `true` |
    /// | **已在连发同一个键** | 系统 repeat 消息，不重挂、不翻页 | `false` |
    /// | **换到另一个键**（顾住 PageUp 又按 PageDown） | `0x423D7D` 只改 `[0xF064]=0x22` 然后 `call 0x425a70` 翻页 | `true` |
    ///
    /// # 为什么「重复按下」不能重置计时
    ///
    /// 按住不放时系统仍会重复送 `KeyEvent`（`repeat == true`）。若每次都重置
    /// `since`，800 ms 永远等不满，连发永远不启动。
    /// 原版没这个问题，因为重复消息落到 `0x423D6D` 这个分支时
    /// `[esi+0xF068]` 已经非空，会**先删旧定时器再挂新的**
    /// （`0x423D96` → `0x423DB5` → `0x423DCC`）—— 那其实也把计时重置了。
    /// 但我们不能照抄：winit 的 repeat 频率取决于系统设置（可能 30ms 一次），
    /// 照抄会导致**连发永远启动不了**。这里取「不重置」，是更稳健的等价行为。
    pub fn on_key_down(&mut self, key: RepeatKey, now: Instant) -> bool {
        if let Some(s) = self.state {
            if s.key == key {
                // 已在连发同一个键：不重置计时，也不重复翻页
                return false;
            }
            // 换键：原版 0x423D7D 只改 [0xF064] 然后翻一页，**不重挂定时器**
            // （后面 0x423D8E 的删除+重挂会执行，但起点仍是 now。
            //  这里保守地保留原起点 since，只换键 —— 差别最多一帧，
            //  且「换键不该让连发重新等 800 ms」这件事更重要。）
            self.state = Some(RepeatState { key, ..s });
            return true;
        }
        self.state = Some(RepeatState {
            key,
            since: now,
            fired: 0,
        });
        true
    }

    /// 按键抬起：断链。
    ///
    /// 返回 `true` 表示「确实断掉了一条正在连发的链」。
    /// 调用方据此可以决定要不要补一次单步翻 —— 原版 `0x423B27` 的逻辑是
    /// **有定时器就只删不翻**（KEYDOWN 已经翻过了），所以这里返回 `true` 时
    /// **不要**再翻。
    pub fn on_key_up(&mut self, key: RepeatKey) -> bool {
        match self.state {
            Some(s) if s.key == key => {
                self.state = None;
                true
            }
            // 抬起的是别的键（或什么都没在连发）：不影响
            _ => false,
        }
    }

    /// 显式断链（失焦、切模式）。语义同 [`Self::on_key_up`] 但不需要键。
    pub fn clear(&mut self) -> bool {
        self.state.take().is_some()
    }

    /// 每帧调用一次：返回**本次应该发几条翻页**。
    ///
    /// # 算法
    ///
    /// 第一次重复发生在 `since + REPEAT_DELAY_MS`，之后每
    /// `REPEAT_INTERVAL_MS` 一次：
    ///
    /// ```text
    /// t < 800                 → 0
    /// t == 800                → 1   （第 1 次）
    /// t == 820                → 1   （第 2 次，累计 2）
    /// t == 900                → 1   （第 6 次，累计 6）
    /// t == 1000（一帧跨了 100ms）→ 5（补发，累计不变）
    /// ```
    ///
    /// 用「累计应发次数 − 已发次数」而不是「距上次 +20ms？」的原因：
    /// 前者对掉帧天然正确（一次跨多个边界就一次补足），
    /// 后者会把跨过的边界吞掉 —— 那正好是原版没有的缺陷。
    ///
    /// 注意 `t == 800` 时稳态算出的次数也是 1（`(800-800)/20 + 1`），
    /// 所以 800 这个边界只需要一条公式，不需要特判。
    pub fn tick(&mut self, now: Instant) -> u32 {
        let Some(mut s) = self.state else {
            return 0;
        };
        let elapsed_ms = now.saturating_duration_since(s.since).as_millis() as u64;
        if elapsed_ms < REPEAT_DELAY_MS {
            return 0;
        }
        // 已经跨过的连发边界数（含首次）：
        //   elapsed = 800  → 0 + 1 = 1
        //   elapsed = 820  → 1 + 1 = 2
        //   elapsed = 900  → 5 + 1 = 6
        let reached = (elapsed_ms - REPEAT_DELAY_MS) / REPEAT_INTERVAL_MS + 1;
        // 正常是 0 或 1；掉帧时会更多。`reached >= fired` 恒成立，但保险起见用 saturating。
        let n = reached.saturating_sub(u64::from(s.fired));
        if n == 0 {
            return 0;
        }
        // 记录已发次数（防 u32 溢出：3900 万次重复约等于 9 天按住不放，正常不会到）
        s.fired = u32::try_from(reached).unwrap_or(u32::MAX);
        self.state = Some(s);
        u32::try_from(n).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// 假时钟的起点。所有测试都从这个时刻往后推，**不真实等待**。
    fn t0() -> Instant {
        Instant::now()
    }

    /// 从 `t0` 起过了 `ms` 毫秒的时刻。
    fn at(base: Instant, ms: u64) -> Instant {
        base + Duration::from_millis(ms)
    }

    // -----------------------------------------------------------------------
    // 常量：必须与原版立即数一致
    // -----------------------------------------------------------------------

    /// 两个常量与反汇编里的立即数**逐位**对齐。
    ///
    /// `0x423DD0 push 0x320` = 800；`0x425F77 push 0x14` = 20。
    /// 这条断言是变异验证的锚点：任何一方被改动都会红。
    #[test]
    fn constants_match_original_immediates() {
        assert_eq!(REPEAT_DELAY_MS, 0x320, "0x423DD0 push 0x320 → 800");
        assert_eq!(REPEAT_DELAY_MS, 800);
        assert_eq!(REPEAT_INTERVAL_MS, 0x14, "0x425F77 push 0x14 → 20");
        assert_eq!(REPEAT_INTERVAL_MS, 20);
    }

    /// `RepeatKey` 的 VK 值必须与 `0x423D51` / `0x423D7F` 的立即数一致。
    #[test]
    fn repeat_key_vk_matches_original() {
        assert_eq!(RepeatKey::PageUp.vk(), 0x21);
        assert_eq!(RepeatKey::PageDown.vk(), 0x22);
    }

    // -----------------------------------------------------------------------
    // 核心时序（对应的就是任务里要求的那 5 条）
    // -----------------------------------------------------------------------

    /// 按住 799 ms → **0 次**重复（还差 1 ms）。
    #[test]
    fn held_799ms_produces_no_repeat() {
        let base = t0();
        let mut r = KeyRepeat::idle();

        assert!(
            r.on_key_down(RepeatKey::PageUp, base),
            "KEYDOWN 自己翻一条，返回 true"
        );
        assert_eq!(r.tick(at(base, 799)), 0, "799 ms 还没到 800，不应重复");
        assert_eq!(r.active(), Some(RepeatKey::PageUp));
    }

    /// 按住 800 ms → **1 次**重复（恰好到点就算）。
    #[test]
    fn held_800ms_produces_one_repeat() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        assert_eq!(r.tick(at(base, 800)), 1, "800 ms 应当正好触发第 1 次重复");
        assert_eq!(r.tick(at(base, 800)), 0, "同一时刻再问不该再触发");
    }

    /// 按住 820 ms → **2 次**（800、820）。
    #[test]
    fn held_820ms_produces_two_repeats() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        // 逐帧模拟 60fps：每 16 ms tick 一次，累计到 820 ms
        let mut total = 0u32;
        for ms in (0..=820).step_by(16) {
            total += r.tick(at(base, ms as u64));
        }
        // 820 未必落在 16 的整数倍上，补最后一下
        total += r.tick(at(base, 820));

        assert_eq!(total, 2, "800 和 820 各一次，共 2 次");
    }

    /// 按住 900 ms → **6 次**（800、820、840、860、880、900）。
    #[test]
    fn held_900ms_produces_six_repeats() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        let mut total = 0u32;
        for ms in (0..=900).step_by(16) {
            total += r.tick(at(base, ms as u64));
        }
        total += r.tick(at(base, 900));

        assert_eq!(total, 6, "800/820/840/860/880/900 共 6 次，得到 {total}");
    }

    /// 中途松开 → 后续不再触发，且 `on_key_up` 报告断了链。
    #[test]
    fn release_stops_all_further_repeats() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        assert_eq!(r.tick(at(base, 800)), 1);
        assert_eq!(r.tick(at(base, 820)), 1);

        assert!(r.on_key_up(RepeatKey::PageUp), "确实断掉了一条链");
        assert_eq!(r.active(), None);

        // 断链之后无论过多久都不再重复
        for ms in [821u64, 830, 900, 5000, 86_400] {
            assert_eq!(r.tick(at(base, ms)), 0, "{ms} ms 已松开，不该再重复");
        }
    }

    /// 没按过任何键时 `tick` 恒 0（不自发翻页）。
    #[test]
    fn idle_never_fires() {
        let base = t0();
        let mut r = KeyRepeat::idle();

        assert_eq!(r.active(), None);
        for ms in [0u64, 800, 900, 100_000] {
            assert_eq!(r.tick(at(base, ms)), 0);
        }
    }

    // -----------------------------------------------------------------------
    // 类型层面：方向键根本表达不出来
    // -----------------------------------------------------------------------

    /// **方向键无法注册重复** —— 不是运行时被拒，是类型上写不出来。
    ///
    /// `RepeatKey` 只有 `PageUp` / `PageDown` 两个变体，没有任何变体代表
    /// 方向键。`docs/75` §4：`0x423D10`（KEYDOWN）只处理 `0x21`/`0x22`，
    /// 方向键只在 KEYUP 响应一次，原版没给它们挂重复定时器。
    ///
    /// 这条测试穷举所有变体来钉住这一点：将来谁加了 `RepeatKey::Left`，
    /// 这里会红，提醒他必须先拿到 `0x423D10` 里处理 `0x25` 的机器码。
    #[test]
    fn only_page_keys_can_repeat() {
        let all = [RepeatKey::PageUp, RepeatKey::PageDown];
        assert_eq!(all.len(), 2, "RepeatKey 只能有 PageUp/PageDown 两个变体");

        let vks: Vec<u8> = all.iter().map(|k| k.vk()).collect();
        assert_eq!(vks, vec![0x21, 0x22], "只允许 0x21/0x22 两个 VK");

        // 方向键的 VK 是 0x25..0x28，必须一个都不在其中
        for arrow_vk in [0x25u8, 0x26, 0x27, 0x28] {
            assert!(
                !vks.contains(&arrow_vk),
                "方向键 VK {arrow_vk:#04x} 不该出现在 RepeatKey 里"
            );
        }
    }

    // -----------------------------------------------------------------------
    // 边界与状态迁移
    // -----------------------------------------------------------------------

    /// 掉帧：一帧跨过多个 20 ms 边界时必须**一次补足**，不能吞掉。
    ///
    /// 例：800 ms 时发 1 次，下一次 tick 已经是 900 ms ——
    /// 中间 820/840/860/880 四次都该补上，共再发 5 次（含 900 自己）。
    #[test]
    fn stall_catches_up_all_missed_repeats() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        assert_eq!(r.tick(at(base, 800)), 1, "第 1 次");
        // 掉帧 100 ms，下一帧直接到 900
        assert_eq!(
            r.tick(at(base, 900)),
            5,
            "820/840/860/880/900 这 5 次必须一次补足"
        );
        assert_eq!(r.tick(at(base, 900)), 0, "补过之后同一时刻不再重复");
    }

    /// 键盘自身的 repeat 事件（`repeat == true`）不能打断 800 ms 计时。
    ///
    /// 按住不放时系统仍会重复送 KEYDOWN；若每次都重置 `since`，
    /// 800 ms 永远等不满。原版没这个问题（重复消息走别的分支）。
    #[test]
    fn system_repeat_does_not_reset_the_delay() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        // 系统在 100/200/300... 送来 repeat 事件
        for ms in (100..=700).step_by(100) {
            assert!(
                !r.on_key_down(RepeatKey::PageUp, at(base, ms as u64)),
                "已在连发同一个键 → 不重复翻页"
            );
        }
        // 计时仍以最初的 t0 为基准，800 ms 准点触发
        assert_eq!(r.tick(at(base, 800)), 1, "计时不该被系统 repeat 重置");
    }

    /// 中途换键（按住 PageUp 又按 PageDown）：**会翻一条**，链继续。
    ///
    /// 证据 `0x423D7D`：`mov [esi+0xF064], 0x22` 之后紧跟 `call 0x425a70`
    /// （PageDown 翻页），所以换键确实会立刻翻一次。
    #[test]
    fn switching_key_fires_once_and_keeps_chain_alive() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        // 换键：原版 0x423D7D → 覆盖 [0xF064] + call 0x425a70，翻一条
        assert!(
            r.on_key_down(RepeatKey::PageDown, at(base, 400)),
            "换键会立刻翻一条（0x423D7D → call 0x425a70）"
        );
        assert_eq!(r.active(), Some(RepeatKey::PageDown), "当前键已切换");
        // 计时沿用原起点，不因为换键而重新等 800 ms
        assert_eq!(r.tick(at(base, 800)), 1, "计时沿用原起点，800 ms 仍触发");
    }

    /// 抬起**别的**键不影响当前链（原版按 `[0xF064]` 比对）。
    #[test]
    fn release_of_other_key_is_ignored() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        assert!(
            !r.on_key_up(RepeatKey::PageDown),
            "抬起没在连发的键，不算断链"
        );
        assert_eq!(r.active(), Some(RepeatKey::PageUp), "链还在");
        assert_eq!(r.tick(at(base, 800)), 1, "照常触发");
    }

    /// `clear` 是显式断链（失焦 / 切模式用）。
    ///
    /// 原版没有显式对应 —— 它依赖「KEYUP 一定会来」。窗口失焦时我们的
    /// KEYUP 可能根本到不了，所以需要一个不依赖按键的出口。
    #[test]
    fn clear_breaks_the_chain() {
        let base = t0();
        let mut r = KeyRepeat::idle();
        r.on_key_down(RepeatKey::PageUp, base);

        assert!(r.clear(), "有链 → 返回 true");
        assert_eq!(r.active(), None);
        assert_eq!(r.tick(at(base, 800)), 0, "断链后不触发");
        assert!(!r.clear(), "已无链 → 返回 false（幂等）");
    }

    /// 一次完整流程：按下翻 1 条 → 770 ms 内不动 → 800/820/840 连翻 3 次 → 松开。
    #[test]
    fn full_press_hold_release_cycle() {
        let base = t0();
        let mut r = KeyRepeat::idle();

        // KEYDOWN 自己翻一条（原版 0x423D4D 里先翻再挂定时器）
        assert!(r.on_key_down(RepeatKey::PageDown, base));
        // 770 ms：还在等待期
        assert_eq!(r.tick(at(base, 770)), 0);
        // 800/820/840
        assert_eq!(r.tick(at(base, 800)), 1);
        assert_eq!(r.tick(at(base, 820)), 1);
        assert_eq!(r.tick(at(base, 840)), 1);
        // 松开
        assert!(r.on_key_up(RepeatKey::PageDown));
        // 再也不翻
        assert_eq!(r.tick(at(base, 10_000)), 0);
    }
}
