//! 只读侦察 #5：`XXXX->IDSyyyy` 到底是不是**总是跨文件**。
//!
//! `docs/08` §3.5 说 `XXXX` 是**目标文件名**（`{4位}.scn`），并称「0/406 匹配当前
//! IDS 号」。本 crate 必须确认这一点，因为它决定 `<X->IDyyy` 是否可以直接在
//! 本文件内解析（如果 `->` 总是换文件，那就必须先交控制权）。
//!
//! 运行：`cargo run -p rt-vm --offline --example args_recon5`

use std::collections::{BTreeMap, HashMap};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use nametable::filehash;
use scn_parser::ast::Stmt;
use scn_parser::{parse_bytes, split_goto_target, Script};

const LIST_CANDIDATES: &[&str] = &[
    r"E:\GalaxyAngelXbox\bin\Debug\net8.0\list.txt",
    r"D:\ga\Dat\list.txt",
    r"D:\ga_remake\list.txt",
];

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

fn main() {
    let scripts = load_scripts();

    // hash -> 文件名（来自 list.txt）
    let mut names: HashMap<u32, String> = HashMap::new();
    for cand in LIST_CANDIDATES {
        let p = std::path::Path::new(cand);
        if !p.is_file() {
            continue;
        }
        let text = std::fs::read_to_string(p).expect("读 list.txt 失败");
        for line in text.lines() {
            let n = line.trim();
            if n.is_empty() || n.starts_with('#') {
                continue;
            }
            names.insert(filehash(n), n.to_string());
        }
        println!("名字表来自 {cand}（{} 条）", names.len());
        break;
    }

    // 每个脚本的文件名主干（4 位数字）
    let mut stem: HashMap<u32, String> = HashMap::new();
    let mut unnamed = 0usize;
    for (h, _) in &scripts {
        match names.get(h) {
            Some(n) => {
                let base = n.rsplit(['/', '\\']).next().unwrap_or(n);
                let s = base.split('.').next().unwrap_or(base).to_string();
                stem.insert(*h, s);
            }
            None => unnamed += 1,
        }
    }
    println!("脚本 {} 份，其中 {unnamed} 份没有文件名", scripts.len());

    // 1) `XXXX` 是否 = 本文件号
    let mut same_file = 0usize;
    let mut other_file = 0usize;
    let mut no_name = 0usize;
    let mut same_file_samples: Vec<String> = Vec::new();

    // 2) section 是否是**本文件**的场景 ID
    let mut sec_in_own_file = 0usize;
    let mut sec_other_file = 0usize;
    let mut own_samples: Vec<String> = Vec::new();

    // 3) 有多少脚本含多个场景、并存在跨场景 `->`
    let mut multi_scene_files = 0usize;

    // 4) 不带 `->` 的跨场景标签跳转（前面 recon 已发现 4 例）
    let mut cross_scene_label = 0usize;

    for (h, script) in &scripts {
        if script.scenes.len() > 1 {
            multi_scene_files += 1;
        }
        let own_scenes: std::collections::HashSet<&str> =
            script.scenes.iter().map(|s| s.id.as_str()).collect();
        // 文件级标签
        let mut file_labels: HashMap<String, String> = HashMap::new();
        for sc in &script.scenes {
            fn cl(body: &[Stmt], out: &mut Vec<String>) {
                for s in body {
                    match s {
                        Stmt::Label(n) => out.push(n.clone()),
                        Stmt::Cond { body, .. } => cl(body, out),
                        _ => {}
                    }
                }
            }
            let mut ls = Vec::new();
            cl(&sc.body, &mut ls);
            for l in ls {
                file_labels.entry(l).or_insert_with(|| sc.id.clone());
            }
        }

        for sc in &script.scenes {
            walk(&sc.body, &mut |s| {
                let Stmt::Goto { target, .. } = s else {
                    return;
                };
                let (key, section) = split_goto_target(target);
                match section {
                    Some(sec) => {
                        match stem.get(h) {
                            Some(st) if st == key.trim() => {
                                same_file += 1;
                                if same_file_samples.len() < 10 {
                                    same_file_samples
                                        .push(format!("{h:08X} 文件 {st} 场景 {} 跳 {key}->{sec}", sc.id));
                                }
                            }
                            Some(_) => other_file += 1,
                            None => no_name += 1,
                        }
                        if own_scenes.contains(sec.trim()) {
                            sec_in_own_file += 1;
                            if own_samples.len() < 10 {
                                own_samples.push(format!(
                                    "{h:08X} 场景 {} 跳 {key}->{sec}（section 本文件有）",
                                    sc.id
                                ));
                            }
                        } else {
                            sec_other_file += 1;
                        }
                    }
                    None => {
                        if let Some(owner) = file_labels.get(key) {
                            if owner != &sc.id {
                                cross_scene_label += 1;
                            }
                        }
                    }
                }
            });
        }
    }

    println!("\n=== `XXXX->` 的 XXXX 与「本文件名主干」 ===");
    println!("相同（同文件跳转）：{same_file}");
    println!("不同（跨文件跳转）：{other_file}");
    println!("无文件名可比：{no_name}");
    for s in &same_file_samples {
        println!("  {s}");
    }

    println!("\n=== `->` 的 section 是否是**本文件**场景 ID ===");
    println!("是本文件场景：{sec_in_own_file}");
    println!("不是本文件场景：{sec_other_file}");
    for s in &own_samples {
        println!("  {s}");
    }

    println!("\n多场景文件 {multi_scene_files} 个；无 `->` 的跨场景标签跳转 {cross_scene_label} 次");

    // 5) 各文件场景数分布
    let mut dist: BTreeMap<usize, usize> = BTreeMap::new();
    for (_, s) in &scripts {
        *dist.entry(s.scenes.len()).or_default() += 1;
    }
    println!("\n=== 每文件场景数分布 ===");
    for (k, n) in dist {
        println!("  {k} 个场景 × {n} 个文件");
    }

    // 6) 派生：文件名主干 → 场景 ID 的关系
    println!("\n=== 文件名主干 vs 场景 ID 前缀 ===");
    let mut ok = 0usize;
    let mut bad = 0usize;
    let mut samples: Vec<String> = Vec::new();
    for (h, s) in &scripts {
        let Some(st) = stem.get(h) else { continue };
        let pred = s.scenes.iter().all(|sc| {
            let digits: String = sc.id.chars().filter(|c| c.is_ascii_digit()).collect();
            digits.starts_with(st)
        });
        if pred {
            ok += 1;
        } else {
            bad += 1;
            if samples.len() < 10 {
                samples.push(format!(
                    "{h:08X} 文件 {st} 场景 {:?}",
                    s.scenes.iter().map(|x| &x.id).take(6).collect::<Vec<_>>()
                ));
            }
        }
    }
    println!("场景 ID 以文件名主干开头：{ok} 个文件 / 否 {bad} 个");
    for s in &samples {
        println!("  {s}");
    }
}


trait UnzipDummy<'a> {
    fn unzip_dummy(self) -> (HashMap<&'a str, ()>, ());
}

impl<'a, I: Iterator<Item = &'a str>> UnzipDummy<'a> for I {
    fn unzip_dummy(self) -> (HashMap<&'a str, ()>, ()) {
        let mut m = HashMap::new();
        for x in self {
            m.insert(x, ());
        }
        (m, ())
    }
}
