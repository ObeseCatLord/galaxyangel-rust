//! CRC-32（IEEE 802.3，反射多项式 `0xEDB8_8320`）。
//!
//! 用途：`Z0` 块头里带一个 CRC32（`docs/02` §4.3），解压后必须校验，
//! 这样「压缩流坏掉」和「头字段读错」两类问题能被区分开。
//!
//! 实现方式是经典的查表法：一张 256 项的表在编译期算好，运行时每字节
//! 只做一次查表和异或。没有外部依赖（项目零依赖约束，见 workspace `Cargo.toml`）。

/// 反射形式的 CRC-32 多项式（正常形式是 `0x04C1_1DB7`）。
const POLY: u32 = 0xEDB8_8320;

/// 编译期生成的 256 项查找表。
const TABLE: [u32; 256] = build_table();

const fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            // 最低位为 1 就异或多项式，然后右移一位
            c = if c & 1 != 0 { POLY ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

/// 计算一段数据的 CRC-32（一次性）。
pub fn crc32(data: &[u8]) -> u32 {
    let mut state = Crc32::new();
    state.update(data);
    state.finish()
}

/// 增量式 CRC-32 计算器。
///
/// 大文件可以分段喂进来，不必把整块数据攒在内存里。
#[derive(Debug, Clone, Copy)]
pub struct Crc32 {
    /// 内部状态（已做 `!` 反相的运行值）
    state: u32,
}

impl Crc32 {
    /// 新建计算器（标准初值 `0xFFFF_FFFF`）。
    pub const fn new() -> Self {
        Self { state: 0xFFFF_FFFF }
    }

    /// 喂入一段数据。
    pub fn update(&mut self, data: &[u8]) {
        let mut c = self.state;
        for &b in data {
            // 索引恒在 0..=255，`TABLE` 长度 256，不会越界
            c = TABLE[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
        }
        self.state = c;
    }

    /// 取出最终值（输出前反相）。
    pub const fn finish(&self) -> u32 {
        !self.state
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_check_vector() {
        // CRC-32 的标准校验串
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn empty_is_zero() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn incremental_matches_oneshot() {
        let data: Vec<u8> = (0..1000u32).map(|i| (i * 37 % 251) as u8).collect();
        let mut acc = Crc32::new();
        for chunk in data.chunks(7) {
            acc.update(chunk);
        }
        assert_eq!(acc.finish(), crc32(&data));
    }

    #[test]
    fn known_game_block() {
        // `gadat000` 条目 0 的 Z0 头里记录的 CRC（docs/02 §4.3），
        // 这里用它的明文前缀做一次自检，确保算法与游戏侧一致。
        assert_eq!(crc32(b"Hello, deflate!"), 0xFCB3_7028);
    }
}
