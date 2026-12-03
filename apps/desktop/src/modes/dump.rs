//! `--dump-window KEY`：把单个 UI 窗口导出成 PNG，用于离线分析像素分布。
//!
//! ```text
//! cargo run --offline -p desktop -- --dump-window BS_WIN
//! # 输出：target/window_dump/BS_WIN.png
//! ```
//!
//! 为什么需要：一张 T32 里可能画着多个逻辑部件（例如 `BS_WIN` 的右上角
//! 带着 `PREVIOUS MESSAGE` 标题）。要分别控制显示就得先知道各部件的确切矩形，
//! 而肉眼量截图不可靠。这个模式把原始像素导出来，再用脚本量。
//!
//! # 本模块负责
//!
//! * 按窗口键找到已解码的贴图
//! * 建目录、写 PNG、打印一行摘要
//!
//! # 本模块不负责
//!
//! * 解码与窗口表（[`crate::ui_layout`]）
//! * PNG 编码格式（`fmt-font` 的 `png` 子模块）
//! * 开窗（本模式**不开窗**，纯 CPU + 文件 IO）

use std::process::ExitCode;

use crate::modes::load_windows;
use crate::ui_layout::DrawOrder;

/// `--dump-window KEY`：把单个 UI 窗口导出成 PNG，用于离线分析像素分布。
///
/// 为什么需要：一张 T32 里可能画着多个逻辑部件（例如 `BS_WIN` 的右上角
/// 带着 `PREVIOUS MESSAGE` 标题）。要分别控制显示就得先知道各部件的确切矩形，
/// 而肉眼量截图不可靠。这个模式把原始像素导出来，再用脚本量。
pub(crate) fn dump_window(key: &str) -> ExitCode {
    let report = match load_windows(DrawOrder::Layered) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("加载 UI 窗口失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(w) = report.windows.iter().find(|w| w.key == key) else {
        eprintln!("没有窗口键 {key}。可用的：");
        for w in &report.windows {
            eprintln!("  {}", w.key);
        }
        return ExitCode::FAILURE;
    };

    let h = w.texture.header;
    let out_dir = std::path::Path::new("target/window_dump");
    if let Err(e) = std::fs::create_dir_all(out_dir) {
        eprintln!("建目录失败：{e}");
        return ExitCode::FAILURE;
    }
    let path = out_dir.join(format!("{key}.png"));
    if let Err(e) = fmt_font::png::write_rgba(
        &path,
        &w.texture.surface.pixels,
        w.texture.surface.width,
        w.texture.surface.height,
    ) {
        eprintln!("写 PNG 失败：{e}");
        return ExitCode::FAILURE;
    }
    println!(
        "已导出 {key}: {} ({}x{}) pos=({},{}) -> {}",
        w.texture.name,
        h.width,
        h.height,
        h.pos_x,
        h.pos_y,
        path.display()
    );
    ExitCode::SUCCESS
}
