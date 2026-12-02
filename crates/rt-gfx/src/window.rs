//! winit 0.30 事件循环 + 渲染循环。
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

use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::renderer::{RenderError, Renderer, TextureId};

/// 一帧要画的东西：贴图句柄 + 屏幕像素位置。
#[derive(Debug, Clone, Copy)]
pub struct SpriteDraw {
    /// 已上传的贴图
    pub texture: TextureId,
    /// 屏幕 X（左上角，像素）
    pub x: f32,
    /// 屏幕 Y（左上角，像素）
    pub y: f32,
    /// 绘制尺寸 `(w, h)`，单位屏幕像素。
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
}

impl SpriteDraw {
    /// 按贴图 + 位置构造（画整张，尺寸取贴图自身）。
    pub fn new(texture: TextureId, x: f32, y: f32) -> Self {
        Self {
            texture,
            x,
            y,
            size: None,
            uv: [0.0, 0.0, 1.0, 1.0],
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
        }
    }
}

/// 渲染器就绪后的回调：上传贴图、返回要画什么。
///
/// 参数是刚建好的 [`Renderer`]，返回绘制列表。
pub type SetupFn = Box<dyn FnMut(&mut Renderer) -> Vec<SpriteDraw>>;

/// 窗口外壳：持有 event loop 与渲染器。
pub struct App {
    title: String,
    inner_size: (u32, u32),
    /// 在 `resumed` 里被填上
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    /// 要画的 sprite（`resumed` 里由 `setup` 生成）
    sprites: Vec<SpriteDraw>,
    /// 渲染器建好后的初始化回调
    setup: Option<SetupFn>,
    /// 启动失败时留给 `run` 返回的错误
    error: Option<RenderError>,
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
            error: None,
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

    /// 跑起来，直到用户关窗（Esc 或关闭按钮）。
    ///
    /// 返回 `Err` 表示窗口/渲染器建不起来（无 GPU、无桌面会话等）。
    pub fn run(mut self) -> Result<(), RenderError> {
        let event_loop =
            EventLoop::new().map_err(|e| RenderError::Surface(format!("事件循环创建失败: {e}")))?;
        // 画面是静态的，但保持 Poll：窗口被遮挡恢复后能立刻重绘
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
        Ok(())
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
            WindowEvent::CloseRequested => event_loop.exit(),

            // Esc 退出（任务要求的交互）
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::Escape),
                        state: ElementState::Pressed,
                        ..
                    },
                ..
            } => event_loop.exit(),

            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
            }

            WindowEvent::RedrawRequested => {
                let Some(renderer) = self.renderer.as_mut() else {
                    return;
                };
                if !renderer.begin_frame() {
                    // 交换链没准备好（最小化 / 过期），下一帧再来
                    return;
                }
                for sprite in &self.sprites {
                    // 用 `draw_uv` 而不是 `draw`，这样 `SpriteDraw::clipped`
                    // 设置的 UV 子区域才会生效（全图时 uv 就是 0..1，等价）
                    let (w, h) = match sprite.size {
                        Some(sz) => sz,
                        None => match renderer.texture_size(sprite.texture) {
                            Some((tw, th)) => (tw as f32, th as f32),
                            None => continue,
                        },
                    };
                    renderer.draw_uv(sprite.texture, sprite.x, sprite.y, w, h, sprite.uv);
                }
                renderer.end_frame();
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // 静态画面也持续重绘，保证窗口被遮挡后能恢复内容
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}
