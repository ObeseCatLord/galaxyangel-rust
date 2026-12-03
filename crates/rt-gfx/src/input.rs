//! 输入语义层：把窗口库的原始事件翻成**游戏语义**，并做坐标换算。
//!
//! # 为什么要这一层
//!
//! `window.rs` 之前是封闭的：事件只有「关窗 / Esc / 改尺寸 / 重绘」四种，
//! 画面算一次就再也不变。上层（`apps/desktop`）因此无法让 ADV 被点击推进，
//! 也做不出会动的菜单。
//!
//! 本模块提供两件事：
//!
//! 1. [`InputEvent`] —— 与 winit 解耦的语义事件。**上层不用 import winit**
//!    （`apps/desktop` 的 `Cargo.toml` 里确实没有 winit 依赖）。
//! 2. [`Viewport`] / [`to_game_coords`] —— 窗口像素 ↔ 游戏坐标（640×480）换算。
//!
//! # 坐标换算的**事实依据**（不是猜的）
//!
//! 先看现在渲染到底怎么映射：
//!
//! * `renderer.rs` 的着色器：`ndc = pos / globals.screen * 2 - 1`；
//! * `globals.screen` 在 `Renderer::resize` 里被设成**交换链尺寸**，
//!   也就是窗口的内区物理像素（`window.inner_size()`）。
//!
//! 也就是说，今天的渲染是「**游戏坐标 = 窗口物理像素**，1:1、原点左上、
//! 没有缩放也没有偏移」。窗口 640×480 时两者恰好重合，所以看不出问题；
//! 一旦把窗口拉大（审计 `L27`），内容会贴着左上角不变大 —— 鼠标换算要是
//! 直接照抄这个 1:1，在「游戏坐标必须是 0..640」的语义下就错了
//! （拉大到 800 宽时鼠标右半边会给出 x>640 的非法游戏坐标）。
//!
//! 所以这里显式引入「视口」（[`Viewport`]）：**把 640×480 等比装进窗口内区，
//! 多出来的部分留黑边**。`window.rs` 用同一个视口把绘制坐标缩放回窗口像素
//! （`Renderer::draw_uv` 本来就收显式宽高），于是**画面与鼠标永远一致**，
//! 而且窗口恰好 640×480 时视口就是整窗、缩放系数 1.0，
//! 绘制调用与改造前逐参数相同 —— 默认尺寸下零视觉变化。
//!
//! # 为什么黑边外的点返回 `None` 而不是 clamp
//!
//! 黑边是「画面之外」而不是「画面边缘的延伸」。clamp 会把黑边上的每一像素
//! 都变成一条贴着画面边缘的假点击（ADV 里就是「点黑边 = 点正文框最右列」），
//! 而且无法与真实点击区分。返回 `None` 让上层**明确知道「这次点击不算」**，
//! 这是可以表达的信息量更大的选择；需要 clamp 语义的调用方可以自己
//! `unwrap_or((0.0, 0.0))` 或在边界上做自己的处理。

use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// 物理像素里一行滚轮折算多少像素（`PixelDelta` 分支用）。
///
/// 触控板走 `PixelDelta`（像素增量），鼠标滚轮走 `LineDelta`（行增量）。
/// 这个常量只影响触控板的手感：40 px/行 是 Windows 上常见的「一行」高度，
/// 取它能让触控板与滚轮在 backlog 翻页时步长接近。**不影响** LineDelta 的鼠标。
const PIXELS_PER_WHEEL_LINE: f32 = 40.0;

// ---------------------------------------------------------------------------
// 语义事件
// ---------------------------------------------------------------------------

/// 游戏语义的输入事件（与具体窗口库解耦）。
///
/// `Copy`：事件都是几个 f32 / i32，按值传递最省事，也让调用方可以在
/// `match` 之后继续用同一个值（例如先记日志再分发）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    /// 确认：**回车**（不是空格）。
    ///
    /// **左键不在这里**，左键走 [`InputEvent::Click`]（带位置），理由见那里。
    ///
    /// # 为什么不含空格
    ///
    /// [A] 原版空格是「切换 UI 显隐」，不是推进对白。
    /// 见 [`InputEvent::ToggleUi`] 的注释与 `docs/31-输入映射.md` §3.1。
    Confirm,
    /// 取消：右键 / Esc 短按。
    ///
    /// 注意 Esc 是否还兼作「退出」由 [`App::exit_on_escape`](crate::App::exit_on_escape)
    /// 决定：默认 `true` 保持旧行为（Esc 直接退出），关掉后 Esc 才只发本事件。
    Cancel,
    /// 方向：上
    Up,
    /// 方向：下
    Down,
    /// 方向：左
    Left,
    /// 方向：右
    Right,
    /// 切换 UI 显隐 —— 原版的**空格**。
    ///
    /// # 原版证据
    ///
    /// `0x423A47` 是跳转表 `cases 5,6,8` 里的第一项：
    ///
    /// ```asm
    /// 0x423A45  mov  eax, edi      ; edi = 按键码
    /// 0x423A47  sub  eax, 20h      ; 0x20 = Space
    /// 0x423A4A  jz   loc_423A01
    /// ```
    ///
    /// 而 `loc_423A01` 处：
    ///
    /// ```asm
    /// 0x423A01  mov  cl, [esi+0F148h]   ; cl = ui_enabled
    /// 0x423A07  test cl, cl
    /// 0x423A09  setz dl                 ; dl = !ui_enabled
    /// 0x423A0F  call sub_42B010         ; 设置显隐
    /// ```
    ///
    /// 即「把 `ui_enabled` 取反再设置」—— 标准的显示/隐藏切换。
    ToggleUi,
    /// 切换自动播放 —— 原版的 **A** 键。
    ///
    /// # 原版证据
    ///
    /// `0x423BD9` 落在跳转表 `default case` 上：
    ///
    /// ```asm
    /// 0x423BD9  cmp  edi, 41h ; 'A'
    /// 0x423BDC  jnz  short loc_423C02
    /// 0x423BDE  mov  eax, [esi+4]
    /// 0x423BE9  mov  edi, [ecx+2E8h]    ; 自动模式相关字段
    /// ```
    ///
    /// # 为什么单独建模
    ///
    /// 这是**唯一**一个「字母键有游戏语义」的例子，而且与方向键冲突：
    /// 把 `A` 当「左」会让玩家按 A 想左移却开成自动播放。
    ToggleAuto,
    /// backlog（历史记录）**上翻一条**，也兼作「打开 backlog」。
    ///
    /// # 原版证据
    ///
    /// 同一张跳转表的第二项（`0x423A4D`，`0x21` = PageUp）：
    /// 去 `0x423AFF` 打开 backlog；已在 backlog 内（state 16）则
    /// 去 `sub_425970` 翻上一条。
    ///
    /// 原版**用同一个键**做「打开」和「上翻」，靠当前 state 区分，
    /// 所以这里也只建模成一个事件，由上层按状态解释。
    BacklogPrev,
    /// backlog **下翻一条**（`0x423B6C`，`0x22` = PageDown → `sub_425A70`）。
    BacklogNext,
    /// 快进（加速文本与动画）的**按住状态**。
    ///
    /// # 为什么不像别的事件那样只发「按下」
    ///
    /// 原版拿 Ctrl 当**持续态**：15 处调用点全部形如
    /// `if (ctrl_held) speed = 10;`，抬起就必须变回来。
    /// 这是本枚举里**唯一**需要抬起事件的情形，见 [`key_to_input`]。
    SkipHeld(bool),
    /// 鼠标位置（**游戏坐标 640×480**，已从窗口像素换算）。
    PointerMove {
        /// 游戏 X，`0..640`
        x: f32,
        /// 游戏 Y，`0..480`
        y: f32,
    },
    /// 鼠标左键按下（**游戏坐标 640×480**）。
    ///
    /// # 为什么不额外再发一个 [`InputEvent::Confirm`]
    ///
    /// 左键在语义上确实等于「确认」，但一次点击发两个事件会逼上层去重，
    /// 漏了就是「点一下推进两句台词」。所以一个物理动作 = 一个事件：
    /// 需要「确认」语义的地方**同时匹配 `Confirm` 与 `Click`** 即可
    /// （ADV 推进就是这样用的）。
    Click {
        /// 游戏 X，`0..640`
        x: f32,
        /// 游戏 Y，`0..480`
        y: f32,
    },
    /// 滚轮。
    ///
    /// 正值 = 向上滚（winit 的 `LineDelta` 正 y 表示内容向下移，即视点向上翻），
    /// 负值 = 向下滚。
    ///
    /// # 原版**有**滚轮（我早期文档写反了）
    ///
    /// 早先这里写着「exe 里没有 `WM_MOUSEWHEEL` 的任何比较、`CGMan` 也没有
    /// `OnMouseWheel` 导出，所以原版没有滚轮」。**这个结论是错的**，两层都错：
    ///
    /// * `IksApp.dll` 导出了 `OnMouseWheel`，占据窗口 vtable 的 `+0x4C` 槽；
    /// * exe 的子类 vtable 在 `0x4D36C0`，它的 `+0x4C` 槽是**实函数 `0x4048A0`**，
    ///   不是空桩。反汇编（MCP 实测）：
    ///
    /// ```text
    /// 0x4048A0  test byte ptr [ecx+344h], 1   ; 一个开关位，关着就直接返回
    /// 0x4048A7  jz   locret_4048D2
    /// 0x4048A9  mov  eax, [ecx+314h]          ; 当前子对象，空则返回
    /// 0x4048AF  test eax, eax
    /// 0x4048B1  jz   locret_4048D2
    /// 0x4048B3  mov  eax, [ecx+310h]          ; 容器
    /// 0x4048B9  mov  ecx, [eax]
    /// 0x4048C4  mov  ecx, [ecx+18h]
    /// 0x4048CF  call dword ptr [edx+48h]      ; 三级转发到内层 vtable +0x48
    /// ```
    ///
    /// 也就是说：**开关打开 + 有当前对象** 时，滚轮会被转发给场景对象的
    /// `+0x48` 槽。原版到底有没有用它翻 backlog，取决于那个开关位与
    /// 内层 `+0x48` 的实现 —— 这一层还没查。
    ///
    /// 所以这个事件**可能**是原版行为，只是我还没确认到消费端。
    /// 在查清之前：保留事件，但**不**把它当作 `PageUp`/`PageDown` 的等价物。
    /// 参考 `docs/39-Iks基础层核对.md` §7.3 / §8.1。
    Wheel {
        /// 行数增量（`PixelDelta` 已折算成行，见 [`wheel_to_lines`]）
        delta: i32,
    },
    /// 真的要退出：窗口关闭按钮，或 `exit_on_escape = true` 时的 Esc。
    Quit,
}

// ---------------------------------------------------------------------------
// 视口与坐标换算
// ---------------------------------------------------------------------------

/// 「640×480 游戏画面」在窗口内区里占据的矩形（窗口物理像素）。
///
/// 等比缩放 + 居中，多出来的部分就是黑边。见模块文档「坐标换算的事实依据」。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// 左上角 X（窗口物理像素）
    pub x: f32,
    /// 左上角 Y（窗口物理像素）
    pub y: f32,
    /// 宽（窗口物理像素）
    pub w: f32,
    /// 高（窗口物理像素）
    pub h: f32,
}

impl Viewport {
    /// **改造前的事实行为**：游戏坐标 1:1 等于窗口物理像素、原点左上、不缩放。
    ///
    /// 与 [`Viewport::fit`] 的区别只在窗口不是 640×480 时：这里不缩放，
    /// 画面永远只占窗口左上角 640×480 那一块（窗口拉大后右边和下边空着）。
    ///
    /// 保留它有两个用途：① `App::scale_to_window(false)` 能把缩放关掉、
    /// 退回改造前的老行为；② 测试里需要一个「不缩放」的显式参照。
    pub fn pixel_exact() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: SCREEN_WIDTH as f32,
            h: SCREEN_HEIGHT as f32,
        }
    }

    /// 把 640×480 按**整数倍**装进窗口内区并居中（多出来的部分是黑边）。
    ///
    /// # 为什么必须是整数倍（这不是审美问题）
    ///
    /// 贴图采样用的是 [`FilterMode::Nearest`]（像素画必须这样，见
    /// `renderer.rs` 的「sprite sampler」），在**非整数倍**下每个游戏像素
    /// 映射到的屏幕像素数不等：1.25 倍时每 5 个游戏像素里有 4 个被复制成
    /// 2 个、1 个保持 1 个，于是画面上出现**不规则的粗一行细一行**，
    /// 看起来就是一层颗粒/锯齿。原版是 640×480 全屏、1:1 逐像素，
    /// 所以根本没有这个问题 —— 要还原它的观感就必须整数倍。
    ///
    /// 本机实测过一次真实案例：DPI=120（125% 缩放），`LogicalSize(640,480)`
    /// 被 winit 换算成物理 800×600，即 1.25 倍 ⇒ 整个画面全是锯齿。
    /// 所以窗口尺寸也应该按**物理像素**给（见 `window.rs` 的 `init`）。
    ///
    /// 倍数取 `min(win_w / 640, win_h / 480)` 的**向下取整**，且至少 1
    /// （窗口比 640×480 还小时只能退化成缩小，此时用小数倍，
    /// 因为「显示不全」比「有锯齿」更糟）。
    ///
    /// # 参数
    ///
    /// `window_w` / `window_h` 必须是**物理**像素，不能是逻辑像素。
    pub fn fit(window_w: u32, window_h: u32) -> Self {
        let (win_w, win_h) = (window_w.max(1) as f32, window_h.max(1) as f32);
        let game_w = SCREEN_WIDTH as f32;
        let game_h = SCREEN_HEIGHT as f32;
        let raw = (win_w / game_w).min(win_h / game_h);
        // 整数倍：向下取整到 >=1 的整数；窗口装不下 1 倍时才允许小数
        // （「显示不全」比「有锯齿」更糟）。
        let (scale, integral) = if raw >= 1.0 {
            (raw.floor(), true)
        } else {
            (raw, false)
        };
        let (w, h) = (game_w * scale, game_h * scale);
        let (cx, cy) = ((win_w - w) * 0.5, (win_h - h) * 0.5);
        // 居中偏移只在**整数倍**时向下取整：此时它是为了让吸附后的四边
        // 落在整数像素上（否则 `Nearest` 在边缘会有一个像素的软边）。
        // 小数倍是「窗口比 640×480 还小」的兜底路径，那里没有像素对齐可言，
        // 取整反而会把视口边界挪进窗口内，让原本在外面的点变成「在里面」。
        Self {
            x: if integral { cx.floor() } else { cx },
            y: if integral { cy.floor() } else { cy },
            w,
            h,
        }
    }

    /// 窗口像素 → 游戏像素的缩放系数 `(sx, sy)`。
    ///
    /// 等比缩放时两者相等。分开返回是因为 [`Viewport::pixel_exact`] 的视口
    /// 在超大窗口里只是一个固定的 640×480，两者仍是 1.0；
    /// 而将来的「拉伸填满」用法会让它们不等。
    pub fn scale(&self) -> (f32, f32) {
        (self.w / SCREEN_WIDTH as f32, self.h / SCREEN_HEIGHT as f32)
    }

    /// 该点是否落在视口内（黑边上返回 `false`）。
    ///
    /// 用**半开区间** `[x, x+w)`：右/下边界那一列像素已经属于黑边，
    /// 这样换算出来的游戏坐标严格落在 `0..640` / `0..480`，
    /// 正好是 `Vec` 下标与 640×480 缓冲区能接受的范围。
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    /// 窗口像素 → 游戏坐标。落在黑边上返回 `None`（理由见模块文档）。
    pub fn to_game(&self, px: f32, py: f32) -> Option<(f32, f32)> {
        if !self.contains(px, py) {
            return None;
        }
        let (sx, sy) = self.scale();
        // scale 恒为正（w/h 来自 max(1) 与正系数），不必防 0 除
        Some(((px - self.x) / sx, (py - self.y) / sy))
    }

    /// 游戏坐标 → 窗口像素（画图时用，与 [`Viewport::to_game`] 互逆）。
    ///
    /// **不**做越界检查：超出画面的 sprite（例如 `UiLayout` 里已经报告的
    /// 「超出 640×480」窗口）本来就该被画出去然后被裁剪掉，
    /// 而不是在这里被悄悄丢掉位置。
    pub fn to_window(&self, gx: f32, gy: f32) -> (f32, f32) {
        let (sx, sy) = self.scale();
        (self.x + gx * sx, self.y + gy * sy)
    }
}

/// 窗口像素 → 游戏坐标（640×480）；落在黑边上返回 `None`。
///
/// 这是给测试与单点换算用的**便捷函数**：内部按 [`Viewport::fit`] 从窗口
/// 内区尺寸推出视口。需要复用同一个视口（每帧都要用）时，
/// 先建 [`Viewport`] 再调 [`Viewport::to_game`]，省掉重复计算。
///
/// * 640×480 → 恒等
/// * 1280×960 → 坐标减半
/// * 800×480 → 左右各 80 px 黑边（等比，取更紧的高），黑边上的点 `None`
pub fn to_game_coords(px: f32, py: f32, viewport_w: u32, viewport_h: u32) -> Option<(f32, f32)> {
    Viewport::fit(viewport_w, viewport_h).to_game(px, py)
}

// ---------------------------------------------------------------------------
// winit 事件 → 语义事件（适配层；上层不进这个文件也能用 InputEvent）
// ---------------------------------------------------------------------------

/// 键盘事件 → 语义事件。返回 `None` 表示这个键不参与游戏输入。
///
/// # 键盘重复（`repeat`）的策略
///
/// winit 长按一个键会持续送来 `repeat: true` 的 `KeyboardInput`。
/// 两种键要区别对待：
///
/// | 类别 | 重复时 | 理由 |
/// |---|---|---|
/// | 方向键 / WASD | **照常发** | 长按方向键要一直挪光标，只触发一次等于坏了 |
/// | 确认 / 取消 | **丢弃** | 按住空格/回车是「手滑压住」，连发会让 ADV 连跳好几页 |
///
/// 所以 `repeat` 只影响非方向键，`Released` 一律丢弃（本引擎不需要按键抬起）。
///
/// `Escape` 这里**只**产出 [`InputEvent::Cancel`]；要不要拿它退出由
/// `window.rs` 按 `App::exit_on_escape` 决定（默认退出，保持旧行为）。
pub fn key_to_input(
    physical: PhysicalKey,
    state: ElementState,
    repeat: bool,
) -> Option<InputEvent> {
    let PhysicalKey::Code(code) = physical else {
        // 键盘布局认不出的键（`Unidentified`）：没有语义，忽略
        return None;
    };

    // Ctrl 是**唯一**需要抬起事件的键：原版拿它当"按住快进"的持续态，
    // 15 处调用点全部形如 `if (ctrl_held) speed = 10`。
    // 其余键一律只在按下时触发（原版也只处理 keydown 分支）。
    if matches!(code, KeyCode::ControlLeft | KeyCode::ControlRight) {
        return Some(InputEvent::SkipHeld(state == ElementState::Pressed));
    }

    // 抬起不算输入：本作的 UI 全是「按下即触发」，没有按住的状态机
    if state != ElementState::Pressed {
        return None;
    }

    let is_repeatable = |ev: InputEvent| {
        // 方向键允许重复；其余键重复时丢弃
        if repeat {
            None
        } else {
            Some(ev)
        }
    };

    match code {
        // ---- 方向：允许自动重复。**只认方向键** ----
        //
        // [A] 原版**不认** W/A/S/D 作为方向：全 exe 没有
        // `cmp ..., 0x57/0x53/0x44` 形式的消息处理器比较，扫描命中 0。
        // 而且 `A`(0x41) 在原版是**切换自动模式**（`0x423BD9`），
        // 把它当「左」会让玩家按 A 想左移却开成自动播放。
        // 证据：`docs/31-输入映射.md` §3.3 / §7.1。
        KeyCode::ArrowUp => Some(InputEvent::Up),
        KeyCode::ArrowDown => Some(InputEvent::Down),
        KeyCode::ArrowLeft => Some(InputEvent::Left),
        KeyCode::ArrowRight => Some(InputEvent::Right),

        // ---- 确认：回车。**空格不是确认** ----
        //
        // [A] 空格在原版是「切换 UI 显隐」：`0x423A47` 是
        // `sub eax, 20h; jz loc_423A01`，而 `0x423A01` 处是
        // `mov cl,[esi+0F148h]; test cl,cl; setz dl; call sub_42B010`
        // —— 把 `ui_enabled` 取反后设置显隐。证据同上。
        KeyCode::Enter | KeyCode::NumpadEnter => is_repeatable(InputEvent::Confirm),

        // ---- 空格：切换 UI 显隐 ----
        KeyCode::Space => is_repeatable(InputEvent::ToggleUi),

        // ---- A：切换自动模式 ----
        // [A] `0x423BD9` 是 `cmp edi, 41h ; 'A'` 后走自动模式处理。
        KeyCode::KeyA => is_repeatable(InputEvent::ToggleAuto),

        // ---- backlog 翻页 ----
        // [A] PageUp 开 backlog 且内翻上一条（`0x423A4D`→`0x423AFF`）
        KeyCode::PageUp => is_repeatable(InputEvent::BacklogPrev),
        // [A] PageDown 翻下一条（`0x423B6C`→`sub_425A70`）
        KeyCode::PageDown => is_repeatable(InputEvent::BacklogNext),

        KeyCode::Escape => is_repeatable(InputEvent::Cancel),

        // 退格：**原版没有任何证据**（`sub_4239D0` 的分支里没有 0x08）。
        // 这里不认它 —— 少一个键不会出错，多认一个键就会与原版行为不一致。
        _ => None,
    }
}

/// 鼠标键 → 语义事件。`cursor` 是窗口物理像素坐标，`vp` 是当前视口。
///
/// * 左键 → [`InputEvent::Click`]；**落在黑边上不产生事件**（`None`）
/// * 右键 → [`InputEvent::Cancel`]（不需要位置，黑边上也照发）
/// * 其余键（中键/侧键）→ `None`
///
/// 抬起一律返回 `None`：与键盘同理，本作只在按下时触发。
pub fn button_to_input(
    button: MouseButton,
    state: ElementState,
    cursor: Option<(f32, f32)>,
    vp: Viewport,
) -> Option<InputEvent> {
    if state != ElementState::Pressed {
        return None;
    }
    match button {
        MouseButton::Left => {
            // 还没有过 CursorMoved（窗口刚建好就点）时拿不到位置：不发点击，
            // 免得给出一对假坐标 (0,0)
            let (px, py) = cursor?;
            let (x, y) = vp.to_game(px, py)?;
            Some(InputEvent::Click { x, y })
        }
        MouseButton::Right => Some(InputEvent::Cancel),
        _ => None,
    }
}

/// 滚轮增量 → 行数。`PixelDelta`（触控板）按 [`PIXELS_PER_WHEEL_LINE`] 折算。
///
/// 折算后仍然不足一行时**至少给 ±1**：触控板的细碎滚动如果被舍成 0，
/// 用户会觉得「滚了半天没反应」。方向由符号保留，本函数只保证
/// 「非零输入 → 非零输出」。
pub fn wheel_to_lines(delta: MouseScrollDelta) -> i32 {
    match delta {
        MouseScrollDelta::LineDelta(_, dy) => dy.round() as i32,
        MouseScrollDelta::PixelDelta(pos) => {
            let dy = pos.y as f32;
            if dy == 0.0 {
                return 0;
            }
            let lines = (dy / PIXELS_PER_WHEEL_LINE).trunc() as i32;
            if lines == 0 {
                // 不足一行：按方向给 1 行，别把细小滚动吃掉
                dy.signum() as i32
            } else {
                lines
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 浮点比较：坐标换算是除发运算，不能直接 `==`。
    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    // ---- 1) 640×480：恒等映射 ----

    /// 视口与窗口完全重合时，游戏坐标 == 窗口像素，一个数值都不许变。
    ///
    /// 这是「默认窗口尺寸下零视觉/零行为变化」的保证。
    #[test]
    fn viewport_640x480_is_identity() {
        let vp = Viewport::fit(640, 480);
        assert_eq!(
            vp,
            Viewport {
                x: 0.0,
                y: 0.0,
                w: 640.0,
                h: 480.0
            }
        );

        // 四角与中心
        for (px, py) in [(0.0, 0.0), (320.0, 240.0), (639.0, 479.0), (12.0, 5.0)] {
            let (gx, gy) = to_game_coords(px, py, 640, 480).expect("视口内的点必须能换算");
            assert!(
                close(gx, px) && close(gy, py),
                "({px},{py}) 应当恒等，实际 ({gx},{gy})"
            );
        }
        // 非整数像素也要恒等（DPI 下会出现 0.5 这类坐标）
        let (gx, gy) = to_game_coords(100.5, 200.25, 640, 480).unwrap();
        assert!(close(gx, 100.5) && close(gy, 200.25));
    }

    // ---- 2) 1280×960：坐标减半 ----

    /// 整 2 倍窗口：游戏坐标 = 窗口像素 / 2，范围仍是 0..640。
    #[test]
    fn viewport_1280x960_halves_coords() {
        assert_eq!(
            Viewport::fit(1280, 960),
            Viewport {
                x: 0.0,
                y: 0.0,
                w: 1280.0,
                h: 960.0
            }
        );
        let (gx, gy) = to_game_coords(640.0, 480.0, 1280, 960).unwrap();
        assert!(
            close(gx, 320.0) && close(gy, 240.0),
            "中点应减半，实际 ({gx},{gy})"
        );

        let (gx, gy) = to_game_coords(0.0, 0.0, 1280, 960).unwrap();
        assert!(close(gx, 0.0) && close(gy, 0.0));

        // 右下角最后一个像素 → 639.5 / 479.5（仍在 640×480 之内）
        let (gx, gy) = to_game_coords(1279.0, 959.0, 1280, 960).unwrap();
        assert!(close(gx, 639.5) && close(gy, 479.5), "实际 ({gx},{gy})");
    }

    // ---- 2b) 整数倍缩放：倍率必须是整数，否则 Nearest 采样会出颗粒 ----

    /// 800×600（本机 DPI=120 时 `LogicalSize(640,480)` 的实际物理尺寸）
    /// **不能**按 1.25 倍铺满，必须吸附到 1 倍 + 黑边。
    ///
    /// 这是真实踩过的坑：1.25 倍下每 5 个游戏像素里有 4 个被复制成 2 个、
    /// 剩下 1 个保持 1 个，画面上就是不规则的粗一行细一行（颗粒/锯齿）。
    #[test]
    fn integer_scale_rejects_125_percent() {
        let vp = Viewport::fit(800, 600);
        assert!(
            close(vp.scale().0, 1.0),
            "800×600 必须吸附到 1 倍，实际 {} 倍",
            vp.scale().0
        );
        assert_eq!((vp.w, vp.h), (640.0, 480.0));
        // 居中：左右各留 80，上下各留 60
        assert!(
            close(vp.x, 80.0) && close(vp.y, 60.0),
            "实际 ({},{})",
            vp.x,
            vp.y
        );
    }

    /// 任意窗口尺寸下倍率都必须是整数（或退化成 <1 的小数）。
    #[test]
    fn fitted_scale_is_always_integral() {
        for (w, h) in [
            (640, 480),
            (800, 600),
            (1000, 750),
            (1280, 960),
            (1366, 768),
            (1920, 1080),
            (2560, 1440),
            (800, 480),
            (1000, 1000),
            (639, 479),
        ] {
            let vp = Viewport::fit(w, h);
            let s = vp.scale().0;
            if s >= 1.0 {
                assert!(
                    close(s, s.round()),
                    "{w}×{h}: 倍率 {s} 不是整数，Nearest 采样会出颗粒"
                );
                // 且不能超出窗口
                assert!(
                    vp.w <= w as f32 + 0.5 && vp.h <= h as f32 + 0.5,
                    "{w}×{h}: 视口 {}×{} 超出窗口",
                    vp.w,
                    vp.h
                );
            }
        }
    }

    /// 1920×1080 取 2 倍（1080/480 = 2.25 → 2），不是 2.25 倍。
    #[test]
    fn full_hd_uses_two_times() {
        let vp = Viewport::fit(1920, 1080);
        assert!(close(vp.scale().0, 2.0), "实际 {} 倍", vp.scale().0);
        assert_eq!((vp.w, vp.h), (1280.0, 960.0));
    }

    // ---- 3) 非 4:3：黑边 ----
    /// 800×480：等比缩放取更紧的高（系数 1.0），左右各留 80 px 黑边。
    ///
    /// 这是「不能拉伸变形」的直接后果：宽多出来的 160 px 全变成黑边。
    #[test]
    fn viewport_800x480_letterboxes_sides() {
        let vp = Viewport::fit(800, 480);
        assert!(
            close(vp.x, 80.0) && close(vp.y, 0.0),
            "水平居中，实际 {vp:?}"
        );
        assert!(close(vp.w, 640.0) && close(vp.h, 480.0), "实际 {vp:?}");

        // 黑边上：None
        assert_eq!(
            to_game_coords(0.0, 240.0, 800, 480),
            None,
            "左黑边必须 None"
        );
        assert_eq!(
            to_game_coords(79.9, 240.0, 800, 480),
            None,
            "贴着黑边右沿仍 None"
        );
        assert_eq!(
            to_game_coords(799.0, 240.0, 800, 480),
            None,
            "右黑边必须 None"
        );

        // 视口内：减去偏移
        let (gx, gy) = to_game_coords(80.0, 0.0, 800, 480).unwrap();
        assert!(close(gx, 0.0) && close(gy, 0.0), "视口左上角是游戏原点");
        let (gx, gy) = to_game_coords(400.0, 240.0, 800, 480).unwrap();
        assert!(close(gx, 320.0) && close(gy, 240.0), "实际 ({gx},{gy})");
        // 视口右边界前一像素 → 639.x，绝不出现 640
        let (gx, _) = to_game_coords(719.9, 240.0, 800, 480).unwrap();
        assert!(gx < 640.0 && gx > 639.0, "实际 gx={gx}");
    }

    /// 高窗口 480×480：等比后上下留黑边（换一个方向再钉一遍）。
    #[test]
    fn viewport_480x480_letterboxes_top_and_bottom() {
        let vp = Viewport::fit(480, 480);
        // 系数 = min(480/640, 480/480) = 0.75 → 游戏区 480×360，上下各 60
        assert!(close(vp.x, 0.0) && close(vp.y, 60.0), "实际 {vp:?}");
        assert!(close(vp.w, 480.0) && close(vp.h, 360.0), "实际 {vp:?}");

        assert_eq!(
            to_game_coords(240.0, 30.0, 480, 480),
            None,
            "上黑边必须 None"
        );
        assert_eq!(
            to_game_coords(240.0, 450.0, 480, 480),
            None,
            "下黑边必须 None"
        );
        let (gx, gy) = to_game_coords(240.0, 240.0, 480, 480).unwrap();
        assert!(close(gx, 320.0) && close(gy, 240.0), "中心仍应是游戏中心");
    }

    /// 非整数倍缩放（1000×1000）也要落在合法范围里。
    #[test]
    fn viewport_1000x1000_keeps_coords_in_range() {
        let vp = Viewport::fit(1000, 1000);
        let (gx, gy) = vp.to_game(500.0, 500.0).unwrap();
        assert!(close(gx, 320.0) && close(gy, 240.0), "实际 ({gx},{gy})");
        // 视口内每个采样点的游戏坐标都必须落在 0..640 / 0..480
        for px in (0..1000).step_by(37) {
            for py in (0..1000).step_by(37) {
                if let Some((x, y)) = vp.to_game(px as f32, py as f32) {
                    assert!(
                        (0.0..640.0).contains(&x) && (0.0..480.0).contains(&y),
                        "({px},{py}) → ({x},{y}) 越界"
                    );
                }
            }
        }
    }

    // ---- 4) 互逆与退化 ----

    /// `to_game` 与 `to_window` 必须互逆，否则「点击与画面」会错位。
    #[test]
    fn game_and_window_mapping_round_trip() {
        for (w, h) in [(640, 480), (1280, 960), (800, 480), (480, 480), (1000, 700)] {
            let vp = Viewport::fit(w, h);
            for (gx, gy) in [(0.0, 0.0), (123.5, 45.25), (639.0, 479.0), (320.0, 240.0)] {
                let (px, py) = vp.to_window(gx, gy);
                let (bx, by) = vp
                    .to_game(px, py)
                    .unwrap_or_else(|| panic!("{w}x{h}: 回算 ({gx},{gy}) 落到了视口外"));
                assert!(
                    close(bx, gx) && close(by, gy),
                    "{w}x{h}: ({gx},{gy}) → ({px},{py}) → ({bx},{by})"
                );
            }
        }
    }

    /// 窗口最小化（0 尺寸）不能出 NaN，也不能 panic。
    #[test]
    fn degenerate_window_does_not_produce_nan() {
        let vp = Viewport::fit(0, 0);
        assert!(vp.w.is_finite() && vp.h.is_finite() && vp.w > 0.0 && vp.h > 0.0);
        // 全部落在外面 → None，不会给出 NaN 坐标
        assert_eq!(vp.to_game(0.0, 0.0), None);
    }

    // ---- 5) 键盘：语义映射（全部有原版证据，见 docs/31）----

    /// 方向键长按必须持续触发（`repeat` 不能把它吃掉）。
    #[test]
    fn arrow_keys_repeat_but_confirm_does_not() {
        let pressed = ElementState::Pressed;
        // 首次按下
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::ArrowDown), pressed, false),
            Some(InputEvent::Down)
        );
        // 长按重复：仍要发（长按方向键一直挪）
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::ArrowDown), pressed, true),
            Some(InputEvent::Down),
            "方向键重复必须照发，否则长按只动一次"
        );
        // 回车重复：丢弃（防止按住回车连翻好几页）
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::Enter), pressed, false),
            Some(InputEvent::Confirm)
        );
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::Enter), pressed, true),
            None,
            "确认键重复必须丢弃"
        );
    }

    /// [A] 空格是「切换 UI 显隐」，**不是**确认。
    ///
    /// 原版 `0x423A47` 的 `sub eax, 20h; jz loc_423A01` 之后是
    /// 把 `ui_enabled` 取反再设置显隐。见 `docs/31` §3.1。
    #[test]
    fn space_toggles_ui_not_confirm() {
        let pressed = ElementState::Pressed;
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::Space), pressed, false),
            Some(InputEvent::ToggleUi),
            "空格必须是 ToggleUi；当成 Confirm 会让玩家按空格隐藏 UI 却推进了台词"
        );
        assert_ne!(
            key_to_input(PhysicalKey::Code(KeyCode::Space), pressed, false),
            Some(InputEvent::Confirm),
            "空格绝不能是 Confirm"
        );
    }

    /// [A] `A` 是「切换自动模式」，**不是**左移。
    ///
    /// 原版 `0x423BD9` 是 `cmp edi, 41h ; 'A'` 后走自动模式。
    /// 见 `docs/31` §3.3 / §7.1。
    #[test]
    fn key_a_toggles_auto_not_left() {
        let pressed = ElementState::Pressed;
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::KeyA), pressed, false),
            Some(InputEvent::ToggleAuto),
            "A 必须是 ToggleAuto"
        );
        assert_ne!(
            key_to_input(PhysicalKey::Code(KeyCode::KeyA), pressed, false),
            Some(InputEvent::Left),
            "A 绝不能是 Left —— 原版把 A 当左会让玩家误开自动播放"
        );
    }

    /// [A] 原版**不认** W/S/D 作为方向（全 exe 扫描命中 0）。
    #[test]
    fn wasd_is_not_a_direction() {
        let pressed = ElementState::Pressed;
        for k in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyD] {
            assert_eq!(
                key_to_input(PhysicalKey::Code(k), pressed, false),
                None,
                "{k:?} 在原版没有方向语义，必须返回 None"
            );
        }
    }

    /// backlog 翻页键。
    #[test]
    fn page_keys_map_to_backlog() {
        let pressed = ElementState::Pressed;
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::PageUp), pressed, false),
            Some(InputEvent::BacklogPrev)
        );
        assert_eq!(
            key_to_input(PhysicalKey::Code(KeyCode::PageDown), pressed, false),
            Some(InputEvent::BacklogNext)
        );
    }

    /// Ctrl 是唯一需要抬起事件的键（原版拿它当持续态）。
    #[test]
    fn ctrl_reports_held_state_on_both_edges() {
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::ControlLeft),
                ElementState::Pressed,
                false
            ),
            Some(InputEvent::SkipHeld(true))
        );
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::ControlLeft),
                ElementState::Released,
                false
            ),
            Some(InputEvent::SkipHeld(false)),
            "Ctrl 抬起必须发事件，否则快进停不下来"
        );
        // 其它键抬起仍然是 None（不能因为 Ctrl 的特殊处理被带偏）
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::Space),
                ElementState::Released,
                false
            ),
            None
        );
    }

    /// 退格：原版没有任何证据，所以不认。
    #[test]
    fn backspace_is_not_mapped() {
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::Backspace),
                ElementState::Pressed,
                false
            ),
            None,
            "退格在原版 sub_4239D0 的分支里不存在（0x08 的 102 处命中全是结构体大小）"
        );
    }

    /// 抬起不产生事件；无关键与认不出的键返回 None。
    #[test]
    fn key_release_and_unknown_keys_are_ignored() {
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::Space),
                ElementState::Released,
                false
            ),
            None
        );
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::Escape),
                ElementState::Released,
                false
            ),
            None
        );
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::KeyZ),
                ElementState::Pressed,
                false
            ),
            None,
            "未映射的键不该产生事件"
        );
        assert_eq!(
            key_to_input(
                PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified),
                ElementState::Pressed,
                false
            ),
            None,
            "认不出的物理键不该产生事件"
        );
    }

    /// Esc 只产出 Cancel；「是否退出」由 App 的策略决定（默认退出）。
    #[test]
    fn escape_maps_to_cancel_not_quit() {
        assert_eq!(
            key_to_input(
                PhysicalKey::Code(KeyCode::Escape),
                ElementState::Pressed,
                false
            ),
            Some(InputEvent::Cancel)
        );
    }

    // ---- 6) 鼠标 ----

    /// 左键只在视口内产生 Click，且坐标是游戏坐标；黑边上不产生。
    #[test]
    fn click_uses_game_coords_and_ignores_letterbox() {
        let vp = Viewport::fit(1280, 960);
        let ev = button_to_input(
            MouseButton::Left,
            ElementState::Pressed,
            Some((640.0, 480.0)),
            vp,
        );
        assert_eq!(ev, Some(InputEvent::Click { x: 320.0, y: 240.0 }));

        // 800×480 的左黑边：不产生点击（clamp 会造出假点击）
        let vp = Viewport::fit(800, 480);
        assert_eq!(
            button_to_input(
                MouseButton::Left,
                ElementState::Pressed,
                Some((10.0, 240.0)),
                vp
            ),
            None,
            "黑边上的左键必须被忽略"
        );
        // 还没收到 CursorMoved 时点击：没有位置，不发假坐标
        assert_eq!(
            button_to_input(MouseButton::Left, ElementState::Pressed, None, vp),
            None
        );
        // 抬起不发
        assert_eq!(
            button_to_input(
                MouseButton::Left,
                ElementState::Released,
                Some((400.0, 240.0)),
                vp
            ),
            None
        );
        // 右键 = Cancel，不需要位置
        assert_eq!(
            button_to_input(MouseButton::Right, ElementState::Pressed, None, vp),
            Some(InputEvent::Cancel)
        );
        // 中键不关心
        assert_eq!(
            button_to_input(
                MouseButton::Middle,
                ElementState::Pressed,
                Some((400.0, 240.0)),
                vp
            ),
            None
        );
    }

    /// 滚轮：行增量保留符号与大小，像素增量折算成行且非零输入不丢。
    #[test]
    fn wheel_converts_lines_and_pixels() {
        assert_eq!(wheel_to_lines(MouseScrollDelta::LineDelta(0.0, 1.0)), 1);
        assert_eq!(wheel_to_lines(MouseScrollDelta::LineDelta(0.0, -3.0)), -3);
        assert_eq!(wheel_to_lines(MouseScrollDelta::LineDelta(0.0, 0.0)), 0);

        let px = |y: f64| MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0.0, y));
        assert_eq!(wheel_to_lines(px(80.0)), 2, "80 px / 40 = 2 行");
        assert_eq!(wheel_to_lines(px(-120.0)), -3);
        // 不足一行也要有方向，不能被舍成 0
        assert_eq!(wheel_to_lines(px(5.0)), 1, "细小上滚不能被吃掉");
        assert_eq!(wheel_to_lines(px(-5.0)), -1);
        assert_eq!(wheel_to_lines(px(0.0)), 0);
    }
}
