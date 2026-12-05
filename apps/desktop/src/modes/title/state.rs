//! 运行时状态：`--title` 模式下那份被输入回调与逐帧回调共享的可变状态。
//!
//! 职责：`SceneState` 的字段与全部方法（时间轴推进、绘制列表、选中移动、
//! 回车查路由、换场排队与执行）。不负责入口装配（在 `mod.rs`），
//! 也不负责诊断输出（在 `report.rs`）。

use std::time::Instant;

use rt_gfx::{InputEvent, Renderer, SpriteDraw};
use rt_rat_scene::{plan_frame, RatButtonManager};

use crate::modes::router::{self, SaveLoadAction};

use super::anim::{initial_tick, rest_tick_for};
use super::label::label_for;
use super::load::{load_scene, LoadedScene};
use super::report::JumpReport;

/// 标题菜单「新游戏」的 `buttonID`。
///
/// # 为什么是 1 而不是 0
///
/// `ptbtn00..04.rat` 里的 `buttonID` 实测是 **1..5**（`docs/85` §6，
/// 与 `sub_41AD20` 的跳转表项数一致）。`pnscr00` 这类没有按钮的图里
/// 也有 `button_id >= 1` 的对象，所以「1」是数据里真实存在的编号，
/// 不是「下标 +1」凑出来的。
const TITLE_BUTTON_NEW: i32 = 1;

/// `--title` 模式的可变状态。
pub(super) struct SceneState {
    /// 已加载的场景
    scene: LoadedScene,
    /// 当前 tick
    tick: u32,
    /// 停在哪个 tick（冻结/推进的上限）
    rest_tick: u32,
    /// 是否随时间推进（`--play`）。默认 `false` = 定格在 `rest_tick`。
    ///
    /// 见 [`SceneState::advance_by`]：推进由 `rt-gfx` 的 `on_frame` 每帧驱动；
    /// [`SceneState::resample_tick`] 是输入事件路径上的兜底，两者取 `max`。
    playing: bool,
    /// 开窗时刻，用来按墙钟重采 tick
    pub(super) started: Option<Instant>,
    /// 累加的秒数，由 `on_frame` 的 `dt` 累加而来（`--play` 用）。
    ///
    /// 与 `started` 并存：那是墙钟基准，这是帧间隔累加。
    /// 用累加而非「已过墙钟 / 每帧毫秒」是为了让 tick 平滑，
    /// 理由见 [`SceneState::advance_by`]。
    elapsed_secs: f32,
    /// 按钮列表：`(button_id, 对象下标, 贴图名)`，按 `button_id` 升序
    buttons: Vec<(i32, usize, String)>,
    /// 统一 `.rat` 按钮状态机与命中控制器（`Iks2DGrp.dll` `CGRatBtnMgr` 语义）
    button_mgr: RatButtonManager,
    /// 当前选中的按钮在 `buttons` 里的下标
    selected: usize,
    /// 待换的场景条目名与跳转方向。`Some` 表示「这一帧之后要换」。
    ///
    /// # 为什么要排队而不是在 `handle` 里直接换
    ///
    /// 换场景要**上传新贴图**，而上传要 `&mut Renderer` ——
    /// `handle` 只有 `&mut self`。把 `Renderer` 传进 `handle` 也行，
    /// 但那样「输入处理」就依赖 GPU，单元测试再也测不了路由
    /// （[`crate::modes::router`] 的测试就是纯逻辑的）。
    ///
    /// 所以这里只记下目标，真正的加载发生在拿到 `Renderer` 的地方
    /// （[`Self::apply_pending`]，由 `on_input` / `on_frame` 调用）。
    /// 两个回调都会调，所以无论这一帧有没有输入事件，换场都会发生。
    pending: Option<PendingJump>,
    /// 场景返回栈：进入子场景（如 `ptscr00.rat → pfscr00.rat`）时压入来源场景名，
    /// 点击 `222`/`242` 或按 `Esc` 时弹出并返回上级，根场景为空时 `Esc` 才退出窗口。
    history: Vec<String>,
    /// 玩家按了「退出」按钮：请宿主把窗口关了。
    ///
    /// # 为什么是标志位而不是直接退进程
    ///
    /// 此刻可能已经 `begin_frame()` 但还没 `end_frame()`（`confirm()` 由
    /// `on_input` 调用，正好在一帧中段）。在这时 `process::exit` 会在
    /// **不完整的帧**上走，部分驱动黑屏或丢设备 —— 与 `rt_gfx::ExitHandle`
    /// 文档里那句「只置位，等这一帧画完」是同一条理由。
    ///
    /// `on_input` 闭包拿不到 `&mut App`（见 `rt_gfx::App::on_frame` 的签名），
    /// 所以这个标志由闭包外的 `windowed_title` 在**输入回调返回之后**读，
    /// 再通过 `ExitHandle::request_exit()` 交给事件循环。
    ///
    /// # 为什么不做成 `Rc<Cell<bool>>` 直接给闭包
    ///
    /// `SceneState` 本身就活在 `Rc<RefCell<Option<SceneState>>>` 里，
    /// 闭包已经能拿到它。多架一个 `Rc<Cell<bool>>` 只会让「谁负责清位」
    /// 变成两个 owner 的问题。就先放在状态里，读的人从状态里读。
    exit_requested: bool,

    /// 玩家按了「新游戏」按钮没有。
    ///
    /// # 为什么它和 `exit_requested` 是同一形状
    ///
    /// 两者都是「玩家说了一句话，宿主读一次就该照办」的请求：读一次就清位
    /// （见 [`Self::take_new_game_request`]）。
    ///
    /// # 为什么它不是一个「换场景」的 `pending`
    ///
    /// `pending` 的语义是「下一帧把当前场景换成另一张 `.rat`」——
    /// 换完还在**标题模式**里。而「新游戏」要做的是**结束标题模式**，
    /// 让宿主去跑 ADV。两个语义混进一个字段，`pending` 就会既表示
    /// 「换图」又表示「退出本模式」，读的人无法从类型上分辨。
    ///
    /// 所以它是独立字段，而且**必须**在 `pending` 那段逻辑**之前**处理 —
    /// 见 [`Self::confirm`] 里那句注释。
    new_game_requested: bool,
}

/// 排队换场的方向（区分「压栈前进」与「弹栈返回上级」）。
#[derive(Debug, Clone, PartialEq, Eq)]
enum PendingJump {
    Push(String),
    Pop(String),
}

/// 按了「确认」之后**该做什么**。
///
/// # 为什么把它抽成一个纯函数的返回值
///
/// 「按钮 → 动作」的判断原本嵌在 [`SceneState::confirm`] 里，而 `SceneState`
/// 必须持有 `LoadedScene`（含 GPU 句柄），**造不出来就没法测**。
///
/// 抽成纯函数之后，`confirm_action(1, …) == NewGame` 这类断言不需要 GPU、
/// 不需要资源、不需要窗口 —— 见 `tests.rs` 里那组 `confirm_action_*`。
///
/// 这也顺带把四种语义显式化了：以前它们藏在 `if/return` 的顺序里，
/// 「先判退出、再判新游戏、最后换场」这个**顺序本身**是正确性的一部分
/// （新游戏必须先于换场被拦下），而顺序在类型上是看不见的。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ConfirmAction {
    /// 弹「退出确认框」→ 请求退出进程。
    Exit,
    /// 新游戏：**结束标题模式**，交给宿主去跑 ADV（不是换一张 `.rat`）。
    NewGame,
    /// 目标就是当前场景，不重载（避免闪一下）。
    SameScene,
    /// 下一帧压栈换成这张 `.rat`，仍在标题模式里。
    Jump(String),
    /// 下一帧弹栈返回上级 `.rat`（例如 `pfscr00.rat` 的 `222` 返回 `ptscr00.rat`）。
    Return(String),
    /// 什么都不做（路由未确定 / 没有目标）—— 但要**明确说出来**，不能静默。
    Keep,
}

/// 「按了 buttonID 之后做什么」的**纯判断**，不碰 `self`、不碰 GPU。
///
/// # 判断顺序是语义的一部分，不能调换
///
/// 1. **退出**优先：`dialog` 变体是 `exit` 时，无论资源解析成没成，都是退出。
/// 2. **新游戏**第二：按钮 1（`new`）的路由是 `None`（原版不查 `.rat`，
///    见 `docs/85` §1/§6）。若先走「换场」，它会落到 `Keep`，
///    看起来像「按了没反应」—— 而它的真语义是切模式。
/// 3. 之后才是「换场 / 同场景 / 不动」。
///
/// 把 2 放在 1 之后是对的：按钮 5 才有 `exit` 变体，按钮 1 没有，
/// 两者不会互相遮蔽；而**反过来**（先判 1）会让将来的 `new` 对话框
/// 失去退出语义。
pub(super) fn confirm_action(
    button_id: i32,
    report: &JumpReport,
    current_scene: &str,
) -> ConfirmAction {
    // ---- 1. 退出确认框 ----
    if report.variant == Some(router::DialogVariant::Exit.key()) {
        return ConfirmAction::Exit;
    }

    // ---- 2. 新游戏（type 11）----
    //
    // 判据是 `button_id == 1` **而不是**「路由为 None」：后者会把
    // `appendix`(4) 等还没查清的场景也一起吞进来。见 `docs/85` §6.3。
    if button_id == TITLE_BUTTON_NEW {
        return ConfirmAction::NewGame;
    }

    // ---- 3. 换场 / 不动 ----
    match &report.entry {
        Some(entry) if entry.eq_ignore_ascii_case(current_scene) => ConfirmAction::SameScene,
        Some(entry) => ConfirmAction::Jump(entry.clone()),
        None => ConfirmAction::Keep,
    }
}

/// `SAVELOAD` 界面（`pfscr00.rat` / `pfscr10.rat`）按确认后的纯动作决策。
///
/// * `222` (`0xDE`) / `242` (`0xF2`)：有上级场景则 `Return(parent)`，独立预览无上级时 `Exit`；
/// * `210..=220` / `230..=240`：有效存取档槽位，当前未接存档弹窗/读写，返回 `Keep`。
pub(super) fn saveload_confirm_action(button_id: i32, parent: Option<&str>) -> ConfirmAction {
    match router::saveload_button_target(button_id) {
        Some(SaveLoadAction::Return) => match parent {
            Some(p) => ConfirmAction::Return(p.to_owned()),
            None => ConfirmAction::Exit,
        },
        Some(SaveLoadAction::LoadSlot { .. } | SaveLoadAction::SaveSlot { .. }) | None => {
            ConfirmAction::Keep
        }
    }
}

impl SceneState {
    /// 用加载好的场景起一个状态。
    /// 三种起始模式（优先级从高到低）：
    /// * `tick = Some(n)`：**钉死**在第 n tick，永不推进（`--tick N`）；
    /// * `play = true`：从 0 开始按墙钟推进到 `rest_tick`（`--play`）；
    /// * 都不是（默认）：**定格在 `rest_tick`**，开窗即完整菜单。
    pub(super) fn new(scene: LoadedScene, tick: Option<u32>, play: bool) -> Self {
        let rest_tick = rest_tick_for(&scene.name, &scene.rat, &scene.table);
        let (start_tick, playing) = initial_tick(tick, play, rest_tick);
        let scene_name = scene.name.clone();

        let mut buttons: Vec<(i32, usize, String)> = scene
            .rat
            .objects()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.button_id >= 1)
            .map(|(i, o)| (o.button_id, i, label_for(&scene_name, o.button_id, &o.name)))
            .collect();
        buttons.sort_by_key(|(id, _, _)| *id);

        let button_mgr = RatButtonManager::from_rat_filtered(&scene.rat, |o| o.button_id >= 1);

        Self {
            scene,
            tick: start_tick,
            rest_tick,
            playing,
            started: None,
            elapsed_secs: 0.0,
            buttons,
            button_mgr,
            selected: 0,
            pending: None,
            history: Vec::new(),
            exit_requested: false,
            new_game_requested: false,
        }
    }

    /// 按墙钟重采一次 tick：**单调不减**、到 `rest_tick` 封顶。
    ///
    /// # 为什么必须单调不减（这条是实测踩出来的）
    ///
    /// 最早的写法是 `tick = 已过毫秒 / 每帧毫秒`。后果是：窗口刚开 5ms 时来一个
    /// 输入事件（鼠标移动、聚焦产生的按键都算），算出来 `tick = 0`，
    /// 于是**画面从「五按钮全不透明」倒退回「只有底图」** —— 五个按钮凭空消失，
    /// 看起来和「解析少对象」一模一样。这不是假想：验收时就撞上了，
    /// 两次截同一进程，一张有按钮一张没有。
    ///
    /// 所以现在用 `max(当前 tick, 墙钟算出的 tick)`：时间只会往前走。
    /// 即便输入事件在开窗瞬间密集到达，画面也不会退回淡入前。
    ///
    /// # 这条路径现在只用于「没有 on_frame」的兜底
    ///
    /// 逐帧推进已经交给 [`Self::advance_by`]（由 `rt-gfx` 的 `on_frame` 驱动，
    /// 见模块文档）。这里保留是因为输入事件仍会调它 —— 两者取 `max`，
    /// 谁算出来更靠后就用谁，永不倒退。
    pub(super) fn resample_tick(&mut self) {
        if !self.playing {
            return;
        }
        let Some(start) = self.started else {
            return;
        };
        // fps 为 0 的畸形数据：按 60fps 兜底，不除零
        let ms_per_frame = self.scene.rat.millis_per_frame().unwrap_or(16).max(1);
        let ticks = start.elapsed().as_millis() / u128::from(ms_per_frame);
        let ticks = u32::try_from(ticks).unwrap_or(u32::MAX);
        // 单调：只增不减，绝不因为「此刻算出来更小」而把画面倒退回淡入前
        self.tick = self.tick.max(ticks.min(self.rest_tick));
    }

    /// 按**帧间隔**推进时间轴，由 `rt-gfx` 的 `on_frame` 每帧调用一次。
    ///
    /// `dt` 是距上一帧的秒数，已由 `rt-gfx` 处理过首帧初值与 stall 截断
    /// （见 `rt_gfx::FIRST_FRAME_DT` / `rt_gfx::MAX_FRAME_DT`），这里直接用。
    ///
    /// # 为什么要用浮点累加而不是「已过墙钟 / 每帧毫秒」
    ///
    /// `.rat` 的 `fps` 字段实测恒为 60，但 `dt` 不是精确的 1/60 ——
    /// 它来自墙钟差值，会有抖动。若拿 `已过毫秒` 直接整除，会在帧边界上
    /// 偶尔多算或少算一 tick，淡入看起来会「顿」一下。
    /// 累加浮点、只在取整时落到 tick 上，时间轴就平滑。
    ///
    /// 单调不减同样保留：`dt` 恒为正，但浮点误差理论上可能让
    /// `ticks` 算出比当前更小的值，`max` 挡住。
    pub(super) fn advance_by(&mut self, dt: f32) {
        if !self.playing {
            return;
        }
        // fps 为 0 的畸形数据：按 60fps 兜底，不除零
        let ms_per_frame = self.scene.rat.millis_per_frame().unwrap_or(16).max(1);
        self.elapsed_secs += dt.max(0.0);
        let ticks = (self.elapsed_secs * 1000.0) / ms_per_frame as f32;
        // 负值（理论上不会）与超大值都挡住
        let ticks = if ticks.is_finite() && ticks > 0.0 {
            u32::try_from(ticks as u64).unwrap_or(u32::MAX)
        } else {
            0
        };
        self.tick = self.tick.max(ticks.min(self.rest_tick));
    }

    /// 这一帧要画的精灵列表（`on_frame` 与 `on_ready` 共用同一条路径）。
    ///
    /// 先处理排队的换场，**再**推进时间轴：换场那一帧不该同时吃掉一个 `dt`，
    /// 否则新场景一出现就已经走了 1/60 秒（淡入会「跳」一下）。
    pub(super) fn frame_sprites(&mut self, dt: f32, renderer: &mut Renderer) -> Vec<SpriteDraw> {
        if self.apply_pending(renderer) {
            return self.sprites_after_jump();
        }
        self.advance_by(dt);
        self.sprites()
    }

    /// 把当前这一帧算成 `SpriteDraw` 列表。
    ///
    /// 顺序即 [`plan_frame`] 给的顺序（= 对象数组顺序），后者盖前者。
    /// `alpha == 0` 与面积为 0 的四边形由 `visible_quads()` 过滤掉 ——
    /// 它们仍留在 `plan.quads` 里，调试打印时能看到「有这个对象但这一帧不画」。
    pub(super) fn sprites(&self) -> Vec<SpriteDraw> {
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        let mut out = Vec::with_capacity(plan.quads.len());
        for quad in plan.visible_quads() {
            let Some(Some(id)) = self.scene.ids.get(quad.texture) else {
                // 没上传（不是贴图 / 解不开）：理论上 visible 已经是 false，
                // 这里再挡一次，免得把「拿不到的纹理」提交上去
                continue;
            };
            out.push(SpriteDraw {
                // 位置全在 dest 里，**不要**碰 center_x/y（那是旋转中心，不是 w/2）
                size: Some((quad.dest.w as f32, quad.dest.h as f32)),
                // rt-gfx 只有 `with_alpha`，没有 `with_size` 的 builder，
                // size 是公开字段，用结构体更新语法保留 `new` 的其余默认值
                ..SpriteDraw::new(*id, quad.dest.x as f32, quad.dest.y as f32)
                    .with_alpha(quad.alpha)
            });
        }
        out
    }

    /// 当前选中按钮的显示文字（没有按钮时给占位）。
    pub(super) fn selected_label(&self) -> String {
        match self.buttons.get(self.selected) {
            Some((id, _, label)) => format!("buttonID {id} · {label}"),
            None => "(场景里没有按钮)".to_owned(),
        }
    }

    /// 选中项移动 `delta` 格，绕回两端。
    ///
    /// # 选中态的视觉还是空的
    ///
    /// `.rat` 里没有高亮层，原版怎么表现选中尚未逆向（模块文档「选中态」一节）。
    /// 所以这里**只改变内部状态并打印**，`sprites()` 不看 `selected` ——
    /// 画面在这一刻与「未选中」逐像素相同。这是刻意的：在拿到原版证据之前
    /// 不发明高亮效果。
    pub(super) fn select(&mut self, delta: isize) {
        let n = self.buttons.len();
        if n == 0 {
            println!("  这个场景没有按钮（buttonID >= 1 的对象一个都没有）");
            return;
        }
        let cur = self.selected as isize;
        self.selected = (((cur + delta) % n as isize + n as isize) % n as isize) as usize;
        println!(
            "选中 [{}/{}] → {}   （选中态视觉待实现，画面不变）",
            self.selected + 1,
            n,
            self.selected_label()
        );
    }

    /// 回车：把当前选中的按钮翻成场景请求，查路由，排队换场。
    ///
    /// # 这是「按 3 真的进设置画面」这条验收的入口
    ///
    /// 链条（每一步都有独立的日志行，出问题时能一眼看到卡在哪）：
    ///
    /// ```text
    /// 选中项的 buttonID (3)
    ///   → router::title_button_target(3)   → SceneRequest { Config, None }
    ///     → router::title_button_rat(3)    → dat\gadat032.pak+poscr01.rat
    ///       → self.pending = "poscr01.rat" → 下一个 on_frame 真的换成它
    /// ```
    ///
    /// # 换不成就**不换**
    ///
    /// 路由未确定（按钮 1/2/4 目前都是）时，画面**保持原样**，
    /// 只打印「资源未确定」。绝不为了「看起来有反应」而随便挑一张 `.rat`：
    /// 那会把「还没查清」伪装成「已经做完」。
    pub(super) fn confirm(&mut self) {
        if self.buttons.is_empty() {
            println!("回车：这个场景没有按钮可确认");
            return;
        }
        let Some((button_id, _, label)) = self.buttons.get(self.selected).cloned() else {
            return;
        };
        println!("回车 → 选中 buttonID {button_id} · {label}");

        // 存取档界面（pfscr00.rat / pfscr10.rat）走独立分发表 `sub_415F70`（docs/95 §2.2），
        // 绝不能送进 `title_button_target` 而误报「标题菜单没有 buttonID 222」。
        if router::is_saveload_scene(&self.scene.name) {
            match router::saveload_button_target(button_id) {
                Some(SaveLoadAction::LoadSlot { slot }) => {
                    println!(
                        "按钮 {button_id} → LOAD 槽位 {slot}（{}，原版弹 dialog(2)/load 确认；存档读写尚未接入）",
                        SaveLoadAction::save_filename(slot)
                    );
                }
                Some(SaveLoadAction::SaveSlot { slot }) => {
                    println!(
                        "按钮 {button_id} → SAVE 槽位 {slot}（{}，原版弹 dialog(3/6) 确认；存档读写尚未接入）",
                        SaveLoadAction::save_filename(slot)
                    );
                }
                Some(SaveLoadAction::Return) => {
                    println!("按钮 {button_id} → SAVELOAD 返回上级（docs/95 §2.2 sub_415EC0）");
                }
                None => {
                    println!("按钮 {button_id} → SAVELOAD 未映射槽位（空返回）");
                }
            }
            match saveload_confirm_action(button_id, self.history.last().map(String::as_str)) {
                ConfirmAction::Return(parent) => {
                    println!("             → 下一帧返回上级 {parent}");
                    self.pending = Some(PendingJump::Pop(parent));
                }
                ConfirmAction::Exit => {
                    println!("             → 无上级场景，关闭当前存取档窗口");
                    self.exit_requested = true;
                }
                _ => {
                    println!("             （画面不变）");
                }
            }
            return;
        }

        let report = self.route_for_button(button_id);
        report.print();

        // 决策本身在纯函数里（可单测），这里只负责「照做」。
        match confirm_action(button_id, &report, &self.scene.name) {
            ConfirmAction::Exit => {
                println!("             → 这是**退出确认框**；本移植直接当作「是」处理");
                println!("               （对话框交互未实现，原版会先问「是/否」）");
                self.exit_requested = true;
            }
            ConfirmAction::NewGame => {
                println!("             → 新游戏（关闭标题画面，进入 ADV 第一句 0000.scn）");
                self.new_game_requested = true;
            }
            ConfirmAction::SameScene => {
                println!("             （已经是这张场景，不重复加载）");
            }
            ConfirmAction::Jump(entry) => {
                println!("             → 下一帧换成 {entry}（原版的淡出->换场时序未确定）");
                self.pending = Some(PendingJump::Push(entry));
            }
            ConfirmAction::Return(parent) => {
                println!("             → 下一帧返回上级 {parent}");
                self.pending = Some(PendingJump::Pop(parent));
            }
            ConfirmAction::Keep => {
                // 明确地说「没换」，而不是静默
                println!("             （画面不变）");
            }
        }
    }

    /// 按 `buttonID` 查目标资源。**纯查表，不碰 GPU**，所以能单元测试。
    pub(super) fn route_for_button(&self, button_id: i32) -> JumpReport {
        let Some(request) = router::title_button_target(button_id) else {
            return JumpReport {
                button_id,
                kind: "(无此按钮)",
                kind_id: 0,
                variant: None,
                error: Some(format!("标题菜单没有 buttonID {button_id}")),
                entry: None,
            };
        };
        let variant = request.dialog.map(router::DialogVariant::key);
        // 走 `title_button_rat`（而不是自己再拼一遍 resolve）：
        // 画面上按回车与 `--route` 必须是**同一条**代码路径，
        // 否则「命令行说会去 A、真按下去去了 B」这类问题会躲过验收。
        match router::title_button_rat(button_id) {
            Ok(path) => JumpReport {
                button_id,
                kind: request.kind.entry_name(),
                kind_id: request.kind.id(),
                variant,
                error: None,
                entry: path.entry().map(str::to_owned),
            },
            Err(e) => JumpReport {
                button_id,
                kind: request.kind.entry_name(),
                kind_id: request.kind.id(),
                variant,
                error: Some(e.to_string()),
                entry: None,
            },
        }
    }

    /// 玩家按了「退出」按钮没有。宿主读它决定要不要关窗。
    ///
    /// 读一次就清位：`windowed_title` 每帧都会问，不清的话会反复请求退出
    /// （虽然 `ExitHandle` 是幂等的，但语义上「我处理掉了」应该体现出来）。
    pub(super) fn take_exit_request(&mut self) -> bool {
        std::mem::take(&mut self.exit_requested)
    }

    /// 玩家按了「新游戏」按钮没有。宿主读它决定关窗后要不要接着跑 ADV。
    ///
    /// 形状与 [`Self::take_exit_request`] 完全相同（读一次就清位），理由也相同：
    /// `windowed_title` 每帧都会问，不清的话会反复请求。
    ///
    /// # 为什么用「读一次就清位」而不是一个纯读的 getter
    ///
    /// 「我处理掉了」这件事必须体现在状态里。纯 getter 的话，
    /// 「谁负责消费这个请求」就没有答案 —— 这正是 `docs/01` 第 13 条
    /// 「同一判据写两遍」的事故形状。
    pub(super) fn take_new_game_request(&mut self) -> bool {
        std::mem::take(&mut self.new_game_requested)
    }

    /// 若排着换场请求，就现在换掉。返回 `true` = 场景已变。
    ///
    /// 由 `on_input` 与 `on_frame` 各自在拿到 `Renderer` 之后调用一次。
    /// 两个都调是**故意的**：`on_frame` 每帧都会跑，`on_input` 只在有事件时跑；
    /// 只在 `on_input` 里调的话，若这次按键恰好是这一帧最后一个事件，
    /// 换场就要等下一帧 —— 用户看到的是「按了没反应，过一会儿才切」。
    ///
    /// 失败时**保持当前场景不动**，并打印原因。半截换场（新场景没加载完
    /// 就把旧的丢掉）会留下一个空画面，比不换更糟。
    pub(super) fn apply_pending(&mut self, renderer: &mut Renderer) -> bool {
        let Some(jump) = self.pending.take() else {
            return false;
        };
        let (entry, is_push) = match jump {
            PendingJump::Push(e) => (e, true),
            PendingJump::Pop(e) => (e, false),
        };
        match load_scene(&entry, renderer) {
            Ok(loaded) => {
                println!("=== 场景切换 → {} ===", loaded.name);
                let mut next_history = std::mem::take(&mut self.history);
                if is_push {
                    next_history.push(self.scene.name.clone());
                } else {
                    next_history.pop();
                }
                let mut next = SceneState::new(loaded, None, false);
                next.history = next_history;
                next.started = Some(Instant::now());
                // 选中项**回到第 0 项**：新场景的按钮列表与旧场景无关，
                // 沿用旧下标会指到一张完全不同的按钮上（甚至越界）。
                *self = next;
                true
            }
            Err(e) => {
                eprintln!("换到 {entry} 失败：{e}");
                eprintln!("  画面保持原场景不变（不半途丢弃已加载的场景）");
                false
            }
        }
    }

    /// 换场之后重算这一帧要画的东西。
    ///
    /// 与 [`Self::frame_sprites`] 的区别：那个会推进时间轴（`--play`），
    /// 这个不推进 —— 换场那一帧不该同时吃掉一个 `dt`。
    pub(super) fn sprites_after_jump(&self) -> Vec<SpriteDraw> {
        self.sprites()
    }

    /// 处理一个语义输入，返回新的绘制列表。
    ///
    /// `renderer` 用于**换场**（新场景的贴图要上传）。除 `Confirm` 之外
    /// 的事件都不碰它 —— 换场是唯一需要 GPU 的输入后果。
    /// 点击 → 经 [`RatButtonManager::click_at`]（`CGMan::PtCanClick` 逆绘制序命中）
    /// 选中并执行那个按钮。
    ///
    /// 「点一下就执行」而不是「点一下只选中、再点一下才执行」：
    /// 原版菜单是单条消息 `0x4845` 直接带 `buttonID`（`sub_412D60`），
    /// **点到即选**，没有「先选中再确认」这一步。鼠标点按钮的直觉也是这个。
    fn click_button(&mut self, x: f32, y: f32) {
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        let Some(commit) = self
            .button_mgr
            .click_at(&plan, &self.scene.rat, x, y, false)
        else {
            // 点空白处什么都不做 —— 原版点空白不会执行当前选中项。
            // （`adv/menu.rs` 里记过：早先无条件当确认，连点三下读了三次档。）
            println!("点击 ({x:.0}, {y:.0}) —— 没有命中任何按钮，忽略");
            return;
        };
        let Some(idx) = self
            .buttons
            .iter()
            .position(|(id, _, _)| *id == commit.button_id)
        else {
            return;
        };
        let Some((button_id, _, label)) = self.buttons.get(idx).cloned() else {
            return;
        };
        // 点击也要把选中项移过去：否则点完「设置」之后按方向键，
        // 会从**原来**的选中位置开始动，而不是从刚点的那个开始。
        self.selected = idx;
        println!("点击 ({x:.0}, {y:.0}) → 命中 buttonID {button_id} · {label}");
        self.confirm();
    }

    pub(super) fn handle(&mut self, event: InputEvent, renderer: &mut Renderer) -> Vec<SpriteDraw> {
        // 先按墙钟把 tick 推到「此刻」，再处理事件
        self.resample_tick();

        match event {
            InputEvent::Up | InputEvent::Left => self.select(-1),
            InputEvent::Down | InputEvent::Right => self.select(1),
            InputEvent::Wheel { delta } => {
                // 滚轮符号与方向键一致：正值 = 向下 = 下一项
                self.select(if delta > 0 { 1 } else { -1 });
            }
            InputEvent::Confirm => {
                self.confirm();
                // 排队换场：这一帧就换掉，不等到下次输入
                if self.apply_pending(renderer) {
                    return self.sprites_after_jump();
                }
            }
            InputEvent::Cancel => {
                // 在子界面（如从标题进来的 pfscr00.rat / poscr01.rat）按 Esc 返回上级场景；
                // 在根场景（history 为空）时请求关闭窗口（与原版标题根层一致）。
                if let Some(parent) = self.history.last().cloned() {
                    println!("Esc → 返回上级场景 {parent}");
                    self.pending = Some(PendingJump::Pop(parent));
                    if self.apply_pending(renderer) {
                        return self.sprites_after_jump();
                    }
                } else {
                    println!("Esc → 根场景退出");
                    self.exit_requested = true;
                }
            }
            InputEvent::ToggleUi => {
                println!("空格 = 切换 UI 显隐（原版语义，见 docs/31 §3.1）；本模式无 UI 层可切");
            }
            InputEvent::ToggleAuto => println!("自动模式：本模式无对白，忽略"),
            InputEvent::SkipHeld(held) => {
                println!("快进 {}", if held { "按住" } else { "松开" });
            }
            InputEvent::BacklogPrev | InputEvent::BacklogNext => {
                println!("backlog：本模式无 backlog，改成移动选择");
                let d = if event == InputEvent::BacklogPrev {
                    -1
                } else {
                    1
                };
                self.select(d);
            }
            InputEvent::PointerMove { x, y } => {
                // 通过 RatButtonManager 更新悬停焦点（不改正常贴图显示，保持 ptscr00.rat 常态渲染）
                let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
                self.button_mgr
                    .on_mouse_move(&plan, &self.scene.rat, x, y, false);
            }
            InputEvent::Click { x, y } => {
                // 用户实测（2026-12）：「主菜单那些按钮也没有反应」——
                // 之前这里只打一行「待实现」，等于主菜单不可用。
                //
                // 现在真的做命中测试并执行。选中态**视觉**仍未做
                // （`docs/56` 开放项），但「点了有没有反应」与「高亮哪个」
                // 是两件事，后者没做完不应该让前者也不可用。
                self.click_button(x, y);
                // 与 `Confirm` 同样排队换场：这一帧就换掉，不等到下次输入
                if self.apply_pending(renderer) {
                    return self.sprites_after_jump();
                }
            }
            InputEvent::Quit => println!("收到 Quit。"),
        }
        self.sprites()
    }
}

/// 纯函数：当前是否已到达可截图的稳定帧。
///
/// * 默认 / `--tick N`（`playing == false`）：首帧即处于目标 tick，直接稳定；
/// * `--play`（`playing == true`）：需推进到 `tick >= rest_tick`（完整画面到位）。
pub(super) fn is_stable_frame(playing: bool, tick: u32, rest_tick: u32) -> bool {
    !playing || tick >= rest_tick
}

impl SceneState {
    /// 当前加载的场景文件名（例如 `"ptscr00.rat"`）。
    pub(super) fn scene_name(&self) -> &str {
        &self.scene.name
    }

    /// 当前是否已到达可截图的稳定帧（见 [`is_stable_frame`]）。
    pub(super) fn is_shot_ready(&self) -> bool {
        is_stable_frame(self.playing, self.tick, self.rest_tick)
    }
}
