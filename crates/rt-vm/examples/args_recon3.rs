//! 只读侦察 #3：异常与边界。为 VM 的跳转/返回/选项语义找实证。
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon3`

use std::collections::{BTreeMap, HashMap};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::ast::{Expr, Stmt};
use scn_parser::{parse_bytes, split_goto_target, Script};

fn load_scripts() -> Vec<(u32, Script)> {
    let archive = HubArchive::open(&data_dir(), 1).expect("打开 gadat001 失败");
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

fn walk<'a>(body: &'a [Stmt], f: &mut impl FnMut(&'a Stmt)) {
    for s in body {
        f(s);
        if let Stmt::Cond { body, .. } = s {
            walk(body, f);
        }
    }
}

fn collect_labels(body: &[Stmt], depth: usize, out: &mut Vec<(String, usize)>) {
    for s in body {
        match s {
            Stmt::Label(n) => out.push((n.clone(), depth)),
            Stmt::Cond { body, .. } => collect_labels(body, depth + 1, out),
            _ => {}
        }
    }
}

/// 条件块 body 顶层是否含裸 `/`（Stmt::Raw("/")）。
fn body_has_bare_slash(body: &[Stmt]) -> bool {
    body.iter().any(|s| match s {
        Stmt::Raw(r) => r.trim() == "/",
        Stmt::Cond { body, .. } => body_has_bare_slash(body),
        _ => false,
    })
}

fn main() {
    let scripts = load_scripts();

    // 全局：脚本 hash -> 场景 ID 集合
    let per_script: Vec<(u32, Vec<String>)> = scripts
        .iter()
        .map(|(h, s)| (*h, s.scenes.iter().map(|sc| sc.id.clone()).collect()))
        .collect();
    let mut scene_to_script: HashMap<&str, Vec<u32>> = HashMap::new();
    for (h, ids) in &per_script {
        for id in ids {
            scene_to_script.entry(id.as_str()).or_default().push(*h);
        }
    }

    let mut missing_local: BTreeMap<String, usize> = BTreeMap::new();
    let mut cross_without_arrow = 0usize;
    let mut cross_without_arrow_resolved_same_file = 0usize;
    let mut cross_without_arrow_other_file = 0usize;
    let mut cross_without_arrow_examples: Vec<String> = Vec::new();
    let mut nested_label_jumps = 0usize;
    let mut dup_label_examples: Vec<String> = Vec::new();
    let mut cond_body_slash = 0usize;
    let mut call_target_not_slash_terminated = 0usize;
    let mut call_targets_checked = 0usize;

    for (h, script) in &scripts {
        for scene in &script.scenes {
            let mut labels: Vec<(String, usize)> = Vec::new();
            collect_labels(&scene.body, 0, &mut labels);
            let mut label_map: HashMap<&str, usize> = HashMap::new();
            for (n, d) in &labels {
                if label_map.insert(n.as_str(), *d).is_some() {
                    if dup_label_examples.len() < 8 {
                        dup_label_examples
                            .push(format!("{:08X} 场景 {} 重复标签 {n}", h, scene.id));
                    }
                }
            }

            walk(&scene.body, &mut |s| {
                if let Stmt::Goto { forward, target } = s {
                    let (key, second) = split_goto_target(target);
                    match second {
                        Some(_) => {}
                        None => {
                            if label_map.contains_key(key) {
                                if label_map[key] > 0 {
                                    nested_label_jumps += 1;
                                }
                                if !*forward {
                                    // call：检查目标块是否以裸 `/` 收尾
                                    call_targets_checked += 1;
                                }
                            } else if key.starts_with('L') || key.starts_with('R') {
                                *missing_local.entry(key.to_string()).or_default() += 1;
                            } else {
                                cross_without_arrow += 1;
                                let in_same = script.scenes.iter().any(|sc| sc.id == key);
                                if in_same {
                                    cross_without_arrow_resolved_same_file += 1;
                                } else {
                                    cross_without_arrow_other_file += 1;
                                }
                                if cross_without_arrow_examples.len() < 30 {
                                    let files = scene_to_script
                                        .get(key)
                                        .map(|v| v.iter().map(|x| format!("{x:08X}")).collect::<Vec<_>>());
                                    cross_without_arrow_examples.push(format!(
                                        "{:08X} 场景 {} {}键={key} 同文件={in_same} 全局所在={files:?}",
                                        h,
                                        scene.id,
                                        if *forward { ">" } else { "<" }
                                    ));
                                }
                            }
                        }
                    }
                }
                if let Stmt::Cond { body, .. } = s {
                    if body_has_bare_slash(body) {
                        cond_body_slash += 1;
                    }
                }
            });
        }
    }

    println!("=== 本地标签缺失（前 40）===");
    let mut mv: Vec<_> = missing_local.iter().collect();
    mv.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for (k, n) in mv.iter().take(40) {
        println!("  {k} × {n}");
    }
    println!("缺失去重 {}/{} 个不同标签", missing_local.len(), mv.len());

    println!("\n=== 无 `->` 的非 L/R 跳转目标 ===");
    println!(
        "总数 {cross_without_arrow}，同文件场景命中 {cross_without_arrow_resolved_same_file}，"
    );
    println!("其它文件命中 {cross_without_arrow_other_file}");
    for e in &cross_without_arrow_examples {
        println!("  {e}");
    }

    println!("\n=== 标签嵌套 / 重复 ===");
    println!("指向条件块内标签的跳转 {nested_label_jumps}");
    println!("重复标签样例：");
    for e in &dup_label_examples {
        println!("  {e}");
    }

    println!("\n=== 条件块 body 含裸 `/` ===");
    println!("{cond_body_slash} 个条件块");

    println!("\n=== call 目标 ===");
    println!("本地 call {call_targets_checked} 次（目标是否以 `/` 收尾待另行核）");

    // 选项块之后的 flg 分派
    println!("\n=== `@)ss` 之后紧邻的语句 ===");
    let mut after_choice: BTreeMap<String, usize> = BTreeMap::new();
    let mut choice_dispatch = 0usize;
    for (_, script) in &scripts {
        for scene in &script.scenes {
            let b = &scene.body;
            for (i, s) in b.iter().enumerate() {
                if matches!(s, Stmt::Choice(_)) {
                    if let Some(next) = b.get(i + 1) {
                        let key = format!("{:?}", std::mem::discriminant(next));
                        let _ = key;
                        let desc = match next {
                            Stmt::Cond { expr, .. } => format!("Cond({})", expr_shape(expr)),
                            Stmt::Goto { .. } => "Goto".into(),
                            Stmt::Command { name, .. } => format!("Cmd({name})"),
                            Stmt::Dialogue(_) => "Dialogue".into(),
                            Stmt::Assign { .. } => "Assign".into(),
                            Stmt::Label(_) => "Label".into(),
                            _ => "Other".into(),
                        };
                        *after_choice.entry(desc).or_default() += 1;
                        if let Stmt::Cond { expr, .. } = next {
                            if matches!(expr, Expr::Compare { .. }) {
                                choice_dispatch += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, n) in &after_choice {
        println!("  {n:>4}  {k}");
    }
    println!("紧跟条件比较的选项块 {choice_dispatch}");

    // 变量名空间
    println!("\n=== 变量名空间 ===");
    let mut var_kinds: BTreeMap<String, usize> = BTreeMap::new();
    fn expr_vars(e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::Var(v) => out.push(v.clone()),
            Expr::Binary { lhs, rhs, .. } | Expr::Compare { lhs, rhs, .. } => {
                expr_vars(lhs, out);
                expr_vars(rhs, out);
            }
            Expr::Compound { rhs, .. } => expr_vars(rhs, out),
            Expr::And(v) => v.iter().for_each(|x| expr_vars(x, out)),
            _ => {}
        }
    }
    let mut all_vars: Vec<String> = Vec::new();
    for (_, script) in &scripts {
        for scene in &script.scenes {
            walk(&scene.body, &mut |s| match s {
                Stmt::Assign { var, value } => {
                    all_vars.push(var.clone());
                    expr_vars(value, &mut all_vars);
                }
                Stmt::Cond { expr, .. } => expr_vars(expr, &mut all_vars),
                _ => {}
            });
        }
    }
    for v in &all_vars {
        let kind: String = v.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        *var_kinds.entry(kind).or_default() += 1;
    }
    for (k, n) in &var_kinds {
        println!("  前缀 {k:?} × {n}");
    }
    all_vars.sort();
    all_vars.dedup();
    println!("唯一变量 {} 个，样例 {:?}", all_vars.len(), &all_vars[..all_vars.len().min(30)]);
    println!(
        "非 w/flg 前缀的变量：{:?}",
        all_vars
            .iter()
            .filter(|v| !v.starts_with('w') && !v.starts_with("flg"))
            .take(40)
            .collect::<Vec<_>>()
    );

    // 脚本末尾：是否有场景正常落到底
    println!("\n=== 场景是否以 `\\Exit` 结束 ===");
    let mut ends: BTreeMap<&'static str, usize> = BTreeMap::new();
    for (_, script) in &scripts {
        for scene in &script.scenes {
            // 顶层最后一条非空
            let last = scene.body.last();
            let k = match last {
                None => "空",
                Some(Stmt::Command { name, .. }) if name.eq_ignore_ascii_case("Exit") => "\\Exit",
                Some(Stmt::Command { name, .. }) => "其它指令",
                Some(Stmt::Goto { .. }) => "Goto",
                Some(Stmt::Raw(r)) if r.trim() == "/" => "裸/",
                Some(Stmt::Dialogue(_)) => "Dialogue",
                Some(Stmt::Cond { .. }) => "Cond",
                Some(_) => "其它",
            };
            *ends.entry(k).or_default() += 1;
        }
    }
    for (k, n) in &ends {
        println!("  {n:>4}  {k}");
    }

    // 代表性脚本：前 40 条语句的形态
    println!("\n=== 样例脚本结构（第一个场景前 40 条）===");
    if let Some((h, script)) = scripts.first() {
        println!("hash {h:08X}，场景数 {}", script.scenes.len());
        for sc in &script.scenes {
            println!("场景 {}（第 {} 行）{} 条语句", sc.id, sc.line, sc.body.len());
        }
        if let Some(sc) = script.scenes.first() {
            for (i, s) in sc.body.iter().take(40).enumerate() {
                println!("  {i:>3} {s:?}");
            }
        }
    }
}

fn expr_shape(e: &Expr) -> String {
    match e {
        Expr::Compare { op, lhs, rhs } => format!("{} {} {}", expr_shape(lhs), op.as_str(), expr_shape(rhs)),
        Expr::Var(v) => v.clone(),
        Expr::Int(i) => i.to_string(),
        Expr::And(v) => format!("AND({} 项)", v.len()),
        Expr::Raw(r) => format!("Raw({r})"),
        _ => "?".into(),
    }
}
