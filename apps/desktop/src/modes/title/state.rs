//! 运行时状态：`--title` 模式下那份被输入回调与逐帧回调共享的可变状态。
//!
//! 职责：`SceneState` 的字段与全部方法（时间轴推进、绘制列表、选中移动、
//! 回车查路由、换场排队与执行）。不负责入口装配（在 `mod.rs`），
//! 也不负责诊断输出（在 `report.rs`）。

use std::time::Instant;

use rt_gfx::{InputEvent, Renderer, SpriteDraw};
use rt_rat_scene::{
    click_sound_index, plan_frame, FocusChange, RatButtonManager, VisualAvailability,
    NOTIFY_HOVER_SOUND,
};

use crate::audio::sys_sfx::SysSfx;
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
    /// 系统音效（悬停 / 确认 / 取消）。
    ///
    /// `None` = 没有音频（容器打不开 / 单元测试 / 无设备）。
    /// 所有播放入口都过 [`Self::play_hover_sfx`] 一类的小函数，所以「没有声音」
    /// 不会让每个调用点都变成一个 `if let` 分支。
    ///
    /// 为什么是 `Option` 而不是「一个什么也不做的 `SysSfx`」：
    /// `SysSfx::open()` 会去开容器（十几毫秒 + 12 个索引），而单测与
    /// `--scene` 预览根本不需要它。`Option` 能直接看出「这次运行有没有音频」。
    sfx: Option<SysSfx>,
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

        let mut button_mgr = RatButtonManager::from_rat_filtered(&scene.rat, |o| o.button_id >= 1);
        // 告诉按钮管理器「这个按钮在容器里到底有哪几张变体贴图」。
        //
        // 这**不是**可选的优化：`visual_for` 的回退链（`Blocked` → `Locked` →
        // `Normal`，见 `docs/97` §1.3(3) 的 `%sb` 缺失分支）就靠这三个布尔。
        // 全都当 `true` 会让「容器里没有 `%sb`」退化成「画一张不存在的图」，
        // 之后在 `sprites()` 里再兜一次底 —— 那是同一个事实写两遍。
        //
        // 实测：`ptscr00.rat` 的按钮只有 `%sf`（`ptbtn00l.t32` / `ptbtn00b.t32`
        // 根本不存在），`poscr01.rat` 的按钮有 `%sf` 与 `%sl` 但没有 `%sb`。
        for (idx, obj) in scene.rat.objects().iter().enumerate() {
            if obj.button_id < 1 {
                continue;
            }
            let Some(base) = scene.object_texture_name(idx) else {
                continue;
            };
            button_mgr.set_available_visuals(
                obj.button_id,
                VisualAvailability {
                    focus: scene.variant(base, 'f').is_some(),
                    lock: scene.variant(base, 'l').is_some(),
                    block: scene.variant(base, 'b').is_some(),
                },
            );
        }

        Self {
            scene,
            tick: start_tick,
            rest_tick,
            playing,
            started: None,
            elapsed_secs: 0.0,
            buttons,
            button_mgr,
            sfx: None,
            selected: 0,
            pending: None,
            history: Vec::new(),
            exit_requested: false,
            new_game_requested: false,
        }
    }

    /// 挂上系统音效播放器（由 `windowed_title` 在 `on_ready` 里调用）。
    ///
    /// 单独一个方法而不是 `new` 的参数：`new` 被 `apply_pending` 在**换场**时
    /// 重调（那时要重建整个状态），而 `SysSfx` 属于**窗口**（一个事件循环一个），
    /// 跨场景不重建。把两者拆开，「谁拥有音频」就不会随换场发生变化。
    pub(super) fn attach_sfx(&mut self, sfx: SysSfx) {
        self.sfx = Some(sfx);
    }

    /// 播悬停音效（`se_id = 0` → `ses_0001.wav`）。
    ///
    /// 依据 `docs/97` §2.2：`SetFocus`（`0x62093A70`）在 `flags & 0x1000` 时
    /// `PostMessageA(hwnd, 0x484A, 0, 0)` → `PlaySysSE(0)`。
    fn play_hover_sfx(&mut self) {
        if let Some(sfx) = self.sfx.as_mut() {
            sfx.play_hover();
        }
    }

    /// 播确认音效（`se_id = 1` → `ses_0003.wav`）。
    fn play_confirm_sfx(&mut self) {
        if let Some(sfx) = self.sfx.as_mut() {
            sfx.play_confirm();
        }
    }

    /// 播取消音效（`se_id = 2` → `ses_0002.wav`）。
    fn play_cancel_sfx(&mut self) {
        if let Some(sfx) = self.sfx.as_mut() {
            sfx.play_cancel();
        }
    }

    /// 按按钮提交时的 `notify_flags` 决定该播哪个音效。
    ///
    /// 判据只有一处（[`ButtonCommit::click_sound_index`]，对应 `0x62093D15` /
    /// `0x404AC6`），这里只是把 `Option<u8>` 翻成哪个播放方法：
    /// `Some(1)` → 确认（`ses_0003.wav`），`Some(2)` → 取消（`ses_0002.wav`）。
    fn play_commit_sfx(&mut self, notify_flags: u32) {
        match click_sound_index(notify_flags) {
            Some(1) => self.play_confirm_sfx(),
            Some(2) => self.play_cancel_sfx(),
            _ => {}
        }
    }

    /// 悬停焦点变化 → 按需播悬停音效。
    ///
    /// 两道判据，缺一不可：
    /// 1. **焦点真的新落到某个按钮上**（[`FocusChange::entered`]）——
    ///    `KillFocus` 不发 `0x484A`（`docs/97` §1.3(1)）；
    /// 2. 那个按钮的 `notify_flags & 0x1000`（`test ah, 0x10` @ `0x62093AAF`）。
    ///
    /// 第 2 条不能省：「悬停就响」会让不带 `0x1000` 的按钮也出声，而那正是
    /// `bit4/5/6`（`0x1000`/`0x2000`/`0x4000`）这套通知位存在的理由。
    fn handle_focus_change(&mut self, change: FocusChange) {
        let Some(button_id) = change.entered() else {
            return;
        };
        let notify_flags = self
            .button_mgr
            .button(button_id)
            .map(|e| e.notify_flags)
            .unwrap_or(0);
        if notify_flags & NOTIFY_HOVER_SOUND != 0 {
            self.play_hover_sfx();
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
    ///
    /// # 按钮四态贴图（第 1 层 A）
    ///
    /// 按钮对象的贴图**不再固定是 `.rat` 里那个名字**：先问
    /// [`RatButtonManager::visual_for`]（`Blocked > Locked > Focus > Normal`），
    /// 再取对应的 `%sf` / `%sl` / `%sb` 变体。变体在容器里不存在时**回退常态** ——
    /// 这不是「兜底代码」，而是原版行为：`OpenGObj` 找不到就把该态降级
    /// （`docs/97` §1.2 的三次 `test eax, eax / je` 跳过分支）。
    pub(super) fn sprites(&self) -> Vec<SpriteDraw> {
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        let mut out = Vec::with_capacity(plan.quads.len());
        for quad in plan.visible_quads() {
            let Some(Some(base_id)) = self.scene.ids.get(quad.texture) else {
                // 没上传（不是贴图 / 解不开）：理论上 visible 已经是 false，
                // 这里再挡一次，免得把「拿不到的纹理」提交上去
                continue;
            };
            // 变体命中就用变体（位置同样是 dest 的左上角，尺寸见 `button_draw`）
            let (id, w, h) = self
                .button_draw(quad)
                .unwrap_or((*base_id, quad.dest.w, quad.dest.h));
            out.push(SpriteDraw {
                // 位置全在 dest 里，**不要**碰 center_x/y（那是旋转中心，不是 w/2）
                size: Some((w as f32, h as f32)),
                // rt-gfx 只有 `with_alpha`，没有 `with_size` 的 builder，
                // size 是公开字段，用结构体更新语法保留 `new` 的其余默认值
                ..SpriteDraw::new(id, quad.dest.x as f32, quad.dest.y as f32).with_alpha(quad.alpha)
            });
        }
        out
    }

    /// 这个四边形该用哪张贴图、画多大。返回 `None` = 用常态贴图与 `dest` 原尺寸。
    ///
    /// # 判据链（每一环都有出处）
    ///
    /// ```text
    /// quad.source_object → 对象 → button_id < 0 ?                → None（不是按钮）
    ///                    → button_mgr.visual_for(button_id)      → docs/97 §1.1 四态
    ///                    → ButtonVisual::suffix()                → 'f' / 'l' / 'b'
    ///                    → LoadedScene::variant(base, suffix)    → 容器里有没有这张图
    /// ```
    ///
    /// # 尺寸为什么按「同样的 stretch 百分比」重算，而不是直接用 `dest`
    ///
    /// `%sf` / `%sl` / `%sb` 是**独立贴图**，尺寸可以和常态不同 —— 实测
    /// `pobtn01.t32` 是 68×25，`pobtn01f.t32` 是 78×35（高亮版带一圈金框）。
    /// 若把变体硬塞进常态的 `dest`，它会被压扁成错的形状（看起来像「图没对齐」）。
    ///
    /// 但变体的**锚点仍是 `ptX/ptY`**：`plan_frame` 的几何就是「左上角锚定的
    /// 贴图尺寸 × 关键帧 stretch%」（`rt-rat-scene/src/plan.rs` 的几何一节），
    /// 而动态换图时 `ApplyVisual`（`0x62092C60`）也是**复制变换矩阵并调整位置**
    /// 而不是重新读关键帧。所以按同一比例缩放是最贴近证据的做法。
    /// 具体的「复制矩阵」细节（是否居中偏移）**未确认**，这里不做偏移。
    fn button_draw(&self, quad: &rt_rat_scene::SceneQuad) -> Option<(rt_gfx::TextureId, u32, u32)> {
        let obj = self.scene.rat.objects().get(quad.source_object)?;
        if obj.button_id < 0 {
            return None;
        }
        let suffix = self.button_mgr.visual_for(obj.button_id).suffix()?;
        let base_name = self.scene.object_texture_name(quad.source_object)?;
        let (id, vw, vh) = self.scene.variant(base_name, suffix)?;
        let base_size = self.scene.table.size_of(base_name)?;
        let (w, h) = scaled_variant_size(base_size, (vw, vh), (quad.dest.w, quad.dest.h));
        Some((id, w, h))
    }

    /// 当前选中按钮的显示文字（没有按钮时给占位）。
    pub(super) fn selected_label(&self) -> String {
        match self.buttons.get(self.selected) {
            Some((id, _, label)) => format!("buttonID {id} · {label}"),
            None => "(场景里没有按钮)".to_owned(),
        }
    }

    /// 选中项移动 `delta` 格，绕回两端，并**同步按钮焦点**（键盘导航）。
    ///
    /// # 选中态视觉（第 1 层 A 已接上）
    ///
    /// 以前这里只打印、画面不变。现在有依据了：原版键盘导航（`0x620934C0`）
    /// 找到下一个 `CanFocus` 按钮后调 `SetFocus`（`0x62093A70`），
    /// 后者切 `%sf` 贴图并向主窗口投递 `0x484A(0, 0)`（`docs/97` §1.3(1)(4)）。
    /// 所以「选中哪一项」= 「哪个按钮持有焦点」，画面变化由
    /// [`Self::sprites`] 通过 [`RatButtonManager::visual_for`] 自动体现。
    ///
    /// # 为什么焦点变化由 `button_mgr` 自己报，而不是这里记一个旧值
    ///
    /// 上层存一份「上一次的焦点」再对比，就是同一个判据写两遍
    /// （`docs/01` 事故 7 的形状）。[`RatButtonManager::focus_button`] 返回
    /// [`FocusChange`]，`should_play_hover()` 就是「该不该播 `ses_0001.wav`」。
    pub(super) fn select(&mut self, delta: isize) {
        let n = self.buttons.len();
        if n == 0 {
            println!("  这个场景没有按钮（buttonID >= 1 的对象一个都没有）");
            return;
        }
        let cur = self.selected as isize;
        self.selected = (((cur + delta) % n as isize + n as isize) % n as isize) as usize;
        println!(
            "选中 [{}/{}] → {}",
            self.selected + 1,
            n,
            self.selected_label()
        );
        self.sync_focus_to_selected();
    }

    /// 把 `button_mgr` 的焦点对齐到 `selected`，并在真的换了按钮时播悬停音效。
    ///
    /// `selected`（本模块的下标）与 `button_mgr.focused_id()`（原版的
    /// `g_focus_btn_id`）是同一件事的两种表示，但它们的**所有权**不同：
    /// 后者是按钮状态机的一部分（决定贴图与点击提交），前者是本模式的
    /// 键盘导航游标。两者必须在每个改动点同步 —— 所以只有这一个同步函数。
    fn sync_focus_to_selected(&mut self) {
        let Some((button_id, _, _)) = self.buttons.get(self.selected) else {
            return;
        };
        let change = self.button_mgr.focus_button(*button_id);
        self.handle_focus_change(change);
    }

    /// 把 `selected` 对齐到 `button_mgr` 当前焦点（返回是否真的换了按钮）。
    ///
    /// 鼠标路径专用：焦点由 [`RatButtonManager::on_mouse_move_reported`] 决定，
    /// 本模块只让键盘游标跟上。焦点为空时**不**动 `selected` ——
    /// 原版鼠标移出按钮不会把键盘游标重置到第一项，移回来还是原来那项。
    fn sync_selected_to_focus_if_any(&mut self) -> bool {
        match self.button_mgr.focused_id() {
            Some(id) => self.sync_selected_to_focus(id),
            None => false,
        }
    }

    /// 鼠标落在某个按钮上时，把键盘游标也移过去（返回是否真的换了按钮）。
    ///
    /// 不清空 `button_mgr` 的焦点：那是 [`RatButtonManager::on_mouse_move_reported`]
    /// 已经做好的事，这里只负责让 `selected` 跟着走 —— 否则「鼠标悬停 A、
    /// 然后按回车」会确认 B。
    fn sync_selected_to_focus(&mut self, button_id: i32) -> bool {
        let Some(idx) = self.buttons.iter().position(|(id, _, _)| *id == button_id) else {
            return false;
        };
        let changed = idx != self.selected;
        self.selected = idx;
        changed
    }

    /// 鼠标移动（`WM_MOUSEMOVE` → `CApp::OnMouseMove` `0x00404920` → `CGMan::OnMouseMove`
    /// `0x6208AD50`）。
    ///
    /// 三件事，顺序不能换：
    /// 1. `on_mouse_move_reported` 更新焦点，并返回「从谁变到谁」；
    /// 2. `selected` 跟上焦点（否则「悬停 A 然后按回车」会确认 B）；
    /// 3. 焦点**新落到某个按钮上**时播悬停音效（`0x484A(0,0)` → `PlaySysSE(0)`）。
    ///
    /// 抽成独立方法（而不是写在 `handle` 里）是为了它能被单测直接调 ——
    /// `handle` 要 `&mut Renderer`，而这条路径其实一点 GPU 都不需要。
    pub(super) fn pointer_move(&mut self, x: f32, y: f32) {
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        let change = self
            .button_mgr
            .on_mouse_move_reported(&plan, &self.scene.rat, x, y, false);
        let changed_button = self.sync_selected_to_focus_if_any();
        self.handle_focus_change(change);
        if changed_button {
            println!("  选中项跟随鼠标 → {}", self.selected_label());
        }
    }

    /// `Esc` / 返回：**先播取消音效**（`se_id = 2` → `ses_0002.wav`），
    /// 再决定「排队返回上级」还是「请求退出窗口」。
    ///
    /// 返回值：`Some(上级场景名)` = 排了一个 `Pop`（调用方负责真的换场，
    /// 因为换场要 `&mut Renderer`）；`None` = 根场景，已置 `exit_requested`。
    ///
    /// # 依据（`docs/97` §2.3）
    ///
    /// * `SAVELOAD` 的虚表 `[13]`（`0x00416120`）捕获 `VK_ESCAPE` 后**直呼**
    ///   `PlaySysSE(2)`（`0x00416137`），再模拟点击返回按钮；
    /// * `TITLE` 在 `0x00419F20` 区域于 `0x00419F3D` 同样直呼 `PlaySysSE(2)`。
    ///
    /// 所以「Esc 返回」与「Esc 退出」都响同一个音 —— 判据只有「按了 Esc」这一条。
    pub(super) fn request_cancel(&mut self) -> Option<String> {
        self.play_cancel_sfx();
        // 在子界面（如从标题进来的 pfscr00.rat / poscr01.rat）按 Esc 返回上级场景；
        // 在根场景（history 为空）时请求关闭窗口（与原版标题根层一致）。
        match self.history.last().cloned() {
            Some(parent) => {
                println!("Esc → 返回上级场景 {parent}");
                self.pending = Some(PendingJump::Pop(parent.clone()));
                Some(parent)
            }
            None => {
                println!("Esc → 根场景退出");
                self.exit_requested = true;
                None
            }
        }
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

        // 确认音效（`0x484A(1,1)` → `PlaySysSE(1)` → `ses_0003.wav`）。
        //
        // 判据取自**按钮自己的** `notify_flags`（`.rat` 的 `state & 0x7000`），
        // 而不是「按了回车就响一声」：标题按钮实测 `state = 0x3002`
        // （`0x1000|0x2000`），带确认位；而 `0x4000` 的按钮（如
        // `pfscr00.rat` 的返回键在别的场景）发的是 `0x484A(1,0)` → `SE 2`。
        // 写死成「确认就播 1」会让这两类按钮听起来一样，那是编出来的行为。
        let notify_flags = self
            .button_mgr
            .button(button_id)
            .map(|e| e.notify_flags)
            .unwrap_or(0);
        self.play_commit_sfx(notify_flags);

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
                // 音频属于**窗口**而不是场景：换场不该重开设备（`SysSfx::open`
                // 要开 12 个容器的索引，而换场已经要上传一整套新贴图了）。
                // 所以把同一份实例搬过去，而不是 `SceneState::new` 里重建一个。
                next.sfx = self.sfx.take();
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
        // 先只按下 + 移动（不松开）：原版 `OnLButtonDown` 只置捕获位，
        // 焦点仍由 `OnMouseMove` 决定，而「焦点是否变化」正好是悬停音效的判据。
        let plan = plan_frame(&self.scene.rat, self.tick, &self.scene.table);
        if !self.button_mgr.on_lbutton_down(false) {
            // 没有按钮时 `OnLButtonDown` 直接返回 0，原版不会发任何消息
            println!("点击 ({x:.0}, {y:.0}) —— 这个场景没有可点的按钮，忽略");
            return;
        }
        let focus_change =
            self.button_mgr
                .on_mouse_move_reported(&plan, &self.scene.rat, x, y, false);
        // 鼠标移到按钮上 → 该按钮的 `%sf`（`SetFocus`）+ 悬停音效（`0x484A(0,0)`）
        self.handle_focus_change(focus_change);
        if let Some(focused) = self.button_mgr.focused_id() {
            if self.sync_selected_to_focus(focused) {
                println!("  选中项跟随鼠标 → {}", self.selected_label());
            }
        }
        let Some(commit) = self.button_mgr.on_lbutton_up(false) else {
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
        // 点击的确认音效**不在这里播**：`confirm()` 会按同一个按钮的
        // `notify_flags` 播一次（`0x62093D15` / `0x404AC6` 只发一条 `0x484A`）。
        // 两处都播就会「点一下响两声」—— 这正是「同一判据写两遍」的典型症状。
        debug_assert_eq!(
            commit.notify_flags,
            self.button_mgr
                .button(button_id)
                .map(|e| e.notify_flags)
                .unwrap_or(0)
        );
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
                // 决定「返回上级 / 请求退出」并**先播取消音效**。
                // 抽成 [`Self::request_cancel`] 是为了让这条路径能在没有
                // `Renderer` 的环境里被测到（`on_input` 拿不到 GPU 就没法断言）。
                if self.request_cancel().is_some() && self.apply_pending(renderer) {
                    return self.sprites_after_jump();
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
            InputEvent::PointerMove { x, y } => self.pointer_move(x, y),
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

/// 变体贴图的目标尺寸：按 base 贴图同样的 `stretch%` 重算，而不是套用 base 的 `dest`。
///
/// # 为什么需要它（而不是直接用 `quad.dest.w/h`）
///
/// `%sf` / `%sl` / `%sb` 是**独立贴图**，尺寸可以和常态不同：实测
/// `pobtn01.t32` 68×25、`pobtn01f.t32` 78×35（高亮版带一圈金框）。
/// 把变体硬塞进常态的 `dest` 会被压扁成错的形状 —— 而且那种错看起来
/// 很像「图没对齐」，极难从画面上反推到「尺寸算错」。
///
/// # 算法：从 base 的 `dest` 反解出 stretch 百分比，再乘到变体尺寸上
///
/// ```text
/// percent_x = dest.w / base_w        （plan_frame 里就是 stretch_x / 100）
/// 变体 dest.w = variant_w * percent_x
/// ```
///
/// 这样 base 与变体在同一个关键帧下**共享同一个 stretch**，与 `plan_frame`
/// 对常态贴图做的事完全一致（那一层用的是 `scaled_side(tex_w, stretch_x)`）。
/// 没有用「整数百分比」中转是因为反解出的百分比会丢精度：
/// `scaled_side` 是 `base * percent / 100` 向下取整，反解再乘回去会差 1 像素。
///
/// # 边界
///
/// * `base` 任一维为 0（尺寸未知）：无法反解比例，退回变体原尺寸；
/// * `dest` 任一维为 0：说明这一帧被压扁（真实数据里 `stretch = 0` 有 1364 帧），
///   变体也必须是 0 —— **不许**「至少给 1 像素」，那会让「淡出到不可见」
///   变成「一个 1 像素的亮点」；
/// * 结果钳到 `u32`（正常数据远达不到，但不许溢出）。
pub(super) fn scaled_variant_size(
    base: (u32, u32),
    variant: (u32, u32),
    dest: (u32, u32),
) -> (u32, u32) {
    let axis = |base_side: u32, variant_side: u32, dest_side: u32| -> u32 {
        if dest_side == 0 {
            return 0;
        }
        if base_side == 0 {
            return variant_side;
        }
        let v = u64::from(variant_side) * u64::from(dest_side) / u64::from(base_side);
        u32::try_from(v).unwrap_or(u32::MAX)
    };
    (
        axis(base.0, variant.0, dest.0),
        axis(base.1, variant.1, dest.1),
    )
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

/// 单测用的最小只读/可变访问器。
///
/// # 为什么需要它们
///
/// `sprites()` 是「按 `visual_for(id)` 换贴图」这件事的**唯一**落地点，
/// 而它需要一个 `LoadedScene`（含 GPU 句柄）。`LoadedScene` 的字段都是纯数据
/// （`TextureId` 只是 `u32`），所以完全可以手工造一个来断言「提交了哪张贴图」。
///
/// 没有这些访问器，唯一的做法就是把 `SceneState` 的私有字段改成 `pub(super)`，
/// 那会把「谁能改按钮管理器」这件事从类型上抹掉。测试用的小门比永久开放的字段好。
#[cfg(test)]
impl SceneState {
    /// 场景描述表（造 `ScenePlan` 用）。
    pub(super) fn rat_test(&self) -> fmt_rat::Rat {
        self.scene.rat.clone()
    }

    /// 贴图尺寸表（造 `ScenePlan` 用）。
    pub(super) fn table_test(&self) -> rt_rat_scene::TextureTable {
        self.scene.table.clone()
    }

    /// 按钮状态机（`fx` 用）。
    pub(super) fn button_mgr_test(&mut self) -> &mut RatButtonManager {
        &mut self.button_mgr
    }

    /// 当前某个 `button_id` 的显示态。
    pub(super) fn visual_for_test(&self, button_id: i32) -> rt_rat_scene::ButtonVisual {
        self.button_mgr.visual_for(button_id)
    }

    /// 某个 base 贴图的某个变体的 GPU 句柄（测试用）。
    pub(super) fn variant_handle_for_test(
        &self,
        base: &str,
        suffix: char,
    ) -> Option<rt_gfx::TextureId> {
        self.scene.variant(base, suffix).map(|(id, _, _)| id)
    }

    /// 给状态挂上一个「没有容器」的 `SysSfx`（测试用）。
    ///
    /// 没有容器意味着**不会真的起播放线程**，但 `counts()` 里的 `requested`
    /// 会如实累加 —— 于是「哪个事件应该播哪个音效」可以被精确断言，
    /// 而不需要声卡、也不会在 CI 上真的发出声音。
    pub(super) fn attach_silent_sfx_for_test(&mut self) {
        self.sfx = Some(SysSfx::open_with(Err("测试用：没有容器".to_owned())));
    }

    /// 至今请求过的 (悬停, 确认, 取消) 次数（测试用；没挂音效时全是 0）。
    pub(super) fn sfx_play_counts_for_test(&self) -> (u64, u64, u64) {
        match self.sfx.as_ref() {
            Some(sfx) => sfx.play_counts(),
            None => (0, 0, 0),
        }
    }

    /// 当前是否有按钮焦点（测试用）。
    pub(super) fn focused_button_for_test(&self) -> Option<i32> {
        self.button_mgr.focused_id()
    }

    /// 当前键盘游标指向的 `button_id`（测试用）。
    pub(super) fn selected_button_for_test(&self) -> Option<i32> {
        self.buttons.get(self.selected).map(|(id, _, _)| *id)
    }

}

impl SceneState {
    /// 取走音效实例（用于收尾统计 / 复现 `apply_pending` 换场时的那一步搬移）。
    ///
    /// 「取走」而不是「借用一下」：收尾要停三路并等线程，那需要所有权
    /// （`stop_all` 要 `&mut`，而线程句柄本来就不该留在已关闭的窗口里）。
    pub(super) fn take_sfx(&mut self) -> Option<SysSfx> {
        self.sfx.take()
    }
}
