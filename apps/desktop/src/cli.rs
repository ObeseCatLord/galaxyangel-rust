//! 命令行解析 —— **整个程序里唯一读 `std::env::args()` 的地方**。
//!
//! 八个入口互斥，优先级（先命中先返回）：
//!
//! | 交换式 | 动作 | 入口函数 |
//! |---|---|---|
//! | `-h` / `--help` | [`Action::Help`] | [`print_help`] |
//! | `--headless`（±`--ui`） | [`Action::Headless`] | [`crate::modes::headless::headless`] |
//! | `--dump-window KEY` | [`Action::DumpWindow`] | [`crate::modes::dump::dump_window`] |
//! | `--adv`（±`--script` / `--mode`） | [`Action::Adv`] | [`crate::modes::adv::windowed_adv`] |
//! | `--interactive`（±`--hide`） | [`Action::Interactive`] | [`crate::modes::interactive::windowed_interactive`] |
//! | `--title` / `--scene NAME`（±`--tick N`） | [`Action::Title`] | [`crate::modes::title::windowed_title`] |
//! | `--play-audio NAME` | [`Action::PlayAudio`] | [`crate::modes::play::play_audio`] |
//! | `--ui` | [`Action::Ui`] | [`crate::modes::ui::windowed_ui`] |
//! | （无参数） | [`Action::Default`] | [`crate::modes::plain::windowed`] |
//!
//! `--interactive` 与 `--title` 都必须排在 `--ui` **之前**判断：`ui` 这个 bool 只要求
//! 「`--ui` 出现过」，所以 `--interactive --ui` 这种组合得先被
//! `--interactive` 拦下，否则用户点名的模式会被静默换成静态版。
//! `--title` 同理 —— 它自己就是一张全屏画面，和 `--ui` 的 10 个窗口没有关系。
//!
//! # 本模块负责
//!
//! * 把 `Vec<String>` 解析成 [`Cli`]（一个结构体，不各模式各写一遍 `args.iter()`）
//! * 帮助文本 [`print_help`] —— 与 [`Cli`] 放同一文件，避免「实现加了开关、help 忘了写」
//!   这类漂移（`docs/AUDIT-可维护性.md` M14）
//!
//! # 本模块不负责
//!
//! * 任何模式的执行、资源加载、开窗 —— 它只产出「要做什么」
//! * 参数校验以外的错误处理（例如资源缺失由各模式的 `LoadError` 负责）
//!
//! 与其它模式一样，这里**不加 clap 等外部依赖**（项目零外部依赖）。

use rt_gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::adv_text::GameMode;
use crate::modes::TALK_WIN;
use crate::ui_layout::DrawOrder;

/// 命令行要求执行的**唯一**动作。
///
/// 7 个入口互斥，所以用枚举而不是「一堆 bool」；`DumpWindow` 自带键值，
/// 免得多出一个「只有 dump 用得上」的空字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    /// `-h` / `--help`：打印帮助后退出。
    Help,
    /// `--headless`（可带 `--ui`）：不开窗，只验资源链路。
    Headless,
    /// `--dump-window KEY`：把单个窗口导出成 PNG。
    DumpWindow(String),
    /// `--adv`（可带 `--script` / `--mode`）：真脚本 + 真台词。
    Adv,
    /// `--interactive`：开窗画 10 个窗口，键鼠可改画面（输入系统验收）。
    Interactive,
    /// `--title` / `--scene NAME`：开窗画一张 `.rat` 场景（默认标题菜单）。
    Title,
    /// `--ui`：开窗画 10 个窗口。
    Ui,
    /// `--sweep`：不开窗，批量跑所有含台词的脚本，统计剧情模式完成度。
    Sweep,
    /// `--play-audio NAME`：不开窗，把容器里的 wav **真正播出来**（走 waveOut）。
    PlayAudio,
    /// 无参数：开窗只画 `pawwin.t32`。
    Default,
}

/// 解析后的命令行。字段语义见各字段注释。
///
/// # 为什么不是 `Eq`
///
/// `audio_secs` 是 `f64`，`f64` 没有 `Eq`（`NaN != NaN`）。测试里只做
/// `assert_eq!`（用的是 `PartialEq`），所以去掉 `Eq` 不影响任何断言。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cli {
    /// 要执行的动作（互斥，见 [`Action`]）。
    pub(crate) action: Action,
    /// `--ui`：**只改变「画什么」，不改变「开不开窗」**。
    pub(crate) ui: bool,
    /// `--hide KEY` 可重复：默认全显示（便于验证布局），临时藏几个窗便于对照截图。
    pub(crate) hide: Vec<String>,
    /// `--by-priority` 时按 T32 头的 priority 排；默认按 `docs/16 §2` 的固定层次。
    pub(crate) order: DrawOrder,
    /// `--adv --script HASH`：显式指定的脚本容器 hash（十六进制）。
    pub(crate) script: Option<String>,
    /// `--adv --mode story|shipwalk|battle|cutscene`：游戏模式（默认 story）。
    pub(crate) mode: GameMode,
    /// `--title --scene NAME`：要画哪张 `.rat`。`None` = 标题菜单 `ptscr00.rat`。
    ///
    /// 留 `None` 而不是在这里填默认名：默认名属于「标题模式自己知道的事」
    /// （它还知道那张图的定格 tick 是 59），放 `title.rs` 里才是一处定义。
    pub(crate) scene: Option<String>,
    /// `--title --tick N`：冻结在该 tick。`None` = 用场景自己的定格时刻。
    ///
    /// `.rat` 的错峰淡入让「t 选错」成为最容易踩的坑
    /// （`ptscr00` 在 t=0 只有底图、t=59 才是五按钮全不透明），
    /// 所以给一个能**手工钉住** t 的开关，方便逐帧核对。
    pub(crate) tick: Option<u32>,
    /// `--title --play`：从 t=0 开始按墙钟推进到定格 tick（看淡入过程）。
    ///
    /// 默认**不推进**：`rt-gfx` 没有逐帧回调（见 `modes::title` 模块文档），
    /// 推进只能由输入事件驱动，没人操作时会停在一个半路的状态上。
    /// 所以默认定格在完整画面，要看动画才显式打开。
    pub(crate) play: bool,
    /// `--route N`：只打印「标题菜单按第 N 个按钮会去哪」，**不开窗**。
    ///
    /// 与 `--title` 共用同一张路由表（`modes::router`），所以它查出来的
    /// 结果与画面上真按下去走的路径**逐字节相同** —— 这是它能当验收手段的前提。
    pub(crate) route: Option<i32>,
    /// `--sweep --limit N`：只跑前 N 个脚本（调试用，`None` = 全部）。
    pub(crate) sweep_limit: Option<usize>,
    /// `--sweep --verbose`：每个脚本打印一行结果。
    pub(crate) verbose: bool,
    /// `--play-audio NAME`：要播的 wav 资源名（例如 `title.wav`）。
    ///
    /// 单独一个字段而不是塞进 `Action::PlayAudio(String)`：`Action` 是
    /// `PartialEq` 的测试对象，字符串参数放这里能让 `assert_eq!(cli.action, ...)`
    /// 继续成立。
    pub(crate) audio: Option<String>,
    /// `--audio-gain N`：原版 `SetVolume` 的增益语义（数值越大越响，0 = 满）。
    pub(crate) audio_gain: Option<i32>,
    /// `--audio-fade-ms N`：`sin()` 淡入时长（毫秒，0 = 不淡入）。
    pub(crate) audio_fade_ms: Option<u32>,
    /// `--audio-loop`：循环播放（原版 BGM 语义，`PlayWave` flags bit0）。
    pub(crate) audio_loop: bool,
    /// `--audio-secs F`：只播前 F 秒后退出（验收用；与 `--audio-loop` 搭配）。
    pub(crate) audio_secs: Option<f64>,
}

impl Cli {
    /// 解析一次命令行快照（已去掉程序名）。
    ///
    /// 返回 `Err` 的唯一情况是 `--dump-window` 后面忘了给键；错误文本由 `main()`
    /// 原样打到 stderr。
    pub(crate) fn parse(args: &[String]) -> Result<Self, String> {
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
            DrawOrder::Priority
        } else {
            DrawOrder::Layered
        };
        // `--mode story|shipwalk`：游戏有四个模式（docs/21），默认剧情
        let mode = args
            .iter()
            .position(|a| a == "--mode")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| GameMode::parse(s))
            .unwrap_or_default();
        let script = args
            .iter()
            .position(|a| a == "--script")
            .and_then(|i| args.get(i + 1))
            .cloned();
        // `--scene NAME`：任意 `.rat` 场景（暂停菜单 / 设置界面 / 章节图）
        let scene = args
            .iter()
            .position(|a| a == "--scene")
            .and_then(|i| args.get(i + 1))
            .cloned();
        // `--tick N`：冻结时刻。解析失败时**报错而不是静默忽略**：
        // 一个打错的 tick 会让画面停在淡入中途，而「少按钮」看起来太像解析 bug。
        let tick = match args.iter().position(|a| a == "--tick") {
            Some(idx) => match args.get(idx + 1) {
                Some(s) => match s.parse::<u32>() {
                    Ok(v) => Some(v),
                    Err(_) => {
                        return Err(format!(
                            "--tick 需要一个非负整数（tick 数），拿到的是 {s:?}"
                        ));
                    }
                },
                None => return Err("--tick 需要一个非负整数（tick 数）".to_owned()),
            },
            None => None,
        };
        // `--play`：从 t=0 开始推进（默认定格，理由见 Cli::play）
        let play = args.iter().any(|a| a == "--play");
        // `--route N`：只查路由、不开窗。解析失败时报错（同 --tick 的理由：
        // 打错的按钮号会打印一条「没有这个按钮」的正常路径，看起来像功能没问题）
        let route = match args.iter().position(|a| a == "--route") {
            Some(idx) => match args.get(idx + 1) {
                Some(s) => match s.parse::<i32>() {
                    Ok(v) => Some(v),
                    Err(_) => {
                        return Err(format!(
                            "--route 需要一个整数按钮号（1..5），拿到的是 {s:?}"
                        ));
                    }
                },
                None => return Err("--route 需要一个整数按钮号（1..5）".to_owned()),
            },
            None => None,
        };

        // `--sweep --limit N`：解析失败报错而不是静默忽略（同 --tick/--route 的理由：
        // 一个打错的数字会让批量统计悄悄只跑一部分，而百分比看起来仍然"正常"）
        let sweep_limit = match args.iter().position(|a| a == "--limit") {
            Some(idx) => match args.get(idx + 1) {
                Some(s) => match s.parse::<usize>() {
                    Ok(v) => Some(v),
                    Err(_) => {
                        return Err(format!("--limit 需要一个正整数，拿到的是 {s:?}"));
                    }
                },
                None => return Err("--limit 需要一个正整数".to_owned()),
            },
            None => None,
        };
        let verbose = args.iter().any(|a| a == "--verbose");

        // `--play-audio NAME`：要播的资源名。
        //
        // 解析失败时报错而不是静默忽略（同 --tick/--route 的理由：
        // 一个打错的名字会走「找不到资源 → 播失败」的正常错误路径，
        // 看起来像「这个文件本来就不存在」而不是「参数写错了」）。
        let audio = match args.iter().position(|a| a == "--play-audio") {
            Some(idx) => match args.get(idx + 1) {
                Some(name) => Some(name.clone()),
                None => {
                    return Err("--play-audio 需要一个资源名，例如 --play-audio title.wav".to_owned());
                }
            },
            None => None,
        };
        let audio_gain = parse_i32_arg(args, "--audio-gain")?;
        let audio_fade_ms = match parse_i32_arg(args, "--audio-fade-ms")? {
            Some(v) if v < 0 => {
                return Err(format!("--audio-fade-ms 不能是负数，拿到的是 {v}"));
            }
            Some(v) => Some(v as u32),
            None => None,
        };
        let audio_loop = args.iter().any(|a| a == "--audio-loop");
        let audio_secs = match args.iter().position(|a| a == "--audio-secs") {
            Some(idx) => match args.get(idx + 1) {
                Some(s) => match s.parse::<f64>() {
                    Ok(v) if v > 0.0 => Some(v),
                    Ok(v) => {
                        return Err(format!("--audio-secs 必须大于 0，拿到的是 {v}"));
                    }
                    Err(_) => {
                        return Err(format!(
                            "--audio-secs 需要一个正的小数秒数，拿到的是 {s:?}"
                        ));
                    }
                },
                None => return Err("--audio-secs 需要一个正的小数秒数".to_owned()),
            },
            None => None,
        };

        let action = if args.iter().any(|a| a == "--help" || a == "-h") {
            Action::Help
        } else if args.iter().any(|a| a == "--headless") {
            Action::Headless
        } else if args.iter().any(|a| a == "--play-audio") {
            // `--play-audio` 必须在 `--ui` 等之前：它是一个独立入口，
            // 且**不开窗**（音频不需要 GPU，无桌面会话也能验收）。
            Action::PlayAudio
        } else if let Some(idx) = args.iter().position(|a| a == "--dump-window") {
            // `--dump-window KEY`：把单个窗口导出成 PNG（调试用，不开窗）
            match args.get(idx + 1) {
                Some(k) => Action::DumpWindow(k.clone()),
                None => {
                    return Err("--dump-window 需要一个窗口键，例如 BS_WIN".to_owned());
                }
            }
        } else if args.iter().any(|a| a == "--adv") {
            // `--adv`：跑真脚本，显示真台词（M3 整合模式）
            Action::Adv
        } else if args.iter().any(|a| a == "--sweep") {
            // `--sweep`：批量跑所有含台词的脚本，统计剧情模式完成度。
            // 必须排在 `--ui` 之前（理由同下面 `--interactive`）。
            Action::Sweep
        } else if args.iter().any(|a| a == "--interactive") {
            // `--interactive`：输入系统演示，必须排在 `--ui` 之前，
            // 否则 `--interactive --ui` 会被 `--ui` 抢走（`--ui` 只要出现就为 true）
            Action::Interactive
        } else if route.is_some() || args.iter().any(|a| a == "--title" || a == "--scene") {
            // `--title` / `--scene NAME` / `--route N`：真画面（.rat 场景）与其路由表。
            // 同样必须排在 `--ui` 之前，理由同上。
            Action::Title
        } else if ui {
            Action::Ui
        } else {
            Action::Default
        };

        Ok(Self {
            action,
            ui,
            hide,
            order,
            script,
            mode,
            scene,
            tick,
            play,
            route,
            sweep_limit,
            verbose,
            audio,
            audio_gain,
            audio_fade_ms,
            audio_loop,
            audio_secs,
        })
    }
}

/// 解析 `--flag N` 形式的整数参数（`None` = 这个开关没出现）。
///
/// 抽出来是因为 `--audio-gain` / `--audio-fade-ms` 的解析与报错格式完全一样；
/// 各写一遍就会漂移（这个仓库已经被 `--tick`/`--route`/`--limit` 的三份
/// 重复代码教育过一次）。
fn parse_i32_arg(args: &[String], flag: &str) -> Result<Option<i32>, String> {
    let Some(idx) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    let Some(raw) = args.get(idx + 1) else {
        return Err(format!("{flag} 需要一个整数"));
    };
    raw.parse::<i32>()
        .map(Some)
        .map_err(|_| format!("{flag} 需要一个整数，拿到的是 {raw:?}"))
}

/// 帮助文本。与 [`Cli`] 同文件，开关一改这里就看得见（`docs/AUDIT-可维护性.md` M14）。
pub(crate) fn print_help() {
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
    println!("  --dump-window KEY");
    println!(
        "                 不开窗，把单个 UI 窗口导出成 PNG（写到 target/window_dump/KEY.png）"
    );
    println!("  --adv          开窗，跑真脚本并显示真台词（M3 整合模式）");
    println!("  --adv --script HASH");
    println!("                 指定脚本的容器 hash（十六进制）；默认取一份已知的");
    println!("  --adv --mode story|shipwalk|battle|cutscene");
    println!("                 游戏模式（默认 story）。不同模式显示不同的 UI 窗口集。");
    println!("                 story   = 对话框 + 立绘框");
    println!("                 shipwalk = 再加地点/时间 HUD（舰内游走）");
    println!("                 battle / cutscene = 窗口集尚未逆向，目前不显示任何常驻窗口");
    println!("  --interactive  开窗画 10 个窗口，键鼠可切换显隐（输入系统演示）");
    println!("                 方向键选题、空格切换、左键点选、右键/Esc 复位；");
    println!("                 本模式 Esc 不退出，关窗按钮退出");
    println!("  --title        开窗画**真画面**：标题菜单（ptscr00.rat）");
    println!("                 背景 + 银河天使 logo + 5 个中文按钮；");
    println!("                 上/下键移动选中、回车打印选中项、Esc 退出");
    println!("  --scene NAME   配合 --title：画任意 .rat 场景，例如");
    println!("                 --scene pqscr00.rat（暂停菜单）、--scene poscr01.rat（设置）");
    println!("  --tick N       配合 --title/--scene：冻结在该 tick（不随时间推进）");
    println!("                 .rat 是错峰淡入：ptscr00 在 t=0 只有底图、t=59 才是五按钮全不透明");
    println!("  --play         配合 --title/--scene：从 t=0 开始按时间推进（看淡入过程）");
    println!("                 默认定格在完整画面，因为 rt-gfx 暂无逐帧回调");
    println!("  --route N      不开窗，只打印标题菜单按第 N 个按钮（1..5）会去哪：");
    println!("                 场景类型 + 表段键 + 目标 .rat。与 --title 里按回车走同一张路由表。");
    println!("                 1=新游戏 2=读档 3=设置 4=鉴赏 5=退出确认（不是退出程序）");
    println!("  --play-audio NAME");
    println!("                 不开窗，把容器里的 wav **真正播出来**（waveOut，单声道 16-bit）。");
    println!("                 例：--play-audio title.wav（标题 BGM，100.1 秒 / 44100 Hz）");
    println!("                 解码走 IMA ADPCM 流式路径，不整块解进内存。");
    println!("  --audio-gain N 配合 --play-audio：原版增益语义（数值越大越响，0 = 满音量，");
    println!("                 内部取负成 DirectSound 的 -N 厘贝并 clamp 到 [-4700, 0]）。");
    println!("                 例：--audio-gain 700 = 原版 BGM 默认的 -7.0 dB");
    println!("  --audio-fade-ms N");
    println!("                 配合 --play-audio：sin() 淡入 N 毫秒（原版标题 BGM 是 3000）");
    println!("  --audio-loop   配合 --play-audio：循环播放（原版 BGM 的 PlayWave flags bit0）");
    println!("  --audio-secs F 配合 --play-audio：只播 F 秒后退出（验收用，例：--audio-secs 10）");
    println!("  -h, --help     显示本帮助");
    println!();
    println!("窗口模式下按 Esc 退出（--interactive 除外，见上）。");
    println!("资源目录默认 D:\\ga\\Dat，可用环境变量 GA_DAT_DIR 覆盖。");
}
