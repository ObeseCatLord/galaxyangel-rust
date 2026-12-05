//! `CGMan` 按钮与命中测试（按 M1 `docs/92-CGMan按钮系统逆向.md` 实证建模）。
//!
//! 本模块同时收口两层引擎原语（全部是纯计算、零外部依赖）：
//!
//! 1. **[`hit_test_rects`]（`CGMan::PtCanClick`，`Iks2DGrp.dll` @ `0x62088A00`）**：
//!    按绘制逆序（从前景到背景）遍历可见矩形，执行左闭右开 `x0 <= x < x1 && y0 <= y < y1`
//!    判定，按 [`HitKind`] 精确复刻原版三态行为：
//!    - [`HitKind::PassThrough`]（`0x800`）：穿透，继续测试下方元素；
//!    - [`HitKind::OpaqueBlock`]（`!0x100 && !0x800`）：不透明阻挡，**立刻中断并返回 `None`**；
//!    - [`HitKind::Clickable`]（`0x100`）：命中，返回负载。
//!
//! 2. **[`RatButtonManager`]（`CGRatBtnMgr`，`Iks2DGrp.dll` 10 个导出）**：
//!    建模 `.rat` 场景按钮的注册、启用/禁用（`EnableRatButton`）、锁定（`LockRatButton`）、
//!    枚举与计数（`EnumRatButtonID` / `GetNumRatButton`）、独占模式（`SetRatExclusiveMode` /
//!    `IsRatExclusive` / `SetFocusRat`）、指针移动（`OnMouseMove`）、左键按下/松开
//!    （`OnLButtonDown` / `OnLButtonUp`）、右键取消捕获（`OnRButtonDown`），以及四态贴图命名
//!    （Normal / `%sf%s` Focus / `%sl%s` Lock / `%sb%s` Block）与降级选择规则。

use std::collections::{BTreeMap, BTreeSet};

use fmt_rat::{Object, Rat};

use crate::{Rect, ScenePlan};

/// `Object::state` / `BtnEntry + 0x04` 的悬停音效通知位（`0x484A(0, 0)`）。
pub const NOTIFY_HOVER_SOUND: u32 = 0x1000;

/// `Object::state` / `BtnEntry + 0x04` 的 1 号点击音效通知位（`0x484A(1, 1)`）。
pub const NOTIFY_CLICK_SOUND_1: u32 = 0x2000;

/// `Object::state` / `BtnEntry + 0x04` 的 2 号点击音效通知位（`0x484A(1, 0)`）。
pub const NOTIFY_CLICK_SOUND_2: u32 = 0x4000;

/// `.rat` 对象标志字中会被复制到 `BtnEntry + 0x04` 的通知位掩码（`arg2 & 0x7000`）。
pub const NOTIFY_MASK: u32 = 0x7000;

/// 单个可见元素在 `CGMan::PtCanClick` 中的命中语义（对应 `SetClickMode` 的 `0x100`/`0x800` 位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitKind {
    /// 可点击（`[obj+8] & 0x100 != 0`）：命中后返回该元素。
    Clickable,
    /// 不透明不可点击阻挡（`0x100 == 0 && 0x800 == 0`）：命中后立刻阻断下方元素，整体返回 `None`。
    OpaqueBlock,
    /// 可穿透（`0x100 == 0 && 0x800 != 0`）：命中后跳过，继续向下方元素测试。
    PassThrough,
}

/// 参与 `CGMan::PtCanClick` 逆绘制序命中测试的一个轴对齐矩形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickTarget<T> {
    /// 目标矩形（游戏坐标 640×480，半开区间 `[x, x+w) × [y, y+h)`）。
    pub rect: Rect,
    /// 点击/阻挡/穿透语义。
    pub kind: HitKind,
    /// 命中时返回的负载（例如 `button_id` 或按钮描述）。
    pub payload: T,
}

impl<T> ClickTarget<T> {
    /// 构造一个可点击目标。
    pub const fn clickable(rect: Rect, payload: T) -> Self {
        Self {
            rect,
            kind: HitKind::Clickable,
            payload,
        }
    }

    /// 构造一个不透明阻挡目标（会遮蔽下方所有元素）。
    pub const fn opaque_block(rect: Rect, payload: T) -> Self {
        Self {
            rect,
            kind: HitKind::OpaqueBlock,
            payload,
        }
    }

    /// 构造一个可穿透目标（不阻挡下方元素）。
    pub const fn pass_through(rect: Rect, payload: T) -> Self {
        Self {
            rect,
            kind: HitKind::PassThrough,
            payload,
        }
    }
}

/// 规范的 `CGMan::PtCanClick`（`Iks2DGrp.dll` @ `0x62088A00`）逆绘制序命中测试。
///
/// `targets` 按**绘制顺序**排列（先画的在前、后画的在后）。
/// 本函数从后往前（从前景到背景）逐个检查点 `(x, y)` 是否落在 `[x0, x1) × [y0, y1)` 内：
/// - 面积为 0 的矩形不参与命中；
/// - 命中 [`HitKind::PassThrough`] 时跳过并继续往下层找；
/// - 命中 [`HitKind::OpaqueBlock`] 时**立刻中断并返回 `None`**（原版 `PtCanClick` 返回 `1` → 整体返回 `NULL`）；
/// - 命中 [`HitKind::Clickable`] 时返回 `Some(&target.payload)`。
pub fn hit_test_rects<T>(targets: &[ClickTarget<T>], x: f32, y: f32) -> Option<&T> {
    for target in targets.iter().rev() {
        if target.rect.is_empty() {
            continue;
        }
        let x0 = target.rect.x as f32;
        let y0 = target.rect.y as f32;
        let x1 = x0 + target.rect.w as f32;
        let y1 = y0 + target.rect.h as f32;
        if x < x0 || x >= x1 || y < y0 || y >= y1 {
            continue;
        }
        match target.kind {
            HitKind::PassThrough => continue,
            HitKind::OpaqueBlock => return None,
            HitKind::Clickable => return Some(&target.payload),
        }
    }
    None
}

/// `CGRatBtnMgr` 按钮的四态贴图槽位（无独立“按下态”贴图，见 `docs/92` §2 Q3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ButtonVisual {
    /// 默认常态（`<stem><ext>`）。
    Normal,
    /// 悬停/焦点态（`"%sf%s"` → `<stem>f<ext>`）。
    Focus,
    /// 锁定/选中态（`"%sl%s"` → `<stem>l<ext>`）。
    Lock,
    /// 禁用/屏蔽态（`"%sb%s"` → `<stem>b<ext>`）。
    Block,
}

/// 记录某按钮的 `%sf%s` / `%sl%s` / `%sb%s` 变体贴图在容器中是否存在。
///
/// 在 `Iks2DGrp.dll` 中，`OpenGObj` 打开不存在的变体贴图时会返回 `NULL`，
/// 按钮管理层必须能优雅回退到可用态而不报错。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisualAvailability {
    /// `%sf%s`（Focus）贴图是否可用。
    pub focus: bool,
    /// `%sl%s`（Lock）贴图是否可用。
    pub lock: bool,
    /// `%sb%s`（Block/Disabled）贴图是否可用。
    pub block: bool,
}

impl VisualAvailability {
    /// 假定三类变体都可用（未校验容器时默认使用）。
    pub const ALL: Self = Self {
        focus: true,
        lock: true,
        block: true,
    };

    /// 没有任何变体贴图可用（仅保留 Normal）。
    pub const NONE: Self = Self {
        focus: false,
        lock: false,
        block: false,
    };
}

impl Default for VisualAvailability {
    fn default() -> Self {
        Self::ALL
    }
}

/// 按 `Iks2DGrp.dll` `CGRatBtnMgr::AddButton`（`0x62092710`）规则拼接四态贴图名：
/// - `Normal`: `<stem><ext>`
/// - `Focus`: `"%sf%s"`（如 `ptbtn00.t32` → `ptbtn00f.t32`）
/// - `Lock`: `"%sl%s"`（如 `ptbtn00.t32` → `ptbtn00l.t32`）
/// - `Block`: `"%sb%s"`（如 `ptbtn00.t32` → `ptbtn00b.t32`）
pub fn button_variant_name(base_name: &str, visual: ButtonVisual) -> String {
    let suffix = match visual {
        ButtonVisual::Normal => return base_name.to_owned(),
        ButtonVisual::Focus => 'f',
        ButtonVisual::Lock => 'l',
        ButtonVisual::Block => 'b',
    };
    if let Some(dot) = base_name.rfind('.') {
        if !base_name[dot..].contains(['/', '\\']) {
            let (stem, ext) = base_name.split_at(dot);
            return format!("{stem}{suffix}{ext}");
        }
    }
    format!("{base_name}{suffix}")
}

/// 按 `CGRatBtnMgr` 优先级与回退规则选择当前应显示的贴图态（`docs/92` §1.11 / §2 Q3）：
/// - **启用时（`enabled == true`）**：`Focus` > `Lock` > `Normal`；
/// - **禁用时（`enabled == false`）**：`Block` → `Lock`（若已锁定）→ `Normal`。
pub const fn select_button_visual(
    enabled: bool,
    focused: bool,
    locked: bool,
    avail: VisualAvailability,
) -> ButtonVisual {
    if enabled {
        if focused && avail.focus {
            ButtonVisual::Focus
        } else if locked && avail.lock {
            ButtonVisual::Lock
        } else {
            ButtonVisual::Normal
        }
    } else if avail.block {
        ButtonVisual::Block
    } else if locked && avail.lock {
        ButtonVisual::Lock
    } else {
        ButtonVisual::Normal
    }
}

/// 按钮注册表中的单个条目（对应 `Iks2DGrp.dll` 的 `BtnEntry`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatButtonEntry {
    /// 按钮编号（`.rat` 对象的 `button_id`）。
    pub button_id: i32,
    /// 基础贴图名（Normal 态）。
    pub base_texture: String,
    /// 来源对象在 `Rat::objects()` 中的下标。
    pub source_object: usize,
    /// 是否启用（`false` 时处于 Block/禁用态，对应 `bit3 = 0x08`）。
    pub enabled: bool,
    /// 是否锁定（`bit2 = 0x04`）。
    pub locked: bool,
    /// 当前是否持有鼠标焦点（`bit1 = 0x02`）。
    pub focused: bool,
    /// 当前是否允许被点击（`bit4 = 0x10`，`enable_button(false)` 会清除）。
    pub clickable: bool,
    /// 来自 `.rat` `Object::state & 0x7000` 的音效/通知标志位。
    pub notify_flags: u32,
    /// 变体贴图可用性（缺少 `%sf`/`%sl`/`%sb` 时优雅回退）。
    pub available_visuals: VisualAvailability,
}

impl RatButtonEntry {
    /// 计算本按钮当前应当显示的贴图态。
    pub const fn visual(&self) -> ButtonVisual {
        select_button_visual(
            self.enabled,
            self.focused,
            self.locked,
            self.available_visuals,
        )
    }

    /// 计算本按钮当前应当使用的贴图文件名。
    pub fn visual_texture_name(&self) -> String {
        button_variant_name(&self.base_texture, self.visual())
    }
}

/// 左键抬起成功提交一次按钮点击后的结果（对应 `PostMessageA(..., 0x48AB, buttonID, hRatObj)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonCommit {
    /// 被提交的按钮 ID（`wParam`）。
    pub button_id: i32,
    /// 按钮的 `0x1000..0x4000` 通知标志（用于判断 `0x484A` 点击音效）。
    pub notify_flags: u32,
}

impl ButtonCommit {
    /// 按 `Iks2DGrp.dll` `0x62093D15` / `GA_chs.exe` `0x404AC6` 返回点击音效索引：
    /// - `0x2000` 置位 → `Some(1)`；
    /// - 否则若 `0x4000` 置位 → `Some(2)`；
    /// - 都没有 → `None`。
    pub const fn click_sound_index(self) -> Option<u8> {
        if self.notify_flags & NOTIFY_CLICK_SOUND_1 != 0 {
            Some(1)
        } else if self.notify_flags & NOTIFY_CLICK_SOUND_2 != 0 {
            Some(2)
        } else {
            None
        }
    }
}

/// `.rat` 场景按钮管理器（忠实建模 `Iks2DGrp.dll` `CGRatBtnMgr` 与 10 个导出函数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RatButtonManager {
    buttons: BTreeMap<i32, RatButtonEntry>,
    active: bool,
    exclusive: bool,
    has_exclusive_focus: bool,
    focused_button: Option<i32>,
    lbutton_captured: bool,
    opaque_non_buttons: BTreeSet<usize>,
}

impl Default for RatButtonManager {
    fn default() -> Self {
        Self::new()
    }
}

impl RatButtonManager {
    /// 创建一个空的按钮管理器（默认处于激活、非独占状态）。
    pub fn new() -> Self {
        Self {
            buttons: BTreeMap::new(),
            active: true,
            exclusive: false,
            has_exclusive_focus: false,
            focused_button: None,
            lbutton_captured: false,
            opaque_non_buttons: BTreeSet::new(),
        }
    }

    /// 从 `.rat` 自动注册所有 `button_id >= 0` 的按钮对象。
    pub fn from_rat(rat: &Rat) -> Self {
        Self::from_rat_filtered(rat, |obj| obj.button_id >= 0)
    }

    /// 从 `.rat` 按自定义过滤条件注册按钮对象（例如标题过滤 `button_id >= 1`，菜单过滤 `action_for_button`）。
    pub fn from_rat_filtered<F>(rat: &Rat, mut filter: F) -> Self
    where
        F: FnMut(&Object) -> bool,
    {
        let mut mgr = Self::new();
        for (idx, obj) in rat.objects().iter().enumerate() {
            if filter(obj) {
                mgr.register_button(
                    obj.button_id,
                    obj.name.clone(),
                    idx,
                    obj.state & NOTIFY_MASK,
                );
            }
        }
        mgr
    }

    /// 手动注册一个按钮（若同 `button_id` 已存在则保留先注册者，与 `std::map::insert` 一致）。
    pub fn register_button(
        &mut self,
        button_id: i32,
        base_texture: impl Into<String>,
        source_object: usize,
        notify_flags: u32,
    ) {
        self.buttons.entry(button_id).or_insert(RatButtonEntry {
            button_id,
            base_texture: base_texture.into(),
            source_object,
            enabled: true,
            locked: false,
            focused: false,
            clickable: true,
            notify_flags: notify_flags & NOTIFY_MASK,
            available_visuals: VisualAvailability::ALL,
        });
    }

    /// 读取指定 `button_id` 的条目。
    pub fn button(&self, button_id: i32) -> Option<&RatButtonEntry> {
        self.buttons.get(&button_id)
    }

    /// 设置指定按钮可用的变体贴图（例如按容器实际存在情况屏蔽缺失的 `%sf`/`%sl`/`%sb`）。
    pub fn set_available_visuals(&mut self, button_id: i32, avail: VisualAvailability) -> bool {
        let Some(entry) = self.buttons.get_mut(&button_id) else {
            return false;
        };
        entry.available_visuals = avail;
        true
    }

    /// 标记某个非按钮 `.rat` 对象为“不透明阻挡”（`OpaqueBlock`）或恢复“可穿透”（`PassThrough`）。
    pub fn set_object_opaque_block(&mut self, source_object: usize, opaque: bool) {
        if opaque {
            self.opaque_non_buttons.insert(source_object);
        } else {
            self.opaque_non_buttons.remove(&source_object);
        }
    }

    /// 设置管理器是否激活（对应 `CGRatBtnMgr` 状态字 `bit0`）。
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
        if !active {
            self.clear_focus();
            self.lbutton_captured = false;
        }
    }

    /// 返回管理器是否处于激活状态。
    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// 对应 `CGMan::EnableRatButton`（`0x6208A7E0` → `0x62092FA0`）。
    ///
    /// 启用时恢复 `clickable` 并清除禁用位；禁用时清除 `clickable` 与 `focused`，
    /// 若当前焦点正是该按钮则清空全局焦点（保证 `OnLButtonUp` 不会误提交已禁用按钮）。
    pub fn enable_button(&mut self, button_id: i32, enable: bool) -> bool {
        let Some(entry) = self.buttons.get_mut(&button_id) else {
            return false;
        };
        if enable {
            entry.enabled = true;
            entry.clickable = true;
        } else {
            entry.enabled = false;
            entry.clickable = false;
            entry.focused = false;
            if self.focused_button == Some(button_id) {
                self.focused_button = None;
            }
        }
        true
    }

    /// 对应 `CGMan::LockRatButton`（`0x6208A9D0` → `0x620930A0`）。
    ///
    /// 锁定成功要求当前未锁定且 `%sl%s` 变体可用；解锁要求当前已锁定。
    /// 若按钮当前正处于焦点态，保持焦点视觉直到失焦后才显现 Lock 态（`docs/92` §2 Q3）。
    pub fn lock_button(&mut self, button_id: i32, lock: bool) -> bool {
        let Some(entry) = self.buttons.get_mut(&button_id) else {
            return false;
        };
        if lock {
            if entry.locked || !entry.available_visuals.lock {
                return false;
            }
            entry.locked = true;
            true
        } else {
            if !entry.locked {
                return false;
            }
            entry.locked = false;
            true
        }
    }

    /// 对应 `CGMan::EnumRatButtonID`（`0x6208A890` → `0x62092A00`），按 `button_id` 升序枚举。
    pub fn enum_button_ids(&self) -> Vec<i32> {
        self.buttons.keys().copied().collect()
    }

    /// 对应 `CGMan::GetNumRatButton`（`0x6208A930`）。
    pub fn num_buttons(&self) -> usize {
        self.buttons.len()
    }

    /// 对应 `CGMan::SetRatExclusiveMode`（`0x6208AA80` → `0x62092AC0`）。
    pub fn set_exclusive_mode(&mut self, exclusive: bool) {
        self.exclusive = exclusive;
        if !exclusive {
            self.has_exclusive_focus = false;
        }
    }

    /// 对应 `CGMan::IsRatExclusive`（`0x6208AB20`）。
    pub const fn is_exclusive(&self) -> bool {
        self.exclusive
    }

    /// 对应 `CGMan::SetFocusRat`（`0x6208ABC0` → `0x62092BC0`）。
    ///
    /// 仅当管理器已激活、处于独占模式且按钮数不为 0 时生效；生效时会清空当前按钮焦点。
    pub fn set_focus(&mut self) -> bool {
        if !self.active || !self.exclusive || self.buttons.is_empty() {
            return false;
        }
        self.clear_focus();
        self.has_exclusive_focus = true;
        true
    }

    /// 本管理器是否在独占链表头部持有独占焦点。
    pub const fn has_exclusive_focus(&self) -> bool {
        self.exclusive && self.active && self.has_exclusive_focus
    }

    /// 当前获得鼠标焦点的按钮 ID（对应 `g_focus_btn_id`，无焦点时为 `None`）。
    pub const fn focused_id(&self) -> Option<i32> {
        self.focused_button
    }

    /// 当前是否持有左键按下捕获（对应 `g_mouse_flags` bit1 = `0x02`）。
    pub const fn is_capturing(&self) -> bool {
        self.lbutton_captured
    }

    /// 清空当前鼠标焦点。
    pub fn clear_focus(&mut self) {
        if let Some(prev) = self.focused_button.take() {
            if let Some(entry) = self.buttons.get_mut(&prev) {
                entry.focused = false;
            }
        }
    }

    /// 根据多管理器环境判定本管理器当前是否可接收输入（独占管理器存在时屏蔽所有非独占管理器）。
    pub const fn can_receive_input(&self, any_exclusive_active: bool) -> bool {
        self.active && (!any_exclusive_active || self.exclusive)
    }

    /// 把一帧 [`ScenePlan`] 中的可见四边形映射为 `CGMan::PtCanClick` 命中目标列表（保持绘制顺序）。
    pub fn build_click_targets(&self, plan: &ScenePlan, rat: &Rat) -> Vec<ClickTarget<i32>> {
        let mut targets = Vec::with_capacity(plan.quads.len());
        let objs = rat.objects();
        for quad in plan.visible_quads() {
            let Some(obj) = objs.get(quad.source_object) else {
                continue;
            };
            if let Some(entry) = self.buttons.get(&obj.button_id) {
                let kind = if entry.enabled && entry.clickable {
                    HitKind::Clickable
                } else {
                    HitKind::OpaqueBlock
                };
                targets.push(ClickTarget {
                    rect: quad.dest,
                    kind,
                    payload: entry.button_id,
                });
            } else if self.opaque_non_buttons.contains(&quad.source_object) {
                targets.push(ClickTarget::opaque_block(quad.dest, -1));
            } else {
                targets.push(ClickTarget::pass_through(quad.dest, -1));
            }
        }
        targets
    }

    /// 对当前帧执行一次只读的 `CGMan::PtCanClick` 命中测试（不修改焦点/捕获状态）。
    pub fn hit_test(&self, plan: &ScenePlan, rat: &Rat, x: f32, y: f32) -> Option<i32> {
        if !self.active || self.buttons.is_empty() {
            return None;
        }
        let targets = self.build_click_targets(plan, rat);
        hit_test_rects(&targets, x, y).copied()
    }

    /// 对应 `CGMan::OnMouseMove`（`0x6208AD50` → `0x62093E10`）。
    ///
    /// **M1 边界条件**：`suppressed` 仅对应 `[0x62123174]` 的 `bit2 | bit3`（键盘平滑移动插值 /
    /// `CGRatObj` 淡入抑制），**不检查 `bit1`（左键捕获）**；因此按住左键拖拽期间移动鼠标，
    /// 焦点仍会实时随指针更新，拖离按钮时会清空焦点从而使后续 `on_lbutton_up` 不提交点击。
    pub fn on_mouse_move(
        &mut self,
        plan: &ScenePlan,
        rat: &Rat,
        x: f32,
        y: f32,
        suppressed: bool,
    ) -> Option<i32> {
        if !self.active || suppressed || self.buttons.is_empty() {
            return self.focused_button;
        }
        let hit = self.hit_test(plan, rat, x, y);
        if hit == self.focused_button {
            return self.focused_button;
        }
        self.clear_focus();
        if let Some(new_id) = hit {
            if let Some(entry) = self.buttons.get_mut(&new_id) {
                if entry.enabled && entry.clickable {
                    entry.focused = true;
                    self.focused_button = Some(new_id);
                }
            }
        }
        self.focused_button
    }

    /// 对应 `CGMan::OnLButtonDown`（`0x6208AC70` → `0x62093C50`）。
    ///
    /// 不做命中测试、不切换贴图；仅在激活、未受 `suppressed`（`bit3`）抑制且存在按钮时
    /// 置位左键捕获（`bit1`）。
    pub fn on_lbutton_down(&mut self, suppressed: bool) -> bool {
        if !self.active || suppressed || self.buttons.is_empty() {
            return false;
        }
        self.lbutton_captured = true;
        true
    }

    /// 对应 `CGMan::OnLButtonUp`（`0x6208ACE0` → `0x62093CA0`）。
    ///
    /// 仅当未受 `suppressed` 抑制、先前 `bit1` 捕获已置位、且当前仍有有效焦点按钮时才提交点击。
    /// 不管是否命中，只要进入松开处理就会清除 `bit1` 捕获。
    pub fn on_lbutton_up(&mut self, suppressed: bool) -> Option<ButtonCommit> {
        if !self.active || suppressed || !self.lbutton_captured {
            return None;
        }
        self.lbutton_captured = false;
        let id = self.focused_button?;
        let entry = self.buttons.get(&id)?;
        Some(ButtonCommit {
            button_id: id,
            notify_flags: entry.notify_flags,
        })
    }

    /// 对应 `CGMan::OnRButtonDown`（`0x6208ADC0` → `0x62093D60`）。
    ///
    /// 在左键按下拖动期间按右键时清除 `bit1` 捕获并释放鼠标，取消待决点击。
    pub fn on_rbutton_down(&mut self, suppressed: bool) -> bool {
        if suppressed || !self.lbutton_captured {
            return false;
        }
        self.lbutton_captured = false;
        true
    }

    /// 为单次事件 `InputEvent::Click` 提供的便捷组合：`down + move + up`。
    pub fn click_at(
        &mut self,
        plan: &ScenePlan,
        rat: &Rat,
        x: f32,
        y: f32,
        suppressed: bool,
    ) -> Option<ButtonCommit> {
        if !self.on_lbutton_down(suppressed) {
            return None;
        }
        self.on_mouse_move(plan, rat, x, y, suppressed);
        self.on_lbutton_up(suppressed)
    }
}

/// 在多个 `.rat` 按钮管理器之间按 `Iks2DGrp.dll` 独占列表语义（`0x62123180` vs `0x62123184`）
/// 仲裁点击事件：只要存在已激活且处于独占模式的管理器，**仅允许持有独占焦点的那个独占管理器**
/// 接收点击，其余普通管理器与非焦点独占管理器一律屏蔽。
pub fn route_click_exclusive(
    managers: &mut [(&mut RatButtonManager, &ScenePlan, &Rat)],
    x: f32,
    y: f32,
    suppressed: bool,
) -> Option<(usize, ButtonCommit)> {
    if let Some(winner) = exclusive_winner_index(managers) {
        let (mgr, plan, rat) = &mut managers[winner];
        return mgr
            .click_at(plan, rat, x, y, suppressed)
            .map(|commit| (winner, commit));
    }
    for (idx, (mgr, plan, rat)) in managers.iter_mut().enumerate().rev() {
        if !mgr.is_active() {
            continue;
        }
        if let Some(commit) = mgr.click_at(plan, rat, x, y, suppressed) {
            return Some((idx, commit));
        }
    }
    None
}

/// 从管理器列表中选出当前唯一有权处理输入的独占管理器下标（若存在独占管理器）。
pub fn exclusive_winner_index(
    managers: &[(&mut RatButtonManager, &ScenePlan, &Rat)],
) -> Option<usize> {
    let focused_excl = managers
        .iter()
        .rposition(|(mgr, _, _)| mgr.has_exclusive_focus());
    if focused_excl.is_some() {
        return focused_excl;
    }
    managers
        .iter()
        .rposition(|(mgr, _, _)| mgr.is_active() && mgr.is_exclusive())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_test_rat(objs: &[(&str, i32, u32, (i32, i32), (i32, i32))]) -> Rat {
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes()); // fps
        b.extend_from_slice(&0u16.to_le_bytes()); // state16
        b.extend_from_slice(&60u32.to_le_bytes()); // frame
        b.extend_from_slice(&10u16.to_le_bytes()); // fade_in
        b.extend_from_slice(&20u16.to_le_bytes()); // fade_out
        b.extend_from_slice(&0u32.to_le_bytes()); // priority
        b.extend_from_slice(&(objs.len() as u32).to_le_bytes());

        for (name, button_id, state, _, _) in objs {
            let mut rec = [0u8; 32];
            let nb = name.as_bytes();
            let n = nb.len().min(31);
            rec[..n].copy_from_slice(&nb[..n]);
            b.extend_from_slice(&rec);
            b.extend_from_slice(&(-1i32).to_le_bytes()); // lParent
            b.extend_from_slice(&(-1i32).to_le_bytes()); // lMaster
            b.extend_from_slice(&state.to_le_bytes());
            b.extend_from_slice(&button_id.to_le_bytes());
            b.extend_from_slice(&0i32.to_le_bytes()); // centerX
            b.extend_from_slice(&0i32.to_le_bytes()); // centerY
        }

        for (i, (_, _, _, pt, _)) in objs.iter().enumerate() {
            b.extend_from_slice(&(i as u32).to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            let mut key = [0u8; 40];
            key[0..4].copy_from_slice(&0i32.to_le_bytes());
            key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            key[20..24].copy_from_slice(&100i32.to_le_bytes());
            key[24..28].copy_from_slice(&100i32.to_le_bytes());
            key[32..36].copy_from_slice(&pt.0.to_le_bytes());
            key[36..40].copy_from_slice(&pt.1.to_le_bytes());
            b.extend_from_slice(&key);
        }

        Rat::parse(&b).expect("synthetic RAT must parse")
    }

    fn plan_for(rat: &Rat, objs: &[(&str, i32, u32, (i32, i32), (i32, i32))]) -> ScenePlan {
        let mut table = crate::TextureTable::new();
        for (name, _, _, _, (w, h)) in objs {
            table.insert(name, *w as u32, *h as u32);
        }
        crate::plan_frame(rat, 0, &table)
    }

    #[test]
    fn pt_can_click_respects_reverse_draw_order_and_opaque_block_vs_pass_through() {
        let targets = vec![
            ClickTarget::clickable(Rect::new(10, 10, 100, 100), 1),
            // Overlapping pass-through overlay on top of button 1
            ClickTarget::pass_through(Rect::new(10, 10, 50, 50), 99),
            // Overlapping opaque block covering (60..110, 10..60)
            ClickTarget::opaque_block(Rect::new(60, 10, 50, 50), 100),
            // Topmost clickable button covering (70..90, 20..40)
            ClickTarget::clickable(Rect::new(70, 20, 20, 20), 2),
        ];

        // Under pass-through overlay -> hits button 1 underneath
        assert_eq!(hit_test_rects(&targets, 25.0, 25.0), Some(&1));
        // Under opaque block (outside button 2) -> blocked! Must return None, NOT button 1
        assert_eq!(hit_test_rects(&targets, 65.0, 25.0), None);
        // On topmost button 2 (above opaque block) -> hits button 2
        assert_eq!(hit_test_rects(&targets, 75.0, 25.0), Some(&2));
        // Half-open bounds: top-left inclusive, right/bottom exclusive
        assert_eq!(hit_test_rects(&targets, 10.0, 10.0), Some(&1));
        assert_eq!(hit_test_rects(&targets, 110.0, 10.0), None);
        assert_eq!(hit_test_rects(&targets, 10.0, 110.0), None);
    }

    #[test]
    fn enum_and_num_buttons_follow_sorted_id_order() {
        let objs = [
            ("base.tbm", -1, 0x3000, (0, 0), (640, 480)),
            ("btn3.t32", 30, 0x3000, (100, 100), (40, 20)),
            ("btn1.t32", 10, 0x1000, (20, 100), (40, 20)),
            ("btn2.t32", 20, 0x2000, (60, 100), (40, 20)),
        ];
        let rat = build_test_rat(&objs);
        let mgr = RatButtonManager::from_rat(&rat);

        assert_eq!(mgr.num_buttons(), 3);
        assert_eq!(mgr.enum_button_ids(), vec![10, 20, 30]);
        assert_eq!(mgr.button(10).unwrap().notify_flags, NOTIFY_HOVER_SOUND);
        assert_eq!(mgr.button(20).unwrap().notify_flags, NOTIFY_CLICK_SOUND_1);
        assert_eq!(
            mgr.button(30).unwrap().notify_flags,
            NOTIFY_HOVER_SOUND | NOTIFY_CLICK_SOUND_1
        );
    }

    #[test]
    fn enable_rat_button_toggles_clickability_and_clears_focus_on_disable() {
        let objs = [
            ("btn1.t32", 1, 0x3000, (10, 10), (50, 20)),
            ("btn2.t32", 2, 0x3000, (10, 10), (50, 20)), // drawn on top of btn1
        ];
        let rat = build_test_rat(&objs);
        let plan = plan_for(&rat, &objs);
        let mut mgr = RatButtonManager::from_rat(&rat);

        // Hover top button 2
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 20.0, 20.0, false), Some(2));
        assert_eq!(mgr.focused_id(), Some(2));
        assert!(mgr.button(2).unwrap().clickable);

        // Disable button 2: clears focus + clickable, and blocks button 1 underneath
        assert!(mgr.enable_button(2, false));
        assert_eq!(mgr.focused_id(), None);
        assert!(!mgr.button(2).unwrap().clickable);
        assert!(!mgr.button(2).unwrap().enabled);
        assert_eq!(mgr.click_at(&plan, &rat, 20.0, 20.0, false), None);

        // Re-enable button 2: clickable again
        assert!(mgr.enable_button(2, true));
        assert!(mgr.button(2).unwrap().clickable);
        let commit = mgr
            .click_at(&plan, &rat, 20.0, 20.0, false)
            .expect("re-enabled button must click");
        assert_eq!(commit.button_id, 2);
        assert_eq!(commit.click_sound_index(), Some(1));
    }

    #[test]
    fn lock_rat_button_and_four_state_visual_fallback() {
        // Naming helper: "%sf%s", "%sl%s", "%sb%s"
        assert_eq!(
            button_variant_name("ptbtn00.t32", ButtonVisual::Normal),
            "ptbtn00.t32"
        );
        assert_eq!(
            button_variant_name("ptbtn00.t32", ButtonVisual::Focus),
            "ptbtn00f.t32"
        );
        assert_eq!(
            button_variant_name("ptbtn00.t32", ButtonVisual::Lock),
            "ptbtn00l.t32"
        );
        assert_eq!(
            button_variant_name("ptbtn00.t32", ButtonVisual::Block),
            "ptbtn00b.t32"
        );

        let objs = [("ptbtn00.t32", 1, 0x3000, (10, 10), (40, 20))];
        let rat = build_test_rat(&objs);
        let plan = plan_for(&rat, &objs);
        let mut mgr = RatButtonManager::from_rat(&rat);

        // All textures available: Focus > Lock > Normal when enabled
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Normal);
        assert!(mgr.lock_button(1, true));
        assert!(!mgr.lock_button(1, true), "double lock returns false");
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Lock);

        // Hovering while locked shows Focus; moving away returns to Lock
        mgr.on_mouse_move(&plan, &rat, 15.0, 15.0, false);
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Focus);
        mgr.on_mouse_move(&plan, &rat, 200.0, 200.0, false);
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Lock);

        // Disabled with Block available -> Block
        mgr.enable_button(1, false);
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Block);

        // Disabled without Block, while locked -> falls back to Lock
        mgr.set_available_visuals(
            1,
            VisualAvailability {
                focus: true,
                lock: true,
                block: false,
            },
        );
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Lock);

        // Unlock while disabled & no Block -> falls back to Normal
        assert!(mgr.lock_button(1, false));
        assert!(!mgr.lock_button(1, false), "double unlock returns false");
        assert_eq!(mgr.button(1).unwrap().visual(), ButtonVisual::Normal);

        // Missing %sl%s prevents locking (faithful to 0x620930C4)
        mgr.set_available_visuals(1, VisualAvailability::NONE);
        assert!(!mgr.lock_button(1, true));
    }

    #[test]
    fn drag_off_on_lbutton_down_move_up_clears_focus_and_suppresses_commit() {
        let objs = [("btn.t32", 5, 0x4000, (10, 10), (50, 30))];
        let rat = build_test_rat(&objs);
        let plan = plan_for(&rat, &objs);
        let mut mgr = RatButtonManager::from_rat(&rat);

        // Move onto button, press LMB -> captured & focused
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 20.0, 20.0, false), Some(5));
        assert!(mgr.on_lbutton_down(false));
        assert!(mgr.is_capturing());

        // M1 edge case: OnMouseMove does NOT check bit1 capture! Moving off clears focus.
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 200.0, 200.0, false), None);
        assert_eq!(mgr.focused_id(), None);
        // Releasing outside does NOT dispatch click, and releases capture
        assert_eq!(mgr.on_lbutton_up(false), None);
        assert!(!mgr.is_capturing());

        // Drag off and drag back onto the button before release -> DOES dispatch click
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 20.0, 20.0, false), Some(5));
        assert!(mgr.on_lbutton_down(false));
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 200.0, 200.0, false), None);
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 25.0, 25.0, false), Some(5));
        let commit = mgr
            .on_lbutton_up(false)
            .expect("dragging back onto button before release commits");
        assert_eq!(commit.button_id, 5);
        assert_eq!(commit.click_sound_index(), Some(2));
    }

    #[test]
    fn on_rbutton_down_cancels_pending_lbutton_capture() {
        let objs = [("btn.t32", 7, 0x3000, (10, 10), (50, 30))];
        let rat = build_test_rat(&objs);
        let plan = plan_for(&rat, &objs);
        let mut mgr = RatButtonManager::from_rat(&rat);

        // RButton without LButton capture does nothing
        assert!(!mgr.on_rbutton_down(false));

        // LButtonDown + RButtonDown cancels capture so LButtonUp does NOT commit
        assert_eq!(mgr.on_mouse_move(&plan, &rat, 20.0, 20.0, false), Some(7));
        assert!(mgr.on_lbutton_down(false));
        assert!(mgr.is_capturing());
        assert!(mgr.on_rbutton_down(false));
        assert!(!mgr.is_capturing());
        assert_eq!(mgr.on_lbutton_up(false), None);
    }

    #[test]
    fn suppressed_fade_in_or_warp_blocks_mouse_input() {
        let objs = [("btn.t32", 1, 0x3000, (10, 10), (50, 30))];
        let rat = build_test_rat(&objs);
        let plan = plan_for(&rat, &objs);
        let mut mgr = RatButtonManager::from_rat(&rat);

        assert_eq!(mgr.on_mouse_move(&plan, &rat, 20.0, 20.0, true), None);
        assert!(!mgr.on_lbutton_down(true));
        assert_eq!(mgr.click_at(&plan, &rat, 20.0, 20.0, true), None);
    }

    #[test]
    fn exclusive_mode_and_set_focus_rat_block_non_exclusive_managers() {
        let normal_objs = [("norm.t32", 1, 0x3000, (0, 0), (100, 100))];
        let normal_rat = build_test_rat(&normal_objs);
        let normal_plan = plan_for(&normal_rat, &normal_objs);
        let mut normal_mgr = RatButtonManager::from_rat(&normal_rat);

        let modal_objs = [("modal.t32", 91, 0x3000, (200, 200), (80, 40))];
        let modal_rat = build_test_rat(&modal_objs);
        let modal_plan = plan_for(&modal_rat, &modal_objs);
        let mut modal_mgr = RatButtonManager::from_rat(&modal_rat);

        // Non-exclusive: SetFocusRat fails
        assert!(!modal_mgr.is_exclusive());
        assert!(!modal_mgr.set_focus());

        // Activate exclusive mode on modal_mgr
        modal_mgr.set_exclusive_mode(true);
        assert!(modal_mgr.is_exclusive());
        assert!(modal_mgr.set_focus());
        assert!(!normal_mgr.can_receive_input(true));
        assert!(modal_mgr.can_receive_input(true));

        // Clicking inside normal_mgr's coordinates MUST be blocked while exclusive modal_mgr exists!
        let hit_when_modal = route_click_exclusive(
            &mut [
                (&mut normal_mgr, &normal_plan, &normal_rat),
                (&mut modal_mgr, &modal_plan, &modal_rat),
            ],
            20.0,
            20.0,
            false,
        );
        assert_eq!(
            hit_when_modal, None,
            "exclusive manager must block all clicks to normal managers"
        );

        // Clicking inside modal_mgr succeeds
        let hit_modal = route_click_exclusive(
            &mut [
                (&mut normal_mgr, &normal_plan, &normal_rat),
                (&mut modal_mgr, &modal_plan, &modal_rat),
            ],
            210.0,
            210.0,
            false,
        );
        assert_eq!(hit_modal.map(|(i, c)| (i, c.button_id)), Some((1, 91)));

        // Disabling exclusive mode restores normal_mgr
        modal_mgr.set_exclusive_mode(false);
        assert!(!modal_mgr.is_exclusive());
        let hit_normal = route_click_exclusive(
            &mut [
                (&mut normal_mgr, &normal_plan, &normal_rat),
                (&mut modal_mgr, &modal_plan, &modal_rat),
            ],
            20.0,
            20.0,
            false,
        );
        assert_eq!(hit_normal.map(|(i, c)| (i, c.button_id)), Some((0, 1)));
    }
}
