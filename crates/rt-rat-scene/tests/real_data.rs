//! 真实数据回归：直接从 `D:\ga\Dat` 取 RAT 与贴图载荷（**只读**，不落任何解包文件）。
//!
//! 目录不存在时整组测试跳过（无数据机器上 `cargo test --offline` 仍然全绿），
//! 风格与 `fmt-rat` / `fmt-image` 的 `tests/real_data.rs` 一致。
//!
//! 这里的锚点是 `crates/fmt-rat/tests/real_data.rs` 的
//! `ptscr00_menu_is_fully_visible_at_tick_59`：那一组 alpha 时序是**已验收过的期望值**，
//! 本层必须一条不差地复现它 —— 若本层自己算一遍采样却得出别的数，
//! 说明「合成层」和「格式层」对同一条数据有两种理解，那是必须先修掉的分歧。

use std::path::PathBuf;

use fmt_hub::{data_dir, HubArchive};
use rt_rat_scene::{collect_textures, plan_frame, plan_quads, Rect, TextureTable};

/// `.rat` 只出现在这两个容器里（`docs/28` §2）；本测试只读 32 位版。
const RAT_PAK: u32 = 32;

/// 真实资源目录；不存在就跳过。
fn dat_dir() -> Option<PathBuf> {
    let dir = data_dir();
    if dir.join("gadat032.pak").is_file() {
        Some(dir)
    } else {
        None
    }
}

/// 按文件名从容器里取一条载荷（容器 hash 是小写文件名的 `filehash`）。
fn load(arch: &HubArchive, name: &str) -> Option<Vec<u8>> {
    let h = nametable::filehash(&name.to_ascii_lowercase());
    let e = arch.find_by_hash(h)?;
    arch.read_all(e).ok()
}

/// 取一张 RAT 并解析。
fn rat(arch: &HubArchive, name: &str) -> Option<fmt_rat::Rat> {
    fmt_rat::Rat::parse(&load(arch, name)?).ok()
}

/// 按 `collect_textures` 的名字逐个查真实贴图宽高，填出 `TextureTable`。
///
/// 查不到名字的（`.prm` / `.tan` 特效参数）**故意不插入**：
/// 它们本来就不是贴图，硬塞一个 (0,0) 会掩盖「调用方该跳过它」这件事。
fn build_table(arch: &HubArchive, rat: &fmt_rat::Rat) -> TextureTable {
    let mut table = TextureTable::new();
    for name in collect_textures(rat) {
        let Some(payload) = load(arch, &name) else {
            continue;
        };
        let Ok(hdr) = fmt_image::Header::parse(&payload) else {
            continue; // .prm / .tan 不是贴图
        };
        table.insert(&name, hdr.width, hdr.height);
    }
    table
}

// ---------------------------------------------------------------- 1. 标题菜单：alpha 时序

/// **本任务最重要的一条**：合成层必须复现 `fmt-rat` 已验收的按钮淡入时序。
///
/// 期望值逐字取自 `crates/fmt-rat/tests/real_data.rs`
/// `ptscr00_menu_is_fully_visible_at_tick_59`：
///
/// ```text
/// t=0  → [0, 0, 0, 0, 0]
/// t=25 → [0, 0, 0, 0, 0]
/// t=40 → [0, 0, 0, 0, 0]
/// t=50 → [232, 185, 139, 93, 46]
/// t=51 → [255, 209, 162, 116, 70]
/// t=56 → [255, 255, 255, 232, 185]
/// t=58 → [255, 255, 255, 255, 232]
/// t=59 → [255, 255, 255, 255, 255]
/// t=65 → [162, 255, 255, 255, 255]
/// ```
#[test]
fn ptscr00_button_alpha_timeline_matches_fmt_rat() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").expect("ptscr00.rat 必须在 gadat032 里");
    let table = build_table(&arch, &rat);

    // 按钮在对象表里的下标（buttonID != -1），顺序必须与 fmt-rat 一致
    let buttons: Vec<usize> = rat
        .objects()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.button_id != -1)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(buttons, [3, 4, 5, 6, 7], "5 个按钮是 obj3..obj7");

    // 从**合成层的输出**里读 alpha：不直接调 rat.sample，
    // 这样才能证明「合成层确实把 key.diffuse 的正确字节搬到了 SceneQuad.alpha」
    let alpha_at = |t: u32| -> Vec<u8> {
        let plan = plan_frame(&rat, t, &table);
        buttons
            .iter()
            .map(|&obj| {
                let q = plan
                    .quads
                    .iter()
                    .find(|q| q.source_object == obj)
                    .unwrap_or_else(|| panic!("t={t} 时 obj{obj} 没有 quad"));
                q.alpha
            })
            .collect()
    };

    assert_eq!(alpha_at(0), vec![0, 0, 0, 0, 0], "t=0 五个按钮全不可见");
    assert_eq!(alpha_at(25), vec![0, 0, 0, 0, 0], "t=25 仍全不可见");
    assert_eq!(alpha_at(40), vec![0, 0, 0, 0, 0], "t=40 是 btn1 的淡入起点");
    assert_eq!(
        alpha_at(50),
        vec![232, 185, 139, 93, 46],
        "t=50 五个都在各自插值段里 —— 错峰淡入"
    );
    assert_eq!(alpha_at(51), vec![255, 209, 162, 116, 70], "btn1 到顶");
    assert_eq!(alpha_at(56), vec![255, 255, 255, 232, 185], "前三个到顶");
    assert_eq!(alpha_at(58), vec![255, 255, 255, 255, 232], "第四个到顶");
    assert_eq!(alpha_at(59), vec![255; 5], "t=59 五个按钮全部不透明");
    assert_eq!(
        alpha_at(65),
        vec![162, 255, 255, 255, 255],
        "t=65 btn1 已在 61→72 之间淡出，其余仍满"
    );
}

// ---------------------------------------------------------------- 2. 标题菜单：几何

/// 底图满屏、按钮水平居中的几何关系 —— 与 `docs/28` §5.2 的几何证明一致。
///
/// 这一条同时把「`pt` 是左上角」和「`dest.w = 贴图宽 × stretch%`」一起钉住：
/// 若 `pt` 被当成中心点用，`x + w/2 == 320` 立刻不成立。
#[test]
fn ptscr00_geometry_is_top_left_anchored_and_horizontally_centred() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    // 满屏那一帧（按钮都出来了，便于同时验底图与按钮）
    let plan = plan_frame(&rat, 59, &table);

    // 底图 ptbase.tbm：640×480、左上角 (0,0)、满 alpha
    let base = plan
        .quads
        .iter()
        .find(|q| q.source_object == 0)
        .expect("obj0 的 quad");
    assert_eq!(base.dest, Rect::new(0, 0, 640, 480), "底图必须正好铺满");
    assert_eq!(base.alpha, 255);
    assert!(base.visible);

    // 五个按钮：pt_x = 229，182 宽 → 中心 320
    for &obj in &[3usize, 4, 5, 6, 7] {
        let q = plan.quads.iter().find(|q| q.source_object == obj).unwrap();
        assert_eq!(q.dest.x, 229, "按钮 pt_x");
        assert_eq!(q.dest.w, 182, "按钮宽（stretch=100）");
        assert_eq!(q.dest.h, 30, "按钮高（stretch=100）");
        assert_eq!(
            q.dest.x + q.dest.w as i32 / 2,
            320,
            "水平居中 —— 若把 pt 当中心，这里会是 229"
        );
        // y 每行 38 像素
        let expected_y = 255 + 38 * (obj as i32 - 3);
        assert_eq!(q.dest.y, expected_y, "obj{obj} 的 pt_y");
    }
}

/// 装饰条 `pteff03.t32` 是 **600×132 但 center=(320,240)** —— 全项目最经典的
/// 「center 不是 w/2」样本。本层必须完全无视 center。
#[test]
fn ptscr00_decoration_uses_texture_size_not_center() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    let eff = &rat.objects()[1];
    assert_eq!(eff.name, "pteff03.t32");
    assert_eq!(
        (eff.center_x, eff.center_y),
        (320, 240),
        "手写的旋转中心，不是 (300, 66)"
    );

    // `Iks2DGrp.c:19516` + `sub_6208EF80`: `SetScale` 以 `(center_x, center_y)` 为缩放中心，
    // 所以首帧 stretch=(108,108) 时 x = 17 + 320*(100-108)/100 = -8, y = 88 + 240*(100-108)/100 = 69。
    let plan = plan_frame(&rat, 0, &table);
    let q = plan.quads.iter().find(|q| q.source_object == 1).unwrap();
    assert_eq!(q.dest.x, -8, "pt_x + center_x * (100 - 108) / 100");
    assert_eq!(q.dest.y, 69, "pt_y + center_y * (100 - 108) / 100");
    assert_eq!(q.dest.w, 648, "600 × 108% = 648");
    assert_eq!(q.dest.h, 142, "132 × 108% = 142.56 → 142");
    // 仍不是按 center 居中摆放（320 - 324 = -4），而是按 D3DXMatrixTransformation 缩放中心偏移
    assert_ne!(q.dest.x, 320 - q.dest.w as i32 / 2, "不是按 center 居中的");
    // t=25 起 stretch 回到 100%，尺寸就是贴图原尺寸
    let plan25 = plan_frame(&rat, 25, &table);
    let q25 = plan25.quads.iter().find(|q| q.source_object == 1).unwrap();
    assert_eq!((q25.dest.w, q25.dest.h), (600, 132), "100% 回到原尺寸");
}

/// `ptscr00` 引用的 9 个对象里，两个 `.prm` 不是贴图 —— 它们必须**留在 quad 列表里
/// 但不可见**，而不是被静默丢掉。
#[test]
fn ptscr00_prm_objects_stay_listed_but_invisible() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    let plan = plan_frame(&rat, 59, &table);
    assert_eq!(plan.textures.len(), 9, "9 个对象 9 个不同贴图名");
    assert_eq!(plan.quads.len(), 9, "不能因为画不出来就少一条");

    for (i, obj) in rat.objects().iter().enumerate() {
        if obj.extension().as_deref() != Some("prm") {
            continue;
        }
        let q = plan.quads.iter().find(|q| q.source_object == i).unwrap();
        assert!(!q.visible, "{} 是特效参数，画不出来", obj.name);
        assert!(q.dest.is_empty(), "拿不到尺寸 → 面积 0");
        // 位置仍是关键帧给的，不是被清零 —— 调试时能看出它本该在哪儿
        let key = rat.sample(i, 59).unwrap();
        assert_eq!((q.dest.x, q.dest.y), (key.pt_x, key.pt_y));
    }

    // 那张表里那两个 .prm 确实没有尺寸（不是被误当成 0×0 的图）
    assert_eq!(table.unknown_size_count(), 0, "未知尺寸的根本没被插进表");
    assert_eq!(table.len(), 7, "9 个名字里 7 个是贴图");
}

// ---------------------------------------------------------------- 3. 顺序

/// 绘制顺序 = 对象数组顺序。用真实数据把这条钉住，防止将来有人「顺手排序」。
#[test]
fn ptscr00_quads_come_out_in_object_array_order() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    let plan = plan_frame(&rat, 59, &table);
    let order: Vec<usize> = plan.quads.iter().map(|q| q.source_object).collect();
    assert_eq!(order, (0..9).collect::<Vec<_>>(), "严格按数组顺序，无排序");

    // 装饰条（obj1）在底图（obj0）之后 → 它会盖在底图上。
    // 这正是「装饰条压在背景之上」想要的视觉效果，也说明数组顺序**不是**倒着的。
    assert_eq!(rat.objects()[0].name, "ptbase.tbm", "先画底图");
    assert_eq!(rat.objects()[1].name, "pteff03.t32", "后画装饰条");
}

// ---------------------------------------------------------------- 4. 缩放压扁

/// `pqscr00` 的按钮展开/收缩动画：`stretchY = 0` 必须算出**面积 0**
/// 而不是被 `max(1, ..)` 兜成 1 像素。
#[test]
fn pqscr00_flattening_produces_zero_height_quads() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "pqscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    // t=0：pqbase.t32 的 stretch=(150, 0)
    let plan0 = plan_frame(&rat, 0, &table);
    let base = plan0.quads.iter().find(|q| q.source_object == 1).unwrap();
    assert_eq!(base.dest.h, 0, "stretchY=0 → 高 0（不是 1）");
    assert!(!base.visible, "面积 0 就不该提交顶点");
    // 但 stretchX=150 是有效的：宽照算
    let (qw, _) = table.size_of("pqbase.t32").expect("pqbase.t32 有尺寸");
    assert_eq!(base.dest.w, qw * 150 / 100, "宽仍是 150%");

    // t=10：stretch=(100,100) 完全展开 → 回到贴图原尺寸
    let (qw, qh) = table.size_of("pqbase.t32").expect("pqbase.t32 有尺寸");
    let plan10 = plan_frame(&rat, 10, &table);
    let base10 = plan10.quads.iter().find(|q| q.source_object == 1).unwrap();
    assert_eq!((base10.dest.w, base10.dest.h), (qw, qh), "100% 回到原尺寸");
    assert!(base10.visible);
    assert_eq!(base10.alpha, 255);
}

// ---------------------------------------------------------------- 5. lMaster

/// `pkscr01` 的 10 个对象只有 4 个真实贴图：副本靠 `lMaster` 复用真身的像素。
#[test]
fn pkscr01_master_copies_collapse_to_four_textures() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "pkscr01.rat").unwrap();

    let names = collect_textures(&rat);
    assert_eq!(
        names,
        ["pkbase00.tbm", "pkeff00.prm", "pkchap01.tbm", "pkttl01.tbm"],
        "4 个 pkchap01 副本 + 4 个 pkttl01 副本必须合并"
    );
    assert_eq!(rat.num_objects(), 10, "对象还是 10 个");

    let table = build_table(&arch, &rat);
    let plan = plan_frame(&rat, 25, &table);
    assert_eq!(plan.quads.len(), 10, "每个对象一条 quad");
    assert_eq!(plan.textures, names, "贴图表与 collect_textures 一致");

    // 4 个 pkchap01 副本指向同一个贴图下标
    let chap_slot = plan
        .textures
        .iter()
        .position(|n| n == "pkchap01.tbm")
        .unwrap();
    let chap_quads: Vec<&rt_rat_scene::SceneQuad> = plan
        .quads
        .iter()
        .filter(|q| q.texture == chap_slot)
        .collect();
    assert_eq!(chap_quads.len(), 4, "真身 + 3 副本共用一张纹理");
    // 但各有各的位置（关键帧不共享）
    let xs: Vec<i32> = chap_quads.iter().map(|q| q.dest.x).collect();
    assert_eq!(xs.len(), 4);
}

// ---------------------------------------------------------------- 6. 等价性：plan_quads vs plan_frame

/// `plan_frame` 只是「先收集名字、再查表」的 `plan_quads`。
/// 两者对同一张真实数据必须逐字段相等，否则说明有两条不同的几何路径。
#[test]
fn plan_frame_and_plan_quads_agree_on_real_data() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    for t in [0u32, 25, 50, 59, 65] {
        let via_frame = plan_frame(&rat, t, &table);
        let via_quads = plan_quads(&rat, t, |name| table.size_of(name));
        assert_eq!(via_frame.quads, via_quads, "t={t} 时两条路径必须一致");
    }
}

/// 贴图尺寸必须来自真实贴图头，而不是被算成 `w/2` 之类。
/// 这条把 jest 一下「`dest.w` 与 `fmt-image` 的头宽高 × stretch 完全吻合」。
#[test]
fn quad_widths_are_really_texture_widths_times_stretch() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, RAT_PAK).unwrap();
    let rat = rat(&arch, "ptscr00.rat").unwrap();
    let table = build_table(&arch, &rat);

    let plan = plan_frame(&rat, 59, &table);
    for q in &plan.quads {
        if !q.visible {
            continue; // .prm 没有尺寸
        }
        let obj = &rat.objects()[q.source_object];
        let key = rat.sample(q.source_object, 59).unwrap();
        let (tw, th) = table.size_of(&obj.name).unwrap();
        let expect = Rect::new(
            key.pt_x,
            key.pt_y,
            rt_rat_scene::scaled_side(tw, key.stretch_x),
            rt_rat_scene::scaled_side(th, key.stretch_y),
        );
        assert_eq!(q.dest, expect, "{} 的目标矩形", obj.name);
    }
}
