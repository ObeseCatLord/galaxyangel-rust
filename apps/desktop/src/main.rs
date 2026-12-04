//! GA 初代 桌面壳 —— 只做**分派**：解析命令行（`cli.rs`），再交给 `modes/` 里对应的模式。
//!
//! ```text
//! cargo run --offline -p desktop                 # 默认：开窗画 pawwin.t32
//! cargo run --offline -p desktop -- --help        # 全部开关
//! cargo run --offline -p desktop -- --headless    # 不开窗，只验资源链路
//! ```
//!
//! # 开关 → 入口
//!
//! | 开关 | 入口 |
//! |---|---|
//! | `-h` / `--help` | [`cli::print_help`] |
//! | `--headless`（±`--ui`） | [`modes::headless::headless`] |
//! | `--dump-window KEY` | [`modes::dump::dump_window`] |
//! | `--adv`（±`--script` / `--mode`） | [`modes::adv::windowed_adv`] |
//! | `--interactive`（±`--hide`） | [`modes::interactive::windowed_interactive`] |
//! | `--title` / `--scene`（±`--tick` / `--play`） | [`modes::title::windowed_title`] |
//! | `--route N` | [`modes::title::print_route`]（不开窗，只查路由表） |
//! | `--play-audio NAME`（±`--audio-*`） | [`modes::play::play_audio`]（不开窗，真出声） |
//! | `--ui`（±`--hide` / `--by-priority`） | [`modes::ui::windowed_ui`] |
//! | （无参数） | [`modes::plain::windowed`] |
//!
//! `--headless` 必须始终可用：无 GPU / 无桌面会话 / CI 都靠它验证
//! 「容器 → 解码 → 尺寸」这条链没坏。
//!
//! # 分工（`docs/14-模块职责边界.md` §2）
//!
//! * 容器、分卷、Z0 → `fmt-hub`
//! * 文件名哈希 → `nametable`
//! * T32 头（含 `pos_x/pos_y/W/H`）与像素 → `fmt-image`，**本 crate 不重解**
//! * 窗口与 GPU → `rt-gfx`
//!
//! 本文件**只做分派**：不解析命令行（`cli.rs`），不实现任何模式（`modes/`）。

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

    match cli.action {
        Action::Help => {
            cli::print_help();
            ExitCode::SUCCESS
        }
        Action::Headless => modes::headless::headless(cli.ui, cli.order),
        Action::DumpWindow(key) => modes::dump::dump_window(&key),
        Action::Adv => modes::adv::windowed_adv(cli.script.as_deref(), cli.mode),
        Action::Interactive => modes::interactive::windowed_interactive(&cli.hide, cli.order),
        Action::Title => {
            modes::title::windowed_title(cli.scene.as_deref(), cli.tick, cli.play, cli.route)
        }
        Action::Ui => modes::ui::windowed_ui(&cli.hide, cli.order),
        Action::Sweep => modes::sweep::sweep(cli.sweep_limit, cli.verbose),
        Action::PlayAudio => {
            // `unreachable` 断言在 parse 里已经保证过（`PlayAudio` 只会在
            // `--play-audio` 出现时被选中），这里给一个安全的兜底而不是 `unwrap()`。
            let Some(name) = cli.audio.as_deref() else {
                eprintln!("--play-audio 需要一个资源名，例如 --play-audio title.wav");
                return ExitCode::FAILURE;
            };
            modes::play::play_audio(
                name,
                cli.audio_gain,
                cli.audio_fade_ms,
                cli.audio_loop,
                cli.audio_secs,
            )
        }
        Action::Default => modes::plain::windowed(),
    }
}
