//! 字节 ↔ 文本的**无损**映射。
//!
//! # 为什么不用 UTF-8 解码
//!
//! 真实 `.scn` 的正文是 **GBK/GB18030 简体中文**
//! （`docs/04-脚本与音频规格.md` §4.3，已实测确认，不是日文 Shift-JIS、不是 UTF-8）。
//!
//! 本项目是**零外部依赖**，所以要手写 GBK 解码就得带一张 23940 条目的映射表，
//! 体积与出错面都不划算。而解析器**根本不需要知道中文是什么字**：
//! 语法结构全是 ASCII（`{` `}` `[` `]` `@` `\` `:` `>` `<` `=` `,` `(` `)`），
//! 中文只是「歌词内容」，原样搬进 `String` 即可。
//!
//! 因此这里采用 **Latin-1（ISO-8859-1）逐字节映射**：
//! 字节 `b` → 码位 `U+00b`，再变回去是恒等。**零信息丢失**，且 `String`
//! 里的每个 `char` 与源文件的一个字节一一对应。
//!
//! # 为什么这样也安全
//!
//! GBK 双字节字符的**尾字节范围是 `0x40`~`0xFE`**，其中**不含**任何
//! 语法分隔符：
//!
//! | 分隔符 | 字节 | 在 GBK 尾字节范围内？ |
//! |---|---:|:---:|
//! | `,` | `0x2C` | 否 |
//! | `(` | `0x28` | 否 |
//! | `)` | `0x29` | 否 |
//! | `<` | `0x3C` | 否 |
//! | `=` | `0x3D` | 否 |
//! | `>` | `0x3E` | 否 |
//! | `:` | `0x3A` | 否 |
//! | `[` | `0x5B` | **是** ⚠ |
//! | `\` | `0x5C` | **是** ⚠ |
//! | `]` | `0x5D` | **是** ⚠ |
//! | `@` | `0x40` | **是** ⚠ |
//! | `{` | `0x7B` | **是** ⚠ |
//! | `}` | `0x7D` | **是** ⚠ |
//!
//! ⚠ 的那些**绝不能在任意位置扫描**：中文正文里可能出现 0x5C 0x5B 等字节。
//! 所以解析器只在**行首**（`0x40` 等出现在行首必是 ASCII，因为 GBK 前导字节
//! 恒 `>= 0x81`）以及 `,` / `(` / `)`（安全）上做判断。
//! 这条约束写进了 [`crate::parser`] 的注释里。
//!
//! UTF-8 源同样安全：UTF-8 的后续字节恒 `0x80..=0xBF`，也不会撞上任何 ASCII 分隔符。

/// 单字节 → `char` 的下界。
const LATIN1_MAX: u8 = 0xFF;

/// 把原始字节**无损**映射成 `String`（Latin-1，一个字节 = 一个 `char`）。
///
/// 非 ASCII 部分（GBK 中文）在结果里是 `U+0080..=U+00FF` 的乱码样字符，
/// 这是**故意的**：它保留的是原字节，UI 层用 [`text_to_bytes`] 取回 GBK 字节
/// 再交给真正的 GBK 解码器即可。
pub fn bytes_to_text(bytes: &[u8]) -> String {
    // Latin-1 是定长映射，容量可以直接预分配
    let mut s = String::with_capacity(bytes.len());
    for &b in bytes {
        s.push(b as char);
    }
    s
}

/// [`bytes_to_text`] 的逆运算。返回 `None` 表示字符串里有 `U+00FF` 以上的字符，
/// 说明它不是本 crate 的 Latin-1 映射产生的（比如外部传进来的真 UTF-8 文本）。
pub fn text_to_bytes(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len());
    for ch in s.chars() {
        let b = u32::from(ch);
        if b > u32::from(LATIN1_MAX) {
            return None;
        }
        out.push(b as u8);
    }
    Some(out)
}

/// 该文本里是否含有非 ASCII 字节（即：含中文正文）。
pub fn has_non_ascii(s: &str) -> bool {
    !s.is_ascii()
}

/// 把 GBK 字节渲染成便于人眼看日志的转义形式（`<GBK:81 A4>`）。
///
/// 只用于测试与统计输出，不参与解析。
pub fn escape_for_log(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut pending: Vec<u8> = Vec::new();
    for &b in bytes {
        if b.is_ascii() {
            if !pending.is_empty() {
                out.push_str(&format_word(&pending));
                pending.clear();
            }
            out.push(b as char);
        } else {
            pending.push(b);
        }
    }
    if !pending.is_empty() {
        out.push_str(&format_word(&pending));
    }
    out
}

fn format_word(word: &[u8]) -> String {
    let hex: Vec<String> = word.iter().map(|b| format!("{b:02X}")).collect();
    format!("<{}>", hex.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_roundtrip_is_lossless() {
        // 含 GBK 危险尾字节 0x5B / 0x5C / 0x5D / 0x40 / 0x7B / 0x7D 的真实序列
        let bytes: Vec<u8> = (0u8..=255).collect();
        let text = bytes_to_text(&bytes);
        assert_eq!(text.chars().count(), 256);
        assert_eq!(text_to_bytes(&text).expect("应当可逆"), bytes);
    }

    #[test]
    fn real_gbk_sentence_roundtrip() {
        // `……不过，虽说天使队受人瞩目是理所当然的，`
        let gbk = [
            0xA1, 0xAD, 0xA1, 0xAD, 0xB2, 0xBB, 0xB9, 0xFD, 0xA3, 0xAC, 0xCB, 0xE4, 0xCB, 0xB5,
            0xCC, 0xEC, 0xCA, 0xB9, 0xB6, 0xD3, 0xCA, 0xDC, 0xC8, 0xCB, 0xD6, 0xF6, 0xC4, 0xBF,
            0xCA, 0xC7, 0xC0, 0xED, 0xCB, 0xF9, 0xB5, 0xB1, 0xC8, 0xBB, 0xB5, 0xC4, 0xA3, 0xAC,
        ];
        let text = bytes_to_text(&gbk);
        assert!(has_non_ascii(&text));
        assert_eq!(text_to_bytes(&text).unwrap(), gbk);
    }

    #[test]
    fn gbk_trail_bytes_never_collide_with_separators() {
        // GBK 尾字节范围 0x40..=0xFE；逐个确认语法分隔符不在其中
        const TRAIL_MIN: u8 = 0x40;
        for sep in [b',', b'(', b')', b'<', b'=', b'>', b':', b'"', b'\''] {
            assert!(sep < TRAIL_MIN, "分隔符 {sep:#04X} 落在 GBK 尾字节范围内！");
        }
        // 反例（必须在解析里避开）：这些确实在尾字节范围内
        for risky in [b'[', b'\\', b']', b'@', b'{', b'}'] {
            assert!(risky >= TRAIL_MIN);
        }
    }

    #[test]
    fn utf8_text_is_rejected_by_text_to_bytes() {
        assert!(text_to_bytes("中文").is_none());
        assert_eq!(text_to_bytes("IDS0001").unwrap(), b"IDS0001");
    }

    #[test]
    fn log_escape_shows_hex() {
        let got = escape_for_log(&[b'\\', 0x81, 0xA4]);
        assert_eq!(got, "\\<81 A4>");
    }
}
