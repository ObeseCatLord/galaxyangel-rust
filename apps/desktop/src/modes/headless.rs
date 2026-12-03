//! `--headless`（±`--ui`）：**不开窗**，只验「容器 → 解码 → 尺寸」这条链。
//!
//! ```text
//! cargo run --offline -p desktop -- --headless        # 只验 pawwin.t32
//! cargo run --offline -p desktop -- --headless --ui   # 验 10 个 ADV 窗口的矩形
//! ```
//!
//! `--headless` 必须始终可用：无 GPU / 无桌面会话 / CI 都靠它验证资源链路没坏。
//! 所以本模块**一行 GPU 代码都没有** —— 三层链路（表 → 资源名 → T32 头）
//! 与像素解码全在 CPU 侧。
//!
//! # 本模块负责
//!
//! * 打印资源目录、逐字段报告一张贴图（尺寸/位置/alpha/屏幕占用）
//! * `--ui` 时的 10 窗口清单、矩形核对、绘序对照与验收硬门
//!
//! # 本模块不负责
//!
//! * 开窗与 GPU 上传（那是 [`crate::modes::plain`] / [`crate::modes::ui`]）
//! * 表的解析与 T32 头解码（`fmt-tbl` / `fmt-image`，见 `docs/14` §2）

use std::process::ExitCode;

use assets::{AlphaStats, LoadedTexture};
use rt_gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::assets;
use crate::modes::{load_windows, report_load_error, TALK_WIN};
use crate::ui_layout::{self, DrawOrder};

// ---------------------------------------------------------------------------
// 模式 1：headless（阶段 1，验收基线）
// ---------------------------------------------------------------------------

/// headless 模式：读容器 → 解码 → 打印尺寸与 alpha 统计。
///
/// `ui` 为真时走完整的 10 窗口链路（`docs/11` §6），否则只验 `pawwin.t32`。
pub(crate) fn headless(ui: bool, order: DrawOrder) -> ExitCode {
    println!("=== GA 桌面壳 · headless 资源验证 ===");
    println!("资源目录: {}", fmt_hub::data_dir().display());
    println!();

    if ui {
        return headless_ui(order);
    }

    let texture = match assets::load_texture(TALK_WIN) {
        Ok(t) => t,
        Err(e) => {
            report_load_error(&e, TALK_WIN);
            return ExitCode::FAILURE;
        }
    };

    report(&texture);
    ExitCode::SUCCESS
}

/// 把一张贴图的全部可核对信息打出来。
fn report(t: &LoadedTexture) {
    let h = t.header;
    let stats = AlphaStats::of(&t.surface);

    // 头部字段来自 fmt-image，这里一个字节偏移都没重算
    println!("贴图      : {}", t.name);
    println!("容器      : gadat{:03}.pak", t.pak);
    println!("类型      : {}", assets::kind_label(h.kind));
    println!("尺寸      : {}x{}", h.width, h.height);
    println!("位置      : pos=({},{})", h.pos_x, h.pos_y);
    println!(
        "状态/优先级: status={}, priority={}, parts={}",
        h.status, h.priority, h.parts
    );
    println!(
        "画布      : {}x{} ({} 字节 RGBA8)",
        t.surface.width,
        t.surface.height,
        t.surface.pixels.len()
    );
    println!(
        "alpha     : 透明 {}, 半透明 {}, 不透明 {}",
        stats.transparent, stats.partial, stats.opaque
    );
    println!(
        "屏幕占用  : x {}-{}, y {}-{}",
        h.pos_x,
        h.pos_x + h.width as i32,
        h.pos_y,
        h.pos_y + h.height as i32
    );
    println!();

    // 一行式摘要：验收串，方便肉眼/grep 核对
    println!(
        "{}: {}x{}, pos=({},{}), 非透明像素 {:.1}%",
        t.name,
        h.width,
        h.height,
        h.pos_x,
        h.pos_y,
        stats.visible_percent()
    );
}

// ---------------------------------------------------------------------------
// 模式 1b：headless + UI（阶段 M3 线 A 验收）
// ---------------------------------------------------------------------------

/// headless 版 UI 验证：把 10 个窗口的实际矩形全打出来，并逐一核对期望值。
///
/// 这里**不开 GPU**：三层链路（表 → 资源名 → T32 头）与像素解码都在 CPU 侧，
/// 所以无 GPU / 无桌面会话也能验收。
fn headless_ui(order: DrawOrder) -> ExitCode {
    let dir = fmt_hub::data_dir();

    // 第一、二层单独先跑一遍：链路在哪一层断的，一眼就能看出来
    match ui_layout::resolve_chain(&dir) {
        Ok(list) => {
            println!("--- 三层链路（第 1、2 层：表 → 资源名）---");
            for r in &list {
                let pak = r
                    .pak
                    .map(|p| format!("gadat{p:03}.pak"))
                    .unwrap_or_else(|| "（PATH 缺失，退回扫描）".to_owned());
                if r.file.is_empty() {
                    println!("{:<10} ← （键缺失）", r.key);
                } else {
                    println!("{:<10} ← {:<9} {} + {}", r.key, r.table, pak, r.file);
                }
            }
            println!();
        }
        Err(e) => {
            eprintln!("链路在 IIDX 层中断：{e}");
            return ExitCode::FAILURE;
        }
    }

    let report = match load_windows(order) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("加载 UI 窗口失败：{e}");
            return ExitCode::FAILURE;
        }
    };

    println!("--- 10 个 ADV 窗口（第 3 层：T32 头里的矩形）---");
    println!(
        "{:<10} {:<9} {:<12} {:>5} {:>5} {:>5} {:>5}  {:<18} 核对",
        "键", "出处", "资源", "posX", "posY", "W", "H", "屏幕占用"
    );

    let mut matched = 0usize;
    let mut mismatched: Vec<String> = Vec::new();
    let mut overflows: Vec<String> = Vec::new();

    for w in &report.windows {
        let h = w.texture.header;
        let (x0, y0, x1, y1) = (
            h.pos_x,
            h.pos_y,
            h.pos_x + h.width as i32,
            h.pos_y + h.height as i32,
        );

        // 与 docs/11 §6.2 的实测值逐字段比对
        let verdict = match ui_layout::expected_rect(&w.key) {
            Some(want) if want == (h.pos_x, h.pos_y, h.width, h.height) => {
                matched += 1;
                "  ✅ 与实测一致"
            }
            Some(want) => {
                // 不符就是链路出问题了（键指到了别的资源，或头读错了偏移），
                // 直接记下来，别让后面「看起来能跑」掩盖它
                eprintln!(
                    "❌ {} 矩形不符：实际 ({},{},{},{}), 期望 ({},{},{},{})",
                    w.key, h.pos_x, h.pos_y, h.width, h.height, want.0, want.1, want.2, want.3
                );
                mismatched.push(w.key.clone());
                "  ❌ 与实测不符"
            }
            None => "  ← 无期望值",
        };

        // 出屏不会 panic，只是画不出来，所以单独记下来
        if !(x0 >= 0 && y0 >= 0 && x1 <= SCREEN_WIDTH as i32 && y1 <= SCREEN_HEIGHT as i32) {
            overflows.push(w.key.clone());
        }

        println!(
            "{:<10} {:<9} {:<12} {:>5} {:>5} {:>5} {:>5}  x {}-{}, y {}-{}{}",
            w.key,
            w.table,
            w.texture.name,
            h.pos_x,
            h.pos_y,
            h.width,
            h.height,
            x0,
            x1,
            y0,
            y1,
            verdict
        );
        println!(
            "           priority={}, parts={}, 容器 gadat{:03}.pak",
            h.priority, h.parts, w.texture.pak
        );
    }

    println!();
    if report.missing.is_empty() {
        println!("窗口缺失：无");
    } else {
        println!("窗口缺失（已跳过，未 panic）：");
        for m in &report.missing {
            println!("  {}: {}", m.key, m.reason);
        }
    }

    println!();
    println!(
        "绘序（后 → 前，实际采用）：{}",
        report
            .windows
            .iter()
            .map(|w| w.key.as_str())
            .collect::<Vec<_>>()
            .join(" → ")
    );
    // 附上「如果直接用 Header.priority」会得到什么，方便核实为什么不采用
    println!(
        "绘序（后 → 前，仅按 priority）：{}",
        ui_layout::priority_order(
            report
                .windows
                .iter()
                .map(|w| (w.key.as_str(), w.texture.header.priority))
        )
        .join(" → ")
    );
    println!(
        "  ↑ priority 最大的两个（BS_WIN / TELOP_WIN，6400）是 523×454 与 519×329 的模态大窗，"
    );
    println!("    直接按它排会把其余 8 个窗口完全盖住，所以改用 docs/16 §2 的顺序。");
    println!(
        "合计：加载 {} / 10，矩形吻合 {}，其中超出 640×480 的 {} 个",
        report.windows.len(),
        matched,
        overflows.len()
    );
    println!();

    // 验收硬门：至少 8 个吻合
    if !mismatched.is_empty() {
        eprintln!(
            "❌ 有 {} 个窗口矩形与实测不符：{}",
            mismatched.len(),
            mismatched.join(", ")
        );
        return ExitCode::FAILURE;
    }
    if matched < 8 {
        eprintln!("❌ 矩形吻合的窗口只有 {matched}/10，要求至少 8 个");
        return ExitCode::FAILURE;
    }
    if !overflows.is_empty() {
        eprintln!("⚠ 超出 640×480 画面的窗口：{}", overflows.join(", "));
    }

    println!("✅ headless UI 验收通过：{matched}/10 个窗口矩形与 docs/11 §6.2 一致");
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// 测试：本模块是「资源链路验收」的归属地，所以阶段 1 的验收断言都在这里
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::LoadError;

    /// 验收：`pawwin.t32` 必须解成 504×134、pos=(122,341)。
    ///
    /// 数据目录不存在时跳过（不制造假失败），与 fmt-hub/fmt-image 的既有约定一致。
    #[test]
    fn pawwin_decodes_to_504x134() {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat032.pak").is_file() {
            return;
        }

        let t = assets::load_texture_from(&dir, TALK_WIN).expect("pawwin.t32 应当可加载");

        assert_eq!(t.header.width, 504, "宽度应为 504");
        assert_eq!(t.header.height, 134, "高度应为 134");
        assert_eq!(t.header.pos_x, 122, "pos_x 应为 122");
        assert_eq!(t.header.pos_y, 341, "pos_y 应为 341");

        // 表面像素必须与头部一致
        assert_eq!(t.surface.width, 504);
        assert_eq!(t.surface.height, 134);
        assert_eq!(t.surface.pixels.len(), 504 * 134 * 4);

        // 正文框不可能全是透明——那样渲染出来就是一片空白
        let stats = AlphaStats::of(&t.surface);
        assert_eq!(stats.total, 504 * 134);
        assert!(
            stats.visible_percent() > 10.0,
            "非透明像素占比应大于 10%，实际 {:.1}%",
            stats.visible_percent()
        );
    }

    /// 矩形必须落在 640×480 画面内（超出就说明位置读错了）。
    #[test]
    fn talk_window_fits_screen() {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat032.pak").is_file() {
            return;
        }
        let t = assets::load_texture_from(&dir, TALK_WIN).expect("pawwin.t32 应当可加载");
        let h = t.header;

        assert!(h.pos_x >= 0 && h.pos_y >= 0, "位置不应为负");
        assert!(
            h.pos_x as u32 + h.width <= SCREEN_WIDTH,
            "右边界 {} 超出 {}",
            h.pos_x as u32 + h.width,
            SCREEN_WIDTH
        );
        assert!(
            h.pos_y as u32 + h.height <= SCREEN_HEIGHT,
            "下边界 {} 超出 {}",
            h.pos_y as u32 + h.height,
            SCREEN_HEIGHT
        );
    }

    /// 找不到资源时必须报 `NotFound`，而不是 panic。
    #[test]
    fn missing_texture_is_an_error() {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat032.pak").is_file() {
            return;
        }
        let err = assets::load_texture_from(&dir, "no_such_tex_xyz.t32")
            .expect_err("不存在的资源应当报错");
        assert!(matches!(err, LoadError::NotFound { .. }), "实际: {err}");
    }

    /// alpha 统计的边界：预算好的小画布。
    #[test]
    fn alpha_stats_counts_correctly() {
        let surface = fmt_image::Surface {
            width: 2,
            height: 2,
            // 2×2：全透明 / 半透明 / 全不透明 / 全不透明
            pixels: vec![
                0, 0, 0, 0, //
                1, 2, 3, 128, //
                4, 5, 6, 255, //
                7, 8, 9, 255,
            ],
        };
        let s = AlphaStats::of(&surface);
        assert_eq!(s.total, 4);
        assert_eq!(s.transparent, 1);
        assert_eq!(s.partial, 1);
        assert_eq!(s.opaque, 2);
        assert!((s.visible_percent() - 75.0).abs() < 1e-9);
    }

    /// 空画布不能除零。
    #[test]
    fn empty_surface_is_zero_percent() {
        let surface = fmt_image::Surface {
            width: 0,
            height: 0,
            pixels: Vec::new(),
        };
        assert_eq!(AlphaStats::of(&surface).visible_percent(), 0.0);
    }

    /// 版式朝向自检：正文框应当「上窄下宽」——顶部是名牌那一行，
    /// 下半部才是对话框主体。如果渲染时 Y 翻了，这条会失败。
    ///
    /// 依据：`docs/11` §6.2 的 TALK_WIN 是正文框，实测截图里
    /// 绿色名牌在上、蓝色主体在下。
    #[test]
    fn talk_window_is_top_name_bottom_body() {
        let dir = fmt_hub::data_dir();
        if !dir.join("gadat032.pak").is_file() {
            return;
        }
        let t = assets::load_texture_from(&dir, TALK_WIN).expect("pawwin.t32 应当可加载");
        let s = &t.surface;

        // 逐行统计不透明像素宽度，取上半与下半的平均值
        let mut ink = vec![0usize; s.height as usize];
        for y in 0..s.height {
            let row = s.row(y).expect("行应当存在");
            ink[y as usize] = row.chunks_exact(4).filter(|p| p[3] > 0).count();
        }

        let half = ink.len() / 2;
        let top_avg: f64 = ink[..half].iter().sum::<usize>() as f64 / half as f64;
        let bot_avg: f64 = ink[half..].iter().sum::<usize>() as f64 / (ink.len() - half) as f64;

        assert!(
            top_avg > 0.0 && bot_avg > 0.0,
            "上下半都应有内容，实际 top={top_avg:.1} bot={bot_avg:.1}"
        );
        // 下半部（正文）应当明显比上半部（名牌）宽
        assert!(
            bot_avg > top_avg,
            "正文框应当下宽上窄，实际 top={top_avg:.1} bot={bot_avg:.1}"
        );
    }
}
