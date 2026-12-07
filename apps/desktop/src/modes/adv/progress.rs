//! ADV 进度状态容器（`SaveData` / `GameData` 的 Rust 对应物）。
//!
//! 规格来源（`reverse/ida_pseudo/GA_chs_window.c`）：
//! * `sub_41BF00`（0x0041BF00）：新档/默认初始化（`+706 = 1` 等默认值，避免「往垃圾内存上恢复」）。
//! * `sub_415B00`（0x00415B00，`LoadSlot`）：从槽结构体向 `SaveData` 恢复 4 段数据并清零 `0xC9AC` 历史区。
//! * `sub_41BC30`（0x0041BC30）：把 `SaveData` 序列化为 `GAP0` 载荷。

#![allow(dead_code, reason = "Step 2 Chunk 1 新增，待下一阶段接入 adv/mod.rs")]

use fmt_save::gap0::{ProgressTrailer, TRAILER_DEFAULT_RECORDS, TRAILER_RECORD_SIZE};
use fmt_save::{ProgressRecord, ProgressSave, SaveTime, FLG_BYTES};

/// `sub_415B00`（`0x00415B00`）读档时清零的 `SaveData+0x2EC` 历史/回看缓冲区长度（`0xC9AC` = 51628 B）。
pub(crate) const HISTORY_LEN: usize = 0xC9AC;

/// `GAP0` 头部固定 `block1_len`（`sub_41B6C0` 校验）。
const BLOCK1_LEN: u32 = 28;

/// `GAP0` 头部固定 `record_len`（`sub_41BC30` 恒写 460）。
const RECORD_LEN: u32 = 460;

/// 跨 Title → ADV → SAVELOAD 生命周期的完整进度状态（对应原版 `SaveData`）。
///
/// 四段落点与 `sub_415B00` / `sub_41BC30` 一一对应：
///
/// | 字段 | 原版偏移 | `GAP0` 对应 |
/// |---|---|---|
/// | [`Self::head28`] | `SaveData+0x90`（`0x1C` B） | `ProgressSave::unknown_18`（`[0]`=章节、`[1]`=摘要下标） |
/// | [`Self::record`] | `SaveData+0xAC`（`0x1CC` 结构） | `ProgressSave::record`（`flg` + 5 段定长 + `var1/var2` + 2×u32） |
/// | [`Self::trailer`] | `SaveData+0x278..` | `ProgressTrailer`（`word` + `byte` + 92B `blob` + `n×48B` 记录） |
/// | [`Self::history`] | `SaveData+0x2EC`（`0xC9AC` B） | 读档时按 `sub_415B00` 全零重置，不落盘 |
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaveData {
    /// `SaveData+0x90` 的 7 个 `u32`（`[0]`=章节号，`[1]`=摘要文本下标）。
    pub(crate) head28: [u32; 7],
    /// `SaveData+0xAC` 的 `0x1CC` 记录体（含 2048 个 `flg`、5 个不透明定长块、`var1/var2` 与尾 `u32`）。
    pub(crate) record: ProgressRecord,
    /// `SaveData+0x278..` 的结构化尾部（`word`、`byte`、92B `blob`、`n×48B` 记录）。
    pub(crate) trailer: ProgressTrailer,
    /// `SaveData+0x2EC` 的 51628 字节（`0xC9AC`）历史/回看缓冲区。
    pub(crate) history: Vec<u8>,
}

impl Default for SaveData {
    /// 按 `sub_41BF00`（`0x0041BF00`）的默认状态初始化：
    /// * `head28` 全 0；
    /// * `record` 为 `ProgressRecord::default()`（`unknown_tail_u32 = [1, 0]` 对应 `+706 = 1`）；
    /// * `trailer` 为 `ProgressTrailer::default()`（`version = 3`、6 条全零 48B 记录）；
    /// * `history` 为 `0xC9AC` 字节全 0。
    fn default() -> Self {
        Self {
            head28: [0; 7],
            record: ProgressRecord::default(),
            trailer: ProgressTrailer::default(),
            history: vec![0u8; HISTORY_LEN],
        }
    }
}

impl SaveData {
    /// 按 `sub_41BF00` 默认初始化后，再执行 `sub_415B00` 4 段载入。
    pub(crate) fn from_progress(progress: &ProgressSave) -> Self {
        let mut data = Self::default();
        data.load_from(progress);
        data
    }

    /// 按 `sub_415B00`（`LoadSlot`）把一份 `GAP0` 进度档恢复到当前 `SaveData`：
    /// 1. `head28` ← `progress.unknown_18`（28 B）；
    /// 2. `record` ← `progress.record`（`0x1CC` 结构）；
    /// 3. `trailer` ← `progress.trailer()`（若遇到非结构化全零旧占位尾部则回退为 `ProgressTrailer::default()`）；
    /// 4. `history` ← `0xC9AC` 字节全零重置。
    pub(crate) fn load_from(&mut self, progress: &ProgressSave) {
        self.head28 = progress.unknown_18;
        self.record = progress.record.clone();
        self.trailer = progress.trailer().unwrap_or_else(|| ProgressTrailer {
            records: vec![[0; TRAILER_RECORD_SIZE]; TRAILER_DEFAULT_RECORDS],
            ..ProgressTrailer::default()
        });
        self.history.clear();
        self.history.resize(HISTORY_LEN, 0);
    }

    /// 按 `sub_41BC30` 把当前 `SaveData` 序列化为 `ProgressSave` 供写盘。
    ///
    /// * `now`：当前时间（`GetLocalTime`）；
    /// * `chapter`：若传入 `Some(ch)` 则更新 `head28[0]`；
    /// * `flg`：从 `AdvDriver::export_save_flags()` 导出的 256 字节 flag 位图。
    pub(crate) fn to_progress_save(
        &self,
        now: SaveTime,
        chapter: Option<u32>,
        flg: [u8; FLG_BYTES],
    ) -> ProgressSave {
        let mut head28 = self.head28;
        if let Some(ch) = chapter {
            head28[0] = ch;
        }
        let mut record = self.record.clone();
        record.flg = flg;
        ProgressSave {
            time: now,
            block1_len: BLOCK1_LEN,
            unknown_18: head28,
            record_len: RECORD_LEN,
            record,
            after_record: self.trailer.to_bytes(),
        }
    }

    /// 章节号（`head28[0]`）。
    pub(crate) const fn chapter(&self) -> u32 {
        self.head28[0]
    }

    /// 设置章节号（`head28[0]`）。
    pub(crate) fn set_chapter(&mut self, chapter: u32) {
        self.head28[0] = chapter;
    }

    /// 摘要字符串下标（`head28[1]`）。
    pub(crate) const fn summary_index(&self) -> u32 {
        self.head28[1]
    }

    /// 设置摘要字符串下标（`head28[1]`）。
    pub(crate) fn set_summary_index(&mut self, summary_index: u32) {
        self.head28[1] = summary_index;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_matches_sub_41bf00_invariants() {
        let d = SaveData::default();
        assert_eq!(d.head28, [0; 7]);
        assert_eq!(d.record.unknown_tail_u32, [1, 0]);
        assert_eq!(d.trailer.version, 3);
        assert_eq!(d.trailer.records.len(), 6);
        assert_eq!(d.history.len(), HISTORY_LEN);
        assert!(d.history.iter().all(|&b| b == 0));
    }

    #[test]
    fn load_from_restores_four_regions_and_resets_history() {
        let mut data = SaveData::default();
        data.history.fill(0xAA);

        let mut trailer = ProgressTrailer::default();
        trailer.word = 0x20E;
        trailer.byte = 0x1E;
        trailer.blob[0] = 0x77;
        trailer.records[0][0] = 0x55;

        let mut record = ProgressRecord::default();
        record.flg_set(19);
        record.unknown_100[0] = 9;
        record.var1 = vec![1, 2, 3, 4];
        record.var2 = vec![5, 6];
        record.unknown_tail_u32 = [1, 3];

        let mut progress = ProgressSave {
            time: SaveTime::default(),
            block1_len: 28,
            unknown_18: [3, 35, 400, 0, 2, 5, 18],
            record_len: 460,
            record,
            after_record: trailer.to_bytes(),
        };

        data.load_from(&progress);
        assert_eq!(data.head28, [3, 35, 400, 0, 2, 5, 18]);
        assert_eq!(data.record.flg_set_ids(), vec![19]);
        assert_eq!(data.record.unknown_100[0], 9);
        assert_eq!(data.record.var1, vec![1, 2, 3, 4]);
        assert_eq!(data.record.var2, vec![5, 6]);
        assert_eq!(data.record.unknown_tail_u32, [1, 3]);
        assert_eq!(data.trailer, trailer);
        assert_eq!(data.history.len(), HISTORY_LEN);
        assert!(data.history.iter().all(|&b| b == 0));

        // 导出再解析：字节级往返一致
        let now = SaveTime {
            year: 2025,
            month: 3,
            day_of_week: 2,
            day: 4,
            hour: 20,
            minute: 29,
            second: 33,
            millisecond: 957,
        };
        let mut flg = data.record.flg;
        flg[0] |= 0x01;
        let exported = data.to_progress_save(now, Some(4), flg);
        assert_eq!(exported.time, now);
        assert_eq!(exported.block1_len, 28);
        assert_eq!(exported.record_len, 460);
        assert_eq!(exported.unknown_18[0], 4);
        assert_eq!(exported.unknown_18[1], 35);
        assert_eq!(exported.record.flg, flg);
        assert_eq!(exported.after_record, trailer.to_bytes());

        // 读回时若遇到旧式全零占位尾部，load_from 仍能安全回退到默认结构化尾部
        progress.after_record = vec![0; fmt_save::TRAILER_TAIL_LEN];
        let fallback = SaveData::from_progress(&progress);
        assert_eq!(fallback.trailer, ProgressTrailer::default());
    }
}
