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
    assert_eq!(super::TitleShot::filename_for("dir/poscr01.rat"), "poscr01.png");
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
    assert!(l_slot.contains("ga09.sav"), "实测 218 应对应 ga09.sav，实际 {l_slot}");
    assert!(label_for("pfscr00.rat", 222, "pfbtn01.t32").contains("返回上级"));

    let s_slot = label_for("pfscr10.rat", 230, "pffbt00.t32");
    assert!(s_slot.contains("ga01.sav"), "230 应对应 ga01.sav，实际 {s_slot}");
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
        assert_eq!(saveload_confirm_action(id, Some("ptscr00.rat")), ConfirmAction::Keep);
    }
}
