//! 诊断输出：本模式的主要排错手段。
//!
//! 职责：`JumpReport`（一次按钮跳转的结果 + 打印）与 `report_scene`
//! （加载结果、贴图状态、这一帧的四边形构成）。只打印，不改任何状态。

use rt_gfx::{SCREEN_HEIGHT, SCREEN_WIDTH};
use rt_rat_scene::plan_frame;

use super::anim::rest_tick_for;
use super::label::label_for;
use super::load::LoadedScene;
use super::DEFAULT_SCENE;

/// 一次按钮跳转的诊断结果，纯为了打印得清楚。
pub(super) struct JumpReport {
    /// 按下的 `buttonID`
    pub(super) button_id: i32,
    /// 目标场景类型的名字（`config`）
    pub(super) kind: &'static str,
    /// 目标场景类型的编号（14）
    pub(super) kind_id: u32,
    /// 若是 dialog，显示哪个变体（`exit`）
    pub(super) variant: Option<&'static str>,
    /// 解析失败时的原因
    pub(super) error: Option<String>,
    /// 解析成功时的 `.rat` 条目名
    pub(super) entry: Option<String>,
}

impl JumpReport {
    /// 打成多行，让「按了什么 → 该去哪 → 资源是什么」一眼能对。
    pub(super) fn print(&self) {
        let variant = match self.variant {
            Some(v) => format!("（变体 {v}）"),
            None => String::new(),
        };
        println!(
            "按钮 {} → 场景 {}（{}）{}",
            self.button_id, self.kind, self.kind_id, variant
        );
        match (&self.entry, &self.error) {
            (Some(entry), _) => println!("            → 资源 {entry}"),
            (None, Some(e)) => {
                println!("            → 资源未确定：{e}");
                println!("              （路由表里这条还没查清，不猜资源名）");
            }
            (None, None) => println!("            → 资源未确定"),
        }
    }
}

/// 打印加载结果与这一帧的画面构成。
///
/// 这段输出是本模式的主要诊断手段：`.rat` 出问题时（少按钮 / 黑屏 / 错位）
/// 九成能在「哪张贴图没尺寸」「这一帧几个四边形可见」上直接看出来。
pub(super) fn report_scene(scene: &LoadedScene, forced_tick: Option<u32>, play: bool) {
    let rat = &scene.rat;
    println!(
        "场景 {} 已解析：{} 个对象，{} tick，{} fps，fade_in={} fade_out={}，end_tick={}",
        scene.name,
        rat.num_objects(),
        rat.frame,
        rat.fps,
        rat.fade_in,
        rat.fade_out,
        rat.end_tick()
    );

    let uploaded = scene.textures.iter().filter(|t| t.uploaded).count();
    let non_texture = scene
        .textures
        .iter()
        .filter(|t| !t.uploaded && t.problem.is_none())
        .count();
    let broken = scene
        .textures
        .iter()
        .filter(|t| t.problem.is_some())
        .count();
    println!(
        "贴图 {} 张：已上传 {uploaded}，非贴图 {non_texture}，失败 {broken}",
        scene.textures.len()
    );
    for t in &scene.textures {
        match (&t.problem, t.uploaded) {
            (Some(why), _) => println!("  {:<13} ⚠ 失败：{why}", t.name),
            (None, false) => println!("  {:<13} — 不是贴图（.prm/.tan 是特效参数，正常）", t.name),
            (None, true) => println!("  {:<13} {}x{}", t.name, t.size.0, t.size.1),
        }
    }
    if scene.table.unknown_size_count() > 0 {
        println!(
            "  尺寸未知 {} 张 —— 它们对应的四边形面积是 0，会被标成不可见",
            scene.table.unknown_size_count()
        );
    }

    let rest = match forced_tick {
        Some(t) => t,
        None => rest_tick_for(&scene.name, rat, &scene.table),
    };
    let plan = plan_frame(rat, rest, &scene.table);
    let visible = plan.visible_quads().count();
    let mode = if forced_tick.is_some() {
        "（--tick 钉死）"
    } else if play {
        "（--play 从 0 推进到这里停住）"
    } else {
        "（定格：开窗即此画面）"
    };
    println!(
        "t={rest} 这一帧：{} 个四边形可见 / 共 {} 个{mode}",
        visible,
        plan.quads.len()
    );
    // 逐个四边形打一行：能看到「谁在最上面」和每个的 alpha，出问题时最好用
    for q in &plan.quads {
        let name = rat
            .objects()
            .get(q.source_object)
            .map(|o| o.name.as_str())
            .unwrap_or("?");
        println!(
            "  [{}] obj{:<2} {:<13} ({:>4},{:>3}) {:>3}x{:<3} alpha={:>3} {}",
            q.texture,
            q.source_object,
            name,
            q.dest.x,
            q.dest.y,
            q.dest.w,
            q.dest.h,
            q.alpha,
            if q.visible { "" } else { "← 不画" }
        );
    }

    let buttons: Vec<String> = rat
        .objects()
        .iter()
        .filter(|o| o.button_id >= 1)
        .map(|o| {
            format!(
                "{}={}",
                o.button_id,
                label_for(&scene.name, o.button_id, &o.name)
            )
        })
        .collect();
    if buttons.is_empty() {
        println!("按钮：无");
    } else {
        println!("按钮 {} 个：{}", buttons.len(), buttons.join("  "));
    }

    println!();
    let variants = scene.variant_ids.len();
    println!(
        "按钮四态变体贴图：{} 张（%sf/%sl/%sb，容器里没有的已静默跳过）{}",
        variants,
        if variants == 0 {
            "   ← ⚠ 一张都没有：悬停不会换图"
        } else {
            ""
        }
    );
    println!("  ↑ ↓ / ← →    移动选中项（换 %sf 高亮贴图 + 播悬停音效）");
    println!("  回车         确认当前选中项（按 notify_flags 播 ses_0003/wav）");
    println!("  滚轮         同 ↑ ↓");
    println!("  Esc          返回上级 / 退出（先播 ses_0002.wav）");
    println!("  关窗按钮     退出");
    if !play && forced_tick.is_none() {
        println!();
        println!("  画面已定格在 t={rest}（完整菜单）。淡入中的样子：加 --play，");
        println!("  或用 --tick N 钉在某一时刻（例如 --tick 25）。");
    }
    if !scene.name.eq_ignore_ascii_case(DEFAULT_SCENE) {
        println!();
        println!("  提示：任意场景没有「公认定格时刻」，默认停在最后一 tick。");
        println!("        淡入中的画面可以用 --tick N 看，例如 --tick 25。");
    }
    println!();
    println!("开窗 {SCREEN_WIDTH}x{SCREEN_HEIGHT}…（Esc 退出）");
}
