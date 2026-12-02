//! 跨文件跳转的**全局可解析性**断言。
//!
//! 这个文件取代了开发期的 6 个一次性侦察程序（`examples/args_recon*.rs`）。
//! 那些程序是为了回答一个问题：
//!
//! > 「能不能把全部 318 个 `.scn` 装进**同一个** VM，让 `XXXX->KEY` 直接穿过去？」
//!
//! 结论（下面逐条断言）：
//!
//! | 观测 | 数量 | 结论 |
//! |---|---:|---|
//! | 场景 ID 全局唯一 | 787 / 787 | 场景 ID 可当**全局主键** |
//! | 跨文件同名标签 | 0 / 726 | 标签可做成**全局表** |
//! | `XXXX->KEY` 全部可解析 | 1238 / 1238 | 跨文件跳转不是「外部事件」 |
//! | 无 `->` 跳转全部可解析 | 985 / 985 | 同文件跳转无悬空 |
//!
//! 这些结论是 [`rt_vm::Vm::add_script`] 这个设计的**前提**，
//! 所以它们必须是可回归的测试，而不是一段再也跑不起来的临时输出。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::ast::Stmt;
use scn_parser::{parse_bytes, split_goto_target, Script};

/// 一条样本。
///
/// 不需要 `hash`：这份测试只关心 AST 层面的形状，不定位具体文件。
struct Sample {
    script: Script,
}

fn load_scripts() -> Option<Vec<Sample>> {
    let dir = data_dir();
    if !dir.join("gadat001.pak").is_file() {
        eprintln!("跳过：{} 下没有真实数据", dir.display());
        return None;
    }
    let archive = HubArchive::open(&dir, 1).expect("打开 gadat001 失败");
    let mut out = Vec::new();
    for entry in archive.entries() {
        let mut r = archive.open_reader(entry).expect("open_reader 失败");
        let mut bytes = Vec::new();
        r.read_to_end(&mut bytes).expect("读取失败");
        if bytes.starts_with(b"ID") {
            if let Ok(s) = parse_bytes(&bytes) {
                out.push(Sample { script: s });
            }
        }
    }
    Some(out)
}

/// 递归遍历语句树。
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

/// 汇总出来的全局索引。
struct GlobalIndex {
    /// 场景 ID → 文件下标。
    scene_file: HashMap<String, usize>,
    /// 标签 → 出现过的文件下标集合。
    label_files: HashMap<String, HashSet<usize>>,
    /// 每个文件自己的标签集。
    file_labels: Vec<HashSet<String>>,
    /// 场景 ID 重复的次数（应为 0）。
    duplicate_scene_ids: usize,
}

fn build_index(samples: &[Sample]) -> GlobalIndex {
    let mut scene_file: HashMap<String, usize> = HashMap::new();
    let mut label_files: HashMap<String, HashSet<usize>> = HashMap::new();
    let mut file_labels: Vec<HashSet<String>> = Vec::new();
    let mut duplicate_scene_ids = 0usize;

    for (fi, sample) in samples.iter().enumerate() {
        let mut fl: HashSet<String> = HashSet::new();
        for sc in &sample.script.scenes {
            if scene_file.insert(sc.id.clone(), fi).is_some() {
                duplicate_scene_ids += 1;
            }
            let mut ls = Vec::new();
            collect_labels(&sc.body, &mut ls);
            for l in ls {
                fl.insert(l);
            }
        }
        for l in &fl {
            label_files.entry(l.clone()).or_default().insert(fi);
        }
        file_labels.push(fl);
    }

    GlobalIndex {
        scene_file,
        label_files,
        file_labels,
        duplicate_scene_ids,
    }
}

// ----------------------------------------------------------------------
// 前提 1：场景 ID 与标签全局唯一 ⇒ 可以当全局主键
// ----------------------------------------------------------------------

#[test]
fn scene_ids_and_labels_are_globally_unique() {
    let Some(samples) = load_scripts() else {
        return;
    };
    let idx = build_index(&samples);

    println!("\n场景 ID {} 个", idx.scene_file.len());
    println!("不同标签 {} 个", idx.label_files.len());

    // 787 个场景 ID 全部唯一 —— 这是 `SceneKey` 用场景 ID 做主键的前提。
    assert_eq!(
        idx.duplicate_scene_ids, 0,
        "场景 ID 必须全局唯一，实际有 {} 个重复",
        idx.duplicate_scene_ids
    );
    assert_eq!(idx.scene_file.len(), 787, "真实数据应有 787 个场景");

    // 0 个跨文件同名标签 —— 这是全局标签表的前提。
    // （`L0690001` 里的 `069` 就是文件号，所以本来就不会重名。）
    let cross_file: Vec<&String> = idx
        .label_files
        .iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(l, _)| l)
        .collect();
    println!("跨文件同名标签 {} 个", cross_file.len());
    assert!(
        cross_file.is_empty(),
        "不应有跨文件同名标签，实际：{cross_file:?}"
    );
    assert_eq!(idx.label_files.len(), 726, "真实数据应有 726 个不同标签");
}

// ----------------------------------------------------------------------
// 前提 2：1238 个 `XXXX->KEY` 与 985 个无 `->` 跳转全部可解析
// ----------------------------------------------------------------------

#[test]
fn every_jump_target_resolves_globally() {
    let Some(samples) = load_scripts() else {
        return;
    };
    let idx = build_index(&samples);

    let mut sec_scene = 0usize;
    let mut sec_label = 0usize;
    let mut sec_nowhere: BTreeMap<String, usize> = BTreeMap::new();
    let mut bare_local_label = 0usize;
    let mut bare_scene = 0usize;
    let mut bare_nowhere: BTreeMap<String, usize> = BTreeMap::new();

    for (fi, sample) in samples.iter().enumerate() {
        for sc in &sample.script.scenes {
            walk(&sc.body, &mut |st| {
                let Stmt::Goto { target, .. } = st else {
                    return;
                };
                let (key, section) = split_goto_target(target);
                let key = key.trim();
                match section {
                    Some(sec) => {
                        let sec = sec.trim();
                        if idx.scene_file.contains_key(sec) {
                            sec_scene += 1;
                        } else if idx.label_files.contains_key(sec) {
                            sec_label += 1;
                        } else {
                            *sec_nowhere.entry(sec.to_string()).or_default() += 1;
                        }
                    }
                    None => {
                        if idx.file_labels[fi].contains(key) {
                            bare_local_label += 1;
                        } else if idx.scene_file.contains_key(key) {
                            bare_scene += 1;
                        } else {
                            *bare_nowhere.entry(key.to_string()).or_default() += 1;
                        }
                    }
                }
            });
        }
    }

    let sec_total = sec_scene + sec_label + sec_nowhere.values().sum::<usize>();
    let bare_total = bare_local_label + bare_scene + bare_nowhere.values().sum::<usize>();

    println!("\n=== `XXXX->KEY`（共 {sec_total}）===");
    println!("KEY 是全局场景 ID：{sec_scene}");
    println!("KEY 是全局标签：{sec_label}");
    println!("解析不到：{}", sec_nowhere.values().sum::<usize>());
    println!("\n=== 无 `->`（共 {bare_total}）===");
    println!("本文件标签：{bare_local_label}");
    println!("全局场景 ID：{bare_scene}");
    println!("解析不到：{}", bare_nowhere.values().sum::<usize>());

    // 数量对得上 recon 的结论，防止解析器/数据变动后悄悄漂移
    assert_eq!(sec_total, 1238, "`XXXX->KEY` 跳转应为 1238 次");
    assert_eq!(bare_total, 985, "无 `->` 跳转应为 985 次");

    // 关键断言：**一个都解析不到**才是设计缺陷。
    // 实测 0 例 ⇒ `Vm::add_script` 装全部脚本后，跨文件跳转全部可穿过去执行。
    assert!(
        sec_nowhere.is_empty(),
        "`XXXX->` 目标应全部可解析，实际解析不到：{sec_nowhere:?}"
    );
    assert!(
        bare_nowhere.is_empty(),
        "无 `->` 跳转应全部可解析，实际解析不到：{bare_nowhere:?}"
    );
    // 场景 ID 与标签的形状不重叠：1212 个指向场景、26 个指向标签
    assert_eq!(sec_scene, 1212, "`->` 指向全局场景 ID 的应为 1212 次");
    assert_eq!(sec_label, 26, "`->` 指向全局标签的应为 26 次");
    assert_eq!(bare_local_label, 958, "无 `->` 且是本文件标签的应为 958 次");
    assert_eq!(bare_scene, 27, "无 `->` 且是场景 ID 的应为 27 次");
}

// ----------------------------------------------------------------------
// 前提 3：`XXXX` 前缀是文件号，不是场景 ID —— 所以不能只看前缀
// ----------------------------------------------------------------------

#[test]
fn arrow_prefix_is_a_file_number_not_a_scene_id() {
    let Some(samples) = load_scripts() else {
        return;
    };
    let idx = build_index(&samples);

    let mut prefix_missing_from_scenes = 0usize;
    let mut section_is_local_scene = 0usize;
    let mut arrow_total = 0usize;

    for sample in &samples {
        for sc in &sample.script.scenes {
            walk(&sc.body, &mut |st| {
                let Stmt::Goto { target, .. } = st else {
                    return;
                };
                let (key, Some(sec)) = split_goto_target(target) else {
                    return;
                };
                arrow_total += 1;
                // `XXXX->` 的前缀不是场景 ID 的形状 —— 它是文件号（0100、9998…）
                if !idx.scene_file.contains_key(key.trim()) {
                    prefix_missing_from_scenes += 1;
                }
                // 而且 `->` 后半段命中的场景**常常就在当前文件里**
                if idx.scene_file.contains_key(sec.trim()) {
                    let in_current = sample.script.scenes.iter().any(|s| s.id == sec.trim());
                    if in_current {
                        section_is_local_scene += 1;
                    }
                }
            });
        }
    }

    println!("\n`XXXX->` 共 {arrow_total} 次");
    println!("前缀 XXXX 不是场景 ID 的次数：{prefix_missing_from_scenes}");
    println!("`->` 后半段是本文件场景的次数：{section_is_local_scene}");

    // 这条断言解释了**为什么** `Vm::resolve` 不能按「前缀定位文件」实现：
    // 前缀（`0100`）几乎从来不是场景 ID，而 `->` 后半段又常常命中**本文件**的场景。
    // 正确做法只有一种：忽略前缀，按「全局场景 ID / 全局标签」解析。
    assert_eq!(
        prefix_missing_from_scenes, arrow_total,
        "`XXXX->` 的前缀应当**从不**是场景 ID（它是文件号）"
    );
    assert!(
        section_is_local_scene > 0,
        "应当存在「`->` 后半段是本文件场景」的情况，否则规则可以简化"
    );
}
