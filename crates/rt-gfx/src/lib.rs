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
//!
//! ## `dt` 只能做动画，**不能做长计时**
//!
//! `MAX_FRAME_DT` 的截断对动画是对的，但会让「用 `dt` 累加到 1.5 秒以上」的
//! 计时**系统性偏慢且随时间累积**（`docs/39-Iks基础层核对.md` §5.5 / §8.6）。
//! 自动翻页（1500 / 2500 / 300 ms）这类长计时必须用绝对时间：
//!
//! ```text
//! 动画（.rat alpha、打字机）  →  on_frame 的 dt 累加     （原版也是）
//! 长计时（自动翻页）          →  Deadline（墙钟绝对时间） （原版是 CMMTimer）
//! ```
//!
//! 所以本 crate 提供 [`Deadline`]：自带 `Instant` 时间源、`poll` 消费即清除，
//! 由调用方自己持有（**不需要**改 `on_frame` 的签名 —— 它返回的是
//! 「这一帧画什么」，计时状态本来就该归上层）。
//!
//! ```no_run
//! use std::time::Duration;
//! use rt_gfx::Deadline;
//!
//! // 每次显示一段正文时挂一个倒计时（原版 0x424DE8 的 SetTimerEvent）
//! let mut auto_page = Deadline::after(Duration::from_millis(1500));
//! // 每帧（on_frame 里）问一次；到期只返回一次 true，不会连推两页
//! if auto_page.poll(std::time::Instant::now()) {
//!     // 推进到下一段正文，然后重新武装
//!     auto_page.arm(Duration::from_millis(1500));
//! }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod clock;
pub mod input;
pub mod renderer;
pub mod window;

pub use clock::{AutoPageSpeed, AutoPageTimer, Deadline};
pub use input::{to_game_coords, InputEvent, Viewport};
pub use renderer::{RenderError, Renderer, TextureId, Vertex};
pub use window::{App, FrameFn, InputFn, SetupFn, SpriteDraw};

/// 原版画面的逻辑分辨率（`docs/11` §6 的矩形都对得上 640×480）。
pub const SCREEN_WIDTH: u32 = 640;
/// 逻辑高度
pub const SCREEN_HEIGHT: u32 = 480;
