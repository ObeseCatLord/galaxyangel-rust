//! GA 初代 桌面壳 —— 只做**分派**：解析命令行（`cli.rs`），再交给 `modes/` 里对应的模式。
//!
//! ```text
//! cargo run --offline -p desktop                 # 默认：开窗画初始画面
//! cargo run --offline -p desktop -- --help        # 全部开关
//! cargo run --offline -p desktop -- --adv         # 剧情模式（M3 整合）
//! cargo run --offline -p desktop -- --debug title --tick 59   # 调试（需 debug-tools）
//! ```
//!
//! # 开关 → 入口
//!
//! | 开关 | 入口 |
//! |---|---|
//! | `-h` / `--help` | [`cli::print_help`] |
//! | `--adv`（±`--script` / `--mode`） | [`modes::adv::windowed_adv`] |
//! | `--debug <子命令>` | [`modes::debug::run`]（**仅 debug-tools**） |
//! | （无参数） | [`modes::plain::windowed`] |
//!
//! 调试功能整块在 `debug-tools` feature 后面，所以本文件的 `Debug` 分派处只有
//! **一处** `#[cfg]`。新增调试子命令不需要动这里 —— 分派在
//! `modes/debug/mod.rs` 的 `run()` 里，那里是调试功能唯一的一处分派表。
//!
//! # 分工（`docs/14-模块职责边界.md` §2）
//!
//! * 容器、分卷、Z0 → `fmt-hub`
//! * 文件名哈希 → `nametable`
//! * T32 头（含 `pos_x/pos_y/W/H`）与像素 → `fmt-image`，**本 crate 不重解**
//! * 窗口与 GPU → `rt-gfx`
//!
//! 本文件**只做分派**：不解析命令行（`cli.rs`），不实现任何模式（`modes/`）。

// 发布构建（`--no-default-features`）里 `modes/{debug,title,sweep,dump,play,
// headless,ui,interactive,router}` 整块不编译，于是 `assets::AlphaStats`、
// `audio::play`、`ui_layout::priority_order` 这类只服务调试入口的辅助项就没有
// 调用者了 —— 那 27 条 `never used` 是**预期状态**，不是代码腐烂。
//
// 只对发布形态放行，开发构建（默认带 debug-tools）仍然逐条检查死代码，
// 所以真正的腐烂还是会报出来。放行写在这里而不是各模块：改动点只有一处。
#![cfg_attr(not(feature = "debug-tools"), allow(dead_code))]

mod adv_driver;
mod adv_text;
mod assets;
mod assets_source;
// 音频接线层（`docs/38` 的逆向结论 → 真出声）。
// 在这之前 desktop 一行都没引用 `fmt_audio`，游戏全程静音。
mod audio;
mod cli;
mod modes;
mod resource_index;
mod speakers;
mod ui_layout;

use std::process::ExitCode;

use cli::{Action, Cli};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let cli = match Cli::parse(&args) {
        Ok(cli) => cli,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };

    // 显示设置必须在**任何开窗入口**之前生效：它们改的是窗口层/渲染器的
    // 进程级初值（`--fullscreen` → 建窗属性，`--logical-size` → 逻辑分辨率），
    // 一旦某个模式已经 `App::run()`，这两个值就不再被读取了。
    //
    // 放在动作分派之前而不是各模式里：这样 `--debug <任一子命令>` 也能带这两个
    // 开关（与统一入口之前的 `--ui --fullscreen` 等组合行为一致）。
    if cli.fullscreen {
        rt_gfx::window::set_start_fullscreen(true);
    }
    if let Some((w, h)) = cli.logical_size {
        if !rt_gfx::set_logical_size(w, h) {
            eprintln!("--logical-size {w}x{h} 无效（宽高都必须大于 0）");
            return ExitCode::FAILURE;
        }
        println!("逻辑分辨率: {w}x{h}（默认 640x480）");
    }

    match cli.action {
        Action::Help => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Action::Adv => modes::adv::windowed_adv(cli.script.as_deref(), cli.mode),
        // 整个文件**唯一**的调试分派处：具体子命令怎么跑由 `modes::debug::run`
        // 决定，所以新增调试功能不需要在这一层加 cfg。
        #[cfg(feature = "debug-tools")]
        Action::Debug(cmd) => modes::debug::run(cmd),
        // 无参数启动 = 标题画面。这是**玩家的入口**，不是调试功能，
        // 所以要留在发布构建里（`modes::title` / `modes::router` 因此不进 cfg）。
        //
        // 之前这里是 `plain::windowed()`，只画一张 `pawwin.t32` —— 一个没有
        // 任何按钮的死画面，看起来像「游戏坏了」。
        Action::Default => modes::title::windowed_title(None, None, false, None),
    }
}
