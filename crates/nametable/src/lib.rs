//! 文件名哈希表。
//!
//! 容器索引里只有 32 位哈希，没有文件名。本 crate 用 [`filehash`] 对一份
//! 文件名清单建表，实现 hash → 名字的反查。
//!
//! 规格来源：`docs/04-脚本与音频规格.md` §8，仲裁见 `docs/06-规格仲裁与整合.md` §1。
//! 实测覆盖率 **21152/22930 = 92.25%**（`tools/verify_hash.py`）。

/// 文件名哈希。
///
/// 逐 **Unicode 字符**（不是字节）计算，大小写不敏感。
///
/// ```text
/// v2 = 0; v3 = 0
/// for ch in lower(path):
///     v3 = (v3 + ch) & 0xFFFFFFFF
///     v2 = (ch + (v2 << 8)) & 0xFFFFFFFF
///     if v2 & 0xFF800000:  v2 %= 0xFFF9D7
/// return (v2 | (v3 << 24)) & 0xFFFFFFFF
/// ```
pub fn filehash(path: &str) -> u32 {
    const MOD: u32 = 0xFFF9_D7;

    let mut v2: u32 = 0;
    let mut v3: u32 = 0;

    for ch in path.chars() {
        for lower in ch.to_lowercase() {
            let c = lower as u32;
            v3 = v3.wrapping_add(c);
            v2 = c.wrapping_add(v2 << 8);
            if v2 & 0xFF80_0000 != 0 {
                v2 %= MOD;
            }
        }
    }

    v2 | (v3 << 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vector() {
        // docs/04 实测值
        assert_eq!(filehash("GAE01001.wav"), 0x9B61_6CCC);
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(filehash("PacSR.TAN"), filehash("pacsr.tan"));
    }

    #[test]
    fn empty_is_zero() {
        assert_eq!(filehash(""), 0);
    }
}
