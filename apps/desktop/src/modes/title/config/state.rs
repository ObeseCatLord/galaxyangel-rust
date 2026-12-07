//! `CONFIG` 的编辑会话：进入前备份 → 逐个按钮改镜像 → 确定写盘 / 取消还原。
//!
//! 对应 `docs/97` §3.2 的那条状态机：
//!
//! ```text
//! CONFIG::Init (0x0040CB40)
//!   ├─ [esi+0x20] = 当前编辑镜像（14 DWORD = GameData+0x00..+0x34）
//!   └─ [esi+0x58] = 进入时的原始备份（取消时用它还原）
//!
//! 按钮 10..=41  →  改 [esi+0x20] 的一个字段 + 同步 %sl 锁定态
//! 按钮 42       →  [esi+0x18] |= 1          （确定）
//! 按钮 43       →  不置 bit0                （取消）
//! 0x4845 淡出完成：
//!   bit0 == 1  →  ApplyConfig([esi+0x20]) + 写盘 GAS1
//!   bit0 == 0  →  ApplyConfig([esi+0x58])   ← 还原进入前设置
//! ```
//!
//! # 为什么是一个结构体而不是一堆自由函数
//!
//! 「原始备份」与「编辑镜像」必须**成对**存在：只有镜像没有备份，取消就还原不了；
//! 只有备份没有镜像，每次点击都要写盘。原版把两者塞在同一个对象里
//! （`[esi+0x20]` / `[esi+0x58]`），这里照做，好处是
//! [`ConfigSession::cancel_and_revert`] 能保证「交出去的 == 进来时的」
//! 而不用调用方自己记着别把 `original` 弄脏。
//!
//! # `diff` 只报「有没有变」
//!
//! 原版在写盘前调 `DiffCheck(1)`（`0x0040D440`）决定要不要 `ApplyConfig`。
//! 它具体比哪几个字节没查清，所以这里只提供 [`ConfigSession::is_dirty`]
//! —— 「整个 144 字节块是否与进入时不同」。这比猜「只比 14 个 DWORD」
//! 更安全：多比几个字节的后果只是多写一次盘，少比的后果是玩家改了设置却没保存。

use std::path::PathBuf;

#[cfg(test)]
use fmt_save::GasSettings;
use rt_rat_scene::RatButtonManager;

use super::mapping::{self, Group, GroupKey, VolumeAction, VolumeRow, BUTTONS, LOCK_RANGE};
use super::preview::PreviewKind;
use super::Restrictions;

/// `on_button` 的结果。
///
/// 每个变体都带着「上层要做什么」，而不是让上层再查一遍按钮表 ——
/// 那是把同一个判据写两遍（`docs/01` 事故 7 的形状）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConfigOutcome {
    /// 改了设置里的某个字段（音量行可能还要播试听）。
    Updated {
        /// 需要试听的声音（`None` = 这一格不试听，例如单选组）。
        preview: Option<PreviewKind>,
        /// 改完之后应当处于 `%sl`（锁定）态的按钮 ID 集合 —— 供上层
        /// 直接喂给 [`RatButtonManager::lock_button`]。
        locked_buttons: Vec<i32>,
    },
    /// 按钮 `42`：把这份设置交给调用方去写盘（`ApplyConfig`）。
    ///
    /// 交出去的是**编辑镜像**（`editing`），不是 `original`。
    ConfirmAndSave(Gas1),
    /// 按钮 `43`：交回**进入前**的设置，调用方把它写回内存即可（**不写盘**）。
    CancelAndRevert(Gas1),
    /// 按钮当前因 `DISABLE_V` / `DISABLE_A` 被禁用，不能改档。
    Blocked {
        button_id: i32,
        why: &'static str,
    },
    /// 不归本界面管（`23`、`9`、`999`…），或者这条消息不该有动作。
    Ignored,
}

/// `Gas1` 的别名，让 [`ConfigOutcome`] 的变体读起来是「一份设置」。
///
/// `fmt_save::Gas1` 是 `Copy` 的值类型，所以「编辑镜像」与「备份」天然是两份独立数据
/// —— 这是「取消能还原」的全部前提（不是靠 `clone()` 记得调）。
pub(crate) type Gas1 = fmt_save::Gas1;
/// 一次 `CONFIG` 会话。
///
/// 生命周期：进入界面时 [`ConfigSession::new`]，关界面时丢掉。
/// 不持有文件路径 —— 路径由调用方在「确定」时决定（测试里就是临时目录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigSession {
    /// 进入前的设置（按钮 `43` 还原到它）。
    original: Gas1,
    /// 当前编辑镜像（按钮 `10..=41` 改它）。
    editing: Gas1,
    /// 默认写盘路径（`None` = 还没定，调用方在 `ConfirmAndSave` 时给）。
    ///
    /// 存着只是为了诊断输出能说「会写到哪」；真正的写盘由调用方做，
    /// 因为「会话」不该在测试里偷偷建目录。
    path: Option<PathBuf>,
    /// 本次会话的能力限制（`DISABLE_V` / `DISABLE_A`）。
    restrictions: Restrictions,
}

impl ConfigSession {
    /// 用进入界面时读到的设置开一个无限制会话（标题菜单入口）。
    ///
    /// `original` 与 `editing` 是**两份独立的值**（`Gas1` 是 `Copy`，所以这是
    /// 值语义，不是共享引用）—— 这是「取消能还原」的全部前提。
    pub(crate) fn new(loaded: Gas1) -> Self {
        Self::new_with(loaded, Restrictions::none())
    }

    /// 用进入界面时读到的设置与限制标志开一个会话（`DISABLE_V` / `DISABLE_A`）。
    pub(crate) fn new_with(loaded: Gas1, restrictions: Restrictions) -> Self {
        Self {
            original: loaded,
            editing: loaded,
            path: None,
            restrictions,
        }
    }

    /// 本次会话的能力限制。
    pub(crate) const fn restrictions(&self) -> Restrictions {
        self.restrictions
    }

    /// 带上默认写盘路径（诊断用）。
    pub(crate) fn with_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 进入前的设置。
    pub(crate) const fn original(&self) -> &Gas1 {
        &self.original
    }

    /// 当前编辑镜像。
    pub(crate) const fn editing(&self) -> &Gas1 {
        &self.editing
    }

    /// 默认写盘路径（`None` = 调用方没设）。
    pub(crate) fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    /// 编辑镜像里的设置块。
    ///
    /// 生产路径读的是 [`Self::editing`]（要同时看三个音量槽）；
    /// 这个只取 `GasSettings` 的访问器留给测试与将来的诊断输出。
    #[cfg(test)]
    pub(crate) const fn settings(&self) -> &GasSettings {
        &self.editing.settings
    }

    /// 当前编辑镜像与进入时不同（原版 `DiffCheck` 的最小版本，见模块文档）。
    pub(crate) fn is_dirty(&self) -> bool {
        self.editing != self.original
    }

    /// 判断按钮是否被 `DISABLE_V` / `DISABLE_A` 禁用。
    fn blocked_reason(&self, button_id: i32) -> Option<&'static str> {
        if self.restrictions.voice && (30..=35).contains(&button_id) {
            return Some("DISABLE_V: 语音行已禁用");
        }
        if self.restrictions.restricted_items && (20..=22).contains(&button_id) {
            return Some("DISABLE_A: 游戏内受限项（20..=22）已禁用");
        }
        None
    }

    /// 点了一个按钮。
    ///
    /// `button_id` 是 `.rat` 的 `buttonID`（`docs/97` §3.3 的 33 个之一）。
    /// 不属于本界面的编号返回 [`ConfigOutcome::Ignored`] —— **不 panic、不兜底**
    /// （`23` 在原版里就是「跳转表指向空返」）。
    pub(crate) fn on_button(&mut self, button_id: i32) -> ConfigOutcome {
        let Some(mapping) = mapping::for_button(button_id) else {
            return ConfigOutcome::Ignored;
        };
        if let Some(why) = self.blocked_reason(button_id) {
            return ConfigOutcome::Blocked { button_id, why };
        }
        match mapping.group {
            Group::ConfirmSave => ConfigOutcome::ConfirmAndSave(self.editing),
            Group::CancelRevert => {
                // 原版：`[esi+0x18] & 1 == 0` 时 `ApplyConfig(&[esi+0x58])` 把**进入前**的备份
                // 灌回 GameData。所以这里也把镜像还原，让会话状态与「已取消」一致 ——
                // 否则取消之后再点一个按钮，改的是一份「本该丢掉」的镜像。
                self.editing = self.original;
                ConfigOutcome::CancelAndRevert(self.original)
            }
            Group::Option { .. } | Group::Volume { .. } => {
                mapping.apply(&mut self.editing.settings);
                ConfigOutcome::Updated {
                    preview: preview_for(mapping.group),
                    locked_buttons: self.locked_button_ids(),
                }
            }
        }
    }

    /// 当前应当处于 `%sl`（锁定）态的按钮 ID 集合（升序）。
    ///
    /// 判据来自 `docs/97` §3.3 的 `sub_40D790` / `sub_40D820`：
    /// 每次选档都会「解锁旧值按钮、锁定新值按钮」，所以
    /// **「这一格的值 == 当前配置值」就是锁定条件**。
    ///
    /// 顺序保证：遍历 [`BUTTONS`]（本身按 `buttonID` 升序），所以结果稳定，
    /// 上层拿它去比对不会被 `HashMap` 的迭代顺序坑到。
    pub(crate) fn locked_button_ids(&self) -> Vec<i32> {
        BUTTONS
            .iter()
            .filter(|m| m.is_selected(&self.editing.settings))
            .map(|m| m.button_id)
            .collect()
    }

    /// 把 `10..=41` 全部按钮的锁定态同步到按钮管理器：**先全解锁，再锁当前值**。
    ///
    /// # 为什么要「先全解锁」
    ///
    /// [`RatButtonManager::lock_button`] 是「要求当前状态相反」的：
    /// 已经锁定的再锁一次返回 `false`，没锁的解锁也返回 `false`（`0x620930A0`）。
    /// 所以不能「只锁当前选中的」——上一次选中的那个会一直停在 `%sl`。
    pub(crate) fn sync_button_locks(&self, mgr: &mut RatButtonManager) {
        for id in LOCK_RANGE {
            mgr.lock_button(id, false);
        }
        // `sub_40D820`（`0x0040D820`）：静音行启用静音锁并禁用该行 5 档音量按钮（`%sb` 变暗），
        // 解除静音时恢复该行 5 档音量按钮为可点亮状态；
        // `DISABLE_V` 时整行语音（`30..=35`）禁用；`DISABLE_A` 时受限项（`20..=22`）禁用。
        mgr.enable_button(30, !self.restrictions.voice);
        for id in 20..=22 {
            mgr.enable_button(id, !self.restrictions.restricted_items);
        }
        for (row, levels, row_blocked) in [
            (mapping::VolumeRow::Bgm, 25..=29, false),
            (mapping::VolumeRow::Voice, 31..=35, self.restrictions.voice),
            (mapping::VolumeRow::Se, 37..=41, false),
        ] {
            let enabled = !row_blocked && !row.is_muted(&self.editing.settings);
            for id in levels {
                mgr.enable_button(id, enabled);
            }
        }
        for id in self.locked_button_ids() {
            mgr.lock_button(id, true);
        }
    }

    /// 每个互斥组当前选中的按钮（诊断/测试用：同组必须恰好一个）。
    pub(crate) fn selected_per_group(&self) -> Vec<(GroupKey, i32)> {
        let mut out = Vec::new();
        for key in mapping::GROUP_KEYS {
            if let Some(m) = BUTTONS
                .iter()
                .find(|m| m.group_key() == Some(key) && m.is_selected(&self.editing.settings))
            {
                out.push((key, m.button_id));
            }
        }
        out
    }
}

/// 按钮 → 要不要试听、试听哪个。
///
/// 依据 `docs/97` §3.3：音量行「未静音时播放预览」，
/// 静音格与单选组**不播**（原版静音分支直接 `StopWave` 返回）。
fn preview_for(group: Group) -> Option<PreviewKind> {
    match group {
        Group::Volume {
            row,
            action: VolumeAction::Level { level },
        } => Some(match row {
            VolumeRow::Bgm => PreviewKind::Bgm { gain: level },
            VolumeRow::Voice => PreviewKind::Voice { gain: level },
            VolumeRow::Se => PreviewKind::Se { gain: level },
        }),
        // 静音：原版 `if (*v4) return StopWave(...)` —— 没有试听。
        Group::Volume {
            action: VolumeAction::Mute { .. },
            ..
        } => None,
        Group::Option { .. } | Group::ConfirmSave | Group::CancelRevert => None,
    }
}
