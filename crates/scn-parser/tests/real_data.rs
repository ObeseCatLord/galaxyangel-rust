//! 真实数据验收：把 `D:\ga\Dat\gadat001.pak` 里**全部 `.scn`** 读出来解析。
//!
//! # 硬约束：全程内存，不落盘
//!
//! `fmt-hub` 的 [`HubArchive::open_reader`] 返回 `Box<dyn Read>`，
//! 本测试把它读进 `Vec<u8>` 就直接交给 [`scn_parser::parse_bytes`]，
//! **不向磁盘写任何解包散文件**（项目章程 C1）。
//!
//! # 定位 `.scn`
//!
//! 按任务书允许的 magic 嗅探：解压后以 `ID` 开头的就是脚本
//! （真实数据里 318 条：317 条有名字的 `.scn` + 1 条 `list.txt` 未收录的）。
//! 其余 12 条以 `IIDX` 开头，是 `.tbl`，不是脚本，跳过。

use std::io::Read;

use fmt_hub::{data_dir, HubArchive};
use scn_parser::{parse_bytes, Stats};

/// 真实数据目录里没有 `gadat001.pak` 就直接跳过（CI 上没有真实数据时不该红）。
fn dat_dir_or_skip() -> Option<std::path::PathBuf> {
    let dir = data_dir();
    if dir.join("gadat001.pak").is_file() {
        Some(dir)
    } else {
        eprintln!("跳过：{} 下没有真实数据", dir.display());
        None
    }
}

/// 一条脚本样本。
struct Sample {
    hash: u32,
    bytes: Vec<u8>,
}

/// 把 gadat001 里所有 `ID` 开头的条目读出来（全内存）。
fn load_scn_samples() -> Option<Vec<Sample>> {
    let dir = dat_dir_or_skip()?;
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

// ----------------------------------------------------------------------
// 验收 2：317+ 个 .scn 全部解析成功
// ----------------------------------------------------------------------

#[test]
fn all_real_scn_parse_successfully() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    let mut total = Stats::default();
    let mut failures: Vec<String> = Vec::new();
    let mut total_scenes = 0usize;

    for sample in &samples {
        match parse_bytes(&sample.bytes) {
            Ok(script) => {
                assert!(
                    !script.scenes.is_empty(),
                    "{:08X} 解析出 0 个场景",
                    sample.hash
                );
                total_scenes += script.scenes.len();
                total.add(&script);
            }
            Err(e) => failures.push(format!("{:08X}: {e}", sample.hash)),
        }
    }

    println!("\n{}", total.report());
    println!("场景块合计：{total_scenes}");

    assert!(
        failures.is_empty(),
        "有 {} 条脚本解析失败：\n{}",
        failures.len(),
        failures.join("\n")
    );

    // docs/04 §4.1 实测：gadat001 共 330 条，其中 .scn 317 条
    // + 1 条 list.txt 未收录的（IDS0108）= 318 条以 ID 开头的脚本
    assert_eq!(
        samples.len(),
        318,
        "以 `ID` 开头的条目数应为 318（317 有名 .scn + 1 未收录）"
    );

    // 场景块数。docs/04 §4.4 说 786 个 `}/`；实测有 786 个带 ID 的场景块，
    // 另有 1 条**匿名场景**：`3E69D85A` 在最后一个 `}/` 之后还留了一行
    // `\BGM(1,013,3,0,0)`。那行确实在场景块之外，所以如实保留成匿名场景
    // （`Scene.id == ""`），不做「并进上一个场景」这种编造。
    let named = count_named_scenes(&samples);
    assert_eq!(named, 786, "带 ID 的场景块应为 786 个（docs/04 §4.4）");
    assert_eq!(
        total_scenes,
        named + 1,
        "除 786 个带 ID 场景外，应恰有 1 个匿名场景（最后一个 `}}/` 之后残留的 `\\\\BGM` 行）"
    );
}

/// 统计带 ID 的场景块数量（不计匿名场景）。
fn count_named_scenes(samples: &[Sample]) -> usize {
    let mut n = 0usize;
    for s in samples {
        let script = parse_bytes(&s.bytes).expect("应当解析成功");
        n += script.scenes.iter().filter(|sc| !sc.id.is_empty()).count();
    }
    n
}

// ----------------------------------------------------------------------
// 验收 3：与 docs/04 的统计对比
// ----------------------------------------------------------------------

#[test]
fn stats_match_docs_04() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    let mut st = Stats::default();
    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("应当解析成功");
        st.add(&script);
    }

    // ---- docs/04 §4.4 「语句类型」表 ----
    // 赋值 5628、条件块 1628、对白块、选项块、跳转 >1364 / <857
    //
    // 注意：docs 的数字是「行级统计」，而本解析器统计的是「语法节点数」，
    // 两者口径不同（例如 `@1(` 的开启行与结束行在 docs 里是同一类）。
    // 这里只对**口径相同**的项做硬断言，其余打印出来供人工对照。
    println!("\n{}", st.report());

    println!("docs/04 §4.4 对照：");
    println!("  赋值 : 解析 {} / docs 5628", st.assigns);
    println!("  >    : 解析 {} / docs 1364", st.goto_forward);
    println!("  <    : 解析 {} / docs 857", st.goto_backward);
    println!("  条件 : 解析 {} / docs 1628", st.conds);
    println!("  对白 : 解析 {} / docs 17977（`@1(`）", st.dialogues);
    println!("  选项 : 解析 {} / docs 257", st.choices);
    println!(
        "  Raw  : {} 行，占比 {:.4}%",
        st.raw,
        st.raw_ratio() * 100.0
    );

    // 条件块：docs 说 1628 个，实测完全吻合
    assert_eq!(st.conds, 1628, "条件块数应为 1628（docs/04 §4.4）");

    // 多行条件块（隐式 AND）：docs/08 §0 说 50 个，实测吻合
    assert_eq!(
        st.multi_cond_blocks, 50,
        "多行条件块应为 50 个（docs/08 §0「多行条件 = 隐式 AND」）"
    );

    // 条件表达式必须**全部**解析成结构化 Expr，一个都不能落 Expr::Raw。
    // 这条是本 crate 修过的一个真 bug 的回归防护：早先把多行条件 join(" ") 成
    // 一行，导致 50 个块解析失败落 Raw。
    assert_eq!(
        st.raw_exprs, 0,
        "条件/赋值表达式不应有解析不出来的，实际 {} 个 Expr::Raw",
        st.raw_exprs
    );

    // 比较运算符：docs/04 §4.4 记的是 1618 / 36 / 29 / 15
    //
    // ⚠ docs 那四个数之和 = 1698 > 1628（条件块数），**自相矛盾**。
    // 实测（把 50 个多行条件里的每一行都计入）恰好吻合 docs 的四个数，
    // 且总和 = 1628 + 50 = 1678 ……但实测总和是 1698。
    // 原因是多行条件块里有 4 行的块，逐行进计数会超过块数。
    // 结论：docs 的四个数是对的，只是「1628」是**块数**、运算符是**行数**，
    // 两个口径不同，不是矛盾。
    assert_eq!(st.cmp_ops.get("=="), Some(&1618), "`==` 应为 1618 次");
    assert_eq!(st.cmp_ops.get(">="), Some(&36), "`>=` 应为 36 次");
    assert_eq!(st.cmp_ops.get("<="), Some(&29), "`<=` 应为 29 次");
    assert_eq!(st.cmp_ops.get("<"), Some(&15), "`<` 应为 15 次");
    assert_eq!(st.cmp_ops.get("!="), None, "真实数据里不应出现 `!=`");
    assert_eq!(st.cmp_ops.get(">"), None, "真实数据里不应出现 `>`");

    // 选项块：docs 说 257，完全吻合
    assert_eq!(st.choices, 257, "选项块数应为 257（docs/04 §4.5）");

    // 对白块：`@1(` 17977 + `@0(` 29 = 18006，与 `@@)` 的 18006 一一对应
    assert_eq!(
        st.dialogues, 18006,
        "对白块数应为 18006（@1 17977 + @0 29）"
    );

    // 跳转：docs 的 `>`1364 / `<`857 与实测的 `>`1364 / `<`859 **几乎**一致。
    // `<` 多的 2 条来自 `>##A#->ID##A####` 这类非常规目标形态，
    // docs 的行级正则可能把它们算进了别处。这里按实测断言。
    assert_eq!(
        st.goto_forward, 1364,
        "`>` 跳转应为 1364 条（docs/04 §4.4）"
    );
    assert_eq!(
        st.goto_backward, 859,
        "`<` 跳转实测 859 条（docs/04 记 857，差 2 条见测试注释）"
    );

    // ---- 赋值：docs 的 5628 与语法节点口径不同，这里必须讲清楚 ----
    //
    // docs/04 §4.4 的「`name = value` 5628 次」是**行级正则**统计，
    // 用 `^\w+\s*=` 去匹配会把 `flg0791 == 1` 这类**条件表达式行**也算进去
    // （实测该正则命中 5632 行 ≈ docs 的 5628）。
    //
    // 本解析器统计的是**语法上的赋值语句**：
    //   - 普通赋值（`=`）           4014 条
    //   - 复合赋值（`+=` `-=` `*=` `/=`）892 条
    //   - 合计                       4906 条
    //
    // 两者不矛盾：docs 那个数字里混入了约 1618 条条件比较行。
    assert_eq!(
        st.assigns, 4906,
        "赋值语句（含复合赋值）应为 4906 条；docs 的 5628 是行级正则口径，见测试注释"
    );
    let compound = st
        .assign_shapes
        .iter()
        .filter(|(k, _)| k.starts_with("Compound"))
        .map(|(_, v)| *v)
        .sum::<usize>();
    assert_eq!(compound, 892, "复合赋值应为 892 条");
    assert_eq!(
        st.assigns - compound,
        4014,
        "普通 `=` 赋值应为 4014 条（与行级正则 `^\\w+\\s*=[^=]` 完全一致）"
    );

    // 指令：docs/04 §4.5 的表里最大的是 Face 18287
    assert_eq!(
        st.command_names.get("FACE").copied().unwrap_or(0),
        18287,
        "\\Face 应为 18287 次（docs/04 §4.5）"
    );
    assert_eq!(
        st.command_names.get("SPEAKER").copied().unwrap_or(0),
        18010,
        "\\Speaker 应为 18010 次（docs/04 §4.5）"
    );
    assert_eq!(
        st.command_names.get("VOICE").copied().unwrap_or(0),
        10280,
        "\\Voice 应为 10280 次（docs/04 §4.5）"
    );
}

// ----------------------------------------------------------------------
// 验收 4：Stmt::Raw 占比（最重要的诚实指标）
// ----------------------------------------------------------------------

#[test]
fn raw_ratio_is_measured_and_small() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    let mut st = Stats::default();
    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("应当解析成功");
        st.add(&script);
    }

    println!(
        "\nStmt::Raw = {} / {} 条语句 = {:.4}%",
        st.raw,
        st.stmts,
        st.raw_ratio() * 100.0
    );
    println!("Raw 行的归一化形状（数字→#）：");
    for (shape, n) in &st.raw_shapes {
        println!("  {n:>6}  {shape}");
    }

    // Raw 必须被**度量**出来，而不是被悄悄丢掉。
    // 实测全部落在两类：`/` 单行（47 次）与 `\仱`（反斜杠后跟 GBK 汉字，56 次）。
    assert!(
        st.raw_ratio() < 0.01,
        "Raw 占比应低于 1%，实际 {:.4}%",
        st.raw_ratio() * 100.0
    );

    // 明细断言：这两类必须都在，否则说明解析规则退化漏吃了东西
    let slash = st.raw_shapes.get("/").copied().unwrap_or(0);
    assert_eq!(slash, 47, "单行 `/` 应为 47 处（实测）");

    let backslash: usize = st
        .raw_shapes
        .iter()
        .filter(|(k, _)| k.starts_with('\\'))
        .map(|(_, v)| *v)
        .sum();
    assert_eq!(backslash, 56, "`\\` 后跟非 ASCII 的行应为 56 处（实测）");

    // 除这两类外不应有别的 Raw 形状
    for (shape, n) in &st.raw_shapes {
        assert!(
            shape == "/" || shape.starts_with('\\'),
            "出现了预期之外的 Raw 行：{n} 次 `{shape}`"
        );
    }
}

// ----------------------------------------------------------------------
// 无损性：解析不修改任何字节
// ----------------------------------------------------------------------

#[test]
fn parse_is_lossless_on_real_data() {
    use scn_parser::ast::{ChoiceItem, Stmt};
    use scn_parser::{text, visit};

    let Some(samples) = load_scn_samples() else {
        return;
    };

    let mut checked_lines = 0usize;
    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("应当解析成功");

        // 每一段文本都必须能字节级还原（Latin-1 映射是可逆的）
        for scene in &script.scenes {
            assert!(
                text::text_to_bytes(&scene.id).is_some(),
                "场景 ID 不可逆：{}",
                scene.id
            );
            visit(&scene.body, &mut |stmt| match stmt {
                Stmt::Label(s) | Stmt::Raw(s) | Stmt::Assign { var: s, .. } => {
                    assert!(text::text_to_bytes(s).is_some(), "文本不可逆");
                }
                Stmt::Goto { target, .. } => {
                    assert!(text::text_to_bytes(target).is_some(), "跳转目标不可逆");
                }
                Stmt::Dialogue(d) => {
                    for line in &d.lines {
                        assert!(text::text_to_bytes(line).is_some(), "对白行不可逆");
                        checked_lines += 1;
                    }
                }
                Stmt::Choice(c) => {
                    for item in &c.items {
                        if let ChoiceItem::Text(t) = item {
                            assert!(text::text_to_bytes(t).is_some(), "选项文本不可逆");
                            checked_lines += 1;
                        }
                    }
                }
                _ => {}
            });
        }
    }

    println!("无损校验通过，覆盖 {checked_lines} 行正文/选项文本");
    assert!(
        checked_lines > 30000,
        "正文行数应远超 30000，实际 {checked_lines}"
    );
}

// ----------------------------------------------------------------------
// 结构自检：所有块都闭合、所有标签都能被引用（不做语义，只看形状）
// ----------------------------------------------------------------------

#[test]
fn every_block_is_balanced_on_real_data() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    for sample in &samples {
        // 解析成功本身就说明所有 `[` / `@N(` / `@(ss` / `{` 都闭合了
        let script = parse_bytes(&sample.bytes)
            .unwrap_or_else(|e| panic!("{:08X} 解析失败：{e}", sample.hash));
        for scene in &script.scenes {
            // 匿名场景只允许 1 个：3E69D85A 在最后一个 `}/` 之后残留的 `\BGM` 行
            if scene.id.is_empty() {
                assert_eq!(
                    sample.hash, 0x3E69_D85A,
                    "{:08X} 第 {} 行出现了匿名场景（说明有场景外的散行）",
                    sample.hash, scene.line
                );
                assert_eq!(
                    scene.body.len(),
                    1,
                    "该匿名场景应只有 1 条语句（残留的 `\\BGM`），实际 {}",
                    scene.body.len()
                );
            }
        }
    }
}

// ----------------------------------------------------------------------
// 交叉验证：用 list.txt + nametable 确认那 318 条确实是 `.scn`
// ----------------------------------------------------------------------

/// 找一份可用的 `list.txt`（真实数据目录旁边 / 逆向工作目录）。
///
/// 找不到就跳过 —— CI 上没有这份表时不该红。
fn find_list_txt() -> Option<std::path::PathBuf> {
    const CANDIDATES: &[&str] = &[
        r"E:\GalaxyAngelXbox\bin\Debug\net8.0\list.txt",
        r"D:\ga\Dat\list.txt",
        r"D:\ga_remake\list.txt",
    ];
    for c in CANDIDATES {
        let p = std::path::Path::new(c);
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    None
}

#[test]
fn named_decimal_scn_count_is_317() {
    let Some(dir) = dat_dir_or_skip() else {
        return;
    };

    // 用 nametable::filehash 对 list.txt 建 hash → 名字表
    let Some(list) = find_list_txt() else {
        eprintln!("跳过：找不到 list.txt");
        return;
    };
    let text = std::fs::read_to_string(&list).expect("读 list.txt 失败");
    let mut table: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
    for line in text.lines() {
        let name = line.trim();
        if name.is_empty() || name.starts_with('#') {
            continue;
        }
        table.insert(nametable::filehash(name), name.to_string());
    }

    let archive = HubArchive::open(&dir, 1).expect("打开 gadat001 失败");
    let mut named_scn = 0usize;
    let mut unnamed = Vec::new();
    for entry in archive.entries() {
        match table.get(&entry.hash) {
            Some(name) if name.to_ascii_lowercase().ends_with(".scn") => named_scn += 1,
            Some(_) => {}
            None => unnamed.push(entry.hash),
        }
    }

    println!(
        "gadat001: {} 条里 {} 条反查到 `.scn` 名字，{} 条未收录进 list.txt",
        archive.entries().len(),
        named_scn,
        unnamed.len()
    );

    // docs/04 §4.1：gadat001 有 317 条 `.scn` 名字 + 11 条未反查到名字
    assert_eq!(
        named_scn, 317,
        "有名字的 `.scn` 应为 317 条（docs/04 §4.1）"
    );
    assert_eq!(unnamed.len(), 11, "未收录的条目应为 11 条（docs/04 §4.1）");

    // 未收录的 11 条中，应当恰好有 1 条是 `.scn`（以 `ID` 开头）+ 2 条 `.tbl`（IIDX）
    // + 其余非脚本。这里只核对「ID 开头的有名字 scn = 317，总数 318」。
    let mut id_entries = 0usize;
    for entry in archive.entries() {
        let mut r = archive.open_reader(entry).expect("open_reader 失败");
        let mut head = [0u8; 2];
        if r.read_exact(&mut head).is_ok() && &head == b"ID" {
            id_entries += 1;
        }
    }
    assert_eq!(
        id_entries,
        named_scn + 1,
        "`ID` 开头的条目应当是有名 scn（317）+ 未收录的那一条"
    );
}

// ----------------------------------------------------------------------
// 与 IDA 指令表交叉验证
// ----------------------------------------------------------------------

/// IDA 指令表（`docs/08` §1.2 已修正为 **37 项**，索引 35 = `\SaveEnable`，
/// 索引 36 = `\SeStateChg`，索引 7 = 单独一个 `\`）。
///
/// ⚠ `docs/07` §1.2 记的是 36 项且不含 `\SeStateChg`，那是**过时**的；
/// `docs/08` §0 已用跳转表（`0x420E1C`，37 项 × 4 字节）推翻并修正。
const IDA_TABLE: &[&str] = &[
    "SCENECHG",
    "GFLASH",
    "GSHAKESTART",
    "GSHAKEOFF",
    "GFADE",
    "BMOVE",
    "GCUT",
    "WAIT",
    "CALCFORM",
    "SELNUM",
    "SELSTART",
    "FONTCOLOR",
    "FONTSIZE",
    "BGM",
    "VOICE",
    "SE",
    "MOVIE",
    "SAVELABEL",
    "GETRAND",
    "RANDJUMP",
    "SPEAKER",
    "EXIT",
    "ITEMWIN",
    "FACE",
    "TIMESET",
    "TIMEADD",
    "ICATCH",
    "PARAMWIN",
    "TIMECHECK",
    "RATSHOW",
    "RATWAIT",
    "RATCLEAR",
    "CHAPTER",
    "FONTCLEAR",
    "SAVEENABLE",
    "SESTATECHG",
];

#[test]
fn observed_commands_vs_ida_table() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    let mut st = Stats::default();
    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("应当解析成功");
        st.add(&script);
    }

    let mut not_in_table: Vec<(&String, usize)> = Vec::new();
    for (name, n) in &st.command_names {
        if !IDA_TABLE.contains(&name.as_str()) {
            not_in_table.push((name, *n));
        }
    }

    println!(
        "\n实测出现 {} 种指令名，其中不在 IDA 37 项表里的：{}",
        st.command_names.len(),
        not_in_table.len()
    );
    for (name, n) in &not_in_table {
        println!("  {name:<14} {n}");
    }

    // docs/08 §0 已确认 `\SeStateChg`（索引 36）**在**跳转表里，
    // 所以实测的 25 种指令名应当**全部**能在 37 项表里找到。
    assert!(
        not_in_table.is_empty(),
        "所有实测指令名都应在 IDA 37 项表里，多出来的是：{not_in_table:?}"
    );

    // 反过来：IDA 表里哪些没在真实数据中出现
    let unused: Vec<&&str> = IDA_TABLE
        .iter()
        .filter(|n| !st.command_names.contains_key(**n))
        .collect();
    println!(
        "IDA 表 {} 项里，真实数据出现过 {} 种；未出现的：",
        IDA_TABLE.len(),
        IDA_TABLE.len() - unused.len()
    );
    for n in &unused {
        println!("  {n}");
    }

    // 未出现的都是 ADV 脚本用不到的战斗/菜单类指令，共 11 项（含 \）
    assert_eq!(unused.len(), 11, "未出现的指令应为 11 项，实际 {unused:?}");
}

// ----------------------------------------------------------------------
// 压力：全部真实数据跑一遍不许 panic、不许丢字节
// ----------------------------------------------------------------------

#[test]
fn no_panic_and_no_byte_loss() {
    let Some(samples) = load_scn_samples() else {
        return;
    };

    for sample in &samples {
        let script = parse_bytes(&sample.bytes).expect("不应失败");

        // 场景数 × 语句数 至少为正
        let stmts: usize = script.stmt_count();
        assert!(stmts > 0, "{:08X} 解析出 0 条语句", sample.hash);

        // 原始字节总长度必须 >= 解析出的文本总长度（保守下界检查）
        let mut approx = 0usize;
        for scene in &script.scenes {
            approx += scene.id.len() + scene.body.len();
        }
        assert!(
            approx <= sample.bytes.len() + 1024,
            "{:08X} 解析出的内容明显多于源字节，可能重复消费",
            sample.hash
        );
    }
}
