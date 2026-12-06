//! 真实读写盘：`Z0` + `GAP0` 的编解码、临时文件 + 原子 rename、读档数据包。
//!
//! ```text
//! 读：  ga05.sav ──fs::read──► Z0 解压 ──► GAP0 解析 ──► ProgressSave ──► LoadedSaveGame
//! 写：  ProgressSave ──► GAP0 ──► Z0(stored deflate) ──► ga05.sav.tmp ──rename──► ga05.sav
//! ```
//!
//! 全部编解码都走 [`fmt_save`]，本模块**不自己拼一个字节**：`Z0` 的长度 / CRC
//! 与 `GAP0` 的头部字段一旦在这里重写一份，就等于把格式知识写两遍
//! （`docs/01` 事故 7 的形状）。
//!
//! # 为什么必须「先临时文件再 rename」
//!
//! `WriteSaveSlot`（`0x0041BC30`）→ `0x0041B570` 的机器码是：
//!
//! ```asm
//! 0x0041B5AF: push 0x4E26EC            ; ".tmp"
//! 0x0041B5B4: call lstrcpyA            ; 把扩展名覆写成 ".tmp"
//! 0x0041B5D4: call CreateFileA         ; CREATE_ALWAYS 打开临时文件
//! 0x0041B61A: call WriteFile
//! 0x0041B623: call CloseHandle
//!             ... 按返回值分支，成功则把 ".tmp" 改回 ".sav"
//! ```
//!
//! 也就是说：**坏档永远不会是本体的中间态**。写到一半断电，玩家最多丢掉这一次存档，
//! 不会连旧存档一起毁掉。本模块用同目录的 `gaNN.sav.tmp` + `rename` 复现这个性质
//! （同目录 rename 在同一卷上是原子的）。
//!
//! # `SaveLoadDecision` 为什么不直接返回 `DialogVariant`
//!
//! `dialog` 子模块在**另一个并行分支**上，这里 `use` 它会在合并前编译不过。
//! 所以本模块只交出「该弹哪一个」的语义枚举，由集成层翻译成
//! `router::DialogVariant`：

use std::fs;
use std::path::{Path, PathBuf};

use fmt_save::{ProgressRecord, ProgressSave, Save, SaveTime, TRAILER_TAIL_LEN};

use super::slots::slot_file_name;
use super::{SaveLoadMode, SLOT_COUNT};

/// 读档恢复出的数据包。
///
/// 字段对应 `LoadSlot`（`0x00415B00`）往 `GameData` 里拷的那几段：
///
/// | 这里 | 原版落点 |
/// |---|---|
/// | [`Self::progress`] | `GameData+0xAC`（`0x1CC` 结构，`0x00415B50` 的 `sub_412600`） |
/// | [`Self::target_scene_id`] | `GameData+0x270`（`0x004160F0` 拿来 `RequestSceneChange`） |
/// | [`Self::flg_popcount`] | 诊断用（`docs/52` §五「周目推进」指标） |
/// | [`Self::time`] / [`Self::slot`] | 日志 / UI |
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoadedSaveGame {
    /// 槽索引（`0..11`）。
    pub(crate) slot: usize,
    /// 从 `.sav` 里读到的（**不是**当前时间）。
    pub(crate) time: SaveTime,
    /// 读档后要切去的场景号（原版 `[GameData+0x270]`，ADV = `2`）。
    ///
    /// `None` = 存档里这一段是 0 / 认不出，调用方不要切场景。
    /// 取值来源见 [`target_scene_id_of`]。
    pub(crate) target_scene_id: Option<u32>,
    /// 整份进度档。
    pub(crate) progress: Box<ProgressSave>,
    /// 置位的 flag 个数（诊断用）。
    pub(crate) flg_popcount: usize,
    /// 读文件时用的路径。
    pub(crate) path: PathBuf,
}

impl LoadedSaveGame {
    /// 置位的 flag id 列表（升序）。
    #[cfg(test)]
    pub(crate) fn flg_set_ids(&self) -> Vec<usize> {
        self.progress.record.flg_set_ids()
    }
}

/// 某槽被点击之后该弹什么。
///
/// 语义完全照 `sub_415F70`（`0x00415F70..0x00416021`）：
///
/// | 模式 | 槽状态 | `dialog` | 本枚举 |
/// |---|---|---|---|
/// | [`SaveLoadMode::Load`] | 非空 | `type=2 'load'`（`pdscr01.rat`） | [`Self::AskLoad`] |
/// | [`SaveLoadMode::Load`] | 空 | **禁用，点不动**（`%sb`） | [`Self::DisabledEmptySlot`] |
/// | [`SaveLoadMode::Save`] | 非空 | `type=3 'overwrite'`（`pdscr02.rat`） | [`Self::AskOverwrite`] |
/// | [`SaveLoadMode::Save`] | 空 | `type=6 'save'`（`pdscr05.rat`） | [`Self::AskSaveNew`] |
/// | 任一 | 返回按钮 | — | [`Self::ReturnToParent`] |
///
/// # 读档模式点空槽是「点不动」而不是「弹个提示」
///
/// 空槽在读档模式下被 `EnableRatButton(210+i, 0)` 禁用，`PtCanClick` 根本不会
/// 把它当成命中目标 —— 所以 [`Self::DisabledEmptySlot`] 只可能由**直接注入
/// 按钮编号**的调试路径产生（键盘/脚本），正常鼠标点不到。留这个分支是为了
/// 「收到禁用按钮的点击」时有明确答案，而不是当成 `ReturnToParent` 之类的错动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveLoadDecision {
    /// 弹 `dialog(2)`（`load`）：读档确认。
    AskLoad {
        /// 槽索引（`0..11`）。
        slot: usize,
    },
    /// 弹 `dialog(3)`（`overwrite`）：覆盖已有存档确认。
    AskOverwrite {
        /// 槽索引。
        slot: usize,
    },
    /// 弹 `dialog(6)`（`save`）：写入空槽确认。
    AskSaveNew {
        /// 槽索引。
        slot: usize,
    },
    /// 关闭存取档界面、返回上级场景（`222` / `242` / `Esc`）。
    ReturnToParent,
    /// 点在空槽上（读档模式）。
    DisabledEmptySlot {
        /// 槽索引。
        slot: usize,
    },
}

/// 某个按钮编号在当前模式下的决定。
///
/// 不是本界面的按钮 → `None`（**不**兜底成 `ReturnToParent`：
/// `221`、`223..=229`、`241` 在跳表里是空返回，它们也不该被当成「返回」）。
pub(crate) fn decide(
    mode: SaveLoadMode,
    table: &super::SlotTable,
    button_id: i32,
) -> Option<SaveLoadDecision> {
    if mode.is_return_button(button_id) {
        return Some(SaveLoadDecision::ReturnToParent);
    }
    let slot = mode.button_id_to_slot(button_id)?;
    let occupied = !table.is_empty(slot);
    Some(match (mode, occupied) {
        (SaveLoadMode::Load, true) => SaveLoadDecision::AskLoad { slot },
        (SaveLoadMode::Load, false) => SaveLoadDecision::DisabledEmptySlot { slot },
        (SaveLoadMode::Save, true) => SaveLoadDecision::AskOverwrite { slot },
        (SaveLoadMode::Save, false) => SaveLoadDecision::AskSaveNew { slot },
    })
}

/// 读一个槽并解出恢复数据包。
///
/// 与 [`super::SlotTable::scan_dir`] 的区别：这里**不吞错**。扫描是「画界面，
/// 坏档也要能把 11 行画出来」，读档是「玩家点了这个槽」，坏档必须明确报错
/// 让上层弹提示，而不是悄悄跳到别处。
pub(crate) fn load_slot(save_dir: &Path, slot_idx: usize) -> Result<LoadedSaveGame, String> {
    if slot_idx >= SLOT_COUNT {
        return Err(format!(
            "槽索引 {slot_idx} 越界（合法 0..{SLOT_COUNT}，对应 ga01..ga11.sav）"
        ));
    }
    let path = save_dir.join(slot_file_name(slot_idx));
    let bytes = fs::read(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let save = Save::decode(&bytes).map_err(|e| format!("解 {} 失败：{e}", path.display()))?;
    let progress = match save {
        Save::Progress(p) => p,
        Save::Settings(_) => {
            return Err(format!(
                "{} 是 GAS1 设置档，不是进度档（槽 {} 只能放 ga01..ga11）",
                path.display(),
                slot_idx + 1
            ))
        }
    };
    let target_scene_id = target_scene_id_of(&progress);
    let flg_popcount = progress.record.flg_popcount() as usize;
    let time = progress.time;
    Ok(LoadedSaveGame {
        slot: slot_idx,
        time,
        target_scene_id,
        progress,
        flg_popcount,
        path,
    })
}

/// 从一份进度档里取「读档后要切去的场景号」。
///
/// # 位置依据
///
/// `0x00412600`（`sub_412600`）把槽结构体的 `[src+0x1C4]` 复制到
/// `dst+0x1C4`，而 `LoadSlot` 调用它时 `dst = GameData + 0xAC`，于是
/// `GameData + 0xAC + 0x1C4 = GameData + 0x270`（`docs/97` §5.2 的关键地址恒等式）。
/// 槽结构体里 `+0x1C4` 的位置见 `ReadSaveSlotMeta`（`0x0041BAE0`）的尾部：
///
/// ```asm
/// 0x0041BA01: mov ecx, [eax]            ; 定长字段之后第一个 u32
/// 0x0041BA06: mov [ebx+0x198], ecx      ; 先暂存到 +0x198
/// ...（var1 / var2 两段变长块，各占 4 字节长度前缀）...
/// 0x0041BC04: mov ecx, [ebp]            ; ★ var2 之后的第 1 个 u32
/// 0x0041BC0A: mov [ebx+0x1C4], ecx      ; → 槽结构体 +0x1C4 = 场景号
/// 0x0041BC11: mov edx, [ebp+4]
/// 0x0041BC18: mov [ebx+0x1C8], edx      ; 槽结构体 +0x1C8（读档时也一起拷）
/// ```
///
/// 扫过整段源缓冲后，那个「第 1 个 u32」正落在 `GAP0` 头里未被命名的
/// `unknown_18[6]`（`+0x30`），第 2 个落在 `record_len`（`+0x34`，实测恒 460）。
/// 也就是说原版是靠「按长度前缀顺序走完记录块」而不是靠固定偏移拿到它的；
/// 本 crate 里 `ProgressRecord` 已经把两段变长块命名好，所以这里可以直接取
/// `unknown_18[6]`，语义等价且不会随 `var1` 长度变化而错位。
///
/// # 取值
///
/// 11 个真实存档里它分别是 `19 / 5 / 18 / 5 / 9 / 18 / 5 / 5 / 5 / 0 / 5`，
/// 与 `docs/97` 附表里「ADV = 2」并不吻合 —— 所以这里**只透传，不解释**：
/// 0 当「没有场景号」，其余原样返回。真正的场景号映射留给集成层
/// （有 `GameData` 上下文时才说得清 `5` / `18` / `19` 是什么）。
pub(crate) fn target_scene_id_of(progress: &ProgressSave) -> Option<u32> {
    match progress.unknown_18[6] {
        0 => None,
        n => Some(n),
    }
}

/// 把一份进度档写进某槽，返回最终路径。
///
/// 目录不存在会自动创建（原版 `sub_41B2D0` 首分支就是截到最后一个 `\` 后
/// `CreateDirectoryA`，`docs/52` §四）。
///
/// # 步骤
///
/// 1. 编码成 `Z0 + stored deflate`（[`Save::encode`]，格式细节在 `crates/fmt-save`）；
/// 2. 写到同目录的 `gaNN.sav.tmp`；
/// 3. `fs::rename` 覆盖 `gaNN.sav`（同卷原子）。
///
/// 任何一步失败都**不留下半份 `.sav`**：第 1、2 步失败时本体还没被碰过，
/// 第 3 步失败时会顺手删掉 `.tmp`。
pub(crate) fn write_slot(
    save_dir: &Path,
    slot_idx: usize,
    progress: &ProgressSave,
) -> Result<PathBuf, String> {
    if slot_idx >= SLOT_COUNT {
        return Err(format!(
            "槽索引 {slot_idx} 越界（合法 0..{SLOT_COUNT}，对应 ga01..ga11.sav）"
        ));
    }
    fs::create_dir_all(save_dir)
        .map_err(|e| format!("建存档目录 {} 失败：{e}", save_dir.display()))?;

    let name = slot_file_name(slot_idx);
    let final_path = save_dir.join(&name);
    let tmp_path = save_dir.join(format!("{name}.tmp"));

    let disk = Save::Progress(Box::new(progress.clone())).encode();
    // 写完再 rename 之前先确保临时文件完整落地：`.tmp` 残留是可接受的
    // （下次写同一个槽会直接覆盖），半份 `.sav` 才是不可接受的。
    if let Err(e) = fs::write(&tmp_path, &disk) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("写临时文件 {} 失败：{e}", tmp_path.display()));
    }
    if let Err(e) = fs::rename(&tmp_path, &final_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "把 {} 重命名成 {} 失败：{e}",
            tmp_path.display(),
            final_path.display()
        ));
    }
    Ok(final_path)
}

/// 槽 `.sav` 在磁盘上的字节数（诊断用；不存在时 `None`）。
#[cfg(test)]
pub(crate) fn slot_disk_len(save_dir: &Path, slot_idx: usize) -> Option<u64> {
    fs::metadata(save_dir.join(slot_file_name(slot_idx)))
        .ok()
        .map(|m| m.len())
}

/// 构造一份**合法且可编解码**的进度档，用于「在 ADV 里存档」时落盘。
///
/// 字段选择依据（全部是「已知为真」的部分，未确认的一律取真实样本的**常见值**
/// 并注明，不假装知道语义）：
///
/// | 字段 | 取值 | 依据 |
/// |---|---|---|
/// | [`ProgressSave::time`] | 传入的 `now` | `SaveSlotWrite` 里 `GetLocalTime` 之后写进去 |
/// | [`ProgressSave::block1_len`] | `28` | `sub_41B6C0` 明确校验 `+0x14 == 28`，别的值会被判坏档 |
/// | [`ProgressSave::unknown_18`] | 全 0 | 未确认（`docs/52` §七 U7）；0 是真实样本里也出现过的值 |
/// | [`ProgressSave::record_len`] | `460` | 22/22 实测恒 460 |
/// | [`ProgressRecord::flg`] | 按 `flg_bits` 置位 | 位图语义已确认（`0x41C250`） |
/// | [`ProgressRecord::unknown_*`] | 全 0 | 未确认（U3），全 0 是真样本 ga01 的形状 |
/// | [`ProgressRecord::var1`]/`var2` | 空 | 未确认（U3）；小档（`ga02..ga08`）就是空 |
/// | [`ProgressRecord::unknown_tail_u32`] | `[1, 0]` | 22/22 第一个恒 1；第二个取最常见的 0 |
/// | [`ProgressSave::after_record`] | 399 个 0 | 长度 22/22 恒 399；内容未确认（U3） |
///
/// `scene_id` 落在 `unknown_18[6]`（见 [`target_scene_id_of`]），这样写完能自己读回来。
///
/// `flg_bits` 里**越界的下标被忽略**（`ProgressRecord::flg_set` 本身就不 panic）。
pub(crate) fn make_minimal_progress_snapshot(
    now: SaveTime,
    scene_id: u32,
    flg_bits: &[usize],
) -> ProgressSave {
    let mut record = ProgressRecord::default();
    for &bit in flg_bits {
        record.flg_set(bit);
    }
    let mut unknown_18 = [0u32; 7];
    unknown_18[6] = scene_id;
    ProgressSave {
        time: now,
        block1_len: 28,
        unknown_18,
        record_len: 460,
        record,
        after_record: vec![0u8; TRAILER_TAIL_LEN],
    }
}

/// 把「现在」取成 `SYSTEMTIME` 语义的 [`SaveTime`]（原版 `GetLocalTime`）。
///
/// 星期几按 1970-01-01 是周四（`day_of_week == 4`）推算，与 Win32 的
/// 「0 = 周日」一致。纯日历算术，不引第三方库。
pub(crate) fn now_as_save_time() -> SaveTime {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let total_secs = since.as_secs();
    let millisecond = (since.subsec_millis() % 1000) as u16;
    let days = (total_secs / 86_400) as i64;
    let rem = total_secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    // 1970-01-01 是周四（4）
    let day_of_week = (((days % 7) + 7 + 4) % 7) as u16;
    SaveTime {
        year,
        month,
        day_of_week,
        day,
        hour: (rem / 3600) as u16,
        minute: ((rem % 3600) / 60) as u16,
        second: (rem % 60) as u16,
        millisecond,
    }
}

/// 自 1970-01-01 起的天数 → `(年, 月, 日)`。
///
/// 这是 Howard Hinnant 的 `civil_from_days` 算法（公历，含 400 年闰年周期），
/// 对 1970..9999 全区间正确。写成独立函数是为了能被单元测试直接钉住。
fn civil_from_days(days: i64) -> (u16, u16, u16) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    (year as u16, m as u16, d as u16)
}

#[cfg(test)]
mod internal_tests {
    use super::*;

    #[test]
    fn civil_from_days_matches_known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(1), (1970, 1, 2));
        assert_eq!(civil_from_days(31), (1970, 2, 1));
        // 2000-02-29（闰年闰日）
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        // 2025-03-04（docs/52 的 ga02 时间戳）
        assert_eq!(civil_from_days(20_151), (2025, 3, 4));
        // 2024-12-31
        assert_eq!(civil_from_days(20_088), (2024, 12, 31));
    }

    #[test]
    fn now_as_save_time_is_in_range() {
        let t = now_as_save_time();
        assert!(t.is_in_range(), "{t:?} 应落在 SYSTEMTIME 的合法范围里");
        // 这道断言会随年份推进而失效，所以只钉「不早于 2025」
        assert!(t.year >= 2025, "系统时钟应在 2025 之后，实际 {}", t.year);
    }
}
