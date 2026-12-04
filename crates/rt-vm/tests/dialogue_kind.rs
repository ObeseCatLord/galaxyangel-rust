//! 对白块**类型码**透传的回归测试（`docs/73`）。
//!
//! # 它拦的是什么
//!
//! `docs/01` §3.0.1 事故表的**同类问题**：字段在链路上被静默丢弃。
//!
//! 具体历史：`scn-parser` 正确解析出 `@0`/`@1` 三种块头，
//! `Instr::Dialogue` 也保留了整个 block，但 `Action::Dialogue` **没有类型码字段** ——
//! 于是渲染层完全无法区分块类型，全库 **29 次 `@0`（旁白）被当成 `@1` 排版**。
//!
//! 这类错误的危险在于：**画面看起来是对的**（字都出来了），
//! 只是版式不符合原版，而且**没有任何测试会红**。
//!
//! # 判据设计
//!
//! 不写「`kind` 必须等于 xxx」那种把猜测固化成契约的断言。
//! 只断言两件**已由数据核实**的事：
//!
//! 1. `@1(` 块透传后 `kind == "1"` —— 普通台词是绝对多数（17717 次），
//!    如果这条错了，说明整条链路都没通。
//! 2. 全库 `kind` 的取值**只有 `"0"` 和 `"1"` 两种**。
//!    这同时是「没漏大小写变体」的检查（`docs/01` 第 10 类事故：
//!    我们曾因只匹配大写而漏掉 91 次 `\exit`）。

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

use fmt_hub::HubArchive;
use rt_vm::{Action, Vm};

/// 数据目录。
fn data_dir() -> PathBuf {
    PathBuf::from(r"D:\ga\Dat")
}

fn have_data() -> bool {
    let d = data_dir();
    if !d.join("gadat001.pak").is_file() {
        eprintln!("跳过：找不到 {:?}（真实数据测试需要原版资源）", d);
        return false;
    }
    true
}

/// `@1(` 块的 `kind` 必须是 `"1"`。
///
/// 用最小脚本断言，不依赖真实数据 —— 这条测试在任何环境都能跑。
#[test]
fn ordinary_dialogue_block_reports_kind_one() {
    let script = "IDS0001:{\r\n@1(\r\n你好。\r\n@@)\r\n\\Exit(0)\r\n}/\r\n";
    let parsed = scn_parser::parse(script).expect("脚本应能解析");
    let mut vm = Vm::new(parsed);
    vm.start_first().expect("应能进入第一个场景");

    let action = vm.step().expect("应产出第一句对白");
    let Action::Dialogue { kind, lines, .. } = action else {
        panic!("第一句应为 Dialogue，实际是 {action:?}");
    };
    assert_eq!(kind, "1", "`@1(` 块的 kind 应为 \"1\"，实际 {kind:?}");
    assert_eq!(lines, vec!["你好。".to_string()]);
}

/// `@0(` 块的 `kind` 必须是 `"0"`。
///
/// 这条钉死的是：`@0` 不会因为「看起来像普通台词」就被改写成 `"1"`。
#[test]
fn narration_block_reports_kind_zero() {
    let script = "IDS0001:{\r\n@0(\r\n第一段。\r\n第二段。\r\n@@)\r\n\\Exit(0)\r\n}/\r\n";
    let parsed = scn_parser::parse(script).expect("脚本应能解析");
    let mut vm = Vm::new(parsed);
    vm.start_first().expect("应能进入第一个场景");

    let action = vm.step().expect("应产出旁白块");
    let Action::Dialogue { kind, lines, .. } = action else {
        panic!("应为 Dialogue，实际是 {action:?}");
    };
    assert_eq!(kind, "0", "`@0(` 块的 kind 应为 \"0\"，实际 {kind:?}");
    assert_eq!(
        lines,
        vec!["第一段。".to_string(), "第二段。".to_string()],
        "非空行顺序必须不变"
    );
}

/// ★ **块头只能是数字** —— 这条记录的是解析器的**接受范围**，不是猜测。
///
/// # 为什么要单独钉这一条
///
/// 我最初想写「`kind` 不能被大小写改写」的测试（`docs/01` 第 10 类事故），
/// 于是构造了 `@ab(` 作为输入，结果**测试红了** ——
/// 但红的原因不是大小写，而是 `@ab(` 根本不比对白块：
///
/// ```text
/// Action::Unknown { name: "@ab(", args: [] }
/// ```
///
/// 查 `crates/scn-parser/src/parser.rs:348` 的 `is_dialogue_open`：
///
/// ```rust
/// fn is_dialogue_open(t: &str) -> bool {
///     let Some(rest) = t.strip_prefix('@') else { return false };
///     let Some(num) = rest.strip_suffix('(') else { return false };
///     !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit())
/// }
/// ```
///
/// ⇒ **只接受 `@` + 纯数字 + `(`**。所以 `kind` 在现有语法下**不可能含字母**，
/// 「大小写改写」这个担忧在这里**不成立**。
///
/// 这条测试把这个事实固定下来：如果将来解析器放宽了块头规则，
/// 这条测试会红，提醒我们重新考虑 `kind` 的取值域。
///
/// （这也是一个诚实的记录：我原本设想的变异验证不适用，
/// 我没有硬凑一个能绿的测试，而是写清楚为什么它不该存在。）
#[test]
fn non_numeric_block_header_is_not_treated_as_dialogue() {
    let script = "IDS0001:{\r\n@ab(\r\n测试。\r\n@@)\r\n\\Exit(0)\r\n}/\r\n";
    let parsed = scn_parser::parse(script).expect("脚本应能解析");
    let mut vm = Vm::new(parsed);
    vm.start_first().expect("应能进入第一个场景");

    let action = vm.step().expect("应产出动作");
    // 非数字块头不会被当成对白 —— 它会落到 Unknown。
    //
    // 这不是缺陷：全库实测 `@` 只有 `@0(` / `@1(` / `@(ss` 三种
    // （`docs/73`），前两种是数字，第三种走 `ChoiceBlock`。
    // 所以「非数字块头 → Unknown」是**符合数据的保守行为**。
    match action {
        Action::Unknown { name, .. } => {
            assert_eq!(
                name, "@ab(",
                "Unknown 应保留原始块头文本（诊断用）"
            );
        }
        Action::Dialogue { kind, .. } => {
            panic!(
                "`@ab(` 不应被当对白块（解析器只接受 @+数字+( ），\
                 实际 kinds={kind:?}。\n\
                 若这是有意的放宽，请先查清 `@ab` 类块型的含义（docs/73）"
            );
        }
        other => panic!("应为 Unknown，实际是 {other:?}"),
    }
}

/// 全库真实脚本：统计 `kind` 取值，断言**只有 `"0"` 和 `"1"`**。
///
/// 这是对 `docs/73` 那条数据的**机械化复核**：
/// 「全库 `@` 只有三种形态：`@1(` 17717 / `@(ss` 253 / `@0(` 29」。
/// `@(ss` 走 `ChoiceBlock` 不经 `Dialogue`，所以这里应当只看到 `"0"`/`"1"`。
///
/// ⚠ 关键：**如果将来出现第三种 `kind`，测试会红** ——
/// 那正是我们想要的：说明发现了新的块型，必须去查它是什么。
#[test]
fn real_data_only_has_kind_zero_and_one() {
    if !have_data() {
        return;
    }
    let dir = data_dir();
    let archive = HubArchive::open(&dir, 1).expect("打开 gadat001 失败");

    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_dialogues = 0usize;
    let mut scanned = 0usize;

    for entry in archive.entries() {
        let Ok(mut reader) = archive.open_reader(entry) else {
            continue;
        };
        let mut bytes = Vec::with_capacity(entry.size as usize);
        if reader.read_to_end(&mut bytes).is_err() {
            continue;
        }
        // 脚本以 `ID` 开头（`IDS`/`ID0`…）；`IIDX` 是配置表，跳过。
        if !bytes.starts_with(b"ID") || bytes.starts_with(b"IIDX") {
            continue;
        }
        // `.scn` 是 Latin-1 字节流，解析器按 1 字节 = 1 char 处理。
        let text: String = bytes.iter().map(|&b| b as char).collect();
        scan_one(&text, &mut kinds, &mut total_dialogues);
        scanned += 1;
    }

    eprintln!(
        "扫描 {scanned} 个脚本，对白块 {total_dialogues} 个，kind 分布：{kinds:?}"
    );

    assert!(
        total_dialogues > 0,
        "一个对白块都没解析出来，说明扫描链路断了（scanned={scanned}）"
    );

    // ★ 核心断言：只有 "0" 和 "1"
    let unexpected: Vec<&String> = kinds.keys().filter(|k| *k != "0" && *k != "1").collect();
    assert!(
        unexpected.is_empty(),
        "发现未预期的块类型码 {unexpected:?}。\n\
         全库实测应只有 \"0\"(旁白) 和 \"1\"(普通台词)；\
         \"ss\"(选项) 走 ChoiceBlock 不经 Dialogue。\n\
         完整分布：{kinds:?}\n\
         如果有新的块型，先查清它是什么（docs/73），再更新这里 —— \
         **不要为了让测试变绿就把它加进白名单**。"
    );

    // `@1` 必须远多于 `@0`（实测 17717 : 29 ≈ 611:1）
    let one = kinds.get("1").copied().unwrap_or(0);
    let zero = kinds.get("0").copied().unwrap_or(0);
    assert!(
        one > zero,
        "`@1`({one}) 应当多于 `@0`({zero})。\n\
         如果比例反了，可能是把块头解析错了（比如把行首的 `0` 当成块型）。"
    );
}

/// 解析一个脚本，把 `Action::Dialogue` 的 `kind` 记进映射。
fn scan_one(text: &str, kinds: &mut BTreeMap<String, usize>, total: &mut usize) {
    let Ok(parsed) = scn_parser::parse(text) else {
        return;
    };
    let mut vm = Vm::new(parsed);
    if vm.start_first().is_err() {
        return;
    }
    for _ in 0..2000 {
        match vm.step() {
            Ok(Action::Dialogue { kind, .. }) => {
                *kinds.entry(kind).or_default() += 1;
                *total += 1;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
}
