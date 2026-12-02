//! 只读侦察：统计真实 `.scn` 里各指令的实参形状，为 VM 的动作映射找依据。
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon`
//!
//! 不写任何文件，只从 `D:\ga\Dat\gadat001.pak` 流式取字节（全内存）。

use std::collections::{BTreeMap, HashMap};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::ast::{Arg, ChoiceItem, Expr, Stmt};
use scn_parser::{parse_bytes, Script};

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

/// 遍历所有语句（含条件块内）。
fn walk<'a>(body: &'a [Stmt], f: &mut impl FnMut(&'a Stmt)) {
    for s in body {
        f(s);
        if let Stmt::Cond { body, .. } = s {
            walk(body, f);
        }
    }
}

fn main() {
    let scripts = load_scripts();
    println!("脚本 {} 份", scripts.len());

    // 1. 场景 ID 全局唯一性
    let mut scene_ids: HashMap<&str, usize> = HashMap::new();
    let mut total_scenes = 0usize;
    let mut empty_scene = 0usize;
    for (_, s) in &scripts {
        for sc in &s.scenes {
            if sc.id.is_empty() {
                empty_scene += 1;
            }
            *scene_ids.entry(sc.id.as_str()).or_default() += 1;
            total_scenes += 1;
        }
    }
    let dups: Vec<_> = scene_ids.iter().filter(|(_, n)| **n > 1).collect();
    println!(
        "场景 {total_scenes} 个（匿名 {empty_scene}），唯一 ID {} 个，重复 ID {} 个",
        scene_ids.len(),
        dups.len()
    );
    for (id, n) in dups.iter().take(20) {
        println!("  重复 ID {id:?} × {n}");
    }

    // 2. 指令参数形状
    let mut cmd_shapes: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    let mut cmd_counts: BTreeMap<&str, usize> = BTreeMap::new();
    // 3. 标签是否出现在条件块内部
    let mut labels_in_cond = 0usize;
    let mut labels_total = 0usize;
    // 4. Raw 语句的具体内容（除 / 与 \ 外）
    let mut raw_other: BTreeMap<String, usize> = BTreeMap::new();
    // 5. goto 目标形态
    let mut goto_targets: BTreeMap<String, usize> = BTreeMap::new();
    // 6. 选项块形状
    let mut choice_sizes: BTreeMap<usize, usize> = BTreeMap::new();
    // 7. 表达式形状
    let mut expr_shapes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut assign_compounds = 0usize;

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
            for stmt in &scene.body {
                if let Stmt::Label(_) = stmt {
                    labels_total += 1;
                }
                walk(&scene.body, &mut |s| {
                    match s {
                        Stmt::Command { name, args } => {
                            let key: &str = Box::leak(name.to_ascii_uppercase().into_boxed_str());
                            *cmd_counts.entry(key).or_default() += 1;
                            let shape: Vec<String> = args
                                .iter()
                                .map(|a| format!("{}={}", arg_kind(a), arg_text(a)))
                                .collect();
                            *cmd_shapes
                                .entry(key)
                                .or_default()
                                .entry(shape.join(","))
                                .or_default() += 1;
                        }
                        Stmt::Raw(r) => {
                            let t = r.trim();
                            if t != "/" && t != "}" && !t.starts_with('\\') {
                                *raw_other.entry(t.to_string()).or_default() += 1;
                            }
                        }
                        Stmt::Goto { forward, target } => {
                            let (key, second) = scn_parser::split_goto_target(target);
                            let shape = if second.is_some() {
                                format!("{}{}->", if *forward { ">" } else { "<" }, "<跨场景>")
                            } else if key.starts_with('L') || key.starts_with('R') {
                                format!("{}{}", if *forward { ">" } else { "<" }, "<本地标签>")
                            } else {
                                format!("{}{}", if *forward { ">" } else { "<" }, "<其他?>")
                            };
                            *goto_targets.entry(shape).or_default() += 1;
                        }
                        Stmt::Choice(c) => {
                            *choice_sizes.entry(c.items.len()).or_default() += 1;
                        }
                        Stmt::Assign { value, .. } => {
                            *expr_shapes.entry(expr_kind(value)).or_default() += 1;
                            if matches!(value, Expr::Compound { .. }) {
                                assign_compounds += 1;
                            }
                        }
                        Stmt::Cond { expr, .. } => {
                            *expr_shapes.entry(expr_kind(expr)).or_default() += 1;
                        }
                        _ => {}
                    }
                });
            }
            // 标签在条件块内？
            fn count_labels_in(body: &[Stmt], depth: usize, out: &mut usize) {
                for s in body {
                    match s {
                        Stmt::Label(_) if depth > 0 => *out += 1,
                        Stmt::Cond { body, .. } => count_labels_in(body, depth + 1, out),
                        _ => {}
                    }
                }
            }
            count_labels_in(&scene.body, 0, &mut labels_in_cond);
        }
    }

    println!("\n=== 指令出现次数（{} 种）===", cmd_counts.len());
    for (name, n) in &cmd_counts {
        println!("{name:<14} {n}");
    }

    println!("\n=== 指令参数形状（只列前 3 种形状）===");
    for (name, shapes) in &cmd_shapes {
        let mut v: Vec<_> = shapes.iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
        print!("{name:<14}");
        for (shape, n) in v.iter().take(3) {
            let s = if shape.len() > 70 {
                format!("{}…", &shape[..70])
            } else {
                (*shape).clone()
            };
            print!("  [{n}] {s}");
        }
        println!("  （共 {} 种形状）", shapes.len());
    }

    println!("\n=== 标签 ===");
    println!("顶层标签 {labels_total}，条件块内标签 {labels_in_cond}");

    println!("\n=== goto 目标形态 ===");
    for (k, n) in &goto_targets {
        println!("{k:<16} {n}");
    }

    println!("\n=== 选项块项数分布 ===");
    for (k, n) in &choice_sizes {
        println!("{k} 项 × {n}");
    }

    println!("\n=== 表达式形状 ===");
    for (k, n) in &expr_shapes {
        println!("{k:<10} {n}");
    }
    println!("复合赋值 {assign_compounds}");

    println!("\n=== 其它 Raw（非 / 非 \\）===");
    for (k, n) in raw_other.iter().take(30) {
        println!("{n:>5}  {k:?}");
    }
    if raw_other.is_empty() {
        println!("（无）");
    }

    // 8. 样例：Se / Voice / Bgm / SceneChg / Face / Speaker / Wait / Movie / SelStart / SelNum
    println!("\n=== 各指令前若干条原文样例 ===");
    let interesting = [
        "SE", "VOICE", "BGM", "SCENECHG", "FACE", "SPEAKER", "WAIT", "MOVIE", "SELSTART",
        "SELNUM", "EXIT", "CHAPTER", "RATSHOW", "RATCLEAR", "GFADE", "GCUT", "SESTATECHG",
        "TIMESET", "TIMEADD", "TIMECHECK", "RANDJUMP", "GETRAND", "ITEMWIN", "PARAMWIN",
        "GFLASH", "GSHAKESTART", "GSHAKEOFF", "BMOVE", "SAVELABEL", "FONTSIZE", "FONTCOLOR",
    ];
    for name in interesting {
        if let Some(shapes) = cmd_shapes.get(name) {
            let mut v: Vec<_> = shapes.iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            println!("{name}: {} 种形状，前 5：", shapes.len());
            for (shape, n) in v.iter().take(5) {
                println!("    [{n}] {shape}");
            }
        }
    }

    // 9. 选项块：\SelStart 是否总在块内、选项文本样例
    let mut sel_start_in_block = 0usize;
    let mut sel_num_any = 0usize;
    let mut sample_choice: Option<Vec<String>> = None;
    for (_, script) in &scripts {
        for scene in &script.scenes {
            walk(&scene.body, &mut |s| {
                if let Stmt::Choice(c) = s {
                    for it in &c.items {
                        if let ChoiceItem::Command(cmd) = it {
                            if cmd.is("SelStart") {
                                sel_start_in_block += 1;
                            }
                            if cmd.is("SelNum") {
                                sel_num_any += 1;
                            }
                        }
                    }
                    if sample_choice.is_none() {
                        sample_choice = Some(
                            c.items
                                .iter()
                                .map(|it| match it {
                                    ChoiceItem::Text(t) => format!("T:{t}"),
                                    ChoiceItem::Command(cmd) => {
                                        format!("C:{}", cmd.name)
                                    }
                                    ChoiceItem::Raw(r) => format!("R:{r}"),
                                })
                                .collect(),
                        );
                    }
                }
            });
        }
    }
    println!("\n=== 选项块 ===");
    println!("块内 \\SelStart {sel_start_in_block} 次，块内 \\SelNum {sel_num_any} 次");
    println!("样例选项块：{sample_choice:?}");
}
