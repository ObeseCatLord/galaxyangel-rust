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

    // 原版启动会读 `ga_base.tbl:BASE/ENTRY` 决定初始 director（`docs/83` §2.6）。
    //
    // # 这一行只是「观察」，不决定任何行为
    //
    // 我们的启动画面仍由命令行参数决定（见下面 `match cli.action`）。
    // 之所以先只打印而不接进分派，是因为：
    //
    // * 当前行为**已经正确** —— 实测数据里 `ENTRY="title"` → type 8 → 标题画面，
    //   而无参启动正是 `Action::Default` → 标题画面。**两边一致。**
    // * 把它接进分派只会**多一条可能失败的启动路径**（表读不到、值不认识），
    //   而收益（支持 mod 改 `ENTRY`）目前不是真实需求。
    //
    // 详细取舍见 `docs/83` §6（方案 A 未采纳 / 方案 C 采纳）。
    //
    // 价值在于：`ENTRY` 从此**被真的读过一次并出现在日志里**。
    // 在此之前它是纯死值 —— 如果哪天换了一份数据、`ENTRY` 不是 `title`，
    // 我们能立刻从日志看出来「数据和我们的行为已经不一致了」，
    // 而不是等玩家报告「进错画面」。
    report_entry_scene();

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
        //
        // # 三段结局：新游戏 / 读档 → ADV，退出 → 结束
        //
        // 点了「新游戏」时，`windowed_title` 返回 `TitleOutcome::NewGame`
        // 而不是退出码 —— 因为「接着跑 ADV」既不是成功也不是失败，
        // 它是**换一段继续跑**（`docs/85` §6）。
        //
        // 这里不是循环：`NewGame` 与 `LoadSave` 都交给 `relaunch_as_adv`，
        // `Quit` / `Failed` 直接结束。两条衔接走同一个重启动作，
        // 区别只在 ADV 起来之后该从哪继续（新游戏是 `0000.scn`，
        // 读档带着 `LoadedSaveGame` 的场景号）。
        Action::Default => {
            let outcome = modes::title::windowed_title(None, None, false, None);
            match outcome {
                modes::title::TitleOutcome::NewGame => relaunch_as_adv(cli.mode),
                modes::title::TitleOutcome::LoadSave(loaded) => {
                    // 读档：打印真实读到的东西（槽号 / 时间 / flag 数），再切 ADV。
                    //
                    // # 为什么必须在切 ADV 之前打印
                    //
                    // `relaunch_as_adv` 会把进程换成子进程，父进程之后只带退出码。
                    // 这三行是「读档真的读到了数据」在终端里唯一的证据 ——
                    // ADV 那边看不到这份数据包（v1 的 A′ 方案不带参传递）。
                    println!(
                        "  [读档] 槽 {} · {} · 时间 {:04}/{:02}/{:02} {:02}:{:02} · {} 个 flag · 场景号 {:?}",
                        loaded.slot + 1,
                        loaded.path.display(),
                        loaded.time.year,
                        loaded.time.month,
                        loaded.time.day,
                        loaded.time.hour,
                        loaded.time.minute,
                        loaded.flg_popcount,
                        loaded.target_scene_id
                    );
                    if let Some(id) = loaded.target_scene_id {
                        if id != 2 {
                            // 真实存档里这个字段出现过 5/9/18/19，与「ADV = 2」并不总
                            // 吻合（`saveload/io.rs` 的 `target_scene_id_of` 已登记）。
                            // 认不出就不假装认识 —— 但要说出来。
                            println!(
                                "  [读档] 场景号 {id} 不是 ADV(2)；A′ 方案只能进 ADV，先按 ADV 继续"
                            );
                        }
                    }
                    relaunch_as_adv(cli.mode)
                }
                other => other.exit_code(),
            }
        }
    }
}

/// 玩家在标题画面点了「新游戏」：**重启自身为 `--adv`**，等它跑完，传回它的退出码。
///
/// # 这是临时方案（A′），最终要被单 App 状态机（B）取代
///
/// `winit 0.30` 的 `EventLoop` 全进程只能建一次（`crates/rt-gfx/src/window.rs:1106`
/// 的 `EventLoop::new()`）。所以标题窗口关掉之后，**本进程再也开不出 ADV 窗口** ——
/// 实测报 `EventLoop can't be recreated`（`docs/85` §6.5.2）。
///
/// 这里用「重启自身为 `--adv`」绕过。它能让玩家今天玩上，
/// **但它不可能移植到 Android / iOS**：
///
/// * 移动端一个进程一个 GL / Metal context
/// * iOS 明确禁止 fork 出一个 GUI 子进程
/// * 没有「父进程等一下再退出」这种结构
///
/// ⇒ **正式方案见 `docs/86-模式切换与进程模型.md` 的「单 App 状态机」。**
///
/// # 为什么先落这个而不是直接做 B
///
/// B 要重构 `modes/` 的两个入口，改动面比这里大一个数量级。
/// 用户现在的问题是「没有按钮 1 就玩不下去」—— 先让他能玩，
/// 再用 `docs/86` 的设计把它替换掉。**这是有意的技术债，不是设计。**
///
/// # 为什么父进程必须等子进程
///
/// * 不等的话父进程先退，Windows 控制台可能被子进程继承后错乱；
/// * 调试时看不到 ADV 的退出原因（`status` 是唯一能拿到它的地方）；
/// * 退出码必须**传回去**，否则 `--adv` 崩了而父进程报 0，就是假成功。
fn relaunch_as_adv(mode: crate::adv_text::GameMode) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("新游戏：取不到自身路径（{e}）—— 无法启动 ADV");
            return ExitCode::FAILURE;
        }
    };

    // `--mode` 照抄当前进程的选择：玩家用什么模式进的标题，ADV 就用什么模式。
    // 不抄的话默认值可能与标题画面不一致（例如标题用了 `--mode battle`，
    // ADV 却回落到默认的 `story`），画面会突然换风格。
    //
    // `as_str()` 与 `GameMode::parse()` 是互逆的一对（`cli.rs` 用的就是它），
    // 所以这里拼出来的参数能被自己解析回去。
    let mut cmd = std::process::Command::new(&exe);
    cmd.arg("--adv");
    cmd.arg("--mode").arg(mode.as_str());

    println!("  [新游戏] 重启为 ADV：{} {}", exe.display(), mode.as_str());

    // `status()` 会阻塞到子进程退出 —— 这是要的（见上面「为什么必须等」）。
    // 子进程继承本进程的 stdout/stderr，所以 ADV 的日志直接接在后面，不会丢。
    match cmd.status() {
        Ok(status) => match status.code() {
            Some(0) => ExitCode::SUCCESS,
            // 子进程非零退出：**原样传回**。这是「ADV 真的跑起来了没有」
            // 唯一可靠的信号 —— 吞掉它就等于把失败伪装成成功。
            Some(code) => {
                eprintln!("新游戏：ADV 退出码 {code}");
                ExitCode::from(code.clamp(1, 255) as u8)
            }
            // 被信号杀掉（Unix）或拿不到码：按失败处理，但说明原因。
            None => {
                eprintln!("新游戏：ADV 异常结束（无退出码）");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("新游戏：启动 ADV 失败（{e}）");
            ExitCode::FAILURE
        }
    }
}

/// 打印 `ga_base.tbl:BASE/ENTRY` 及其解释出的 director 类型（`docs/83`）。
///
/// # 铁律：这个函数**绝不能失败**
///
/// 它只写一行诊断日志。任何 I/O 错误、解析错误、缺键都必须被**吞掉并附上原因**，
/// 绝不能让启动因此中断 —— 玩家不该因为一行日志看不到标题画面。
///
/// 因此这里**不用** `?`、不 `panic`、不 `unwrap`，并且调用方也不检查返回值。
///
/// # 三种输出形态
///
/// ```text
/// [启动] BASE/ENTRY = "title" → director type 8（标题画面）
/// [启动] BASE/ENTRY = "???" → 不认识的值（原版此处同样退回标题画面）
/// [启动] BASE/ENTRY 读取失败（<原因>），按原版兜底进标题画面
/// ```
///
/// 第三种覆盖：资源目录不存在、`ga_base.tbl` 打不开、表解析失败、缺 `ENTRY` 键。
/// 全部**不是**致命错误 —— 原版在缺 `ENTRY` 时也是静默退回 type 8。
fn report_entry_scene() {
    // 资源打不开是「没装游戏数据」的正常情况（CI、单元测试），
    // 不是错误，所以措辞用「读取失败」而不是「错误」。
    let index = match crate::assets_source::Assets::open_default()
        .and_then(|a| a.read_hash(nametable::filehash("ga_base.tbl")))
        .map_err(|e| e.to_string())
        .and_then(|bytes| resource_index::ResourceIndex::parse(&bytes))
    {
        Ok(idx) => idx,
        Err(why) => {
            println!("[启动] BASE/ENTRY 读取失败（{why}），按原版兜底进标题画面");
            return;
        }
    };

    // 分开处理「键不存在」与「值不认识」：这两者对排查的意义完全不同
    // （前者是数据缺键，后者是数据写错），压成一句话会让人误判。
    let Some(raw) = index.entry_raw() else {
        println!("[启动] BASE/ENTRY 键不存在，按原版兜底进标题画面");
        return;
    };

    match index.entry_type() {
        Some(ty) => println!(
            "[启动] BASE/ENTRY = {raw:?} → director type {ty}（{}）",
            entry_scene_label(ty)
        ),
        None => println!(
            "[启动] BASE/ENTRY = {raw:?} → 不认识的值（原版此处同样退回标题画面）"
        ),
    }
}

/// director 类型号 → 中文短标签（只用于日志，不参与任何逻辑）。
///
/// 与 [`resource_index::entry_type_of`] 是**反向**的同一张表。
/// 不合并成一个函数是因为用途不同：那个负责「字符串→号」（决定行为），
/// 这个负责「号→给人看的字」（纯诊断）。混在一起会让「日志措辞」
/// 和「行为依据」耦合 —— 改个标签就可能改错行为。
fn entry_scene_label(ty: u8) -> &'static str {
    match ty {
        1 => "ADV 剧情",
        2 => "SLG",
        3 => "SLG 结果",
        4 => "对话",
        5 => "地图 / 舰内游走",
        6 => "过场插画（EYECATCH）",
        7 => "章节标题",
        8 => "标题画面",
        9 => "影片",
        10 => "参数设置",
        11 => "新游戏",
        12 => "读档",
        13 => "存档",
        14 => "设置",
        15 => "鉴赏",
        16 => "菜单",
        17 => "游戏结束",
        18 => "结局",
        19 => "测试",
        _ => "未知类型",
    }
}
