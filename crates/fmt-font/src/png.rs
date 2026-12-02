//! 最小 PNG 编码器（**仅用于 `target/` 下的调试产物**）。
//!
//! # 为什么要自己写
//!
//! 本 workspace 是离线 + vendor 的，`vendor/` 里**没有** `png`/`image` 这类
//! 编码库（只有解码方向由 `fmt-image` 自己做）。而验收要求「把渲染结果存成 PNG
//! 供人眼看」，所以这里用几十行拼一个**只写不读**的编码器。
//!
//! # 实现取舍
//!
//! * 用 **zlib stored（不压缩）块**，即 `deflate` 的 `BTYPE=00`。
//!   这样完全不需要实现 Huffman/滑动窗口，产物只是比压缩版大一些，
//!   而这些文件只落在 `target/font_debug/` 给人看，体积无所谓。
//! * 支持 **RGBA8**（`color type = 6`）与 **灰度**（`color type = 0`，
//!   用于直接看 alpha 蒙版）两种。
//! * 仍然写正确的 CRC32 与 Adler-32，任何看图工具都能打开。
//!
//! CRC32 直接复用 `fmt-hub` 的实现吗？不——那个 crate 会拖进容器层依赖，
//! 而为 20 行代码多一层依赖不划算，这里自带一份（IEEE 反射多项式）。

/// CRC-32（IEEE 802.3，反射多项式 `0xEDB8_8320`）——PNG 的块校验用。
fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ u32::from(b)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// Adler-32 —— zlib 流尾部校验。
fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

/// 往 `out` 追加一个 PNG 块：`len | type | data | crc`。
fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    // CRC 覆盖「类型 + 数据」，不含长度
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

/// 把原始扫描行数据包成 zlib 流（全部用 stored 块，不压缩）。
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    // zlib 头：CMF=0x78（deflate, 32K 窗口）、FLG=0x01（不压缩、无字典、校验位合规）
    let mut out = vec![0x78u8, 0x01];
    // 空输入也要产出「一个空的最终 stored 块」，否则解压器无块可读
    if raw.is_empty() {
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xFF, 0xFF]);
        out.extend_from_slice(&adler32(raw).to_be_bytes());
        return out;
    }
    const MAX: usize = 65_535;
    let mut chunks = raw.chunks(MAX).peekable();
    while let Some(chunk) = chunks.next() {
        let is_last = chunks.peek().is_none();
        out.push(u8::from(is_last)); // BFINAL + BTYPE=00
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// 每行前面那个 filter 字节：`0` = None。
fn filtered_rows(data: &[u8], width: usize, height: usize, channels: usize) -> Vec<u8> {
    let stride = width * channels;
    let mut raw = Vec::with_capacity((stride + 1) * height);
    for y in 0..height {
        raw.push(0); // filter type: None
        let at = y * stride;
        raw.extend_from_slice(&data[at..at + stride]);
    }
    raw
}

fn write_png(
    path: &std::path::Path,
    data: &[u8],
    width: u32,
    height: u32,
    channels: usize,
) -> std::io::Result<()> {
    let color_type: u8 = if channels == 4 { 6 } else { 0 };
    let raw = filtered_rows(data, width as usize, height as usize, channels);

    let mut png = Vec::new();
    // 8 字节签名
    png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    // IHDR：宽、高、位深 8、颜色类型、压缩 0、过滤 0、隔行 0
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, color_type, 0, 0, 0]);
    push_chunk(&mut png, b"IHDR", &ihdr);
    push_chunk(&mut png, b"IDAT", &zlib_stored(&raw));
    push_chunk(&mut png, b"IEND", &[]);

    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, png)
}

/// 把 RGBA8 写入 PNG（`data.len()` 必须是 `width * height * 4`）。
pub fn write_rgba(
    path: &std::path::Path,
    data: &[u8],
    width: u32,
    height: u32,
) -> std::io::Result<()> {
    assert_eq!(
        data.len(),
        width as usize * height as usize * 4,
        "RGBA 长度与尺寸不符"
    );
    write_png(path, data, width, height, 4)
}

/// 把 8 位灰度（例如 alpha 蒙版）写入 PNG（`data.len()` 必须是 `width * height`）。
pub fn write_gray(
    path: &std::path::Path,
    data: &[u8],
    width: u32,
    height: u32,
) -> std::io::Result<()> {
    assert_eq!(
        data.len(),
        width as usize * height as usize,
        "灰度长度与尺寸不符"
    );
    write_png(path, data, width, height, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_known_vectors() {
        // 标准测试向量
        assert_eq!(crc32(b""), 0x0000_0000);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn adler32_matches_known_vectors() {
        assert_eq!(adler32(b""), 1);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn zlib_stored_has_valid_header_and_trailer() {
        let z = zlib_stored(b"hello");
        assert_eq!(&z[..2], &[0x78, 0x01]);
        assert_eq!(&z[z.len() - 4..], &adler32(b"hello").to_be_bytes());
        // 块头：BFINAL=1 | BTYPE=00
        assert_eq!(z[2], 0x01);
        assert_eq!(u16::from_le_bytes([z[3], z[4]]), 5);
        assert_eq!(u16::from_le_bytes([z[5], z[6]]), !5u16);
    }

    #[test]
    fn zlib_stored_splits_large_input() {
        // 超过 65535 必须分块，否则长度字段溢出
        let big = vec![7u8; 70_000];
        let z = zlib_stored(&big);
        // 头 2 + 第一块 5+65535 + 第二块 5+4465 + adler 4
        assert_eq!(z.len(), 2 + 5 + 65_535 + 5 + 4_465 + 4);
    }

    #[test]
    fn writes_readable_png_header() {
        // 沙箱下系统临时目录不一定可写，测试文件落到 workspace 的 target/ 下
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("target")
            .join("font_debug");
        let path = dir.join("png_selftest_gray.png");
        let data = vec![128u8; 4 * 3];
        write_gray(&path, &data, 4, 3).expect("写 PNG 失败");
        let bytes = std::fs::read(&path).expect("读回失败");
        assert_eq!(
            &bytes[..8],
            &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
        );
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(
            u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
            4
        );
        assert_eq!(
            u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
            3
        );
        assert_eq!(bytes[25], 0); // 灰度 color type
        let _ = std::fs::remove_file(&path);
    }
}
