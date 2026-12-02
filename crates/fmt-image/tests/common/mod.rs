//! 集成测试共用工具：从真实容器**流式**取载荷 + 极简 PNG 读取。
//!
//! 只读：`D:\ga\Dat` 原样读取、`docs/samples/*.png` 只读，**不向磁盘写任何文件**。
//! PNG 解码只服务于「和参考实现导出的 3 张样本逐像素对比」，
//! 因此只支持 8 位、非隔行、RGBA/RGB 的 PNG —— 样本正是这种。

#![allow(dead_code)]

use std::io::Read;
use std::path::PathBuf;

use fmt_hub::{data_dir, Entry, HubArchive};

/// 真实资源目录；不存在时返回 `None`，依赖它的测试**跳过而不是失败**。
pub fn dat_dir() -> Option<PathBuf> {
    let dir = data_dir();
    if dir.join("gadat031.pak").is_file() {
        Some(dir)
    } else {
        None
    }
}

/// 打开编号为 `id` 的容器；缺数据时返回 `None`。
pub fn open(id: u32) -> Option<HubArchive> {
    let dir = dat_dir()?;
    Some(HubArchive::open(&dir, id).unwrap_or_else(|e| panic!("打开 gadat{id:03} 失败: {e}")))
}

/// 流式读出整条载荷（分块，先按元信息预留容量）。
pub fn payload(archive: &HubArchive, entry: &Entry) -> Vec<u8> {
    let expect = archive.logical_size(entry).unwrap_or(0) as usize;
    let mut reader = archive
        .open_reader(entry)
        .unwrap_or_else(|e| panic!("open_reader({:08X}) 失败: {e}", entry.hash));
    let mut out = Vec::with_capacity(expect);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .unwrap_or_else(|e| panic!("读 {:08X} 失败: {e}", entry.hash));
        if n == 0 {
            break;
        }
        out.extend_from_slice(&buf[..n]);
    }
    assert_eq!(out.len(), expect, "{:08X} 长度与元信息不符", entry.hash);
    out
}

/// 只读前 4 字节（判断 magic），**不解压整条**。
pub fn magic(archive: &HubArchive, entry: &Entry) -> [u8; 4] {
    let mut reader = archive.open_reader(entry).expect("open_reader");
    let mut head = [0u8; 4];
    reader.read_exact(&mut head).expect("读 magic");
    head
}

// ----------------------------------------------------------------------
// 极简 PNG 读取（仅测试用，只为和 docs/samples 对比）
// ----------------------------------------------------------------------

/// 解出来的 PNG：统一 RGBA8。
pub struct Png {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// 解一张 8 位非隔行 PNG；不支持的形态返回 `None`。
pub fn decode_png(bytes: &[u8]) -> Option<Png> {
    if bytes.get(..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let mut pos = 8usize;
    let mut ihdr: Option<Vec<u8>> = None;
    let mut idat = Vec::new();
    while pos + 8 <= bytes.len() {
        let len = u32::from_be_bytes(bytes.get(pos..pos + 4)?.try_into().ok()?) as usize;
        let kind = bytes.get(pos + 4..pos + 8)?;
        let data = bytes.get(pos + 8..pos + 8 + len)?;
        match kind {
            b"IHDR" => ihdr = Some(data.to_vec()),
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        pos = pos + 12 + len;
    }
    let ihdr = ihdr?;
    if ihdr.len() < 13 {
        return None;
    }
    let width = u32::from_be_bytes(ihdr[0..4].try_into().ok()?);
    let height = u32::from_be_bytes(ihdr[4..8].try_into().ok()?);
    let bit_depth = ihdr[8];
    let color_type = ihdr[9];
    let interlace = ihdr[12];
    if bit_depth != 8 || interlace != 0 {
        return None;
    }
    let channels = match color_type {
        6 => 4usize,
        2 => 3usize,
        _ => return None,
    };

    // zlib 头 2 字节之后就是 raw deflate，直接用 fmt-hub 的实现解
    let stride = width as usize * channels;
    let want = (stride + 1) * height as usize;
    let raw = fmt_hub::inflate_raw(idat.get(2..)?, want, want.checked_mul(2)?).ok()?;
    if raw.len() < want {
        return None;
    }

    // 逐行反滤波（PNG 规范 9.2）
    let mut out = vec![0u8; stride * height as usize];
    let mut prev = vec![0u8; stride];
    for y in 0..height as usize {
        let filter = raw[y * (stride + 1)];
        let line = &raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)];
        let cur = &mut out[y * stride..(y + 1) * stride];
        for x in 0..stride {
            let a = if x >= channels { cur[x - channels] } else { 0 };
            let b = prev[x];
            let c = if x >= channels { prev[x - channels] } else { 0 };
            let v = match filter {
                0 => line[x],
                1 => line[x].wrapping_add(a),
                2 => line[x].wrapping_add(b),
                3 => line[x].wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => line[x].wrapping_add(paeth(a, b, c)),
                _ => return None,
            };
            cur[x] = v;
        }
        prev.copy_from_slice(cur);
    }

    // RGB → RGBA
    let pixels = if channels == 4 {
        out
    } else {
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for px in out.chunks_exact(3) {
            rgba.extend_from_slice(&[px[0], px[1], px[2], 0xFF]);
        }
        rgba
    };

    Some(Png {
        width,
        height,
        pixels,
    })
}

/// PNG 的 Paeth 预测器。
fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let pa = (p - a as i16).abs();
    let pb = (p - b as i16).abs();
    let pc = (p - c as i16).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}
