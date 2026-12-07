//! 鉴赏界面的状态机：按钮 `180..=200` → 视图切换 / 资源名 / BGM 动作。
//!
//! # 视图与 `docs/97` §4.2 的对应
//!
//! ```text
//! Select                 pxscr02.rat   按钮 180..185（6 个分类）+ 底部栏 195..200
//! Category { cat, page } pxscr03..08   按钮 186..191（6 格缩略图）+ 192/193/194 + 底部栏
//! CgZoom { cat, page, entry_idx }      放大看图：隐藏底部栏，Esc/194/右键退出
//! ```
//!
//! 原版把「放大看图」放在 CG 子页面对象里（`ALBUM::OnMsg` 先转给 `0x4096F0`，
//! 它再用 `[+0x1c] & 0x40` 表示「正在放大」、`0x7400(3/4)` 通知父界面
//! 显示/隐藏底部栏）。本模块用一个**显式的 view 变体**表达同一件事：
//! 状态机是纯粹的 `match`，不做位运算，测试可以直接断言「现在在哪个视图」。
//!
//! # 为什么 `entry_idx` 是「分类内全局编号」
//!
//! 原版算式是 `idx = page * 6 + (button_id - 0xBA)`（`0x408A20` 的
//! `lea ecx, [edx + ecx - 0xba]`），`[+0x2c]` 存的就是这个**全局**编号，
//! 之后所有按条目取数据的路径都用它（`0x408A8A`→`0x408CF0`）。所以这里
//! 与它逐字对齐：`entry_idx == page * 6 + slot`，而不是页内 0..5。
//! 页内偏移随时可以用 `entry_idx % 6` 算出来，反过来不成立。
//!
//! # BGM 栏五个键的语义（机器码核实，覆盖 `docs/97` 里标「未确认」的部分）
//!
//! `0x40A250` 的跳表（`0x40A2D4`）对 `195..199` 的五条目的实测：
//!
//! | 按钮 | 目标函数 | 行为 |
//! |---|---|---|
//! | `195` | `0x40A4A0` | `idx--`，小于 0 回绕到 `count-1`，重播（= 上一首）|
//! | `196` | `0x40A0A0` | 播放中则 `PauseWave` 并置暂停位；否则 `PlayWave` 起播（= 播放/暂停）|
//! | `197` | `0x40A6C0` | `SetFadeOut(50ms)` 后清两个播放位（= 停止）|
//! | `198` | `0x40A5B0` | `idx++`，达 `count` 回绕到 `0`，重播（= 下一首）|
//! | `199` | `0x40A7C0` | 翻转标志 bit0 并用它当 `PlayWave` 的 flags（bit0 = 循环，`docs/38` §4.5）|
//!
//! 所以 [`AlbumState::on_button`] 把 195/198 的回绕分别按 `0x40A4A0` /
//! `0x40A5B0` 的机器码实现，而不是「都回绕到 0」。

use fmt_save::Gas1;

use super::table::{AlbumCategory, AlbumEntry, AlbumTable, SLOTS_PER_PAGE};

/// 底部 BGM 栏的第一个按钮（`pxbtn00`，`0x0040A250`）。
pub(crate) const BGM_BUTTON_FIRST: i32 = 195;

/// 底部 BGM 栏的最后一个按钮（`pxbtn04`）。
pub(crate) const BGM_BUTTON_LAST: i32 = 199;

/// 「返回标题」按钮（`0x0040B44C`，`pxbtn05`）。
pub(crate) const BUTTON_EXIT_TITLE: i32 = 200;

/// 「上一页」（`0x00409748`）。
pub(crate) const BUTTON_PAGE_PREV: i32 = 192;

/// 「下一页」（`0x00409784`）。
pub(crate) const BUTTON_PAGE_NEXT: i32 = 193;

/// 「子页面返回」（`0x00409731` → `0x004096A0`）。
pub(crate) const BUTTON_BACK: i32 = 194;

/// 当前视图。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlbumView {
    /// 选人页（`pxscr02.rat` / `SELECT`）。
    Select,
    /// 某个分类的缩略图页（`pxscr03..08.rat`）。
    Category {
        /// 分类下标 `0..=5`（= 按钮 `180 + idx`）。
        category_idx: usize,
        /// 页码（`0` 起）。
        page: usize,
    },
    /// 放大看图：底部栏隐藏，`Esc` / `194` / `200` 退出这一层。
    CgZoom {
        /// 分类下标 `0..=5`。
        category_idx: usize,
        /// 进入放大时所在的页码（退出后回到这一页）。
        page: usize,
        /// 分类内的**全局**条目编号（`page * 6 + slot`）。
        entry_idx: usize,
    },
}

impl AlbumView {
    /// 是不是「底部栏可见」的视图。
    ///
    /// 原版用 `0x7400(4)` 隐藏 / `0x7400(3)` 显示底部栏（`docs/97` §4.2），
    /// 唯一会隐藏它的就是全屏看图。做成视图的派生属性而不是另一个布尔字段，
    /// 是为了让「隐藏了但视图没变」这种不一致状态**表达不出来**。
    pub(crate) fn bottom_bar_visible(self) -> bool {
        !matches!(self, Self::CgZoom { .. })
    }

    /// 分类下标（`Select` 视图没有）。
    pub(crate) fn category_idx(self) -> Option<usize> {
        match self {
            Self::Select => None,
            Self::Category { category_idx, .. } | Self::CgZoom { category_idx, .. } => {
                Some(category_idx)
            }
        }
    }

    /// 页码（`Select` 视图没有）。
    pub(crate) fn page(self) -> Option<usize> {
        match self {
            Self::Select => None,
            Self::Category { page, .. } | Self::CgZoom { page, .. } => Some(page),
        }
    }
}

/// BGM 栏动作（`0x0040A250` 的五条分支）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AlbumBgmEvent {
    /// 上一首（按钮 `195` / `0x40A4A0`）：回绕到最后一首并重播。
    Prev {
        /// 新曲目下标
        index: usize,
        /// 新曲目的 wav 文件名
        wav: String,
    },
    /// 起播当前曲目（按钮 `196` 的「开始」分支，或上一首/下一首之后的重播）。
    Play {
        /// 曲目下标
        index: usize,
        /// wav 文件名
        wav: String,
    },
    /// 暂停当前曲目（按钮 `196` 的「暂停」分支，`PauseWave`）。
    Pause,
    /// 停止（按钮 `197`：50ms 淡出后清播放位）。
    Stop,
    /// 下一首（按钮 `198` / `0x40A5B0`）：回绕到第一首并重播。
    ///
    /// # 为什么它与 [`Self::Play`] 并存却当前没人构造
    ///
    /// `198` 的机器码（`0x40A5B0`）与 `195`（`0x40A4A0`）只差「加还是减」，
    /// 之后**都跳到同一次重播**，所以 `on_button` 对两者都返回 `Play`。
    /// 保留 `Next` 是为了让「上一首 / 下一首 / 起播」在**类型上**仍可区分
    /// （测试要能断言「按 198 走的是哪条分支」而不靠反推），
    /// 宿主侧 [`AlbumBgmEvent`] 的三个变体也走同一段播放代码。
    #[allow(
        dead_code,
        reason = "与 Play 语义相同但保留「下一首」的类型区分（见上方注释）"
    )]
    Next {
        /// 新曲目下标
        index: usize,
        /// 新曲目的 wav 文件名
        wav: String,
    },
    /// 循环开关（按钮 `199` / `0x40A7C0`：`PlayWave` 的 flags bit0）。
    Loop {
        /// 切换后的状态
        looping: bool,
    },
}

/// 一次按钮/取消事件要求宿主做的事。
///
/// # 为什么是返回值而不是直接调 `Renderer` / `Library`
///
/// 与 `title::SceneState::handle` 同一条理由：状态机必须能在**没有 GPU、
/// 没有声卡、没有容器**的环境里被单测钉住。动作以值的形式交出去，
/// 真正的加载/播放由集成步决定怎么接。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AlbumAction {
    /// 什么也不做（未知按钮 / 当前视图没有这个按钮 / 条目越界）。
    Ignored,
    /// 加载并显示这张 `.rat`（分类切换、回到选人页）。
    LoadRat {
        /// `pxscrNN.rat`（本模块只会给出 `pxscr` 系列，见 [`super::is_album_scene`]）
        name: String,
    },
    /// 进入全屏看图：显示这张贴图，**隐藏**底部栏（`0x7400(4)`）。
    ShowCg {
        /// 要显示的贴图名（`Bg.tbl` 解出的原图；查不到时退化为缩略图）
        asset_name: String,
    },
    /// 退出全屏看图、恢复底部栏（`0x7400(3)`）。
    HideCg,
    /// Movie 条目：上层切 `scene_id = 9` 并播 `movie_id`（`docs/97` §4.2）。
    ///
    /// 本模块**不碰视频解码**：`movie.tbl` 的 `gadat1NN.pak` 是加密影片，
    /// 解密/播放是另一条线。
    PlayMovie {
        /// `movie.tbl` 的 ordinal 编号（`Album.tbl` 的 `MOVIE` 值，实测 `1..=32`）
        movie_id: u32,
        /// 条目段名（`MIL015` 等），用于日志与占位提示
        label: String,
    },
    /// 底部 BGM 栏动作。
    Bgm(AlbumBgmEvent),
    /// 返回标题（`scene_id = 8`）。
    ExitToTitle,
}

/// 鉴赏界面状态机。
#[derive(Debug)]
pub(crate) struct AlbumState {
    /// 解析好的 `Album.tbl`（含分类与曲目）
    table: AlbumTable,
    /// 当前视图
    view: AlbumView,
    /// 当前 BGM 曲目下标（原版 `ALBUM_BGM` 的 `[+0x18]`）
    bgm_index: usize,
    /// 是否在播（原版标志位 `0x02`）
    bgm_playing: bool,
    /// 是否循环（原版标志位 `0x01`）
    bgm_looping: bool,
}

impl AlbumState {
    /// 新建状态机：从选人页开始。
    ///
    /// 起点是 `Select` 而不是某个分类，依据是 `ALBUM:ENTRY = 999 → "SELECT"`
    /// （`docs/85` §7.3：那个槽只读不写，所以进鉴赏永远先到 `pxscr02.rat`）。
    pub(crate) fn new(table: AlbumTable) -> Self {
        Self {
            table,
            view: AlbumView::Select,
            bgm_index: 0,
            bgm_playing: false,
            bgm_looping: false,
        }
    }

    /// 表。
    pub(crate) fn table(&self) -> &AlbumTable {
        &self.table
    }

    /// 当前视图。
    pub(crate) fn view(&self) -> AlbumView {
        self.view
    }

    /// 当前该显示哪张 `.rat`。
    ///
    /// `Select` → `pxscr02.rat`；分类页 / 放大看图 → 该分类的 `pxscr03..08.rat`。
    pub(crate) fn current_rat(&self) -> &str {
        match self.view {
            AlbumView::Select => &self.table.select_rat,
            AlbumView::Category { category_idx, .. } | AlbumView::CgZoom { category_idx, .. } => {
                self.table
                    .category(category_idx)
                    .map(|c| c.page_rat.as_str())
                    .unwrap_or(self.table.select_rat.as_str())
            }
        }
    }

    /// 当前分类（`Select` 视图或下标越界时为 `None`）。
    pub(crate) fn current_category(&self) -> Option<&AlbumCategory> {
        self.view
            .category_idx()
            .and_then(|i| self.table.category(i))
    }

    /// 当前页码（`Select` 视图为 `0`）。
    pub(crate) fn page(&self) -> usize {
        self.view.page().unwrap_or(0)
    }

    /// 当前分类的总页数（`Select` 视图 / 越界时为 `0`）。
    pub(crate) fn page_count(&self) -> usize {
        self.current_category().map(|c| c.page_count()).unwrap_or(0)
    }

    /// 当前分类的最后一页下标（没有分类时为 `0`）。
    #[cfg(test)]
    pub(crate) fn max_page(&self) -> usize {
        self.current_category().map(|c| c.max_page()).unwrap_or(0)
    }

    /// 当前页的 6 个缩略图槽位。
    ///
    /// * `Category` → 这一页的 6 个条目（尾部不足 6 个为 `None`）；
    /// * `CgZoom` → 全 `None`（缩略图被全屏图盖住，`0x7400(4)` 隐藏了底部栏与格位）；
    /// * `Select` → 全 `None`（选人页只有分类按钮，没有缩略图）。
    ///
    /// 上层用它把缩略图叠画在 `pxtbtn0..5` 的位置上（坐标见
    /// [`super::table::AlbumPoints::thumb_slots`]）。
    /// 当前页的 6 个条目槽位。
    pub(crate) fn current_page_slots(&self) -> [Option<&AlbumEntry>; SLOTS_PER_PAGE] {
        match self.view {
            AlbumView::Category { category_idx, page } => self
                .table
                .category(category_idx)
                .map(|c| c.page_slots(page))
                .unwrap_or_default(),
            AlbumView::Select | AlbumView::CgZoom { .. } => Default::default(),
        }
    }

    /// 当前页第 `slot` 格（`0..6`，对应按钮 `186..191`）是否已解锁。
    ///
    /// * 不在 `Category` 视图、`slot >= 6` 或该格为空位 → `false`；
    /// * 否则按 `Gas1` 的 CG / Movie 位图判定（原版 `sub_4083B0` / `sub_4087B0`）。
    #[allow(dead_code, reason = "待 title/state.rs 接线")]
    pub(crate) fn is_slot_unlocked(&self, slot: usize, gas1: &Gas1) -> bool {
        if slot >= SLOTS_PER_PAGE {
            return false;
        }
        let AlbumView::Category { category_idx, page } = self.view else {
            return false;
        };
        let Some(category) = self.table.category(category_idx) else {
            return false;
        };
        let entry_idx = page * SLOTS_PER_PAGE + slot;
        let Some(entry) = category.entry(entry_idx) else {
            return false;
        };
        entry.is_unlocked(gas1)
    }

    /// 当前页 6 格各自的解锁状态（对应按钮 `186..191`）。
    #[allow(dead_code, reason = "待 title/state.rs 接线")]
    pub(crate) fn current_page_unlocked(&self, gas1: &Gas1) -> [bool; SLOTS_PER_PAGE] {
        std::array::from_fn(|slot| self.is_slot_unlocked(slot, gas1))
    }

    /// 当前分类已解锁的条目总数（原版 `CG` 计数器，`Select` 视图为 `0`）。
    #[allow(dead_code, reason = "待 title/state.rs 接线")]
    pub(crate) fn unlocked_count(&self, gas1: &Gas1) -> usize {
        self.current_category()
            .map(|c| c.unlocked_count(gas1))
            .unwrap_or(0)
    }

    /// 放大看图时正在看的条目（不在放大态 / 编号越界时为 `None`）。
    pub(crate) fn zoom_entry(&self) -> Option<&AlbumEntry> {
        let AlbumView::CgZoom {
            category_idx,
            entry_idx,
            ..
        } = self.view
        else {
            return None;
        };
        self.table.category(category_idx)?.entry(entry_idx)
    }

    /// 底部栏是否可见（= 不在放大看图）。
    pub(crate) fn bottom_bar_visible(&self) -> bool {
        self.view.bottom_bar_visible()
    }

    /// 当前 BGM 曲目下标。
    pub(crate) fn bgm_index(&self) -> usize {
        self.bgm_index
    }

    /// 是否在播。
    #[cfg(test)]
    pub(crate) fn bgm_playing(&self) -> bool {
        self.bgm_playing
    }

    /// 是否循环。
    #[cfg(test)]
    pub(crate) fn bgm_looping(&self) -> bool {
        self.bgm_looping
    }

    /// 当前曲目（没有曲目时 `None`）。
    pub(crate) fn current_track(&self) -> Option<&super::table::AlbumBgmTrack> {
        self.table.track(self.bgm_index)
    }

    /// 按下标取曲目（用于 200ms 切歌淡出上一首的曲名贴图）。
    pub(crate) fn track(&self, index: usize) -> Option<&super::table::AlbumBgmTrack> {
        self.table.track(index)
    }

    /// 处理一次按钮点击（`0x48AB` 的 `wParam = button_id`）。
    ///
    /// `Ignored` 表示「这条消息在本视图里没有意义」—— 与「按钮存在但点了不干事」
    /// 是同一件事，宿主不必区分：两种情况都只需要继续画当前帧。
    pub(crate) fn on_button(&mut self, button_id: i32) -> AlbumAction {
        // 底部栏 195..199 在 Select / Category 都可用；CgZoom 时被隐藏（`0x7400(4)`），
        // 所以放大态一律忽略，否则会出现「画面上没有的键却响应了」。
        if (BGM_BUTTON_FIRST..=BGM_BUTTON_LAST).contains(&button_id) {
            if !self.bottom_bar_visible() {
                return AlbumAction::Ignored;
            }
            return self.on_bgm_button(button_id);
        }

        if button_id == BUTTON_EXIT_TITLE {
            return self.on_exit_button();
        }

        match self.view {
            AlbumView::Select => self.on_select_button(button_id),
            AlbumView::Category { .. } => self.on_category_button(button_id),
            // 放大态只有「退出这一层」是有意义的（`194` / `200` / `Esc`）。
            AlbumView::CgZoom { .. } => match button_id {
                BUTTON_BACK => self.close_zoom(),
                _ => AlbumAction::Ignored,
            },
        }
    }

    /// 取消（`Esc` / 右键）：`CgZoom → Category → Select → ExitToTitle` 逐级退出。
    pub(crate) fn on_cancel(&mut self) -> AlbumAction {
        match self.view {
            AlbumView::CgZoom { .. } => self.close_zoom(),
            AlbumView::Category { .. } => self.back_to_select(),
            AlbumView::Select => AlbumAction::ExitToTitle,
        }
    }

    // -----------------------------------------------------------------
    // 各视图的按钮分支
    // -----------------------------------------------------------------

    /// 选人页（`pxscr02.rat`）的按钮：只有 `180..185`。
    fn on_select_button(&mut self, button_id: i32) -> AlbumAction {
        let slot = (button_id - super::table::CATEGORY_BUTTON_BASE) as usize;
        if !(0..SLOTS_PER_PAGE).contains(&slot) || button_id < 0 {
            return AlbumAction::Ignored;
        }
        let Some(category) = self.table.category(slot) else {
            return AlbumAction::Ignored;
        };
        let name = category.page_rat.clone();
        self.view = AlbumView::Category {
            category_idx: slot,
            page: 0,
        };
        AlbumAction::LoadRat { name }
    }

    /// 分类页（`pxscr03..08.rat`）的按钮：`186..191` / `192..194`。
    fn on_category_button(&mut self, button_id: i32) -> AlbumAction {
        match button_id {
            // 6 格缩略图：`idx = page * 6 + (id - 0xBA)`（`0x408A20` 实测）
            id if (super::table::THUMB_BUTTON_BASE
                ..super::table::THUMB_BUTTON_BASE + SLOTS_PER_PAGE as i32)
                .contains(&id) =>
            {
                let slot = (id - super::table::THUMB_BUTTON_BASE) as usize;
                let (category_idx, page) = match self.view {
                    AlbumView::Category { category_idx, page } => (category_idx, page),
                    _ => return AlbumAction::Ignored,
                };
                let Some(category) = self.table.category(category_idx) else {
                    return AlbumAction::Ignored;
                };
                let entry_idx = page * SLOTS_PER_PAGE + slot;
                let Some(entry) = category.entry(entry_idx) else {
                    // 越界（最后一页不满 6 格的那个空位）：原版同样什么都不做。
                    return AlbumAction::Ignored;
                };
                if let Some(movie_id) = entry.movie_id {
                    // Movie 条目：`RequestSceneChange(9, 2, 0x10000 | movie_id)`
                    return AlbumAction::PlayMovie {
                        movie_id,
                        label: entry.section.clone(),
                    };
                }
                let asset_name = entry.zoom_asset().to_string();
                self.view = AlbumView::CgZoom {
                    category_idx,
                    page,
                    entry_idx,
                };
                AlbumAction::ShowCg { asset_name }
            }
            BUTTON_PAGE_PREV => {
                self.turn_page(false);
                AlbumAction::Ignored
            }
            BUTTON_PAGE_NEXT => {
                self.turn_page(true);
                AlbumAction::Ignored
            }
            BUTTON_BACK => self.back_to_select(),
            _ => AlbumAction::Ignored,
        }
    }

    /// 返回标题（`200` / `0x0040B44C`）。
    ///
    /// 原版在放大态且未锁定时**直接跳过**（`test al,0x40` / `test al,0x20`），
    /// 也就是按了没反应。本模块选择「先退出放大态、不退出鉴赏」：
    /// 任务单给了这条分支的两种许可，而「按键无反应」在重制版里更像 bug ——
    /// 差异登记在此，不在别处。
    fn on_exit_button(&mut self) -> AlbumAction {
        if matches!(self.view, AlbumView::CgZoom { .. }) {
            return self.close_zoom();
        }
        AlbumAction::ExitToTitle
    }

    /// 翻页。`forward = false` 是上一页（`0x409748`），`true` 是下一页（`0x409784`）。
    ///
    /// 两条分支的机器码都是「先算，再夹一次」：
    ///
    /// ```text
    /// 上一页：page-- ；若 page < 0 则 page = max_page        （0x409763..0x409776）
    /// 下一页：page++ ；若 page >= max_page+1 则 page = 0      （0x40979C..0x4097AC）
    /// ```
    ///
    /// 所以单页（`max_page == 0`）时两个方向都原地不动。
    fn turn_page(&mut self, forward: bool) {
        let AlbumView::Category { category_idx, page } = self.view else {
            return;
        };
        let Some(category) = self.table.category(category_idx) else {
            return;
        };
        let max = category.max_page();
        let next = if forward {
            if page >= max {
                0
            } else {
                page + 1
            }
        } else if page == 0 {
            max
        } else {
            page - 1
        };
        self.view = AlbumView::Category {
            category_idx,
            page: next,
        };
    }

    /// 退出放大看图，回到进入时的那一页（恢复底部栏）。
    fn close_zoom(&mut self) -> AlbumAction {
        let AlbumView::CgZoom {
            category_idx, page, ..
        } = self.view
        else {
            return AlbumAction::Ignored;
        };
        self.view = AlbumView::Category { category_idx, page };
        AlbumAction::HideCg
    }

    /// 回到选人页（`pxscr02.rat`，`0x4081A0(SELECT)`）。
    fn back_to_select(&mut self) -> AlbumAction {
        self.view = AlbumView::Select;
        AlbumAction::LoadRat {
            name: self.table.select_rat.clone(),
        }
    }

    /// 底部 BGM 栏 `195..199`（`0x0040A250` 的跳表）。
    fn on_bgm_button(&mut self, button_id: i32) -> AlbumAction {
        let count = self.table.track_count();
        if count == 0 {
            return AlbumAction::Ignored;
        }
        // 表格可能在两次按键之间被换掉（集成步重建），所以每次都用取模夹一次，
        // 保证 `bgm_index` 永远落在有效区间里。
        if self.bgm_index >= count {
            self.bgm_index = count - 1;
        }
        match button_id {
            // 195 / 0x40A4A0：idx--，小于 0 回绕到 count-1
            195 => {
                self.bgm_index = if self.bgm_index == 0 {
                    count - 1
                } else {
                    self.bgm_index - 1
                };
                self.bgm_playing = true;
                self.play_action(true)
            }
            // 196 / 0x40A0A0：播放/暂停切换
            196 => {
                if self.bgm_playing {
                    self.bgm_playing = false;
                    AlbumAction::Bgm(AlbumBgmEvent::Pause)
                } else {
                    self.bgm_playing = true;
                    self.play_action(false)
                }
            }
            // 197 / 0x40A6C0：停止（50ms 淡出后清播放位）
            197 => {
                self.bgm_playing = false;
                AlbumAction::Bgm(AlbumBgmEvent::Stop)
            }
            // 198 / 0x40A5B0：idx++，达 count 回绕到 0
            198 => {
                let next = self.bgm_index + 1;
                self.bgm_index = if next >= count { 0 } else { next };
                self.bgm_playing = true;
                self.play_action(false)
            }
            // 199 / 0x40A7C0：翻转循环位
            199 => {
                self.bgm_looping = !self.bgm_looping;
                AlbumAction::Bgm(AlbumBgmEvent::Loop {
                    looping: self.bgm_looping,
                })
            }
            _ => AlbumAction::Ignored,
        }
    }

    /// 生成「起播当前曲目」的动作。
    ///
    /// `prev_or_next` 决定返回 `Prev` / `Next` 还是 `Play`：三者对宿主是同一件事
    /// （停旧的、起新的），但分开之后测试能直接断言「按 195 走的是上一首那条分支」，
    /// 而不是靠 `bgm_index` 反推。
    fn play_action(&self, from_prev: bool) -> AlbumAction {
        let Some(track) = self.table.track(self.bgm_index) else {
            return AlbumAction::Ignored;
        };
        let event = if from_prev {
            AlbumBgmEvent::Prev {
                index: self.bgm_index,
                wav: track.wav.clone(),
            }
        } else {
            AlbumBgmEvent::Play {
                index: self.bgm_index,
                wav: track.wav.clone(),
            }
        };
        AlbumAction::Bgm(event)
    }
}
