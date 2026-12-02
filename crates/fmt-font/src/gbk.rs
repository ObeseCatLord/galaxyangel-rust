//! GBK / GB2312 解码（`scn-parser` 的 Latin-1 字节串 → 真 Unicode 字符）。
//!
//! # 为什么这个模块必须存在
//!
//! `scn-parser` 把脚本正文**无损**地存成 Latin-1 字节串
//! （一个字节 = 一个 `char`，见 `scn-parser::text::bytes_to_text`）。
//! 那种串里一个汉字是 `U+00B2 U+00BB` 这样的两个"乱码"字符，
//! **直接送进 `ab_glyph` 只会得到「²»」两个字**——这正是"游戏文字显示不出来"的
//! 最后一环：中间的 GBK → Unicode 转换没人做。
//!
//! # 映射表怎么来的
//!
//! `src/gbk.bin` 是 23940 × `u16`（126 前导字节 × 190 尾字节 = 23940），
//! 由 **Python 的权威 GBK 编解码器**逐对生成（不是手写、不是猜），
//! 有效码位 21791 个，无效槽位写 0。生成方式见 `tools/gen_gbk_table.py`。
//!
//! 前导字节 `0x81..=0xFE`，尾字节 `0x40..=0xFE` 且 **跳过 `0x7F`**
//! （GBK 的尾字节范围，见 `scn-parser::text` 的注释）。
//! 单字节部分就是 ASCII（GBK 与 ASCII 完全兼容）。

/// 映射表：126 个前导字节 × 190 个尾字节，小端 `u16` 码位（0 = 无此字）。
const GBK_TABLE: &[u8] = include_bytes!("gbk.bin");

/// 前导字节下界（GBK 双字节首字节）。
pub const GBK_LEAD_MIN: u8 = 0x81;
/// 前导字节上界（含）。
pub const GBK_LEAD_MAX: u8 = 0xFE;
/// 尾字节下界。
pub const GBK_TRAIL_MIN: u8 = 0x40;
/// 尾字节上界（含）。
pub const GBK_TRAIL_MAX: u8 = 0xFE;
/// 尾字节里被跳过的那个：`0x7F` 不是合法的 GBK 尾字节。
pub const GBK_TRAIL_SKIP: u8 = 0x7F;

/// 尾字节的取值个数（`0x40..=0xFE` 去掉 `0x7F`）。
const TRAIL_COUNT: usize = 190;

/// 该字节是否是 GBK 双字节序列的**前导字节**（即 DBCS lead byte）。
///
/// 与原版一致：`sub_41DD70` 判定 `0x81..=0xFC` 为 DBCS 前导（`0x41ddda`），
/// 这里放宽到 GBK 的完整范围 `0x81..=0xFE`；`0xFD/0xFE` 在实际表里没有有效字，
/// 但按 DBCS 计数仍算 2 字节，见 [`crate::width`]。
pub const fn is_lead(b: u8) -> bool {
    b >= GBK_LEAD_MIN && b <= GBK_LEAD_MAX
}

/// 把**一个** GBK 字节对解成 `char`；无效返回 `None`。
fn decode_pair(lead: u8, trail: u8) -> Option<char> {
    if !is_lead(lead)
        || !(GBK_TRAIL_MIN..=GBK_TRAIL_MAX).contains(&trail)
        || trail == GBK_TRAIL_SKIP
    {
        return None;
    }
    let lead_idx = usize::from(lead - GBK_LEAD_MIN);
    // 尾字节跳过 0x7F，所以 0x40..0x7E 是 0..62，0x80..0xFE 是 63..
    let trail_idx = if trail < GBK_TRAIL_SKIP {
        usize::from(trail - GBK_TRAIL_MIN)
    } else {
        usize::from(trail - GBK_TRAIL_MIN) - 1
    };
    let at = (lead_idx * TRAIL_COUNT + trail_idx) * 2;
    let lo = *GBK_TABLE.get(at)? as u32;
    let hi = *GBK_TABLE.get(at + 1)? as u32;
    let cp = lo | (hi << 8);
    if cp == 0 {
        None
    } else {
        char::from_u32(cp)
    }
}

/// 一个「字节 → 字符」的解码步的结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decoded {
    /// 正常解出一个字符，消耗 `len` 个输入字节。
    Char {
        /// 解出的字符。
        ch: char,
        /// 消耗的字节数（1 = 单字节，2 = DBCS）。
        len: usize,
    },
    /// 该序列在 GBK 里没有对应字符，消耗 `len` 字节、产出 `U+FFFD` 占位。
    Invalid {
        /// 消耗的字节数。
        len: usize,
    },
}

/// 从字节流里解出**下一个**字符（不消费整个串）。
///
/// 调用方（[`decode`] / [`crate::layout`]）自己推进游标，
/// 这样排版逻辑能在**同一次遍历**里既算宽度又拿字符，不必走两遍。
///
/// * 单字节 `< 0x80` → 该 ASCII 字符，`len = 1`；
/// * 前导字节 + 合法尾字节 → 解出的汉字，`len = 2`；
/// * 串尾只剩一个前导字节，或 DBCS 对无效 → [`Decoded::Invalid`]。
pub fn next(bytes: &[u8]) -> Decoded {
    let &b0 = match bytes.first() {
        Some(b) => b,
        // 空串：约定为「无效、消耗 0」，调用方不会在空串上调本函数
        None => return Decoded::Invalid { len: 0 },
    };
    if b0 < 0x80 {
        // ASCII 与 GBK 完全兼容，直接就是该字符
        return Decoded::Char {
            ch: b0 as char,
            len: 1,
        };
    }
    // 走到这里 b0 是 >= 0x80 的字节。原版 `0x81..=0xFC` 判 DBCS，
    // 我们按 GBK 的 0x81..=0xFE 判；0xFF 不可能出现在 GBK 里，当单字节无效处理。
    let Some(&b1) = bytes.get(1) else {
        // 串尾孤立的前导字节
        return Decoded::Invalid { len: 1 };
    };
    if !is_lead(b0) || !(GBK_TRAIL_MIN..=GBK_TRAIL_MAX).contains(&b1) || b1 == GBK_TRAIL_SKIP {
        // 不是合法 DBCS 对：只吞掉第一个字节，让后面重新对齐（容错，不 panic）
        return Decoded::Invalid { len: 1 };
    }
    match decode_pair(b0, b1) {
        Some(ch) => Decoded::Char { ch, len: 2 },
        None => Decoded::Invalid { len: 2 },
    }
}

/// GBK 字节 → `String`。无效序列替换成 `U+FFFD`，**永不 panic**。
pub fn decode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match next(&bytes[i..]) {
            Decoded::Char { ch, len } => {
                out.push(ch);
                i += len;
            }
            Decoded::Invalid { len } => {
                out.push('\u{FFFD}');
                i += len.max(1);
            }
        }
    }
    out
}

/// **本 crate 唯一的 GBK 边界入口**：脚本原始字节 → `(UTF-8 文本, 每个字符的原始字节偏移)`。
///
/// 调用一次之后，上层（`crate::layout` / `crate::render`）全程按 `char` 处理，
/// 不再需要知道 GBK 的存在。
///
/// `offsets[i]` 是第 `i` 个字符在 `raw` 里的起始字节位置，
/// 长度恒等于返回文本的 `chars().count()`。有了它，
/// 还能随时把「字符位置」映射回「原始字节位置」——
/// 例如将来做打字机效果时，需要按原始字节下标切片。
///
/// 无效序列产出 `U+FFFD`，其偏移指向被吃掉的那段字节的起点，保证单调递进。
pub fn decode_script_text(raw: &[u8]) -> (String, Vec<u32>) {
    let mut text = String::with_capacity(raw.len());
    let mut offsets = Vec::with_capacity(raw.len());
    let mut i = 0usize;
    while i < raw.len() {
        offsets.push(i as u32);
        match next(&raw[i..]) {
            Decoded::Char { ch, len } => {
                text.push(ch);
                i += len;
            }
            Decoded::Invalid { len } => {
                text.push('\u{FFFD}');
                i += len.max(1);
            }
        }
    }
    (text, offsets)
}

/// 把一组**2 字节码**逐个解码成字符（供禁则表这类"字节表 → 字符集"的转换用）。
///
/// 只处理**非 ASCII 前导字节**的项：ASCII 项（如 `!?` / `!!`）本身就是两个 ASCII
/// 字符组成的**序列**，不能拆成单字符塞进集合，否则单独的 `!` 也会被误判为禁则。
/// 那两项由 `crate::layout::is_kinsoku_run` 按序列单独判定。
///
/// 无法解码的项被跳过。这是 `crate::layout` 里唯一需要碰 GBK 的地方：
/// 原版禁则表存的是字节，判定时却要拿 UTF-8 的 `char` 去比，
/// 所以必须在边界处转一次。
pub fn decode_pairs_to_chars(pairs: &[[u8; 2]]) -> Vec<char> {
    let mut out = Vec::with_capacity(pairs.len());
    for &pair in pairs {
        // ASCII 项是序列，不参与单字符判定
        if pair[0].is_ascii() {
            continue;
        }
        for ch in decode(&pair).chars() {
            if ch != '\u{FFFD}' {
                out.push(ch);
            }
        }
    }
    out
}

/// 该串是否全部是 ASCII（即不含 GBK 中文）。
pub fn is_ascii(bytes: &[u8]) -> bool {
    bytes.iter().all(|b| b.is_ascii())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `scn-parser` 测试里用过的那句真 GBK（42 字节）。
    ///
    /// ⚠ 注意第 13 个字：`D6 F6` 按 GBK 是 **U+5631「嘱」**，不是「瞩」。
    /// Python 的 `bytes(...).decode('gbk')` 给出同样的结果，
    /// 所以 `scn-parser::text` 里那句注释的「瞩」是笔误，**不是本表错了**。
    const REAL_GBK: &[u8] = &[
        0xA1, 0xAD, 0xA1, 0xAD, 0xB2, 0xBB, 0xB9, 0xFD, 0xA3, 0xAC, 0xCB, 0xE4, 0xCB, 0xB5, 0xCC,
        0xEC, 0xCA, 0xB9, 0xB6, 0xD3, 0xCA, 0xDC, 0xC8, 0xCB, 0xD6, 0xF6, 0xC4, 0xBF, 0xCA, 0xC7,
        0xC0, 0xED, 0xCB, 0xF9, 0xB5, 0xB1, 0xC8, 0xBB, 0xB5, 0xC4, 0xA3, 0xAC,
    ];

    #[test]
    fn decodes_real_gbk_sentence() {
        let got = decode(REAL_GBK);
        assert_eq!(got, "……不过，虽说天使队受人嘱目是理所当然的，");
        // 与逐码位表的对照（防止整串碰巧相等）
        let cps: Vec<u32> = got.chars().map(u32::from).collect();
        assert_eq!(
            cps,
            vec![
                0x2026, 0x2026, 0x4E0D, 0x8FC7, 0xFF0C, 0x867D, 0x8BF4, 0x5929, 0x4F7F, 0x961F,
                0x53D7, 0x4EBA, 0x5631, 0x76EE, 0x662F, 0x7406, 0x6240, 0x5F53, 0x7136, 0x7684,
                0xFF0C,
            ]
        );
    }

    #[test]
    fn ascii_passes_through_unchanged() {
        assert_eq!(decode(b"HELLO, World! 123"), "HELLO, World! 123");
        assert!(is_ascii(b"ABC"));
        assert!(!is_ascii(REAL_GBK));
    }

    #[test]
    fn classic_hanzis_decode_correctly() {
        // 「黑体」= GBK BA DA CC E5，这是原版 CreateFontA 的字体名
        assert_eq!(decode(&[0xBA, 0xDA, 0xCC, 0xE5]), "黑体");
        // 「中文」= D6 D0 CE C4
        assert_eq!(decode(&[0xD6, 0xD0, 0xCE, 0xC4]), "中文");
        // 全角逗号 A3 AC，全角句号 A1 A3
        assert_eq!(decode(&[0xA3, 0xAC]), "，");
        assert_eq!(decode(&[0xA1, 0xA3]), "。");
        // 省略号 A1 AD
        assert_eq!(decode(&[0xA1, 0xAD]), "…");
    }

    #[test]
    fn ascii_is_one_byte_and_dbcs_is_two() {
        assert_eq!(next(b"A"), Decoded::Char { ch: 'A', len: 1 });
        assert_eq!(
            next(&[0xD6, 0xD0]),
            Decoded::Char {
                ch: '中',
                len: 2
            }
        );
    }

    #[test]
    fn truncated_lead_byte_is_invalid_not_panic() {
        assert_eq!(next(&[0xD6]), Decoded::Invalid { len: 1 });
        assert_eq!(decode(&[0xD6]), "\u{FFFD}");
        // 注意：GBK 的尾字节范围 0x40..=0xFE **包含** ASCII 的 'A'(0x41)，
        // 所以 `D6 41` 是合法的 GBK 对（U+8AE5），不是「孤立前导字节 + A」。
        // 孤立前导字节只会出现在串尾，或后随非法尾字节时。
        assert_eq!(
            next(&[0xD6, b'A']),
            Decoded::Char {
                ch: '\u{8AE5}',
                len: 2
            }
        );
    }

    #[test]
    fn lead_byte_followed_by_invalid_trail_consumes_one() {
        // 0xFF 不是合法尾字节 → 只吞前导字节，后面的重新对齐
        assert_eq!(next(&[0xD6, 0xFF]), Decoded::Invalid { len: 1 });
        // 0xFF 本身也不是前导字节，所以它自己也产出 1 个占位符
        assert_eq!(decode(&[0xD6, 0xFF, b'A']), "\u{FFFD}\u{FFFD}A");
        // 换成合法尾字节则能正常解出，后面的 A 才是 ASCII
        assert_eq!(decode(&[0xD6, 0xD0, b'A']), "中A");
    }

    #[test]
    fn unknown_pair_is_replacement_char() {
        // 0xFD 0xFE 在表里没有有效字
        assert_eq!(next(&[0xFD, 0xFE]), Decoded::Invalid { len: 2 });
        assert_eq!(decode(&[0xFD, 0xFE]), "\u{FFFD}");
    }

    #[test]
    fn invalid_trail_byte_backs_off_one_byte() {
        // 0x7F 不是合法尾字节 → 只吞前导字节
        assert_eq!(next(&[0xB2, 0x7F]), Decoded::Invalid { len: 1 });
    }

    #[test]
    fn table_covers_all_leads_and_trails() {
        // 表长必须与 126×190 的上限一致，否则索引会错位
        assert_eq!(GBK_TABLE.len(), 126 * TRAIL_COUNT * 2);
        let max_lead_idx = usize::from(GBK_LEAD_MAX - GBK_LEAD_MIN);
        let max_trail_idx = usize::from(GBK_TRAIL_MAX - GBK_TRAIL_MIN) - 1;
        let max_at = (max_lead_idx * TRAIL_COUNT + max_trail_idx) * 2;
        assert!(max_at + 1 < GBK_TABLE.len(), "最大索引越界");
    }

    #[test]
    fn every_valid_slot_decodes_without_panic() {
        // 全表扫一遍：任何组合都不能 panic
        let mut ok = 0usize;
        for lead in GBK_LEAD_MIN..=GBK_LEAD_MAX {
            for trail in GBK_TRAIL_MIN..=GBK_TRAIL_MAX {
                if trail == GBK_TRAIL_SKIP {
                    continue;
                }
                if decode_pair(lead, trail).is_some() {
                    ok += 1;
                }
            }
        }
        // Python 生成时统计到 21791 个有效码位
        assert_eq!(ok, 21791, "有效码位数与生成表时不符");
    }
}
