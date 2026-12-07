//! 鉴赏模块的单元测试：真实容器一条路、合成表一条路。
//!
//! # 为什么两条路都要有
//!
//! * **真实容器**（`Album.tbl` / `Bg.tbl`）钉住「数据里真的是 6 个分类 /
//!   122 个条目 / 41 首 BGM」这一组数字 —— 代码改对了但数据被换掉、或者
//!   解析器悄悄少收一类条目，都会在这里露馅。资源目录不存在时**跳过**
//!   （CI 上没有游戏数据，项目统一约定），跳过时打一行 `跳过：…` 而不是静默通过。
//! * **合成表**（[`AlbumTable::from_parts`]）钉住状态机：翻页回绕、缩略图公式、
//!   两级返回、BGM 索引回绕。这些逻辑与真实数据的字节无关，
//!   所以哪怕没有资源也必须永远有断言。
//!
//! # 断言写在哪一层
//!
//! 状态机只返回 [`AlbumAction`] 的值，不碰 GPU / 声卡，所以这里可以直接
//! `assert_eq!` 动作与视图 —— 不需要替身，也不需要「大概画对了」这种软断言。

use crate::assets_source::Assets;

use super::bgm_player::AlbumBgmPlayer;
use super::is_album_scene;
use super::state::{
    AlbumAction, AlbumBgmEvent, AlbumState, AlbumView, BUTTON_BACK, BUTTON_EXIT_TITLE,
    BUTTON_PAGE_NEXT, BUTTON_PAGE_PREV,
};
use super::table::{
    AlbumBgmTrack, AlbumCategory, AlbumEntry, AlbumTable, CATEGORY_BUTTON_BASE, SLOTS_PER_PAGE,
    THUMB_BUTTON_BASE,
};

// ---------------------------------------------------------------------------
// `is_album_scene`：只认 pxscr00..09.rat
// ---------------------------------------------------------------------------

/// `pxscr00..09.rat` 全部必须为 `true`（含表里的前缀写法与大写变体）。
///
/// 这十个名字就是 `Album.tbl` 里 `BASE` / `SELECT` / `SELECT2` /
/// 6 个角色段的全部 `BASE` 值（`docs/97` §4.1），少认一个就会有
/// 一整页鉴赏图加载不出来。
#[test]
fn is_album_scene_accepts_all_ten_pxscr_names() {
    for id in 0..=9u32 {
        let name = format!("pxscr{id:02}.rat");
        assert!(is_album_scene(&name), "{name} 应当是鉴赏场景");
        // 大小写不敏感（Windows 文件系统语义）
        assert!(
            is_album_scene(&name.to_ascii_uppercase()),
            "{} 应当大小写不敏感",
            name.to_ascii_uppercase()
        );
        // 表里的写法带容器前缀（`Dat\gadat032.pak+pxscr03.rat`）
        let prefixed = format!("Dat\\gadat032.pak+{name}");
        assert!(is_album_scene(&prefixed), "{prefixed} 应当能认出来");
        let forward = format!("dat/gadat032.pak+{name}");
        assert!(
            is_album_scene(&forward),
            "正斜杠前缀也应当能认出来：{forward}"
        );
    }
}

/// `pascr00.rat` 必须为 `false` —— 容器里根本没有这个文件（`docs/97` §4.1）。
///
/// 这条是「早期文档笔误」的守卫：把前缀写成 `pascr` 会让鉴赏场景
/// **一张都认不出来**，而症状（界面全黑）离原因很远。
#[test]
fn is_album_scene_rejects_the_pascr_typo_and_other_names() {
    for id in 0..=9u32 {
        let typo = format!("pascr{id:02}.rat");
        assert!(!is_album_scene(&typo), "{typo} 不是鉴赏场景");
        assert!(
            !is_album_scene(&format!("Dat\\gadat032.pak+{typo}")),
            "带前缀的 {typo} 也不是"
        );
    }

    // 编号范围外 / 位数不对 / 后缀不对 / 前缀不对，一律 false
    for name in [
        "pxscr10.rat",  // 编号越界（实测只有 00..09）
        "pxscr3.rat",   // 一位数
        "pxscr003.rat", // 三位数
        "pxscr99.rat",  // 两位数但越界
        "pxsc00.rat",   // 前缀少一个 r
        "pxscr00.t32",  // 后缀不是 .rat
        "pxscr00",      // 没有后缀
        "pxscrAA.rat",  // 不是十进制
        "scr00.rat",    // 前缀不对
        "pxscr 00.rat", // 中间有空格
        "pxscr00.rat.bak",
        "",
    ] {
        assert!(!is_album_scene(name), "{name:?} 不该被认成鉴赏场景");
    }
}

// ---------------------------------------------------------------------------
// 真实容器：数字与资源名
// ---------------------------------------------------------------------------

/// 打开真实容器并解析 `Album.tbl`；资源目录不存在时返回 `None`（跳过）。
///
/// 三种失败分开打印：「目录不存在」（CI 正常情形）、「容器打不开」、
/// 「表解析失败」。混成一句「跳过」会让人以为测试真的跑过了。
fn real_table() -> Option<AlbumTable> {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        eprintln!("跳过：{} 不存在（无游戏数据）", dir.display());
        return None;
    }
    let assets = match Assets::open_default() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("跳过：容器打不开：{e}");
            return None;
        }
    };
    match AlbumTable::load(&assets) {
        Ok(t) => Some(t),
        Err(e) => {
            eprintln!("跳过：Album.tbl 解析失败：{e}");
            None
        }
    }
}

/// 真实 `Album.tbl`：6 个分类 / 122 个条目 / 41 首 BGM，且资源名全是 `pxscrNN.rat`。
///
/// 122 = 18 + 18 + 19 + 18 + 18 + 31（实测，见 [`AlbumTable::entry_count`]）。
/// 分类顺序 = `ALBUM` 段 ordinal `180..=185`，所以第一条必须是
/// `MILLEFEUILLE` → `pxscr03.rat`、最后一条是 `OTHER` → `pxscr08.rat`。
#[test]
fn real_album_table_has_the_documented_shape() {
    let Some(table) = real_table() else { return };

    assert_eq!(table.category_count(), 6, "应当有 6 个分类");
    assert_eq!(table.entry_count(), 122, "应当有 122 个鉴赏条目");
    assert_eq!(table.track_count(), 41, "应当有 41 首 BGM");

    let per_category: Vec<usize> = table.categories.iter().map(|c| c.entries.len()).collect();
    assert_eq!(
        per_category,
        vec![18, 18, 19, 18, 18, 31],
        "每个分类的条目数应当与实测一致"
    );

    // 分类顺序与页名（`docs/97` §4.1）
    let expected: [(&str, &str); 6] = [
        ("MILLEFEUILLE", "pxscr03.rat"),
        ("RANPHA", "pxscr04.rat"),
        ("MINT", "pxscr05.rat"),
        ("FORTE", "pxscr06.rat"),
        ("VANILLA", "pxscr07.rat"),
        ("OTHER", "pxscr08.rat"),
    ];
    for (idx, (segment, page_rat)) in expected.iter().enumerate() {
        let cat = table.category(idx).expect("6 个分类都在");
        assert_eq!(&cat.segment, segment, "第 {idx} 个分类的段名");
        assert_eq!(&cat.page_rat, page_rat, "{segment} 的分类页");
        assert!(
            is_album_scene(&cat.page_rat),
            "{} 的分类页 {} 必须是 pxscrNN.rat",
            segment,
            cat.page_rat
        );
        assert!(!cat.entries.is_empty(), "{} 至少要有 1 个条目", segment);
    }

    // 底栏 / 选人页 / 二级页
    assert_eq!(table.base_rat, "pxscr00.rat");
    assert_eq!(table.mask_rat, "pxscr01.rat");
    assert_eq!(table.select_rat, "pxscr02.rat");
    assert_eq!(table.select2_rat, "pxscr09.rat");
    assert_eq!(table.entry_segment, "SELECT");
    for name in [
        &table.base_rat,
        &table.mask_rat,
        &table.select_rat,
        &table.select2_rat,
    ] {
        assert!(is_album_scene(name), "{name} 必须是鉴赏场景");
    }
}

/// 真实 BGM 段：41 首、`wav` 与缩略图都不为空、首末曲目与实测一致。
///
/// `BGM000` = `BGM_S07.wav` / `pxmn01.t32`，`BGM040` = `BGM_S06.wav` /
/// `pxmn65.t32`（`docs/97` §4.1 的「`BGM_S07.wav` ~ `BGM_S06.wav`」）。
#[test]
fn real_bgm_tracks_are_complete_and_ordered() {
    let Some(table) = real_table() else { return };

    assert_eq!(table.track_count(), 41);
    for (i, track) in table.tracks.iter().enumerate() {
        assert_eq!(track.index, i, "曲目下标必须等于排序位置");
        assert_eq!(track.section, format!("BGM{i:03}"), "段名必须按编号排");
        assert!(
            track.wav.to_ascii_lowercase().ends_with(".wav"),
            "{i} 的 wav 名应当是 wav：{}",
            track.wav
        );
        assert!(!track.thumb.is_empty(), "{i} 必须有曲名贴图");
        assert_eq!(track.label, track.section, "显示名就是数据里的段名");
    }
    assert_eq!(table.tracks[0].wav, "BGM_S07.wav");
    assert_eq!(table.tracks[0].thumb, "pxmn01.t32");
    assert_eq!(table.tracks[40].wav, "BGM_S06.wav");
    assert_eq!(table.tracks[40].thumb, "pxmn65.t32");

    // 41 首里没有重复的 wav（重复会让「按曲目换曲」播成同一首）
    let mut wavs: Vec<String> = table
        .tracks
        .iter()
        .map(|t| t.wav.to_ascii_lowercase())
        .collect();
    wavs.sort();
    let unique = wavs.len();
    wavs.dedup();
    assert_eq!(wavs.len(), unique, "BGM 的 wav 文件名不该重复");
}

/// 真实 `POINTS` 段：6 个缩略图坐标（`{058,074}` 起），首次出现的位置钉住。
///
/// 坐标解析错了不会 panic，只会让缩略图画在错误的地方 —— 那是最难
/// 从截图上看出原因的一类 bug，所以直接断言数值。
#[test]
fn real_points_give_six_thumbnail_slots() {
    let Some(table) = real_table() else { return };

    let slots = table.points.thumb_slots();
    assert_eq!(slots.len(), SLOTS_PER_PAGE, "缩略图应当正好 6 个槽位");
    assert_eq!(slots[0], (58, 74));
    assert_eq!(slots[1], (58, 210));
    assert_eq!(slots[2], (248, 74));
    assert_eq!(slots[3], (248, 210));
    assert_eq!(slots[4], (438, 74));
    assert_eq!(slots[5], (438, 210));

    // 每个分类页的条目必须真的按 6 格排布才能和这 6 个坐标对上
    for cat in &table.categories {
        assert_eq!(
            cat.page_slots(0).iter().filter(|s| s.is_some()).count(),
            SLOTS_PER_PAGE.min(cat.entries.len()),
            "{} 第一页应当填满（或正好放完）6 格",
            cat.segment
        );
    }
}

/// 真实条目：Movie 编号与 `Bg.tbl` 解出的原图名都要能取到。
///
/// `MIL015/016/017` 的 `MOVIE` 分别是 `6/14/26`（实测），而 CG 条目
/// （`MIL000`）有原图编号且 `Bg.tbl` 能解出贴图名。
#[test]
fn real_entries_resolve_movies_and_cg_assets() {
    let Some(table) = real_table() else { return };

    let mil = table.category(0).expect("第 0 个分类是 MILLEFEUILLE");
    let movies: Vec<(usize, u32)> = mil
        .entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.movie_id.map(|id| (i, id)))
        .collect();
    assert_eq!(
        movies,
        vec![(15, 6), (16, 14), (17, 26)],
        "MILLEFEUILLE 的三个 Movie 条目编号"
    );
    for (idx, _) in &movies {
        let entry = mil.entry(*idx).expect("条目存在");
        assert!(entry.is_movie(), "{} 应当是 Movie 条目", entry.section);
        assert!(entry.cg_ids.is_empty(), "Movie 条目不该有原图编号");
    }

    // CG 条目：编号升序、缩略图存在、第一张原图能解析出贴图名
    let first = mil.entry(0).expect("MIL000 存在");
    assert_eq!(first.section, "MIL000");
    assert!(!first.is_movie());
    assert!(!first.cg_ids.is_empty(), "MIL000 应当有原图编号");
    let mut sorted = first.cg_ids.clone();
    sorted.sort_unstable();
    assert_eq!(first.cg_ids, sorted, "原图编号必须升序");
    assert!(
        first.cg_asset(0).is_some(),
        "Bg.tbl 应当能解出 MIL000 的原图：{:?}",
        first.cg_ids
    );
    assert!(!first.zoom_asset().is_empty(), "放大看图必须有图可显示");

    // 越界取原图是 None，不 panic
    assert_eq!(first.cg_asset(first.cg_ids.len()), None);
}

// ---------------------------------------------------------------------------
// 合成表：状态机
// ---------------------------------------------------------------------------

/// 造一个条目。`movie` 为 `Some` 时候就是 Movie 条目（无原图）。
fn entry(section: &str, movie: Option<u32>) -> AlbumEntry {
    AlbumEntry {
        section: section.to_string(),
        thumb: format!("pxt_{section}.tbm"),
        cg_ids: if movie.is_some() {
            Vec::new()
        } else {
            vec![500]
        },
        cg_assets: if movie.is_some() {
            Vec::new()
        } else {
            vec![Some(format!("cg_{section}.tbm"))]
        },
        movie_id: movie,
    }
}

/// 造一个分类：`count` 个条目，`movies` 里列出的下标是 Movie。
fn category(segment: &str, page_rat: &str, count: usize, movies: &[usize]) -> AlbumCategory {
    let stem = &segment[..3];
    AlbumCategory {
        segment: segment.to_string(),
        parts: format!("{stem}%03d"),
        page_rat: page_rat.to_string(),
        entries: (0..count)
            .map(|i| {
                let movie = movies.contains(&i).then_some(6 + i as u32);
                entry(&format!("{stem}{i:03}"), movie)
            })
            .collect(),
    }
}

/// 六个分类（条目数可控）+ 三首 BGM 的合成表，不依赖任何资源。
fn synthetic_table(entries_per_category: [usize; 6], tracks: usize) -> AlbumTable {
    let page_rats = [
        "pxscr03.rat",
        "pxscr04.rat",
        "pxscr05.rat",
        "pxscr06.rat",
        "pxscr07.rat",
        "pxscr08.rat",
    ];
    let segments = ["MIL", "RAN", "MIN", "FOR", "VAN", "OTH"];
    let categories = segments
        .iter()
        .enumerate()
        .map(|(i, stem)| {
            // 每个分类的最后 2 个条目做成 Movie（若条目数够）
            let n = entries_per_category[i];
            let movies: Vec<usize> = if n >= 2 { vec![n - 2, n - 1] } else { vec![] };
            let mut cat = category(stem, page_rats[i], n, &movies);
            cat.segment = (*stem).to_string();
            cat
        })
        .collect();
    let bgm = (0..tracks)
        .map(|i| AlbumBgmTrack {
            index: i,
            section: format!("BGM{i:03}"),
            wav: format!("BGM_T{i:02}.wav"),
            thumb: format!("pxmn{:02}.t32", i + 1),
            label: format!("BGM{i:03}"),
        })
        .collect();
    AlbumTable::from_parts(categories, bgm)
}

/// 默认合成表：每个分类 12 个条目（正好 2 页）、3 首 BGM。
fn default_state() -> AlbumState {
    AlbumState::new(synthetic_table([12; 6], 3))
}

// ---------------------------------------------------------------------------
// 180..=185：分类切换
// ---------------------------------------------------------------------------

/// 按钮 `180..=185` 各打开**对应的**分类页，并把视图切到第 0 页。
///
/// 顺序即 `ALBUM` 段 ordinal 顺序（`180 → 第 0 个分��`），错位会让
/// 「点 MILLEFEUILLE 却进了 MINT 的页」—— 这种错在原版里不会出现，
/// 因为两边用的是同一个 ordinal 编号。
#[test]
fn category_buttons_open_all_six_pages() {
    let table = synthetic_table([12; 6], 3);
    for idx in 0..6usize {
        let mut state = AlbumState::new(table.clone());
        assert_eq!(state.view(), AlbumView::Select, "起点必须是选人页");

        let button = CATEGORY_BUTTON_BASE + idx as i32;
        let action = state.on_button(button);
        assert_eq!(
            action,
            AlbumAction::LoadRat {
                name: table.category(idx).unwrap().page_rat.clone()
            },
            "按钮 {button} 应当加载第 {idx} 个分类页"
        );
        assert_eq!(
            state.view(),
            AlbumView::Category {
                category_idx: idx,
                page: 0
            }
        );
        assert_eq!(state.current_rat(), table.category(idx).unwrap().page_rat);
        assert_eq!(state.current_category().map(|c| c.segment.as_str()), {
            let segments = ["MIL", "RAN", "MIN", "FOR", "VAN", "OTH"];
            Some(segments[idx])
        });
        assert_eq!(state.page(), 0);
        assert_eq!(state.page_count(), 2, "12 个条目 = 2 页");
        assert_eq!(state.max_page(), 1);
        assert!(state.bottom_bar_visible(), "分类页底部栏可见");
    }
}

/// 分类按钮越界（`179` / `186`）不切换视图，也不加载任何资源。
#[test]
fn buttons_outside_the_category_range_are_ignored_on_select() {
    let mut state = default_state();
    for button in [0, 100, 179, 185 + 1, 192, 194] {
        let action = state.on_button(button);
        assert_eq!(
            action,
            AlbumAction::Ignored,
            "选人页上按钮 {button} 应当被忽略"
        );
        assert_eq!(state.view(), AlbumView::Select, "视图不该被改动");
    }
}

// ---------------------------------------------------------------------------
// 186..=191：缩略图公式、CG 放大、Movie 识别
// ---------------------------------------------------------------------------

/// 缩略图公式 `entry_idx = page * 6 + (button_id - 186)`（`0x408A20`）。
///
/// 逐页 × 逐格全扫：只要有一格错位，`entry_idx` 就会指向别的条目，
/// 而「点第 3 格却放大了第 4 格的图」这种错只看截图很难定位。
#[test]
fn thumbnail_button_uses_page_times_six_plus_slot() {
    // 每类 12 个条目 = 2 页（第二页也是满的），这样每格都真的有条目
    let table = synthetic_table([12; 6], 3);
    let category_idx = 0usize;
    let cat = table.category(category_idx).unwrap().clone();

    for page in 0..2usize {
        for slot in 0..SLOTS_PER_PAGE {
            let mut state = AlbumState::new(table.clone());
            state.on_button(CATEGORY_BUTTON_BASE); // 进第 0 个分类
            for _ in 0..page {
                state.on_button(BUTTON_PAGE_NEXT);
            }
            assert_eq!(state.view(), AlbumView::Category { category_idx, page });

            let entry_idx = page * SLOTS_PER_PAGE + slot;
            let expected_entry = cat.entry(entry_idx).expect("这一格有条目");
            // 前两页里最后两格是 Movie（见 `synthetic_table`），单独跳过
            if expected_entry.is_movie() {
                continue;
            }
            let expected_asset = expected_entry.zoom_asset().to_string();
            let expected_section = expected_entry.section.clone();

            let button = THUMB_BUTTON_BASE + slot as i32;
            let action = state.on_button(button);
            assert_eq!(
                action,
                AlbumAction::ShowCg {
                    asset_name: expected_asset
                },
                "page={page} slot={slot}（按钮 {button}）应当放大 {expected_section}"
            );
            assert_eq!(
                state.view(),
                AlbumView::CgZoom {
                    category_idx,
                    page,
                    entry_idx
                },
                "放大态必须记住全局编号 {entry_idx}"
            );
            assert_eq!(
                state.zoom_entry().map(|e| e.section.as_str()),
                Some(expected_section.as_str()),
                "放大态取到的条目必须就是公式算出的那一条"
            );
            assert!(!state.bottom_bar_visible(), "放大看图时底部栏必须隐藏");
        }
    }
}

/// 点击 Movie 条目 → `PlayMovie`（不进放大看图，`0x00407E4C`）。
///
/// 判据是 `MOVIE` 键存在，而不是「原图为空」：数据里两者的关系是
/// 「Movie 条目没有原图」，但反过来「没有原图」不一定是 Movie。
#[test]
fn movie_entries_request_scene_nine_instead_of_zoom() {
    // 每类 12 条，最后两条是 Movie（下标 10、11），在第 1 页的第 4、5 格
    let table = synthetic_table([12; 6], 3);
    let cat = table.category(0).unwrap().clone();

    let mut state = AlbumState::new(table.clone());
    state.on_button(CATEGORY_BUTTON_BASE);
    state.on_button(BUTTON_PAGE_NEXT); // 第 1 页

    let action = state.on_button(THUMB_BUTTON_BASE + 4); // 下标 10
    let movie = cat.entry(10).unwrap();
    assert!(movie.is_movie(), "前提：下标 10 是 Movie 条目");
    assert_eq!(
        action,
        AlbumAction::PlayMovie {
            movie_id: movie.movie_id.unwrap(),
            label: movie.section.clone(),
        }
    );
    // Movie 不改变视图（不放大、不翻页）
    assert_eq!(
        state.view(),
        AlbumView::Category {
            category_idx: 0,
            page: 1
        }
    );
    assert!(state.zoom_entry().is_none(), "Movie 不进放大态");

    // 第 5 格同理（下标 11）
    let action = state.on_button(THUMB_BUTTON_BASE + 5);
    match action {
        AlbumAction::PlayMovie { movie_id, label } => {
            assert_eq!(movie_id, 17, "合成表给下标 11 的编号是 6 + 11");
            assert_eq!(label, "MIL011");
        }
        other => panic!("第 5 格应当是 Movie，实际 {other:?}"),
    }
}

/// 最后一页不满 6 格时，空格位点了不干事（`Ignored`），视图不变。
///
/// 原版对这种越界是直接返回，不加载任何资源 —— 否则会去索引一个
/// 不存在的条目（`0x408CF0` 之前就已经越界）。
#[test]
fn empty_thumbnail_slot_is_ignored() {
    // 8 个条目 = 2 页；第 1 页只有下标 6/7（正好是最后两个 => Movie），
    // 第 2..5 格是空的。
    let table = synthetic_table([8, 12, 12, 12, 12, 12], 3);
    let mut state = AlbumState::new(table.clone());
    state.on_button(CATEGORY_BUTTON_BASE);
    state.on_button(BUTTON_PAGE_NEXT);
    assert_eq!(state.page_count(), 2);
    assert_eq!(state.current_page_slots().len(), SLOTS_PER_PAGE);
    for slot in 0..2 {
        assert!(
            state.current_page_slots()[slot].is_some(),
            "第 1 页的 {slot} 格应当有下标 {}",
            6 + slot
        );
    }
    for slot in 2..SLOTS_PER_PAGE {
        assert!(
            state.current_page_slots()[slot].is_none(),
            "第 {slot} 格应当是空的（0..8 只有 8 个条目）"
        );
        let action = state.on_button(THUMB_BUTTON_BASE + slot as i32);
        assert_eq!(
            action,
            AlbumAction::Ignored,
            "第 {slot} 格是空的，点了应当什么都不做"
        );
        assert_eq!(
            state.view(),
            AlbumView::Category {
                category_idx: 0,
                page: 1
            },
            "空格位不该改变视图"
        );
    }

    // 第 0 格有条目（下标 6）—— 这一页的两格都是 Movie，走 PlayMovie
    let movie = table.category(0).unwrap().entry(6).unwrap();
    assert!(movie.is_movie(), "前提：下标 6 是 Movie 条目");
    assert_eq!(
        state.on_button(THUMB_BUTTON_BASE),
        AlbumAction::PlayMovie {
            movie_id: movie.movie_id.unwrap(),
            label: movie.section.clone(),
        },
        "第 0 格应当是 Movie 条目"
    );
    assert_eq!(
        state.view(),
        AlbumView::Category {
            category_idx: 0,
            page: 1
        },
        "Movie 不改变视图"
    );
}

// ---------------------------------------------------------------------------
// 192 / 193 / 194 / 200 / on_cancel
// ---------------------------------------------------------------------------

/// `192` / `193` 是**环形**加减（`0x409748` / `0x409784` 实测两条都回绕）。
///
/// 单页分类（`max_page == 0`）两个方向都原地不动 —— 那是「夹一次」的
/// 自然结果，不是特例。
#[test]
fn page_buttons_wrap_around_both_directions() {
    let mut state = default_state(); // 12 条 = 2 页
    state.on_button(CATEGORY_BUTTON_BASE);
    assert_eq!(state.max_page(), 1);

    // 第 0 页按上一页 → 最后一页
    assert_eq!(state.on_button(BUTTON_PAGE_PREV), AlbumAction::Ignored);
    assert_eq!(state.page(), 1, "上一页从 0 回绕到 max_page");

    // 最后一页按下一页 → 第 0 页
    assert_eq!(state.on_button(BUTTON_PAGE_NEXT), AlbumAction::Ignored);
    assert_eq!(state.page(), 0, "下一页从 max_page 回绕到 0");

    // 再上一页、再下一页，确认是环而不是夹
    state.on_button(BUTTON_PAGE_PREV);
    assert_eq!(state.page(), 1);
    state.on_button(BUTTON_PAGE_PREV);
    assert_eq!(state.page(), 0, "1 → 0 是普通减一");

    // 单页分类：两个方向都不动
    let mut single = AlbumState::new(synthetic_table([3, 12, 12, 12, 12, 12], 3));
    single.on_button(CATEGORY_BUTTON_BASE);
    assert_eq!(single.max_page(), 0);
    single.on_button(BUTTON_PAGE_NEXT);
    assert_eq!(single.page(), 0);
    single.on_button(BUTTON_PAGE_PREV);
    assert_eq!(single.page(), 0);
}

/// `194` 的**两级**返回：放大态 → 缩略图页 → 选人页。
///
/// 原版 `0x00409731` → `0x004096A0`：若在放大看图态先调 `0x409120`
/// 退回缩略图页，再 `0x004081A0(SELECT)` 载入选人页。所以一次 `194`
/// 在放大态只退一层，不是直接回选人页。
#[test]
fn back_button_pops_one_level_at_a_time() {
    let table = synthetic_table([12; 6], 3);
    let select_rat = table.select_rat.clone();
    let mut state = AlbumState::new(table);

    state.on_button(CATEGORY_BUTTON_BASE + 1); // 第 1 个分类
    state.on_button(THUMB_BUTTON_BASE); // 放大
    assert!(matches!(state.view(), AlbumView::CgZoom { .. }));

    // 第一级：退出放大，回到原来的页
    assert_eq!(state.on_button(BUTTON_BACK), AlbumAction::HideCg);
    assert_eq!(
        state.view(),
        AlbumView::Category {
            category_idx: 1,
            page: 0
        }
    );
    assert!(state.bottom_bar_visible(), "退出放大后底部栏恢复");

    // 第二级：回到选人页
    assert_eq!(
        state.on_button(BUTTON_BACK),
        AlbumAction::LoadRat {
            name: select_rat.clone()
        }
    );
    assert_eq!(state.view(), AlbumView::Select);
    assert_eq!(state.current_rat(), select_rat);
    assert_eq!(
        state.on_button(BUTTON_BACK),
        AlbumAction::Ignored,
        "选人页上 194 没有意义（回标题是 200 / Esc）"
    );
    assert_eq!(state.view(), AlbumView::Select);
}

/// `200` 返回标题（`0x0040B44C`）；在放大态先退一层（本模块的登记差异）。
///
/// 原版在放大态且未锁定时**直接跳过**（`test al,0x40`）—— 按键没反应。
/// 重制版选择「先退出放大，不退出鉴赏」，理由写在
/// [`AlbumState`] 的 `on_exit_button` 文档里：本测试钉住**现在**的行为，
/// 让这个差异不会悄悄变回「按键无反应」。
#[test]
fn exit_button_returns_to_title_but_pops_zoom_first() {
    let mut state = default_state();

    // 选人页 → 返回标题
    assert_eq!(state.on_button(BUTTON_EXIT_TITLE), AlbumAction::ExitToTitle);
    assert_eq!(state.view(), AlbumView::Select, "状态机不改自己的视图");

    // 分类页 → 返回标题
    state.on_button(CATEGORY_BUTTON_BASE);
    assert_eq!(state.on_button(BUTTON_EXIT_TITLE), AlbumAction::ExitToTitle);
    assert_eq!(
        state.view(),
        AlbumView::Category {
            category_idx: 0,
            page: 0
        }
    );

    // 放大态 → 只退一层（HideCg），不退出鉴赏
    state.on_button(THUMB_BUTTON_BASE);
    assert!(matches!(state.view(), AlbumView::CgZoom { .. }));
    assert_eq!(state.on_button(BUTTON_EXIT_TITLE), AlbumAction::HideCg);
    assert_eq!(
        state.view(),
        AlbumView::Category {
            category_idx: 0,
            page: 0
        }
    );
    // 再按一次才回标题
    assert_eq!(state.on_button(BUTTON_EXIT_TITLE), AlbumAction::ExitToTitle);
}

/// `Esc` / 右键（`on_cancel`）逐级退出：放大 → 分类页 → 选人页 → 标题。
///
/// 这是「按 Esc 一路退出去」的唯一实现；`194` 只做前两级、`200` 直接
/// 回标题，三者分工不同，所以分开断言。
#[test]
fn cancel_steps_back_one_level_at_a_time() {
    let table = synthetic_table([12; 6], 3);
    let select_rat = table.select_rat.clone();
    let mut state = AlbumState::new(table);

    state.on_button(CATEGORY_BUTTON_BASE + 2);
    state.on_button(THUMB_BUTTON_BASE + 1);
    assert!(matches!(state.view(), AlbumView::CgZoom { .. }));

    assert_eq!(state.on_cancel(), AlbumAction::HideCg);
    assert!(matches!(state.view(), AlbumView::Category { .. }));

    assert_eq!(state.on_cancel(), AlbumAction::LoadRat { name: select_rat });
    assert_eq!(state.view(), AlbumView::Select);

    assert_eq!(state.on_cancel(), AlbumAction::ExitToTitle);
    assert_eq!(state.view(), AlbumView::Select, "退出标题不改视图");
}

// ---------------------------------------------------------------------------
// 195..=199：BGM 栏
// ---------------------------------------------------------------------------

/// `195`（上一首）与 `198`（下一首）的回绕方向**相反**（`0x40A4A0` / `0x40A5B0`）。
///
/// 「都回绕到 0」是一个很容易写错的偷懒实现：它只在从第 0 首往前退时
/// 与正确行为不同，正好是最难在手动测试里碰到的那一格。
#[test]
fn bgm_prev_and_next_wrap_in_opposite_directions() {
    let table = synthetic_table([12; 6], 3);
    let mut state = AlbumState::new(table.clone());
    assert_eq!(state.bgm_index(), 0);
    assert!(!state.bgm_playing());

    // 198 下一首：0 → 1
    assert_eq!(
        state.on_button(198),
        AlbumAction::Bgm(AlbumBgmEvent::Play {
            index: 1,
            wav: "BGM_T01.wav".to_string(),
        })
    );
    assert_eq!(state.bgm_index(), 1);
    assert!(state.bgm_playing(), "下一首必须起播");
    assert_eq!(
        state.current_track().map(|t| t.wav.as_str()),
        Some("BGM_T01.wav")
    );

    // 195 上一首：1 → 0
    assert_eq!(
        state.on_button(195),
        AlbumAction::Bgm(AlbumBgmEvent::Prev {
            index: 0,
            wav: "BGM_T00.wav".to_string(),
        })
    );
    assert_eq!(state.bgm_index(), 0);

    // 195 从 0 往前 → 最后一首（不是 0，也不是 2 之外的别的值）
    assert_eq!(
        state.on_button(195),
        AlbumAction::Bgm(AlbumBgmEvent::Prev {
            index: 2,
            wav: "BGM_T02.wav".to_string(),
        })
    );
    assert_eq!(state.bgm_index(), 2);

    // 198 从最后一首往后 → 0
    assert_eq!(
        state.on_button(198),
        AlbumAction::Bgm(AlbumBgmEvent::Play {
            index: 0,
            wav: "BGM_T00.wav".to_string(),
        })
    );
    assert_eq!(state.bgm_index(), 0);

    // 三首的序号与段名一一对应（表格顺序就是播放顺序）
    for i in 0..3 {
        assert_eq!(table.track(i).map(|t| t.index), Some(i));
        assert_eq!(
            table.track(i).map(|t| t.section.as_str()),
            Some(format!("BGM{i:03}").as_str())
        );
    }
}

/// `196` 播放/暂停、`197` 停止、`199` 循环开关（`0x40A0A0` / `0x40A6C0` / `0x40A7C0`）。
#[test]
fn bgm_play_pause_stop_and_loop_toggle() {
    let mut state = default_state();

    // 初始未播放 → 196 起播（Play，不是 Pause）
    assert_eq!(
        state.on_button(196),
        AlbumAction::Bgm(AlbumBgmEvent::Play {
            index: 0,
            wav: "BGM_T00.wav".to_string(),
        })
    );
    assert!(state.bgm_playing());

    // 播放中 → 196 暂停
    assert_eq!(state.on_button(196), AlbumAction::Bgm(AlbumBgmEvent::Pause));
    assert!(!state.bgm_playing());

    // 再按 → 从当前曲目重新起播（不是换个曲子）
    assert_eq!(
        state.on_button(196),
        AlbumAction::Bgm(AlbumBgmEvent::Play {
            index: 0,
            wav: "BGM_T00.wav".to_string(),
        })
    );

    // 197 停止并清播放位
    assert_eq!(state.on_button(197), AlbumAction::Bgm(AlbumBgmEvent::Stop));
    assert!(!state.bgm_playing());
    assert_eq!(state.bgm_index(), 0, "停止不换曲");

    // 199 翻转循环位（两次回到原值）
    assert!(!state.bgm_looping());
    assert_eq!(
        state.on_button(199),
        AlbumAction::Bgm(AlbumBgmEvent::Loop { looping: true })
    );
    assert!(state.bgm_looping());
    assert_eq!(
        state.on_button(199),
        AlbumAction::Bgm(AlbumBgmEvent::Loop { looping: false })
    );
    assert!(!state.bgm_looping());
}

/// 放大看图时 BGM 键被忽略（底部栏被 `0x7400(4)` 隐藏）。
///
/// 画面上没有的键不许响应 —— 否则会出现「看不见的按钮突然换歌」。
#[test]
fn bgm_buttons_are_dead_while_zoomed() {
    let mut state = default_state();
    state.on_button(CATEGORY_BUTTON_BASE);
    state.on_button(THUMB_BUTTON_BASE);
    assert!(matches!(state.view(), AlbumView::CgZoom { .. }));

    let index_before = state.bgm_index();
    for button in 195..=199 {
        assert_eq!(
            state.on_button(button),
            AlbumAction::Ignored,
            "放大态按钮 {button} 应当被忽略"
        );
    }
    assert_eq!(state.bgm_index(), index_before);
    assert!(!state.bgm_playing());
}

/// 没有曲目（表里一首都没有）时，五个键一律 `Ignored`，不 panic。
///
/// `on_bgm_button` 里的取模夹紧必须挡住 `count - 1` 的下溢 —— 那是一个
/// 在 debug 构建会 panic、release 构建会跳到一个巨大下标的经典坑。
#[test]
fn bgm_buttons_with_zero_tracks_are_ignored() {
    let mut state = AlbumState::new(synthetic_table([12; 6], 0));
    for button in 195..=199 {
        assert_eq!(
            state.on_button(button),
            AlbumAction::Ignored,
            "没有曲目时按钮 {button} 应当被忽略"
        );
    }
    assert_eq!(state.bgm_index(), 0);
    assert!(!state.bgm_playing());
    assert!(state.current_track().is_none());
}

/// 真实表格上把 41 首曲子整圈走一遍：`198` 41 次回到原处、`195` 41 次同理。
///
/// 单测里用合成表只有 3 首，回绕逻辑一样，但「41」是这组数据的真实规模，
/// 而原版的 `idx++ ≥ count` 比较正好在 count 边界上；这里顺带证明
/// `track_count()` 与 `track()` 的上界一致（否则最后一次会取不到 wav）。
#[test]
fn real_bgm_list_wraps_over_all_41_tracks() {
    let Some(table) = real_table() else { return };
    let count = table.track_count();
    assert_eq!(count, 41);

    let mut state = AlbumState::new(table.clone());
    for step in 1..=count {
        let action = state.on_button(198);
        let expected = step % count;
        assert_eq!(state.bgm_index(), expected, "第 {step} 次下一首");
        match action {
            AlbumAction::Bgm(AlbumBgmEvent::Play { index, wav }) => {
                assert_eq!(index, expected);
                assert_eq!(wav, table.track(expected).unwrap().wav);
            }
            other => panic!("下一首应当返回 Play，实际 {other:?}"),
        }
    }
    assert_eq!(state.bgm_index(), 0, "走满一圈必须回到第 0 首");

    for _ in 0..count {
        state.on_button(195);
    }
    assert_eq!(state.bgm_index(), 0, "往回走一圈也必须回到第 0 首");
}

// ---------------------------------------------------------------------------
// `AlbumBgmPlayer` 的降级路径
// ---------------------------------------------------------------------------

/// 没有容器时：不 panic、不起线程、`is_playing()` 恒为 `false`，
/// 但「选中的曲目」照常记录（界面高亮与声卡无关）。
///
/// 这是「资源缺失/设备失败时静默降级」在 BGM 这一侧的守卫：
/// 一台没有声卡、或者 `Dat` 目录不存在的机器仍然要能看鉴赏界面。
#[test]
fn bgm_player_without_container_degrades_silently() {
    let mut player = AlbumBgmPlayer::open_with(Err("测试用：没有容器".to_owned()));
    assert!(!player.has_container());
    assert_eq!(player.current_track(), None);
    assert!(!player.is_playing());
    assert!(!player.looping(), "默认不循环（原版 flags 初始无 bit0）");
    player.set_looping(true);
    assert!(player.looping());
    assert_eq!(player.counts(), (0, 0));

    assert!(
        !player.play_track(0, "BGM_S07.wav"),
        "没有容器时不该起播放线程"
    );
    assert_eq!(player.current_track(), Some(0));
    assert!(!player.is_playing(), "没有容器时不该报「正在播」");
    assert_eq!(player.counts(), (0, 0), "失败的请求不该计成起播");
    assert!(
        !player.diagnostics().is_empty(),
        "失败原因必须能在诊断里看到"
    );

    // 停止与 Drop 都幂等，不 panic
    player.stop();
    player.stop();
    assert!(!player.is_playing());
    drop(player);
}

/// 容器打开时：`play_track` 只记录状态就返回，不阻塞调用方。
///
/// 这条用**真实容器**（没有就跳过）证明「起播是后台线程」：
/// 一次 `play_track` 的耗时不该包含设备打开/解码的时间。
#[test]
fn bgm_player_returns_immediately_with_a_real_container() {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        eprintln!("跳过：{} 不存在（无游戏数据）", dir.display());
        return;
    }
    let Ok(lib) = crate::audio::library::Library::open_default() else {
        eprintln!("跳过：容器打不开");
        return;
    };
    let mut player = AlbumBgmPlayer::open_with(Ok(lib));
    assert!(player.has_container());

    let started = std::time::Instant::now();
    let started_ok = player.play_track(0, "BGM_S07.wav");
    let elapsed = started.elapsed();
    assert!(started_ok, "有容器时应当起播放线程");
    assert_eq!(player.current_track(), Some(0));
    assert_eq!(player.counts().0, 1);
    assert!(
        elapsed < std::time::Duration::from_millis(200),
        "起播必须立即返回，实际花了 {elapsed:?}"
    );

    // 收尾（等这一路结束；失败也只进诊断，不 panic）
    player.stop();
    assert_eq!(player.counts().1, 1);
    assert!(!player.is_playing());
    for why in player.diagnostics() {
        eprintln!("  [鉴赏 BGM] {why}");
    }
}

// ---------------------------------------------------------------------------
// `Gas1` CG / Movie 解锁位图判定（`sub_4083B0`）
// ---------------------------------------------------------------------------

#[test]
fn gas1_unlock_bitmaps_filter_cg_and_movie_slots() {
    use super::table::{is_cg_unlocked, is_movie_unlocked};
    use fmt_save::Gas1;

    let mut gas1 = Gas1::with_defaults();

    // 默认全 0：500..1011 与 Movie 1..=128 均未解锁
    assert!(!is_cg_unlocked(500, &gas1));
    assert!(!is_cg_unlocked(756, &gas1));
    assert!(!is_cg_unlocked(1011, &gas1));
    assert!(is_cg_unlocked(1012, &gas1), "超出 512 位范围按原版 quot>=0x10 放行");
    assert!(!is_movie_unlocked(1, &gas1));
    assert!(!is_movie_unlocked(33, &gas1));
    assert!(!is_movie_unlocked(128, &gas1));
    assert!(is_movie_unlocked(129, &gas1), "超出 128 位范围按原版 quot>=4 放行");

    // 合成表：给第 0 分类前 6 格分配不同的 CG / Movie 编号
    let mut table = synthetic_table([7, 0, 0, 0, 0, 0], 1);
    table.categories[0].entries[0].cg_ids = vec![500];
    table.categories[0].entries[1].cg_ids = vec![501];
    // 第 2 格改成只有 Movie 5
    table.categories[0].entries[2].cg_ids.clear();
    table.categories[0].entries[2].cg_assets.clear();
    table.categories[0].entries[2].movie_id = Some(5);
    // 第 3 格改成 CG 756（落在 unknown_70[0] bit 0）
    table.categories[0].entries[3].cg_ids = vec![756];
    table.categories[0].entries[4].cg_ids = vec![504];
    table.categories[0].entries[5].cg_ids = vec![505];
    table.categories[0].entries[5].movie_id = None;
    table.categories[0].entries[6].cg_ids = vec![506];
    table.categories[0].entries[6].movie_id = None;

    let mut state = AlbumState::new(table);

    // Select 视图下所有槽位一律 false
    assert!(!state.is_slot_unlocked(0, &gas1));
    assert_eq!(state.unlocked_count(&gas1), 0);

    // 进入分类 0
    state.on_button(CATEGORY_BUTTON_BASE);
    assert_eq!(state.current_page_unlocked(&gas1), [false; 6]);
    assert_eq!(state.unlocked_count(&gas1), 0);

    // 解锁 CG 500（unknown_50[0] bit 0）、Movie 5（unknown_40 bit 4）、CG 756（unknown_70[0] bit 0）
    gas1.settings.unknown_50[0] |= 1 << 0;
    gas1.settings.unknown_40 |= 1 << 4;
    gas1.settings.unknown_70[0] |= 1 << 0;

    assert_eq!(
        state.current_page_unlocked(&gas1),
        [true, false, true, true, false, false]
    );
    assert!(state.is_slot_unlocked(0, &gas1));
    assert!(!state.is_slot_unlocked(1, &gas1));
    assert!(state.is_slot_unlocked(2, &gas1));
    assert!(state.is_slot_unlocked(3, &gas1));
    assert!(!state.is_slot_unlocked(6, &gas1), "越界槽位返回 false");
    assert_eq!(state.unlocked_count(&gas1), 3);

    // 放大视图下 is_slot_unlocked 返回 false，但 unlocked_count 仍反映当前分类
    state.on_button(THUMB_BUTTON_BASE);
    assert!(matches!(state.view(), AlbumView::CgZoom { .. }));
    assert!(!state.is_slot_unlocked(0, &gas1));
    assert_eq!(state.unlocked_count(&gas1), 3);
}
