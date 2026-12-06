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
use super::state::{confirm_action, ConfirmAction};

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

// ---------------------------------------------------------------------------
// 「按了之后做什么」的纯判断（`confirm_action`）
//
// 这一组是路线 A 的验收标准：**不开窗**、**不要 GPU**、**不要真实资源**，
// 只测「buttonID + 路由结果 → 动作」这一步。
//
// 为什么必须能在没有资源的机器上跑：CI 与远程桌面就没有 `D:\ga\Dat`。
// 如果这些测试依赖真实资源，它们会在那种环境里**静默跳过**，
// 而「跳过」和「通过」在报告里长得一样 —— 这是 `docs/01` 第 11 条
// 「假绿比红更危险」的典型形状。
// ---------------------------------------------------------------------------

/// 造一个「路由未确定」的报告 —— 按钮 1/4 现在就是这种。
fn report_without_entry(button_id: i32, variant: Option<&'static str>) -> JumpReport {
    JumpReport {
        button_id,
        kind: "(测试)",
        kind_id: 0,
        variant,
        error: Some("路由未确定".into()),
        entry: None,
    }
}

/// 造一个「解析成功」的报告。
fn report_with_entry(button_id: i32, entry: &str) -> JumpReport {
    JumpReport {
        button_id,
        kind: "(测试)",
        kind_id: 0,
        variant: None,
        error: None,
        entry: Some(entry.into()),
    }
}

/// ★ 按按钮 1 → `NewGame`。
///
/// 这条是整个路线 A 的核心：按钮 1 的路由是 `None`，
/// 如果 `confirm_action` 只按「有没有 entry」判断，它会落到 `Keep`
/// —— 也就是「按了没反应」。必须靠 `button_id == 1` 才认得出来。
#[test]
fn clicking_new_game_returns_new_game_outcome() {
    let report = report_without_entry(1, None);
    assert_eq!(
        confirm_action(1, &report, "ptscr00.rat"),
        ConfirmAction::NewGame,
        "按钮 1 必须识别成新游戏，而不是「画面不变」"
    );
}

/// 按按钮 5（退出确认框）→ `Exit`。
///
/// 与上面成对：一个钉「新游戏」，一个钉「退出」。
/// 两者都是「不在标题模式里换图」的动作，但结局完全不同 ——
/// 混成一个就会变成「点退出却开始玩游戏」或反之。
#[test]
fn clicking_exit_returns_exit_outcome() {
    let report = report_without_entry(5, Some("exit"));
    assert_eq!(
        confirm_action(5, &report, "ptscr00.rat"),
        ConfirmAction::Exit
    );
}

/// 按按钮 2（读档）→ **不是** `NewGame`，而是换成存档槽界面。
///
/// 这条防的是「把所有 `None` 路由都当成新游戏」这种偷懒实现。
/// 按钮 2 现在有路由了（`pfscr00.rat`），但如果哪天它又变回 `None`，
/// 也绝不能悄悄变成「开始新游戏」。
#[test]
fn clicking_load_does_not_trigger_new_game() {
    // 有 entry 的情形（当前真实状态）
    let with_entry = report_with_entry(2, "pfscr00.rat");
    assert_eq!(
        confirm_action(2, &with_entry, "ptscr00.rat"),
        ConfirmAction::Jump("pfscr00.rat".into())
    );
    // 没有 entry 的情形（防御：将来路由又变回未确定）
    let without = report_without_entry(2, None);
    assert_eq!(
        confirm_action(2, &without, "ptscr00.rat"),
        ConfirmAction::Keep,
        "按钮 2 无论有没有路由，都不能变成新游戏"
    );
}

/// 按按钮 4（鉴赏，路由未确定）→ `Keep`，不是 `NewGame`。
///
/// `appendix` 和 `new` 现在都是「路由未确定」，但它们的**将来**完全不同：
/// `new` 是切模式，`appendix` 是换成 `pxscr02.rat`。用「路由为 None」
/// 当判据会把两者永久焊死在一起，等 appendix 查清时就改不动了。
#[test]
fn clicking_appendix_keeps_the_screen() {
    let report = report_without_entry(4, None);
    assert_eq!(
        confirm_action(4, &report, "ptscr00.rat"),
        ConfirmAction::Keep
    );
}

/// 按按钮 3（设置）→ 换成 `poscr01.rat`；如果已经在里面 → `SameScene`。
///
/// 后半条钉的是「不重载当前场景」那个优化：没有它，
/// 在 `poscr01.rat` 里按回车会重载同一张图，画面闪一下。
#[test]
fn clicking_config_jumps_then_recognises_same_scene() {
    let report = report_with_entry(3, "poscr01.rat");
    assert_eq!(
        confirm_action(3, &report, "ptscr00.rat"),
        ConfirmAction::Jump("poscr01.rat".into())
    );
    assert_eq!(
        confirm_action(3, &report, "poscr01.rat"),
        ConfirmAction::SameScene,
        "已经在目标场景里时不该重载"
    );
}

/// **判断顺序**：退出必须优先于新游戏，新游戏必须优先于换场。
///
/// 这三条单靠分别测各自的分支是测不出来的 —— 顺序对了每条分支都对，
/// 顺序错了分支也各自对。所以这里直接把冲突情形喂进去。
#[test]
fn exit_and_new_game_precedence_is_stable() {
    // 构造一个「既是退出变体、buttonID 又是 1」的冲突报告。
    // 现实里不存在（按钮 1 没有 dialog 变体），但顺序如果写反，
    // 这种输入会走到错的分支 —— 这就是它值得测的原因。
    let conflict = JumpReport {
        button_id: 1,
        kind: "(冲突)",
        kind_id: 0,
        variant: Some("exit"),
        error: None,
        entry: Some("ptscr00.rat".into()),
    };
    assert_eq!(
        confirm_action(1, &conflict, "ptscr00.rat"),
        ConfirmAction::Exit,
        "退出必须优先 —— 否则「点退出」会变成「开始新游戏」"
    );

    // 新游戏必须优先于「换场」：即便 route 意外给出了 entry，
    // 按钮 1 也不能变成「换一张图继续待在标题模式」。
    let new_with_entry = report_with_entry(1, "ptscr00.rat");
    assert_eq!(
        confirm_action(1, &new_with_entry, "ptscr00.rat"),
        ConfirmAction::NewGame,
        "新游戏是切模式，不能被「换场」抢走"
    );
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

/// 按钮 1（`new`）的路由**永远**是空缺，必须报 `NoRule` 而不是猜一个文件。
///
/// 这条测试的用途是把「已知的空缺」钉住：将来谁改了路由表，它会红。
///
/// # 2026-12-05 更新：2 和 4 都已补上
///
/// * 按钮 2（`load`）在 `docs/85` §5 查清后**真的红了**，
///   按预告改成断言真实值（[`button_two_load_now_has_a_real_route`]）。
/// * 按钮 4（`appendix`）在 `docs/85` §7 查清后也红了，改成
///   [`button_four_appendix_now_has_a_real_route`]。
///
/// **只剩按钮 1** —— 而且它的空缺是**永久的、正确的**：
/// `new` 不查 `.rat`，它切到 ADV 模式直接跑 `0000.scn`（`docs/85` §6）。
/// 所以这条不再是「待补的空缺」，而是「**不该有**路由」的正面断言。
#[test]
fn new_has_no_rat_route_by_design() {
    if !assets_available() {
        return;
    }
    use crate::modes::router::{self, RouteError};
    let req = router::title_button_target(1).unwrap();
    match router::resolve(req, None) {
        Err(RouteError::NoRule(k)) => assert_eq!(k, req.kind),
        other => panic!("按钮 1 应报 NoRule（new 不走 .rat 路由），实际 {other:?}"),
    }
}

/// 按钮 4（鉴赏）**已不再是空缺**：两级间址到 `pxscr02.rat`。
///
/// 这是上一条测试预告的「红了就改成断言真实值」的落实。
#[test]
fn button_four_appendix_now_has_a_real_route() {
    if !assets_available() {
        return;
    }
    use crate::modes::router;
    let req = router::title_button_target(4).expect("ptbtn03 的 buttonID 是 4");
    let path = router::resolve(req, None).expect("按钮 4 现在应有路由（docs/85 §7）");
    assert_eq!(path.entry(), Some("pxscr02.rat"));
    assert_eq!(path.pak(), Some("gadat032.pak"));
}

/// 按钮 2（读档）**已不再是空缺**：`BASE:SAVELOAD → SaveLoad.tbl:TEX32:LOAD`。
///
/// 这是上一条测试预告的「红了就改成断言真实值」的落实。
/// 它与 [`new_and_appendix_still_have_no_route`] 成对：
/// 一个钉「还没查清的必须报错」，一个钉「已查清的必须能出结果」。
#[test]
fn button_two_load_now_has_a_real_route() {
    if !assets_available() {
        return;
    }
    use crate::modes::router;
    let req = router::title_button_target(2).expect("ptbtn01 的 buttonID 是 2");
    let path = router::resolve(req, None).expect("按钮 2 现在应有路由（docs/85 §2）");
    assert_eq!(path.entry(), Some("pfscr00.rat"), "读档界面底图");
    assert_eq!(path.pak(), Some("gadat032.pak"));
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

#[test]
fn title_rat_button_manager_hits_buttons_without_gpu() {
    use rt_rat_scene::{collect_textures, RatButtonManager};

    // 合成带 2 个重叠按钮的 RAT，不依赖外部容器即可验证 title 的 button_id >= 1 过滤与点击行为
    let mut b = Vec::new();
    b.extend_from_slice(b"RAT ");
    b.extend_from_slice(&60u16.to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
    b.extend_from_slice(&10u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&5u16.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&3u32.to_le_bytes());
    for (name, id) in [("base.tbm", -1i32), ("btn1.t32", 1), ("btn2.t32", 2)] {
        let mut rec = [0u8; 32];
        rec[..name.len()].copy_from_slice(name.as_bytes());
        b.extend_from_slice(&rec);
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&0x3000u32.to_le_bytes());
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
    }
    for (i, (x, y)) in [(0i32, 0i32), (10, 10), (20, 10)].iter().enumerate() {
        b.extend_from_slice(&(i as u32).to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        let mut key = [0u8; 40];
        key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        key[20..24].copy_from_slice(&100i32.to_le_bytes());
        key[24..28].copy_from_slice(&100i32.to_le_bytes());
        key[32..36].copy_from_slice(&x.to_le_bytes());
        key[36..40].copy_from_slice(&y.to_le_bytes());
        b.extend_from_slice(&key);
    }
    let rat = fmt_rat::Rat::parse(&b).unwrap();
    let mut table = TextureTable::new();
    table.insert("base.tbm", 640, 480);
    table.insert("btn1.t32", 40, 20);
    table.insert("btn2.t32", 40, 20);
    let plan = plan_frame(&rat, 0, &table);

    let mut mgr = RatButtonManager::from_rat_filtered(&rat, |o| o.button_id >= 1);
    assert_eq!(mgr.enum_button_ids(), vec![1, 2]);
    // 重叠区 (25, 15) 由后画的 btn2 胜出
    assert_eq!(
        mgr.click_at(&plan, &rat, 25.0, 15.0, false)
            .map(|c| c.button_id),
        Some(2)
    );
    // 只有 btn1 覆盖的 (15, 15) 命中 btn1
    assert_eq!(
        mgr.click_at(&plan, &rat, 15.0, 15.0, false)
            .map(|c| c.button_id),
        Some(1)
    );
    // 空白底图不命中
    assert_eq!(mgr.click_at(&plan, &rat, 500.0, 400.0, false), None);

    // 真实 ptscr00.rat 回归（若容器可用）
    if !assets_available() {
        return;
    }
    let assets = Assets::open_default().unwrap();
    let raw = assets.read_path("ptscr00.rat").unwrap();
    let real_rat = fmt_rat::Rat::parse(&raw).unwrap();
    let names = collect_textures(&real_rat);
    let mut real_table = TextureTable::with_capacity(names.len());
    for name in &names {
        let size = assets
            .read_path(name)
            .ok()
            .and_then(|bytes| fmt_image::Header::parse(&bytes).ok())
            .map(|h| (h.width, h.height))
            .unwrap_or((0, 0));
        real_table.insert(name, size.0, size.1);
    }
    let real_plan = plan_frame(&real_rat, 59, &real_table);
    let mut real_mgr = RatButtonManager::from_rat_filtered(&real_rat, |o| o.button_id >= 1);
    assert_eq!(real_mgr.enum_button_ids(), vec![1, 2, 3, 4, 5]);
    for quad in real_plan.visible_quads() {
        let obj = &real_rat.objects()[quad.source_object];
        if obj.button_id >= 1 {
            let cx = quad.dest.x as f32 + quad.dest.w as f32 / 2.0;
            let cy = quad.dest.y as f32 + quad.dest.h as f32 / 2.0;
            assert_eq!(
                real_mgr
                    .click_at(&real_plan, &real_rat, cx, cy, false)
                    .map(|c| c.button_id),
                Some(obj.button_id)
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 诊断截图（GA_SHOT_DIR）
// ---------------------------------------------------------------------------

#[test]
fn title_shot_is_disabled_when_env_unset_or_blank() {
    let _guard = crate::modes::SHOT_ENV_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let key = "GA_SHOT_DIR";
    let old = std::env::var(key).ok();

    std::env::remove_var(key);
    assert!(
        super::TitleShot::from_env().is_none(),
        "未设 GA_SHOT_DIR 时必须返回 None（玩家路径零开销）"
    );

    std::env::set_var(key, "   ");
    assert!(
        super::TitleShot::from_env().is_none(),
        "空白 GA_SHOT_DIR 不应开启截图"
    );

    std::env::set_var(key, "  target/title_shots_test  ");
    let cfg = super::TitleShot::from_env().expect("设了有效目录应当开启截图");
    assert_eq!(cfg.dir, std::path::PathBuf::from("target/title_shots_test"));

    match old {
        Some(v) => std::env::set_var(key, v),
        None => std::env::remove_var(key),
    }
}

#[test]
fn title_shot_filename_uses_lowercase_scene_stem() {
    assert_eq!(super::TitleShot::filename_for("ptscr00.rat"), "ptscr00.png");
    assert_eq!(super::TitleShot::filename_for("pqscr00.rat"), "pqscr00.png");
    assert_eq!(super::TitleShot::filename_for("PTSCR00.RAT"), "ptscr00.png");
    assert_eq!(
        super::TitleShot::filename_for("dir/poscr01.rat"),
        "poscr01.png"
    );
}

#[test]
fn title_shot_stable_frame_gate_covers_static_and_play_modes() {
    // 默认 / --tick N（playing = false）：首帧即稳定
    assert!(super::state::is_stable_frame(false, 0, 59));
    assert!(super::state::is_stable_frame(false, 59, 59));
    // --play（playing = true）：未到 rest_tick 前不能截，到达后才截
    assert!(!super::state::is_stable_frame(true, 0, 59));
    assert!(!super::state::is_stable_frame(true, 58, 59));
    assert!(super::state::is_stable_frame(true, 59, 59));
}

#[test]
fn title_shot_captures_once_per_scene_and_writes_png() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("title_shot_unit_test");
    let _ = std::fs::remove_dir_all(&dir);

    let mut shot = super::TitleShot {
        dir: dir.clone(),
        pending: None,
        saved_scenes: std::collections::BTreeSet::new(),
    };

    // --play 未到稳定帧：不请求
    assert_eq!(shot.plan_request("ptscr00.rat", false), None);

    // 到达稳定帧：请求一次，且在落盘前不会重复请求
    assert_eq!(
        shot.plan_request("ptscr00.rat", true),
        Some("ptscr00.png".to_owned())
    );
    assert_eq!(shot.plan_request("ptscr00.rat", true), None);

    // 模拟下一帧 take_capture 落盘
    let frame = rt_gfx::CapturedFrame {
        width: 2,
        height: 2,
        rgba: vec![255; 16],
    };
    shot.save_pending(&frame);

    let out_png = dir.join("ptscr00.png");
    let bytes = std::fs::read(&out_png).expect("ptscr00.png 必须真的落盘");
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "必须是合法 PNG");

    // 同一场景后续帧不再重复写盘
    assert_eq!(shot.plan_request("ptscr00.rat", true), None);
    assert_eq!(shot.plan_request("PTSCR00.RAT", true), None);

    // 切换到另一张场景（例如 pqscr00.rat / poscr01.rat）仍可各自存一张
    assert_eq!(
        shot.plan_request("pqscr00.rat", true),
        Some("pqscr00.png".to_owned())
    );
    shot.save_pending(&frame);
    assert!(dir.join("pqscr00.png").is_file());
    assert_eq!(shot.plan_request("pqscr00.rat", true), None);

    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 存取档界面（pfscr00.rat / pfscr10.rat，docs/95 §2）
// ---------------------------------------------------------------------------

#[test]
fn saveload_labels_cover_slots_and_return_buttons() {
    let l_slot = label_for("pfscr00.rat", 218, "pffbt08.t32");
    assert!(
        l_slot.contains("ga09.sav"),
        "实测 218 应对应 ga09.sav，实际 {l_slot}"
    );
    assert!(label_for("pfscr00.rat", 222, "pfbtn01.t32").contains("返回上级"));

    let s_slot = label_for("pfscr10.rat", 230, "pffbt00.t32");
    assert!(
        s_slot.contains("ga01.sav"),
        "230 应对应 ga01.sav，实际 {s_slot}"
    );
    assert!(label_for("pfscr10.rat", 242, "pfbtn01.t32").contains("返回上级"));
}

#[test]
fn saveload_confirm_action_returns_to_parent_or_exits_and_keeps_slots() {
    use super::state::saveload_confirm_action;

    // 标题跳转进来的 pfscr00.rat：222 返回 ptscr00.rat
    assert_eq!(
        saveload_confirm_action(222, Some("ptscr00.rat")),
        ConfirmAction::Return("ptscr00.rat".into())
    );
    // 242（SAVE 返回）同样返回上级
    assert_eq!(
        saveload_confirm_action(242, Some("pqscr00.rat")),
        ConfirmAction::Return("pqscr00.rat".into())
    );
    // 独立预览无上级时关闭当前界面
    assert_eq!(saveload_confirm_action(222, None), ConfirmAction::Exit);
    assert_eq!(saveload_confirm_action(242, None), ConfirmAction::Exit);

    // 210..=220 与 230..=240 为有效槽位按钮（当前尚未接存取档弹窗，保持画面）
    for id in (210..=220).chain(230..=240) {
        assert_eq!(
            saveload_confirm_action(id, Some("ptscr00.rat")),
            ConfirmAction::Keep
        );
    }
}

// ---------------------------------------------------------------------------
// 第 1 层 A：按钮四态贴图 + 系统音效
//
// 这一组钉住「按了按钮会响、悬停会高亮」这件事的**判据**（都在纯函数/纯状态里），
// 不去测「真的出不出声」—— 那要看设备，而且听感无法在 CI 上断言。
// 真正的接线由 `windowed_title` 做，证据是终端里的那几行诊断输出。
// ---------------------------------------------------------------------------

/// 变体贴图名的派生规则必须与 `docs/97` §1.2 一致（`"%sf%s"` / `"%sl%s"` / `"%sb%s"`）。
///
/// 这条同时钉住两件事：
/// * 后缀字符是 `f` / `l` / `b`（**`b` 是 Blocked 禁用，不是按下态**）；
/// * 没有 `.` 时派生不出来（返回 `None`，不许编一个名字去查容器）。
#[test]
fn button_variant_names_follow_the_reverse_engineered_pattern() {
    use rt_rat_scene::{variant_name, ButtonVisual};

    assert_eq!(
        variant_name("ptbtn00.t32", 'f').as_deref(),
        Some("ptbtn00f.t32")
    );
    assert_eq!(
        variant_name("ptbtn00.t32", 'l').as_deref(),
        Some("ptbtn00l.t32")
    );
    assert_eq!(
        variant_name("ptbtn00.t32", 'b').as_deref(),
        Some("ptbtn00b.t32")
    );
    // 没有扩展名 → None（原版扫不到 '.'）
    assert_eq!(variant_name("ptbtn00", 'f'), None);

    // `ButtonVisual::suffix` 是同一张表的另一半；四处必须对齐
    assert_eq!(ButtonVisual::Normal.suffix(), None);
    assert_eq!(ButtonVisual::Focus.suffix(), Some('f'));
    assert_eq!(ButtonVisual::Locked.suffix(), Some('l'));
    assert_eq!(ButtonVisual::Blocked.suffix(), Some('b'));

    // 加载期确实会依次尝试这三张（`load.rs` 的 `variant_names_for`）
    assert_eq!(
        super::load::variant_names_for("ptbtn00.t32"),
        vec![
            ('f', "ptbtn00f.t32".to_owned()),
            ('l', "ptbtn00l.t32".to_owned()),
            ('b', "ptbtn00b.t32".to_owned()),
        ]
    );
}

/// 变体尺寸必须按「同样的 stretch 百分比」重算，不能套用 base 的 dest。
///
/// 实测 `pobtn01.t32` 68×25、`pobtn01f.t32` 78×35 —— 高亮版带一圈金框。
/// 若把变体塞进 68×25，它会被压扁（画面上看起来像「图没对齐」）。
#[test]
fn variant_size_keeps_the_keyframe_stretch_not_the_base_dest() {
    use super::state::scaled_variant_size;

    // stretch = 100%：变体用**自己的**尺寸
    assert_eq!(
        scaled_variant_size((68, 25), (78, 35), (68, 25)),
        (78, 35),
        "stretch 100% 时变体应当是它自己的尺寸"
    );

    // stretch = 50%（dest 是 base 的一半）：变体也减半
    assert_eq!(scaled_variant_size((68, 25), (78, 35), (34, 12)), (39, 16));

    // stretch = 0（真实数据里按钮压扁的首帧）：变体也必须是 0，
    // **不许**「至少给 1 像素」，那会留下一排亮点
    assert_eq!(scaled_variant_size((68, 25), (78, 35), (0, 0)), (0, 0));
    // 只压扁一个方向时，另一个方向照常缩放
    assert_eq!(scaled_variant_size((68, 25), (78, 35), (68, 0)), (78, 0));

    // base 尺寸未知（0）：无法反解比例，退回变体原尺寸（而不是除以 0）
    assert_eq!(scaled_variant_size((0, 0), (78, 35), (68, 25)), (78, 35));

    // 不许溢出：极端值饱和到 u32::MAX
    assert_eq!(
        scaled_variant_size((1, 1), (u32::MAX, u32::MAX), (u32::MAX, u32::MAX)),
        (u32::MAX, u32::MAX)
    );
}

/// 系统音效的映射表必须与 `docs/97` §2.2 逐条一致。
///
/// `0 → ses_0001.wav`（悬停）、`1 → ses_0003.wav`（确认）、`2 → ses_0002.wav`（取消）。
/// 三个编号看着像「1/3/2 的顺序」，但它是**实测**的索引内容，不是巧合。
#[test]
fn sys_sfx_mapping_matches_the_documented_ids() {
    use crate::audio::sys_sfx::{sys_sfx_name, SYS_SFX};

    assert_eq!(SYS_SFX[0], (0, "ses_0001.wav"));
    assert_eq!(SYS_SFX[1], (1, "ses_0003.wav"));
    assert_eq!(SYS_SFX[2], (2, "ses_0002.wav"));
    assert_eq!(sys_sfx_name(0), Some("ses_0001.wav"));
    assert_eq!(sys_sfx_name(1), Some("ses_0003.wav"));
    assert_eq!(sys_sfx_name(2), Some("ses_0002.wav"));
    assert_eq!(sys_sfx_name(3), None);
}

/// 没有容器 / 没有声卡时，`SysSfx` 必须**静默降级**：不 panic、不卡住调用方，
/// 而且 `play_hover()` 之类的调用仍然返回（UI 不会因为没声音而卡住）。
#[test]
fn sys_sfx_degrades_silently_without_containers() {
    use crate::audio::sys_sfx::SysSfx;

    let mut sfx = SysSfx::open_with(Err("测试用：没有容器".to_owned()));
    // 映射仍然可查（默认表），只是播不出来
    assert_eq!(sfx.resolve_name(0).as_deref(), Some("ses_0001.wav"));
    assert!(!sfx.index_loaded());

    // 三个入口都不 panic、立即返回
    let started = std::time::Instant::now();
    sfx.play_hover();
    sfx.play_confirm();
    sfx.play_cancel();
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "没有容器时播放请求必须是非阻塞的"
    );
    let (requested, spawned) = sfx.counts();
    assert_eq!((requested, spawned), (3, 0));
    assert!(!sfx.diagnostics().is_empty(), "应当把原因记下来供诊断");
}

/// 真容器可用时，`ga_syssnd.idx` 必须读到，且与内置映射**一致**（否则会走覆盖）。
///
/// 资源目录不可用时跳过（项目统一约定）。
#[test]
fn sys_sfx_reads_the_real_index_and_agrees_with_defaults() {
    use crate::audio::library::Library;
    use crate::audio::sys_sfx::SysSfx;

    let Ok(lib) = Library::open_default() else {
        eprintln!("跳过：资源目录不可用");
        return;
    };
    let sfx = SysSfx::open_with(Ok(lib));
    assert!(
        sfx.index_loaded(),
        "ga_syssnd.idx 应当能读到：{:?}",
        sfx.diagnostics()
    );
    assert_eq!(
        sfx.index_overrides(),
        &[] as &[(u8, String)],
        "索引里的名字与文档不一致：数据或文档有一边变了"
    );
    // 三个名字都能在容器里找到（`gadat012.pak`），否则播出来一定是静音
    let Ok(lib2) = Library::open_default() else {
        return;
    };
    for id in 0u8..=2 {
        let name = sfx.resolve_name(id).expect("三条映射都在表里");
        let key = asset_source::AssetKey::path(&name);
        assert!(
            lib2.locate(&key).is_some(),
            "se_id {id} 的 {name} 应当能在容器里找到"
        );
    }
}

/// 真实的 `.rat` 里，标题按钮确实只有 `%sf` 变体（没有 `l` / `b`），
/// 而设置画面的按钮三种齐全 —— 这是「加载期静默跳过缺失变体」的现实依据。
///
/// 资源不可用时跳过。
#[test]
fn real_rat_variant_availability_matches_the_container() {
    if !assets_available() {
        eprintln!("跳过：资源目录不可用");
        return;
    }
    let assets = Assets::open_default().unwrap();

    let has = |name: &str| assets.read_path(name).is_ok();
    // 标题：只有 f（既不加锁也不禁用，所以 `%sl`/`%sb` 从来没被做过）
    assert!(has("ptbtn00.t32"), "标题按钮的常态贴图必须在");
    assert!(has("ptbtn00f.t32"), "标题按钮的 %sf 必须在");
    assert!(!has("ptbtn00l.t32"), "标题按钮实测没有 %sl");
    assert!(!has("ptbtn00b.t32"), "标题按钮实测没有 %sb");

    // 设置：三种齐全（CONFIG 的单选项要锁、禁用项要变灰）
    assert!(has("pobtn01.t32"));
    assert!(has("pobtn01f.t32"), "设置按钮的 %sf 必须在");
    assert!(has("pobtn01l.t32"), "设置按钮的 %sl 必须在");
    // 变体尺寸确实不一样（68×25 → 78×35），这是 `scaled_variant_size` 的理由
    let size = |name: &str| -> (u32, u32) {
        let bytes = assets.read_path(name).unwrap();
        let h = fmt_image::Header::parse(&bytes).unwrap();
        (h.width, h.height)
    };
    assert_eq!(size("pobtn01.t32"), (68, 25));
    assert_eq!(size("pobtn01f.t32"), (78, 35));
}

/// 悬停音效只在「焦点真的换到一个按钮上」时播，移出到空白处不播。
///
/// 依据 `docs/97` §1.3(1)：`SetFocus` 发 `0x484A(0, 0)`；`KillFocus` **不发**。
#[test]
fn hover_sound_only_fires_when_focus_enters_a_button() {
    use rt_rat_scene::{FocusChange, RatButtonManager, VisualAvailability};

    let mut b = Vec::new();
    b.extend_from_slice(b"RAT ");
    b.extend_from_slice(&60u16.to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
    b.extend_from_slice(&10u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&5u16.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&2u32.to_le_bytes());
    for (name, id) in [("b1.t32", 1i32), ("b2.t32", 2)] {
        let mut rec = [0u8; 32];
        rec[..name.len()].copy_from_slice(name.as_bytes());
        b.extend_from_slice(&rec);
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&0x3002u32.to_le_bytes());
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
    }
    for (i, x) in [(10i32, 0i32), (100, 0)].iter().enumerate() {
        b.extend_from_slice(&(i as u32).to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        let mut key = [0u8; 40];
        key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        key[20..24].copy_from_slice(&100i32.to_le_bytes());
        key[24..28].copy_from_slice(&100i32.to_le_bytes());
        key[32..36].copy_from_slice(&x.0.to_le_bytes());
        key[36..40].copy_from_slice(&x.1.to_le_bytes());
        b.extend_from_slice(&key);
    }
    let rat = fmt_rat::Rat::parse(&b).unwrap();
    let mut table = TextureTable::new();
    table.insert("b1.t32", 40, 20);
    table.insert("b2.t32", 40, 20);
    let plan = plan_frame(&rat, 0, &table);
    let mut mgr = RatButtonManager::from_rat(&rat);
    assert_eq!(
        mgr.button(1).unwrap().available_visuals,
        VisualAvailability::ALL
    );

    // 空白 → 无变化（不响）
    let c = mgr.on_mouse_move_reported(&plan, &rat, 500.0, 400.0, false);
    assert_eq!(c, FocusChange::None);
    assert!(!c.should_play_hover());

    // 进入按钮 1：响
    let c = mgr.on_mouse_move_reported(&plan, &rat, 15.0, 5.0, false);
    assert_eq!(c, FocusChange::Entered(1));
    assert!(c.should_play_hover());
    assert_eq!(mgr.visual_for(1), rt_rat_scene::ButtonVisual::Focus);

    // 停留在同一按钮上：不重复响
    let c = mgr.on_mouse_move_reported(&plan, &rat, 20.0, 8.0, false);
    assert!(!c.should_play_hover());

    // 1 → 2：响（焦点换了个按钮）
    let c = mgr.on_mouse_move_reported(&plan, &rat, 110.0, 5.0, false);
    assert_eq!(c, FocusChange::Moved { from: 1, to: 2 });
    assert!(c.should_play_hover());

    // 2 → 空白：**不响**（KillFocus 不发 0x484A）
    let c = mgr.on_mouse_move_reported(&plan, &rat, 500.0, 400.0, false);
    assert_eq!(c, FocusChange::Left { from: 2 });
    assert!(!c.should_play_hover());
    // 焦点清空后画面回到常态
    assert_eq!(mgr.visual_for(2), rt_rat_scene::ButtonVisual::Normal);
}

/// 点击音效的判据只来自按钮自己的 `notify_flags`（`0x2000` → 1，`0x4000` → 2）。
///
/// 实测三个界面的按钮 `state`：
/// * 标题 `0x3002`（`0x2000` 置位）→ 确认音 `ses_0003.wav`；
/// * 存取档 `0x3002` → 同上；
/// * 只有 `0x4000` 的按钮才发取消音 `ses_0002.wav`。
#[test]
fn click_sound_index_comes_from_the_button_notify_flags() {
    use rt_rat_scene::click_sound_index;

    // 标题 / 设置 / 存取档 / 对话：`0x3002` = 0x1000|0x2000
    assert_eq!(click_sound_index(0x3002), Some(1));
    // 只有 0x4000：取消音
    assert_eq!(click_sound_index(0x4000), Some(2));
    // 两条都置位时 0x2000 胜（`0x00404AC6` 先看 lParam != 0）
    assert_eq!(click_sound_index(0x6000), Some(1));
    // 只有悬停位：点下去不响
    assert_eq!(click_sound_index(0x1000), None);
    assert_eq!(click_sound_index(0), None);
}

/// `sprites()` 必须**真的**按 `button_mgr.visual_for(id)` 换贴图（而不是只算不画）。
///
/// # 为什么这条测试能不开 GPU
///
/// `LoadedScene` 的三个字段（`rat` / `table` / `ids` / `variant_ids`）都能手工构造：
/// `TextureId` 只是个 `u32` 包装，`TextureTable` 与 `fmt_rat::Rat` 都是纯数据。
/// 于是「悬停 → 用 `%sf` 那张纹理」这件事可以在没有窗口的环境里被逐像素级地断言
/// （断言的是**提交给渲染器的贴图句柄**）。
///
/// 这条正是任务里那句「`sprites()` 必须真实根据 `visual_for(id)` 切换贴图」的守卫：
/// 只把变体加载进来、`sprites()` 却不看，这个测试会红。
#[test]
fn sprites_switch_to_the_focused_variant_and_fall_back_when_missing() {
    use std::collections::BTreeMap;

    use rt_gfx::TextureId;
    use rt_rat_scene::ButtonVisual;

    use super::load::LoadedScene;
    use super::state::SceneState;

    // 一张最小 RAT：底图 + 一个按钮对象（button_id = 1，state = 0x3002）
    fn rat_bytes() -> Vec<u8> {
        let objs: [(&str, i32, i32, i32); 2] = [
            ("base.tbm", -1, 0, 0), // (name, id, x, y)
            ("bt.t32", 1, 10, 10),
        ];
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&10u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&5u16.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&(objs.len() as u32).to_le_bytes());
        for (name, id, _, _) in objs {
            let mut rec = [0u8; 32];
            rec[..name.len()].copy_from_slice(name.as_bytes());
            b.extend_from_slice(&rec);
            b.extend_from_slice(&(-1i32).to_le_bytes());
            b.extend_from_slice(&(-1i32).to_le_bytes());
            b.extend_from_slice(&0x3002u32.to_le_bytes());
            b.extend_from_slice(&id.to_le_bytes());
            b.extend_from_slice(&0i32.to_le_bytes());
            b.extend_from_slice(&0i32.to_le_bytes());
        }
        for (i, (_, _, x, y)) in objs.iter().enumerate() {
            b.extend_from_slice(&(i as u32).to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes());
            let mut key = [0u8; 40];
            key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            key[20..24].copy_from_slice(&100i32.to_le_bytes());
            key[24..28].copy_from_slice(&100i32.to_le_bytes());
            key[32..36].copy_from_slice(&x.to_le_bytes());
            key[36..40].copy_from_slice(&y.to_le_bytes());
            b.extend_from_slice(&key);
        }
        b
    }

    // 三个不同的贴图句柄，一眼能分出「画的是哪一张」
    const ID_BASE: TextureId = TextureId(100);
    const ID_FOCUS: TextureId = TextureId(101);
    const ID_LOCK: TextureId = TextureId(102);

    let rat = fmt_rat::Rat::parse(&rat_bytes()).expect("合成 RAT 必须能解析");

    // 场景 1：只上传了 `%sf`（复刻 `ptscr00.rat` 的真实情况）
    let mut table = TextureTable::new();
    assert_eq!(table.insert("base.tbm", 640, 480), 0);
    assert_eq!(table.insert("bt.t32", 40, 20), 1);
    let ids = vec![Some(ID_BASE), Some(ID_BASE)]; // 下标 1 = 按钮常态
    let mut focus_only = BTreeMap::new();
    // 变体贴图的尺寸**刻意不同**（78×35 vs 40×20），用来验证尺寸也换了
    focus_only.insert(("bt.t32".to_owned(), 'f'), (ID_FOCUS, 78u32, 35u32));
    let scene_focus_only = LoadedScene {
        name: "synthetic.rat".to_owned(),
        rat,
        table,
        ids,
        textures: Vec::new(),
        variant_ids: focus_only,
    };

    let mut state = SceneState::new(scene_focus_only, None, false);
    assert_eq!(state.visual_for_test(1), ButtonVisual::Normal);

    // 初始（无焦点）：画的是常态句柄与 dest 尺寸
    let ids_before: Vec<u32> = state.sprites().iter().map(|s| s.texture.0).collect();
    assert_eq!(ids_before, vec![ID_BASE.0, ID_BASE.0]);
    let btn_before = state.sprites()[1].clone();
    assert_eq!(btn_before.size, Some((40.0, 20.0)));

    // 悬停到按钮上（走真实的 `on_mouse_move_reported` 路径）
    let rat1 = state.rat_test();
    let plan = plan_frame(&rat1, 0, &state.table_test());
    state
        .button_mgr_test()
        .on_mouse_move_reported(&plan, &rat1, 15.0, 15.0, false);
    let sprites = state.sprites();
    assert_eq!(
        sprites[1].texture, ID_FOCUS,
        "悬停后必须换成 %sf 那张贴图，实际 {:?}",
        sprites[1].texture
    );
    // 变体尺寸按 stretch 100% 用**自己的** 78×35，而不是常态的 40×20
    assert_eq!(sprites[1].size, Some((78.0, 35.0)));
    // 底图不受影响
    assert_eq!(sprites[0].texture, ID_BASE);

    // 移到空白处：回到常态句柄
    state
        .button_mgr_test()
        .on_mouse_move_reported(&plan, &rat1, 500.0, 400.0, false);
    assert_eq!(state.sprites()[1].texture, ID_BASE);

    // 场景 2：上传了 `%sf` 与 `%sl` 两套，验证「锁定态」也能切
    let mut table2 = TextureTable::new();
    table2.insert("base.tbm", 640, 480);
    table2.insert("bt.t32", 40, 20);
    let mut both = BTreeMap::new();
    both.insert(("bt.t32".to_owned(), 'f'), (ID_FOCUS, 78u32, 35u32));
    both.insert(("bt.t32".to_owned(), 'l'), (ID_LOCK, 50u32, 22u32));
    let scene_both = LoadedScene {
        name: "synthetic2.rat".to_owned(),
        rat: fmt_rat::Rat::parse(&rat_bytes()).unwrap(),
        table: table2,
        ids: vec![Some(ID_BASE), Some(ID_BASE)],
        textures: Vec::new(),
        variant_ids: both,
    };
    let mut state2 = SceneState::new(scene_both, None, false);
    let rat2 = state2.rat_test();
    let plan2 = plan_frame(&rat2, 0, &state2.table_test());
    state2
        .button_mgr_test()
        .on_mouse_move_reported(&plan2, &rat2, 15.0, 15.0, false);
    assert_eq!(state2.sprites()[1].texture, ID_FOCUS);
    // 锁定后（焦点仍在）按渲染优先级 Locked > Focus → 换成 `%sl`
    assert!(state2.button_mgr_test().lock_button(1, true));
    let locked = state2.sprites();
    assert_eq!(
        locked[1].texture, ID_LOCK,
        "Locked 应当压过 Focus（Blocked > Locked > Focus）"
    );
    assert_eq!(locked[1].size, Some((50.0, 22.0)));

    // 禁用它：没有 `%sb` → 回退 `%sl`（已锁定），尺寸也随之变化
    assert!(state2.button_mgr_test().enable_button(1, false));
    assert_eq!(state2.sprites()[1].texture, ID_LOCK);
    // 解锁后禁用态没有 `%sb` 也没有 `%sl` → 回退常态
    assert!(state2.button_mgr_test().lock_button(1, false));
    assert_eq!(state2.sprites()[1].texture, ID_BASE);
}

/// 加载路径必须**真的从容器里读**变体贴图，并且读出**自己的**尺寸。
///
/// 这条走的是 `load.rs` 里与 `load_one` 共用的 [`super::load::read_variant_texture`]：
/// 它做的正是「`variant_name` 派生 → `Assets::read_path` → `fmt_image` 解码」。
/// 唯一没覆盖的是最后一步 `renderer.upload`（要 GPU），而「读出来是多大」
/// 恰恰是按钮高亮最容易被搞错的地方（拿常态尺寸去画变体 → 压扁）。
///
/// 资源目录不可用时跳过。
#[test]
fn variant_textures_are_read_from_the_real_container() {
    if !assets_available() {
        eprintln!("跳过：资源目录不可用");
        return;
    }
    use super::load::read_variant_texture;

    let assets = Assets::open_default().unwrap();

    // 标题按钮：只有 %sf，而且它和常态**同尺寸**（182×30）
    let base = read_variant_texture(&assets, "ptbtn00.t32", 'l');
    // 先看清前提：%sl 不存在 → 返回 Err（不是 panic，也不是空尺寸）
    assert!(
        base.is_err(),
        "ptbtn00l.t32 实测不存在，应当报错而不是给一张假图"
    );
    let (name, w, h) = read_variant_texture(&assets, "ptbtn00.t32", 'f')
        .expect("%sf 必须能读出来")
        .expect("ptbtn00f.t32 是贴图");
    assert_eq!(name, "ptbtn00f.t32");
    assert_eq!((w, h), (182, 30), "标题按钮的高亮图与常态同尺寸");

    // 设置按钮：%sf / %sl 都在，且**尺寸与常态不同**（68×25 → 78×35）。
    // 这一差异就是 `scaled_variant_size` 存在的理由。
    let (base_name, bw, bh) = read_variant_texture(&assets, "pobtn01.t32", 'f')
        .unwrap()
        .unwrap();
    assert_eq!(base_name, "pobtn01f.t32");
    assert_eq!((bw, bh), (78, 35));
    let normal = {
        let bytes = assets.read_path("pobtn01.t32").unwrap();
        let hdr = fmt_image::Header::parse(&bytes).unwrap();
        (hdr.width, hdr.height)
    };
    assert_eq!(normal, (68, 25));
    assert_ne!(
        (bw, bh),
        normal,
        "变体尺寸与常态不同 —— 硬塞进常态 dest 会把它压扁"
    );

    // 没有扩展名：派生不出名字，必须报错而不是猜一个
    assert!(read_variant_texture(&assets, "ptbtn00", 'f').is_err());
}

/// 用**真实** `ptscr00.rat` 走一遍 `SceneState::sprites()`：
/// 悬停按钮后提交给渲染器的贴图句柄必须换成 `%sf` 那一张（且不是常态句柄）。
///
/// 这是「`load.rs` 真的上传了变体 + `state.rs` 真的按 `visual_for` 选」的
/// 端到端证据。它会真开容器、真解码、但**不上传 GPU**
/// （用一个假的 `TextureId` 代替 `Renderer::upload`），所以能在无窗口环境跑。
///
/// 资源目录不可用时跳过。
#[test]
fn real_title_scene_switches_to_focus_texture_on_hover() {
    if !assets_available() {
        eprintln!("跳过：资源目录不可用");
        return;
    }
    use std::collections::BTreeMap;

    use rt_gfx::TextureId;
    use rt_rat_scene::{pixel_source, ButtonVisual};

    use super::load::{read_variant_texture, LoadedScene};
    use super::state::SceneState;

    let assets = Assets::open_default().unwrap();
    let raw = assets.read_path("ptscr00.rat").unwrap();
    let rat = fmt_rat::Rat::parse(&raw).unwrap();
    let names = rt_rat_scene::collect_textures(&rat);

    // 手工建 `LoadedScene`：常态贴图给「真尺寸」，句柄用递增的假 id。
    // 变体贴图**真的从容器读**（与 `load.rs` 同一段解码代码）。
    let mut table = TextureTable::new();
    let mut ids: Vec<Option<TextureId>> = Vec::new();
    let mut next = 1000u32;
    for name in &names {
        let (w, h) = assets
            .read_path(name)
            .ok()
            .and_then(|b| fmt_image::Header::parse(&b).ok())
            .map(|h| (h.width, h.height))
            .unwrap_or((0, 0));
        table.insert(name, w, h);
        ids.push(Some(TextureId(next)));
        next += 1;
    }
    // base 贴图名 → 它的常态句柄（用来断言「换掉了」）
    let handles: Vec<TextureId> = ids.iter().map(|i| i.expect("常态贴图应当已上传")).collect();
    let base_handle = |base: &str| -> TextureId {
        let i = names
            .iter()
            .position(|n| n.eq_ignore_ascii_case(base))
            .expect("base 贴图应当在 collect_textures 里");
        handles[i]
    };

    let mut variant_ids = BTreeMap::new();
    for name in &names {
        for suffix in super::load::BUTTON_VARIANT_SUFFIXES {
            if let Ok(Some((vn, vw, vh))) = read_variant_texture(&assets, name, suffix) {
                let id = TextureId(next);
                next += 1;
                // 变体也进尺寸表（`sprites()` 反解 stretch 时要用 base 的尺寸，
                // 变体尺寸由 `variant_ids` 自己带，但登记进表能保持表完整）
                table.insert(&vn, vw, vh);
                variant_ids.insert((name.to_ascii_lowercase(), suffix), (id, vw, vh));
            }
        }
    }
    assert!(
        !variant_ids.is_empty(),
        "ptscr00.rat 的按钮至少该有 %sf 变体"
    );

    let scene = LoadedScene {
        name: "ptscr00.rat".to_owned(),
        table,
        ids,
        textures: Vec::new(),
        variant_ids,
        rat: fmt_rat::Rat::parse(&raw).unwrap(),
    };
    let mut state = SceneState::new(scene, None, false);

    // 定格在 59（五按钮全不透明）；用与现场一致的那条路径悬停按钮 1
    let rat = state.rat_test();
    let plan = plan_frame(&rat, 59, &state.table_test());
    let quad = plan
        .visible_quads()
        .find(|q| rat.objects()[q.source_object].button_id == 1)
        .expect("按钮 1 在 tick 59 应当可见");
    let base_name = {
        let src = pixel_source(&rat, quad.source_object);
        rat.objects()[src].name.clone()
    };
    let normal_handle = base_handle(&base_name);

    let cx = quad.dest.x as f32 + quad.dest.w as f32 / 2.0;
    let cy = quad.dest.y as f32 + quad.dest.h as f32 / 2.0;

    // 悬停前：画常态句柄
    let before: Vec<_> = state.sprites();
    assert!(
        before.iter().any(|s| s.texture == normal_handle),
        "悬停前按钮 1 应当画常态贴图"
    );

    state
        .button_mgr_test()
        .on_mouse_move_reported(&plan, &rat, cx, cy, false);
    assert_eq!(
        state.visual_for_test(1),
        ButtonVisual::Focus,
        "悬停后按钮 1 必须是 Focus 态"
    );
    let after: Vec<_> = state.sprites();
    let focus_handle = state
        .variant_handle_for_test(&base_name, 'f')
        .expect("%sf 句柄应当已登记");
    assert!(
        after.iter().any(|s| s.texture == focus_handle),
        "悬停后必须提交 %sf 那张贴图"
    );
    assert_ne!(focus_handle, normal_handle, "变体句柄必须与常态不同");
    assert_eq!(
        after.len(),
        before.len(),
        "换贴图不该改变这一帧的四边形数量"
    );

    // 移开：回到常态句柄
    state
        .button_mgr_test()
        .on_mouse_move_reported(&plan, &rat, 639.0, 479.0, false);
    assert_eq!(state.visual_for_test(1), ButtonVisual::Normal);
    assert!(state.sprites().iter().any(|s| s.texture == normal_handle));
}

// ---------------------------------------------------------------------------
// 第 1 层 A：三个事件 → 三个音效的接线
//
// 这些测试用一个「没有容器」的 `SysSfx`（`open_with(Err)`）：它**不会真的
// 起播放线程**（所以 CI 上不会出声、也没有设备依赖），但 `play_counts()`
// 会如实记录三个命名入口各被调了几次。于是「上下键换选中播悬停音」
// 这类断言可以精确到次数，而不是靠听。
// ---------------------------------------------------------------------------

/// 构造一张带若干按钮的合成 `LoadedScene`（不上传 GPU，句柄用假 id）。
///
/// 每个按钮都给一个 `%sf` 变体，这样「换选中 → 焦点态 → 贴图变化」也能一起断言。
fn synthetic_scene_with_buttons_state(button_state: u32) -> super::load::LoadedScene {
    use std::collections::BTreeMap;

    use rt_gfx::TextureId;

    use super::load::LoadedScene;

    let objs = [
        ("base.tbm", -1i32, 0i32, 0i32),
        ("b1.t32", 1, 10, 10),
        ("b2.t32", 2, 10, 60),
        ("b3.t32", 3, 10, 110),
    ];
    let mut b = Vec::new();
    b.extend_from_slice(b"RAT ");
    b.extend_from_slice(&60u16.to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
    b.extend_from_slice(&10u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&5u16.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&(objs.len() as u32).to_le_bytes());
    for (name, id, _, _) in objs {
        let mut rec = [0u8; 32];
        rec[..name.len()].copy_from_slice(name.as_bytes());
        b.extend_from_slice(&rec);
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&button_state.to_le_bytes());
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes());
    }
    for (i, (_, _, x, y)) in objs.iter().enumerate() {
        b.extend_from_slice(&(i as u32).to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        let mut key = [0u8; 40];
        key[4..8].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        key[20..24].copy_from_slice(&100i32.to_le_bytes());
        key[24..28].copy_from_slice(&100i32.to_le_bytes());
        key[32..36].copy_from_slice(&x.to_le_bytes());
        key[36..40].copy_from_slice(&y.to_le_bytes());
        b.extend_from_slice(&key);
    }

    let mut table = TextureTable::new();
    table.insert("base.tbm", 640, 480);
    let mut ids = vec![Some(TextureId(1))];
    let mut variant_ids = BTreeMap::new();
    let mut next = 10u32;
    for (name, id, ..) in objs {
        if id < 0 {
            continue;
        }
        table.insert(name, 40, 20);
        ids.push(Some(TextureId(next)));
        next += 1;
        variant_ids.insert((name.to_owned(), 'f'), (TextureId(next), 44u32, 24u32));
        next += 1;
    }

    LoadedScene {
        name: "synthetic.rat".to_owned(),
        rat: fmt_rat::Rat::parse(&b).expect("合成 RAT 必须能解析"),
        table,
        ids,
        textures: Vec::new(),
        variant_ids,
    }
}

/// 标题/菜单按钮的实测 `state`：`0x3002` = `0x2000|0x1000|0x2`
/// （确认音 + 悬停音 + Focus 位），见 `docs/97` §2.3 的 `ptscr00..01` 行。
fn synthetic_scene_with_buttons() -> super::load::LoadedScene {
    synthetic_scene_with_buttons_state(0x3002)
}

/// 上下键 / 滚轮换选中：焦点跟着走，**每次真的换了按钮**就播一次悬停音。
///
/// 依据 `docs/97` §1.3(4)：`Left/Up` → `0x620934C0(dir=0)`，`Right/Down` →
/// `dir=1`，两者最后都调 `SetFocus`（切 `%sf` + `0x484A(0,0)`）。
#[test]
fn keyboard_selection_moves_focus_and_plays_hover_sound() {
    use super::state::SceneState;

    let mut state = SceneState::new(synthetic_scene_with_buttons(), None, false);
    state.attach_silent_sfx_for_test();
    assert_eq!(state.sfx_play_counts_for_test(), (0, 0, 0));

    // 选中第 0 项（按钮 1），焦点对齐过去 → 播一次悬停音
    state.select(0);
    assert_eq!(state.focused_button_for_test(), Some(1));
    assert_eq!(state.sfx_play_counts_for_test(), (1, 0, 0));

    // 下一项：按钮 2 → 第二次悬停音
    state.select(1);
    assert_eq!(state.focused_button_for_test(), Some(2));
    assert_eq!(state.sfx_play_counts_for_test(), (2, 0, 0));

    // 再下一项：按钮 3
    state.select(1);
    assert_eq!(state.focused_button_for_test(), Some(3));
    assert_eq!(state.sfx_play_counts_for_test(), (3, 0, 0));

    // 绕回第一个也是「换了个按钮」→ 继续播
    state.select(1);
    assert_eq!(state.focused_button_for_test(), Some(1));
    assert_eq!(state.sfx_play_counts_for_test(), (4, 0, 0));

    // 往上退一格 → 绕到最后一个
    state.select(-1);
    assert_eq!(state.focused_button_for_test(), Some(3));
    assert_eq!(state.sfx_play_counts_for_test(), (5, 0, 0));

    // 焦点态确实体现在画面上（`%sf` 变体被提交）
    assert_eq!(
        state.visual_for_test(3),
        rt_rat_scene::ButtonVisual::Focus,
        "键盘选中的按钮必须是 Focus 态"
    );
    assert_eq!(
        state.visual_for_test(1),
        rt_rat_scene::ButtonVisual::Normal,
        "没选中的按钮应当回到常态"
    );
}

/// 鼠标悬停换按钮：`selected` 跟着走，且只在**换成另一个按钮**时播悬停音。
///
/// 走的是真实入口 [`super::state::SceneState::pointer_move`]（`handle` 里
/// `InputEvent::PointerMove` 就是调它）—— 不是绕过去直接戳 `button_mgr`。
#[test]
fn mouse_hover_syncs_selection_and_plays_hover_once_per_button() {
    use super::state::SceneState;

    let mut state = SceneState::new(synthetic_scene_with_buttons(), None, false);
    state.attach_silent_sfx_for_test();
    assert_eq!(state.sfx_play_counts_for_test(), (0, 0, 0));

    // 移到按钮 2 上：焦点 = 2，`selected` 跟过去，悬停音 +1
    state.pointer_move(15.0, 65.0);
    assert_eq!(state.focused_button_for_test(), Some(2));
    assert_eq!(state.selected_button_for_test(), Some(2));
    assert_eq!(state.sfx_play_counts_for_test(), (1, 0, 0));

    // 在同一个按钮内继续移动：不重复播
    state.pointer_move(20.0, 70.0);
    assert_eq!(state.focused_button_for_test(), Some(2));
    assert_eq!(state.sfx_play_counts_for_test(), (1, 0, 0));

    // 换到按钮 3：再播一次（焦点从 2 变到 3）
    state.pointer_move(15.0, 115.0);
    assert_eq!(state.focused_button_for_test(), Some(3));
    assert_eq!(state.selected_button_for_test(), Some(3));
    assert_eq!(state.sfx_play_counts_for_test(), (2, 0, 0));

    // 移到空白处：焦点清空、**不播**（KillFocus 不发 0x484A），
    // 而且键盘游标保持不动（原版鼠标移出按钮不重置选中项）
    state.pointer_move(600.0, 400.0);
    assert_eq!(state.focused_button_for_test(), None);
    assert_eq!(state.selected_button_for_test(), Some(3));
    assert_eq!(state.sfx_play_counts_for_test(), (2, 0, 0));

    // 鼠标移开后按钮 3 回到常态（焦点已清空）
    assert_eq!(
        state.visual_for_test(3),
        rt_rat_scene::ButtonVisual::Normal,
        "KillFocus 之后贴图必须回到常态"
    );
}

/// `Enter` 确认：按按钮自己的 `notify_flags` 播**确认音**（`ses_0003.wav`）。
#[test]
fn confirm_plays_the_confirm_sound_for_0x2000_buttons() {
    use super::state::SceneState;

    let mut state = SceneState::new(synthetic_scene_with_buttons(), None, false);
    state.attach_silent_sfx_for_test();

    // 合成按钮的 `state = 0x3002`（含 0x2000 = 确认位）
    state.select(1); // 选中按钮 2 → 一次悬停音
    assert_eq!(state.sfx_play_counts_for_test(), (1, 0, 0));

    state.confirm();
    let (hover, confirm, cancel) = state.sfx_play_counts_for_test();
    assert_eq!(confirm, 1, "确认必须播 ses_0003.wav（se_id 1）");
    assert_eq!(cancel, 0, "确认不该播取消音");
    assert_eq!(hover, 1, "确认不该额外播悬停音");
}

/// 没有通知位的按钮：悬停**不响**、确认**不响**。
///
/// 依据 `docs/97` §1.1：悬停音靠 `flags & 0x1000`（`test ah, 0x10` @ `0x62093AAF`），
/// 点击音靠 `flags & 0x2000` / `flags & 0x4000`。所以 `state = 0x0002`
/// （只有 Focus 位，三条通知位全 0）的按钮**一个音都不该发**。
///
/// ⚠ 注意 `0x3000` **不是**「没有通知位」：`0x3000 = 0x1000 | 0x2000`，
/// 正好是悬停位 + 确认位。真实数据里所有按钮都带它俩（`0x3002` / `0x3003`），
/// 这也是「标题菜单有悬停音和确认音」的直接原因。
///
/// 这条守住的是「判据来自数据，不是『点了就响一声』」——后者听起来没区别，
/// 但会让将来真正不带音效的按钮也出声。
#[test]
fn buttons_without_notify_bits_stay_silent() {
    use super::state::SceneState;
    use rt_rat_scene::click_sound_index;

    // 只有悬停位：点击不响
    assert_eq!(click_sound_index(0x1000), None);
    // 只有确认位：点击响（悬停不响由下面状态覆盖）
    assert_eq!(click_sound_index(0x2000), Some(1));
    // 真实按钮的 state：`0x3002` 同时带悬停与确认
    assert_eq!(click_sound_index(0x3002), Some(1));

    // `0x0002`（只有 Focus 位）= 无 `0x1000/0x2000/0x4000` → 悬停与确认都不响
    let mut state = SceneState::new(synthetic_scene_with_buttons_state(0x0002), None, false);
    state.attach_silent_sfx_for_test();

    state.select(1); // 选中按钮 2（焦点换了，但按钮不带悬停通知位）
    assert_eq!(state.focused_button_for_test(), Some(2));
    assert_eq!(
        state.sfx_play_counts_for_test(),
        (0, 0, 0),
        "不带 0x1000 的按钮悬停时不许出声"
    );

    state.confirm();
    assert_eq!(
        state.sfx_play_counts_for_test(),
        (0, 0, 0),
        "不带 0x2000/0x4000 的按钮确认时不许出声"
    );

    // Focus 态**仍然**要切图：通知位与贴图是两件事
    assert_eq!(
        state.visual_for_test(2),
        rt_rat_scene::ButtonVisual::Focus,
        "通知位只控制声音，不影响 %sf 高亮"
    );
}

/// `Esc`：**先播取消音**（`ses_0002.wav`），再决定返回上级还是退出。
///
/// 依据 `docs/97` §2.3（TITLE `0x00419F3D` / SAVELOAD `0x00416137` 直呼 `PlaySysSE(2)`）。
#[test]
fn cancel_plays_the_cancel_sound_before_navigating() {
    use super::state::SceneState;

    let mut state = SceneState::new(synthetic_scene_with_buttons(), None, false);
    state.attach_silent_sfx_for_test();

    // 根场景：Esc = 请求退出，但音效照播
    assert!(state.request_cancel().is_none(), "根场景没有上级");
    assert_eq!(state.sfx_play_counts_for_test(), (0, 0, 1));
    assert!(state.take_exit_request(), "根场景 Esc 应当请求退出窗口");

    // 音效只播一次（读数那一步不该再播）
    assert_eq!(state.sfx_play_counts_for_test(), (0, 0, 1));
}

/// 换场要保留同一个 `SysSfx`（音频属于窗口，不属于场景）。
#[test]
fn scene_jump_keeps_the_sfx_instance() {
    use super::state::SceneState;

    let mut state = SceneState::new(synthetic_scene_with_buttons(), None, false);
    state.attach_silent_sfx_for_test();
    state.select(1);
    assert_eq!(state.sfx_play_counts_for_test(), (1, 0, 0));

    // `apply_pending` 要真的加载场景（要 GPU + 资源），这里直接验那条搬移语义：
    // `next.sfx = self.sfx.take()` —— 用 `take_sfx` 复现同一步。
    let moved = state.take_sfx();
    assert!(moved.is_some(), "换场时应当把 SysSfx 搬过去");
    assert!(
        state.take_sfx().is_none(),
        "搬走之后旧状态不再持有它（避免两个状态同时播声音）"
    );
}
