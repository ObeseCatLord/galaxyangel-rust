//! 真实资源验证：从 `D:\ga\Dat` 经 `fmt-hub` 读出贴图条目再解码。
//!
//! 原则：
//!
//! * 原始 `*.pak` / `*.pNN` **只读**，全程不落散文件；
//! * 数据目录不存在时**跳过**（`return`），不制造假失败；
//! * 大范围扫描一律「只读前若干字节」，只对取样条目做完整解码。
//!
//! 手动跑全量（4701 条）：
//! ```text
//! cargo test --offline --release -p fmt-image -- --ignored full_scan
//! ```

mod common;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use fmt_image::{DecodeOptions, Header, ImageKind, Surface, Tbm16Layout};

/// 本作含贴图的容器（docs/03 §1.3）。
const TEXTURE_PAKS: [u32; 5] = [30, 31, 32, 41, 42];

/// 默认取样：每种 (magic, colorBits) 组合取多少条。
const PER_KEY_LIMIT: usize = 16;
/// TBM 16bpp 分歧裁决的取样条数。
const TBM16_LIMIT: usize = 60;

/// 一条取样：容器号 + hash + 已读出的载荷。
struct Sample {
    pak: u32,
    hash: u32,
    kind: ImageKind,
    color_bits: Option<u32>,
    payload: Vec<u8>,
}

/// 分组键：`TBM ` 还要按 `colorBits` 分开（16 与 24 是两种像素格式）。
fn key_of(kind: ImageKind, color_bits: Option<u32>) -> (ImageKind, u32) {
    (kind, color_bits.unwrap_or(0))
}

fn same_key(kind: ImageKind, bits: Option<u32>, want_kind: ImageKind, want_bits: Option<u32>) -> bool {
    kind == want_kind && bits == want_bits
}

/// 只读头部，拿到 (kind, colorBits)；不完整就返回 `None`。
fn peek(archive: &fmt_hub::HubArchive, entry: &fmt_hub::Entry) -> Option<(ImageKind, Option<u32>)> {
    use std::io::Read;
    let mut reader = archive.open_reader(entry).ok()?;
    let mut head = [0u8; 0x28];
    reader.read_exact(&mut head).ok()?;
    let kind = Surface::sniff(&head)?;
    let bits = if kind == ImageKind::Tbm {
        Some(u32::from_le_bytes([
            head[0x20], head[0x21], head[0x22], head[0x23],
        ]))
    } else {
        None
    };
    Some((kind, bits))
}

/// 取样：只对通过 `want` 的条目读完整载荷，每组上限 `limit`。
fn sample_filtered<F>(limit: usize, want: F) -> Vec<Sample>
where
    F: Fn(ImageKind, Option<u32>) -> bool,
{
    let mut out = Vec::new();
    let mut seen: BTreeMap<(ImageKind, u32), usize> = BTreeMap::new();
    for pak in TEXTURE_PAKS {
        let Some(archive) = common::open(pak) else {
            return Vec::new();
        };
        for entry in archive.entries() {
            let Some((kind, bits)) = peek(&archive, entry) else {
                continue;
            };
            if !want(kind, bits) {
                continue;
            }
            let key = key_of(kind, bits);
            let n = seen.entry(key).or_default();
            if *n >= limit {
                continue;
            }
            *n += 1;
            out.push(Sample {
                pak,
                hash: entry.hash,
                kind,
                color_bits: bits,
                payload: common::payload(&archive, entry),
            });
        }
    }
    out
}

/// 默认取样集合（进程内只读一次；几个测试共用，避免重复解压）。
fn samples() -> &'static [Sample] {
    static CACHE: OnceLock<Vec<Sample>> = OnceLock::new();
    CACHE.get_or_init(|| sample_filtered(PER_KEY_LIMIT, |_, _| true))
}

/// TBM 16bpp 取样集合。
fn tbm16_samples() -> &'static [Sample] {
    static CACHE: OnceLock<Vec<Sample>> = OnceLock::new();
    CACHE.get_or_init(|| {
        sample_filtered(TBM16_LIMIT, |kind, bits| {
            same_key(kind, bits, ImageKind::Tbm, Some(16))
        })
    })
}

/// 结构自校验：偏移表紧贴头部、末块终点等于载荷长度（docs/03 §3.2 / §3.3）。
fn assert_layout(header: &Header, data: &[u8], ctx: &str) {
    use fmt_image::BLOCK_HEADER_LEN;

    let table_end = header.table_offset + 4 * header.parts as usize;
    let first = u32::from_le_bytes(
        data[header.table_offset..header.table_offset + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!(
        first as usize, table_end,
        "{ctx}: 首块偏移应紧贴偏移表（0x{table_end:X}）"
    );

    let mut max_end = 0u64;
    for (i, tile) in header.tiles(data).enumerate() {
        let tile = tile.unwrap_or_else(|e| panic!("{ctx}: 第 {i} 块解析失败: {e}"));
        // 每块必须落在画布内（实测 4701/4701 成立，所以这里可以当断言用）
        assert!(
            tile.x as u64 + tile.width as u64 <= header.width as u64
                && tile.y as u64 + tile.height as u64 <= header.height as u64,
            "{ctx}: 第 {i} 块越出画布"
        );
        assert_eq!(
            tile.pixels.len(),
            tile.pitch * tile.height as usize,
            "{ctx}: 第 {i} 块像素长度与 pitch*h 不符"
        );
        assert_eq!(tile.pitch % 4, 0, "{ctx}: 第 {i} 块行距未 4 字节对齐");
        let expect_end = u64::from(tile.offset) + BLOCK_HEADER_LEN as u64 + tile.pixels.len() as u64;
        assert_eq!(tile.end(), expect_end, "{ctx}: 第 {i} 块终点计算不一致");
        max_end = max_end.max(tile.end());
    }
    assert_eq!(
        max_end as usize,
        data.len(),
        "{ctx}: 末块终点应精确等于载荷长度（实测无尾部填充）"
    );
}

// ----------------------------------------------------------------------
// 验收 2：magic 分布（流式只读 4 字节，不解整条）
// ----------------------------------------------------------------------

#[test]
fn magic_distribution_matches_spec() {
    if common::dat_dir().is_none() {
        println!("跳过：找不到 {}", fmt_hub::DEFAULT_DAT_DIR);
        return;
    }

    let mut counts: BTreeMap<ImageKind, usize> = BTreeMap::new();
    let mut other = 0usize;
    let mut total = 0usize;

    for pak in TEXTURE_PAKS {
        let archive = common::open(pak).expect("打开容器");
        for entry in archive.entries() {
            total += 1;
            match Surface::sniff(&common::magic(&archive, entry)) {
                Some(kind) => *counts.entry(kind).or_default() += 1,
                None => other += 1,
            }
        }
    }

    println!("gadat030/031/032/041/042 共 {total} 条；贴图按 magic 分布：");
    for (kind, n) in &counts {
        println!("  {:>5} : {n}", kind.label());
    }
    println!("  非贴图 : {other}");

    assert_eq!(counts.get(&ImageKind::T32).copied(), Some(1987), "T32  条数");
    assert_eq!(
        counts.get(&ImageKind::T32_4444).copied(),
        Some(1064),
        "4444 条数"
    );
    assert_eq!(
        counts.get(&ImageKind::T32_1555).copied(),
        Some(898),
        "1555 条数"
    );
    assert_eq!(counts.get(&ImageKind::Tbm).copied(), Some(752), "TBM  条数");
    assert_eq!(counts.values().sum::<usize>(), 4701, "贴图条目总数");
    assert_eq!(other, total - 4701, "非贴图条目数");
}

/// 同目录里的非贴图类型（RAT / PRM / TAN）不能被误判成贴图。
#[test]
fn sniff_rejects_non_texture_payloads() {
    if common::dat_dir().is_none() {
        return;
    }
    let archive = common::open(32).expect("容器");
    let mut seen: BTreeMap<[u8; 4], usize> = BTreeMap::new();
    for entry in archive.entries() {
        let m = common::magic(&archive, entry);
        if Surface::sniff(&m).is_none() {
            *seen.entry(m).or_default() += 1;
        }
    }
    println!("gadat032 里被 sniff 拒绝的前缀：{seen:?}");

    assert!(
        seen.contains_key(b"RAT "),
        "gadat032 应当含 RAT 条目（实测 479 条）"
    );
    for magic in [*b"RAT ", *b"PRM ", *b"TAN ", *b"BM80"] {
        assert_eq!(
            Surface::sniff(&magic),
            None,
            "{:?} 不是贴图，不能被 sniff 认下",
            String::from_utf8_lossy(&magic)
        );
    }
}

// ----------------------------------------------------------------------
// 验收 3：至少解码 10 张真实贴图
// ----------------------------------------------------------------------

#[test]
fn decodes_at_least_ten_real_textures() {
    if common::dat_dir().is_none() {
        println!("跳过：找不到 {}", fmt_hub::DEFAULT_DAT_DIR);
        return;
    }

    let mut by_kind: BTreeMap<(ImageKind, u32), Vec<String>> = BTreeMap::new();
    let mut decoded = 0usize;

    for s in samples() {
        let img = Surface::decode(&s.payload)
            .unwrap_or_else(|e| panic!("gadat{:03}/{:08X} 解码失败: {e}", s.pak, s.hash));
        assert!(img.width > 0 && img.width < 4096, "宽度不合理: {}", img.width);
        assert!(
            img.height > 0 && img.height < 4096,
            "高度不合理: {}",
            img.height
        );
        assert_eq!(img.pixels.len(), img.width as usize * img.height as usize * 4);
        decoded += 1;
        by_kind
            .entry(key_of(s.kind, s.color_bits))
            .or_default()
            .push(format!("{:08X} {}×{}", s.hash, img.width, img.height));
    }

    println!("解码 {decoded} 张真实贴图：");
    for ((kind, bits), list) in &by_kind {
        println!(
            "  {} cb={} : {}",
            kind.label(),
            if *bits == 0 {
                "-".to_string()
            } else {
                bits.to_string()
            },
            list.join(", ")
        );
    }

    assert!(decoded >= 10, "至少解码 10 张，实际 {decoded}");
    assert_eq!(
        by_kind.len(),
        5,
        "应覆盖 T32 / 4444 / 1555 / TBM16 / TBM24 五种像素格式"
    );
}

/// 取样条目：结构自校验 + 完整解码，一条都不能失败。
#[test]
fn sampled_entries_decode_and_layout_is_exact() {
    if common::dat_dir().is_none() {
        return;
    }

    let mut total_pixels = 0u64;
    let mut per_key: BTreeMap<(ImageKind, u32), (usize, String)> = BTreeMap::new();

    for s in samples() {
        let ctx = format!("gadat{:03}/{:08X}", s.pak, s.hash);
        let header = Header::parse(&s.payload).unwrap_or_else(|e| panic!("{ctx} 头部失败: {e}"));
        assert_eq!(
            header.pixel_format(DecodeOptions::default()).bytes_per_pixel(),
            header.bytes_per_pixel
        );
        assert_layout(&header, &s.payload, &ctx);

        let img = Surface::decode(&s.payload).unwrap_or_else(|e| panic!("{ctx} 解码失败: {e}"));
        assert_eq!((img.width, img.height), (header.width, header.height));
        total_pixels += u64::from(img.width) * u64::from(img.height);

        let entry = per_key
            .entry(key_of(s.kind, s.color_bits))
            .or_insert_with(|| (0, String::new()));
        entry.0 += 1;
        if entry.1.is_empty() {
            entry.1 = format!(
                "{}×{} parts={} bpp={}",
                img.width, img.height, header.parts, header.bytes_per_pixel
            );
        }
    }

    println!("结构 + 解码校验 {} 条，共 {total_pixels} 像素", samples().len());
    for ((kind, bits), (n, desc)) in &per_key {
        println!(
            "  {} cb={} : {n} 条（例：{desc}）",
            kind.label(),
            if *bits == 0 {
                "-".to_string()
            } else {
                bits.to_string()
            }
        );
    }
    assert!(samples().len() >= 40, "取样太少：{}", samples().len());
    assert!(total_pixels > 1_000_000, "取样像素太少：{total_pixels}");
}

// ----------------------------------------------------------------------
// 分歧裁决：TBM colorBits=16 是 A1R5G5B5 还是 X1R5G5B5？
// ----------------------------------------------------------------------

/// 用真实 TBM 16bpp 数据对比两种解释（docs/03 §10#1 / docs/06 §4.1）。
///
/// 三条独立证据：
/// 1. **bit15 不是闲置位**：若它是 X1 里「未用」的位，应当恒 0；
/// 2. **bit15 在空间上连贯**：水平相邻像素一致率远高于随机的 50%；
/// 3. **位段 15/11/6/1 的邻域色差明显更小**：只有它能得到平滑图像。
#[test]
fn tbm16_layout_evidence() {
    if common::dat_dir().is_none() {
        println!("跳过：找不到 {}", fmt_hub::DEFAULT_DAT_DIR);
        return;
    }
    let samples = tbm16_samples();
    if samples.is_empty() {
        println!("跳过：没有取到 TBM 16bpp 条目");
        return;
    }

    let a1 = DecodeOptions::with_tbm16(Tbm16Layout::A1R5G5B5);
    let x1 = DecodeOptions::with_tbm16(Tbm16Layout::X1R5G5B5);

    let mut pixels = 0u64;
    let mut bit15_set = 0u64;
    let mut pairs = 0u64;
    let mut agree = 0u64;
    let mut a1_diff = 0u64;
    let mut x1_diff = 0u64;
    let mut a1_alpha: BTreeMap<u8, u64> = BTreeMap::new();

    for s in samples {
        let header = Header::parse(&s.payload).expect("头部");
        let img_a1 = Surface::decode_with(&s.payload, a1).expect("A1 解码");
        let img_x1 = Surface::decode_with(&s.payload, x1).expect("X1 解码");

        for px in img_a1.pixels.chunks_exact(4) {
            pixels += 1;
            if px[3] == 0xFF {
                bit15_set += 1;
            }
            *a1_alpha.entry(px[3]).or_default() += 1;
        }

        for tile in header.tiles(&s.payload) {
            let tile = tile.expect("块");
            for row in 0..tile.height {
                let y = tile.y as u32 + row;
                for col in 0..tile.width.saturating_sub(1) {
                    let x = tile.x as u32 + col;
                    let p0a = img_a1.pixel(x, y).expect("A1 像素");
                    let p1a = img_a1.pixel(x + 1, y).expect("A1 像素");
                    let p0x = img_x1.pixel(x, y).expect("X1 像素");
                    let p1x = img_x1.pixel(x + 1, y).expect("X1 像素");

                    pairs += 1;
                    if (p0a[3] == 0xFF) == (p1a[3] == 0xFF) {
                        agree += 1;
                    }
                    a1_diff += rgb_delta(p0a, p1a) as u64;
                    x1_diff += rgb_delta(p0x, p1x) as u64;
                }
            }
        }
    }

    let bit15_ratio = bit15_set as f64 / pixels as f64;
    let agree_ratio = agree as f64 / pairs as f64;
    let a1_mean = a1_diff as f64 / pairs as f64;
    let x1_mean = x1_diff as f64 / pairs as f64;

    println!("TBM 16bpp 取样 {} 条，共 {pixels} 像素", samples.len());
    println!("  bit15=1 占比            : {:.1}%", bit15_ratio * 100.0);
    println!(
        "  水平相邻 bit15 一致率   : {:.1}%（随机应为 50%）",
        agree_ratio * 100.0
    );
    println!("  水平邻域平均 |ΔRGB|     : A1R5G5B5 {a1_mean:.2} vs X1R5G5B5 {x1_mean:.2}");
    println!("  A1 解出的 alpha 取值数  : {}（{:?}）", a1_alpha.len(), a1_alpha);

    // 证据 1：bit15 大量为 1 —— 不可能是「未用位」
    assert!(
        bit15_ratio > 0.05 && bit15_ratio < 0.95,
        "bit15 占比 {bit15_ratio:.3} 像恒定值而不是 alpha"
    );
    // 证据 2：结构性强于随机
    assert!(
        agree_ratio > 0.8,
        "水平相邻 bit15 一致率 {agree_ratio:.3} 太接近随机"
    );
    // 证据 3：15/11/6/1 位段的邻域色差明显更小
    assert!(
        a1_mean * 1.3 < x1_mean,
        "A1 邻域色差 {a1_mean:.2} 没有明显优于 X1 的 {x1_mean:.2}"
    );
    // 1 位 alpha 只应产生 0 / 255 两个取值
    assert_eq!(a1_alpha.len(), 2, "A1 的 alpha 应只有两个取值");
    assert!(a1_alpha.contains_key(&0) && a1_alpha.contains_key(&255));
}

fn rgb_delta(a: [u8; 4], b: [u8; 4]) -> u32 {
    a[0].abs_diff(b[0]) as u32 + a[1].abs_diff(b[1]) as u32 + a[2].abs_diff(b[2]) as u32
}

// ----------------------------------------------------------------------
// 每种像素格式的实测性质
// ----------------------------------------------------------------------

fn first_of(kind: ImageKind, bits: Option<u32>) -> Option<&'static Sample> {
    samples()
        .iter()
        .find(|s| same_key(s.kind, s.color_bits, kind, bits))
}

#[test]
fn t32_alpha_is_eight_bit() {
    let Some(s) = first_of(ImageKind::T32, None) else {
        return;
    };
    let img = Surface::decode(&s.payload).unwrap();
    let mut values: BTreeMap<u8, u64> = BTreeMap::new();
    for px in img.pixels.chunks_exact(4) {
        *values.entry(px[3]).or_default() += 1;
    }
    println!(
        "{:08X} {}×{} alpha 取值数 = {}",
        s.hash,
        img.width,
        img.height,
        values.len()
    );
    assert!(values.len() > 2, "32bpp 应是 8 位渐层 alpha");
}

#[test]
fn alpha1555_has_one_bit_alpha() {
    let Some(s) = first_of(ImageKind::T32_1555, None) else {
        return;
    };
    let img = Surface::decode(&s.payload).unwrap();
    let mut values: Vec<u8> = img.pixels.chunks_exact(4).map(|p| p[3]).collect();
    values.sort_unstable();
    values.dedup();
    println!("{:08X} 的 1555 alpha 取值：{values:?}", s.hash);
    assert_eq!(values, vec![0u8, 255u8], "1 位 alpha 应恰好两个取值");
}

#[test]
fn alpha4444_has_four_bit_alpha() {
    let Some(s) = first_of(ImageKind::T32_4444, None) else {
        return;
    };
    let img = Surface::decode(&s.payload).unwrap();
    let values: Vec<u8> = img.pixels.chunks_exact(4).map(|p| p[3]).collect();
    let mut unique = values.clone();
    unique.sort_unstable();
    unique.dedup();
    println!("{:08X} 的 4444 alpha 取值：{unique:?}", s.hash);
    assert!(unique.len() <= 16, "4 位 alpha 最多 16 个取值");
    assert!(
        unique.iter().all(|v| v % 17 == 0),
        "4 位 alpha 扩展后应是 17 的倍数"
    );
}

#[test]
fn tbm24_is_fully_opaque() {
    let Some(s) = first_of(ImageKind::Tbm, Some(24)) else {
        return;
    };
    let img = Surface::decode(&s.payload).unwrap();
    assert!(img.is_opaque(), "TBM 24bpp 没有 alpha 通道，应全不透");
}

#[test]
fn tbm16_a1_alpha_is_binary() {
    let Some(s) = first_of(ImageKind::Tbm, Some(16)) else {
        return;
    };
    let img = Surface::decode(&s.payload).unwrap();
    let mut unique: Vec<u8> = img.pixels.chunks_exact(4).map(|p| p[3]).collect();
    unique.sort_unstable();
    unique.dedup();
    println!("{:08X} 的 TBM16(A1) alpha 取值：{unique:?}", s.hash);
    assert_eq!(unique, vec![0u8, 255u8]);
}

// ----------------------------------------------------------------------
// 与 docs/samples 里三张参考 PNG 逐像素对比
// ----------------------------------------------------------------------

fn sample_png(name: &str) -> common::Png {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/samples")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("读 {} 失败: {e}", path.display()));
    common::decode_png(&bytes).unwrap_or_else(|| panic!("{} 不是受支持的 PNG", path.display()))
}

fn find_entry(pak: u32, hash: u32) -> Sample {
    let archive = common::open(pak).expect("容器");
    let entry = archive
        .find_by_hash(hash)
        .unwrap_or_else(|| panic!("gadat{pak:03} 里找不到 {hash:08X}"));
    let (kind, bits) = peek(&archive, entry).expect("头部");
    Sample {
        pak,
        hash,
        kind,
        color_bits: bits,
        payload: common::payload(&archive, entry),
    }
}

/// 通道最大差值。
fn max_diff(a: &[u8], b: &[u8]) -> u8 {
    assert_eq!(a.len(), b.len(), "像素个数不一致");
    a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0)
}

#[test]
fn matches_reference_png_t32() {
    if common::dat_dir().is_none() {
        return;
    }
    let s = find_entry(31, 0x5F00_C9E1);
    let img = Surface::decode(&s.payload).unwrap();
    let png = sample_png("T32_5F00C9E1_102x120.png");
    println!(
        "T32 参考：{:08X} {}×{} vs PNG {}×{}",
        s.hash, img.width, img.height, png.width, png.height
    );
    assert_eq!((img.width, img.height), (png.width, png.height));
    // 32bpp 没有位扩展误差，必须逐字节相同 —— 这一条同时证明通道序 B,G,R,A 正确
    assert_eq!(
        max_diff(&img.pixels, &png.pixels),
        0,
        "T32 解码与参考 PNG 不一致"
    );
}

#[test]
fn matches_reference_png_1555() {
    if common::dat_dir().is_none() {
        return;
    }
    let s = find_entry(41, 0x5228_80C9);
    let img = Surface::decode(&s.payload).unwrap();
    let png = sample_png("1555_522880C9_102x120.png");
    println!(
        "1555 参考：{:08X} {}×{} vs PNG {}×{}",
        s.hash, img.width, img.height, png.width, png.height
    );
    assert_eq!((img.width, img.height), (png.width, png.height));
    // 5 位→8 位扩展可能用 `c<<3` 或 `(c<<3)|(c>>2)`，两者最多差 7；alpha 必须完全一致
    let diff = max_diff(&img.pixels, &png.pixels);
    println!("  与参考的最大通道差 = {diff}（位扩展方式差异 ≤ 7）");
    assert!(diff <= 7, "1555 与参考 PNG 的最大通道差 {diff} > 7");
    assert_eq!(
        img.pixels
            .chunks_exact(4)
            .map(|p| p[3])
            .collect::<Vec<_>>(),
        png.pixels
            .chunks_exact(4)
            .map(|p| p[3])
            .collect::<Vec<_>>(),
        "1555 的 alpha 必须与参考完全一致"
    );
}

#[test]
fn matches_reference_png_tbm24() {
    if common::dat_dir().is_none() {
        return;
    }
    let s = find_entry(32, 0x1A93_933A);
    assert_eq!(s.color_bits, Some(24));
    let img = Surface::decode(&s.payload).unwrap();
    let png = sample_png("TBM_cb3_1A93933A_67x67.png");
    println!(
        "TBM24 参考：{:08X} {}×{} vs PNG {}×{}",
        s.hash, img.width, img.height, png.width, png.height
    );
    assert_eq!((img.width, img.height), (png.width, png.height));
    assert_eq!(
        max_diff(&img.pixels, &png.pixels),
        0,
        "TBM 24bpp 解码与参考 PNG 不一致"
    );
}

// ----------------------------------------------------------------------
// 全量（手动）
// ----------------------------------------------------------------------

/// 全量：4701 条贴图全部解码，一条都不许失败。
///
/// 用 `cargo test --offline --release -p fmt-image -- --ignored full_scan` 手动运行。
#[test]
#[ignore = "全量 4701 条，耗时较长，手动运行"]
fn full_scan_all_textures_decode() {
    if common::dat_dir().is_none() {
        println!("跳过：找不到 {}", fmt_hub::DEFAULT_DAT_DIR);
        return;
    }
    let mut decoded = 0usize;
    let mut pixels = 0u64;
    let mut per_kind: BTreeMap<(ImageKind, u32), usize> = BTreeMap::new();

    for pak in TEXTURE_PAKS {
        let archive = common::open(pak).expect("容器");
        for entry in archive.entries() {
            let Some((kind, bits)) = peek(&archive, entry) else {
                continue;
            };
            let data = common::payload(&archive, entry);
            let ctx = format!("gadat{pak:03}/{:08X}", entry.hash);
            let img = Surface::decode(&data).unwrap_or_else(|e| panic!("{ctx} 解码失败: {e}"));
            let header = Header::parse(&data).unwrap();
            assert_layout(&header, &data, &ctx);
            assert!(img.width > 0 && img.width < 4096 && img.height > 0 && img.height < 4096);
            pixels += u64::from(img.width) * u64::from(img.height);
            decoded += 1;
            *per_kind.entry(key_of(kind, bits)).or_default() += 1;
        }
    }
    println!("全量解码 {decoded} 条贴图，共 {pixels} 像素：{per_kind:?}");
    assert_eq!(decoded, 4701);
}
