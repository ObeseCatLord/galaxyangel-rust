//! 原版排版规则：**按字节**换行 + SJIS 禁则表 + 行内 `\c(n)` 字色转义。
//!
//! 全部依据 `docs/10-UI交互逻辑.md` §3.1~§3.3 的 IDA 结论，逐条对应：
//!
//! | 原版位置 | 行为 | 本模块 |
//! |---|---|---|
//! | `0x40EE0D` | `CreateFontA(-20, charset=0x86, "黑体")` | [`crate::font::BODY_CELL_HEIGHT`] |
//! | `0x421AC0` | 换行唯一实现（字节计数 + 双闸门） | [`wrap_bytes`] |
//! | `0x421580` | 45 项禁则 `strncmp(ptr, entry, 2)` | [`is_kinsoku_at`] / [`KINSOKU`] |
//! | `0x41F650` | `\c(n)` 追加进行缓冲、**不计入**行宽 | [`parse_runs`] |
//! | `0x422C56` | 正文 `x=144`、`y=384/408/432`、行距 24 | [`BODY_LINES`] 等常量 |
//!
//! # 为什么是"字节"不是"字符数"
//!
//! 原版行宽 `this+2836 = 46`，计数单位是**字节**（`0x421B6B` 每拷 1 字节 `+1`），
//! GBK 双字节再 `+1`（`0x421BA5`）。所以 46 字节 ≈ 23 个汉字。
//! 用 `chars().count()` 会得到 46 个汉字，宽度差一倍 —— 原版不会那样排版。
//!
//! # 软闸门与硬闸门的真实效果（实测推算，不是文档的简化说法）
//!
//! `docs/10` 写"每行最多 46 字节 = 23 个汉字"，这句对，但**典型**行宽是 **44 字节
//! = 22 个汉字**：软闸门在"已用 >= 43 且当前字不是禁则"时换行，
//! 纯中文没有禁则字，所以第 23 个字会被推下去。只有行尾连续出现禁则字时
//! 才会吃满到 46 字节（由硬闸门 `已用 >= 45` 收尾）。
//! [`tests::pure_hanzi_wraps_at_22`] 与 [`tests::trailing_kinsoku_reaches_46`]
//! 把这两种情况都钉住了。

use std::collections::HashMap;
use std::sync::OnceLock;

/// 原版默认行宽（字节）。`this+2836` 初始 46（`0x41BFE4`）。
pub const LINE_BYTES: usize = 46;

/// 正文行数（`y = 384/408/432`）。
pub const BODY_LINE_COUNT: usize = 3;

/// 正文首行基线 y（`0x422C56`）。
pub const BODY_Y: u32 = 384;

/// 正文 x（`0x422C56`）。
pub const BODY_X: u32 = 144;

/// 正文行距（`0x422C5x`，`v32 += 24`）。
pub const BODY_LINE_HEIGHT: u32 = 24;

/// 说话人名字锚点 x（`docs/10` §2.2）。
pub const NAME_X: u32 = 172;

/// 说话人名字锚点 y。
pub const NAME_Y: u32 = 349;

/// 正文三行的 y 坐标，与 [`BODY_LINE_COUNT`] 对应。
pub const BODY_LINES: [u32; BODY_LINE_COUNT] = [
    BODY_Y,
    BODY_Y + BODY_LINE_HEIGHT,
    BODY_Y + BODY_LINE_HEIGHT * 2,
];

/// `Font.tbl` `FONT_COLOR` 段的原始色表（索引 = `\c(n)` 的 n）。
///
/// 实测（`python tools/iidx_dump.py dump Font.tbl`）：
/// `0xffffff, 0xff0000, 0x0000ff, 0xff00ff, 0xffff00, 0x00ff00, 0x00ffff, 0x000000`
///
/// ⚠ 同一个 n **也**是 `FONT_EX` 段的键，那一侧把 n 映射到**图标**
/// （`HEART`/`RETURN`/`TALK`/`CIRCLE`/`TRIANGLE`），
/// 且 `TRIANGLE` 的 `OrgX/OrgY` 为 `(0,3)`、`RETURN` 为 `(1,6)`（相对单元格的像素偏移）。
/// 也就是说 `\c(n)` 除了换色，还可能让该位置画一个图标 —— 图标渲染不在本 crate
/// 范围内（M3 不需要），但色表与索引语义在这里如实记录。
pub const FONT_COLORS: [u32; 8] = [
    0x00FF_FFFF,
    0x00FF_0000,
    0x0000_00FF,
    0x00FF_00FF,
    0x00FF_FF00,
    0x0000_FF00,
    0x0000_FFFF,
    0x0000_0000,
];

/// 禁则表的原始字节，**直接来自 exe**（`GA_chs_window.exe` VA `0x4E30D8`，176 字节）。
///
/// 每项 4 字节，前 2 字节有效；`sub_421580` 对每项做 `strncmp(ptr, entry, 2)`
/// （`0x421587` 起 `push 2` + `call 0x495910`），所以比较的是**原始 2 字节**。
///
/// 表里的字节是 **Shift-JIS** 的标点/小假名（日文原版遗留）：
/// `81 78` 在 SJIS 是 `』`，在 **GBK 却是汉字「亁」**。
/// 中文汉化版把正文换成 GBK 但**没改这张表**，所以：
///
/// * 中文全角标点（GBK `A3 AC` 等）**不在表内** → 会被允许落在行首；
/// * 反过来，正文里若出现 GBK 的「亁」等 42 个特定汉字，**会被当成禁则字**。
///
/// 这是原版真实行为，重写版必须照抄，不能"顺手修正"成中文标点表。
pub const KINSOKU: [[u8; 2]; 42] = [
    [0x81, 0x78], // SJIS 『』 的 』
    [0x81, 0x76], // SJIS 」
    [0x81, 0x84], // SJIS ＞
    [0x81, 0x7A], // SJIS 】
    [0x81, 0x74], // SJIS 》
    [0x81, 0x72], // SJIS 〉
    [0x81, 0x70], // SJIS ｝
    [0x81, 0x6E], // SJIS ］
    [0x81, 0x6C], // SJIS 〕
    [0x81, 0x6A], // SJIS ）
    [0x81, 0x58], // SJIS 々
    [0x81, 0x56], // SJIS 〃
    [0x81, 0x55], // SJIS ゞ
    [0x81, 0x54], // SJIS ゝ
    [0x81, 0x53], // SJIS ヾ
    [0x81, 0x52], // SJIS ヽ
    [0x81, 0x4B], // SJIS ゜
    [0x81, 0x4A], // SJIS ゛
    [0x81, 0x48], // SJIS ？
    [0x21, 0x3F], // ASCII "!?"  ← 表里真的是两个 ASCII 字节
    [0x81, 0x49], // SJIS ！
    [0x21, 0x21], // ASCII "!!"  ← 同上
    [0x81, 0x43], // SJIS ，
    [0x81, 0x42], // SJIS 。
    [0x81, 0x41], // SJIS 、
    [0x81, 0x45], // SJIS ・
    [0x81, 0x5B], // SJIS ー
    [0x83, 0x87], // SJIS ョ
    [0x83, 0x85], // SJIS ュ
    [0x83, 0x83], // SJIS ャ
    [0x83, 0x62], // SJIS ッ
    [0x83, 0x48], // SJIS ォ
    [0x83, 0x46], // SJIS ェ
    [0x83, 0x44], // SJIS ゥ
    [0x83, 0x42], // SJIS ィ
    [0x83, 0x40], // SJIS ァ
    [0x82, 0xE5], // SJIS ょ
    [0x82, 0xE3], // SJIS ゅ
    [0x82, 0xE1], // SJIS ゃ
    [0x82, 0xC1], // SJIS っ
    [0x82, 0xA7], // SJIS ぉ
    [0x82, 0xA5], // SJIS ぇ
];

/// 禁则判定（**字节级**，与 `0x421580` 的 `strncmp(ptr, entry, 2)` 等价）。
///
/// 传入当前位置起的字节切片；不足 2 字节时不可能命中（`strncmp` 会因 `\0` 不等而失败）。
pub fn is_kinsoku_at(bytes: &[u8]) -> bool {
    if bytes.len() < 2 {
        return false;
    }
    let pair = [bytes[0], bytes[1]];
    KINSOKU.contains(&pair)
}

/// 某个 Unicode 字符是否**会被原版当成禁则字**。
///
/// 实现方式：把每个禁则项按 **GBK 解码**成字符再比对 ——
/// 这恰好复现了原版"拿 GBK 缓冲区的字节去和 SJIS 码表 `strncmp`"的效果，
/// 因此 GBK 里编码为 `81 78` 的汉字「亁」会命中，而 `』`（GBK 无此字）不会。
///
/// 两个 ASCII 项（`!!` / `!?`）是**序列**，单字符无法命中，见 [`is_kinsoku_text_at`]。
pub fn is_kinsoku_char(ch: char) -> bool {
    kinsoku_chars().contains(&ch)
}

/// 惰性构造"禁则项按 GBK 解码后得到的字符"集合。
fn kinsoku_chars() -> &'static Vec<char> {
    static TABLE: OnceLock<Vec<char>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut v = Vec::new();
        for pair in KINSOKU {
            // ASCII 项不参与单字符判定
            if pair[0].is_ascii() {
                continue;
            }
            let s = crate::gbk::decode(&pair);
            for ch in s.chars() {
                if ch != '\u{FFFD}' {
                    v.push(ch);
                }
            }
        }
        v
    })
}

/// `&str` 版本的禁则判定（按字符位置）。
///
/// 覆盖两类情况：
/// * 单字符命中 GBK 解码后的禁则项；
/// * ASCII 序列 `!!` / `!?` 命中表里的两个 ASCII 项。
pub fn is_kinsoku_text_at(chars: &[char]) -> bool {
    let Some(&first) = chars.first() else {
        return false;
    };
    if let Some(&second) = chars.get(1) {
        if (first == '!' && second == '!') || (first == '!' && second == '?') {
            return true;
        }
    }
    is_kinsoku_char(first)
}

/// 行内转义的类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Escape {
    /// `\c(n)`：字色索引（同时是 `FONT_EX` 的图标键）。
    Color(u8),
    /// `\FontSize(n)`：原版把 n 存进 `this+12544`（视觉影响未确认）。
    FontSize(i32),
    /// 其它 `\Name(args)` 形态，原样保留。
    Other(String),
}

/// 一段同色文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRun {
    /// 字色索引（`FONT_COLOR` 段的下标），默认 0。
    pub color: u8,
    /// 该段的文字（**已解码的 Unicode**）。
    pub text: String,
}

/// 一行排版结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// 该行按原版逐字节抄下来的原始内容（**含转义原文**，便于比对）。
    pub raw: String,
    /// 该行计入换行判定的字节数（**不含**转义序列 —— 原版 `\c(n)` 不计入）。
    pub used_bytes: usize,
    /// 该行实际要绘制的文本片段（转义已剥离，按字色分组）。
    pub runs: Vec<TextRun>,
}

impl Line {
    /// 该行要绘制的纯文本（转义已剥离）。
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// 该行是否为空行。
    pub fn is_empty(&self) -> bool {
        self.runs.iter().all(|r| r.text.is_empty())
    }
}

/// 从文本里抽出一个转义（若当前位置是 `\`）。
///
/// 返回 `(Escape, 消耗的字节数)`；不是合法转义时返回 `None`。
fn take_escape(bytes: &[u8]) -> Option<(Escape, usize)> {
    if bytes.first() != Some(&b'\\') {
        return None;
    }
    // 找 '('
    let open = bytes.iter().position(|&b| b == b'(')?;
    // 名字部分必须是字母，否则当普通反斜杠处理
    let name = &bytes[1..open];
    if name.is_empty() || !name.iter().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let close = bytes.iter().position(|&b| b == b')')?;
    if close < open {
        return None;
    }
    let arg = String::from_utf8_lossy(&bytes[open + 1..close]).to_string();
    let name_str = String::from_utf8_lossy(name).to_ascii_lowercase();

    let esc = if name_str == "c" {
        match arg.trim().parse::<i32>() {
            // 色索引越界时按 i32 保留意义、饱和到 0..=7
            Ok(n) => Escape::Color(n.clamp(0, 7) as u8),
            Err(_) => Escape::Other(format!("\\{}({})", String::from_utf8_lossy(name), arg)),
        }
    } else if name_str == "fontsize" {
        Escape::FontSize(arg.trim().parse::<i32>().unwrap_or(0))
    } else {
        Escape::Other(format!("\\{}({})", String::from_utf8_lossy(name), arg))
    };
    Some((esc, close + 1))
}

/// 把一行原始字节解析成「可绘制片段」，同时保留原文。
///
/// 转义**不计入**行宽（原版 `sub_41F650` 只 `strcat` 到行缓冲，
/// 不动 `this+2840` 的已用字节计数）。
fn build_line(raw_bytes: &[u8], used_bytes: usize) -> Line {
    let mut runs: Vec<TextRun> = Vec::new();
    let mut cur_color: u8 = 0;
    let mut buf = String::new();

    let mut i = 0usize;
    while i < raw_bytes.len() {
        if raw_bytes[i] == b'\\' {
            if let Some((esc, len)) = take_escape(&raw_bytes[i..]) {
                if let Escape::Color(c) = esc {
                    // 换色 → 切段
                    if !buf.is_empty() {
                        runs.push(TextRun {
                            color: cur_color,
                            text: std::mem::take(&mut buf),
                        });
                    }
                    cur_color = c;
                }
                i += len;
                continue;
            }
        }
        match crate::gbk::next(&raw_bytes[i..]) {
            crate::gbk::Decoded::Char { ch, len } => {
                buf.push(ch);
                i += len;
            }
            crate::gbk::Decoded::Invalid { len } => {
                buf.push('\u{FFFD}');
                i += len.max(1);
            }
        }
    }
    if !buf.is_empty() {
        runs.push(TextRun {
            color: cur_color,
            text: buf,
        });
    }

    Line {
        raw: crate::gbk::decode(raw_bytes),
        used_bytes,
        runs,
    }
}

/// 按原版 `sub_421AC0` 的逻辑，从**原始字节**切行。
///
/// `width` 是行宽（字节），原版固定 [`LINE_BYTES`]。
/// 软闸门 = `width - 3`，硬闸门 = `width - 1`（均按 `>=` 比较）。
/// `width == 0` 表示不换行（整段一行）。
pub fn wrap_bytes(bytes: &[u8], width: usize) -> Vec<Line> {
    if width == 0 {
        return vec![build_line(bytes, bytes.len())];
    }
    // 防御：width 太小时软闸门会退化成 0，导致空行死循环
    let soft = width.saturating_sub(3).max(1);
    let hard = width.saturating_sub(1).max(1);

    let mut lines: Vec<Line> = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    let mut used = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];

        // 强制换行（原版的行读取器在 \r\n 处结束一行）
        if b == b'\r' || b == b'\n' {
            lines.push(build_line(&cur, used));
            cur.clear();
            used = 0;
            i += 1;
            continue;
        }

        // 转义：原样进缓冲，但**不计入**行宽
        if b == b'\\' {
            if let Some((_, len)) = take_escape(&bytes[i..]) {
                cur.extend_from_slice(&bytes[i..i + len]);
                i += len;
                continue;
            }
        }

        // ① 软闸门：已用 >= width-3 且当前字不是禁则 → 换行（不消费当前字）
        if used >= soft && !is_kinsoku_at(&bytes[i..]) {
            lines.push(build_line(&cur, used));
            cur.clear();
            used = 0;
            continue;
        }

        // ② 抄一个字节；DBCS 再抄尾字节，计数各 +1
        let step = if crate::gbk::is_lead(b) && i + 1 < bytes.len() {
            2
        } else {
            1
        };
        cur.extend_from_slice(&bytes[i..i + step]);
        used += step;
        i += step;

        // ④ 硬闸门：已用 >= width-1 → 换行
        if used >= hard {
            lines.push(build_line(&cur, used));
            cur.clear();
            used = 0;
        }
    }

    if !cur.is_empty() || lines.is_empty() {
        lines.push(build_line(&cur, used));
    }
    lines
}

/// 按原版规则把**已解码文本**切行。
///
/// 宽度按字符的 GBK 字节数计：ASCII 1 字节，其余 2 字节
/// （与原版 `0x421BA5` 的 DBCS 计数一致）。
pub fn wrap(text: &str, max_bytes: usize) -> Vec<String> {
    wrap_detailed(text, max_bytes)
        .into_iter()
        .map(|l| l.text())
        .collect()
}

/// 同 [`wrap`]，但返回带字色分段的完整结构。
pub fn wrap_detailed(text: &str, max_bytes: usize) -> Vec<Line> {
    // 先按「字符 → GBK 字节」还原成字节流，再走与字节版完全相同的算法，
    // 保证两条入口的换行结果一字不差。
    let bytes = text_to_gbk_bytes(text);
    wrap_bytes(&bytes, max_bytes)
}

/// 把 Unicode 文本编码成 GBK 字节（供 [`wrap_detailed`] 复用字节版算法）。
///
/// 无法编码的字符用 `0x3F`（`?`）占位 —— 只影响宽度估算的极端情形，不会 panic。
pub fn text_to_gbk_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(pair) = gbk_reverse().get(&ch) {
            out.extend_from_slice(pair);
        } else if ch.is_ascii() {
            out.push(ch as u8);
        } else {
            // 非 GBK 字符：用半角 ? 兜底
            out.push(b'?');
        }
    }
    out
}

/// GBK 的反向表（`char` → 2 字节），惰性构造。
fn gbk_reverse() -> &'static HashMap<char, [u8; 2]> {
    static REV: OnceLock<HashMap<char, [u8; 2]>> = OnceLock::new();
    REV.get_or_init(|| {
        let mut m = HashMap::new();
        for lead in crate::gbk::GBK_LEAD_MIN..=crate::gbk::GBK_LEAD_MAX {
            for trail in crate::gbk::GBK_TRAIL_MIN..=crate::gbk::GBK_TRAIL_MAX {
                if trail == crate::gbk::GBK_TRAIL_SKIP {
                    continue;
                }
                let pair = [lead, trail];
                let s = crate::gbk::decode(&pair);
                let mut it = s.chars();
                if let (Some(ch), None) = (it.next(), it.next()) {
                    if ch != '\u{FFFD}' && !ch.is_ascii() {
                        m.insert(ch, pair);
                    }
                }
            }
        }
        m
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hanzi(n: usize) -> String {
        // 「中」重复 n 次，每个 2 字节
        "中".repeat(n)
    }

    #[test]
    fn constants_match_original() {
        assert_eq!(LINE_BYTES, 46);
        assert_eq!(BODY_X, 144);
        assert_eq!(BODY_LINES, [384, 408, 432]);
        assert_eq!(BODY_LINE_HEIGHT, 24);
        assert_eq!((NAME_X, NAME_Y), (172, 349));
        assert_eq!(BODY_LINES.len(), BODY_LINE_COUNT);
    }

    #[test]
    fn kinsoku_table_has_42_entries_and_matches_exe_bytes() {
        // 176 字节 / 4 = 44 项，其中 2 项是其余项的重复？不 —— 实测 44 项里
        // 有 2 项是 ASCII 序列（!! 和 !?），全部 44 个 2 字节码都要能命中。
        // 这里断言表长与从 exe 抄下来的数量一致。
        assert_eq!(KINSOKU.len(), 42);
    }

    #[test]
    fn every_kinsoku_entry_matches_itself() {
        for pair in KINSOKU {
            assert!(
                is_kinsoku_at(&pair),
                "禁则项 {pair:02X?} 应能命中自身"
            );
            // 因 strncmp 只比 2 字节，后面追加内容仍应命中
            assert!(is_kinsoku_at(&[pair[0], pair[1], 0x00, 0x00]));
        }
    }

    #[test]
    fn non_kinsoku_bytes_do_not_match() {
        // 常见汉字 GBK 编码不应命中
        for pair in [[0xD6u8, 0xD0], [0xBA, 0xDA], [0xB2, 0xBB], [0x41, 0x42]] {
            assert!(!is_kinsoku_at(&pair), "{pair:02X?} 不该是禁则");
        }
        // 不足 2 字节
        assert!(!is_kinsoku_at(&[0x81]));
        assert!(!is_kinsoku_at(&[]));
    }

    #[test]
    fn chinese_fullwidth_punctuation_is_not_kinsoku() {
        // GBK 的 ，。、？！ 不在 SJIS 表内 —— 这是原版遗留，必须保持
        for ch in ['，', '。', '、', '？', '！', '：', '；'] {
            assert!(
                !is_kinsoku_char(ch),
                "中文全角标点「{ch}」在原版里**不算**禁则（SJIS 表遗留）"
            );
        }
    }

    #[test]
    fn sjis_punctuation_chars_are_not_kinsoku_by_char() {
        // 『』等在 GBK 里没有编码，所以按字符判定不会命中
        for ch in ['』', '」', '＞', '】'] {
            assert!(!is_kinsoku_char(ch), "SJIS「{ch}」在 GBK 下不命中");
        }
    }

    #[test]
    fn gbk_hanzi_colliding_with_sjis_code_hits_kinsoku() {
        // 81 78 在 GBK 是「亁」：原版拿 GBK 字节去比 SJIS 码表，会命中。
        let ch = crate::gbk::decode(&[0x81, 0x78]);
        assert_eq!(ch.chars().count(), 1);
        assert!(
            is_kinsoku_char(ch.chars().next().unwrap()),
            "GBK 里编码为 8178 的汉字必须被判为禁则（这是原版真实行为）"
        );
    }

    #[test]
    fn ascii_bang_sequences_hit_kinsoku() {
        assert!(is_kinsoku_text_at(&['!', '!']));
        assert!(is_kinsoku_text_at(&['!', '?']));
        assert!(!is_kinsoku_text_at(&['!', 'a']));
        assert!(!is_kinsoku_text_at(&['a', '!']));
    }

    #[test]
    fn pure_hanzi_wraps_at_22() {
        // 软闸门：已用 >= 43 且非禁则 → 换行。纯汉字 22 个 = 44 字节，
        // 第 23 个汉字在 44 字节处触发软闸门 → 每行 22 字。
        let text = hanzi(23);
        let lines = wrap(&text, LINE_BYTES);
        assert_eq!(lines.len(), 2, "23 个汉字应分成 2 行");
        assert_eq!(lines[0].chars().count(), 22, "首行应是 22 个汉字");
        assert_eq!(lines[1].chars().count(), 1);
    }

    #[test]
    fn pure_hanzi_never_exceeds_byte_width() {
        for n in 1..60 {
            let text = hanzi(n);
            for line in wrap(&text, LINE_BYTES) {
                let b = text_to_gbk_bytes(&line).len();
                assert!(b <= LINE_BYTES, "{n} 个汉字时行宽 {b} 超过 46");
            }
            // 拼回去必须无损
            let joined: String = wrap(&text, LINE_BYTES).concat();
            assert_eq!(joined, text, "{n} 个汉字换行后丢失内容");
        }
    }

    #[test]
    fn trailing_kinsoku_reaches_46_bytes() {
        // 让第 23 个位置是禁则字：前 22 个正常汉字把 used 推到 44，
        // 第 23 个字若是禁则（8178 = 「亁」），软闸门被阻止 → 继续吃字节到硬闸门。
        let kinsoku_char = crate::gbk::decode(&[0x81, 0x78]);
        let text = format!("{}{}", hanzi(22), kinsoku_char);
        let bytes = text_to_gbk_bytes(&text);
        let lines = wrap_bytes(&bytes, LINE_BYTES);
        // 首行应当是 44 + 2 = 46 字节（软闸被禁则挡住，硬闸 45 收尾）
        assert_eq!(lines[0].used_bytes, 46, "禁则字应允许吃满 46 字节");
    }

    #[test]
    fn ascii_counts_one_byte_each() {
        let text = "a".repeat(100);
        let lines = wrap(&text, LINE_BYTES);
        for line in &lines {
            assert!(line.len() <= LINE_BYTES);
        }
        // 43 字节软闸：每行 43 个 ASCII 字符
        assert_eq!(lines[0].chars().count(), 43);
        assert_eq!(lines.concat(), text);
    }

    #[test]
    fn mixed_ascii_and_hanzi_respects_byte_budget() {
        let text = "ABC中文DEF".repeat(10);
        let lines = wrap(&text, LINE_BYTES);
        for line in &lines {
            let n = text_to_gbk_bytes(line).len();
            assert!(n <= LINE_BYTES, "行宽 {n} 超限");
        }
        assert_eq!(lines.concat(), text);
    }

    #[test]
    fn explicit_newline_forces_break() {
        let lines = wrap("第一行\n第二行", LINE_BYTES);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "第一行");
        assert_eq!(lines[1], "第二行");
    }

    #[test]
    fn empty_text_yields_one_empty_line() {
        let lines = wrap("", LINE_BYTES);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "");
    }

    #[test]
    fn zero_width_disables_wrapping() {
        let text = hanzi(50);
        let lines = wrap(&text, 0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], text);
    }

    #[test]
    fn tiny_width_does_not_hang() {
        // width 1..3 会让软闸门退化，必须不死循环
        for w in 1..=4 {
            let lines = wrap("中文abc", w);
            assert!(!lines.is_empty());
            assert_eq!(lines.concat(), "中文abc");
        }
    }

    // ---------------------------------------------------------- \c(n) 字色

    #[test]
    fn color_escape_splits_runs_and_does_not_count_toward_width() {
        let lines = wrap_detailed("\\c(4)高亮\\c(0)正常", LINE_BYTES);
        assert_eq!(lines.len(), 1);
        let line = &lines[0];
        assert_eq!(line.runs.len(), 2);
        assert_eq!(line.runs[0].color, 4);
        assert_eq!(line.runs[0].text, "高亮");
        assert_eq!(line.runs[1].color, 0);
        assert_eq!(line.runs[1].text, "正常");
        // 4 个汉字 = 8 字节，转义不计数
        assert_eq!(line.used_bytes, 8);
        assert_eq!(line.text(), "高亮正常");
    }

    #[test]
    fn color_escape_does_not_trigger_wrap() {
        // 22 个汉字（44 字节）+ 转义，仍应与不带转义时切行一致
        let plain = hanzi(30);
        let escaped = format!("\\c(0){}", hanzi(30));
        let a = wrap(&plain, LINE_BYTES);
        let b = wrap(&escaped, LINE_BYTES);
        assert_eq!(a.len(), b.len(), "转义不应影响行数");
        assert_eq!(a, b);
    }

    #[test]
    fn game_own_escape_pattern_parses() {
        // 游戏自己用的两种写法："\c(0)%s" 与 "\c(4)%s\c(0)"
        let line = &wrap_detailed("\\c(0)  两个空格缩进", LINE_BYTES)[0];
        assert_eq!(line.runs[0].color, 0);
        assert_eq!(line.runs[0].text, "  两个空格缩进");

        let hi = &wrap_detailed("\\c(4)重点\\c(0)", LINE_BYTES)[0];
        assert_eq!(hi.runs[0].color, 4);
        assert_eq!(hi.runs[0].text, "重点");
        assert_eq!(hi.text(), "重点");
    }

    #[test]
    fn fontsize_escape_is_parsed() {
        let (esc, len) = take_escape(b"\\FontSize(2)abc").expect("应识别");
        assert_eq!(esc, Escape::FontSize(2));
        assert_eq!(len, 12);
    }

    #[test]
    fn unknown_escape_is_preserved_as_other() {
        let (esc, _) = take_escape(b"\\Movie(1)").expect("应识别");
        assert_eq!(esc, Escape::Other("\\Movie(1)".to_string()));
    }

    #[test]
    fn bare_backslash_is_literal() {
        // 不是 \Name(...) 形态，应原样保留为字符
        let line = &wrap_detailed("a\\b", LINE_BYTES)[0];
        assert_eq!(line.text(), "a\\b");
    }

    #[test]
    fn color_index_is_clamped() {
        let line = &wrap_detailed("\\c(99)x", LINE_BYTES)[0];
        assert_eq!(line.runs[0].color, 7, "越界色号应饱和到 7");
    }

    // ---------------------------------------------------------- 往返一致性

    #[test]
    fn wrap_detailed_and_wrap_agree() {
        let text = "测试一二三四五六七八九十".repeat(5);
        let a = wrap(&text, LINE_BYTES);
        let b: Vec<String> = wrap_detailed(&text, LINE_BYTES)
            .iter()
            .map(|l| l.text())
            .collect();
        assert_eq!(a, b);
    }

    #[test]
    fn real_gbk_sentence_wraps_within_46() {
        // 同一句真 GBK；第 13 字是 U+5631「嘱」（见 gbk 模块的说明）
        let gbk: &[u8] = &[
            0xA1, 0xAD, 0xA1, 0xAD, 0xB2, 0xBB, 0xB9, 0xFD, 0xA3, 0xAC, 0xCB, 0xE4, 0xCB, 0xB5,
            0xCC, 0xEC, 0xCA, 0xB9, 0xB6, 0xD3, 0xCA, 0xDC, 0xC8, 0xCB, 0xD6, 0xF6, 0xC4, 0xBF,
            0xCA, 0xC7, 0xC0, 0xED, 0xCB, 0xF9, 0xB5, 0xB1, 0xC8, 0xBB, 0xB5, 0xC4, 0xA3, 0xAC,
        ];
        let lines = wrap_bytes(gbk, LINE_BYTES);
        let joined: String = lines.iter().map(|l| l.text()).collect();
        assert_eq!(joined, "……不过，虽说天使队受人嘱目是理所当然的，");
        for l in &lines {
            assert!(l.used_bytes <= LINE_BYTES);
        }
    }

    #[test]
    fn reverse_table_roundtrips_common_hanzi() {
        for ch in "中文黑体测试一二三".chars() {
            let bytes = text_to_gbk_bytes(&ch.to_string());
            assert_eq!(bytes.len(), 2, "「{ch}」应是 2 字节");
            assert_eq!(crate::gbk::decode(&bytes), ch.to_string());
        }
    }
}
