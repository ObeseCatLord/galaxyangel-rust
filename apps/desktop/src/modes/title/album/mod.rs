//! `ALBUM` 鉴赏子模块（`Album.tbl` + `pxscr00..09.rat`，`docs/97` §4）。
//!
//! # 这一层负责什么
//!
//! ```text
//! table.rs      Album.tbl  → 6 个分类 / 122 个条目 / 41 首 BGM（只读流式经 Assets）
//! state.rs      按钮 180..200 → 视图状态机（Select / Category / CgZoom）
//! bgm_player.rs 底部 BGM 栏 → 非阻塞流式播放（Library + play_with_stop）
//! tests.rs      真实容器 + 合成表两条路的断言
//! ```
//!
//! # 三条从机器码/数据里核实过的事实（决定了本模块的形状）
//!
//! 1. **`pascr00.rat` 不存在**（`docs/97` §4.1）。`gadat032.pak` 里鉴赏界面的
//!    文件是 `pxscr00.rat..pxscr09.rat`，`Album.tbl` 的 `BASE` / `SELECT` /
//!    `SELECT2` / 6 个角色段全部指向它们。本模块**只认 `pxscrNN.rat`**
//!    （见 [`is_album_scene`]），拼错的名字会被识别为「不是鉴赏场景」，
//!    而不是静默去加载一个不存在的文件。
//! 2. **`SELECT` 是数据，不是代码里的常量**（`docs/85` §7.1）：`ALBUM:ENTRY`
//!    是**编号**（实测 `999`），`ALBUM` 段里 `id=999` 那条记录的值才是段名
//!    `"SELECT"`，段里 `BASE` 才是 `pxscr02.rat`。所以 [`table::AlbumTable`]
//!    必须走 `Iidx::get_by_id`（ordinal 条目），不能用 `get("ALBUM", "SELECT")`。
//! 3. **缩略图 6 格 = `page * 6 + (button_id - 186)`**（`docs/97` §4.2，
//!    `0x408A20` 的 `lea ecx, [edx + ecx - 0xba]`）。翻页是 `[+8]` 页码、
//!    `[+0xc]` 总页数的环形加减（`0x409748` / `0x409784` 实测两条都是回绕）。
//!
//! # 与原版的差异（诚实登记）
//!
//! * 原版 195..199 五个 BGM 键里只有一个（`0x40A4A0` = 上一首）在 `docs/97`
//!   里有明确语义。其余四个的**一对一**归属本模块按机器码行为推断
//!   （见 [`state::AlbumState::on_button`] 的注释），与文档标注的「未确认」
//!   保持一致：命令本身是直接调用（`0x40A250` 的跳表），归属是推断。
//! * 全屏 CG（`CgZoom`）本模块只负责**状态与资源名**，真正的贴图合成要
//!   `rt-rat-scene` / `rt-gfx`，那是集成步的事（`docs/97` §4.1 的 `[3]`/`[17]`）。

// 待 Layer 2 集成接线：本模块按任务单**独立交付**，接线由主线集成步完成。
// 在那之前 `AlbumState` / `AlbumBgmPlayer` 的公开方法没有应用内调用者，
// 逐条挂 allow 会把「模块没接线」这件事碎成二十处注释，所以统一在模块根放行。
#![allow(dead_code, reason = "待 Layer 2 集成接线（见上方模块文档）")]

pub(crate) mod bgm_player;
pub(crate) mod state;
pub(crate) mod table;

#[cfg(test)]
mod tests;

// 这几个 `pub(crate) use` 是给**集成步**准备的统一入口（`album::AlbumState`…）。
// 接线之前没有应用内使用者，于是 rustc 报 `unused_imports` —— 那是
// 「模块还没接线」这件事的另一种写法，不是真的多余，所以在这里统一放行。
#[allow(unused_imports, reason = "待 Layer 2 集成接线（见上方模块文档）")]
pub(crate) use bgm_player::AlbumBgmPlayer;
#[allow(unused_imports, reason = "待 Layer 2 集成接线（见上方模块文档）")]
pub(crate) use state::{AlbumAction, AlbumBgmEvent, AlbumState, AlbumView};
#[allow(unused_imports, reason = "待 Layer 2 集成接线（见上方模块文档）")]
pub(crate) use table::{AlbumCategory, AlbumEntry, AlbumTable, AlbumTableError};

/// 鉴赏界面的 `.rat` 前缀（`pxscr00.rat..pxscr09.rat`）。
///
/// **不是** `pascr` —— `gadat032.pak` 里没有 `pascr00.rat`（`docs/97` §4.1 实测），
/// 那个名字是早期文档的笔误。把这里写成 `pascr` 会让鉴赏场景一张都认不出来。
const ALBUM_SCENE_STEM: &str = "pxscr";

/// 鉴赏界面的 `.rat` 编号范围（含两端）：`00..=09`。
const ALBUM_SCENE_IDS: std::ops::RangeInclusive<u32> = 0..=9;

/// `name` 是不是鉴赏界面的一张 `.rat`（`pxscr00..09.rat`）。
///
/// # 为什么要有这个函数
///
/// 鉴赏是**十张 `.rat` 组成的一个界面**（底栏 `pxscr00` / 遮罩 `pxscr01` /
/// 选人页 `pxscr02` / 角色页 `pxscr03..08` / 二级页 `pxscr09`），
/// 上层要判断「当前场景属于鉴赏」才能决定把输入交给 [`AlbumState`]、
/// 把消息交给 `ALBUM::OnMsg` 那条三层分发链（`docs/97` §4.2）。
/// 「按名字前缀判断」如果散落在多处，改一处就会漏一处 —— 所以只有这一份实现。
///
/// # 语义（逐条可测）
///
/// * 大小写不敏感（Windows 文件系统语义，容器 hash 也小写化）；
/// * 允许带目录前缀（`dat\gadat032.pak+pxscr03.rat` 这类表里写法）；
/// * **必须**是 `pxscr` + **两位十进制** + `.rat`，两位之外的编号不算
///   （`pxscr3.rat` / `pxscr100.rat` 都不是本界面的资源）；
/// * `pascr00.rat` 一律 `false`（容器里根本没有这个文件）。
pub(crate) fn is_album_scene(name: &str) -> bool {
    // 只看最后一段：表里的值可能带 `dat\gadat032.pak+` 前缀。
    let base = name
        .rsplit(['\\', '/', '+'])
        .next()
        .unwrap_or(name)
        .to_ascii_lowercase();
    let Some(rest) = base.strip_prefix(ALBUM_SCENE_STEM) else {
        return false;
    };
    let Some(digits) = rest.strip_suffix(".rat") else {
        return false;
    };
    // 恰好两位十进制：`0` / `000` / `x` 都不算。
    if digits.len() != 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match digits.parse::<u32>() {
        Ok(n) => ALBUM_SCENE_IDS.contains(&n),
        Err(_) => false,
    }
}
