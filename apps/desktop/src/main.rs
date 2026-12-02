//! GA 初代 桌面壳 —— **第一个能看到画面的 Windows 程序**。
//!
//! 两种模式：
//!
//! ```text
//! cargo run --offline -p desktop              # 开窗，画 pawwin.t32
//! cargo run --offline -p desktop -- --headless # 不开窗，只打印尺寸与像素统计
//! ```
//!
//! `--headless` 必须始终可用：无 GPU / 无桌面会话 / CI 都靠它验证
//! 「容器 → 解码 → 尺寸」这条链没坏。
//!
//! # 分工（`docs/14-模块职责边界.md` §2）
//!
//! * 容器、分卷、Z0 → `fmt-hub`
//! * 文件名哈希 → `nametable`
//! * T32 头（含 `pos_x/pos_y/W/H`）与像素 → `fmt-image`，**本文件不重解**
//! * 窗口与 GPU → `rt-gfx`
//!
//! 这里只做编排与命令行解析。

mod assets;

use std::process::ExitCode;

use assets::{AlphaStats, LoadError, LoadedTexture};
use rt_gfx::window::SpriteDraw;
use rt_gfx::{App, Renderer, SCREEN_HEIGHT, SCREEN_WIDTH};

/// 阶段 1/3 的验收贴图：ADV 正文框（`docs/11` §6.2，实测 504×134 @ (122,341)）。
const TALK_WIN: &str = "pawwin.t32";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|a| a == "--headless") {
        return headless();
    }

    windowed()
}

fn print_help() {
    println!("GA 初代 桌面壳");
    println!();
    println!("用法: desktop [选项]");
    println!();
    println!("  (无参数)     开 {SCREEN_WIDTH}x{SCREEN_HEIGHT} 窗口，绘制 {TALK_WIN}");
    println!("  --headless   不开窗，加载 {TALK_WIN} 并打印尺寸与像素统计");
    println!("  -h, --help   显示本帮助");
    println!();
    println!("窗口模式下按 Esc 退出。");
    println!("资源目录默认 D:\\ga\\Dat，可用环境变量 GA_DAT_DIR 覆盖。");
}

// ---------------------------------------------------------------------------
// 模式 1：headless（阶段 1，验收基线）
// ---------------------------------------------------------------------------

/// headless 模式：读容器 → 解码 → 打印尺寸与 alpha 统计。
fn headless() -> ExitCode {
    println!("=== GA 桌面壳 · headless 资源验证 ===");
    println!("资源目录: {}", fmt_hub::data_dir().display());
    println!();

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

/// 加载失败时给出可操作的提示，而不是一句 Debug。
fn report_load_error(e: &LoadError, name: &str) {
    match e {
        LoadError::NotFound { dir, .. } => {
            eprintln!("找不到 {name}：{e}");
            eprintln!("  检查目录是否存在，且里面有 gadat030/031/032/041/042.pak");
            eprintln!("  当前目录: {}", dir.display());
        }
        LoadError::Chain(_) => eprintln!("加载失败：{e}"),
    }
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
// 模式 2：窗口（阶段 3）
// ---------------------------------------------------------------------------

/// 窗口模式：开 640×480 的窗，把 `pawwin.t32` 按它自己头里的 `pos_x/pos_y` 画出来。
fn windowed() -> ExitCode {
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

#[cfg(test)]
mod tests {
    use super::*;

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
