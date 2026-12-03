//! 默认模式（无参数）：开一个 640×480 的窗，只画 `pawwin.t32`。
//!
//! ```text
//! cargo run --offline -p desktop
//! ```
//!
//! 这是**第一个能看到画面的路径**，也是阶段 3 的最小验证：容器 → 解码 →
//! 上传 GPU → 按 T32 头里的 `pos_x/pos_y` 贴到屏幕上。
//!
//! # 本模块负责
//!
//! * CPU 侧先解一张贴图（资源问题要在开窗前报出来）
//! * 开窗、在 `on_ready` 里上传、按头部坐标画一个 sprite
//!
//! # 本模块不负责
//!
//! * 10 窗口布局（[`crate::modes::ui`]）
//! * 脚本/台词（[`crate::modes::adv`]）
//! * 无 GPU 时的验证（[`crate::modes::headless`]）

use std::process::ExitCode;

use rt_gfx::window::SpriteDraw;
use rt_gfx::{App, Renderer, SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::assets;
use crate::modes::{report_load_error, TALK_WIN};

// ---------------------------------------------------------------------------
// 模式 2：窗口（阶段 3）
// ---------------------------------------------------------------------------

/// 窗口模式：开 640×480 的窗，把 `pawwin.t32` 按它自己头里的 `pos_x/pos_y` 画出来。
pub(crate) fn windowed() -> ExitCode {
    println!("=== GA 桌面壳 · 窗口模式 ===");
    println!("资源目录: {}", fmt_hub::data_dir().display());

    // 先在 CPU 侧把贴图解好：资源问题（文件缺失/损坏）应当在开窗之前就报出来，
    // 而不是等 GPU 初始化完再失败。
    let texture = match assets::load_texture(TALK_WIN) {
        Ok(t) => t,
        Err(e) => {
            report_load_error(&e, TALK_WIN);
            return ExitCode::FAILURE;
        }
    };

    let h = texture.header;
    println!(
        "已解码 {}: {}x{}, pos=({},{}), 容器 gadat{:03}.pak",
        texture.name, h.width, h.height, h.pos_x, h.pos_y, texture.pak
    );
    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");

    // 绘制位置**直接取 T32 头**（docs/14 §3），UI 层不重解也不猜
    let draw_x = h.pos_x as f32;
    let draw_y = h.pos_y as f32;

    let app = App::new(
        format!("GA — {}", texture.name),
        (SCREEN_WIDTH, SCREEN_HEIGHT),
    )
    .on_ready(Box::new(move |renderer: &mut Renderer| {
        // 这一步在 winit 的 resumed() 里执行：此刻才有 GPU 设备
        let id = renderer.upload(&texture.surface);
        println!(
            "已上传贴图到 GPU: 句柄 {:?}, {}x{}",
            id, texture.surface.width, texture.surface.height
        );
        vec![SpriteDraw::new(id, draw_x, draw_y)]
    }));

    match app.run() {
        Ok(()) => {
            println!("窗口已关闭。");
            ExitCode::SUCCESS
        }
        Err(e) => {
            // 开窗失败不等于资源出错：把两者区分开，并提示可以退回 headless
            eprintln!("窗口模式失败：{e}");
            eprintln!("  可以先用 `--headless` 验证资源链路：");
            eprintln!("  cargo run --offline -p desktop -- --headless");
            ExitCode::FAILURE
        }
    }
}
