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
//! # 两条回调各管一段
//!
//! ```text
//! resumed ──▶ on_ready(&mut Renderer) -> Vec<SpriteDraw>     只调一次：上传贴图
//! 输入事件 ─▶ on_input(InputEvent, &mut Renderer) -> Vec<SpriteDraw>   每次输入都调
//! ```
//!
//! [`App::on_ready`] 解决「贴图只能在有 GPU 之后上传」；
//! [`App::on_input`] 解决「绘制列表要随输入变化」。两者返回的列表语义相同：
//! **整体替换**当前的绘制列表（见 [`App::on_input`] 的说明）。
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
pub type InputFn = Box<dyn FnMut(InputEvent, &mut Renderer) -> Vec<SpriteDraw>>;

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
        let attrs = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(winit::dpi::LogicalSize::new(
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
                    // 交换链没准备好（最小化 / 过期），下一帧再来
                    return;
                }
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
        // 持续重绘，保证窗口被遮挡后能恢复内容
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(SpriteDraw::new(TextureId(5), 0.0, 0.0).with_alpha(a as u8).alpha, 255);
    }
}
