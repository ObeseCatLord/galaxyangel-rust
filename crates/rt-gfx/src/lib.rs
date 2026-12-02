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

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod renderer;
pub mod window;

pub use renderer::{RenderError, Renderer, TextureId, Vertex};
pub use window::{App, SetupFn, SpriteDraw};

/// 原版画面的逻辑分辨率（`docs/11` §6 的矩形都对得上 640×480）。
pub const SCREEN_WIDTH: u32 = 640;
/// 逻辑高度
pub const SCREEN_HEIGHT: u32 = 480;
