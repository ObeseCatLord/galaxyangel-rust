//! 只读侦察 #2：修正上一次的重复遍历（每个场景只走一遍），并补齐 VM 需要的语义事实。
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon2`
//!
//! 不写任何文件，只从 `D:\ga\Dat\gadat001.pak` 流式取字节（全内存）。

use std::collections::{BTreeMap, HashMap};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::ast::{Arg, ChoiceItem, Expr, Stmt};
use scn_parser::{parse_bytes, split_goto_target, Script};

fn load_scripts() -> Vec<(u32, Script)> {
    let dir = data_dir();
    let archive = HubArchive::open(&dir, 1).expect("打开 gadat001 失败");
    let mut out = Vec::new();
    for entry in archive.entries() {
        let mut r = archive.open_reader(entry).expect("open_reader 失败");
        let mut bytes = Vec::new();
        r.read_to_end(&mut bytes).expect("读取失败");
        if bytes.starts_with(b"ID") {
            if let Ok(s) = parse_bytes(&bytes) {
                out.push((entry.hash, s));
            }
        }
    }
    out
}

fn arg_text(a: &Arg) -> String {
    match a {
        Arg::Int { text, .. } | Arg::Float { text, .. } | Arg::Time(text) => text.clone(),
        Arg::Word(w) => w.clone(),
        Arg::Raw(s) => s.clone(),
    }
}

fn arg_kind(a: &Arg) -> &'static str {
    match a {
        Arg::Int { .. } => "int",
        Arg::Float { .. } => "float",
        Arg::Time(_) => "time",
        Arg::Word(_) => "word",
        Arg::Raw(_) => "raw",
    }
}

/// 递归遍历（每个语句一次）。
fn walk<'a>(body: &'a [Stmt], f: &mut impl FnMut(&'a Stmt)) {
    for s in body {
        f(s);
        if let Stmt::Cond { body, .. } = s {
            walk(body, f);
        }
    }
}

/// 递归收集带有「是否在条件块内」标记的标签。
fn collect_labels(body: &[Stmt], depth: usize, out: &mut Vec<(String, usize)>) {
    for s in body {
        match s {
            Stmt::Label(n) => out.push((n.clone(), depth)),
            Stmt::Cond { body, .. } => collect_labels(body, depth + 1, out),
            _ => {}
        }
    }
}

fn main() {
    let scripts = load_scripts();
    println!("脚本 {} 份", scripts.len());

    // 全局场景表
    let mut scene_ids: HashMap<String, Vec<(u32, usize)>> = HashMap::new();
    for (h, s) in &scripts {
        for (i, sc) in s.scenes.iter().enumerate() {
            scene_ids
                .entry(sc.id.clone())
                .or_default()
                .push((*h, i));
        }
    }
    let dups = scene_ids.iter().filter(|(_, v)| v.len() > 1).count();
    println!(
        "场景唯一 ID {} 个，重复 {} 个，总场景 {}",
        scene_ids.len(),
        dups,
        scripts.iter().map(|(_, s)| s.scenes.len()).sum::<usize>()
    );

    let mut cmd_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut cmd_shapes: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut goto_local_missing = 0usize;
    let mut goto_cross_missing = 0usize;
    let mut goto_weird: BTreeMap<String, usize> = BTreeMap::new();
    let mut speaker_vals: BTreeMap<String, usize> = BTreeMap::new();
    let mut exit_vals: BTreeMap<String, usize> = BTreeMap::new();
    let mut dialogue_ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut dialogue_line_counts: BTreeMap<usize, usize> = BTreeMap::new();
    let mut empty_dialogue = 0usize;
    let mut labels_nested_used = 0usize;
    let mut multi_label_scenes = 0usize;
    let mut dup_labels_in_scene = 0usize;
    let mut raw_variants: BTreeMap<String, usize> = BTreeMap::new();
    let mut choices_without_selstart = 0usize;
    let mut choice_text_counts: BTreeMap<usize, usize> = BTreeMap::new();
    let mut sample_choices: Vec<Vec<String>> = Vec::new();
    let mut wait_arg_kinds: BTreeMap<&'static str, usize> = BTreeMap::new();

    for (_, script) in &scripts {
        for scene in &script.scenes {
            // 标签表
            let mut labels: Vec<(String, usize)> = Vec::new();
            collect_labels(&scene.body, 0, &mut labels);
            if labels.len() > 1 {
                multi_label_scenes += 1;
            }
            let mut seen: HashMap<&str, usize> = HashMap::new();
            for (n, _) in &labels {
                if seen.insert(n.as_str(), 1).is_some() {
                    dup_labels_in_scene += 1;
                }
            }
            let label_set: HashMap<&str, usize> =
                labels.iter().map(|(n, d)| (n.as_str(), *d)).collect();

            walk(&scene.body, &mut |s| match s {
                Stmt::Command { name, args } => {
                    let key = name.to_ascii_uppercase();
                    *cmd_counts.entry(key.clone()).or_default() += 1;
                    let shape: Vec<String> = args
                        .iter()
                        .map(|a| format!("{}={}", arg_kind(a), arg_text(a)))
                        .collect();
                    *cmd_shapes
                        .entry(key.clone())
                        .or_default()
                        .entry(shape.join(","))
                        .or_default() += 1;
                    match key.as_str() {
                        "SPEAKER" => {
                            let v = args.first().map(arg_text).unwrap_or_default();
                            *speaker_vals.entry(v).or_default() += 1;
                        }
                        "EXIT" => {
                            let v = args.first().map(arg_text).unwrap_or_default();
                            *exit_vals.entry(v).or_default() += 1;
                        }
                        "WAIT" => {
                            *wait_arg_kinds
                                .entry(args.first().map(arg_kind).unwrap_or("none"))
                                .or_default() += 1;
                        }
                        _ => {}
                    }
                }
                Stmt::Raw(r) => {
                    *raw_variants.entry(r.trim().to_string()).or_default() += 1;
                }
                Stmt::Goto { forward, target } => {
                    let (key, second) = split_goto_target(target);
                    match second {
                        Some(scene_id) => {
                            if !scene_ids.contains_key(scene_id) {
                                goto_cross_missing += 1;
                                *goto_weird
                                    .entry(format!("跨场景缺失 ->{scene_id}"))
                                    .or_default() += 1;
                            }
                        }
                        None => {
                            if !key.starts_with('L') && !key.starts_with('R') {
                                *goto_weird
                                    .entry(format!(
                                        "{}非L/R目标 {key}",
                                        if *forward { ">" } else { "<" }
                                    ))
                                    .or_default() += 1;
                            }
                            if !label_set.contains_key(key) {
                                goto_local_missing += 1;
                                *goto_weird
                                    .entry(format!("本地缺失 {key}"))
                                    .or_default() += 1;
                            } else if label_set[key] > 0 {
                                labels_nested_used += 1;
                            }
                        }
                    }
                }
                Stmt::Dialogue(d) => {
                    *dialogue_ids.entry(d.id.clone()).or_default() += 1;
                    if d.lines.iter().all(|l| l.trim().is_empty()) {
                        empty_dialogue += 1;
                    }
                    *dialogue_line_counts.entry(d.lines.len()).or_default() += 1;
                }
                Stmt::Choice(c) => {
                    let has_selstart = c
                        .items
                        .iter()
                        .any(|i| matches!(i, ChoiceItem::Command(cmd) if cmd.is("SelStart")));
                    if !has_selstart {
                        choices_without_selstart += 1;
                    }
                    let texts = c
                        .items
                        .iter()
                        .filter(|i| matches!(i, ChoiceItem::Text(_)))
                        .count();
                    *choice_text_counts.entry(texts).or_default() += 1;
                    if sample_choices.len() < 3 {
                        sample_choices.push(
                            c.items
                                .iter()
                                .map(|it| match it {
                                    ChoiceItem::Text(t) => format!("T{:?}", t.trim()),
                                    ChoiceItem::Command(cmd) => format!("C:{}", cmd.name),
                                    ChoiceItem::Raw(r) => format!("R{:?}", r.trim()),
                                })
                                .collect(),
                        );
                    }
                }
                _ => {}
            });
        }
    }

    println!("\n=== 指令次数（精确，{} 种）===", cmd_counts.len());
    let mut v: Vec<_> = cmd_counts.iter().collect();
    v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (name, n) in v {
        println!("{name:<14} {n}");
    }

    println!("\n=== 参数形状前 2 种 ===");
    for (name, shapes) in &cmd_shapes {
        let mut sv: Vec<_> = shapes.iter().collect();
        sv.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        print!("{name:<14}");
        for (shape, n) in sv.iter().take(2) {
            let s = if shape.len() > 80 {
                format!("{}…", &shape[..80])
            } else {
                (*shape).clone()
            };
            print!("  [{n}] {s}");
        }
        println!("  （{} 种）", shapes.len());
    }

    println!("\n=== Speaker 参数分布（全部）===");
    for (k, n) in &speaker_vals {
        println!("  {k:?} × {n}");
    }
    println!("=== Exit 参数分布 ===");
    for (k, n) in &exit_vals {
        println!("  {k:?} × {n}");
    }
    println!("=== Wait 首参数类型 ===");
    for (k, n) in &wait_arg_kinds {
        println!("  {k} × {n}");
    }

    println!("\n=== 跳转 ===");
    println!("本地标签缺失 {goto_local_missing}，跨场景目标缺失 {goto_cross_missing}");
    println!("指向条件块内标签的跳转 {labels_nested_used}");
    println!("多标签场景 {multi_label_scenes}，同场景重名标签 {dup_labels_in_scene}");
    for (k, n) in &goto_weird {
        if !k.starts_with("本地缺失") {
            println!("  异常目标 {k} × {n}");
        }
    }

    println!("\n=== 对白块 ===");
    for (k, n) in &dialogue_ids {
        println!("  @{k}( × {n}");
    }
    println!("空对白块 {empty_dialogue}");
    println!("行数分布（前 12）：");
    let mut lc: Vec<_> = dialogue_line_counts.iter().collect();
    lc.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (k, n) in lc.iter().take(12) {
        println!("  {k} 行 × {n}");
    }

    println!("\n=== Raw 变体 ===");
    for (k, n) in raw_variants.iter().take(10) {
        println!("  {n:>4} {k:?}");
    }
    println!("Raw 变体总数 {}", raw_variants.len());

    println!("\n=== 选项块 ===");
    println!("缺 SelStart 的块 {choices_without_selstart}");
    println!("文本项数分布：");
    for (k, n) in &choice_text_counts {
        println!("  {k} 项 × {n}");
    }
    for s in &sample_choices {
        println!("  样例：{s:?}");
    }

    // 表达式
    let mut expr_kinds: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut var_names = 0usize;
    let mut sample_vars: Vec<String> = Vec::new();
    fn expr_kind(e: &Expr) -> &'static str {
        match e {
            Expr::Int(_) => "int",
            Expr::Float(_) => "float",
            Expr::Var(_) => "var",
            Expr::Binary { .. } => "binary",
            Expr::Compound { .. } => "compound",
            Expr::Compare { .. } => "compare",
            Expr::And(_) => "and",
            Expr::Raw(_) => "raw",
        }
    }
    for (_, script) in &scripts {
        for scene in &script.scenes {
            walk(&scene.body, &mut |s| match s {
                Stmt::Assign { var, value } => {
                    *expr_kinds.entry(expr_kind(value)).or_default() += 1;
                    var_names += 1;
                    if sample_vars.len() < 40 && !sample_vars.contains(var) {
                        sample_vars.push(var.clone());
                    }
                }
                Stmt::Cond { expr, .. } => {
                    *expr_kinds.entry(expr_kind(expr)).or_default() += 1;
                }
                _ => {}
            });
        }
    }
    println!("\n=== 表达式 ===");
    for (k, n) in &expr_kinds {
        println!("  {k:<10} {n}");
    }
    println!("赋值 {var_names}，变量名样例 {sample_vars:?}");
}
