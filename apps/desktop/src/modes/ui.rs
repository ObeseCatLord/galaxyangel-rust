//! `--ui`：开窗，把 `docs/11` §6.2 的 10 个 ADV 窗口**全部**画出来。
//!
//! ```text
//! cargo run --offline -p desktop -- --ui
//! cargo run --offline -p desktop -- --ui --hide BS_WIN      # 临时藏几个窗便于对照
//! cargo run --offline -p desktop -- --ui --by-priority      # 按 T32 头的 priority 排（用于对照）
//! ```
//!
//! 默认全可见（便于验证布局），按 `docs/16` §2 的固定层次排；
//! `--hide` 里的键会被临时藏起来，便于单独看某个窗。
//!
//! # 本模块负责
//!
//! * 开窗前的 CPU 侧解码与逐窗口清单打印
//! * `on_ready` 里上传贴图、应用 `--hide`、报告绘序
//!
//! # 本模块不负责
//!
//! * 10 个窗口的键/矩形/层次表本身（[`crate::ui_layout`]）
//! * 不开窗的矩形核对（[`crate::modes::headless`]）
//! * 文字层与脚本（[`crate::modes::adv`]）

use std::process::ExitCode;

use rt_gfx::{App, Renderer, SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::modes::load_windows;
use crate::ui_layout::{self, DrawOrder};

// ---------------------------------------------------------------------------
// 模式 2b：窗口 + 全部 10 个 UI 窗口（M3 线 A）
// ---------------------------------------------------------------------------

/// 窗口模式：开 640×480 的窗，按 `docs/11` §6.2 把 10 个 ADV 窗口全画出来。
///
/// 全部可见（便于验证布局），按 `Header.priority` 排序绘制。
/// `hide` 里的键会被临时藏起来，便于单独看某个窗。
pub(crate) fn windowed_ui(hide: &[String], order: DrawOrder) -> ExitCode {
    println!("=== GA 桌面壳 · ADV 界面（10 窗口）===");
    println!("资源目录: {}", fmt_hub::data_dir().display());

    // CPU 侧先解码：资源问题要在开窗之前报出来，而不是等 GPU 起来再失败
    let report = match load_windows(order) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("加载 UI 窗口失败：{e}");
            eprintln!("  可以先用 `--headless --ui` 看链路在哪一层断：");
            eprintln!("  cargo run --offline -p desktop -- --headless --ui");
            return ExitCode::FAILURE;
        }
    };

    let loaded = report.windows.len();
    for w in &report.windows {
        let h = w.texture.header;
        let ok = ui_layout::expected_rect(&w.key) == Some((h.pos_x, h.pos_y, h.width, h.height));
        println!(
            "  {:<10} {} ({},{},{},{}) priority={}{}",
            w.key,
            w.texture.name,
            h.pos_x,
            h.pos_y,
            h.width,
            h.height,
            h.priority,
            if ok { "" } else { "  ← 与实测不符" }
        );
    }
    for m in &report.missing {
        eprintln!("  跳过 {}: {}", m.key, m.reason);
    }
    println!(
        "共 {} 个窗口，吻合 {} 个，缺 {} 个",
        loaded,
        report.matched(),
        report.missing.len()
    );
    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");

    // 一个窗口都加载不上就没必要开窗了
    if loaded == 0 {
        eprintln!("没有任何窗口加载成功，不开窗。");
        return ExitCode::FAILURE;
    }

    // 贴图必须在 on_ready 里上传（此刻才有 GPU），所以把已解码的资源移进闭包。
    // `SetupFn` 是 `FnMut`（resumed 可能多次调用），不能按值移出捕获变量，
    // 因此用 `Option::take` 在第一次就绪时取走。
    let hide = hide.to_vec();
    let mut pending = Some(report);
    let app = App::new(
        format!("GA — ADV 界面（{loaded} 窗口）"),
        (SCREEN_WIDTH, SCREEN_HEIGHT),
    )
    .on_ready(Box::new(move |renderer: &mut Renderer| {
        // 第二次 resumed 时已经没有东西可上传了，返回上一帧的绘制列表由 App 保留
        let Some(report) = pending.take() else {
            return Vec::new();
        };
        let mut layout = ui_layout::UiLayout::from_report(report, renderer);

        for key in &hide {
            if !layout.set_visible(key, false) {
                eprintln!("  警告：--hide {key} 对应的窗口没加载，忽略");
            }
        }
        for m in &layout.missing {
            eprintln!("  跳过 {}: {}", m.key, m.reason);
        }
        for w in &layout.windows {
            if !w.fits_screen(SCREEN_WIDTH, SCREEN_HEIGHT) {
                let (x0, y0, x1, y1) = w.bounds();
                eprintln!(
                    "  ⚠ {} 超出画面：x {x0}-{x1}, y {y0}-{y1}（部分内容看不到）",
                    w.key
                );
            }
        }

        println!(
            "已上传 {} 张窗口贴图到 GPU，当前可见 {} 个，绘序（后 → 前）：{}",
            layout.windows.len(),
            layout.visible_count(),
            layout
                .windows
                .iter()
                .filter(|w| w.visible)
                .map(|w| w.key.as_str())
                .collect::<Vec<_>>()
                .join(" → ")
        );
        // rt-gfx 的 SpriteDraw 只有位置，尺寸取贴图自身大小 —— 正好等于 T32 头的 W/H
        layout.sprites()
    }));

    match app.run() {
        Ok(()) => {
            println!("窗口已关闭。");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("窗口模式失败：{e}");
            eprintln!("  可以先用 headless 验证资源链路：");
            eprintln!("  cargo run --offline -p desktop -- --headless --ui");
            ExitCode::FAILURE
        }
    }
}
