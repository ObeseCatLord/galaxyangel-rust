//! 图形与窗口层：wgpu 渲染、正交投影与 sprite 批处理。
//!
//! # 分层
//!
//! ```text
//! fmt-image  ── Surface（RGBA8）──▶  rt-gfx  ── 屏幕 ──▶  winit 窗口
//! ```
//!
//! 本 crate **只做「把一个 Surface 画到窗口」**：
//!
//! * 不读容器、不解贴图（那是 `fmt-hub` / `fmt-image`）；
//! * 不解析 T32 头（`pos_x/pos_y/width/height` 由调用方从
//!   [`fmt_image::Header`] 读出来再传进来）；
//! * 不做 UI 布局（那是 `docs/10` / `docs/11` 的规则）。
//!
//! # 坐标
//!
//! 全部用**屏幕像素坐标**，原点左上、Y 向下 —— 与原版 D3D8 的 2D 习惯一致。
//! NDC 转换只在着色器里发生一次。
//!
//! 这里说的「屏幕像素」是**游戏坐标（640×480）**：[`App`] 每帧用
//! [`Viewport`] 把它换算成窗口物理像素再交给 [`Renderer`]。
//! 窗口恰好 640×480 时换算退化成恒等，与改造前完全一致。
//!
//! # 输入
//!
//! [`InputEvent`] 是与 winit 解耦的语义事件层。上层（`apps/desktop`）通过
//! [`App::on_input`] 接收它，**不需要依赖 winit**。鼠标坐标在进入上层之前
//! 就已经换算成 640×480 的游戏坐标（[`to_game_coords`] / [`Viewport::to_game`]）。
//!
//! # 时间
//!
//! [`App::on_frame`] 是**每帧**都会调用的回调，参数 `dt` 是距上一帧的秒数
//! （首帧固定 1/60 秒、之后截断到 0.1 秒，见 [`window::FIRST_FRAME_DT`] /
//! [`window::MAX_FRAME_DT`]）。它是 `.rat` 淡入淡出这类「只靠 alpha 变化」
//! 的动画唯一能跑起来的途径 —— 输入回调只在有输入时触发，动画会停住。
//!
//! 两种回调同时注册时**画面归 `on_frame`**（每帧只有一个绘制权威），
//! 取舍理由写在 [`App::on_frame`] 上。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod input;
pub mod renderer;
pub mod window;

pub use input::{to_game_coords, InputEvent, Viewport};
pub use renderer::{RenderError, Renderer, TextureId, Vertex};
pub use window::{App, FrameFn, InputFn, SetupFn, SpriteDraw};

/// 原版画面的逻辑分辨率（`docs/11` §6 的矩形都对得上 640×480）。
pub const SCREEN_WIDTH: u32 = 640;
/// 逻辑高度
pub const SCREEN_HEIGHT: u32 = 480;
