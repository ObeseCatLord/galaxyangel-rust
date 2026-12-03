//! winit 0.30 事件循环 + 渲染循环 + 输入分发。
//!
//! # winit 0.30 的顺序约束
//!
//! **窗口只能在 `resumed()` 里建**：`EventLoop::new()` 之前建窗口会 panic
//! （0.30 把窗口创建挪进了 `ActiveEventLoop`）。所以 [`App`] 一开始什么
//! 都没有，`resumed` 里才拿到窗口与 [`Renderer`]。
//!
//! 贴图上传因此也必须发生在 `resumed` 之后：调用方通过
//! [`App::on_ready`] 注册一个回调，渲染器建好后立刻执行一次，
//! 在那里做 `upload` 并返回绘制列表。
//!
//! # 为什么要 `Arc<Window>`
//!
//! `wgpu::Instance::create_surface` 需要窗口活得比 surface 久，
//! 且 `Surface<'static>` 要求所有权。用 `Arc` 一份给 surface，
//! 一份留在 `App` 里推送事件。
//!
//! # 三条回调各管一段
//!
//! ```text
//! resumed ──▶ on_ready(&mut Renderer) -> Vec<SpriteDraw>              只调一次：上传贴图
//! 输入事件 ─▶ on_input(InputEvent, &mut Renderer) -> Vec<SpriteDraw>   每次输入都调
//! 每帧     ─▶ on_frame(dt, &mut Renderer) -> Vec<SpriteDraw>          每次重绘前都调
//! ```
//!
//! [`App::on_ready`] 解决「贴图只能在有 GPU 之后上传」；
//! [`App::on_input`] 解决「绘制列表要随输入变化」；
//! [`App::on_frame`] 解决「绘制列表要**随时间**变化」。
//!
//! 最后一个不是锦上添花：`.rat` 的动画几乎全是 alpha 在跑
//! （38393 对相邻关键帧里 RGB 从未变化，见 `docs/28-rat格式.md` §5.4），
//! 而 alpha 不随时间推进就永远是一张静态图 —— 标题菜单的五个按钮只能
//! 「啪」地同时出现，错峰淡入做不出来。所以只要游戏画面里有动画，
//! 就需要一个「每帧都会被问一次：这一帧画什么」的钩子。
//!
//! 三者返回的列表语义相同：**整体替换**当前的绘制列表
//! （见 [`App::on_input`] 的说明）。同时注册了 [`App::on_frame`] 时，
//! 它**独占**本帧的画面 —— 这条取舍的完整理由写在 [`App::on_frame`] 上。
//!
//! # 逐帧节奏从哪来
//!
//! 不另开线程、不另设定时器：`ControlFlow::Poll` + [`about_to_wait`] 里的
//! `request_redraw()` 已经保证「每一轮事件循环恰好一次 `RedrawRequested`」，
//! 而 `on_frame` 就在 `RedrawRequested` 里、`begin_frame` 成功之后被调用一次。
//! 上限由 present 的 vsync 决定，下限由事件循环的轮询决定。
//!
//! [`about_to_wait`]: ApplicationHandler::about_to_wait
//!
//! # 坐标：游戏坐标 ↔ 窗口像素
//!
//! [`SpriteDraw`] 里的 `x/y/size` 全部是**游戏坐标（640×480）**，
//! 由 [`Viewport`] 每帧换算成窗口物理像素后才交给 [`Renderer`]。
//! 鼠标走完全相同的换算（[`Viewport::to_game`]），所以**画到哪就能点到哪**。
//!
//! 窗口恰好 640×480 时视口缩放系数是 1.0、原点 (0,0)，换算退化成恒等，
//! 绘制参数与改造前逐字节相同 —— 这是「不破坏现有行为」的保证。
//! 窗口被拉大/压扁时才出现等比缩放与黑边（审计 `L27` 记的就是改动前的缺口）。

use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::input::{self, InputEvent, Viewport};
use crate::renderer::{RenderError, Renderer, TextureId};

/// 一帧要画的东西：贴图句柄 + **游戏坐标**位置。
#[derive(Debug, Clone, Copy)]
pub struct SpriteDraw {
    /// 已上传的贴图
    pub texture: TextureId,
    /// 游戏坐标 X（左上角，640×480 体系）
    pub x: f32,
    /// 游戏坐标 Y（左上角，640×480 体系）
    pub y: f32,
    /// 绘制尺寸 `(w, h)`，单位**游戏坐标**。
    ///
    /// `None` = 用贴图自身尺寸（整张原尺寸绘制）。
    /// 裁剪时这里会是裁剪块的大小。
    pub size: Option<(f32, f32)>,
    /// 要画贴图的哪一部分：`(u0, v0, u1, v1)`，归一化 0..1。
    ///
    /// 默认整张 `(0,0,1,1)`。用 [`SpriteDraw::clipped`] 可以只画一部分，
    /// 这让"一张 T32 里有多个部件"的情况可以只显示其中一块
    /// （见 `docs/22-UI分层细化.md`）。
    pub uv: [f32; 4],
    /// 透明度 `0..=255`。`255` = 完全不透明（默认），`0` = 完全不可见。
    ///
    /// # 为什么是 `u8` 而不是 `f32`
    ///
    /// 这个字段的源头是 `.rat` 关键帧的 `diffuse`（`0xAARRGGBB`，A 就是 u8），
    /// 中间不做任何表示转换，换算只发生在 [`Renderer::draw_uv_alpha`] 里。
    /// 用 `f32` 会让「255 是不是等于 1.0」变成一个各调用点自己决定的问题。
    ///
    /// 默认 255 保证了改造前的所有调用点（只写 `new` / `clipped`）行为不变。
    pub alpha: u8,
}

impl SpriteDraw {
    /// 按贴图 + 位置构造（画整张，尺寸取贴图自身，完全不透明）。
    pub fn new(texture: TextureId, x: f32, y: f32) -> Self {
        Self {
            texture,
            x,
            y,
            size: None,
            uv: [0.0, 0.0, 1.0, 1.0],
            alpha: u8::MAX,
        }
    }

    /// 只画贴图的一部分。
    ///
    /// * `dst_size` —— 画在屏幕上的尺寸 `(w, h)`，通常等于 `src` 的宽高（1:1）
    /// * `src` —— 贴图内要采样的矩形 `(x, y, w, h)`，单位贴图像素
    /// * `texture_size` —— 整张贴图的尺寸
    ///
    /// 三者关系：`stride` 决定采样哪块，`dst_size` 决定画多大。
    pub fn clipped(
        texture: TextureId,
        x: f32,
        y: f32,
        dst_size: (u32, u32),
        src: (u32, u32, u32, u32),
        texture_size: (u32, u32),
    ) -> Self {
        let (tw, th) = (texture_size.0.max(1) as f32, texture_size.1.max(1) as f32);
        let (sx, sy, sw, sh) = src;
        let u0 = (sx as f32 / tw).clamp(0.0, 1.0);
        let v0 = (sy as f32 / th).clamp(0.0, 1.0);
        let u1 = ((sx + sw) as f32 / tw).clamp(0.0, 1.0);
        let v1 = ((sy + sh) as f32 / th).clamp(0.0, 1.0);
        Self {
            texture,
            x,
            y,
            size: Some((dst_size.0 as f32, dst_size.1 as f32)),
            uv: [u0, v0, u1, v1],
            alpha: u8::MAX,
        }
    }

    /// 设置透明度（builder 风格，可链式调用）。
    ///
    /// 单独一个方法而不是往 `new` 加参数：现有的 5 处调用点（`ui_layout`、
    /// `plain`、`adv`、`interactive`）一行都不用改，`.rat` 侧则写成
    /// `SpriteDraw::new(t, x, y).with_alpha(k.alpha)`，读起来就是「再多一个属性」。
    pub fn with_alpha(mut self, alpha: u8) -> Self {
        self.alpha = alpha;
        self
    }
}

/// 渲染器就绪后的回调：上传贴图、返回要画什么。
///
/// 参数是刚建好的 [`Renderer`]，返回绘制列表。
pub type SetupFn = Box<dyn FnMut(&mut Renderer) -> Vec<SpriteDraw>>;

/// 输入回调：收到一个语义输入事件，可以改自己的状态，返回**新的**绘制列表。
///
/// # 返回值语义：整体替换
///
/// 返回的列表会**整体替换**当前绘制列表。所以「这次输入不改变画面」时，
/// 请把上一次的列表（或重新算一遍的等价列表）原样返回 ——
/// 返回空 `Vec` 的含义是**清屏**，不是「不变」。
///
/// 为什么不做成 `Option<Vec<_>>`：调用方多数是「改了个可见标志再全量重算」，
/// 每次都得包一层 `Some` 反而啰嗦；而「返回空 = 清屏」是一条容易记住的规则。
///
/// # 为什么参数里有 `&mut Renderer`
///
/// 后续模式要在输入里上传新贴图（例如翻页换背景）。现在演示模式用不到，
/// 但接口先留出来，免得将来再加一个回调类型。
///
/// # 同时注册了 [`App::on_frame`] 时
///
/// 本回调**仍然会被调用**（状态变更照常生效），但它的返回值不再决定画面 ——
/// 画面由 [`App::on_frame`] 每帧重算。所以两者要共享同一份状态
/// （现有模式用的都是 `Rc<RefCell<_>>`），否则「输入改了状态却没人画」。
pub type InputFn = Box<dyn FnMut(InputEvent, &mut Renderer) -> Vec<SpriteDraw>>;

/// 逐帧回调：**每渲染一帧前调用一次**，返回这一帧要画的精灵列表。
///
/// 参数 `dt` 是距上一帧的秒数（`f32`），调用方拿它推进自己的时间轴。
/// 与 [`InputFn`] 的区别只有一条：那个**只在有输入时**触发，
/// 这个**每帧**都触发 —— 动画只能靠后者。
///
/// # `dt` 的两条保证
///
/// * **第一帧不是 0**，而是恒定的一帧时长（1/60 秒，即 `.rat` 的一个游戏帧）。
///   这一帧的墙钟耗时里塞着建窗口、请求 GPU、编译着色器，直接用会得到
///   几百毫秒的假 `dt`，动画一开始就跳过去一大段。
/// * **不会超过 0.1 秒**（stall 截断）。拖窗口、最小化、断点都会让事件循环
///   停几百毫秒到几秒；不截断的话恢复时的第一帧会「快进」掉整段动画
///   （标题菜单会直接跳到淡出后的黑屏）。截断的代价是这段时间被丢弃，
///   这正是游戏中「卡顿」该有的表现。
///
/// 两个数字见 [`FIRST_FRAME_DT`] / [`MAX_FRAME_DT`]。
///
/// # ⚠️ `dt` 只能做动画，**不能做长计时**
///
/// 上面第二条保证（截断）对动画是对的，但它让「用 `dt` 累加到 1.5 秒以上」
/// 的计时**系统性偏慢且随时间累积**：一次 500 ms 卡顿被截成 100 ms，
/// 基于 `dt` 的 1500 ms 计时就变慢 400 ms。原版用绝对时间（QPC），
/// 没有这个问题（`docs/39-Iks基础层核对.md` §5.5 / §8.6）。
///
/// 所以：
///
/// * **动画**（`.rat` alpha、打字机）→ 继续用 `dt` 累加，**与原本一致**：
///   原版打字机也只用 `dt`（`docs/34-打字机.md`）。
/// * **长计时**（自动翻页 1500 / 2500 / 300 ms）→ 用 [`crate::Deadline`]，
///   在闭包里持有、每帧 `poll()` 一次。**`on_frame` 的签名因此不需要变。**
///
/// # 与 [`InputFn`] 同时注册时
///
/// `on_frame` 的返回值决定画面，`on_input` 的返回值不参与绘制
/// （`on_input` 本身照常被调用，状态变更照常生效）。
/// 理由与代价见 [`App::on_frame`]。
pub type FrameFn = Box<dyn FnMut(f32, &mut Renderer) -> Vec<SpriteDraw>>;

/// 第一帧交给 [`FrameFn`] 的 `dt`：恰好一个游戏帧（1/60 秒）。
///
/// # 为什么是「一帧」而不是 0，也不是真实墙钟差值
///
/// * 不是 0：`dt == 0` 的一帧意味着「这一帧什么都没过去」，
///   纯靠累加 `dt` 推进的时间轴会原地不动，`1.0 / dt` 这类统计还会炸；
///   `.rat` 恒 60fps，给它恰好一帧的初值，误差最大 16.7ms，肉眼看不出。
/// * 也不是真实差值：第一帧的墙钟耗时里包含建窗口 + 请求设备 + 编译管线，
///   慢机器上几百毫秒很正常，那会让动画**一开窗就跳过前几百毫秒**。
///   与其猜一个「合理滞后」，不如从第一帧开始就按游戏帧率走。
pub const FIRST_FRAME_DT: f32 = 1.0 / 60.0;

/// 单帧 `dt` 的上限：0.1 秒（60fps 下约 6 个游戏帧）。
///
/// # 为什么是 0.1
///
/// * 常见 stall 的量级都远大于它：拖动窗口、最小化、断点、首次着色器编译，
///   几百毫秒到几秒。0.1 能把这些全部压平。
/// * 0.1 秒在 60fps 的动画里只相当于跳 6 帧 —— 对一次 2 秒的淡入是 5%，
///   肉眼看不出来；而如果不截断，一次 3 秒的最小化就会让标题菜单
///   直接跳完整段淡入淡出。
/// * 再小（例如 1/60）就等于「掉帧时时间不走」，动画会莫名其妙变慢；
///   再大（例如 1 秒）又挡不住一次正常的最小化。
///
/// # ⚠️ 这条截断只适用于动画，不适用于长计时
///
/// 截断丢掉的真实时间对动画是**特性**（卡顿不该让画面瞬移），但它会让
/// 「用 `dt` 累加到 1.5 秒以上」的计时系统性偏慢：一次 500 ms 卡顿被截成
/// 100 ms，基于 `dt` 的 1500 ms 计时就慢 400 ms，且连续掉帧时**误差累积**。
/// 原版用 QPC 绝对到期时间，没有这个问题
/// （`docs/39-Iks基础层核对.md` §5.5 / §8.6）。
///
/// 长计时请用 [`crate::Deadline`]（墙钟绝对时间 + `poll` 消费即清除），
/// 在 `on_frame` 的闭包里持有它即可，**不需要**改 [`FrameFn`] 的签名。
/// **不要**为了迁就长计时去调大这个常量 —— 那会毁掉动画的卡顿保护。
pub const MAX_FRAME_DT: f32 = 0.1;

/// 逐帧 `dt` 的计时器。
///
/// # 为什么单独成一个类型
///
/// 它把「时间怎么算」从「事件循环怎么转」里拆出来：`tick` 接受「现在」这个
/// 时刻参数，于是单测能直接给出任意间隔（16ms、5 秒、时间倒流），
/// 既不用真的等，也不必为了测 clamp 去等 0.1 秒。
/// 真机上只有一个调用点：`RedrawRequested` 里传 `Instant::now()`。
#[derive(Debug)]
struct FrameClock {
    /// 上一次取样时刻；`None` = 还没取过样，下一次就是第一帧
    last: Option<Instant>,
}

impl FrameClock {
    fn new() -> Self {
        Self { last: None }
    }

    /// 取一次 `dt`（秒）：第一帧给 [`FIRST_FRAME_DT`]，
    /// 之后是墙钟差值并截断到 `[0, MAX_FRAME_DT]`。
    ///
    /// 用 `saturating_duration_since` 而不是 `duration_since`：真机上 `Instant`
    /// 单调，但截断成 0 比「理论上不可能」的 panic 便宜得多。
    fn tick(&mut self, now: Instant) -> f32 {
        let Some(prev) = self.last.replace(now) else {
            return FIRST_FRAME_DT;
        };
        now.saturating_duration_since(prev)
            .as_secs_f32()
            .clamp(0.0, MAX_FRAME_DT)
    }

    /// 还没取过样（第一帧还没来）。只给单测用。
    #[cfg(test)]
    fn is_fresh(&self) -> bool {
        self.last.is_none()
    }
}

/// 窗口外壳：持有 event loop 与渲染器。
pub struct App {
    title: String,
    inner_size: (u32, u32),
    /// 在 `resumed` 里被填上
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    /// 要画的 sprite（游戏坐标；由 `setup` / `input` 生成）
    sprites: Vec<SpriteDraw>,
    /// 渲染器建好后的初始化回调
    setup: Option<SetupFn>,
    /// 输入回调
    input: Option<InputFn>,
    /// 逐帧回调（每帧渲染前一次）。`Some` 时由它接管画面
    frame: Option<FrameFn>,
    /// 逐帧 `dt` 的计时器（只在 `frame` 存在时才会被推进）
    clock: FrameClock,
    /// 启动失败时留给 `run` 返回的错误
    error: Option<RenderError>,
    /// 当前视口（游戏画面在窗口里占哪块），`Resized` 时重算
    viewport: Viewport,
    /// 光标最后一次出现的**窗口物理像素**位置
    cursor: Option<(f32, f32)>,
    /// 是否把 640×480 等比适配进窗口（`false` = 改造前的左上角 1:1）
    scale_to_window: bool,
    /// Esc 是否直接退出（`true` = 改造前行为）
    exit_on_escape: bool,
}

impl App {
    /// 建一个外壳。真正的窗口要等 `resumed`。
    pub fn new(title: impl Into<String>, inner_size: (u32, u32)) -> Self {
        Self {
            title: title.into(),
            inner_size,
            window: None,
            renderer: None,
            sprites: Vec::new(),
            setup: None,
            input: None,
            frame: None,
            clock: FrameClock::new(),
            error: None,
            viewport: Viewport::pixel_exact(),
            cursor: None,
            scale_to_window: true,
            exit_on_escape: true,
        }
    }

    /// 注册「渲染器就绪」回调。
    ///
    /// 贴图上传必须放在这里，因为 winit 0.30 之前没有窗口、
    /// 也就没有 surface 可以配渲染器。
    pub fn on_ready(mut self, setup: SetupFn) -> Self {
        self.setup = Some(setup);
        self
    }

    /// 注册输入回调。见 [`InputFn`] 关于返回值语义的说明。
    pub fn on_input(mut self, input: InputFn) -> Self {
        self.input = Some(input);
        self
    }

    /// 注册逐帧回调：**每渲染一帧前调用一次**，返回这一帧要画的列表。
    ///
    /// 参数 `dt` 是距上一帧的秒数，由本模块算好：第一帧是 `FIRST_FRAME_DT`
    /// （1/60 秒），之后是墙钟差值截断到 `MAX_FRAME_DT`（0.1 秒）。
    /// 调用方不必自己 `Instant::now()` —— 否则每个模式都要重写一遍
    /// 「首帧给多少」和「stall 怎么截断」，而且十有八九会漏掉后者。
    ///
    /// # `on_frame` 与 [`App::on_input`] 同时注册时：**画面归 `on_frame`**
    ///
    /// 这是加这个钩子时唯一需要判断的事，结论是「每帧只有一个绘制权威」：
    ///
    /// * `on_frame` 的返回值**整体替换**绘制列表，决定这一帧；
    /// * `on_input` 照常被调用、状态变更照常生效，但它的返回值不再参与绘制；
    /// * **不注册 `on_frame` 时，行为与加这个钩子之前逐字节相同** ——
    ///   现有 5 个模式（`--ui` / `--adv` / `--interactive` / `--title` / `plain`）
    ///   一行都不用改，`on_input` 的语义也没变。
    ///
    /// ## 为什么不是「`on_input` 的返回值优先」
    ///
    /// 那个方案（输入时的返回值优先、其余帧交给 `on_frame`）会让**同一条时间轴
    /// 画出两种画面**：这一帧画谁的列表，取决于这一帧有没有输入事件。
    /// 对动画来说就是「一动鼠标 / 一按键，动画停一帧」——
    /// 恰恰是这次要消除的现象（错峰淡入必须是连续的）。
    ///
    /// 而且 `on_input` 会被键盘连发（`KeyEvent::repeat`）连续触发，
    /// 一帧内可能来好几个事件，「谁优先」就退化成「这一帧被哪个输入事件劫持」，
    /// 画面会随按键节奏抽搐。
    ///
    /// ## 这样并不会让输入「延迟一帧」
    ///
    /// `on_input` 的返回值仍然立刻写进绘制列表（[`InputFn`] 的语义没动），
    /// 而 `on_frame` 在**同一帧**紧接着用它自己的状态重算一遍 ——
    /// 只要两者共享同一份状态（`--interactive` / `--title` 用的都是
    /// `Rc<RefCell<_>>`），输入造成的状态变更就在**同一帧**可见。
    /// 不是延迟一帧，是「由同一个权威在最新的时刻算这一帧」。
    ///
    /// ## 代价（写在这里免得踩）
    ///
    /// 如果状态**只**存在 `on_input` 闭包内部、`on_frame` 看不到，
    /// 那么注册 `on_frame` 之后那部分状态就不会反映到画面上。
    /// 同时注册两者时，状态必须共享，不能各存一份。
    ///
    /// # 什么时候被调用
    ///
    /// [`Renderer::begin_frame`] 成功之后、绘制 sprite 之前，每帧一次。
    /// 交换链没拿到图像（最小化 / 表面过期）时**不调用、也不推进 `dt`**：
    /// 看不见的帧不该吃掉动画进度。
    pub fn on_frame(mut self, frame: FrameFn) -> Self {
        self.frame = Some(frame);
        self
    }

    /// 是否把 640×480 等比适配进窗口（默认 `true`）。
    ///
    /// * `true`（默认）：画面按 `min(win_w/640, win_h/480)` 等比缩放并居中，
    ///   多出来的部分是黑边。鼠标换算用同一个视口，**所见即所点**。
    /// * `false`：退回改造前的事实行为 —— 画面 1:1 贴在左上角、不缩放，
    ///   窗口放大后右下角空着。仅在需要逐像素对照旧行为时用。
    ///
    /// 窗口恰好 640×480 时两种设置**完全等价**（缩放系数 1.0、原点 0）。
    pub fn scale_to_window(mut self, yes: bool) -> Self {
        self.scale_to_window = yes;
        self
    }

    /// Esc 是否直接退出（默认 `true`，与改造前一致）。
    ///
    /// # 为什么默认仍然是「退出」
    ///
    /// `cli.rs` 的帮助文本与各模式的中文提示都写着「（Esc 退出）」，
    /// 默认值一改，用户按 Esc 会「什么都不发生」，那是行为漂移。
    /// 所以默认走老路；要用 Esc 表示「取消/返回」的新模式
    /// （`--interactive`，将来的 ADV）显式调用 `exit_on_escape(false)`，
    /// 那时 Esc 只发 [`InputEvent::Cancel`]，退出走窗口关闭按钮。
    ///
    /// # 为什么不做「长按 Esc 退出」
    ///
    /// 那需要额外的时间基准与按下/抬起配对，还会让普通 Esc 带上延迟
    /// （要等超时才知道是短按）。为省一个按钮引入一套状态机与手感问题不值得，
    /// 关窗按钮本来就是明确的退出路径。
    pub fn exit_on_escape(mut self, yes: bool) -> Self {
        self.exit_on_escape = yes;
        self
    }

    /// 当前视口。调试与测试用。
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// 按当前窗口尺寸重算视口。
    fn refresh_viewport(&mut self) {
        let (w, h) = match self.renderer.as_ref() {
            Some(r) => r.size(),
            None => return,
        };
        self.viewport = if self.scale_to_window {
            Viewport::fit(w, h)
        } else {
            Viewport::pixel_exact()
        };
    }

    /// 把语义事件交给上层，并用返回的列表替换绘制列表。
    fn dispatch(&mut self, event: InputEvent) {
        let (Some(input), Some(renderer)) = (self.input.as_mut(), self.renderer.as_mut()) else {
            return;
        };
        self.sprites = input(event, renderer);
    }

    /// 决定这一帧画什么：注册了 [`App::on_frame`] 就用它刚返回的列表
    /// （**整体替换**），否则沿用现有列表（来自 `on_ready` / `on_input`）。
    ///
    /// # 为什么抽成一个函数
    ///
    /// 这条「画面归 `on_frame`」的规则是本模块最需要钉住的一条语义，
    /// 但它埋在 `RedrawRequested` 里、旁边就是 `Renderer`。
    /// 抽成不碰 GPU、不碰事件循环的纯函数之后，单测可以直接验证它
    /// （端到端「每帧真的被调用一次」需要真实窗口 + 设备，只能靠跑起界面看，
    /// `cargo test` 里造不出来）。
    fn resolve_sprites(sprites: &mut Vec<SpriteDraw>, frame_out: Option<Vec<SpriteDraw>>) {
        if let Some(fresh) = frame_out {
            // 返回空 `Vec` 的含义是**清屏**，不是「不变」——
            // 与 `on_input` 的约定一致（见 [`InputFn`]）。
            *sprites = fresh;
        }
    }

    /// 跑起来，直到用户关窗（`exit_on_escape` 时还包括 Esc）。
    ///
    /// 返回 `Err` 表示窗口/渲染器建不起来（无 GPU、无桌面会话等）。
    pub fn run(mut self) -> Result<(), RenderError> {
        let event_loop =
            EventLoop::new().map_err(|e| RenderError::Surface(format!("事件循环创建失败: {e}")))?;
        // 持续轮询：输入驱动的画面要立刻反映，也保证窗口被遮挡恢复后能重绘
        event_loop.set_control_flow(ControlFlow::Poll);

        event_loop
            .run_app(&mut self)
            .map_err(|e| RenderError::Surface(format!("事件循环运行失败: {e}")))?;

        if let Some(err) = self.error.take() {
            return Err(err);
        }
        Ok(())
    }

    /// 建窗口 + 渲染器 + 上传贴图。
    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<(), RenderError> {
        // # 为什么用 `PhysicalSize` 而不是 `LogicalSize`
        //
        // `LogicalSize(640, 480)` 会被 winit 按系统 DPI 缩放换算成物理像素：
        // 125% 缩放的机器上就是 **800×600**，于是 640×480 的游戏画面被放大
        // 1.25 倍。而 sprite 采样是 `Nearest`（像素画必须如此），
        // 非整数倍下每个游戏像素映射到的屏幕像素数不等（有的 2 个、有的 1 个），
        // 画面上就是一层不规则的颗粒/锯齿 —— 实测本机 DPI=120，正是这个情况。
        //
        // 用 `PhysicalSize` 则窗口**就是** 640×480 个物理像素，
        // 配合 `Viewport::fit` 的整数倍缩放（此时倍数 = 1），像素一一对应。
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.inner_size.0,
                self.inner_size.1,
            ))
            .with_resizable(true);

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .map_err(|e| RenderError::Surface(format!("创建窗口失败: {e}")))?,
        );

        let mut renderer = Renderer::new(window.clone())?;

        // 渲染器就绪 → 立刻上传贴图并拿到绘制列表
        if let Some(mut setup) = self.setup.take() {
            self.sprites = setup(&mut renderer);
        }

        self.window = Some(window);
        self.renderer = Some(renderer);
        self.refresh_viewport();
        Ok(())
    }

    /// 处理键盘：翻成语义事件，按 `exit_on_escape` 决定 Esc 的去向。
    fn on_key(&mut self, event_loop: &ActiveEventLoop, key: KeyEvent) {
        let Some(semantic) = input::key_to_input(key.physical_key, key.state, key.repeat) else {
            return;
        };

        // Esc：默认沿用旧行为（直接退出）。旧行为下 Esc 不产生 Cancel，
        // 免得上层收到一个「取消」却马上就要被关掉。
        if semantic == InputEvent::Cancel
            && matches!(key.physical_key, PhysicalKey::Code(KeyCode::Escape))
            && self.exit_on_escape
        {
            self.dispatch(InputEvent::Quit);
            event_loop.exit();
            return;
        }

        self.dispatch(semantic);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // winit 0.30：窗口只能在这里建。
        // Android 上会多次 resumed，已经有窗口就不重建。
        if self.window.is_some() {
            return;
        }
        if let Err(e) = self.init(event_loop) {
            eprintln!("初始化失败：{e}");
            self.error = Some(e);
            event_loop.exit();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                // 关窗按钮是**唯一**无条件退出的路径
                self.dispatch(InputEvent::Quit);
                event_loop.exit();
            }

            WindowEvent::KeyboardInput {
                event: key_event, ..
            } => self.on_key(event_loop, key_event),

            WindowEvent::CursorMoved { position, .. } => {
                let (px, py) = (position.x as f32, position.y as f32);
                self.cursor = Some((px, py));
                // 只有落在游戏画面内才产生 PointerMove：黑边上的移动仍然更新
                // 光标缓存（否则点回画面内会用到很旧的位置），但不发给游戏。
                if let Some((x, y)) = self.viewport.to_game(px, py) {
                    self.dispatch(InputEvent::PointerMove { x, y });
                }
            }

            WindowEvent::CursorLeft { .. } => {
                // 光标离开窗口：清掉缓存，免得之后某个 Click 用上过期坐标
                self.cursor = None;
            }

            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(semantic) =
                    input::button_to_input(button, state, self.cursor, self.viewport)
                {
                    self.dispatch(semantic);
                }
            }

            WindowEvent::MouseWheel { delta, .. } => {
                // `phase` 不参与判断：Started/Moved/Ended 三段增量相加正好是总滚动量，
                // 逐段转发等于总和，不需要去重。
                let delta = input::wheel_to_lines(delta);
                if delta != 0 {
                    self.dispatch(InputEvent::Wheel { delta });
                }
            }

            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
                // 视口依赖交换链尺寸，必须在 resize 之后重算
                self.refresh_viewport();
            }

            WindowEvent::RedrawRequested => {
                let Some(renderer) = self.renderer.as_mut() else {
                    return;
                };
                if !renderer.begin_frame() {
                    // 交换链没准备好（最小化 / 过期），下一帧再来。
                    // **这里不推进 `dt`**：看不见的帧不该吃掉动画进度。
                    return;
                }

                // 逐帧回调：先算出这一帧要画什么，再画。
                //
                // 借用上要按字段拆开（`frame` / `clock` / `sprites` / `renderer`
                // 互不相干），所以这里不调 `&mut self` 的方法。
                let frame_out = match self.frame.as_mut() {
                    Some(frame) => {
                        let dt = self.clock.tick(Instant::now());
                        Some(frame(dt, renderer))
                    }
                    None => None,
                };
                Self::resolve_sprites(&mut self.sprites, frame_out);

                let (sx, sy) = self.viewport.scale();
                for sprite in &self.sprites {
                    // 尺寸在游戏坐标里算好，再连同位置一起换算到窗口像素
                    let (gw, gh) = match sprite.size {
                        Some(sz) => sz,
                        None => match renderer.texture_size(sprite.texture) {
                            Some((tw, th)) => (tw as f32, th as f32),
                            None => continue,
                        },
                    };
                    let (wx, wy) = self.viewport.to_window(sprite.x, sprite.y);
                    // 用 `draw_uv_alpha` 而不是 `draw`，这样 `SpriteDraw::clipped`
                    // 设置的 UV 子区域才会生效（全图时 uv 就是 0..1，等价），
                    // 且 `SpriteDraw::with_alpha` 设的透明度才会落到顶点上
                    // （alpha 255 时换算系数精确是 1.0，与改造前逐位相同）。
                    renderer.draw_uv_alpha(
                        sprite.texture,
                        crate::renderer::Rect::new(wx, wy, gw * sx, gh * sy),
                        sprite.uv,
                        sprite.alpha,
                    );
                }
                renderer.end_frame();
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // 持续重绘，保证窗口被遮挡后能恢复内容。
        //
        // 这同时也是**逐帧回调的节奏来源**：`ControlFlow::Poll` 下每轮事件循环
        // 都会走到这里，于是每轮恰好一次 `request_redraw` → 恰好一次
        // `RedrawRequested` → 恰好一次 `on_frame`、恰好一次 `dt` 取样。
        // 主循环不另开线程/定时器，上限交给 present 的 vsync。
        // 注意 `request_redraw` 会被 winit 合并：同一轮里多次请求只产生一次重绘，
        // 所以「漏帧」表现为 `dt` 变大（超过 0.1 秒被截断），不会表现为重复回调。
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{SCREEN_HEIGHT, SCREEN_WIDTH};

    /// 老 API `SpriteDraw::new` 必须产出「完全不透明」—— 回归保护。
    ///
    /// 加这个字段之前没有「透明」这个概念，等价于 alpha 永远是满的。
    /// 现有 5 个调用点全靠默认值，默认值错了整个 UI 会一起变透明。
    #[test]
    fn new_sprite_is_opaque() {
        let s = SpriteDraw::new(TextureId(3), 12.0, 34.0);
        assert_eq!(s.alpha, u8::MAX);
        assert_eq!(s.alpha, 255);
        assert_eq!(s.uv, [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(s.size, None);
        assert_eq!((s.x, s.y), (12.0, 34.0));
    }

    /// `clipped` 也一样默认不透明（`BS_WIN` 等裁剪窗口不该变淡）。
    #[test]
    fn clipped_sprite_is_opaque() {
        let s = SpriteDraw::clipped(
            TextureId(1),
            61.0,
            7.0,
            (133, 15),
            (390, 0, 133, 15),
            (640, 360),
        );
        assert_eq!(s.alpha, 255);
        assert_eq!(s.size, Some((133.0, 15.0)));
        // UV 仍然按 src/texture_size 算，没被 alpha 影响
        assert!((s.uv[0] - 390.0 / 640.0).abs() < 1e-6);
        assert!((s.uv[3] - 15.0 / 360.0).abs() < 1e-6);
    }

    /// `with_alpha` 只改 alpha，其余字段原样保留（链式、可重复设）。
    #[test]
    fn with_alpha_preserves_other_fields() {
        let base = SpriteDraw::new(TextureId(9), 100.0, 200.0);
        let faded = base.with_alpha(0);
        assert_eq!(faded.alpha, 0);
        assert_eq!(faded.texture, base.texture);
        assert_eq!((faded.x, faded.y), (base.x, base.y));
        assert_eq!(faded.size, base.size);
        assert_eq!(faded.uv, base.uv);

        // 再链一次覆盖前值
        assert_eq!(faded.with_alpha(128).alpha, 128);
    }

    /// `with_alpha(255)` 与不调用 `with_alpha` 完全等价 —— 老画面零漂移的保证。
    #[test]
    fn with_alpha_255_is_identity() {
        let plain = SpriteDraw::new(TextureId(2), 1.0, 2.0);
        let explicit = SpriteDraw::new(TextureId(2), 1.0, 2.0).with_alpha(u8::MAX);
        // Debug 比较覆盖所有字段，比逐字段断言更不容易漏
        assert_eq!(format!("{plain:?}"), format!("{explicit:?}"));
    }

    /// `.rat` 的 `diffuse` A=0 语义是「当前不可见」（docs/28 §5.4）。
    /// 这条把那个语义钉在 API 上：A=0 就该是 alpha 0，不是「不画」。
    #[test]
    fn rat_invisible_diffuse_maps_to_zero_alpha() {
        // diffuse = 0x00FFFFFF → A = 0x00
        let a = 0x00FF_FFFFu32 >> 24;
        assert_eq!(a, 0);
        let s = SpriteDraw::new(TextureId(5), 0.0, 0.0).with_alpha(a as u8);
        assert_eq!(s.alpha, 0);

        // diffuse = 0xFFFFFFFF → A = 0xFF
        let a = 0xFFFF_FFFFu32 >> 24;
        assert_eq!(a, 255);
        assert_eq!(
            SpriteDraw::new(TextureId(5), 0.0, 0.0)
                .with_alpha(a as u8)
                .alpha,
            255
        );
    }

    // -----------------------------------------------------------------------
    // 逐帧回调（`on_frame`）
    //
    // 端到端「每帧真的被调用一次」需要真实窗口 + GPU 设备，`cargo test` 里
    // 造不出 `Renderer`（它的 `new` 要 `Arc<Window>`），所以这里测的是它
    // **两块可分离的契约**：
    //   1. `dt` 怎么算（`FrameClock`：首帧初值、墙钟差值、stall 截断）；
    //   2. 这一帧画谁的列表（`resolve_sprites`：`on_frame` 独占、无回调零漂移）。
    // 真的每帧都调 —— 由 `RedrawRequested` 里唯一的调用点保证，跑起界面肉眼验。
    // -----------------------------------------------------------------------

    /// 第一帧的 `dt` 必须是一个**非零的定值**（`.rat` 的一个游戏帧）。
    #[test]
    fn first_frame_dt_is_one_game_frame() {
        let mut clock = FrameClock::new();
        assert!(clock.is_fresh(), "还没 tick 过就该是 fresh");

        let dt = clock.tick(Instant::now());
        assert_eq!(dt, FIRST_FRAME_DT, "第一帧给固定初值");
        assert!((dt - 1.0 / 60.0).abs() < 1e-6, "初值应当是一个 60fps 的帧");
        assert!(dt > 0.0, "初值不能是 0，否则靠累加 dt 的时间轴原地不动");
        assert!(!clock.is_fresh(), "tick 过就不再是 fresh");
    }

    /// 第一帧的 `dt` 不能受「建窗口 + 请求 GPU + 编译着色器」耗时的影响。
    ///
    /// 这条是初值设计的关键：如果第一帧用真实墙钟差值，慢机器上开窗后
    /// 动画会从几百毫秒之后开始 —— 标题菜单一出现就已经淡入了一半。
    #[test]
    fn first_frame_dt_ignores_setup_time() {
        let t0 = Instant::now();
        // 模拟极端情况：从建 App 到第一帧过了 2 秒
        let mut slow = FrameClock::new();
        assert_eq!(slow.tick(t0 + Duration::from_secs(2)), FIRST_FRAME_DT);

        // 与「立刻就到第一帧」完全相同 —— 与墙钟无关
        let mut fast = FrameClock::new();
        assert_eq!(fast.tick(t0), FIRST_FRAME_DT);
    }

    /// 第二帧起 `dt` 就是墙钟差值（16.667ms ≈ 0.016667 秒）。
    #[test]
    fn frame_dt_follows_wall_clock() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();
        let _first = clock.tick(t0);

        let dt = clock.tick(t0 + Duration::from_micros(16_667));
        assert!(
            (dt - 0.016_667).abs() < 1e-4,
            "16.667ms 应当算成约 0.0167 秒，得到 {dt}"
        );

        let dt = clock.tick(t0 + Duration::from_millis(33));
        assert!(
            (dt - 0.016_333).abs() < 1e-4,
            "第二段差值是 16.333ms，得到 {dt}"
        );
    }

    /// 拖窗口 / 最小化 / 断点之后的巨大间隔必须被截断到 [`MAX_FRAME_DT`]。
    ///
    /// 不截断的话，恢复窗口时的第一帧会把整段动画「快进」掉：
    /// 标题菜单会直接从淡入开始跳到淡出后的黑屏。
    #[test]
    fn frame_dt_is_clamped_after_stall() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();
        let _first = clock.tick(t0);

        assert_eq!(clock.tick(t0 + Duration::from_secs(5)), MAX_FRAME_DT);
        assert_eq!(MAX_FRAME_DT, 0.1, "上限就是 0.1 秒");

        // 刚好越过上限也截断。注意基准已被上一步推到 t0+5s。
        let after_stall = t0 + Duration::from_secs(5);
        assert_eq!(
            clock.tick(after_stall + Duration::from_millis(101)),
            MAX_FRAME_DT
        );

        // 略低于上限则保留原值（99ms 不该被截成 100ms）
        let near = clock.tick(after_stall + Duration::from_millis(200));
        assert!((near - 0.099).abs() < 1e-4, "99ms 不该被截断，得到 {near}");
        assert!(near < MAX_FRAME_DT);
    }

    /// 两帧之间没有时间流逝时 `dt` 是 0.0（合法值，调用方不该拿它做除数）。
    #[test]
    fn frame_dt_can_be_zero_when_instant_repeats() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();
        let _first = clock.tick(t0);
        assert_eq!(clock.tick(t0), 0.0);
    }

    /// `Instant` 真机上单调，所以「时间倒流」只可能来自时钟源异常；
    /// 真出现时截断成 0 而不是 panic，且计时器要能继续走。
    #[test]
    fn frame_dt_saturates_instead_of_panicking() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();
        let _first = clock.tick(t0);

        let _ = clock.tick(t0 + Duration::from_millis(10));
        // 倒流：`last` 比 `now` 还晚
        assert_eq!(clock.tick(t0), 0.0, "倒流截断成 0，不 panic");

        // 之后恢复正常：基准已被更新成 t0，所以 20ms 就是 20ms
        let dt = clock.tick(t0 + Duration::from_millis(20));
        assert!(
            (dt - 0.020).abs() < 1e-4,
            "倒流之后计时器要能继续走，得到 {dt}"
        );
    }

    /// 连续 60 帧（模拟 60fps 的一秒）累计的 `dt` 应当约等于 1 秒。
    ///
    /// 这条是「首帧初值 + 每帧差值」合起来的可行性验证：
    /// 时间轴按 `dt` 累加时，一秒就是一秒，不会因为首帧而整体偏移。
    /// 调用顺序与 `RedrawRequested` 里一致：每帧一次 `tick`。
    #[test]
    fn sixty_frames_advance_about_one_second() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();
        let mut total = 0.0f32;
        for i in 0..60u64 {
            total += clock.tick(t0 + Duration::from_micros(i * 16_667));
        }
        assert!(
            (total - 1.0).abs() < 0.01,
            "60 帧应当累加约 1 秒，得到 {total}"
        );
    }

    /// 注册了 `on_frame` → 它的返回值**整体替换**绘制列表。
    #[test]
    fn frame_list_replaces_previous() {
        let mut sprites = vec![
            SpriteDraw::new(TextureId(1), 0.0, 0.0),
            SpriteDraw::new(TextureId(2), 10.0, 20.0),
        ];
        let fresh = vec![SpriteDraw::new(TextureId(3), 5.0, 6.0).with_alpha(7)];

        App::resolve_sprites(&mut sprites, Some(fresh));

        assert_eq!(sprites.len(), 1);
        assert_eq!(sprites[0].texture, TextureId(3));
        assert_eq!(sprites[0].alpha, 7, "alpha 也要原样搬过来（淡入靠它）");
    }

    /// 没注册 `on_frame`（`None`）→ 沿用现有列表。
    ///
    /// 这是「不注册时零漂移」的机制保证：现有 5 个模式只注册 `on_ready` /
    /// `on_input`，它们每一帧都走这条分支，列表一个字节都不会被改。
    #[test]
    fn no_frame_callback_keeps_previous_list() {
        let original = vec![SpriteDraw::new(TextureId(9), 1.0, 2.0)];
        let mut sprites = original.clone();

        App::resolve_sprites(&mut sprites, None);

        assert_eq!(format!("{sprites:?}"), format!("{original:?}"));
    }

    /// 回调返回空列表 = **清屏**，不是「保持不变」。
    ///
    /// 与 [`InputFn`] 的约定保持一致；动画里「这一帧什么都不该画」是常见状态
    /// （标题菜单淡出末尾就是全黑），所以这条语义必须固定下来。
    #[test]
    fn empty_frame_list_clears_the_screen() {
        let mut sprites = vec![SpriteDraw::new(TextureId(1), 0.0, 0.0)];
        App::resolve_sprites(&mut sprites, Some(Vec::new()));
        assert!(sprites.is_empty());
    }

    /// 新建的 `App` 不带任何回调 —— 逐帧回调是纯可选项。
    #[test]
    fn app_starts_without_any_callback() {
        let app = App::new("test", (SCREEN_WIDTH, SCREEN_HEIGHT));
        assert!(app.setup.is_none());
        assert!(app.input.is_none());
        assert!(app.frame.is_none(), "默认不注册逐帧回调");
        assert!(app.clock.is_fresh(), "没有回调就不该推进 dt");
        assert!(app.sprites.is_empty());
    }

    /// `on_frame` 只填自己的槽位，**不动** `on_ready` / `on_input`。
    ///
    /// 三种回调是独立注册的：`--title` 之后要同时用上三者
    /// （`on_ready` 上传贴图、`on_input` 改选中项、`on_frame` 推进时间轴）。
    #[test]
    fn on_frame_registers_without_touching_other_callbacks() {
        let app = App::new("test", (SCREEN_WIDTH, SCREEN_HEIGHT))
            .on_ready(Box::new(|_| Vec::new()))
            .on_input(Box::new(|_, _| Vec::new()))
            .on_frame(Box::new(|dt: f32, _| {
                // 顺带验证签名：回调能拿到 dt，且 `dt` 的类型是 f32
                assert!(dt >= 0.0);
                Vec::new()
            }));

        assert!(app.setup.is_some(), "on_ready 不该被 on_frame 顶掉");
        assert!(app.input.is_some(), "on_input 不该被 on_frame 顶掉");
        assert!(app.frame.is_some(), "on_frame 自己注册上了");
        assert!(app.clock.is_fresh(), "注册回调不等于已经过了一帧");

        // 只注册 on_frame 也成立（不强制要求 on_ready / on_input）
        let only_frame = App::new("t", (1, 1)).on_frame(Box::new(|_, _| Vec::new()));
        assert!(only_frame.frame.is_some());
        assert!(only_frame.setup.is_none());
        assert!(only_frame.input.is_none());
    }

    /// 两个 `dt` 常量要自洽：首帧是正的、是一个游戏帧、且**没被上限削掉**；
    /// 上限确实是 0.1 秒。
    ///
    /// 全部拿 `tick` 的返回值来断言（不直接比常量），这样测的是实际行为：
    /// 常量名改了、`clamp` 写反了都会红。
    #[test]
    fn frame_dt_constants_are_sane() {
        let t0 = Instant::now();
        let mut clock = FrameClock::new();

        let first = clock.tick(t0);
        assert!(first > 0.0, "首帧 dt 必须是正的");
        assert!(first < MAX_FRAME_DT, "首帧本身不该被上限截断");
        assert!(
            (first - 1.0 / 60.0).abs() < 1e-6,
            "首帧应当是一个 60fps 的帧"
        );

        let stalled = clock.tick(t0 + Duration::from_secs(30));
        assert!(
            (stalled - 0.1).abs() < 1e-6,
            "上限应当是 0.1 秒，得到 {stalled}"
        );
    }
}
