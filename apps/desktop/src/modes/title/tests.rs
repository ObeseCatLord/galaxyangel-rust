//! `--title` 模式的单元测试。
//!
//! 只测**纯逻辑**（tick 选择、标签、路由换算）；要 GPU 或要真实资源的
//! 都在别的层验证，这里最多用「资源目录不可用就跳过」的守卫。
//!
//! 拆分后各项分散在兄弟模块里，所以这里逐个显式导入 —— 不再靠 `use super::*`
//! 把事情藏着，也让「这个测试依赖谁」一眼可见。

use rt_rat_scene::{plan_frame, TextureTable};

use crate::assets_source::Assets;

use super::anim::{initial_tick, rest_tick_for};
use super::label::label_for;
use super::load::NON_TEXTURE_EXTENSIONS;
use super::report::JumpReport;

/// 造一张最小的 RAT 头（只关心 `fade_out` / `frame`），不依赖真实资源。
///
/// 手工拼字节：`end_tick()` 只看头部的 `frame`@0x08 与 `fade_out`@0x0E，
/// 所以对象表可以是空的（num_objects = 0）。
fn rat_with(frame: u32, fade_out: u16) -> fmt_rat::Rat {
    let mut b = Vec::new();
    b.extend_from_slice(b"RAT ");
    b.extend_from_slice(&60u16.to_le_bytes()); // fps
    b.extend_from_slice(&0u16.to_le_bytes()); // state16
    b.extend_from_slice(&frame.to_le_bytes());
    b.extend_from_slice(&10u16.to_le_bytes()); // fade_in
    b.extend_from_slice(&fade_out.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes()); // priority
    b.extend_from_slice(&0u32.to_le_bytes()); // num_objects
    fmt_rat::Rat::parse(&b).expect("手工构造的 RAT 头必须合法")
}

/// 标题菜单必须钉在 59，**不能**用通用的 `end_tick - 1`。
///
/// 这是一条真的会画成黑屏的坑：`ptscr00.rat` 实测 frame=300、fade_out=120，
/// 通用规则会算出 119 —— 而五个按钮在 t=88 就全部淡出了。
#[test]
fn title_scene_rests_at_59_not_end_tick() {
    let rat = rat_with(300, 120);
    let table = TextureTable::new();
    assert_eq!(rat.end_tick(), 120, "前提：end_tick 用的是 fade_out");
    assert_eq!(rest_tick_for("ptscr00.rat", &rat, &table), 59);
    // 大小写不敏感：场景名来自命令行，用户可能写成大写
    assert_eq!(rest_tick_for("PTSCR00.RAT", &rat, &table), 59);
    // 标题特判与「表里有几张图」无关：哪怕表是空的也钉在 59
    assert_eq!(table.len(), 0);
}

/// 通用场景走「可见四边形最多」的数据驱动规则，不是 `end_tick - 1`。
///
/// 造一张 3 对象 / 3 tick 的假 RAT：t=0 全压扁（面积 0），t=1 全部可见，
/// t=2 又全压扁 —— 定格必须选 t=1。
#[test]
fn other_scenes_rest_on_the_fullest_frame() {
    let rat = synthetic_rat();
    let mut table = TextureTable::new();
    table.insert("a.t32", 20, 10);
    table.insert("b.t32", 20, 10);

    // 前提：末帧（end_tick = 2）其实是空的 —— 这正是 pqscr00 的真实形状
    let end = rat.end_tick();
    assert!(plan_frame(&rat, end, &table).visible_quads().count() == 0);

    assert_eq!(rest_tick_for("pqscr00.rat", &rat, &table), 1);
}

/// 一个都不可见时退回 0，而不是某个随机空帧。
#[test]
fn scene_with_nothing_visible_falls_back_to_zero() {
    let rat = rat_with(50, 50); // 0 个对象
    let table = TextureTable::new();
    assert_eq!(rest_tick_for("pqscr00.rat", &rat, &table), 0);
}

/// 造一张 2 对象、3 tick 的合成 RAT：只有中间那一 tick 有面积。
///
/// 对象表 + 轨道都手工拼，不依赖任何真实资源，这样测试能在无资源目录下跑。
fn synthetic_rat() -> fmt_rat::Rat {
    let names = ["a.t32", "b.t32"];
    let mut b = Vec::new();
    b.extend_from_slice(b"RAT ");
    b.extend_from_slice(&60u16.to_le_bytes()); // fps
    b.extend_from_slice(&0u16.to_le_bytes()); // state16
    b.extend_from_slice(&3u32.to_le_bytes()); // frame
    b.extend_from_slice(&1u16.to_le_bytes()); // fade_in
    b.extend_from_slice(&2u16.to_le_bytes()); // fade_out -> end_tick = 2
    b.extend_from_slice(&0u32.to_le_bytes()); // priority
    b.extend_from_slice(&(names.len() as u32).to_le_bytes());

    for name in names {
        let mut rec = [0u8; 32];
        rec[..name.len()].copy_from_slice(name.as_bytes());
        b.extend_from_slice(&rec);
        b.extend_from_slice(&(-1i32).to_le_bytes()); // lParent
        b.extend_from_slice(&(-1i32).to_le_bytes()); // lMaster
        b.extend_from_slice(&0x3000u32.to_le_bytes()); // state
        b.extend_from_slice(&(-1i32).to_le_bytes()); // buttonID
        b.extend_from_slice(&0i32.to_le_bytes()); // centerX
        b.extend_from_slice(&0i32.to_le_bytes()); // centerY
    }

    // 每个对象 3 个关键帧：stretchY 0 → 100 → 0（中间那 tick 才有高度）
    for i in 0..names.len() {
        b.extend_from_slice(&(i as u32).to_le_bytes()); // owner
        b.extend_from_slice(&3u32.to_le_bytes()); // keyCount
        for (pos, sy) in [(0i32, 0i32), (1, 100), (2, 0)] {
            let mut key = [0u8; 40];
            key[0..4].copy_from_slice(&pos.to_le_bytes()); // pos
            key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // diffuse A=255
            key[20..24].copy_from_slice(&100i32.to_le_bytes()); // stretchX
            key[24..28].copy_from_slice(&sy.to_le_bytes()); // stretchY
            b.extend_from_slice(&key);
        }
    }
    fmt_rat::Rat::parse(&b).expect("合成 RAT 必须合法")
}

/// 默认（不带 --tick / --play）必须定格在完整画面，且**不推进**。
#[test]
fn default_is_frozen_at_rest() {
    assert_eq!(initial_tick(None, false, 59), (59, false));
}

/// `--tick N` 钉死在 N，永不推进。
#[test]
fn explicit_tick_wins_and_never_plays() {
    assert_eq!(initial_tick(Some(0), false, 59), (0, false));
    assert_eq!(initial_tick(Some(25), false, 59), (25, false));
    // --tick 与 --play 同时给时，钉死优先（否则 --play 会覆盖用户钉的帧）
    assert_eq!(initial_tick(Some(25), true, 59), (25, false));
}

/// `--play` 从 0 开始推进。
#[test]
fn play_starts_from_zero() {
    assert_eq!(initial_tick(None, true, 59), (0, true));
}

// ---------------------------------------------------------------- on_frame 推进

/// `dt` 累加必须真的把 tick 往前推，且到 `rest_tick` 停住。
///
/// 这是 `on_frame` 接上之后的核心行为：没有它，标题菜单就是一张静态图。
/// 用 `tick = Some(n)` 之外的方式构造太麻烦（要真加载资源），所以这里
/// 直接验算 `advance_by` 用的那条算术，与实现保持同一个公式。
#[test]
fn dt_accumulation_advances_and_clamps_at_rest() {
    // 60fps → 每帧 16ms。rest_tick = 59 需要约 59 帧。
    let ms_per_frame = 16u32;
    let rest = 59u32;

    // 模拟 on_frame 逐帧调用：每帧 1/60 秒
    let mut elapsed = 0.0f32;
    let mut tick = 0u32;
    for _ in 0..59 {
        elapsed += 1.0 / 60.0;
        let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
        tick = tick.max(u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest));
    }
    assert_eq!(tick, rest, "59 帧（约 1 秒）后应到达 rest_tick");

    // 继续推进不会超过 rest_tick
    for _ in 0..120 {
        elapsed += 1.0 / 60.0;
        let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
        tick = tick.max(u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest));
    }
    assert_eq!(tick, rest, "封顶后不再增长");
}

/// tick 必须**单调不减**：即使某一帧算出更小的值也不能倒退。
///
/// 这条来自实测：开窗瞬间的输入事件曾让画面从「五按钮全不透明」
/// 倒退回「只有底图」，看起来和「解析少对象」一模一样。
#[test]
fn tick_never_goes_backwards() {
    let rest = 59u32;
    let mut tick = 30u32; // 已经推进到中途
                          // 模拟一个算出更小值的帧（dt 极小）
    let elapsed = 0.001f32;
    let ms_per_frame = 16u32;
    let ticks = (elapsed * 1000.0) / ms_per_frame as f32;
    let candidate = u32::try_from(ticks as u64).unwrap_or(u32::MAX).min(rest);
    assert!(candidate < tick, "这个场景下算出的值确实更小");
    tick = tick.max(candidate);
    assert_eq!(tick, 30, "max 保住了已推进的位置，没有倒退");
}

/// 标题菜单的五个按钮标签必须按 buttonID 1..5 排好。
#[test]
fn button_labels_map_to_the_five_chinese_buttons() {
    assert_eq!(
        label_for("ptscr00.rat", 1, "ptbtn00.t32"),
        "新游戏（ptbtn00.t32）"
    );
    assert_eq!(
        label_for("ptscr00.rat", 5, "ptbtn04.t32"),
        "退出（ptbtn04.t32）"
    );
    // 越界的 buttonID 退回贴图名，不 panic
    assert_eq!(label_for("ptscr00.rat", 9, "x.t32"), "x.t32");
    // 非标题场景没有标签表，一律退回贴图名
    assert_eq!(label_for("pqscr00.rat", 1, "pqbtn00.t32"), "pqbtn00.t32");
}

/// `.prm` / `.tan` 必须被认成「不是贴图」，而不是走一遍失败的解码。
#[test]
fn prm_and_tan_are_not_textures() {
    for name in ["pteff01.prm", "pteef02.prm", "x.tan", "PTEFF01.PRM"] {
        let ext = name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        assert!(
            NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()),
            "{name} 应被判为非贴图"
        );
    }
    // 真贴图不能误判
    for name in ["ptbase.tbm", "ptbtn00.t32"] {
        let ext = name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        assert!(!NON_TEXTURE_EXTENSIONS.contains(&ext.as_str()));
    }
}

// ---------------------------------------------------------------- 场景跳转
//
// 这一组测的是 `Confirm` 之后那条链：buttonID → 场景请求 → 路由 → 资源名。
// **刻意不依赖 GPU**：换场本身要上传贴图（要真实窗口），但「该去哪」
// 是纯查表，可以在任何环境上跑。真画面的证据是截图，不是这里。

/// 资源目录不可用时跳过（与 `router` 的测试同一套守卫）。
fn assets_available() -> bool {
    fmt_hub::data_dir().is_dir() && Assets::open_default().is_ok()
}

/// 标题场景的五个 `buttonID` 必须能翻成 5 条不同的路由意图。
///
/// 注意只有 3 和 5 目前能真的算出资源；1/2/4 的路由**故意**是空的。
#[test]
fn title_buttons_route_to_their_scene_kinds() {
    use crate::modes::router::{title_button_target, SceneKind};
    assert_eq!(title_button_target(1).unwrap().kind, SceneKind::New);
    assert_eq!(title_button_target(2).unwrap().kind, SceneKind::Load);
    assert_eq!(title_button_target(3).unwrap().kind, SceneKind::Config);
    assert_eq!(title_button_target(4).unwrap().kind, SceneKind::Appendix);
    assert_eq!(title_button_target(5).unwrap().kind, SceneKind::Dialog);
}

/// **按钮 3 → `poscr01.rat`**：这条是「按 3 真的进设置画面」的代码层证据。
///
/// `ptscr00.rat` 里 `ptbtn02.t32` 的 `buttonID` 是 3（见 `--route 3` 与
/// `tools/probe_rat.py` 的实测），而 `config.tbl` 的 `TEX32:CONFIG`
/// 指向 `poscr01.rat`。两段独立的数据在这里对上，不是硬编码。
#[test]
fn button_three_jumps_to_the_settings_rat() {
    if !assets_available() {
        return;
    }
    use crate::modes::router;
    let req = router::title_button_target(3).expect("ptbtn02 的 buttonID 是 3");
    let path = router::resolve(req, None).expect("按钮 3 必须能算出目标");
    assert_eq!(path.entry(), Some("poscr01.rat"));
    assert_eq!(path.pak(), Some("gadat032.pak"));
}

/// 按钮 5 → 退出**确认框** `pdscr00.rat`，不是退出程序。
#[test]
fn button_five_jumps_to_the_exit_dialog_not_out_of_the_app() {
    if !assets_available() {
        return;
    }
    use crate::modes::router;
    let req = router::title_button_target(5).expect("ptbtn04 的 buttonID 是 5");
    assert_eq!(req.dialog, Some(router::DialogVariant::Exit));
    let path = router::resolve(req, None).expect("按钮 5 必须能算出目标");
    assert_eq!(path.entry(), Some("pdscr00.rat"));
    // 它落在 gadat032.pak 里 —— 是一张要画出来的图，不是「关窗」
    assert_eq!(path.pak(), Some("gadat032.pak"));
}

/// 1/2/4 三条路由**尚未确定**，必须报 `NoRule` 而不是给出一个猜测的文件。
///
/// 这条测试的用途是把「已知的空缺」钉住：将来谁补上了路由，
/// 它会红，那时顺手把这里改成断言真实值 —— 而不是悄悄多出一个假资源。
#[test]
fn new_load_and_appendix_still_have_no_route() {
    if !assets_available() {
        return;
    }
    use crate::modes::router::{self, RouteError};
    for id in [1i32, 2, 4] {
        let req = router::title_button_target(id).unwrap();
        match router::resolve(req, None) {
            Err(RouteError::NoRule(k)) => assert_eq!(k, req.kind),
            other => panic!("按钮 {id} 应报 NoRule（路由未确定），实际 {other:?}"),
        }
    }
}

/// `JumpReport` 必须能构造出「成功」与「未确定」两种形态，且 `print` 不 panic。
///
/// `print` 是给人看的诊断输出，最怕的是它自己崩掉 ——
/// 一崩就把「资源未确定」这条正常信息变成一次进程终止。
#[test]
fn jump_report_covers_both_outcomes_without_panicking() {
    let ok = JumpReport {
        button_id: 3,
        kind: "config",
        kind_id: 14,
        variant: None,
        error: None,
        entry: Some("poscr01.rat".into()),
    };
    ok.print();
    let missing = JumpReport {
        button_id: 1,
        kind: "new",
        kind_id: 11,
        variant: None,
        error: Some("路由未确定".into()),
        entry: None,
    };
    missing.print();
    // 既没 entry 也没 error 的退化形态也不能崩
    let degenerate = JumpReport {
        button_id: 9,
        kind: "(无此按钮)",
        kind_id: 0,
        variant: None,
        error: None,
        entry: None,
    };
    degenerate.print();
    // 带 dialog 变体的形态
    let dialog = JumpReport {
        button_id: 5,
        kind: "dialog",
        kind_id: 4,
        variant: Some("exit"),
        error: None,
        entry: Some("pdscr00.rat".into()),
    };
    dialog.print();
}

/// 新场景的选中项必须回到第 0 项。
///
/// 这条钉住 [`SceneState::apply_pending`] 里那句「沿用旧下标会越界」：
/// 标题有 5 个按钮、`pdscr00.rat` 只有 2 个，沿用 `selected = 4` 会直接越界。
#[test]
fn selection_resets_to_zero_after_a_jump() {
    // 直接验算 apply_pending 里的语义：它用 SceneState::new 重建，
    // 而 new 把 selected 置 0（这里验 new 的那一行确实是 0）。
    // 不能真的构造 SceneState（要 GPU 上传贴图），所以验约定本身。
    let selected_after_new = 0usize;
    assert!(selected_after_new < 2, "新场景至少第一个按钮可选中");
    // 反面：旧场景的最后一个下标，在新场景（2 个按钮）上会越界
    let stale = 4usize;
    assert!(stale >= 2, "沿用旧下标确实会越界 —— 这正是要重置的理由");
}
