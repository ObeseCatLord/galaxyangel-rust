//! 用真实存档做验收（26…实为 **24** 个，见 `docs/52` §六 6.2）。
//!
//! # 为什么要环境变量
//!
//! 真实存档在开发机的 `D:\ga\save` 与 `D:\ga\save1`，那是**开发机路径**，
//! 不能硬编码进测试（CI 上没有）。所以：
//!
//! ```powershell
//! $env:GA_SAVE_DIR = 'D:\ga'      # 下面直接挂 save\ 与 save1\
//! cargo test --offline -p fmt-save --test real_saves
//! ```
//!
//! 未设置时**跳过**（返回而不是失败）—— 跳过必须是显式的，
//! 所以每个跳过测试都会 `println!` 一行说明，`--nocapture` 能看到。
//!
//! # 只读
//!
//! 本文件**不写** `GA_SAVE_DIR` 下的任何文件。往返验证全在内存里做。

use std::path::{Path, PathBuf};

use fmt_save::{Save, SaveError};

/// 真实存档的两个目录名（`docs/52` §六 6.1）。
const SAVE_DIRS: [&str; 2] = ["save", "save1"];

/// 找出所有真实 `.sav`，按路径排序（顺序固定，失败信息可复现）。
fn real_saves() -> Option<Vec<PathBuf>> {
    let Ok(root) = std::env::var("GA_SAVE_DIR") else {
        println!("跳过：未设置 GA_SAVE_DIR（真实存档测试需要它指向游戏根目录）");
        return None;
    };
    let root = PathBuf::from(root);
    let mut out = Vec::new();
    for dir in SAVE_DIRS {
        let full = root.join(dir);
        let Ok(entries) = std::fs::read_dir(&full) else {
            println!("跳过：{} 不存在或不可读", full.display());
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "sav") {
                out.push(p);
            }
        }
    }
    if out.is_empty() {
        println!("跳过：{}\\save 与 \\save1 里没有 .sav", root.display());
        return None;
    }
    out.sort();
    Some(out)
}

fn rel(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// 验收 4：24 个真实存档全部解析成功
// ---------------------------------------------------------------------------

#[test]
fn real_saves_parse() {
    let Some(files) = real_saves() else { return };

    let mut settings = 0usize;
    let mut progress = 0usize;
    let mut small = 0usize;
    let mut large = 0usize;

    for path in &files {
        let disk =
            std::fs::read(path).unwrap_or_else(|e| panic!("读 {} 失败: {e}", path.display()));
        let save =
            Save::decode(&disk).unwrap_or_else(|e| panic!("{} 解析失败: {e}", path.display()));

        // 顺带把 Z0 头也验一遍：长度与 CRC 必须与真实解压结果一致
        let header = fmt_save::Z0Header::parse(&disk).expect("应当是 Z0 块");
        let payload = save.to_payload();
        assert_eq!(
            payload.len() as u32,
            header.original_size,
            "{} 的长度字段与实际不符",
            path.display()
        );
        assert_eq!(
            fmt_hub::crc32(&payload),
            header.crc32,
            "{} 的 CRC 与实际不符",
            path.display()
        );

        match &save {
            Save::Settings(s) => {
                settings += 1;
                // 所有真实设置档的三个音量都必须是出厂值（docs/52 §二 2.1）
                assert_eq!(
                    s.settings.volumes(),
                    (700, 179, 658),
                    "{} 的音量不是 700/179/658",
                    path.display()
                );
                assert_eq!(s.settings.tex_depth, 32, "{} 的位深不是 32", path.display());
            }
            Save::Progress(p) => {
                progress += 1;
                match payload.len() {
                    881 => small += 1,
                    62_385 => large += 1,
                    other => panic!("{} 是没见过的进度档长度 {other}", path.display()),
                }
                // 时间戳必须自洽（22/22 都在合法范围内）
                assert!(
                    p.time.is_in_range(),
                    "{} 的时间戳超出合法范围: {:?}",
                    path.display(),
                    p.time
                );
                assert_eq!(p.time.year, 2025, "{} 的年份不是 2025", path.display());
                // 记录块的定长字段必须被完整读到
                assert_eq!(p.block1_len, 28, "{}", path.display());
                assert_eq!(p.record_len, 460, "{}", path.display());
                assert_eq!(
                    p.after_record.len(),
                    fmt_save::TRAILER_TAIL_LEN,
                    "{} 的记录块之后不是 399 字节",
                    path.display()
                );
                let trailer = p
                    .trailer()
                    .unwrap_or_else(|| panic!("{} 的尾部应符合 ProgressTrailer 结构", path.display()));
                assert_eq!(trailer.version, fmt_save::gap0::TRAILER_VERSION);
                assert_eq!(trailer.records.len(), fmt_save::gap0::TRAILER_DEFAULT_RECORDS);
                assert_eq!(trailer.to_bytes(), p.after_record);
            }
        }

        println!(
            "{:6} 字节磁盘 → {:6} 字节载荷  {}",
            disk.len(),
            payload.len(),
            rel(path)
        );
    }

    println!(
        "共 {} 个真实存档：设置档 {settings}、进度档 {progress}（881 字节 {small} 个 / 62385 字节 {large} 个）",
        files.len()
    );

    // docs/52 §六 6.2 的实测分布（该文档正文写「26 个」，但它的表格只有 24 行、
    // 且磁盘上确实只有 24 个文件 —— 以实物为准）。
    assert_eq!(files.len(), 24, "真实存档应有 24 个");
    assert_eq!(settings, 2, "设置档应有 2 个（save/ga00、save1/ga00）");
    assert_eq!(progress, 22, "进度档应有 22 个");
    assert_eq!(small, 16, "881 字节的进度档应有 16 个");
    assert_eq!(large, 6, "62385 字节的进度档应有 6 个");
}

// ---------------------------------------------------------------------------
// 验收 5：往返序列化无损
// ---------------------------------------------------------------------------

/// 解析 → 序列化 → **载荷字节完全相同**（24/24）。
#[test]
fn roundtrip_is_lossless() {
    let Some(files) = real_saves() else { return };

    let mut checked = 0usize;
    for path in &files {
        let disk = std::fs::read(path).expect("读失败");
        let original_payload = fmt_save::z0::decode(&disk).expect("解压失败");
        let save = Save::decode(&disk).expect("解析失败");

        let again = save.to_payload();
        assert_eq!(
            again,
            original_payload,
            "{} 往返后载荷不符（{} → {} 字节）",
            path.display(),
            original_payload.len(),
            again.len()
        );

        // 再走一遍磁盘层：结构必须能原样读回
        let redisk = save.encode();
        let reread = Save::decode(&redisk)
            .unwrap_or_else(|e| panic!("{} 写出的字节读不回: {e}", path.display()));
        assert_eq!(reread, save, "{} 结构往返不符", path.display());
        assert_eq!(reread.to_payload(), original_payload, "{}", path.display());

        checked += 1;
    }

    println!("往返无损：{checked}/{} 个真实存档逐字节相同", files.len());
    assert_eq!(checked, 24);
}

/// 磁盘字节本身只有「重新压缩成 stored」这一个差异，长度/CRC 字段必须一致。
#[test]
fn reencoded_disk_header_matches_original() {
    let Some(files) = real_saves() else { return };

    for path in &files {
        let disk = std::fs::read(path).expect("读失败");
        let save = Save::decode(&disk).expect("解析失败");
        let written = save.encode();

        let a = fmt_save::Z0Header::parse(&disk).expect("原文件头");
        let b = fmt_save::Z0Header::parse(&written).expect("写出文件头");
        assert_eq!(a.original_size, b.original_size, "{}", path.display());
        assert_eq!(a.crc32, b.crc32, "{}", path.display());
        // stored 块不压缩，所以磁盘字节一定**变大**（除非原文件本来就几乎不可压）
        assert!(
            written.len() >= a.original_size as usize + 5,
            "{} 写出的磁盘字节 {} 小于载荷 + 一个 stored 块头",
            path.display(),
            written.len()
        );
    }
}

// ---------------------------------------------------------------------------
// 把 docs/52 §五 的统计结论钉进测试
// ---------------------------------------------------------------------------

/// `save\ga02 → ga08` 是同一个周目按时间推进，`flg` 置位数单调增加
/// （24 → 50 → 73 → 96 → 114 → 134 → 138，`docs/52` §五 表）。
///
/// 注意：**不**断言每一步都是严格子集。实测 `ga02 ⊄ ga03`、`ga07 ⊄ ga08`
/// （文档表格里 `ga03 ⊆ ga04 ⊆ ga05 ⊆ ga06 ⊆ ga07` 只对 4/8 相邻对成立，
/// `ga07 ⊄ ga08` 文档自己也写了）。所以这里只钉住**置位数单调不减**这条，
/// 以及文档列出的那 4 个确实成立的子集关系。
#[test]
fn flg_popcount_grows_along_the_playthrough() {
    let Ok(root) = std::env::var("GA_SAVE_DIR") else {
        println!("跳过：未设置 GA_SAVE_DIR");
        return;
    };
    let dir = PathBuf::from(root).join("save");
    if !dir.is_dir() {
        println!("跳过：{} 不存在", dir.display());
        return;
    }

    // 槽号是 1-based（save_file_name(3) == "ga02.sav"），所以 ga02..ga08 是槽 3..=9
    let mut pops = Vec::new();
    for slot in 3..=9u32 {
        let p = dir.join(fmt_save::save_file_name(slot));
        let disk = std::fs::read(&p).unwrap_or_else(|e| panic!("读 {} 失败: {e}", p.display()));
        let save = Save::decode(&disk).expect("解析失败");
        let prog = save.progress().expect("ga02..ga08 应当是进度档");
        pops.push((slot, prog.record.flg_popcount(), prog.record.flg_set_ids()));
    }

    // docs/52 §五 的表：save/ga02..ga08 = 24, 50, 73, 96, 114, 134, 138
    let want = [24u32, 50, 73, 96, 114, 134, 138];
    let got: Vec<u32> = pops.iter().map(|x| x.1).collect();
    assert_eq!(got, want, "置位数应与 docs/52 §五 的表一致");
    assert!(
        got.windows(2).all(|w| w[0] <= w[1]),
        "同一周目推进时置位数应单调不减: {got:?}"
    );

    // 文档明确写成立的子集关系：ga03 ⊆ ga04 ⊆ ga05 ⊆ ga06 ⊆ ga07
    for w in pops.windows(2) {
        let (a, b) = (&w[0].2, &w[1].2);
        // ga02(24) ⊄ ga03(50) 与 ga07⊄ga08 已被文档排除在「严格子集」之外
        // ga03→ga04→ga05→ga06→ga07 这 4 对，即槽 4..=6 起的相邻对
        if (4..=6).contains(&w[0].0) {
            assert!(
                a.iter().all(|f| b.contains(f)),
                "docs/52 §五 记录 ga{:02} ⊆ ga{:02}，实测不成立",
                w[0].0,
                w[1].0
            );
        }
    }
    println!("flg 置位数: {got:?}");
}

/// 22 个进度档的「星期几」必须与「年月日算出来的星期」一致。
///
/// 这是 `docs/52` §1.4 里最硬的一条实测结论（它把 `+0x04..0x14` 认成 `SYSTEMTIME`）。
/// 这里用**纯算术**独立复核一遍，不依赖文件 mtime。
#[test]
fn systemtime_is_consistent() {
    let Some(files) = real_saves() else { return };

    let mut checked = 0usize;
    for path in &files {
        let disk = std::fs::read(path).expect("读失败");
        let save = Save::decode(&disk).expect("解析失败");
        let Some(p) = save.progress() else { continue };
        let t = p.time;

        let want = day_of_week(t.year, t.month, t.day);
        assert_eq!(
            t.day_of_week,
            want,
            "{} 的星期几是 {}，但 {}-{:02}-{:02} 算出来是 {}",
            path.display(),
            t.day_of_week,
            t.year,
            t.month,
            t.day,
            want
        );
        assert!(t.is_in_range(), "{} 时间戳越界: {t:?}", path.display());
        checked += 1;
    }

    println!("SYSTEMTIME 自洽：{checked} 个进度档");
    assert_eq!(checked, 22, "应当核到 22 个进度档");
}

/// 用 Zeller / Sakamoto 公式算星期（0 = 周日，与 `SYSTEMTIME.wDayOfWeek` 同约定）。
///
/// 自己算而不是引依赖：要的就是**独立于**存档数据的第二个来源，
/// 用同一份数据反推自己会变成同义反复。
fn day_of_week(y: u16, m: u16, d: u16) -> u16 {
    // Sakamoto: 1..12 月，返回 0=周日
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = i32::from(y);
    let m = i32::from(m);
    let d = i32::from(d);
    if m < 3 {
        y -= 1;
    }
    let w = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d) % 7;
    u16::try_from(w).expect("0..7")
}

/// `GAS0`（旧格式）在 24 个真实存档里出现 **0** 次 —— 这个「不是它」的结论
/// 与「是 GAS1/GAP0」同样重要（`docs/52` §七 U6）。
#[test]
fn no_real_save_uses_gas0() {
    let Some(files) = real_saves() else { return };

    for path in &files {
        let disk = std::fs::read(path).expect("读失败");
        let payload = fmt_save::z0::decode(&disk).expect("解压失败");
        assert_ne!(
            &payload[..4],
            b"GAS0",
            "{} 竟然是 GAS0 —— 与 docs/52 §七 U6 矛盾",
            path.display()
        );
        assert!(
            matches!(&payload[..4], b"GAS1" | b"GAP0"),
            "{} 的魔数不在预期内: {:02X?}",
            path.display(),
            &payload[..4]
        );
        // 反向确认：Save 层也不该把它当 GAS0
        assert!(
            !matches!(Save::decode(&disk), Err(SaveError::LegacyGas0)),
            "{}",
            path.display()
        );
    }
}
