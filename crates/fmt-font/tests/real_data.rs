//! 真实数据回归：用容器里的 `Font.tbl` 验证本 crate 的常量。
//!
//! `Font.tbl` 是 IIDX 格式（`fmt-tbl` 解析），7 段 29 条。
//! 这里校验的是 [`fmt_font::layout::FONT_COLORS`] 与 `FONT_COLOR` 段**逐项一致** ——
//! 色表抄错一个数，`\c(n)` 就会渲染成错误的颜色，而且很难靠眼睛发现。
//!
//! 目录不存在时整组测试跳过（无数据的机器上 `cargo test --offline` 仍然全绿）。

use std::path::PathBuf;

use fmt_hub::{data_dir, HubArchive};
use fmt_tbl::{iidx_hash, Iidx};

use fmt_font::layout::FONT_COLORS;

/// 真实资源目录；不存在就跳过。
fn dat_dir() -> Option<PathBuf> {
    let dir = data_dir();
    if dir.join("gadat000.pak").is_file() {
        Some(dir)
    } else {
        None
    }
}

/// 按文件名从容器里取一条载荷。
fn load(archive: &HubArchive, name: &str) -> Option<Vec<u8>> {
    let h = iidx_hash(&name.to_ascii_lowercase());
    let e = archive.find_by_hash(h)?;
    archive.read_all(e).ok()
}

/// 取 `Font.tbl` 的原始字节。
fn font_tbl_bytes() -> Option<Vec<u8>> {
    let dir = dat_dir()?;
    let archive = HubArchive::open(&dir, 0).ok()?;
    load(&archive, "Font.tbl")
}

#[test]
fn font_tbl_parses_with_seven_sections() {
    let Some(bytes) = font_tbl_bytes() else {
        return;
    };
    let t = Iidx::parse(&bytes).expect("Font.tbl 应能被 fmt-tbl 解析");
    let mut names = t.sections();
    names.sort_unstable();
    assert_eq!(
        names,
        vec![
            "CIRCLE",
            "FONT_COLOR",
            "FONT_EX",
            "HEART",
            "RETURN",
            "TALK",
            "TRIANGLE"
        ],
        "Font.tbl 的段集合与 docs 记录不符"
    );
}

#[test]
fn font_color_section_matches_our_table_exactly() {
    let Some(bytes) = font_tbl_bytes() else {
        return;
    };
    let t = Iidx::parse(&bytes).expect("解析");

    // 逐下标读出 Font.tbl 的 FONT_COLOR，与 crate 里的常量比对
    for (idx, expected) in FONT_COLORS.iter().enumerate() {
        let raw = t
            .get_by_index("FONT_COLOR", idx as u32)
            .unwrap_or_else(|| panic!("FONT_COLOR 缺少下标 {idx}"));
        let text = String::from_utf8_lossy(raw);
        let parsed = u32::from_str_radix(text.trim_start_matches("0x"), 16)
            .unwrap_or_else(|_| panic!("FONT_COLOR[{idx}] 不是十六进制：{text:?}"));
        assert_eq!(
            parsed, *expected,
            "FONT_COLOR[{idx}] 应为 {expected:#08X}，Font.tbl 里是 {parsed:#08X}"
        );
    }
}

#[test]
fn font_ex_maps_color_index_to_an_icon() {
    let Some(bytes) = font_tbl_bytes() else {
        return;
    };
    let t = Iidx::parse(&bytes).expect("解析");

    // FONT_EX 用与 FONT_COLOR 相同的下标，但值是图标名。
    // 这是「\c(n) 不只换色」的直接证据。
    let pairs: [(u32, &str); 5] = [
        (1, "HEART"),
        (2, "RETURN"),
        (3, "TALK"),
        (4, "CIRCLE"),
        (5, "TRIANGLE"),
    ];
    for (idx, want) in pairs {
        let got = t
            .get_by_index("FONT_EX", idx)
            .map(|v| String::from_utf8_lossy(v).to_string());
        assert_eq!(got.as_deref(), Some(want), "FONT_EX[{idx}] 应为 {want}");
    }
}

#[test]
fn icon_sections_point_at_t32_or_tan_files() {
    let Some(bytes) = font_tbl_bytes() else {
        return;
    };
    let t = Iidx::parse(&bytes).expect("解析");

    // 这些是图标/数字用的图集，**不是正文**字模（见 docs/17）。
    for (section, want) in [
        ("TALK", "gigaiji3.tan"),
        ("TRIANGLE", "gigaiji5.t32"),
        ("HEART", "pjfont00.t32"),
        ("CIRCLE", "gigaiji4.t32"),
        ("RETURN", "pjfont01.t32"),
    ] {
        let got = t.get_str(section, "File");
        assert_eq!(got.as_deref(), Some(want), "{section}.File 应为 {want}");
    }
}

#[test]
fn icon_org_offsets_are_recorded() {
    let Some(bytes) = font_tbl_bytes() else {
        return;
    };
    let t = Iidx::parse(&bytes).expect("解析");

    // RETURN 的 OrgX/OrgY = (1,6)，其余为 (0,3)：图标相对单元格的像素偏移。
    assert_eq!(t.get_int("RETURN", "OrgX"), Some(1));
    assert_eq!(t.get_int("RETURN", "OrgY"), Some(6));
    for section in ["TALK", "TRIANGLE", "HEART", "CIRCLE"] {
        assert_eq!(t.get_int(section, "OrgX"), Some(0), "{section}.OrgX");
        assert_eq!(t.get_int(section, "OrgY"), Some(3), "{section}.OrgY");
    }
}
