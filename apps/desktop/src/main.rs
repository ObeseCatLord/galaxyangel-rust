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

mod adv_driver;
mod adv_text;
mod assets;
mod ui_layout;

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

    // `--ui` 只改变「画什么」，不改变「开不开窗」：
    // `--headless --ui` 打印 10 个窗口的矩形，`--ui` 单独用则开窗画全部窗口。
    let ui = args.iter().any(|a| a == "--ui");
    // `--hide KEY` 可重复：默认全显示（便于验证布局），临时藏几个窗便于对照截图。
    let hide: Vec<String> = args
        .iter()
        .zip(args.iter().skip(1))
        .filter(|(a, _)| a.as_str() == "--hide")
        .map(|(_, key)| key.clone())
        .collect();
    // 默认按 docs/16 §2 的固定层次画；加 `--by-priority` 改成按 T32 头的 priority，
    // 用来亲眼确认「priority 排序会互相遮挡」这个实测结论。
    let order = if args.iter().any(|a| a == "--by-priority") {
        ui_layout::DrawOrder::Priority
    } else {
        ui_layout::DrawOrder::Layered
    };

    if args.iter().any(|a| a == "--headless") {
        return headless(ui, order);
    }

    // `--dump-window KEY`：把单个窗口导出成 PNG（调试用，不开窗）
    if let Some(idx) = args.iter().position(|a| a == "--dump-window") {
        let key = match args.get(idx + 1) {
            Some(k) => k.clone(),
            None => {
                eprintln!("--dump-window 需要一个窗口键，例如 BS_WIN");
                return ExitCode::FAILURE;
            }
        };
        return dump_window(&key);
    }

    // `--adv`：跑真脚本，显示真台词（M3 整合模式）
    if args.iter().any(|a| a == "--adv") {
        let script = args
            .iter()
            .position(|a| a == "--script")
            .and_then(|i| args.get(i + 1))
            .cloned();
        // `--mode story|shipwalk`：游戏有四个模式（docs/21），默认剧情
        let mode = args
            .iter()
            .position(|a| a == "--mode")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| adv_text::GameMode::parse(s))
            .unwrap_or_default();
        return windowed_adv(script.as_deref(), mode);
    }

    if ui {
        windowed_ui(&hide, order)
    } else {
        windowed()
    }
}

fn print_help() {
    println!("GA 初代 桌面壳");
    println!();
    println!("用法: desktop [选项]");
    println!();
    println!("  (无参数)       开 {SCREEN_WIDTH}x{SCREEN_HEIGHT} 窗口，绘制 {TALK_WIN}");
    println!("  --ui           开窗，按 docs/11 §6.2 绘制全部 10 个 ADV 窗口");
    println!("  --hide KEY     配合 --ui：隐藏某个窗口（可重复），例如 --hide BS_WIN");
    println!("  --by-priority  配合 --ui：按 T32 头的 priority 排序绘制（会互相遮挡，仅作对照）");
    println!("  --headless     不开窗，加载 {TALK_WIN} 并打印尺寸与像素统计");
    println!("  --headless --ui");
    println!("                 不开窗，加载全部 10 个窗口并打印实际矩形（含断言核对）");
    println!("  --adv          开窗，跑真脚本并显示真台词（M3 整合模式）");
    println!("  --adv --script HASH");
    println!("                 指定脚本的容器 hash（十六进制）；默认取一份已知的");
    println!("  --adv --mode story|shipwalk|battle|cutscene");
    println!("                 游戏模式（默认 story）。不同模式显示不同的 UI 窗口集。");
    println!("                 story   = 对话框 + 立绘框");
    println!("                 shipwalk = 再加地点/时间 HUD（舰内游走）");
    println!("  -h, --help     显示本帮助");
    println!();
    println!("窗口模式下按 Esc 退出。");
    println!("资源目录默认 D:\\ga\\Dat，可用环境变量 GA_DAT_DIR 覆盖。");
}

// ---------------------------------------------------------------------------
// 模式 1：headless（阶段 1，验收基线）
// ---------------------------------------------------------------------------

/// headless 模式：读容器 → 解码 → 打印尺寸与 alpha 统计。
///
/// `ui` 为真时走完整的 10 窗口链路（`docs/11` §6），否则只验 `pawwin.t32`。
fn headless(ui: bool, order: ui_layout::DrawOrder) -> ExitCode {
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
// 模式 1b：headless + UI（阶段 M3 线 A 验收）
// ---------------------------------------------------------------------------

/// headless 版 UI 验证：把 10 个窗口的实际矩形全打出来，并逐一核对期望值。
///
/// 这里**不开 GPU**：三层链路（表 → 资源名 → T32 头）与像素解码都在 CPU 侧，
/// 所以无 GPU / 无桌面会话也能验收。
fn headless_ui(order: ui_layout::DrawOrder) -> ExitCode {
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

// ---------------------------------------------------------------------------
// 模式 2b：窗口 + 全部 10 个 UI 窗口（M3 线 A）
// ---------------------------------------------------------------------------

/// 按绘制策略取窗口清单。
///
/// `Layered` 走 [`ui_layout::decode_windows`]（最常用那条入口），
/// `Priority` 才走带参数的版本，这样默认路径不会因为多一个参数而绕开公开 API。
fn load_windows(
    order: ui_layout::DrawOrder,
) -> Result<ui_layout::UiLoadReport, ui_layout::UiError> {
    let dir = fmt_hub::data_dir();
    match order {
        ui_layout::DrawOrder::Layered => ui_layout::decode_windows(&dir),
        ui_layout::DrawOrder::Priority => ui_layout::decode_windows_ordered(&dir, order),
    }
}

/// 窗口模式：开 640×480 的窗，按 `docs/11` §6.2 把 10 个 ADV 窗口全画出来。
///
/// 全部可见（便于验证布局），按 `Header.priority` 排序绘制。
/// `hide` 里的键会被临时藏起来，便于单独看某个窗。
fn windowed_ui(hide: &[String], order: ui_layout::DrawOrder) -> ExitCode {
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

/// `--dump-window KEY`：把单个 UI 窗口导出成 PNG，用于离线分析像素分布。
///
/// 为什么需要：一张 T32 里可能画着多个逻辑部件（例如 `BS_WIN` 的右上角
/// 带着 `PREVIOUS MESSAGE` 标题）。要分别控制显示就得先知道各部件的确切矩形，
/// 而肉眼量截图不可靠。这个模式把原始像素导出来，再用脚本量。
fn dump_window(key: &str) -> ExitCode {
    let report = match load_windows(ui_layout::DrawOrder::Layered) {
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

fn load_script_by_hash(hash: u32) -> Result<scn_parser::Script, String> {
    use std::io::Read;
    let dir = fmt_hub::data_dir();
    let archive =
        fmt_hub::HubArchive::open(&dir, 1).map_err(|e| format!("打开 gadat001 失败：{e}"))?;
    let entry = archive
        .entries()
        .iter()
        .find(|e| e.hash == hash)
        .ok_or_else(|| format!("容器里没有 hash {hash:08X}"))?;
    let mut reader = archive
        .open_reader(entry)
        .map_err(|e| format!("open_reader 失败：{e}"))?;
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|e| format!("读取失败：{e}"))?;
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
fn windowed_adv(script: Option<&str>, mode: adv_text::GameMode) -> ExitCode {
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
    let report = match load_windows(ui_layout::DrawOrder::Layered) {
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
            // `BS_WIN` 是特例：底板不该常驻（会糊住画面），但它右上角烧着
            // `PREVIOUS MESSAGE` 标题 —— 那个是 ADV 界面的一部分。
            // 所以显示它，但只裁剪出标题那一块（矩形由像素量出来，见 adv_text）。
            // TODO(lead): 这是"从像素反推"的临时办法。正确做法是在 IDA 里确认
            // 原版是否有独立的 PREVIOUS MESSAGE 对象。见 docs/22-UI分层细化.md §2。
            if layout.set_visible("BS_WIN", true) {
                layout.set_clip("BS_WIN", Some(adv_text::BS_WIN_TITLE_RECT));
            }
            println!(
                "  常驻窗口: {}（+ BS_WIN 的 PREVIOUS MESSAGE 标题条）",
                mode.ambient_windows().join(" / ")
            );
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
