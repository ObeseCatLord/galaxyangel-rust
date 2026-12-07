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
use rt_vm::{Action, Limits, Vm, VmError};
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
    /// `step()` 调用次数（= 产生的动作数）。
    steps: usize,
    /// VM 实际执行的指令条数（`vm.stats().instr`）。
    instr: usize,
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
    /// `\SeStateChg` 次数。与 `ses` 分开统计：它只清槽状态、不出声。
    se_state_changes: usize,
    exits: usize,
    /// 「VM 跑完了」的次数（[`Action::Finished`] 哨兵，**不是** `\Exit` 指令）。
    ///
    /// 与 `exits` 分开统计是必须的：`\Exit(n)` 不终止脚本（`docs/78` §4），
    /// 把两者混成一个计数器，就再也看不出「到底有没有脚本真的走到 `\Exit`」。
    finished: usize,
    scene_changes: usize,
    /// `\SceneChg`（演出指令，**不是**跨文件跳转）次数。
    scene_chgs: usize,
    /// `\gFade` 次数。
    fades: usize,
    /// `\gCut` 次数。
    cuts: usize,
    /// `\gFlash` 次数。
    flashes: usize,
    /// `\gShakeStart` / `\gShakeOff` 次数。
    shake_starts: usize,
    shake_offs: usize,
    unknown_names: BTreeMap<String, usize>,
    /// 因「当前状态走不出去」而停下的原因说明。
    ///
    /// # 为什么这里**不是**「StalledLoop」
    ///
    /// 曾经这里存的是 `VmError::StalledLoop` 的文案。那个机制**已删除**：
    /// 原版没有任何死循环检测（`docs/42` §4），而且它的判据不成立
    /// （执行状态不止「变量」）。详见 `docs/45` 与 `crate::Vm::step` 的文档。
    ///
    /// 现在这里记录的是**另一种**、不含任何「判定」成分的事实：
    /// 脚本在变量全 0 的冷启动前提下，**跑满了指令配额**都没走到 `\Exit`。
    /// 这是数据本身的性质（典型：`7090.scn` 的 `IDS0740` 靠 `flg0791..0795`
    /// 门控，那些标志由**别的脚本**写入），不是我们对原版行为的改动。
    stuck: Option<String>,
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
    vm.start_first()
        .map_err(|e| format!("start_first 失败：{e}"))?;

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
                    // `\SeStateChg` 只清槽状态、不出声，单独计数而不是并进 `ses` ——
                    // 否则「音效次数」会被状态切换污染（1467 次 vs 1566 次，同一量级）。
                    Action::SeStateChg { .. } => sum.se_state_changes += 1,
                    Action::Wait { .. } => sum.waits += 1,
                    Action::Other { .. } => sum.others += 1,
                    Action::Unknown { name, .. } => {
                        sum.unknowns += 1;
                        *sum.unknown_names.entry(name.clone()).or_default() += 1;
                    }
                    Action::SceneChange { .. } => sum.scene_changes += 1,
                    // 画面变换指令：每一条都必须真的被识别出来而不是掉进 Other。
                    // 这几条断言的分工见文件末尾的 `visual_commands_*` 系列测试。
                    Action::SceneChg { .. } => sum.scene_chgs += 1,
                    Action::GFade { .. } => sum.fades += 1,
                    Action::GCut { .. } => sum.cuts += 1,
                    Action::GFlash { .. } => sum.flashes += 1,
                    Action::GShakeStart { .. } => sum.shake_starts += 1,
                    Action::GShakeOff => sum.shake_offs += 1,
                    // `\Exit(n)` 是真指令，**不终止脚本**（`docs/78` §4）。
                    // 这里只计数，不 break —— 循环出口是下面的 `Finished`。
                    Action::Exit { .. } => sum.exits += 1,
                    Action::BMove { .. }
                    | Action::FontColor { .. }
                    | Action::FontSize { .. }
                    | Action::SaveLabel { .. }
                    | Action::ItemWin { .. }
                    | Action::TimeSet { .. }
                    | Action::TimeAdd { .. }
                    | Action::ParamWin
                    | Action::TimeCheck { .. }
                    | Action::Chapter { .. }
                    | Action::SaveEnable { .. } => {}
                    Action::Finished => {
                        sum.finished += 1;
                        break;
                    }
                }

                // 选项动作：模拟玩家选择（轮换策略，见 ChoicePolicy），脚本才能继续往下分派
                if let Action::Choice { options } = &action {
                    let n = options.len();
                    let pick = policy.pick(n);
                    vm.choose(pick, n);
                }

                // ⚠ 这里**不能**用 `is_exit()` 当出口：`\Exit(n)` 不终止脚本
                // （`docs/78` §4），它只是一条普通指令。真正的出口是上面
                // `Action::Finished` 那支（程序末尾 / 无下一场景）。
            }
            Err(e) => {
                // `StepLimitExceeded` 不是「VM 判定死循环」，而是「这一份脚本在
                // 冷启动（变量全 0）前提下走不出去，跑满了开发期配额」。
                // 原版也会一直转（它没有检测），所以这**不算 VM 缺陷**，
                // 记为 `stuck` 并在下面单独报告 + 断言数量。
                //
                // 注意：这里**没有**任何「回到同一 pc 就报错」的判定 ——
                // 那种判定（`StalledLoop`）是我方发明的，已删除。
                if matches!(e, VmError::StepLimitExceeded { .. }) {
                    sum.stuck = Some(e.to_string());
                    sum.instr = vm.stats().instr;
                    return Ok(sum);
                }
                // 其余错误（TargetNotFound / CallDepthExceeded / SceneNotFound）
                // 都是真问题：数据缺口或实现 bug。
                return Err(format!(
                    "step 报错（场景 {:?}，pc {}）：{e}",
                    vm.current_scene(),
                    vm.pc()
                ));
            }
        }
    }

    sum.instr = vm.stats().instr;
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
    assert_eq!(
        samples.len(),
        318,
        "以 `ID` 开头的条目应为 318（同解析器验收）"
    );

    let mut total = RunSummary::default();
    let mut per_script_max_steps = 0usize;
    let mut per_script_max_steps_hash = 0u32;
    let mut stuck: Vec<(u32, String)> = Vec::new();

    for sample in &samples {
        let sum = match run_one(&sample.bytes) {
            Ok(s) => s,
            Err(e) => panic!("{:08X} 执行失败：{e}", sample.hash),
        };

        if let Some(why) = &sum.stuck {
            stuck.push((sample.hash, why.clone()));
        }

        if sum.steps > per_script_max_steps {
            per_script_max_steps = sum.steps;
            per_script_max_steps_hash = sample.hash;
        }

        total.steps += sum.steps;
        total.instr += sum.instr;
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
        total.se_state_changes += sum.se_state_changes;
        total.exits += sum.exits;
        total.finished += sum.finished;
        total.scene_changes += sum.scene_changes;
        total.scene_chgs += sum.scene_chgs;
        total.fades += sum.fades;
        total.cuts += sum.cuts;
        total.flashes += sum.flashes;
        total.shake_starts += sum.shake_starts;
        total.shake_offs += sum.shake_offs;
        for (k, v) in sum.unknown_names {
            *total.unknown_names.entry(k).or_default() += v;
        }
    }

    let n = samples.len() as f64;
    println!("\n===== 真实脚本执行统计（{} 份）=====", samples.len());
    println!(
        "平均每脚本：{:.1} 个动作（step 调用）/ {:.1} 条指令 / {:.1} 段对白（{:.1} 行）/ \
         {:.1} 个选项 / {:.1} 个 Other / {:.2} 个 Unknown",
        total.steps as f64 / n,
        total.instr as f64 / n,
        total.dialogues as f64 / n,
        total.dialogue_lines as f64 / n,
        total.choices as f64 / n,
        total.others as f64 / n,
        total.unknowns as f64 / n,
    );
    println!(
        "合计：{} 个动作 / {} 条指令 / 对白 {} 段 {} 行 / 选项 {} / Other {} / Unknown {}",
        total.steps,
        total.instr,
        total.dialogues,
        total.dialogue_lines,
        total.choices,
        total.others,
        total.unknowns
    );
    println!(
        "动作细分：Face {} / Bgm {} / Voice {} / Se {} / Wait {} / Exit {} / SceneChange {}",
        total.faces,
        total.bgms,
        total.voices,
        total.ses,
        total.waits,
        total.exits,
        total.scene_changes
    );
    println!(
        "画面变换：SceneChg {} / gFade {} / gCut {} / gFlash {} / gShakeStart {} / gShakeOff {}",
        total.scene_chgs,
        total.fades,
        total.cuts,
        total.flashes,
        total.shake_starts,
        total.shake_offs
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

    if !stuck.is_empty() {
        println!(
            "\n冷启动（变量全 0）走不出去的脚本 —— 数据需要前置状态，非 VM 缺陷：{}",
            stuck.len()
        );
        for (hash, why) in stuck.iter().take(20) {
            println!("  {hash:08X}  {why}");
        }
        if stuck.len() > 20 {
            println!("  …另外 {} 个", stuck.len() - 20);
        }
    }

    // ---- 硬断言 ----
    // 1. 每个脚本要么跑到 `Finished`，要么在冷启动前提下跑满配额（走不出去）。
    //
    //    **注意这里断言的是「总数对得上」，不是「必须有个可证明的死循环」。**
    //    后者是已删除的 `StalledLoop` 的产物；现在只剩「跑到配额」这个客观事实。
    //
    //    # 为什么分子里多了 `total.finished`（这不是「放宽」）
    //
    //    旧断言是 `exits + stuck == samples`。它成立的前提是
    //    「`\Exit` 终止脚本 ⇒ 每个脚本最终都会吐出 `Action::Exit`」，
    //    而 `docs/78` §4 用机器码 + 全库数据证明那个前提是**错的**：
    //    `\Exit(n)` 不终止脚本（原版出口 `0x4235D5` 是普通 `ret 4`），
    //    107 处 `\exit(` 里有 21 处后面还有指令。
    //
    //    所以 `exits` 现在统计的是「**执行到了 `\Exit` 指令几次**」，
    //    而「脚本跑完了」由 `finished` 统计。两者语义不同，必须分开加。
    //
    //    **分母 `samples.len()` 一点没动**，所以这条断言仍然拦得住
    //    「有脚本没跑完也没跑满配额」这种真缺陷 —— 它没有变松。
    assert_eq!(
        total.finished + stuck.len(),
        samples.len(),
        "每个脚本都应当跑到 Action::Finished，或跑满冷启动配额\
         （Finished {} + 跑满 {} ≠ {}）",
        total.finished,
        stuck.len(),
        samples.len()
    );
    // 1b. **必须真的有脚本执行到了 `\Exit` 指令。**
    //
    //     这条是防作弊的：如果有人把真 `\Exit` 也当成 `Finished` 处理
    //     （即又退回到「`\Exit` 终止脚本」的旧实现），上面那条断言**照样绿**
    //     （因为 `finished` 会把它们全算进去），但 `exits` 会变成 0。
    //
    //     实测全库 107 处 `\exit(`，所以只要实现是对的，这个数必然 > 0。
    assert!(
        total.exits > 0,
        "一个 \\Exit 指令都没执行到 —— 说明实现把真 \\Exit 当成了 Finished 哨兵，\
         退回了「\\Exit 终止脚本」的旧错误语义（详见 docs/78 §4）"
    );
    // 2. 「冷启动走不出去」必须是**极少数**。
    //
    //    实测只有 `7090.scn`（hash 4232B2E3）一个：它的 `:L7090001` 中枢靠
    //    `flg0791..flg0795` 门控，而这 5 个标志在**别的脚本**（`IDS0700`/
    //    `IDS0725`/`IDS0733`/`IDS0741` 等）里才被写入 —— 单独从 `IDS0740`
    //    冷启动时它们恒为 0，中枢没有出口。原版在这个前提下同样会一直转
    //    （引擎没有死循环检测，靠玩家按键/关窗退出）。
    //    把上界从 1/5 收紧到 1%：真有 VM 缺陷导致大面积跑不完时能立刻发现。
    assert!(
        stuck.len() * 100 < samples.len(),
        "冷启动走不出去的脚本 {} 个，超过总数的 1%（{} 个）——\
         这通常意味着 VM 控制流实现有 bug",
        stuck.len(),
        samples.len()
    );
    // 3. 不许有脚本在**动作层面**卡死（`step` 一直有动作产生却永远不结束）
    assert!(
        per_script_max_steps < STEP_LIMIT as usize,
        "单脚本最多 {per_script_max_steps} 步，已触到配额 {STEP_LIMIT}"
    );
    // 3. Unknown 必须是「极少数且可解释」的
    //    实测解析器的 `Stmt::Raw` 只有两类：
    //    ① 裸 `/`（47 处）—— 已当 `Return` 实现，**不该**出现在这里；
    //    ② `\` + GBK `0x81 0xA4`（56 处）—— 一个未知的 `\` 指令名。
    //    实测最终只有 32 个 Unknown（其余 24 处落在没被执行到的分支上），
    //    且**全部是同一个名字**。这才是「记录并继续」的正解：
    //    名字固定、数量有限、不影响流程。
    assert_eq!(
        total.unknown_names.len(),
        1,
        "应只有 1 种 Unknown 名字，实际 {} 种：{:?}",
        total.unknown_names.len(),
        total.unknown_names
    );
    let unknown_ratio = total.unknowns as f64 / total.steps.max(1) as f64;
    assert!(
        unknown_ratio < 0.01,
        "Unknown 占比 {:.4}% 过高（{}/{})",
        unknown_ratio * 100.0,
        total.unknowns,
        total.steps
    );
    // 4. 对白必须大量存在（这是 ADV 脚本）。
    //    注意口径：这里统计的是「**每个脚本从第一个场景各跑一遍**」能走到的对白，
    //    不是全库对白总数（17977 个 `@1(` 块分布在 787 个场景里，一次线性跑
    //    只能走到其中一部分 —— 大量场景要靠 flag 从别处跳进来）。
    assert!(
        total.dialogues > 3_000,
        "对白段数应远超 3000，实际 {}",
        total.dialogues
    );
    // 5. 画面变换指令必须在**真实数据**上真的被识别出来。
    //
    //    这一组原来全部掉进 `Action::Other`（`crates/rt-vm/src/action.rs` 只有
    //    12 个变体时），所以「线性跑一趟能不能碰到」本身就是回归测点：
    //    下限取得比实测低一个数量级，只锁「确实存在」而不锁具体数字
    //    （具体数字会随场景可达性变化，锁死它会把无关改动变成红灯）。
    assert!(
        total.scene_chgs > 0,
        "线性跑 318 个脚本竟然一次 \\SceneChg 都没碰到"
    );
    assert!(total.fades > 0, "线性跑没碰到过 \\gFade");
    assert!(total.cuts > 0, "线性跑没碰到过 \\gCut");
    assert!(
        total.shake_starts > 0 && total.shake_offs > 0,
        "线性跑没碰到震动（start {} / off {}）",
        total.shake_starts,
        total.shake_offs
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
        let mut policy = ChoicePolicy::default();
        for _ in 0..STEP_LIMIT {
            match vm.step() {
                Ok(a) => {
                    if matches!(a, Action::SceneChange { .. }) {
                        single += 1;
                        break;
                    }
                    // 出口是 `Finished`，不是 `\Exit`（`docs/78` §4）
                    if a.is_finished() {
                        break;
                    }
                    if let Action::Choice { options } = &a {
                        let n = options.len();
                        let pick = policy.pick(n);
                        vm.choose(pick, n);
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
            let id = script
                .scenes
                .first()
                .map(|s| s.id.clone())
                .unwrap_or_default();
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
        let mut policy = ChoicePolicy::default();
        for _ in 0..STEP_LIMIT {
            match vm.step() {
                Ok(a) => {
                    if matches!(a, Action::SceneChange { .. }) {
                        cross += 1;
                        break;
                    }
                    // 出口是 `Finished`，不是 `\Exit`（`docs/78` §4）
                    if a.is_finished() {
                        break;
                    }
                    if let Action::Choice { options } = &a {
                        let n = options.len();
                        let pick = policy.pick(n);
                        vm.choose(pick, n);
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

    // 全部装载后，**每一个**跳转目标都应当解析成功：
    // 真实数据里 1238 次 `XXXX->` + 985 次无 `->` 全部有落点
    // （见 `tests/global_resolution.rs`）。所以：
    //   - 不该再有 `SceneChange`（说明还有目标没被解析）
    //   - 不该有 `step` 报错（`TargetNotFound` 会让 step 返回 Err）
    assert_eq!(
        cross, 0,
        "全部装载后不该再有跨文件跳转（318 个起点里出现 {cross} 次）—— \
         说明 `Vm::resolve` 漏了某种目标形态"
    );
    assert_eq!(errors, 0, "全部装载后不该有 step 报错（{errors} 次）");
    assert!(
        single > 0,
        "对照：单份装载时应当确实有跳不出去的脚本（实际 {single}）"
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

    // 在**全部 318 个**脚本上累计，而不是赌某一个脚本：
    // 单挑一个脚本容易挑到「状态门控打转」的那一个（`4232B2E3`），
    // 从而测不出条件求值本身。
    let mut total_assigns = 0usize;
    let mut total_compound = 0usize;
    let mut total_conds = 0usize;
    let mut total_conds_false = 0usize;
    let mut total_gotos = 0usize;
    let mut total_calls = 0usize;
    let mut total_returns = 0usize;
    let mut scripts_with_vars = 0usize;
    let mut sample_vars: Option<(u32, Vec<(String, i64)>)> = None;

    for sample in &samples {
        let script = match parse_bytes(&sample.bytes) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut vm = Vm::new(script).with_limits(Limits {
            max_instr_per_step: STEP_LIMIT,
            max_call_depth: 256,
            max_actions: ACTION_LIMIT,
        });
        if vm.start_first().is_err() {
            continue;
        }
        let mut policy = ChoicePolicy::default();
        let mut acts = 0usize;
        while acts < ACTION_LIMIT {
            match vm.step() {
                Ok(a) => {
                    acts += 1;
                    if let Action::Choice { options } = &a {
                        let n = options.len();
                        let pick = policy.pick(n);
                        vm.choose(pick, n);
                    }
                    // 出口是 `Finished`，不是 `\Exit`（`docs/78` §4）
                    if a.is_finished() {
                        break;
                    }
                }
                // 单步配额用尽是**数据层**的性质（脚本里有状态门控的死点，
                // 例如 `7090.scn` 的 `IDS0740`：`:L7090001` 后面全是
                // `[ flg079x == 1 ]{ ... }`，flag 全为 0 时没有出口）。
                //
                // 这里**不再**有 `StalledLoop` —— 那个机制是我方发明的、
                // 原版没有的死循环检测，已按 A 级要求删除（见 `docs/45`）。
                // 现在只保留 `StepLimitExceeded` 这个纯上限保护。
                Err(VmError::StepLimitExceeded { .. }) => break,
                Err(e) => panic!("{:08X} 报错：{e}", sample.hash),
            }
        }

        let st = vm.stats();
        total_assigns += st.assigns;
        total_compound += st.compound_assigns;
        total_conds += st.conds;
        total_conds_false += st.conds_false;
        total_gotos += st.gotos;
        total_calls += st.calls;
        total_returns += st.returns;
        if !vm.vars().is_empty() {
            scripts_with_vars += 1;
            if sample_vars.is_none() {
                let mut kv: Vec<_> = vm.vars().iter().map(|(k, v)| (k.clone(), *v)).collect();
                kv.sort();
                sample_vars = Some((sample.hash, kv));
            }
        }
    }

    println!("\n===== 变量与条件（全部 318 份累计）=====");
    println!(
        "赋值 {} 条（其中复合 {}）/ 条件求值 {} 次（假 {}）/ goto {} / call {} / return {}",
        total_assigns,
        total_compound,
        total_conds,
        total_conds_false,
        total_gotos,
        total_calls,
        total_returns
    );
    println!("有变量写入的脚本：{scripts_with_vars} / {}", samples.len());
    if let Some((hash, kv)) = &sample_vars {
        println!("{:08X} 跑完后的变量（前 10 个）：", hash);
        for (k, v) in kv.iter().take(10) {
            println!("  {k} = {v}");
        }
    }

    // ---- 硬断言：四条控制流语义都真的在真实数据上跑过 ----
    assert!(
        total_assigns > 1000,
        "赋值语句应执行上千次，实际 {total_assigns}"
    );
    assert!(
        total_compound > 0,
        "真实数据有 892 条复合赋值，至少要有一条被执行"
    );
    assert!(total_conds > 0, "条件块应被求值过，实际 {total_conds}");
    // 条件**真/假两支都要出现**，否则说明条件求值恒真（实现有 bug）
    assert!(total_conds_false > 0, "从未出现过「条件为假」");
    assert!(
        total_conds_false < total_conds,
        "所有条件都为假（{total_conds_false}/{total_conds}），求值可疑"
    );
    assert!(total_gotos > 0, "goto 应被实际执行过");
    assert!(total_calls > 0, "call 应被实际执行过");
    assert!(
        total_returns > 0,
        "return 应被实际执行过（`<L` 与 `/` 配对，真实数据 47 处裸 `/`）"
    );
    assert!(
        scripts_with_vars > 100,
        "应有大量脚本产生变量，实际 {scripts_with_vars}"
    );
}
