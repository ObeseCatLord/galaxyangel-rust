//! `CONFIG` 的 33 个按钮 → `GAS1` 设置块写入位置的**唯一**映射表。
//!
//! 依据：`docs/97-2D界面虚表与音效高亮逆向.md` §3.3（`poscr01..04.rat` 的按钮 ID
//! 与 `0x004D39E0..0x004D3AEC` 那 9 张值表）+ `docs/35` §3.6（互斥组表）。
//!
//! ```text
//! 10..=12 → +0x00   三档（10→2, 11→1, 12→0，默认 1）
//! 13..=15 → +0x04   三档（13→2, 14→1, 15→0，默认 1）
//! 16..=17 → +0x08   两档（17→1, 16→0，默认 1）
//! 18..=19 → +0x0C   纹理位深（18→16, 19→32，默认 32）
//! 20..=22 → +0x10   三档（20→2, 21→1, 22→0，默认 0）
//! 24..=29 → +0x14 音量 / +0x18 静音   BGM
//! 30..=35 → +0x1C 音量 / +0x20 静音   VOICE
//! 36..=41 → +0x24 音量 / +0x28 静音   SE
//! 42      → 确定 / 保存并返回
//! 43      → 取消 / 还原并返回
//! 23      → **不存在**（`.rat` 里没有 `pobtn14`，跳转表指向空返）
//! ```
//!
//! # 为什么不按「按钮序号」算偏移
//!
//! `pobtnNN` 与 `buttonID` 是**两套编号**：`pobtn01..13` → `10..22`，
//! `pobtn15..34` → `24..43`，中间名字断在 14、ID 断在 22→24（`docs/35` §3.4）。
//! 任何「`buttonID - 10` 当数组下标」的写法都会在 23 之后整体错位一格。
//! 所以这里是一张**逐条写出按钮 ID** 的 `const` 表，而不是算出来的。
//!
//! # 字段语义：只认偏移，不认名字
//!
//! `crates/fmt-save` 已经把 `+0x00..+0x08` 记作 `unknown_00: [u32;3]`、
//! `+0x10` 记作 `unknown_10`、`+0x18/+0x20/+0x28` 记作 `unknown_18/20/28`
//! （`docs/52` §二 只确认了「三个音量 + 位深」，其余标「未知」）。
//! 本模块**不改上游命名**：写入位置一律用 `GasSettings` 的原字段，
//! 语义标注只出现在注释里 —— 说「这一组是 BGM 音量」有 `docs/97` §3.3 的
//! 试听 wav 绑定（`BGM_A01.wav`）作证，但那是**界面到偏移**的证据，
//! 不足以把字段改名成 `bgm_volume` 而与 `docs/52` §七 U1 的「未确认」冲突。
//!
//! 同理 `+0x18/+0x20/+0x28` 这三个 dword：`docs/97` §3.3 依据
//! `sub_40D600/690/710` 的四个参数把它们认作**静音标志槽**，
//! 但 `fmt-save` 叫它们 `unknown_*`，所以这里读写的就是 `unknown_*`，
//! 并在 [`VolumeRow`] 的文档里写清这个不一致。

use fmt_save::GasSettings;

/// 三个音量行里「静音」那一格的占位值（三行都是 `4700`）。
///
/// `docs/35` §3.6：`sub_40D820` 的选档循环从第 2 格的值起步，静音格的 `4700`
/// **从不参与选档**；它只是让六格保持 `{id, value}` 等距结构。
/// `docs/38` §3.3 里 `4700` = `-47.0 dB`，正是引擎定义的「无声阈值」。
pub(crate) const MUTE_PLACEHOLDER: i32 = 4700;

/// BGM 行的 5 档音量（`0x4D3A60`，`docs/97` §3.3 / `docs/35` §3.6）。
pub(crate) const BGM_LEVELS: [i32; 5] = [3050, 2151, 1389, 879, 700];
/// VOICE 行的 5 档音量（`0x4D3A90`）。
pub(crate) const VOICE_LEVELS: [i32; 5] = [2520, 1630, 868, 358, 179];
/// SE 行的 5 档音量（`0x4D3AC0`）。
pub(crate) const SE_LEVELS: [i32; 5] = [3008, 2109, 1327, 837, 658];

/// 单选组写进 `GasSettings` 的哪个 `u32` 槽（**只按偏移命名**，见模块文档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum OptionSlot {
    /// `+0x00` → `unknown_00[0]`（按钮 `10..=12`）。
    Unknown00,
    /// `+0x04` → `unknown_00[1]`（按钮 `13..=15`）。
    Unknown04,
    /// `+0x08` → `unknown_00[2]`（按钮 `16..=17`）。
    Unknown08,
    /// `+0x0C` → `tex_depth`（按钮 `18..=19`）。
    ///
    /// 这是**唯一有代码证据**的选项：`sub_422700` / `*(776+12)!=32` 分支
    /// （`docs/52` §二），值是 16 或 32。
    TexDepth,
    /// `+0x10` → `unknown_10`（按钮 `20..=22`）。
    Unknown10,
}

impl OptionSlot {
    /// 结构内偏移（诊断/测试用，也是「同一组」的判据）。
    #[cfg(test)]
    pub(crate) const fn offset(self) -> u32 {
        match self {
            Self::Unknown00 => 0x00,
            Self::Unknown04 => 0x04,
            Self::Unknown08 => 0x08,
            Self::TexDepth => 0x0C,
            Self::Unknown10 => 0x10,
        }
    }

    /// 读当前值。
    pub(crate) fn read(self, s: &GasSettings) -> u32 {
        match self {
            Self::Unknown00 => s.unknown_00[0],
            Self::Unknown04 => s.unknown_00[1],
            Self::Unknown08 => s.unknown_00[2],
            Self::TexDepth => s.tex_depth,
            Self::Unknown10 => s.unknown_10,
        }
    }

    /// 写一个值（**只写这一个 u32**，其余字节原样保留）。
    pub(crate) fn write(self, s: &mut GasSettings, value: u32) {
        match self {
            Self::Unknown00 => s.unknown_00[0] = value,
            Self::Unknown04 => s.unknown_00[1] = value,
            Self::Unknown08 => s.unknown_00[2] = value,
            Self::TexDepth => s.tex_depth = value,
            Self::Unknown10 => s.unknown_10 = value,
        }
    }
}

/// 三条音量行。
///
/// 每行占**两个** dword：音量（`+0x14/+0x1C/+0x24`）与静音标志
/// （`+0x18/+0x20/+0x28`）。后者在 `fmt-save` 里叫 `unknown_18/20/28`
/// —— 见模块文档「字段语义：只认偏移，不认名字」。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum VolumeRow {
    /// `+0x14` 音量 / `+0x18` 静音，试听 `BGM_A01.wav`。
    Bgm,
    /// `+0x1C` 音量 / `+0x20` 静音，试听 `GA101111.wav`。
    Voice,
    /// `+0x24` 音量 / `+0x28` 静音，试听 `sea_0108.wav`。
    Se,
}

impl VolumeRow {
    /// 音量槽的偏移。
    #[cfg(test)]
    pub(crate) const fn volume_offset(self) -> u32 {
        match self {
            Self::Bgm => 0x14,
            Self::Voice => 0x1C,
            Self::Se => 0x24,
        }
    }

    /// 静音标志槽的偏移。
    #[cfg(test)]
    pub(crate) const fn mute_offset(self) -> u32 {
        match self {
            Self::Bgm => 0x18,
            Self::Voice => 0x20,
            Self::Se => 0x28,
        }
    }

    /// 读音量（`i32`，`fmt-save` 里就是 `i32`）。
    pub(crate) const fn volume(self, s: &GasSettings) -> i32 {
        match self {
            Self::Bgm => s.volume_a,
            Self::Voice => s.volume_b,
            Self::Se => s.volume_c,
        }
    }

    /// 写音量。
    pub(crate) fn set_volume(self, s: &mut GasSettings, value: i32) {
        match self {
            Self::Bgm => s.volume_a = value,
            Self::Voice => s.volume_b = value,
            Self::Se => s.volume_c = value,
        }
    }

    /// 静音标志是否非 0（原版 `if (*v4) return StopWave(...)`，`docs/38` §3.5）。
    pub(crate) const fn is_muted(self, s: &GasSettings) -> bool {
        match self {
            Self::Bgm => s.unknown_18 != 0,
            Self::Voice => s.unknown_20 != 0,
            Self::Se => s.unknown_28 != 0,
        }
    }

    /// 写静音标志（`true` → `1`，`false` → `0`）。
    pub(crate) fn set_muted(self, s: &mut GasSettings, muted: bool) {
        let flag = u32::from(muted);
        match self {
            Self::Bgm => s.unknown_18 = flag,
            Self::Voice => s.unknown_20 = flag,
            Self::Se => s.unknown_28 = flag,
        }
    }

    /// 本行的 5 档音量（静音格不在里面）。
    ///
    /// # 为什么保留它（而不是直接从常量表取）
    ///
    /// 生产路径只按 `buttonID` 查 [`BUTTONS`]（每行已经写死了 `level`），
    /// 所以这里没有调用者。但**「这一行的 5 档具体是哪 5 个值」是数据契约**：
    /// 表里 24..=41 的 `level` 必须与这三张常量表逐项一致 ——
    /// 用这个访问器就能在测试里把「同一个判据只写一遍」这条钉住。
    #[allow(
        dead_code,
        reason = "行 → 档位表的访问器：表里的 level 必须与它一致（测试钉住）"
    )]
    pub(crate) const fn levels(self) -> &'static [i32; 5] {
        match self {
            Self::Bgm => &BGM_LEVELS,
            Self::Voice => &VOICE_LEVELS,
            Self::Se => &SE_LEVELS,
        }
    }

    /// 本行音量的出厂默认值（`docs/52` §二 2.1 的三个 `.data` 常量）。
    #[allow(
        dead_code,
        reason = "行 → 出厂默认值的访问器（`docs/52` §二 2.1 的三个 .data 常量）"
    )]
    pub(crate) const fn default_volume(self) -> i32 {
        match self {
            Self::Bgm => fmt_save::DEFAULT_VOLUME_A,
            Self::Voice => fmt_save::DEFAULT_VOLUME_B,
            Self::Se => fmt_save::DEFAULT_VOLUME_C,
        }
    }
}

/// 一个音量按钮要做的事：静音，或者选一档。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VolumeAction {
    /// 静音：标志置 1，音量写成 [`MUTE_PLACEHOLDER`]。
    ///
    /// `docs/97` §3.3 把这一格记作 `24→4700`（「或静音」），
    /// `docs/38` §3.5 的 `sub_40D600` 在标志非 0 时直接 `StopWave` 不设音量。
    /// 两者合起来就是这里的写法：标志与占位值一起落，**档位不受影响**
    /// （点任一档会同时把标志清 0 并写回该档音量）。
    Mute {
        /// 静音格在值表里的占位值（恒为 [`MUTE_PLACEHOLDER`]）。
        placeholder: i32,
    },
    /// 选中某一档：标志清 0，音量写这一档的值。
    Level {
        /// `docs/97` §3.3 值表里该按钮对应的音量值。
        level: i32,
    },
}

/// 一个按钮属于哪一组、带什么值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    /// 单选组（三档 / 两档 / 位深），写一个 `u32` 槽。
    Option {
        /// 写到哪个槽（决定「同一组」）。
        slot: OptionSlot,
        /// 这个按钮代表的值。
        value: u32,
    },
    /// 音量组的某一格。
    Volume {
        /// 哪一行（BGM / VOICE / SE）。
        row: VolumeRow,
        /// 静音还是选档。
        action: VolumeAction,
    },
    /// 按钮 `42`：确定 / 保存并返回（`0x0040D392` 置 `[esi+0x18] |= 1`）。
    ConfirmSave,
    /// 按钮 `43`：取消 / 还原并返回。
    CancelRevert,
}

/// 表里的一行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ButtonMapping {
    /// `.rat` 里的 `buttonID`（**不是** `pobtnNN` 的编号）。
    pub button_id: i32,
    /// 这一行做什么。
    pub group: Group,
}

impl ButtonMapping {
    /// 写进设置块（只改本按钮负责的字段）。
    pub(crate) fn apply(&self, s: &mut GasSettings) {
        match self.group {
            Group::Option { slot, value } => slot.write(s, value),
            Group::Volume {
                row,
                action: VolumeAction::Mute { .. },
            } => {
                // `sub_40D820` (`0x0040D820`): 静音按钮是开关（`*a4 = (*a4 == 0)`），
                // 再次点击解除静音并恢复原档位音量（不覆盖 `volume_a/b/c`）。
                let next_muted = !row.is_muted(s);
                row.set_muted(s, next_muted);
            }
            Group::Volume {
                row,
                action: VolumeAction::Level { level },
            } => {
                row.set_muted(s, false);
                row.set_volume(s, level);
            }
            // 42 / 43 不写设置块 —— 它们是「提交 / 丢弃」，由 `ConfigSession` 处理。
            Group::ConfirmSave | Group::CancelRevert => {}
        }
    }

    /// 当前设置下这个按钮是不是**已选中**（= 该显示 `%sl` 锁定态）。
    ///
    /// `docs/97` §3.3：`sub_40D790` / `sub_40D820` 在每次选档后
    /// 「解锁旧值按钮 `%sl`、锁定新值按钮 `%sl`」，所以锁定判据就是
    /// 「这一格的值 == 当前配置值」。
    pub(crate) fn is_selected(&self, s: &GasSettings) -> bool {
        match self.group {
            Group::Option { slot, value } => slot.read(s) == value,
            Group::Volume {
                row,
                action: VolumeAction::Mute { .. },
            } => row.is_muted(s),
            Group::Volume {
                row,
                action: VolumeAction::Level { level },
            } => !row.is_muted(s) && row.volume(s) == level,
            // 42 / 43 是动作按钮，没有「选中」态。
            Group::ConfirmSave | Group::CancelRevert => false,
        }
    }

    /// 这一行属于哪个互斥组（`None` = 动作按钮，不参与互斥）。
    pub(crate) const fn group_key(&self) -> Option<GroupKey> {
        match self.group {
            Group::Option { slot, .. } => Some(GroupKey::Option(slot)),
            Group::Volume { row, .. } => Some(GroupKey::Volume(row)),
            Group::ConfirmSave | Group::CancelRevert => None,
        }
    }
}

/// 互斥组的身份（用于「同组只能锁一个」的检查与诊断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum GroupKey {
    /// 单选组，按槽区分。
    Option(OptionSlot),
    /// 音量组，按行区分（静音与 5 档同属一组）。
    Volume(VolumeRow),
}

/// **全部 33 个按钮**（`10..=22`、`24..=43`，显式排除 `23`）。
///
/// 顺序按 `buttonID` 升序，与 `.rat` 里对象的顺序一致（`docs/35` §3.4）。
/// 单测逐条核对「ID 集合 == 10..=22 ∪ 24..=43」——
/// 少一条、多一条、把 23 写进来都会红。
pub(crate) const BUTTONS: [ButtonMapping; 33] = [
    // ---- 单选组：+0x00（10→2, 11→1, 12→0）----
    ButtonMapping {
        button_id: 10,
        group: Group::Option {
            slot: OptionSlot::Unknown00,
            value: 2,
        },
    },
    ButtonMapping {
        button_id: 11,
        group: Group::Option {
            slot: OptionSlot::Unknown00,
            value: 1,
        },
    },
    ButtonMapping {
        button_id: 12,
        group: Group::Option {
            slot: OptionSlot::Unknown00,
            value: 0,
        },
    },
    // ---- 单选组：+0x04（13→2, 14→1, 15→0）----
    ButtonMapping {
        button_id: 13,
        group: Group::Option {
            slot: OptionSlot::Unknown04,
            value: 2,
        },
    },
    ButtonMapping {
        button_id: 14,
        group: Group::Option {
            slot: OptionSlot::Unknown04,
            value: 1,
        },
    },
    ButtonMapping {
        button_id: 15,
        group: Group::Option {
            slot: OptionSlot::Unknown04,
            value: 0,
        },
    },
    // ---- 单选组：+0x08（17→1, 16→0）----
    ButtonMapping {
        button_id: 16,
        group: Group::Option {
            slot: OptionSlot::Unknown08,
            value: 0,
        },
    },
    ButtonMapping {
        button_id: 17,
        group: Group::Option {
            slot: OptionSlot::Unknown08,
            value: 1,
        },
    },
    // ---- 纹理位深：+0x0C（18→16, 19→32）----
    ButtonMapping {
        button_id: 18,
        group: Group::Option {
            slot: OptionSlot::TexDepth,
            value: 16,
        },
    },
    ButtonMapping {
        button_id: 19,
        group: Group::Option {
            slot: OptionSlot::TexDepth,
            value: fmt_save::TEX_DEPTH_32,
        },
    },
    // ---- 单选组：+0x10（20→2, 21→1, 22→0）----
    ButtonMapping {
        button_id: 20,
        group: Group::Option {
            slot: OptionSlot::Unknown10,
            value: 2,
        },
    },
    ButtonMapping {
        button_id: 21,
        group: Group::Option {
            slot: OptionSlot::Unknown10,
            value: 1,
        },
    },
    ButtonMapping {
        button_id: 22,
        group: Group::Option {
            slot: OptionSlot::Unknown10,
            value: 0,
        },
    },
    // ---- BGM 行：+0x14 音量 / +0x18 静音（0x4D3A60）----
    ButtonMapping {
        button_id: 24,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Mute {
                placeholder: MUTE_PLACEHOLDER,
            },
        },
    },
    ButtonMapping {
        button_id: 25,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Level {
                level: BGM_LEVELS[0],
            },
        },
    },
    ButtonMapping {
        button_id: 26,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Level {
                level: BGM_LEVELS[1],
            },
        },
    },
    ButtonMapping {
        button_id: 27,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Level {
                level: BGM_LEVELS[2],
            },
        },
    },
    ButtonMapping {
        button_id: 28,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Level {
                level: BGM_LEVELS[3],
            },
        },
    },
    ButtonMapping {
        button_id: 29,
        group: Group::Volume {
            row: VolumeRow::Bgm,
            action: VolumeAction::Level {
                level: BGM_LEVELS[4],
            },
        },
    },
    // ---- VOICE 行：+0x1C 音量 / +0x20 静音（0x4D3A90）----
    ButtonMapping {
        button_id: 30,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Mute {
                placeholder: MUTE_PLACEHOLDER,
            },
        },
    },
    ButtonMapping {
        button_id: 31,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Level {
                level: VOICE_LEVELS[0],
            },
        },
    },
    ButtonMapping {
        button_id: 32,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Level {
                level: VOICE_LEVELS[1],
            },
        },
    },
    ButtonMapping {
        button_id: 33,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Level {
                level: VOICE_LEVELS[2],
            },
        },
    },
    ButtonMapping {
        button_id: 34,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Level {
                level: VOICE_LEVELS[3],
            },
        },
    },
    ButtonMapping {
        button_id: 35,
        group: Group::Volume {
            row: VolumeRow::Voice,
            action: VolumeAction::Level {
                level: VOICE_LEVELS[4],
            },
        },
    },
    // ---- SE 行：+0x24 音量 / +0x28 静音（0x4D3AC0）----
    ButtonMapping {
        button_id: 36,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Mute {
                placeholder: MUTE_PLACEHOLDER,
            },
        },
    },
    ButtonMapping {
        button_id: 37,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Level {
                level: SE_LEVELS[0],
            },
        },
    },
    ButtonMapping {
        button_id: 38,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Level {
                level: SE_LEVELS[1],
            },
        },
    },
    ButtonMapping {
        button_id: 39,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Level {
                level: SE_LEVELS[2],
            },
        },
    },
    ButtonMapping {
        button_id: 40,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Level {
                level: SE_LEVELS[3],
            },
        },
    },
    ButtonMapping {
        button_id: 41,
        group: Group::Volume {
            row: VolumeRow::Se,
            action: VolumeAction::Level {
                level: SE_LEVELS[4],
            },
        },
    },
    // ---- 确定 / 取消 ----
    ButtonMapping {
        button_id: 42,
        group: Group::ConfirmSave,
    },
    ButtonMapping {
        button_id: 43,
        group: Group::CancelRevert,
    },
];

/// 全部 33 行（只读）。
pub(crate) fn all() -> &'static [ButtonMapping] {
    &BUTTONS
}

/// 按 `buttonID` 查一行；不属于本界面的按钮（含 `23`）返回 `None`。
pub(crate) fn for_button(button_id: i32) -> Option<&'static ButtonMapping> {
    BUTTONS.iter().find(|m| m.button_id == button_id)
}

/// 某个互斥组里全部按钮的 `buttonID`（升序；诊断与「同组互斥」测试用）。
pub(crate) fn buttons_in_group(key: GroupKey) -> Vec<i32> {
    BUTTONS
        .iter()
        .filter(|m| m.group_key() == Some(key))
        .map(|m| m.button_id)
        .collect()
}

/// 所有互斥组（顺序：先单选组按偏移，后三条音量行）。
pub(crate) const GROUP_KEYS: [GroupKey; 8] = [
    GroupKey::Option(OptionSlot::Unknown00),
    GroupKey::Option(OptionSlot::Unknown04),
    GroupKey::Option(OptionSlot::Unknown08),
    GroupKey::Option(OptionSlot::TexDepth),
    GroupKey::Option(OptionSlot::Unknown10),
    GroupKey::Volume(VolumeRow::Bgm),
    GroupKey::Volume(VolumeRow::Voice),
    GroupKey::Volume(VolumeRow::Se),
];

/// 需要同步 `%sl` 锁定态的按钮范围（`docs/97` §3.3：只有 `10..=41` 参与互斥，
/// `42/43` 是动作按钮，`23` 不存在）。
pub(crate) const LOCK_RANGE: std::ops::RangeInclusive<i32> = 10..=41;
