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
}

impl SpriteDraw {
    /// 按贴图 + 位置构造。
    pub fn new(texture: TextureId, x: f32, y: f32) -> Self {
        Self { texture, x, y }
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
        let event_loop = EventLoop::new()
            .map_err(|e| RenderError::Surface(format!("事件循环创建失败: {e}")))?;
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
                    renderer.draw(sprite.texture, sprite.x, sprite.y);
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
