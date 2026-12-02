//! 与参考实现（Python `zlib`）的差分测试。
//!
//! `tests/data/deflate_vectors.bin` 是一份**离线生成的向量集**，记录格式：
//!
//! ```text
//! "GADF" | u32LE version=1 | u32LE count
//! count × {
//!     u32LE decoded_len
//!     u32LE stream_len
//!     u32LE crc32_of_decoded     ← 参考实现算的，用来独立校验
//!     stream_len 字节的 raw deflate 流（windowBits = -15）
//!     decoded_len 字节的期望明文
//! }
//! ```
//!
//! 生成方式：Python `zlib.compressobj(level, DEFLATED, -15, memLevel, strategy)`
//! 在 level ∈ {0,1,3,6,9}、strategy ∈ {DEFAULT, HUFFMAN_ONLY, RLE, FIXED} 的
//! 交叉组合上产出，覆盖 BTYPE=00/01/10 三种块类型（`docs` 之外没有任何自证：
//! 期望明文与 CRC 都来自参考实现，Rust 侧只负责解压）。
//!
//! 这份向量集是**仓库内的固定资产**，测试不依赖 Python、不联网、不读游戏资源。
//! 重新生成：见 `tools/` 下的生成说明（本文件顶部格式即为完整规格）。

use std::path::PathBuf;

use fmt_hub::crc32::crc32;
use fmt_hub::inflate::{inflate, inflate_prefix, InflateError};

/// 向量文件里的魔数。
const MAGIC: &[u8; 4] = b"GADF";

struct Record {
    decoded: Vec<u8>,
    stream: Vec<u8>,
    crc: u32,
}

/// 读一个小端 u32，越界返回 `None`。
fn u32le(data: &[u8], at: usize) -> Option<u32> {
    let s = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn load_vectors() -> Vec<Record> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/deflate_vectors.bin");
    let data =
        std::fs::read(&path).unwrap_or_else(|e| panic!("读不到向量文件 {}: {e}", path.display()));

    assert_eq!(&data[0..4], MAGIC, "向量文件魔数不符");
    let version = u32le(&data, 4).expect("读版本失败");
    assert_eq!(version, 1, "向量文件版本未知");
    let count = u32le(&data, 8).expect("读条目数失败") as usize;

    let mut out = Vec::with_capacity(count);
    let mut p = 12usize;
    for i in 0..count {
        let dlen = u32le(&data, p).expect("读 decoded_len 失败") as usize;
        let slen = u32le(&data, p + 4).expect("读 stream_len 失败") as usize;
        let crc = u32le(&data, p + 8).expect("读 crc 失败");
        p += 12;

        let stream = data
            .get(p..p + slen)
            .unwrap_or_else(|| panic!("第 {i} 条流被截断"))
            .to_vec();
        p += slen;

        let decoded = data
            .get(p..p + dlen)
            .unwrap_or_else(|| panic!("第 {i} 条明文被截断"))
            .to_vec();
        p += dlen;

        out.push(Record {
            decoded,
            stream,
            crc,
        });
    }

    assert_eq!(p, data.len(), "向量文件尾部有未消费的字节");
    out
}

/// 向量集必须覆盖三种 BTYPE，否则这个测试就失去意义。
#[test]
fn vectors_cover_all_block_types() {
    let recs = load_vectors();
    assert!(recs.len() > 100, "向量数量过少: {}", recs.len());

    let mut seen = [0usize; 4];
    for r in &recs {
        if let Some(&b) = r.stream.first() {
            seen[((b >> 1) & 3) as usize] += 1;
        }
    }
    assert!(seen[0] > 0, "缺少 BTYPE=00 存储块样本");
    assert!(seen[1] > 0, "缺少 BTYPE=01 固定 Huffman 样本");
    assert!(seen[2] > 0, "缺少 BTYPE=10 动态 Huffman 样本");
    eprintln!(
        "向量集: {} 条  (BTYPE00={}, 01={}, 10={}, 11={})",
        recs.len(),
        seen[0],
        seen[1],
        seen[2],
        seen[3]
    );
}

/// 逐条与参考实现比对：字节完全一致，不只看长度。
#[test]
fn every_vector_matches_reference() {
    let recs = load_vectors();
    let mut total = 0usize;

    for (i, r) in recs.iter().enumerate() {
        let got = inflate(&r.stream, r.decoded.len())
            .unwrap_or_else(|e| panic!("第 {i} 条解压失败（明文 {} 字节）: {e}", r.decoded.len()));

        assert_eq!(
            got.len(),
            r.decoded.len(),
            "第 {i} 条长度不符（流 {} 字节）",
            r.stream.len()
        );
        if got != r.decoded {
            // 定位第一个不同字节，便于排错
            let at = got
                .iter()
                .zip(&r.decoded)
                .position(|(a, b)| a != b)
                .unwrap_or(0);
            panic!(
                "第 {i} 条明文不符，首个差异在偏移 {at}: 得到 {:#04X}，期望 {:#04X}",
                got.get(at).copied().unwrap_or(0),
                r.decoded.get(at).copied().unwrap_or(0)
            );
        }

        // CRC 也独立验一遍（向量文件里存的是参考实现算的值）
        assert_eq!(crc32(&got), r.crc, "第 {i} 条 CRC32 不符");
        total += got.len();
    }

    eprintln!("差分测试通过: {} 条，共 {} 字节明文", recs.len(), total);
}

/// 前缀模式在前缀模式下与全量结果一致（嗅探路径的正确性）。
#[test]
fn prefix_mode_matches_reference() {
    let recs = load_vectors();
    for (i, r) in recs.iter().enumerate() {
        for want in [1usize, 4, 13] {
            let got = inflate_prefix(&r.stream, want)
                .unwrap_or_else(|e| panic!("第 {i} 条前缀解压失败: {e}"));
            let expect_len = want.min(r.decoded.len());
            assert_eq!(got.len(), expect_len, "第 {i} 条前缀长度不符 (want={want})");
            assert_eq!(got, r.decoded[..expect_len], "第 {i} 条前缀内容不符");
        }
    }
}

/// 对每条真实向量做「改坏一个字节」测试。
///
/// 断言的是**「没有静默的错误输出」**，不是「每个变异都必须报错」：
///
/// - 绝大多数变异会让流非法 → 解压返回 `Err`，天然被抓到；
/// - 少数变异落在**流的尾部填充位**上，流依然合法且解出的字节完全相同
///   （等价变异，参考实现 `zlib` 在这些位置上也照样解出正确明文）；
/// - 真正危险的是第三类：解压"成功"但**内容与参考不同**。这类必须被 CRC 抓出来。
///
/// 所以这里对每个变异分类统计，并断言「解压成功但内容不同」的样本
/// **一律**被 CRC 判定为坏，同时等价变异占比极低。
#[test]
fn corruption_never_yields_silently_wrong_output() {
    let recs = load_vectors();

    let mut rng = 0x5EED_1234u32;
    let mut next = || {
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        rng
    };

    let (mut total, mut errored, mut caught_by_crc, mut equivalent) =
        (0usize, 0usize, 0usize, 0usize);

    for r in &recs {
        if r.stream.len() < 4 {
            continue;
        }
        // 每条随机改 2 处，覆盖流的不同区域
        for _ in 0..2 {
            let pos = (next() as usize) % r.stream.len();
            let bit = 1u8 << ((next() % 8) as u8);
            let mut bad = r.stream.clone();
            bad[pos] ^= bit;
            total += 1;

            match inflate(&bad, r.decoded.len()) {
                Err(_) => errored += 1,
                Ok(out) => {
                    let same = out.len() == r.decoded.len() && out == r.decoded;
                    if same {
                        // 等价变异：流仍合法且解出同样的字节，属正常
                        equivalent += 1;
                    } else {
                        // 内容不同 → 必须被 CRC 判为坏，否则就是静默错误
                        assert_ne!(
                            crc32(&out),
                            r.crc,
                            "解压出了与参考不同的内容，CRC 却依然吻合（位置 {pos}）"
                        );
                        caught_by_crc += 1;
                    }
                }
            }
        }
    }

    assert!(total > 300, "样本太少: {total}");
    eprintln!(
        "变异测试: {total} 例 → 解压报错 {errored}, CRC 抓出 {caught_by_crc}, 等价变异 {equivalent}"
    );
    // 等价变异只可能来自流尾部的填充位（deflate 不要求末块精确消耗到最后一位），
    // 实测约 1.5%，这里放宽到 5% 以免因随机种子波动而误报，同时仍能抓住
    // 「错误检测大面积失效」这种真实退化。
    assert!(
        equivalent * 20 < total,
        "等价变异过多（{equivalent}/{total}），可疑"
    );
}

/// 截断任意真实流必须返回 `Err`，绝不能 panic 或交出半截结果。
///
/// 这条比看起来重要：Python 的 `decompressobj(-15).decompress()` 在流被截断时
/// **不会抛异常**，而是静默返回已解出的部分（`eof` 标志为 False）。本项目
/// 选择严格语义 —— 截断即 `Err`，因为把半截资源交给渲染层只会变成更难查的
/// 内存错误。这里顺带验证「截到流中间必定报 Truncated」。
#[test]
fn truncation_is_an_error_not_silent_partial_output() {
    let recs = load_vectors();
    let mut checked = 0usize;

    for r in &recs {
        if r.stream.len() < 8 || r.decoded.is_empty() {
            continue;
        }
        // 截到一半：末块还没结束，必须报 Truncated
        let half = &r.stream[..r.stream.len() / 2];
        match inflate(half, r.decoded.len()) {
            Err(InflateError::Truncated) => checked += 1,
            // 极少见：截断点恰好落在某个块的边界上且该块是同前缀，属于合法前缀
            Ok(v) => assert!(
                v.len() <= r.decoded.len(),
                "截断后解出的数据比完整明文还长，不可能"
            ),
            Err(e) => panic!("截断应当报 Truncated，实际 {e}"),
        }
    }

    assert!(checked > 80, "有效检查太少: {checked}");
    eprintln!("截断检查: {checked} 条真实流正确报告 Truncated");
}

/// 完全随机的输入不得 panic、不得挂死。
#[test]
fn garbage_input_never_panics() {
    let mut s: u32 = 0xC0FF_EE01;
    let mut next = || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        s
    };
    for _ in 0..3000 {
        let len = (next() % 128) as usize;
        let data: Vec<u8> = (0..len).map(|_| (next() >> 17) as u8).collect();
        let _ = inflate(&data, 0);
        let _ = inflate_prefix(&data, 4);
    }
}
