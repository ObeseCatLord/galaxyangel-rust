//! `--debug router <场景名>`：不开窗，查「某个场景会用到哪个资源、那个资源真的在吗」。
//!
//! # 与 `--debug route N` 的区别
//!
//! | 命令 | 入参 | 回答的问题 |
//! |---|---|---|
//! | `--debug route N` | 标题菜单**按钮号**（1..5）| 「按第 N 个按钮会去哪」|
//! | `--debug router NAME` | **场景名**（`load` / `appendix` …）| 「这个场景的路由定下来了吗、资源在吗」|
//!
//! 两者共用 [`crate::modes::router`] 的同一条解析链，区别只在入口怎么定位场景：
//! 按钮号要先经 `title_button_target` 查表才知道是哪个场景，
//! 而场景名是直接给的。所以查「`load` 到底有没有路由」只能用后者 ——
//! 按钮 2 的路由一旦是 `None`，前者只会打印「未确定」，问不出更多。
//!
//! # 为什么输出里必须有「状态」这一项
//!
//! 只打印路径的话，「规则写错了」和「规则对了但资源缺失」看起来一模一样
//! （都是一个字符串）。所以本命令额外去资源层查一次**解压后大小** ——
//! 有大小 = 规则指的文件真的存在，这对「规则对不对」是可判定的证据。
//!
//! 见 `docs/85`：`Load` 那条路由长期被标成「证据不足」，而它一直是对的。
//! 如果早有这条命令，缺口会早被发现。

use std::process::ExitCode;

use super::{scan, DebugCmd};
use crate::modes::router::{self, SceneKind, SCENE_KIND_TABLE};

/// 解析 `--debug router NAME`。
pub(super) fn parse(args: &[String]) -> Result<DebugCmd, String> {
    let positional = scan("router", args, &[], &[], 1)?;
    let Some(raw) = positional.first() else {
        return Err(format!(
            "--debug router 需要一个场景名（{}）",
            known_names()
        ));
    };
    // 解析失败立刻报错，理由同 `--route`：打错场景名若静默走兜底，
    // 会打印一条看似正常的输出，让人以为那个场景有路由。
    match SceneKind::from_entry_name(raw) {
        Some(kind) => Ok(DebugCmd::Router(kind)),
        None => Err(format!(
            "--debug router 不认识的场景名 {raw:?}（可用：{}）",
            known_names()
        )),
    }
}

/// 全部可用的场景名，用来拼错误提示。
fn known_names() -> String {
    let mut names: Vec<&str> = SCENE_KIND_TABLE.iter().map(|(_, n, _)| *n).collect();
    names.sort_unstable();
    names.join(" / ")
}

/// 执行：打印场景、规则、资源路径、存在性。
pub(super) fn run(kind: SceneKind) -> ExitCode {
    println!("场景：{}（type {}）", kind.entry_name(), kind.id());

    // dialog 需要变体才有路由。它是唯一「同一个场景有 6 张不同的图」的情况，
    // 6 个变体对应 6 种不同的确认语义，猜错就是弹错框。
    // 所以这里**不**替用户选一个，而是如实报告「需要变体」。
    if kind == SceneKind::Dialog {
        println!("  路线：该场景需要 dialog 变体（0..5），本命令暂不支持");
        println!("  状态：⚠ 无法判定（缺变体）");
        return ExitCode::FAILURE;
    }

    let probe = router::probe(router::SceneRequest::plain(kind), None);

    // ── 规则 ──
    match probe.rule {
        Some(rule) => {
            // 只打印「去 ga_base.tbl 的哪个段/键取子表」，**不**猜子表叫什么名字。
            //
            // 一开始这里写了一张 `base_key → 子表文件名` 的对照表，为了日志好看。
            // 那是个错误：子表名是**数据**（`ga_base.tbl` 里就写着 `SAVELOAD =
            // dat\gadat000.pak+…`），把它复制进代码等于多一个会过期的
            // 真相来源 —— 换了资源包就打印错的表名，而真正的解析仍然走数据。
            // `no_hardcoded_resources` 那条测试正是拦这个的。
            let via = match rule.table {
                Some(t) => format!(
                    "ga_base.tbl : {} : {} → {} 的子表 : {} : {}",
                    t.base_section, t.base_key, t.base_key, rule.section, rule.key
                ),
                None => format!("ga_base.tbl : {} : {}", rule.section, rule.key),
            };
            println!("  路线：{via}");
        }
        None => println!("  路线：⚠ 未确定（rule_for 返回 None，这张表还没查清）"),
    }

    // ── 路径 ──
    //
    // 这里只需要「能不能拿到路径」这个布尔，路径本身由 `probe.existence()`
    // 自己从 `probe.path` 里取，不用传进去。
    if let Err(e) = &probe.path {
        println!("  资源：⚠ 解析失败 —— {e}");
        println!("  状态：❌ 无法判定（没有路径可查）");
        // 「路由未确定」是已知空缺，不算失败；「表里查不到」是数据/代码
        // 不一致，要用失败码区分。这条与 `--debug route` 的取向一致。
        return match e {
            router::RouteError::NoRule(_) | router::RouteError::MissingDialogVariant => {
                ExitCode::SUCCESS
            }
            _ => ExitCode::FAILURE,
        };
    }
    if let Ok(p) = &probe.path {
        println!("  资源：{p}");
    }

    // ── 状态（本命令存在的理由）──
    match probe.existence() {
        Some(router::Existence::Present { pak, size }) => {
            match pak {
                Some(p) => println!("  状态：✅ 存在（{p}，{size} 字节）"),
                None => println!("  状态：✅ 存在（磁盘文件，{size} 字节）"),
            }
            ExitCode::SUCCESS
        }
        Some(router::Existence::Missing) => {
            println!("  状态：❌ 表里写了，但容器里没有这个条目");
            ExitCode::FAILURE
        }
        None => {
            println!("  状态：⚠ 无法判定（资源目录打不开）");
            ExitCode::FAILURE
        }
    }
}
