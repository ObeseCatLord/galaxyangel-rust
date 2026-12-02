//! GA 初代 桌面壳 —— 阶段 1：headless 资源验证。
//!
//! 当前只做一件事：**证明「原始容器 → 解码 → 得到正确尺寸」这条链在
//! 一个真正的可执行程序里跑得通**，不涉及任何 GPU / 窗口。
//!
//! ```text
//! cargo run --offline -p desktop -- --headless
//! ```
//!
//! 阶段 2/3 会在这里加上 `rt-gfx` 渲染器与 winit 窗口，`--headless`
//! 必须始终可用（无 GPU / 无桌面的环境靠它验证）。

mod assets;

use std::process::ExitCode;

use assets::{AlphaStats, LoadError, LoadedTexture};

/// 阶段 1 的验收贴图：ADV 正文框（`docs/11` §6.2，实测 504×134 @ (122,341)）。
const TALK_WIN: &str = "pawwin.t32";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    // 目前只有 headless 一种模式；窗口模式在阶段 3 补上
    if args.iter().any(|a| a == "--headless") {
        return headless();
    }

    // 不带参数：阶段 3 之前先退回 headless，避免「什么都不做」
    eprintln!("提示：窗口模式尚未实现（阶段 3），先跑 --headless");
    headless()
}

fn print_help() {
    println!("GA 初代 桌面壳（阶段 1）");
    println!();
    println!("用法: desktop [选项]");
    println!();
    println!("  --headless   不开窗，加载 {TALK_WIN} 并打印尺寸与像素统计");
    println!("  -h, --help   显示本帮助");
    println!();
    println!("资源目录默认 D:\\ga\\Dat，可用环境变量 GA_DAT_DIR 覆盖。");
}

/// headless 模式：读容器 → 解码 → 打印尺寸与 alpha 统计。
fn headless() -> ExitCode {
    println!("=== GA 桌面壳 · headless 资源验证 ===");
    println!("资源目录: {}", fmt_hub::data_dir().display());
    println!();

    let texture = match assets::load_texture(TALK_WIN) {
        Ok(t) => t,
        Err(e) => {
            // 分门别类地给出可操作的提示，而不是一句 Debug
            match &e {
                LoadError::NotFound { dir, .. } => {
                    eprintln!("找不到 {TALK_WIN}：{}", e);
                    eprintln!("  检查目录是否存在，且里面有 gadat030/031/032/041/042.pak");
                    eprintln!("  当前目录: {}", dir.display());
                }
                LoadError::Chain(_) => eprintln!("加载失败：{e}"),
            }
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
    println!("屏幕占用  : x {}-{}, y {}-{}", h.pos_x, h.pos_x + h.width as i32,
        h.pos_y, h.pos_y + h.height as i32);
    println!();

    // 一行式摘要：阶段 1 的验收串，方便肉眼/grep 核对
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
}
