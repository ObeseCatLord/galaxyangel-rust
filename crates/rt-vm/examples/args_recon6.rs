//! 只读侦察 #6：评估「把全部 318 个脚本装进同一个 VM」是否可行。
//!
//! 前提：787 个场景 ID 全局唯一、无重名（recon2 已证）。
//! 问题：`XXXX->KEY` 的 KEY 有多少能解析成「全局某个场景」或「全局某个标签」？
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon6`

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

    // 全局场景 ID 集
    let mut scene_file: HashMap<&str, usize> = HashMap::new();
    // 全局标签 -> 出现的文件集合
    let mut label_files: HashMap<&str, Vec<usize>> = HashMap::new();
    // 每文件：标签 -> (场景, pc 未知)
    let mut file_labels: Vec<HashMap<String, String>> = Vec::new();

    for (fi, (_, s)) in scripts.iter().enumerate() {
        let mut fl: HashMap<String, String> = HashMap::new();
        for sc in &s.scenes {
            scene_file.insert(sc.id.as_str(), fi);
            let mut ls = Vec::new();
            collect_labels(&sc.body, &mut ls);
            for l in ls {
                fl.entry(l.clone()).or_insert_with(|| sc.id.clone());
            }
        }
        for l in fl.keys() {
            let leak: &str = Box::leak(l.clone().into_boxed_str());
            label_files.entry(leak).or_default().push(fi);
        }
        file_labels.push(fl);
    }
    println!("全局场景 {} 个，全局不同标签 {} 个", scene_file.len(), label_files.len());

    let mut sec_scene = 0usize;
    let mut sec_label_one_file = 0usize;
    let mut sec_label_multi_file = 0usize;
    let mut sec_nowhere = 0usize;
    let mut nowhere_keys: BTreeMap<String, usize> = BTreeMap::new();
    let mut label_multi_examples: Vec<String> = Vec::new();

    let mut bare_local_label = 0usize;
    let mut bare_scene = 0usize;
    let mut bare_nowhere = 0usize;

    for (fi, (h, s)) in scripts.iter().enumerate() {
        for sc in &s.scenes {
            walk(&sc.body, &mut |st| {
                let Stmt::Goto { target, .. } = st else {
                    return;
                };
                let (key, section) = split_goto_target(target);
                let key = key.trim();
                match section {
                    Some(sec) => {
                        let sec = sec.trim();
                        if scene_file.contains_key(sec) {
                            sec_scene += 1;
                        } else if let Some(files) = label_files.get(sec) {
                            if files.len() == 1 {
                                sec_label_one_file += 1;
                            } else {
                                sec_label_multi_file += 1;
                                if label_multi_examples.len() < 10 {
                                    label_multi_examples.push(format!(
                                        "{h:08X} 场景 {} 跳 {key}->{sec}，标签出现在文件 {files:?}",
                                        sc.id
                                    ));
                                }
                            }
                        } else {
                            sec_nowhere += 1;
                            *nowhere_keys.entry(sec.to_string()).or_default() += 1;
                        }
                    }
                    None => {
                        if file_labels[fi].contains_key(key) {
                            bare_local_label += 1;
                        } else if scene_file.contains_key(key) {
                            bare_scene += 1;
                        } else {
                            bare_nowhere += 1;
                            *nowhere_keys.entry(key.to_string()).or_default() += 1;
                        }
                    }
                }
            });
        }
    }

    println!("\n=== `XXXX->KEY`（共 {}）===", sec_scene + sec_label_one_file + sec_label_multi_file + sec_nowhere);
    println!("KEY 是全局场景 ID：{sec_scene}");
    println!("KEY 是标签，且只在 1 个文件里：{sec_label_one_file}");
    println!("KEY 是标签，出现在多个文件：{sec_label_multi_file}");
    println!("KEY 彻底找不到：{sec_nowhere}");
    for e in &label_multi_examples {
        println!("  {e}");
    }

    println!("\n=== 无 `->`（共 {}）===", bare_local_label + bare_scene + bare_nowhere);
    println!("本文件标签：{bare_local_label}");
    println!("全局场景 ID：{bare_scene}");
    println!("彻底找不到：{bare_nowhere}");

    println!("\n=== 找不到的键 ===");
    for (k, n) in &nowhere_keys {
        println!("  {k} × {n}");
    }

    // 关键风险：跨文件同名标签会不会让「按标签解析」出错？
    let mut cross_file_same_label = 0usize;
    for (l, files) in &label_files {
        if files.len() > 1 {
            cross_file_same_label += 1;
            if cross_file_same_label <= 5 {
                println!("跨文件同名标签 {l} 出现在 {} 个文件", files.len());
            }
        }
    }
    println!("\n跨文件同名标签 {cross_file_same_label} 个 / 共 {} 个", label_files.len());
}
