//! `--adv`（±`--script` / `--mode`）：**真 UI + 真脚本 + 真台词**（M3 整合模式）。
//!
//! ```text
//! cargo run --offline -p desktop -- --adv
//! cargo run --offline -p desktop -- --adv --script 3218027A
//! cargo run --offline -p desktop -- --adv --mode shipwalk
//! ```
//!
//! 这条路径把三根线拧在一起：`scn-parser` 解脚本 → `adv_driver` 逐句推进
//! → `fmt-font` 把台词画成 RGBA8 文字层，叠在 10 个 ADV 窗口之上。
//!
//! # 本模块负责
//!
//! * 按 hash 取脚本、挑一份「能跑」的脚本、驱动首屏台词
//! * 按 [`GameMode`] 选常驻窗口，把文字层画在最上层
//!
//! # 本模块不负责
//!
//! * 虚拟机语义（`rt-vm`）与脚本字节格式（`scn-parser`）
//! * 字形栅格化（`fmt-font`）、窗口表与矩形（[`crate::ui_layout`]）
//! * 哪种模式该显示哪些窗口的**最终**结论 —— 见 [`GameMode::ambient_windows`]
//!   里那条 `TODO(lead)`

use std::process::ExitCode;

use rt_gfx::window::SpriteDraw;
use rt_gfx::{App, Renderer, SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::adv_driver;
use crate::adv_text::{self, GameMode};
use crate::assets_source;
use crate::modes::load_windows;
use crate::ui_layout::{self, DrawOrder};

/// 在容器里按 hash 找一份 `.scn` 并解析。
///
/// 走 [`assets_source::Assets`] 而不是直接 `HubArchive::open`，
/// 这样将来插 mod 覆盖层时这里不用改（`docs/23-可维护性与扩展性.md` §5）。
fn load_script_by_hash(hash: u32) -> Result<scn_parser::Script, String> {
    let assets = assets_source::Assets::open_default()?;
    let bytes = assets.read_hash(hash)?;
    scn_parser::parse_bytes(&bytes).map_err(|e| format!("解析失败：{e}"))
}

/// 从容器里挑一份"能跑"的脚本：优先用 `--script`，否则挑第一个有对话的。
fn pick_script(want: Option<&str>) -> Result<(u32, scn_parser::Script), String> {
    if let Some(h) = want {
        let hash = u32::from_str_radix(h.trim_start_matches("0x").trim_start_matches("0X"), 16)
            .map_err(|_| format!("无效的 hash：{h}"))?;
        let s = load_script_by_hash(hash)?;
        return Ok((hash, s));
    }
    // 没有指定就从一份已知能跑的脚本开始（`crates/rt-vm/examples/trace.rs` 的默认值）
    const FALLBACK: u32 = 0x3218_027A;
    let s = load_script_by_hash(FALLBACK)?;
    Ok((FALLBACK, s))
}

/// `--adv` 模式：真 UI + 真脚本 + 真台词。
pub(crate) fn windowed_adv(script: Option<&str>, mode: GameMode) -> ExitCode {
    println!("=== GA 桌面壳 · ADV 实景（M3 整合）===");
    println!("资源目录: {}", fmt_hub::data_dir().display());
    println!(
        "模式: {}（{} 个常驻窗口）",
        mode.as_str(),
        mode.ambient_windows().len()
    );

    // 1) 脚本
    let (hash, parsed) = match pick_script(script) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("加载脚本失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut driver = adv_driver::AdvDriver::new(parsed);
    if let Err(e) = driver.start_first() {
        eprintln!("启动脚本失败：{e}");
        return ExitCode::FAILURE;
    }
    println!("脚本 hash: {hash:08X}，场景数 {}", driver.scene_ids().len());

    // 2) 先跑一句，把首屏台词拿到手
    match driver.advance() {
        Ok(adv) => println!("首屏：{adv:?}"),
        Err(e) => {
            eprintln!("推进失败：{e}");
            return ExitCode::FAILURE;
        }
    }
    let st = driver.state();
    println!(
        "  说话人 {:?}，{} 行台词，立绘 {:?}",
        st.speaker,
        st.lines.len(),
        st.face_id
    );
    for (i, line) in st.lines.iter().enumerate() {
        println!("  [{i}] {line}");
    }

    // 3) UI 窗口（CPU 侧解码）
    let report = match load_windows(DrawOrder::Layered) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("加载 UI 窗口失败：{e}");
            return ExitCode::FAILURE;
        }
    };
    println!(
        "UI 窗口 {} 个，吻合 {} 个",
        report.windows.len(),
        report.matched()
    );

    // 4) 字体（CPU 侧，失败就只画 UI）
    let font = match fmt_font::font::find_heiti() {
        Some(path) => match fmt_font::SystemFont::load(&path, fmt_font::BODY_CELL_HEIGHT) {
            Ok(f) => {
                println!("字体: {}", path.display());
                Some(f)
            }
            Err(e) => {
                eprintln!("字体加载失败（将只显示 UI）：{e}");
                None
            }
        },
        None => {
            eprintln!("找不到系统黑体（将只显示 UI）");
            None
        }
    };

    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");

    // 5) 上传：UI 窗口 + 一张文字层
    let mut pending = Some((report, font));
    let app = App::new("GA — ADV 实景", (SCREEN_WIDTH, SCREEN_HEIGHT)).on_ready(Box::new(
        move |renderer: &mut Renderer| {
            let Some((report, font)) = pending.take() else {
                return Vec::new();
            };
            let mut layout = ui_layout::UiLayout::from_report(report, renderer);
            // 按游戏模式选择常驻窗口（docs/21）。模态窗（BS_WIN/TELOP_WIN/ITEM_WIN/SEL_WIN*）
            // 遮住大半个屏幕，只在特定操作时弹出，不该常驻。
            let mut hidden = Vec::new();
            for w in &layout.windows {
                if !mode.shows(&w.key) {
                    hidden.push(w.key.clone());
                }
            }
            for key in &hidden {
                layout.set_visible(key, false);
            }
            // 注：`BS_WIN`（`pabwin.t32`）是 backlog 大窗，右上角的
            // `PREVIOUS MESSAGE` 是**这个窗的标题装饰**，不是常驻 HUD。
            // 曾经误把它当场景名框放出来 —— 那是错的，恢复为随窗隐藏。
            // 真正的场景名框是 `PLACE_WIN`（`papwin.t32`），已在
            // `GameMode::ambient_windows` 里按模式列出。
            println!("  常驻窗口: {}", mode.ambient_windows().join(" / "));
            let mut sprites = layout.sprites();

            // 文字层：画在所有窗口最上层
            if let Some(font) = font {
                let state = driver.state().clone();
                let canvas = adv_text::render_adv_layer(&font, &state);
                let surf = fmt_image::Surface {
                    width: canvas.width,
                    height: canvas.height,
                    pixels: canvas.pixels,
                };
                let tex = renderer.upload(&surf);
                sprites.push(SpriteDraw::new(tex, 0.0, 0.0));
                println!("文字层已上传（{} 行台词）", state.lines.len());
            } else {
                println!("无字体，跳过文字层");
            }
            sprites
        },
    ));

    match app.run() {
        Ok(()) => {
            println!("窗口已关闭。");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("窗口模式失败：{e}");
            ExitCode::FAILURE
        }
    }
}
