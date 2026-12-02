//! 只读侦察 #4：确认 `>` / `<` 的**解析作用域**是「整个文件」而非「当前场景」。
//!
//! 依据：`sub_41F0A0` 无 `->` 时 `OpenSection(当前文件号)` + `GetIntFromKey(键)`，
//! 而 IIDX 里 `IDS0627 → 0`、`L0690001 → 344` **同处一个 section**，键与偏移都是
//! **文件级绝对**的。⇒ 跳到别的场景里的标签是合法的。
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon4`

use std::collections::{BTreeMap, HashMap};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::ast::Stmt;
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

fn collect_labels(body: &[Stmt], out: &mut Vec<String>) {
    for s in body {
        match s {
            Stmt::Label(n) => out.push(n.clone()),
            Stmt::Cond { body, .. } => collect_labels(body, out),
            _ => {}
        }
    }
}

fn main() {
    let scripts = load_scripts();
    println!("脚本 {} 份", scripts.len());

    // 文件级标签表：hash -> label -> Vec<scene_id>
    let mut file_labels: HashMap<u32, HashMap<String, Vec<String>>> = HashMap::new();
    let mut file_scenes: HashMap<u32, Vec<String>> = HashMap::new();
    for (h, s) in &scripts {
        let mut labels: HashMap<String, Vec<String>> = HashMap::new();
        for sc in &s.scenes {
            let mut ls = Vec::new();
            collect_labels(&sc.body, &mut ls);
            for l in ls {
                labels.entry(l).or_default().push(sc.id.clone());
            }
        }
        file_labels.insert(*h, labels);
        file_scenes.insert(*h, s.scenes.iter().map(|sc| sc.id.clone()).collect());
    }

    // 跨场景同名标签
    let mut cross_scene_dup = 0usize;
    let mut cross_scene_dup_examples: Vec<String> = Vec::new();
    for (h, labels) in &file_labels {
        for (l, scenes) in labels {
            if scenes.len() > 1 {
                cross_scene_dup += 1;
                if cross_scene_dup_examples.len() < 10 {
                    cross_scene_dup_examples.push(format!("{h:08X} 标签 {l} 出现在场景 {scenes:?}"));
                }
            }
        }
    }
    println!("\n跨场景重名标签 {cross_scene_dup} 个");
    for e in &cross_scene_dup_examples {
        println!("  {e}");
    }

    // 无 arrow 的跳转：在「本场景」找不到但在「本文件其它场景」能找到的
    let mut local_only = 0usize;
    let mut other_scene = 0usize;
    let mut as_scene_id = 0usize;
    let mut nowhere = 0usize;
    let mut nowhere_list: BTreeMap<String, usize> = BTreeMap::new();
    let mut other_scene_jumps: Vec<String> = Vec::new();

    // 带 arrow 的跳转：目标文件是否就是本文件？
    let mut arrow_same_file = 0usize;
    let mut arrow_other_file = 0usize;
    let mut arrow_same_file_examples: Vec<String> = Vec::new();
    let mut arrow_section_is_scene_in_target: BTreeMap<String, usize> = BTreeMap::new();

    for (h, script) in &scripts {
        let labels = &file_labels[h];
        let scenes = &file_scenes[h];
        for sc in &script.scenes {
            let mut own: Vec<String> = Vec::new();
            collect_labels(&sc.body, &mut own);
            walk(&sc.body, &mut |s| {
                let Stmt::Goto { forward, target } = s else {
                    return;
                };
                let (key, section) = split_goto_target(target);
                match section {
                    Some(sec) => {
                        // `XXXX->IDSyyyy`：XXXX = 目标文件名主干
                        let file_key = key.trim();
                        // 本文件的 4 位编号取自任意场景 ID 中间那段？改用 hash 无法判断，
                        // 只能看「目标 section 是否恰是本文件的场景 ID」
                        if scenes.iter().any(|x| x == sec) {
                            *arrow_section_is_scene_in_target
                                .entry(format!("section {sec} 是某个文件的场景"))
                                .or_default() += 1;
                        }
                        let _ = file_key;
                        arrow_other_file += 1;
                    }
                    None => {
                        if own.iter().any(|l| l == key) {
                            local_only += 1;
                        } else if let Some(scs) = labels.get(key) {
                            if scs.is_empty() {
                                nowhere += 1;
                            } else {
                                other_scene += 1;
                                if other_scene_jumps.len() < 15 {
                                    other_scene_jumps.push(format!(
                                        "{h:08X} 场景 {} {} {key} → 其它场景 {scs:?}",
                                        sc.id,
                                        if *forward { ">" } else { "<" }
                                    ));
                                }
                            }
                        } else if scenes.iter().any(|x| x == key) {
                            as_scene_id += 1;
                        } else {
                            nowhere += 1;
                            *nowhere_list.entry(key.to_string()).or_default() += 1;
                        }
                    }
                }
            });
        }
    }

    println!("\n=== 无 `->` 跳转的解析作用域 ===");
    println!("本场景标签命中 {local_only}");
    println!("同文件其它场景标签命中 {other_scene}");
    println!("按场景 ID 命中 {as_scene_id}");
    println!("彻底找不到 {nowhere}");
    for (k, n) in &nowhere_list {
        println!("  找不到 {k} × {n}");
    }
    for e in &other_scene_jumps {
        println!("  {e}");
    }

    println!("\n=== 带 `->` 跳转 ===");
    println!("总数 {arrow_other_file}（未区分同/异文件）");
    for (k, n) in &arrow_section_is_scene_in_target {
        println!("  {k} × {n}");
    }
    let _ = (arrow_same_file, arrow_same_file_examples);

    // 检查：`>XXXX->IDSyyyy` 的 XXXX 与「当前文件里场景 ID 的数字段」关系
    println!("\n=== `XXXX->` 的文件号来源核对 ===");
    let mut prefix_matches_any_scene = 0usize;
    let mut prefix_not_any = 0usize;
    let mut samples: Vec<String> = Vec::new();
    for (h, script) in &scripts {
        for sc in &script.scenes {
            walk(&sc.body, &mut |s| {
                if let Stmt::Goto { target, .. } = s {
                    let (key, Some(sec)) = split_goto_target(target) else {
                        return;
                    };
                    // 当前文件里所有场景 ID 的「4 位数字」段
                    let digits: Vec<String> = script
                        .scenes
                        .iter()
                        .filter_map(|x| {
                            let d: String = x.id.chars().filter(|c| c.is_ascii_digit()).collect();
                            d.get(..4).map(|z| z.to_string())
                        })
                        .collect();
                    if digits.iter().any(|d| d == key.trim()) {
                        prefix_matches_any_scene += 1;
                    } else {
                        prefix_not_any += 1;
                        if samples.len() < 12 {
                            samples.push(format!(
                                "{h:08X} 场景 {} 跳 {key}->{sec}；本文件场景数字段 {digits:?}",
                                sc.id
                            ));
                        }
                    }
                }
            });
        }
    }
    println!("前缀 = 本文件某场景的 4 位数字段：{prefix_matches_any_scene}");
    println!("前缀 ≠ 本文件任何场景数字段：{prefix_not_any}");
    for s in &samples {
        println!("  {s}");
    }
}
