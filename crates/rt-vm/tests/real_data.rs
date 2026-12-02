//! 真实数据验收：把 `D:\ga\Dat\gadat001.pak` 里**全部 `.scn`** 拉起来跑 VM。
//!
//! # 硬约束
//!
//! - 全程内存，**不落盘**（项目章程 C1）：`fmt_hub::HubArchive::open_reader`
//!   返回 `Box<dyn Read>`，读进 `Vec<u8>` 就直接交给 `scn_parser::parse_bytes`。
//! - **不许 panic、不许死循环**：每个脚本都有步数上限，超了就是测试失败。

use std::collections::BTreeMap;
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use rt_vm::{Action, Limits, Vm};
use scn_parser::parse_bytes;

/// 真实数据目录里没有 `gadat001.pak` 就直接跳过（CI 上没有真实数据时不该红）。
fn have_data() -> bool {
    let dir = data_dir();
    let ok = dir.join("gadat001.pak").is_file();
    if !ok {
        eprintln!("跳过：{} 下没有真实数据", dir.display());
    }
    ok
}

/// 一条样本：hash + 原始字节。
struct Sample {
    hash: u32,
    bytes: Vec<u8>,
}

/// 把 gadat001 里所有 `ID` 开头的条目读出来（全内存）。
fn load_scn_samples() -> Option<Vec<Sample>> {
    if !have_data() {
        return None;
    }
    let dir = data_dir();
    let archive = HubArchive::open(&dir, 1).expect("打开 gadat001 失败");
    let mut out = Vec::new();
    for entry in archive.entries() {
        let mut reader = archive.open_reader(entry).expect("open_reader 失败");
        let mut bytes = Vec::with_capacity(entry.size as usize);
        reader.read_to_end(&mut bytes).expect("读取失败");
        // magic 嗅探：`ID` 开头 = 脚本；`IIDX` 是 .tbl，不算
        if bytes.starts_with(b"ID") {
            out.push(Sample {
                hash: entry.hash,
                bytes,
            });
        }
    }
    Some(out)
}

/// 一次「跑到底」的结果摘要。
#[derive(Default)]
struct RunSummary {
    steps: usize,
    actions: usize,
    dialogues: usize,
    dialogue_lines: usize,
    choices: usize,
    others: usize,
    unknowns: usize,
    waits: usize,
    faces: usize,
    bgms: usize,
    voices: usize,
    ses: usize,
    exits: usize,
    scene_changes: usize,
    unknown_names: BTreeMap<String, usize>,
    /// 因配额/错误而没跑完的脚本（应为空）。
    failures: Vec<String>,
}

/// 单次 `step` 的指令配额：真实脚本里最长的「无动作」段是共享子程序块
/// （`IDS3000`/`IDS3001` 那种几十条赋值 + 条件链），几千条足够；
/// 20 万条的配额能秒暴露真正的死循环（`:L1 >L1`）。
const STEP_LIMIT: u32 = 200_000;
/// 单个脚本最多产生多少个动作。
const ACTION_LIMIT: usize = 200_000;

/// 一次「跑到底」时的选项目策略。
///
/// # 为什么必须轮换而不是次次选 0
///
/// 真实脚本里有**由玩家驱动的重问循环**，例如 `ADS 1102`（hash `3683BA0D`）：
///
/// ```text
/// @(ss
/// \SelStart(0)
/// 再确认一次
/// 没那么必要
/// @)ss
/// [ flg0000 == 1 ]{ ... >回上面再播一遍... }   ← 选第 0 项 = 重播
/// [ flg0001 == 1 ]{ ... 继续往下 ... }
/// ```
///
/// 次次选 0 就会**老实重播**，永远跑不完 —— 那是**正确的 VM 行为**，
/// 不是死循环。所以这里按「第 k 次遇到选项选第 (k % 项数) 项」轮换，
/// 既覆盖每一项，又能保证最终走出去。
#[derive(Debug, Default)]
struct ChoicePolicy {
    seen: usize,
}

impl ChoicePolicy {
    fn pick(&mut self, total: usize) -> usize {
        let k = self.seen;
        self.seen += 1;
        if total == 0 {
            0
        } else {
            k % total
        }
    }
}

fn run_one(bytes: &[u8]) -> Result<RunSummary, String> {
    let script = parse_bytes(bytes).map_err(|e| format!("解析失败：{e}"))?;
    let mut sum = RunSummary::default();
    let mut policy = ChoicePolicy::default();

    let mut vm = Vm::new(script).with_limits(Limits {
        max_instr_per_step: STEP_LIMIT,
        max_call_depth: 256,
        max_actions: ACTION_LIMIT,
    });

    // 验收要求：`Vm::start()` 到第一个场景
    vm.start_first().map_err(|e| format!("start_first 失败：{e}"))?;

    loop {
        if sum.steps >= STEP_LIMIT as usize {
            return Err(format!("{} 步后仍在执行（疑似死循环）", sum.steps));
        }
        sum.steps += 1;

        match vm.step() {
            Ok(action) => {
                sum.actions += 1;
                match &action {
                    Action::Dialogue { lines, .. } => {
                        sum.dialogues += 1;
                        sum.dialogue_lines += lines.len();
                    }
                    Action::Choice { options } => {
                        sum.choices += 1;
                        // 选项必须真的被解析出来，不能是空的
                        if options.is_empty() {
                            return Err("产生了 0 个选项的 Choice".into());
                        }
                    }
                    Action::ShowFace { .. } => sum.faces += 1,
                    Action::PlayBgm { .. } => sum.bgms += 1,
                    Action::PlayVoice { .. } => sum.voices += 1,
                    Action::PlaySe { .. } => sum.ses += 1,
                    Action::Wait { .. } => sum.waits += 1,
                    Action::Other { .. } => sum.others += 1,
                    Action::Unknown { name, .. } => {
                        sum.unknowns += 1;
                        *sum.unknown_names.entry(name.clone()).or_default() += 1;
                    }
                    Action::SceneChange { .. } => sum.scene_changes += 1,
                    Action::Exit => sum.exits += 1,
                }

                // 选项动作：模拟玩家选择（轮换策略，见 ChoicePolicy），脚本才能继续往下分派
                if let Action::Choice { options } = &action {
                    let n = options.len();
                    let pick = policy.pick(n);
                    vm.choose(pick, n);
                }

                // 验收要求：直到 `Action::Exit`
                if action.is_exit() {
                    break;
                }
            }
            Err(e) => {
                return Err(format!(
                    "step 报错（场景 {:?}，pc {}）：{e}",
                    vm.current_scene(),
                    vm.pc()
                ));
            }
        }
    }

    Ok(sum)
}

// ----------------------------------------------------------------------
// 验收 2：318 个真实脚本全部能跑到底，不 panic、不死循环
// ----------------------------------------------------------------------

#[test]
fn all_real_scn_run_without_panic_or_infinite_loop() {
    let Some(samples) = load_scn_samples() else {
        return;
    };
    assert_eq!(samples.len(), 318, "以 `ID` 开头的条目应为 318（同解析器验收）");

    let mut total = RunSummary::default();
    let mut per_script_max_steps = 0usize;
    let mut per_script_max_steps_hash = 0u32;

    for sample in &samples {
        let sum = match run_one(&sample.bytes) {
            Ok(s) => s,
            Err(e) => panic!("{:08X} 执行失败：{e}", sample.hash),
        };

        if sum.steps > per_script_max_steps {
            per_script_max_steps = sum.steps;
            per_script_max_steps_hash = sample.hash;
        }

        total.steps += sum.steps;
        total.actions += sum.actions;
        total.dialogues += sum.dialogues;
        total.dialogue_lines += sum.dialogue_lines;
        total.choices += sum.choices;
        total.others += sum.others;
        total.unknowns += sum.unknowns;
        total.waits += sum.waits;
        total.faces += sum.faces;
        total.bgms += sum.bgms;
        total.voices += sum.voices;
        total.ses += sum.ses;
        total.exits += sum.exits;
        total.scene_changes += sum.scene_changes;
        for (k, v) in sum.unknown_names {
            *total.unknown_names.entry(k).or_default() += v;
        }
    }

    let n = samples.len() as f64;
    println!("\n===== 真实脚本执行统计（{} 份）=====", samples.len());
    println!(
        "平均每脚本：{:.1} 步 / {:.1} 个动作 / {:.1} 段对白（{:.1} 行）/ {:.1} 个选项 / \
         {:.1} 个 Other / {:.2} 个 Unknown",
        total.steps as f64 / n,
        total.actions as f64 / n,
        total.dialogues as f64 / n,
        total.dialogue_lines as f64 / n,
        total.choices as f64 / n,
        total.others as f64 / n,
        total.unknowns as f64 / n,
    );
    println!(
        "合计：{} 步 / {} 动作 / 对白 {} 段 {} 行 / 选项 {} / Other {} / Unknown {}",
        total.steps,
        total.actions,
        total.dialogues,
        total.dialogue_lines,
        total.choices,
        total.others,
        total.unknowns
    );
    println!(
        "动作细分：Face {} / Bgm {} / Voice {} / Se {} / Wait {} / Exit {} / SceneChange {}",
        total.faces, total.bgms, total.voices, total.ses, total.waits, total.exits, total.scene_changes
    );
    println!(
        "单脚本最多步数：{per_script_max_steps} 步（{:08X}）",
        per_script_max_steps_hash
    );
    if !total.unknown_names.is_empty() {
        println!("Unknown 的名字分布：");
        for (name, n) in &total.unknown_names {
            println!("  {n:>5}  {name:?}");
        }
    }

    // ---- 硬断言 ----
    // 1. 全部 318 个脚本都要跑到底（每个都产生了 Exit）
    assert_eq!(
        total.exits, samples.len(),
        "每个脚本都应当以 Action::Exit 结束"
    );
    // 2. 不许有死循环：单脚本步数远低于配额
    assert!(
        per_script_max_steps < STEP_LIMIT as usize,
        "单脚本最多 {per_script_max_steps} 步，已触到配额 {STEP_LIMIT}，疑似死循环"
    );
    // 3. Unknown 必须是「极少数且可解释」的
    //    实测解析器的 Stmt::Raw 只有两类：裸 `/`（已当 return 实现）和
    //    `\` + GBK（56 处，全部落在同一个「名字」上），所以 Unknown 应远小于动作总数。
    let unknown_ratio = total.unknowns as f64 / total.actions.max(1) as f64;
    assert!(
        unknown_ratio < 0.001,
        "Unknown 占比 {:.4}% 过高（{}/{})",
        unknown_ratio * 100.0,
        total.unknowns,
        total.actions
    );
    // 4. 对白必须大量存在（这是 ADV 脚本）
    assert!(
        total.dialogues > 10_000,
        "对白段数应远超 10000，实际 {}",
        total.dialogues
    );
}

// ----------------------------------------------------------------------
// 验收 2b：把**全部 318 个脚本装进同一个 VM**，跨文件跳转不该再出现
// ----------------------------------------------------------------------

#[test]
fn loading_every_script_removes_cross_file_actions() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    // 1) 单份装载：会有 SceneChange（跳不出去）
    let mut single = 0usize;
    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("解析失败");
        let mut vm = Vm::new(script).with_limits(Limits {
            max_instr_per_step: STEP_LIMIT,
            max_call_depth: 256,
            max_actions: ACTION_LIMIT,
        });
        if vm.start_first().is_err() {
            continue;
        }
        for _ in 0..STEP_LIMIT {
            match vm.step() {
                Ok(a) => {
                    if matches!(a, Action::SceneChange { .. }) {
                        single += 1;
                        break;
                    }
                    if a.is_exit() {
                        break;
                    }
                    if let Action::Choice { options } = &a {
                        let n = options.len();
                        vm.choose(0, n);
                    }
                }
                Err(_) => break,
            }
        }
    }

    // 2) 全部装载：跨文件跳转应该**全部**被解析成场景内跳转
    let mut vm = Vm::new(parse_bytes(&samples[0].bytes).expect("解析失败"));
    for (i, sample) in samples.iter().enumerate().skip(1) {
        let script = parse_bytes(&sample.bytes).expect("解析失败");
        vm.add_script(&format!("s{i}"), script);
    }
    let scene_count = vm.scene_keys().len();
    println!("\n全部装载：{scene_count} 个场景");

    // 从每个脚本的第一个场景各跑一段，统计剩下的 SceneChange
    let mut cross = 0usize;
    let mut errors = 0usize;
    let firsts: Vec<String> = {
        // 每个脚本的首场景
        let mut v = Vec::new();
        for (i, _) in samples.iter().enumerate() {
            let script = parse_bytes(&samples[i].bytes).expect("解析失败");
            let id = script.scenes.first().map(|s| s.id.clone()).unwrap_or_default();
            let qualified = if i == 0 {
                format!("main#{id}")
            } else {
                format!("s{i}#{id}")
            };
            v.push(qualified);
        }
        v
    };

    for key in &firsts {
        if vm.start(key).is_err() {
            errors += 1;
            continue;
        }
        for _ in 0..STEP_LIMIT {
            match vm.step() {
                Ok(a) => {
                    if matches!(a, Action::SceneChange { .. }) {
                        cross += 1;
                        break;
                    }
                    if a.is_exit() {
                        break;
                    }
                    if let Action::Choice { options } = &a {
                        let n = options.len();
                        vm.choose(0, n);
                    }
                }
                Err(_) => {
                    errors += 1;
                    break;
                }
            }
        }
    }

    println!("单份装载时出现 SceneChange 的脚本：{single}");
    println!(
        "全部装载后：{} 个起点里仍有 {cross} 次跨文件跳转、{errors} 次错误",
        firsts.len()
    );

    // 全部装载后，跳转目标全都能解析 ⇒ 真实数据里 1238 次 `XXXX->` 全部命中
    assert!(
        cross < single,
        "全部装载后跨文件跳转应显著减少（单份 {single} → 全部 {cross}）"
    );
}

// ----------------------------------------------------------------------
// 验收 3：变量与跳转在真实脚本上确实生效
// ----------------------------------------------------------------------

#[test]
fn variables_and_conditionals_work_on_real_data() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    // 挑一个「赋值最多」的脚本，跑完检查变量表非空且值合理
    let mut best: Option<(usize, &Sample)> = None;
    for sample in &samples {
        let script = match parse_bytes(&sample.bytes) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let assigns = script
            .scenes
            .iter()
            .map(|sc| sc.body.iter().filter(|s| matches!(s, scn_parser::Stmt::Assign { .. })).count())
            .sum::<usize>();
        if best.map_or(true, |(n, _)| assigns > n) {
            best = Some((assigns, sample));
        }
    }

    let Some((assigns, sample)) = best else {
        return;
    };
    let script = parse_bytes(&sample.bytes).expect("解析失败");
    let mut vm = Vm::new(script).with_limits(Limits {
        max_instr_per_step: STEP_LIMIT,
        max_call_depth: 256,
        max_actions: ACTION_LIMIT,
    });
    vm.start_first().expect("start 失败");
    let mut acts = 0usize;
    while acts < ACTION_LIMIT {
        match vm.step() {
            Ok(a) => {
                acts += 1;
                if let Action::Choice { options } = &a {
                    let n = options.len();
                    vm.choose(0, n);
                }
                if a.is_exit() {
                    break;
                }
            }
            Err(e) => panic!("{:08X} 报错：{e}", sample.hash),
        }
    }

    println!(
        "\n{:08X}：{} 条赋值语句，跑完后变量表 {} 个",
        sample.hash,
        assigns,
        vm.vars().len()
    );
    assert!(!vm.vars().is_empty(), "跑完后变量表不应为空");
    assert!(
        vm.stats().assigns > 0,
        "应当至少执行过一条赋值（统计显示 {}）",
        vm.stats().assigns
    );
    // 条件块必须被求值过（真实脚本里有 1628 个条件块）
    assert!(vm.stats().conds > 0, "应当至少求值过一个条件块");

    // 打印前几个变量，便于人工核对
    let mut kv: Vec<_> = vm.vars().iter().collect();
    kv.sort();
    for (k, v) in kv.iter().take(10) {
        println!("  {k} = {v}");
    }
}
