//! 真实数据回归测试：直接读 `D:\ga\Dat`（**只读**，不落盘任何解包文件）。
//!
//! 目录不存在时整组测试跳过（`cargo test --offline` 在无数据机器上仍然全绿）。

use std::path::PathBuf;

use fmt_hub::{data_dir, HubArchive};
use fmt_tbl::{iidx_hash, Iidx};

/// 真实资源目录；不存在就跳过。
fn dat_dir() -> Option<PathBuf> {
    let dir = data_dir();
    if dir.join("gadat000.pak").is_file() {
        Some(dir)
    } else {
        None
    }
}

/// 按文件名从容器里取一条载荷（容器 hash 是小写文件名的 [`iidx_hash`]）。
fn load(archive: &HubArchive, name: &str) -> Option<Vec<u8>> {
    let h = iidx_hash(&name.to_ascii_lowercase());
    let e = archive.find_by_hash(h)?;
    archive.read_all(e).ok()
}

/// 从 `dat\xxx.pak+yyy.tbl` 这种值里拆出 `(容器号, 文件名)`。
fn split_path(value: &str) -> Option<(u32, String)> {
    // dat\gadat000.pak+Adv.tbl
    let rest = value.strip_prefix("dat\\")?;
    let (pak, file) = rest.split_once(".pak+")?;
    let id: u32 = pak.strip_prefix("gadat")?.parse().ok()?;
    Some((id, file.to_string()))
}

// ---------------------------------------------------------------- 1. ga_base.tbl

#[test]
fn ga_base_tbl_has_five_sections_and_62_keys() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 0).expect("打开 gadat000");
    let raw = load(&arch, "ga_base.tbl").expect("ga_base.tbl 必须在 gadat000 里");

    assert_eq!(&raw[..4], b"IIDX");
    assert_eq!(raw.len(), 3565, "解压后字节数（docs/11 §3）");

    let t = Iidx::parse(&raw).expect("合法 IIDX");
    assert_eq!(t.sections(), ["BASE", "TEX32", "TEX16", "PARAM", "SLG"]);
    assert_eq!(t.len(), 62);

    // 段 hash 与文档一致
    assert_eq!(t.section_hash("BASE"), Some(0x1B42_E9D7));
    assert_eq!(t.section_hash("ADV"), None, "ga_base.tbl 里没有 ADV 段");

    // 全局资源目录：ADV → Adv.tbl 的文件名
    let adv = t.get_str("TEX32", "ADV").expect("TEX32.ADV");
    assert_eq!(adv, "dat\\gadat000.pak+Adv.tbl");
    // TEX16 的同一个键指向 16 位版
    assert_eq!(
        t.get_str("TEX16", "ADV").as_deref(),
        Some("dat\\gadat000.pak+Adv16.tbl")
    );

    // 数字设置也是字符串
    assert_eq!(t.get("BASE", "TIMER_EVENTS"), Some(&b"60"[..]));
    assert_eq!(t.get_int("BASE", "TIMER_EVENTS"), Some(60));
    assert_eq!(t.get_int("PARAM", "NUM_HEROINES"), Some(6));
    assert_eq!(t.get_int("SLG", "BIGBOSS"), Some(1));

    // 目录前缀型值（以 + 结尾，调用方自己拼文件名）
    assert_eq!(t.get("BASE", "SE"), Some(&b"dat\\gadat012.pak+"[..]));
}

// ---------------------------------------------------------------- 2. 沿 ADV 走两层

#[test]
fn follow_adv_to_adv_tbl_and_list_keys() {
    let Some(dir) = dat_dir() else { return };
    let base = load(&HubArchive::open(&dir, 0).unwrap(), "ga_base.tbl").unwrap();
    let base = Iidx::parse(&base).unwrap();

    // 第一层：ga_base.tbl:TEX32.ADV → "dat\gadat000.pak+Adv.tbl"
    let (pak_id, file) = split_path(&base.get_str("TEX32", "ADV").unwrap()).unwrap();
    assert_eq!(pak_id, 0);
    assert_eq!(file, "Adv.tbl");

    // 第二层：Adv.tbl
    let arch = HubArchive::open(&dir, pak_id).unwrap();
    let raw = load(&arch, &file).expect("Adv.tbl");
    assert_eq!(raw.len(), 1572);
    let t = Iidx::parse(&raw).expect("合法 IIDX");
    assert_eq!(t.sections(), ["ADV"]);
    assert_eq!(t.len(), 40);

    // 12 个命名键（docs/11 §4.2）
    for (key, want) in [
        ("PATH", "dat\\gadat032.pak+"),
        ("TALK_WIN", "pawwin.t32"),
        ("FACE_WIN", "pafwin.t32"),
        ("PLACE_WIN", "papwin.t32"),
        ("SEL_WIN1", "paswin1.t32"),
        ("SEL_WIN2", "paswin2.t32"),
        ("ITEM_WIN", "paiwin.t32"),
        ("BS_WIN", "pabwin.t32"),
        ("TELOP_WIN", "patel.t32"),
        ("SEL_BAR1", "pasbar.t32"),
        ("SEL_BAR2", "pasel.t32"),
    ] {
        assert_eq!(
            t.get_str("ADV", key).as_deref(),
            Some(want),
            "Adv.tbl:{key}"
        );
    }
    // 键可以是纯数字串
    assert_eq!(t.get_str("ADV", "001").as_deref(), Some("paitm00.t32"));
    assert_eq!(t.entries_in("ADV").filter(|e| e.name.is_some()).count(), 12);

    // TIME_WIN / SEMICOLON 都**不在** Adv.tbl 里（只在 map.tbl 的 ADV 段）
    assert!(t.get("ADV", "SEMICOLON").is_none());
    assert!(t.get("ADV", "TIME_WIN").is_none());

    // 前 28 条是 ordinal 条目：键是稀疏下标，没有名字
    let ord: Vec<_> = t.entries_in("ADV").filter(|e| e.name.is_none()).collect();
    assert_eq!(ord.len(), 28);
    assert_eq!(ord[0].key, 0);
    assert_eq!(ord[0].value, b"pacsr.tan");
    assert_eq!(ord[27].key, 0x1B);
    assert_eq!(t.get_by_index("ADV", 13), Some(&b"pabtn11.t32"[..]));
}

// ---------------------------------------------------------------- 3. map.tbl 的 ADV 段

#[test]
fn map_tbl_holds_semicolon_and_time_win() {
    let Some(dir) = dat_dir() else { return };
    let Some(raw) = load(&HubArchive::open(&dir, 0).unwrap(), "map.tbl") else {
        return;
    };
    let t = Iidx::parse(&raw).expect("合法 IIDX");
    assert_eq!(
        t.sections(),
        ["CHARA", "BLOCK1", "BLOCK2", "BLOCK3", "BLOCK4", "ADV", "MAP"]
    );
    assert_eq!(t.len(), 407);

    assert_eq!(t.get_str("ADV", "SEMICOLON").as_deref(), Some("Patsc.t32"));
    assert_eq!(t.get_str("ADV", "TALK_WIN").as_deref(), Some("Pawwin.t32"));
    assert_eq!(t.get_str("ADV", "TIME_WIN").as_deref(), Some("Patwin.t32"));
    // 时间数字是 named 条目（键是字符串 "0".."9"，不是下标）
    assert_eq!(t.get_str("ADV", "0").as_deref(), Some("Pat0.t32"));
    assert_eq!(t.get_str("ADV", "9").as_deref(), Some("Pat9.t32"));
    // 章节立绘
    assert_eq!(t.get_str("CHARA", "0_0").as_deref(), Some("pmchr0_0.t32"));
}

// ---------------------------------------------------------------- 4. 矩形在 T32 头里

/// 读 T32 头：`+0x0C posX`、`+0x10 posY`、`+0x14 W`、`+0x18 H`（LE，PC old 分支）。
fn t32_rect(data: &[u8]) -> Option<(i32, i32, u32, u32)> {
    if data.len() < 0x1C {
        return None;
    }
    if !matches!(&data[..4], b"T32 " | b"4444" | b"1555") {
        return None;
    }
    let i = |o: usize| i32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
    let u = |o: usize| u32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
    Some((i(0x0C), i(0x10), u(0x14), u(0x18)))
}

#[test]
fn adv_window_rects_come_from_t32_headers() {
    let Some(dir) = dat_dir() else { return };
    let arch0 = HubArchive::open(&dir, 0).unwrap();
    let adv = load(&arch0, "adv.tbl").expect("Adv.tbl");
    let t = Iidx::parse(&adv).unwrap();

    let path = t.get_str("ADV", "PATH").unwrap(); // dat\gadat032.pak+
    let (pak_id, _) = split_path(&format!("{path}Adv.tbl")).unwrap();
    let arch = HubArchive::open(&dir, pak_id).unwrap();

    // docs/11 §6.2 的实测矩形表
    let want = [
        ("TALK_WIN", (122, 341, 504u32, 134u32)),
        ("FACE_WIN", (15, 341, 108, 124)),
        ("PLACE_WIN", (12, 5, 236, 43)),
        ("ITEM_WIN", (211, 91, 217, 216)),
        ("SEL_WIN1", (117, 144, 406, 116)),
        ("SEL_WIN2", (117, 119, 406, 166)),
        ("BS_WIN", (61, 7, 523, 454)),
        ("TELOP_WIN", (61, 79, 519, 329)),
    ];
    for (key, rect) in want {
        let file = t.get_str("ADV", key).expect(key);
        let raw = load(&arch, &file).unwrap_or_else(|| panic!("{key} → {file} 读不到"));
        assert_eq!(t32_rect(&raw), Some(rect), "{key} → {file} 的 T32 头矩形");
    }

    // TIME_WIN 与 SEMICOLON 只在 map.tbl 里
    let map = load(&arch0, "map.tbl").unwrap();
    let mt = Iidx::parse(&map).unwrap();
    for (key, file, rect) in [
        ("TIME_WIN", "Patwin.t32", (3, 31, 134u32, 52u32)),
        ("SEMICOLON", "Patsc.t32", (84, 63, 3, 11)),
    ] {
        assert_eq!(
            mt.get_str("ADV", key).as_deref(),
            Some(file),
            "map.tbl:{key}"
        );
        let raw = load(&arch, &file.to_ascii_lowercase()).expect(file);
        assert_eq!(t32_rect(&raw), Some(rect), "{key} → {file} 的 T32 头矩形");
    }

    // 16 位版共用同一套布局（色深变了，矩形不变）
    let adv16 = load(&arch0, "Adv16.tbl").expect("Adv16.tbl");
    let t16 = Iidx::parse(&adv16).unwrap();
    let talk16 = t16.get_str("ADV", "TALK_WIN").unwrap(); // cawwin.t32
    assert_eq!(talk16, "cawwin.t32");
    let (pak16, _) =
        split_path(&format!("{}Adv16.tbl", t16.get_str("ADV", "PATH").unwrap())).unwrap();
    let arch16 = HubArchive::open(&dir, pak16).unwrap();
    let raw = load(&arch16, &talk16).expect("cawwin.t32");
    assert_eq!(&raw[..4], b"4444", "16 位版 magic");
    assert_eq!(t32_rect(&raw), Some((122, 341, 504, 134)));
}

// ---------------------------------------------------------------- 5. 全库哈希自检

#[test]
fn every_named_key_and_section_name_hashes_correctly() {
    let Some(dir) = dat_dir() else { return };

    let mut blocks = 0usize;
    let mut named = 0usize;
    let mut ordinal = 0usize;

    for pak_id in [0u32, 1, 2, 20] {
        let Ok(arch) = HubArchive::open(&dir, pak_id) else {
            continue;
        };
        for e in arch.entries() {
            // blob 判定：太小的跳过，太大的（音频）跳过
            if e.size < 0x20 || e.size > 1 << 21 {
                continue;
            }
            let Ok(raw) = arch.read_all(e) else { continue };
            if raw.len() < 4 || &raw[..4] != b"IIDX" {
                continue;
            }
            let Ok(t) = Iidx::parse(&raw) else { continue };
            blocks += 1;

            for s in t.section_list() {
                assert_eq!(
                    iidx_hash(s.name),
                    s.hash,
                    "段名 hash 不符: {} @pak{pak_id}",
                    s.name
                );
            }
            for r in t.records() {
                if r.name_off == 0 {
                    ordinal += 1;
                    assert_eq!(r.id, r.key, "ordinal 条目 id 应等于 key");
                } else {
                    named += 1;
                    assert_eq!(r.id, u32::MAX, "named 条目的 id 恒为 -1");
                }
            }
        }
    }

    // 全库规模（docs/11 §1.4）：1249 块 / 14550 named / 301801 ordinal
    assert!(blocks >= 1000, "IIDX 块数偏少: {blocks}");
    assert!(named >= 14000, "named 条目偏少: {named}");
    assert!(ordinal >= 300_000, "ordinal 条目偏少: {ordinal}");
}

/// 逐条核对 named 条目的键（单独一个测试，失败信息更清楚）。
///
/// **默认忽略**：要解压全库 22930 个条目，约 180 秒。
/// 需要时手动跑：`cargo test --offline -p fmt-tbl --test real_data -- --ignored`
/// 日常 CI 跑其余的 5 个快速用例即可。
#[test]
#[ignore = "全库扫描约 180 秒，用 --ignored 手动运行"]
fn named_keys_match_hash_of_their_names() {
    let Some(dir) = dat_dir() else { return };
    let mut checked = 0usize;
    // 扫描**全部** IPF 容器：named 条目分散在整个库里，
    // 只挑几个容器会把总数低估（docs/11 的全库统计是 14550）。
    for pak_id in 0u32..200 {
        let Ok(arch) = HubArchive::open(&dir, pak_id) else {
            continue;
        };
        for e in arch.entries() {
            if e.size < 0x20 || e.size > 1 << 21 {
                continue;
            }
            let Ok(raw) = arch.read_all(e) else { continue };
            if raw.len() < 4 || &raw[..4] != b"IIDX" {
                continue;
            }
            let Ok(t) = Iidx::parse(&raw) else { continue };
            for entry in t.entries() {
                if let Some(name) = entry.name {
                    assert_eq!(
                        fmt_tbl::key_hash(name),
                        entry.key,
                        "键不符: {name} @pak{pak_id}"
                    );
                    checked += 1;
                }
            }
        }
    }
    if checked > 0 {
        assert!(checked >= 14000, "named 条目偏少: {checked}");
    }
}
