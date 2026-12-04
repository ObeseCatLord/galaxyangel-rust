//! 八个互斥入口的实现，一个子模块一个。
//!
//! ```text
//! cli::Action           动作                本目录里的入口
//! ─────────────────────────────────────────────────────────────
//! Help                  打印帮助            cli::print_help（在 cli.rs）
//! Headless              --headless [--ui]   headless::headless
//! DumpWindow            --dump-window KEY   dump::dump_window
//! Adv                   --adv               adv::windowed_adv
//! Interactive           --interactive       interactive::windowed_interactive
//! Title                 --title / --scene   title::windowed_title
//! PlayAudio             --play-audio NAME   play::play_audio
//! Ui                    --ui                ui::windowed_ui
//! Default               (无参数)            plain::windowed
//! ```
//!
//! `route` 不是入口，是 [`title`] 与 `--route` 共用的**场景路由表**
//! （按钮 → 场景类型 → `.rat`），放在这里是因为它不属于任何一个模式。
//!
//! # 为什么分文件
//!
//! main.rs 曾经 933 行、7 个模式挤在一起，加第 8 个模式（`docs/21` 规划的
//! Battle / Cutscene）就要破 1200 行。现在每个模式的实现与它自己的注释、
//! 失败提示、验收串都待在自己文件里，加模式不再动别人的代码。
//!
//! `interactive` 就是按这个约定加的第 8 个入口：新文件 + 在 `cli.rs` 里注册，
//! 没有改动其它任何模式。
//!
//! # 本模块负责
//!
//! * 声明各模式子模块
//! * 放**跨两个以上模式**共用的东西（[`TALK_WIN`]、[`load_windows`]、
//!   [`report_load_error`]）—— 只被一个模式用的辅助函数留在那个模式自己的文件里，
//!   这里绝不重复实现一份
//!
//! # 本模块不负责
//!
//! * 命令行解析（在 `cli.rs`）
//! * 顶层分派（在 `main.rs` 的 `main()`）
//! * 容器/表/贴图/字体/GPU 的任何实际解析（各 `crates/*` 负责，见 `docs/14` §2）

pub(crate) mod adv;
pub(crate) mod plain;

// 调试专用入口。整块受 `debug-tools` feature 控制：
//
// 发布构建（`--no-default-features`）里这些模块**一行都不编译**，所以
// 「发布版是不是还带着调试代码」不是靠自觉，而是编译器保证的
// （残留的引用会直接变成 unresolved 错误，见 main.rs 的分派处）。
#[cfg(feature = "debug-tools")]
pub(crate) mod debug;
#[cfg(feature = "debug-tools")]
pub(crate) mod dump;
#[cfg(feature = "debug-tools")]
pub(crate) mod headless;
#[cfg(feature = "debug-tools")]
pub(crate) mod interactive;
#[cfg(feature = "debug-tools")]
pub(crate) mod play;
#[cfg(feature = "debug-tools")]
pub(crate) mod sweep;
#[cfg(feature = "debug-tools")]
pub(crate) mod ui;

// 标题画面与它的路由表**不进 cfg**：玩家一启动就该看到标题菜单，
// 那是游戏本体的入口，不是调试功能。调试旋钮（`--scene` / `--tick` /
// `--play`）留在 `debug` 里，这里只保留「画标题 + 按按钮能跳」这条主路径。
//
// 曾经把它和 `router` 一起放进 debug-tools，结果是发布版无参数启动只画
// 一张 `pawwin.t32`，看起来像「游戏坏了」。
pub(crate) mod router;
pub(crate) mod title;

use crate::assets::LoadError;
use crate::ui_layout::{self, DrawOrder, UiError, UiLoadReport};

/// 阶段 1/3 的验收贴图：ADV 正文框（`docs/11` §6.2，实测 504×134 @ (122,341)）。
///
/// 被三个模式共用（`headless` 单贴图验收 / `plain` 默认窗口 / `cli` 的帮助文本），
/// 所以放在这里而不是某个具体模式里。
pub(crate) const TALK_WIN: &str = "pawwin.t32";

/// 按绘制策略取窗口清单。
///
/// `Layered` 走 [`ui_layout::decode_windows`]（最常用那条入口），
/// `Priority` 才走带参数的版本，这样默认路径不会因为多一个参数而绕开公开 API。
///
/// 四个模式共用（`headless` 的 `--ui` / `ui` / `dump` / `adv`），所以留在本文件。
pub(crate) fn load_windows(order: DrawOrder) -> Result<UiLoadReport, UiError> {
    let dir = fmt_hub::data_dir();
    match order {
        DrawOrder::Layered => ui_layout::decode_windows(&dir),
        DrawOrder::Priority => ui_layout::decode_windows_ordered(&dir, order),
    }
}

/// 加载失败时给出可操作的提示，而不是一句 Debug。
///
/// `headless` 与 `plain` 共用（两者都要读同一张 `pawwin.t32`）。
pub(crate) fn report_load_error(e: &LoadError, name: &str) {
    match e {
        LoadError::NotFound { dir, .. } => {
            eprintln!("找不到 {name}：{e}");
            eprintln!("  检查目录是否存在，且里面有 gadat030/031/032/041/042.pak");
            eprintln!("  当前目录: {}", dir.display());
        }
        LoadError::Chain(_) => eprintln!("加载失败：{e}"),
    }
}
