//! 运行时状态：`--title` 模式下那份被输入回调与逐帧回调共享的可变状态。
//!
//! 职责：`SceneState` 的字段与全部方法（时间轴推进、绘制列表、选中移动、
//! 回车查路由、换场排队与执行）。不负责入口装配（在 `mod.rs`），
//! 也不负责诊断输出（在 `report.rs`）。

use std::time::Instant;

use rt_gfx::{InputEvent, Renderer, SpriteDraw};
use rt_rat_scene::plan_frame;

use crate::modes::router;

use super::anim::{initial_tick, rest_tick_for};
use super::label::label_for;
use super::load::{load_scene, LoadedScene};
use super::report::JumpReport;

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
    /// 当前选中的按钮在 `buttons` 里的下标
    selected: usize,
    /// 待换的场景条目名（`poscr01.rat` …）。`Some` 表示「这一帧之后要换」。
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
    pending: Option<String>,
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
}

impl SceneState {
    /// 用加载好的场景起一个状态。
    ///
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

        Self {
            scene,
            tick: start_tick,
            rest_tick,
            playing,
            started: None,
            elapsed_secs: 0.0,
            buttons,
            selected: 0,
            pending: None,
            exit_requested: false,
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

        let report = self.route_for_button(button_id);
        report.print();

        // ---- 退出确认框：「退出」按钮的真语义 ----
        //
        // 标题菜单第 5 项「退出」路由到**对话框**（`pdscr00.rat` 的
        // `DialogVariant::Exit`），不是直接退程序。见
        // `tests.rs::button_five_jumps_to_the_exit_dialog_not_out_of_the_app`。
        //
        // 原版点「是」才退、点「否」回标题。我们的对话框还没有交互
        // （`DialogVariant` 目前只用于打印），所以这里取**最保守**的做法：
        //
        // * 只**请求**退出，不在这里直接 `std::process::exit`
        // * 真正的退出由 `rt-gfx` 在**这一帧画完之后**执行
        //
        // # 为什么不直接退出
        //
        // 与 `rt_gfx::ExitHandle` 的文档同一条理由：此刻可能已经
        // `begin_frame()` 但还没 `end_frame()`，中途退会在不完整的帧上走，
        // 部分驱动会黑屏或丢设备。所以只置位，让事件循环在干净的时机退。
        if report.variant == Some(router::DialogVariant::Exit.key()) {
            println!("             → 这是**退出确认框**；本移植直接当作「是」处理");
            println!("               （对话框交互未实现，原版会先问「是/否」）");
            self.exit_requested = true;
            return;
        }

        match (&report.entry, &report.error) {
            (Some(entry), _) => {
                // 目标就是当前场景：不重载，避免闪一下
                if entry.eq_ignore_ascii_case(&self.scene.name) {
                    println!("             （已经是这张场景，不重复加载）");
                    return;
                }
                println!("             → 下一帧换成 {entry}（原版的淡出->换场时序未确定）");
                self.pending = Some(entry.clone());
            }
            (None, _) => {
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
        let Some(entry) = self.pending.take() else {
            return false;
        };
        match load_scene(&entry, renderer) {
            Ok(loaded) => {
                println!("=== 场景切换 → {} ===", loaded.name);
                let mut next = SceneState::new(loaded, None, false);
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
                // Esc 在这里走 App 的默认行为（exit_on_escape = true）：直接退出。
                // 默认值为 false 的模式（--interactive）才需要自己处理 Cancel。
                println!("Cancel（Esc 会直接退出，不会走到这里）");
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
            InputEvent::PointerMove { .. } => {
                // 光标移动：本模式不做命中测试（选中态视觉还没定），
                // 但这一刻要重算画面，所以照常返回绘制列表
            }
            InputEvent::Click { x, y } => {
                println!("点击 ({x:.0}, {y:.0}) —— 鼠标命中测试待实现（选中态视觉未定）");
            }
            InputEvent::Quit => println!("收到 Quit。"),
        }
        self.sprites()
    }
}
