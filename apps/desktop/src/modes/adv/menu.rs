//! 菜单态：`Esc` 第④级（`adv+0x13C = 1`）进去的那个暂停菜单。
//!
//! # `adv+0x13C` 到底是什么 —— 已确认是「请求去菜单」
//!
//! 它不是「禁止推进」，也不是 UI 标志。**它有两个消费者，都调同一个函数。**
//! 机器码见 [`docs/31-输入映射.md`] §3.2 与 [`docs/58`] §5：
//!
//! ```asm
//! ; ---- 写点：ADV 的 Esc 第④级 ----
//! 00423C55  cmp eax, 5 / je                  ; state ∈ {5,6}?
//! 00423C5A  cmp eax, 6 / jne 0x423C72
//! 00423C5F  mov eax, [esi+0x148]
//! 00423C65  cmp dword [eax+0x34], 3          ; 且 [txt+0x34] == 3
//! 00423C6B  mov byte [esi+0x13c], 1          ; ★ 置「请求去菜单」
//!
//! ; ---- 消费者 1：sub_424970（ADV 每帧 state 3）----
//! 00424CC2  mov eax, [ebp+0x134]             ; 当前状态
//! 00424CCD  cmp eax, 3 / jne 0x424CF1
//! 00424CD1  cmp byte [ebp+0x13c], bl         ; 13C != 0 ?
//! 00424CD7  je 0x424CF1
//! 00424CDB  call sub_4290F0                  ; ★ 真的进菜单
//!
//! ; ---- 消费者 2：sub_428830 ----
//! 004288A6  mov al, byte [esi+0x13c]
//! 004288AC  test al, al / je 0x4288BE
//! 004288B2  call sub_4290F0                  ; ★ 同一条出口
//! ```
//!
//! # `sub_4290F0` 写的是「模式四元组」→ 场景 16 = `menu`
//!
//! ```asm
//! 00429137  mov dl, [ebp+0x13d]    ; 另一个字节（0 = 普通入口）
//! 00429141  mov edx, [ebp+4]       ; game
//! 00429144  setne cl               ; cl = (adv+0x13D != 0)
//! 00429147  add edx, 0x31C         ; → game+0x31C = 场景请求四元组
//! 0042914D  mov eax, 0x10
//! 00429152  mov esi, 3
//! 0042915C  mov [edx], eax         ; [0] 类型号  = 16
//! 0042915E  add ecx, 6
//! 00429165  mov [edx+4], esi       ; [4]  = 3
//! 00429168  mov [edx+8], edi       ; [8]  = 1
//! 0042916B  mov [edx+0xC], ecx     ; [12] = 6 或 7
//! ```
//!
//! `0x10 = 16`，查 `0x4D43D8` 那张表（[`SceneKind`]）就是 **`menu`**。
//! 所以「Esc 第四级进菜单」这句是对的，而且进的是**一个独立场景**，
//! 不是在当前场景上叠一层。
//!
//! # 菜单场景本身（`docs/29` §3 case 16）
//!
//! ```text
//! sub_405C70 case 16  →  分配 0x1C  →  sub_412740（构造，vtable 0x4D3E84）
//!                                     Init = sub_412840
//! ```
//!
//! `sub_412840` 先按位深取 `TEX32`/`TEX16`（`0x412905 cmp ecx,0x20`），
//! 再用键 `MENU` 取表名、开表、取 `MENU:MENU` 那条 `.rat`：
//!
//! ```text
//! ga_base.tbl [TEX32] MENU → dat\gadat000.pak+Menu.tbl
//! Menu.tbl    [MENU]  MENU → dat\gadat032.pak+pqscr00.rat
//! ```
//!
//! 这条链在 [`crate::modes::router`] 里**早就填好了**（`rule_for(Menu)`），
//! 本模块不重复实现查表，直接走 `router::resolve`。
//!
//! # 五个按钮 → 五个动作（`sub_412C00` 跳表 `jpt_412D0C`）
//!
//! `pqscr00.rat` 实测 5 个按钮，`buttonID` 是 **91..95**，中文标签见
//! `tools/probe_rat.py` 的渲染图（读档 / 存档 / 设置 / 返回主界面 / 关闭）。
//!
//! ```asm
//! 0041277B  mov eax, [esi+8]      ; 场景状态结构
//! 00412C0B  mov ecx, [esi+0x18]   ; 按下时存下的 buttonID（见 0x412D7E）
//! 00412C13  add ecx, -0x5B        ; buttonID - 91
//! 00412C1A  cmp ecx, 3 / ja       ; 越大越界 → 不做（95 走「关闭」那条）
//! 00412C2F  jmp ds:jpt_412D0C[ecx*4]
//! ```
//!
//! | `buttonID` | 标签 | 写的四元组 `{类型, ?, ?, 变体}` | 目标 |
//! |---:|---|---|---|
//! | 91 | 读档 | `{12, 3, 1, 0}` | 场景 12 `load` |
//! | 92 | 存档 | `{13, 3, 1, 0}` | 场景 13 `save` |
//! | 93 | 设置 | `{14, 2, 1, 1}` | 场景 14 `config` |
//! | 94 | 返回主界面 | `{4, 3, 1, 4}` | 场景 4 `dialog`，变体 4 = `go_title`（`0x4D4478` 表） |
//! | 95 | 关闭 | —— | 不写四元组，走 `0x412DE7`：`state = 5` = 退出场景回 ADV |
//!
//! 95 的证据在 `sub_412D60`（按钮消息 `0x48AB`）：
//!
//! ```asm
//! 00412D7B  cmp eax, 0x5B / jb  ret   ; < 91 忽略
//! 00412D83  cmp eax, 0x5E / jbe 0x412D91
//! 00412D88  cmp eax, 0x5F / je  0x412D98   ; 95 → 只做起特效，不置 0x1000000
//! 00412D91  or  dword [esi+0x10], 0x1000000 ; 91..94：置「面板已弹出」
//! 00412D98  ... SetEffect(cm, 2, gobj, 0,0,0)
//! ```
//!
//! 之后 `0x4845`（对象被点选）到了才真正执行：`0x412DCA test eax,0x1000000`，
//! 有该位 → 清掉并 `call sub_412C00`（写四元组）；没有该位 → `0x412DE7 state = 5`。
//! 所以 91..94 是「先去面板、再确定」，95 是「直接退出」。
//!
//! # 菜单里的 Esc（`sub_412D20`，vtable 槽 13）
//!
//! ```asm
//! 00412D20  cmp dword [esp+4], 0x1B
//! 00412D25  jne ret
//! 00412D27  mov eax, [ecx+0x10]
//! 00412D2A  test eax, 0x2000000 / jne ret   ; 已经在收
//! 00412D31  or eax, 0x2000000
//! 00412D38  mov [ecx+0x10], eax
//! 00412D48  call SetEffect(...)             ; 收场特效
//! ```
//!
//! 即 **Esc 在菜单里 = 关闭菜单**，不是再往外退。
//!
//! # 本移植的取舍（诚实标注）
//!
//! 1. **原版是换场景，我们是叠层。** 原版把 ADV 场景整个拆掉、换成场景 16，
//!    退出菜单时再重建 ADV（VM 状态存在 `0xF268`/`0xF26C`）。
//!    本移植只有一个 `AdvScene`，所以菜单是**盖在冻结的 ADV 画面上**。
//!    视觉结果应当接近，但生命周期不同 —— 不要拿它推理原版。
//! 2. **`pqeff00.prm` 半透明黑遮罩（`docs/95` §1.3 已实证）。**
//!    `pqeff00.prm`（`gadat032.pak`，72 字节）是 `CPRMObj`（magic `"PRM "`、
//!    `type = 5` `D3DPT_TRIANGLESTRIP`、`verts = 4`、`RECT = (0, 0, 640, 480)`），
//!    顶点色由 `pqscr00.rat` `obj0` 关键帧 `diffuse` 驱动：入场从 `0x00000000` 渐黑至
//!    `0x7F000000`（alpha 127），退场淡回 `0x00000000`。
//!    本模块为它上传 1×1 纯黑贴图并以 `640×480` 交由 `plan_frame` 插值绘制。
//! 3. **选中态没有视觉。** `pqscr00.rat` 里五个按钮的贴图与关键帧完全同构，
//!    `.rat` 内没有光标对象、没有高亮层。原版靠什么表现当前选中（改 `diffuse`
//!    还是另画一张）**未逆向**，所以这里只打印、不改画面 —— 与
//!    [`crate::modes::title`] 的取向一致。
//!
//! [`docs/31-输入映射.md`]: ../../../../../../docs/31-输入映射.md

use rt_gfx::{InputEvent, Renderer, SpriteDraw};
use rt_rat_scene::{collect_textures, plan_frame, RatButtonManager, TextureTable};

use crate::assets_source::Assets;
use crate::modes::router;
use crate::modes::router::{SceneKind, SceneRequest};

/// 不是贴图的扩展名 —— 它们是**特效参数**，`fmt-image` 解不出来。
///
/// 与 [`super::rat_layer`] 里的同名常量是同一份名单（`.prm` 30 个名字、
/// `.tan` 2 个，见 `fmt-rat` 的 `Object::extension` 文档）。那边是模块私有的
/// `const`，跨模块拿不到；把它改成 `pub(super)` 会动到 `rat_layer.rs`，
/// 那不在本任务的写作用域里，所以这里重抄一份。
const NON_TEXTURE_EXTENSIONS: [&str; 2] = ["prm", "tan"];

// ---------------------------------------------------------------------------
// 按钮 → 动作（纯数据，可单测）
// ---------------------------------------------------------------------------

/// 菜单按钮被确定之后要做什么。
///
/// 每一项都对应原版**写进场景四元组**的一个具体目标；
/// `None` = 这个按钮编号在原版里没有动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuAction {
    /// 91 「读档」→ 场景 12 `load`
    Load,
    /// 92 「存档」→ 场景 13 `save`
    Save,
    /// 93 「设置」→ 场景 14 `config`
    Config,
    /// 94 「返回主界面」→ 场景 4 `dialog` 变体 4 = `go_title`
    GoTitle,
    /// 95 「关闭」→ 不写四元组，`state = 5` 退出场景、回 ADV
    Close,
}

impl MenuAction {
    /// 目标场景类型。`Close` 没有目标（它回 ADV，不是新场景）→ `None`。
    pub(super) fn target(self) -> Option<SceneKind> {
        match self {
            // 四元组里写的类型号：91→12、92→13、93→14、94→4。
            Self::Load => Some(SceneKind::Load),
            Self::Save => Some(SceneKind::Save),
            Self::Config => Some(SceneKind::Config),
            Self::GoTitle => Some(SceneKind::Dialog),
            Self::Close => None,
        }
    }

    /// 日志/报告里的短名。
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Load => "读档",
            Self::Save => "存档",
            Self::Config => "设置",
            Self::GoTitle => "返回主界面",
            Self::Close => "关闭",
        }
    }
}

/// `buttonID` → 动作。**证据是 `sub_412C00` 的跳表 `jpt_412D0C`。**
///
/// 表里存的是**裸 buttonID**（`.rat` 里的那个字段），不是数组下标：
/// `pqscr00.rat` 实测 `buttonID` 是 91..95（`ptscr00.rat` 则是 1..5，
/// 所以两张场景**不能共用**一张「第几个按钮」的表）。
pub(super) const MENU_BUTTON_FORWARD: [(i32, MenuAction); 5] = [
    (91, MenuAction::Load),
    (92, MenuAction::Save),
    (93, MenuAction::Config),
    (94, MenuAction::GoTitle),
    (95, MenuAction::Close),
];

/// 按 `buttonID` 查动作。查不到返回 `None`（**不兜底**成关菜单）。
pub(super) fn action_for_button(button_id: i32) -> Option<MenuAction> {
    MENU_BUTTON_FORWARD
        .iter()
        .find(|(id, _)| *id == button_id)
        .map(|(_, a)| *a)
}

// ---------------------------------------------------------------------------
// 一个输入事件在菜单态里的结果
// ---------------------------------------------------------------------------

/// [`Menu::handle`] 的返回值。调用方（[`super::AdvScene`]）照着做。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuEvent {
    /// 这个事件与菜单无关，或只是移动了选中项 —— 画面不变（菜单本来就是冻结的）
    Ignored,
    /// 玩家选了「关闭」：退出菜单，回 ADV
    Close,
    /// 玩家选了别的项：原版会切场景，本移植尚未实现那些场景
    Chosen(MenuAction),
}

// ---------------------------------------------------------------------------
// 已加载的菜单场景（要 GPU）
// ---------------------------------------------------------------------------

/// `Iks2DGrp!0x62094AAA` 单次 `Update` 最多步进 3 帧（`cmp edi, 3`）。
const MAX_STEPS_PER_TICK: u32 = 3;

/// `pqeff00.prm` 4 顶点全屏纯黑遮罩（`docs/95` §1.3）。
const MENU_MASK_PRM: &str = "pqeff00.prm";

/// 菜单动画阶段（`docs/95` §1.3：`SetEffect(1)` 入场 → 停驻 → `SetEffect(2)` 退场）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuPhase {
    /// 入场动画 `t = 0..=enter_end`（`pqscr00.rat` 为 `0..=11`）。动画期间按钮不可点。
    Entering,
    /// 入场完成，停驻在 `enter_end`（`11`），响应鼠标与键盘确认。
    Ready,
    /// 退场动画 `t = enter_end..=exit_end`（`11..=23`），播完自动关闭菜单（防重入）。
    Exiting,
}

/// 已加载好、贴图已在 GPU 上的菜单 `.rat`。
struct MenuScene {
    /// 描述表
    rat: fmt_rat::Rat,
    /// 贴图名 → 尺寸
    table: TextureTable,
    /// 与 [`collect_textures`] 同下标：GPU 句柄
    ids: Vec<Option<rt_gfx::TextureId>>,
    /// 每帧毫秒（`rat.millis_per_frame`），0 时按 16 兜底
    ms_per_frame: u32,
    /// 入场动画停驻 tick（`rat.fade_in` = 11，0 时兜底 [`rest_tick`]）
    enter_end: u32,
    /// 退场动画结束 tick（`rat.end_tick()` = 23）
    exit_end: u32,
    /// 当前播放阶段（入场 / 停驻 / 退场）
    phase: MenuPhase,
    /// 当前 tick
    tick: u32,
    /// 毫秒累加余数 —— 与 `.rat` 的 `CGRatObj +0xA8` 同一套算法
    /// （[`super::rat_layer::RatScene`] 的注释里有机器码出处）。
    remainder_ms: u32,
    /// 统一 `.rat` 按钮状态机（M1/M2：菜单场景启用独占模式 `SetRatExclusiveMode(true)`）。
    button_mgr: RatButtonManager,
}

impl MenuScene {
    /// 推进 `dt` 秒。返回 `true` 表示退场动画刚播完，宿主应关闭菜单。
    fn advance(&mut self, dt: f32) -> bool {
        if self.phase == MenuPhase::Ready {
            return false;
        }
        self.remainder_ms += (dt.max(0.0) * 1000.0) as u32;
        let steps = (self.remainder_ms / self.ms_per_frame).min(MAX_STEPS_PER_TICK);
        self.remainder_ms %= self.ms_per_frame;
        if steps == 0 {
            return false;
        }
        match self.phase {
            MenuPhase::Entering => {
                self.tick = (self.tick + steps).min(self.enter_end);
                if self.tick >= self.enter_end {
                    self.phase = MenuPhase::Ready;
                }
                false
            }
            MenuPhase::Ready => false,
            MenuPhase::Exiting => {
                self.tick = (self.tick + steps).min(self.exit_end);
                self.tick >= self.exit_end
            }
        }
    }

    /// 触发退场动画（`SetEffect(2)`：`0x620947C2` 直接跳至 `fade_in` 并向 `fade_out` 推进）。
    ///
    /// 防重入：已在退场时不重置位置（对应 `sub_412D20` `0x02000000`）。
    fn start_exit(&mut self) {
        if self.phase == MenuPhase::Exiting {
            return;
        }
        self.phase = MenuPhase::Exiting;
        self.tick = self.enter_end;
        self.remainder_ms = 0;
    }

    /// 这一帧要画的精灵。
    fn sprites(&self) -> Vec<SpriteDraw> {
        let plan = plan_frame(&self.rat, self.tick, &self.table);
        let mut out = Vec::with_capacity(plan.quads.len());
        for quad in plan.visible_quads() {
            let Some(Some(id)) = self.ids.get(quad.texture) else {
                continue;
            };
            out.push(SpriteDraw {
                size: Some((quad.dest.w as f32, quad.dest.h as f32)),
                ..SpriteDraw::new(*id, quad.dest.x as f32, quad.dest.y as f32)
                    .with_alpha(quad.alpha)
            });
        }
        out
    }

    /// 屏幕点 `(x, y)` 命中了哪个按钮 → 它的 `buttonID`（经 `RatButtonManager` / `CGMan::PtCanClick`）。
    ///
    /// # 这是原版的行为，不是自创的
    ///
    /// 原版菜单收到的消息 `0x4845` 就是「某个对象被点选」，
    /// `wParam` **直接就是那个对象的 `buttonID`**（`sub_412D60`：`mov [esi+0x18], eax`）。
    /// 也就是说**命中测试在引擎层就做完了**，场景只负责拿 `buttonID` 去查表。
    /// 这里委托给 `rt_rat_scene::RatButtonManager`：用这一帧真实的目标矩形（`plan_frame` 的 `dest`）
    /// 做逆绘制序 `CGMan::PtCanClick` 命中测试，再反查 `.rat` 里的 `buttonID`。
    ///
    /// # 为什么不「点哪里都算确定」
    ///
    /// 早先的实现把 `Click` 无条件当 `Confirm` —— 点一下屏幕角落也会执行
    /// 当前选中项。这是**假的交互**：原版点空白处什么都不会发生。
    /// 实机日志里能看到连点三下就执行了三次「读档」，正是这个 bug。
    ///
    /// # 用哪一帧的矩形
    ///
    /// 用**当前这一帧**（`self.tick`），不是最终定格帧 —— 玩家点的是他此刻
    /// 看到的东西。入场动画期间按钮还在伸缩，这时点中的区域本来就该跟着变。
    #[cfg(test)]
    fn hit_test(&self, x: f32, y: f32) -> Option<i32> {
        let plan = plan_frame(&self.rat, self.tick, &self.table);
        self.button_mgr.hit_test(&plan, &self.rat, x, y)
    }

    /// 指针移动：经 `RatButtonManager::on_mouse_move` 更新焦点按钮。
    fn on_pointer_move(&mut self, x: f32, y: f32) -> Option<i32> {
        let plan = plan_frame(&self.rat, self.tick, &self.table);
        self.button_mgr.on_mouse_move(&plan, &self.rat, x, y, false)
    }

    /// 鼠标点击：经 `RatButtonManager::click_at`（down + move + up）提交命中的按钮 ID。
    fn click(&mut self, x: f32, y: f32) -> Option<i32> {
        let plan = plan_frame(&self.rat, self.tick, &self.table);
        self.button_mgr
            .click_at(&plan, &self.rat, x, y, false)
            .map(|c| c.button_id)
    }
}

/// 入场动画的定格 tick：`0..=end_tick` 里「可见四边形最多、总缩放最接近 100%、
/// 并列取最早」的那一帧。
///
/// # 为什么不能停在 `end_tick - 1`
///
/// `pqscr00.rat` 的 `fade_out = 23`，而五个按钮在 t=14..17 被压扁到
/// `stretch=(300,0)` —— 停在 22 是一屏空白。真正的完整画面在 t≈10
/// （`tools/probe_rat.py --pak 32 --name pqscr00.rat --frame 12` 的实测输出：
/// 所有对象 `stretch=(100,100)`、`diffuse=FFFFFFFF`）。
///
/// 这套三级比较与 [`crate::modes::title::anim`] 的 `best_visible_tick`
/// **同一条规则**，但那边是 `pub(super)` 拿不到，所以这里独立一份。
/// 规则本身是**启发式**：原版的停帧逻辑未逆向，这样选只是为了「打开就能看到
/// 一张有意义的图」，不是为了复现原版。
fn rest_tick(rat: &fmt_rat::Rat, table: &TextureTable) -> u32 {
    let mut best = (0u32, 0usize, i64::MAX);
    for t in 0..=rat.end_tick() {
        let plan = plan_frame(rat, t, table);
        let visible: Vec<&rt_rat_scene::SceneQuad> = plan.visible_quads().collect();
        let count = visible.len();
        if count == 0 {
            continue;
        }
        let deviation: i64 = visible
            .iter()
            .map(|q| match rat.sample(q.source_object, t) {
                Some(k) => {
                    i64::from((k.stretch_x - rt_rat_scene::PERCENT).abs())
                        + i64::from((k.stretch_y - rt_rat_scene::PERCENT).abs())
                }
                None => 0,
            })
            .sum();
        let better = count > best.1 || (count == best.1 && deviation < best.2);
        if better {
            best = (t, count, deviation);
        }
    }
    best.0
}

// ---------------------------------------------------------------------------
// 菜单态本身
// ---------------------------------------------------------------------------

/// ESL 第④级进去的菜单。`state` 为 `Some` 就是「菜单开着」。
///
/// # 为什么把「请求」与「加载」分开
///
/// `Esc` 的处理在 [`super::AdvScene::handle`] 里，那里**只有 `&mut self`，
/// 没有 `Renderer`** —— 而加载菜单要上传贴图。所以 `Esc` 只置
/// [`Self::pending_open`]，真正的加载发生在拿到 GPU 的
/// [`Self::sync`]（由 `sprites()` 每帧调用一次）。
///
/// 这与 [`super::AdvScene::apply_pending_rat_commands`] 是同一个模式：
/// 「状态在输入里改，副作用在绘制前做」。
pub(super) struct Menu {
    /// 菜单**逻辑上开着**（含「已请求、还没加载完」那一小段）。
    ///
    /// 与 [`Self::scene`] 分开：`scene` 是「资源到了没有」，`open` 是「菜单开着吗」。
    /// 合成一个 `Option` 会让「请求了但还在加载」这段时间无法和「完全没开」区分 ——
    /// 而那段时间里 Esc 必须被菜单吃掉，否则会穿透到 ADV 的其它层级。
    open: bool,
    /// 已置位、但还没加载的「打开菜单」请求。
    pending_open: bool,
    /// 已加载的菜单场景。`None` = 还没加载，或加载失败。
    scene: Option<MenuScene>,
    /// 按钮列表：按 `buttonID` 升序的 `(button_id, MenuAction)`。
    buttons: Vec<(i32, MenuAction)>,
    /// 当前选中的下标。
    selected: usize,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    /// 关着、什么都没加载的初始态。
    pub(super) fn new() -> Self {
        Self {
            open: false,
            pending_open: false,
            scene: None,
            buttons: Vec::new(),
            selected: 0,
        }
    }

    /// 菜单是否开着（含「已请求但还没加载完」）。
    ///
    /// 请求阶段也算开着：否则那一小段时间里 Esc 会穿透到 ADV 的其它层级。
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// 请求打开菜单（`adv+0x13C = 1` 的等价物）。
    ///
    /// 重复请求无副作用 —— 原版那个字节也只能是 0 或 1。
    pub(super) fn request_open(&mut self) {
        self.open = true;
        self.pending_open = true;
    }

    /// 立刻关掉（不播收场动画）。
    ///
    /// 原版 `sub_412D20` 的 Esc 会先起一个收场特效再 `state = 5`；
    /// 我们的菜单不是独立场景、也没有那个特效对象，所以直接丢。
    /// 这是**已知差异**，记在模块文档的取舍一节。
    pub(super) fn close(&mut self) {
        self.open = false;
        self.pending_open = false;
        self.scene = None;
        self.buttons.clear();
        self.selected = 0;
    }

    /// 若有待加载的打开请求，就现在加载。返回 `true` = 状态变了。
    ///
    /// 加载失败**不静默**：打一行原因然后回到关着 —— 一个「按了 Esc 没反应」
    /// 的菜单比一个「按了 Esc 报错说资源缺」的菜单难查得多。
    pub(super) fn sync(&mut self, assets: Option<&Assets>, renderer: &mut Renderer) -> bool {
        if !self.pending_open {
            return false;
        }
        self.pending_open = false;

        let Some(assets) = assets else {
            eprintln!("  [菜单] 资源入口不可用，菜单无法打开（Esc 无效）");
            return true;
        };

        match load_menu(assets, renderer) {
            Ok((scene, buttons)) => {
                println!(
                    "  [菜单] 进入菜单态（原版 `adv+0x13C=1` → `sub_4290F0` → 场景 16 `menu`）"
                );
                println!(
                    "         pqscr00.rat：{} 个对象 / {} 个按钮 / priority {}",
                    scene.rat.num_objects(),
                    buttons.len(),
                    scene.rat.priority
                );
                for (id, action) in &buttons {
                    println!("           buttonID {id} → {}", action.label());
                }
                println!(
                    "         选中态视觉未实现（`.rat` 内没有高亮层，原版做法未逆向）；\
                     只打印不改画面"
                );
                self.scene = Some(scene);
                self.buttons = buttons;
                self.selected = 0;
            }
            Err(why) => {
                eprintln!("  [菜单] 加载失败：{why}");
                eprintln!("         菜单不会出现（Esc 这一级等于空操作）");
                // **把 `open` 也清掉**：不清的话菜单永远处于「开着但没场景」，
                // `handle` 会把所有输入都吞掉 —— 玩家会觉得键盘坏了。
                self.open = false;
            }
        }
        true
    }

    /// 推进菜单入场/退场动画；退场播完时自动关菜单恢复 ADV。
    pub(super) fn tick(&mut self, dt: f32) {
        let exit_done = match self.scene.as_mut() {
            Some(scene) => scene.advance(dt),
            None => false,
        };
        if exit_done {
            println!("  [菜单] 退场动画完成（t={}/{})，恢复 ADV", self.scene.as_ref().map_or(0, |s| s.tick), self.scene.as_ref().map_or(0, |s| s.exit_end));
            self.close();
        }
    }

    /// 菜单这一帧的精灵。菜单不是独立场景，所以这些精灵由
    /// [`super::AdvScene::sprites`] **追加在最后**（= 压在最上层）。
    pub(super) fn sprites(&self) -> Vec<SpriteDraw> {
        match &self.scene {
            Some(scene) => scene.sprites(),
            None => Vec::new(),
        }
    }

    /// 处理一个输入事件。
    ///
    /// 菜单开着时**所有**事件都归这里，不再往下传给 ADV ——
    /// 原版此刻 ADV 场景已经不存在了，任何穿透都是无意义的。
    pub(super) fn handle(&mut self, event: InputEvent) -> MenuEvent {
        // 还没加载完（GPU 那一帧还没到），或正在播退场动画（防重入）：吞掉事件
        if self.scene.is_none()
            || self
                .scene
                .as_ref()
                .is_some_and(|s| s.phase == MenuPhase::Exiting)
        {
            return MenuEvent::Ignored;
        }
        match event {
            InputEvent::Up | InputEvent::Left | InputEvent::BacklogPrev => {
                self.select(-1);
                MenuEvent::Ignored
            }
            InputEvent::Down | InputEvent::Right | InputEvent::BacklogNext => {
                self.select(1);
                MenuEvent::Ignored
            }
            InputEvent::Wheel { delta } => {
                self.select(if delta > 0 { 1 } else { -1 });
                MenuEvent::Ignored
            }
            // 键盘确认：执行当前选中项。
            InputEvent::Confirm => self.confirm(),
            // 指针移动：同步给菜单按钮管理器更新悬停焦点（不穿透到 ADV）。
            InputEvent::PointerMove { x, y } => {
                if let Some(scene) = self.scene.as_mut() {
                    scene.on_pointer_move(x, y);
                }
                MenuEvent::Ignored
            }
            // 鼠标点击：**必须命中按钮**才执行，点空白处什么也不做。
            // `SetEffect(1)` 入场动画期间禁用鼠标点击（`docs/95` §1.3 `sub_62092F60(0)`）。
            InputEvent::Click { x, y } => {
                let Some(scene) = self.scene.as_mut() else {
                    return MenuEvent::Ignored;
                };
                if scene.phase == MenuPhase::Entering {
                    return MenuEvent::Ignored;
                }
                match scene.click(x, y) {
                    Some(id) => {
                        // 点中的按钮顺便成为选中项（下次按回车从这里继续）
                        if let Some(idx) = self.buttons.iter().position(|(b, _)| *b == id) {
                            self.selected = idx;
                        }
                        self.confirm()
                    }
                    None => MenuEvent::Ignored,
                }
            }
            // 菜单里的 Esc = 先播退场动画再关闭菜单（`docs/95` §1.4 `sub_412D20`）
            InputEvent::Cancel => {
                println!("  [菜单] Esc → 开始退场动画（t=11..23，原版 `sub_412D20`）");
                if let Some(scene) = self.scene.as_mut() {
                    scene.start_exit();
                } else {
                    self.close();
                }
                MenuEvent::Close
            }
            // 其余事件菜单不认 —— 原版菜单场景的消息处理（`sub_412D60`）
            // 只认 `0x48AB` 按钮与 `0x4845` 点选，键盘只有 Esc。
            _ => MenuEvent::Ignored,
        }
    }

    /// 选中项移动 `delta` 格，绕回两端。
    ///
    /// 原版光标移动由框架层处理（`sub_410AF0` 的方向键分支），
    /// 越界是否回绕**没有直接证据**；这里取回绕，与
    /// [`crate::modes::title::SceneState::select`] 保持一致。
    fn select(&mut self, delta: isize) {
        let n = self.buttons.len();
        if n == 0 {
            return;
        }
        let cur = self.selected as isize;
        self.selected = (((cur + delta) % n as isize + n as isize) % n as isize) as usize;
        let (id, action) = self.buttons[self.selected];
        println!(
            "  [菜单] 选中 [{}/{}] → buttonID {id} {}（无高亮视觉，见模块文档）",
            self.selected + 1,
            n,
            action.label()
        );
    }

    /// 回车/点击：执行当前选中项。
    fn confirm(&mut self) -> MenuEvent {
        let Some((id, action)) = self.buttons.get(self.selected).copied() else {
            println!("  [菜单] 没有按钮可确认");
            return MenuEvent::Ignored;
        };
        println!("  [菜单] 确定 buttonID {id} → {}", action.label());
        match action.target() {
            None => {
                println!("         原版：95 触发 SetEffect(2) 退场动画，结束后 `state = 5` 回 ADV（`0x412DE7`）");
                if let Some(scene) = self.scene.as_mut() {
                    scene.start_exit();
                } else {
                    self.close();
                }
                MenuEvent::Close
            }
            Some(kind) => {
                // 原版这里写四元组换场景。本移植还没有 save/load/config 场景，
                // 所以**只报告不假装**：菜单保持打开，玩家可以继续选。
                println!(
                    "         原版：写场景四元组 `{{{}={}, …}}` 切到 `{}` 场景",
                    kind.id(),
                    kind.entry_name(),
                    kind.entry_name()
                );
                println!("         本移植尚未实现该场景，菜单保持打开");
                MenuEvent::Chosen(action)
            }
        }
    }

    /// 当前选中的按钮（诊断/测试用）。
    #[cfg(test)]
    fn selected_action(&self) -> Option<MenuAction> {
        self.buttons.get(self.selected).map(|(_, a)| *a)
    }

    /// 只装按钮、不加载资源的测试构造器 —— 让选中/确认逻辑能被单测直接驱动
    /// （`Renderer` 要真窗口，CI 上拿不到）。
    #[cfg(test)]
    fn with_buttons_for_test(buttons: Vec<(i32, MenuAction)>) -> Self {
        Self {
            open: true,
            pending_open: false,
            scene: None,
            buttons,
            selected: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// 加载
// ---------------------------------------------------------------------------

/// 加载菜单 `.rat` 并把贴图上传。返回 `(场景, 按钮表)`。
///
/// # 为什么走 `router` 而不是自己拼路径
///
/// 原版是「`ga_base.tbl` → `Menu.tbl` → `.rat`」三层跳（见模块文档）。
/// [`router::resolve`] 早就实现了这条链，而且 `--route` 与它共用同一条
/// 代码路径 —— 在这里再拼一遍只会让「命令行说会去 A、实际去了 B」重现。
fn load_menu(
    assets: &Assets,
    renderer: &mut Renderer,
) -> Result<(MenuScene, Vec<(i32, MenuAction)>), String> {
    let path = router::resolve(SceneRequest::plain(SceneKind::Menu), None)
        .map_err(|e| format!("路由 Menu 失败：{e}"))?;
    let entry = path
        .entry()
        .ok_or_else(|| format!("路由结果不是容器内条目：{path:?}"))?;

    let raw = assets
        .read_path(entry)
        .map_err(|e| format!("读不到 {entry}：{e}"))?;
    let rat = fmt_rat::Rat::parse(&raw).map_err(|e| format!("{entry} 解析失败：{e}"))?;
    if rat.num_objects() == 0 {
        return Err(format!("{entry} 里一个对象都没有"));
    }

    let names = collect_textures(&rat);
    let mut table = TextureTable::with_capacity(names.len());
    let mut ids = Vec::with_capacity(names.len());
    for name in &names {
        if name.eq_ignore_ascii_case(MENU_MASK_PRM) {
            if let Some((w, h, id)) = load_prm_mask(assets, renderer, name) {
                table.insert(name, w, h);
                ids.push(Some(id));
                continue;
            }
        }
        match load_texture(assets, renderer, name) {
            Ok(Some((w, h, id))) => {
                table.insert(name, w, h);
                ids.push(Some(id));
            }
            // 本来就不是贴图（`.prm` / `.tan` 特效参数）或取不到：填 0 面积，
            // `plan_frame` 会把对应四边形标成 visible == false
            Ok(None) | Err(_) => {
                table.insert(name, 0, 0);
                ids.push(None);
            }
        }
    }

    // 按钮列表：按 buttonID 升序，只留表里认得的那几个。
    let mut buttons: Vec<(i32, MenuAction)> = rat
        .objects()
        .iter()
        .filter_map(|o| action_for_button(o.button_id).map(|a| (o.button_id, a)))
        .collect();
    buttons.sort_by_key(|(id, _)| *id);
    buttons.dedup_by_key(|(id, _)| *id);

    let mut button_mgr =
        RatButtonManager::from_rat_filtered(&rat, |o| action_for_button(o.button_id).is_some());
    button_mgr.set_exclusive_mode(true);
    button_mgr.set_focus();

    let enter_end = if rat.fade_in > 0 {
        u32::from(rat.fade_in)
    } else {
        rest_tick(&rat, &table)
    };
    let exit_end = rat.end_tick().max(enter_end);

    let scene = MenuScene {
        enter_end,
        exit_end,
        phase: MenuPhase::Entering,
        ms_per_frame: rat.millis_per_frame().unwrap_or(16).max(1),
        tick: 0,
        remainder_ms: 0,
        rat,
        table,
        ids,
        button_mgr,
    };
    Ok((scene, buttons))
}

/// 解析 `pqeff00.prm`（`CPRMObj` `"PRM "` 640×480 全屏黑色遮罩，见 `docs/95` §1.3）
/// 并上传 1×1 纯黑纹理交由 `plan_frame` 插值驱动 alpha。
fn load_prm_mask(
    assets: &Assets,
    renderer: &mut Renderer,
    name: &str,
) -> Option<(u32, u32, rt_gfx::TextureId)> {
    let bytes = assets.read_path(name).ok()?;
    if !bytes.starts_with(b"PRM ") {
        return None;
    }
    let black = fmt_image::Surface {
        width: 1,
        height: 1,
        pixels: vec![0, 0, 0, 255],
    };
    let id = renderer.upload(&black);
    Some((rt_gfx::SCREEN_WIDTH, rt_gfx::SCREEN_HEIGHT, id))
}

/// 按名字取一张贴图、解码、上传。`Ok(None)` = 本来就不是贴图（不是错误）。
///
/// 与 [`super::rat_layer`] 里的同名私有函数逻辑相同；那边是 `fn`（模块私有），
/// 跨模块拿不到，所以这里独立一份而不是去改它的可见性 —— 改 `rat_layer`
/// 不在本任务写作用域内。
fn load_texture(
    assets: &Assets,
    renderer: &mut Renderer,
    name: &str,
) -> Result<Option<(u32, u32, rt_gfx::TextureId)>, String> {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()) {
        return Ok(None);
    }
    let bytes = assets
        .read_path(name)
        .map_err(|e| format!("容器里找不到它（{e}）"))?;
    let header = fmt_image::Header::parse(&bytes).map_err(|e| format!("头解析失败：{e}"))?;
    let surface = fmt_image::Surface::decode(&bytes).map_err(|e| format!("像素解码失败：{e}"))?;
    let id = renderer.upload(&surface);
    Ok(Some((header.width, header.height, id)))
}

// `Click` 走 [`MenuScene::hit_test`] —— 必须真的命中某个按钮的目标矩形才动作，
// 点空白处什么都不发生（原版 `0x4845` 是引擎做完命中测试后才发的）。

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_buttons_map_to_four_scenes_and_one_close() {
        // `sub_412C00` 跳表逐条对照：91→12、92→13、93→14、94→4、95→关闭
        assert_eq!(action_for_button(91), Some(MenuAction::Load));
        assert_eq!(action_for_button(92), Some(MenuAction::Save));
        assert_eq!(action_for_button(93), Some(MenuAction::Config));
        assert_eq!(action_for_button(94), Some(MenuAction::GoTitle));
        assert_eq!(action_for_button(95), Some(MenuAction::Close));
    }

    #[test]
    fn button_ids_outside_91_to_95_are_unknown() {
        // 标题菜单用的是 1..5，**不能**串过来 —— 两张 .rat 的 buttonID 是两套编号。
        for id in [-1, 0, 1, 5, 90, 96, 100] {
            assert_eq!(action_for_button(id), None, "buttonID {id} 不该有动作");
        }
    }

    #[test]
    fn targets_match_the_quartet_type_ids() {
        assert_eq!(MenuAction::Load.target().map(SceneKind::id), Some(12));
        assert_eq!(MenuAction::Save.target().map(SceneKind::id), Some(13));
        assert_eq!(MenuAction::Config.target().map(SceneKind::id), Some(14));
        assert_eq!(MenuAction::GoTitle.target().map(SceneKind::id), Some(4));
        // 关闭没有目标场景：它回 ADV，不写四元组
        assert_eq!(MenuAction::Close.target(), None);
    }

    #[test]
    fn forward_table_is_sorted_by_button_id() {
        // 选中项是按这个顺序排的，乱序会让上下键跳来跳去
        let ids: Vec<i32> = MENU_BUTTON_FORWARD.iter().map(|(id, _)| *id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn selection_wraps_at_both_ends() {
        let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
        assert_eq!(menu.selected_action(), Some(MenuAction::Load));

        menu.select(-1); // 从第 0 项往上 → 绕到最后一个
        assert_eq!(menu.selected_action(), Some(MenuAction::Close));

        menu.select(1); // 再往下 → 绕回第一个
        assert_eq!(menu.selected_action(), Some(MenuAction::Load));

        for _ in 0..5 {
            menu.select(1);
        }
        assert_eq!(menu.selected_action(), Some(MenuAction::Load));
    }

    #[test]
    fn empty_menu_ignores_movement() {
        let mut menu = Menu::with_buttons_for_test(Vec::new());
        menu.select(1);
        menu.select(-1);
        assert_eq!(menu.selected_action(), None);
    }

    #[test]
    fn confirm_on_close_returns_close() {
        let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
        // 移到最后一个（关闭）
        menu.select(-1);
        assert_eq!(menu.selected_action(), Some(MenuAction::Close));
        assert_eq!(menu.confirm(), MenuEvent::Close);
    }

    #[test]
    fn confirm_on_scene_button_stays_in_menu() {
        let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
        // 第 0 项 = 读档。原版会切场景；我们还没实现，所以菜单保持打开。
        assert_eq!(menu.confirm(), MenuEvent::Chosen(MenuAction::Load));
        assert!(menu.is_open());
    }

    #[test]
    fn escape_without_loaded_scene_is_swallowed() {
        // 「已请求、还没加载」那一小段：场景是 `None`，事件被吞掉 ——
        // 不能让 Esc 在这时穿透到 ADV 的其它层级。
        let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
        assert!(menu.is_open());
        assert_eq!(menu.handle(InputEvent::Cancel), MenuEvent::Ignored);
        // 仍然是开着的（没被误关）
        assert!(menu.is_open());
    }

    /// 只装 `.rat` 几何、不上传贴图的场景构造器 —— 命中测试只需要
    /// `plan_frame` 算出的 `dest` 矩形，不需要 GPU。
    fn scene_without_gpu(assets: &Assets, rest: u32) -> MenuScene {
        let raw = assets.read_path("pqscr00.rat").expect("pqscr00.rat 必须在容器里");
        let rat = fmt_rat::Rat::parse(&raw).expect(".rat 必须能解析");
        let names = collect_textures(&rat);
        let mut table = TextureTable::with_capacity(names.len());
        for name in &names {
            let size = assets
                .read_path(name)
                .ok()
                .and_then(|b| fmt_image::Header::parse(&b).ok())
                .map(|h| (h.width, h.height))
                .unwrap_or((0, 0));
            table.insert(name, size.0, size.1);
        }
        let ids = names.iter().map(|_| None).collect();
        let mut button_mgr =
            RatButtonManager::from_rat_filtered(&rat, |o| action_for_button(o.button_id).is_some());
        button_mgr.set_exclusive_mode(true);
        button_mgr.set_focus();
        MenuScene {
            exit_end: rat.end_tick().max(rest),
            enter_end: rest,
            phase: MenuPhase::Ready,
            rat,
            table,
            ids,
            ms_per_frame: 16,
            tick: rest,
            remainder_ms: 0,
            button_mgr,
        }
    }

    /// 点空白处**不能**执行任何动作 —— 这是早先的实现 bug
    /// （`Click` 被无条件当 `Confirm`，点角落也会执行当前选中项）。
    #[test]
    fn click_on_empty_space_does_nothing() {
        let Some(assets) = real_assets() else {
            return;
        };
        let scene = scene_without_gpu(&assets, 10);
        // 屏幕四角都在面板之外（面板在 (229,134)..(400,300) 一带）
        for (x, y) in [(0.0, 0.0), (639.0, 0.0), (0.0, 479.0), (639.0, 479.0)] {
            assert_eq!(scene.hit_test(x, y), None, "({x},{y}) 不该命中任何按钮");
        }
    }

    /// 点中每个按钮的矩形中心，必须命中它自己的 `buttonID`。
    #[test]
    fn click_on_each_button_hits_its_own_id() {
        let Some(assets) = real_assets() else {
            return;
        };
        let scene = scene_without_gpu(&assets, 10);
        let plan = plan_frame(&scene.rat, scene.tick, &scene.table);

        let mut checked = 0;
        for quad in plan.visible_quads() {
            let Some(obj) = scene.rat.objects().get(quad.source_object) else {
                continue;
            };
            if action_for_button(obj.button_id).is_none() {
                continue; // 底座 / 特效对象
            }
            let d = quad.dest;
            let cx = d.x as f32 + d.w as f32 / 2.0;
            let cy = d.y as f32 + d.h as f32 / 2.0;
            assert_eq!(
                scene.hit_test(cx, cy),
                Some(obj.button_id),
                "buttonID {} 的中心 ({cx},{cy}) 该命中自己",
                obj.button_id
            );
            checked += 1;
        }
        assert_eq!(checked, 5, "pqscr00.rat 应有 5 个按钮对象");
    }

    /// 面板底座（`pqbase.t32`，`buttonID = -1`）盖住的地方，
    /// 点它**不能**返回一个不存在的按钮 —— 要么命中下面的真按钮，要么是 `None`。
    #[test]
    fn click_on_backdrop_never_returns_a_fake_button() {
        let Some(assets) = real_assets() else {
            return;
        };
        let scene = scene_without_gpu(&assets, 10);
        // 底座中心偏上，通常落在第一个按钮之外的空白处
        let plan = plan_frame(&scene.rat, scene.tick, &scene.table);
        for quad in plan.visible_quads() {
            let Some(obj) = scene.rat.objects().get(quad.source_object) else {
                continue;
            };
            if obj.button_id >= 0 {
                continue;
            }
            let d = quad.dest;
            if d.w == 0 || d.h == 0 {
                continue;
            }
            // 底座最上沿往里一点（按钮之间的间隙）
            let x = d.x as f32 + 2.0;
            let y = d.y as f32 + 2.0;
            if let Some(id) = scene.hit_test(x, y) {
                // 命中就只能是真按钮，不能是底座自己
                assert!(
                    action_for_button(id).is_some(),
                    "命中区返回了没有动作的 buttonID {id}"
                );
            }
        }
    }

    #[test]
    fn confirm_on_untargeted_button_does_not_close() {
        // 读档/存档/设置/返回主界面在原版里是**切场景**，不是关菜单。
        // 那几个场景本移植还没有，所以菜单必须保持打开。
        for action in [
            MenuAction::Load,
            MenuAction::Save,
            MenuAction::Config,
            MenuAction::GoTitle,
        ] {
            let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
            let idx = MENU_BUTTON_FORWARD
                .iter()
                .position(|(_, a)| *a == action)
                .expect("动作必须在表里");
            menu.selected = idx;
            assert_eq!(menu.confirm(), MenuEvent::Chosen(action));
            assert!(menu.is_open(), "{} 不该关闭菜单", action.label());
        }
    }

    #[test]
    fn is_open_covers_the_pending_phase() {
        let mut menu = Menu::new();
        assert!(!menu.is_open());
        menu.request_open();
        // 还没加载，但「开着」—— 否则这段时间 Esc 会穿透到 ADV 的其它层级
        assert!(menu.is_open());
        menu.close();
        assert!(!menu.is_open());
    }

    #[test]
    fn close_clears_everything() {
        let mut menu = Menu::with_buttons_for_test(MENU_BUTTON_FORWARD.to_vec());
        menu.select(2);
        menu.close();
        assert!(!menu.is_open());
        assert_eq!(menu.selected_action(), None);
        assert!(menu.sprites().is_empty());
    }

    // ---- 以下测试要真实资源；没有 D:\ga 时跳过（与 rat_layer 的取向一致）----

    fn real_assets() -> Option<Assets> {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return None;
        }
        Assets::open_default().ok()
    }

    /// `ga_base.tbl:TEX32:MENU → Menu.tbl:[MENU]:MENU → pqscr00.rat`
    /// 这条链必须能查到，且落到 `pqscr00.rat`。
    #[test]
    fn menu_route_resolves_to_pqscr00() {
        if real_assets().is_none() {
            return;
        }
        let path = router::resolve(SceneRequest::plain(SceneKind::Menu), None)
            .expect("Menu 路由必须能解析");
        assert_eq!(path.entry(), Some("pqscr00.rat"));
    }

    /// 真实场景的按钮必须正好是 91..95 那五个动作，一个不多一个不少。
    #[test]
    fn real_scene_has_the_five_documented_buttons() {
        let Some(assets) = real_assets() else {
            return;
        };
        let raw = assets.read_path("pqscr00.rat").expect("pqscr00.rat 必须在容器里");
        let rat = fmt_rat::Rat::parse(&raw).expect(".rat 必须能解析");
        let mut found: Vec<(i32, MenuAction)> = rat
            .objects()
            .iter()
            .filter_map(|o| action_for_button(o.button_id).map(|a| (o.button_id, a)))
            .collect();
        found.sort_by_key(|(id, _)| *id);
        assert_eq!(found, MENU_BUTTON_FORWARD.to_vec());
    }

    /// 定格 tick 必须落在「所有按钮都是 100% 缩放」的那一段，而不是
    /// `end_tick - 1`（那是压扁的收场帧）。
    #[test]
    fn rest_tick_lands_on_a_fully_drawn_frame() {
        let Some(assets) = real_assets() else {
            return;
        };
        let raw = assets.read_path("pqscr00.rat").expect("pqscr00.rat 必须在容器里");
        let rat = fmt_rat::Rat::parse(&raw).expect(".rat 必须能解析");

        // 只需要尺寸，不需要 GPU：用贴图头填表
        let names = collect_textures(&rat);
        let mut table = TextureTable::with_capacity(names.len());
        for name in &names {
            let size = assets
                .read_path(name)
                .ok()
                .and_then(|b| fmt_image::Header::parse(&b).ok())
                .map(|h| (h.width, h.height))
                .unwrap_or((0, 0));
            table.insert(name, size.0, size.1);
        }

        let rest = rest_tick(&rat, &table);
        // 实测 t=10..12 是三个拉伸到 (100,100) 的帧；取最早 → 10
        assert_eq!(rest, 10, "pqscr00.rat 的定格 tick");
        assert!(rest < rat.end_tick(), "不能停在 end_tick（那是收场帧）");

        // 那一帧必须真的画得出东西
        let plan = plan_frame(&rat, rest, &table);
        assert!(plan.visible_quads().count() >= 5, "定格帧至少要有 5 个可见四边形");
    }

    #[test]
    fn menu_scene_uses_exclusive_rat_button_manager_for_move_and_click() {
        let Some(assets) = real_assets() else {
            return;
        };
        let mut scene = scene_without_gpu(&assets, 10);
        assert!(
            scene.button_mgr.is_exclusive(),
            "M1/M2：菜单 RAT 必须开启独占模式"
        );
        assert!(scene.button_mgr.has_exclusive_focus());
        assert_eq!(scene.button_mgr.enum_button_ids(), vec![91, 92, 93, 94, 95]);

        // 找到 Close (95) 的中心点
        let plan = plan_frame(&scene.rat, scene.tick, &scene.table);
        let close_quad = plan
            .visible_quads()
            .find(|q| scene.rat.objects()[q.source_object].button_id == 95)
            .expect("95 关闭按钮必须可见");
        let cx = close_quad.dest.x as f32 + close_quad.dest.w as f32 / 2.0;
        let cy = close_quad.dest.y as f32 + close_quad.dest.h as f32 / 2.0;

        assert_eq!(scene.on_pointer_move(cx, cy), Some(95));
        assert_eq!(scene.click(cx, cy), Some(95));
        assert_eq!(scene.on_pointer_move(0.0, 0.0), None);
        assert_eq!(scene.click(0.0, 0.0), None);
    }

    #[test]
    fn menu_enter_exit_animation_and_pqeff00_mask_alpha() {
        let Some(assets) = real_assets() else {
            return;
        };
        let mut scene = scene_without_gpu(&assets, 0);
        // 真实 pqscr00.rat: fade_in = 11, fade_out = 23, fps = 60 -> 16 ms/frame
        assert_eq!(scene.rat.fade_in, 11);
        assert_eq!(scene.rat.end_tick(), 23);
        scene.enter_end = u32::from(scene.rat.fade_in);
        scene.exit_end = scene.rat.end_tick();
        scene.phase = MenuPhase::Entering;
        // 给 pqeff00.prm 填入 640x480 模拟 load_prm_mask 后的几何表
        scene.table.insert(MENU_MASK_PRM, 640, 480);

        // t=0 时遮罩 alpha=0（全透明），按钮 stretch=(150,0) 不可见
        let plan0 = plan_frame(&scene.rat, scene.tick, &scene.table);
        assert_eq!(plan0.quads[0].alpha, 0);

        // 推进入场动画到 t=11（每步上限 3 帧 → 需要多帧）
        for _ in 0..10 {
            assert!(!scene.advance(0.05));
        }
        assert_eq!(scene.tick, 11);
        assert_eq!(scene.phase, MenuPhase::Ready);

        // t=11 时 pqeff00.prm 遮罩 640x480 alpha=127，按钮 100% 展开
        let plan11 = plan_frame(&scene.rat, scene.tick, &scene.table);
        assert_eq!(plan11.quads[0].dest, rt_rat_scene::Rect::new(0, 0, 640, 480));
        assert_eq!(plan11.quads[0].alpha, 127);

        // 触发退场：从 t=11 开始，防重入
        scene.start_exit();
        assert_eq!(scene.phase, MenuPhase::Exiting);
        assert_eq!(scene.tick, 11);
        // 再次调用 start_exit 不会重置 tick
        assert!(!scene.advance(0.032));
        let mid_tick = scene.tick;
        assert!(mid_tick > 11 && mid_tick < 23);
        scene.start_exit();
        assert_eq!(scene.tick, mid_tick);

        // 推进到 t=23 完成退场并通知关闭菜单
        let mut closed = false;
        for _ in 0..10 {
            if scene.advance(0.05) {
                closed = true;
                break;
            }
        }
        assert!(closed, "退场到 fade_out=23 时必须通知关闭菜单");
        assert_eq!(scene.tick, 23);
        let plan23 = plan_frame(&scene.rat, scene.tick, &scene.table);
        assert_eq!(plan23.quads[0].alpha, 0, "退场结束遮罩应淡回 0");
    }

    #[test]
    fn menu_phase_enter_exit_and_click_gating() {
        // 纯内存合成 1 按钮 RAT（fade_in=11, fade_out=23, fps=60），不依赖 D:\ga
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes()); // fps
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&25u32.to_le_bytes()); // frame
        b.extend_from_slice(&11u16.to_le_bytes()); // fade_in
        b.extend_from_slice(&23u16.to_le_bytes()); // fade_out
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes()); // 1 object
        let mut rec = [0u8; 32];
        rec[..9].copy_from_slice(b"pqbtn.t32");
        b.extend_from_slice(&rec);
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&0x3000u32.to_le_bytes());
        b.extend_from_slice(&95i32.to_le_bytes()); // buttonID = 95 (Close)
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // owner
        b.extend_from_slice(&1u32.to_le_bytes()); // keyCount
        let mut key = [0u8; 40];
        key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // diffuse
        key[20..24].copy_from_slice(&100i32.to_le_bytes()); // stretchX
        key[24..28].copy_from_slice(&100i32.to_le_bytes()); // stretchY
        key[32..36].copy_from_slice(&200i32.to_le_bytes()); // ptX
        key[36..40].copy_from_slice(&200i32.to_le_bytes()); // ptY
        b.extend_from_slice(&key);

        let rat = fmt_rat::Rat::parse(&b).expect("合成 RAT 必须合法");
        let mut table = TextureTable::new();
        table.insert("pqbtn.t32", 100, 40);
        let mut button_mgr = RatButtonManager::from_rat_filtered(&rat, |o| o.button_id == 95);
        button_mgr.set_exclusive_mode(true);
        button_mgr.set_focus();

        let scene = MenuScene {
            enter_end: 11,
            exit_end: 23,
            phase: MenuPhase::Entering,
            ms_per_frame: 16,
            tick: 0,
            remainder_ms: 0,
            rat,
            table,
            ids: vec![None],
            button_mgr,
        };
        let mut menu = Menu {
            open: true,
            pending_open: false,
            scene: Some(scene),
            buttons: vec![(95, MenuAction::Close)],
            selected: 0,
        };

        // 入场期间（tick < 11）点击按钮应被屏蔽（SetEffect(1) 禁用点击）
        assert_eq!(menu.handle(InputEvent::Click { x: 250.0, y: 220.0 }), MenuEvent::Ignored);
        assert!(menu.is_open());

        // 推进入场到 Ready（11 帧 × 16ms = 176ms，分步喂入）
        for _ in 0..4 {
            menu.tick(0.05);
        }
        assert_eq!(menu.scene.as_ref().unwrap().phase, MenuPhase::Ready);
        assert_eq!(menu.scene.as_ref().unwrap().tick, 11);

        // Ready 后点 95 按钮：触发退场而非立刻关闭，is_open() 仍为 true
        assert_eq!(menu.handle(InputEvent::Click { x: 250.0, y: 220.0 }), MenuEvent::Close);
        assert!(menu.is_open(), "退场期间菜单必须保持打开以便播放 11..23 动画");
        assert_eq!(menu.scene.as_ref().unwrap().phase, MenuPhase::Exiting);

        // 退场期间再按 Esc 应防重入（忽略）
        assert_eq!(menu.handle(InputEvent::Cancel), MenuEvent::Ignored);

        // 推进约 192ms 完成退场动画，menu 自动关闭
        for _ in 0..4 {
            menu.tick(0.05);
        }
        assert!(!menu.is_open(), "退场到达 t=23 后必须关闭菜单");
    }
}
