//! IPF 容器格式（只读）：索引 + 分卷 + `Z0` 解压。
//!
//! 规格来源：`docs/02-容器格式规格.md`，仲裁见 `docs/06-规格仲裁与整合.md`。
//!
//! # 结构
//!
//! ```text
//! gadatNNN.pak :  "IPF "(4) + u32LE count(4) + count × { hash, offset, size }（各 u32LE）
//! gadatNNN.pMM :  分卷数据，MM = offset >> 28
//! ```
//!
//! 卷内偏移 = `offset & 0x0FFF_FFFF`。
//!
//! # 压缩
//!
//! 条目可能以 `"Z0"` 开头，表示 raw deflate：
//!
//! ```text
//! "Z0"(2) + u32BE 原始大小(4) + u32BE CRC32(4) + raw deflate 数据
//! ```
//!
//! ⚠ 头部字段划分有两种等价说法（见 docs/06 §1 裁决 2），解压后必须用
//! **实际长度**校验，不盲信头部 —— 见 [`z0::decode_block`]。
//!
//! # 硬约束
//!
//! 原始 `*.pak` / `*.p00..pNN` **只读**，解压全在内存里完成，任何情况下
//! 都不向磁盘写散文件。
//!
//! # 快速上手
//!
//! ```no_run
//! use fmt_hub::{data_dir, HubArchive};
//!
//! let archive = HubArchive::open(&data_dir(), 0)?;
//! for entry in archive.entries() {
//!     let bytes = archive.read(entry)?;
//!     println!("{:08X} → {} 字节", entry.hash, bytes.len());
//! }
//! # Ok::<(), asset_source::AssetError>(())
//! ```

// 项目风格：这些是给上层用的完整接口，测试也依赖它们
#![allow(dead_code)]

pub mod archive;
pub mod crc32;
pub mod inflate;
pub mod z0;

pub use archive::{
    data_dir, parse_index, Entry, EntryMeta, HubArchive, Storage, DEFAULT_DAT_DIR, ENTRY_LEN,
    INDEX_HEADER_LEN, IPF_MAGIC, LOCAL_MASK,
};
pub use crc32::{crc32, Crc32};
pub use inflate::{
    inflate, inflate_prefix, inflate_raw, InflateError, DEFAULT_MAX_OUTPUT, WINDOW_SIZE,
};
pub use z0::{decode_block, is_z0, Z0Header, Z0_HEADER_LEN, Z0_MAGIC};

/// 一组常用类型的前置导入。
pub mod prelude {
    pub use crate::{data_dir, Entry, HubArchive, Storage};
    pub use asset_source::{AssetError, AssetKey, AssetSource};
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// 真实资源目录（不存在就跳过依赖它的测试，而不是失败）。
    fn dat_dir() -> Option<PathBuf> {
        let dir = data_dir();
        if dir.join("gadat000.pak").is_file() {
            Some(dir)
        } else {
            None
        }
    }

    /// 用固定种子的伪随机数（不引入外部 crate）。
    fn lcg(seed: u32) -> impl FnMut() -> u32 {
        let mut s = seed;
        move || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            s
        }
    }

    // ------------------------------------------------------------------
    // 验收 2：gadat000.pak 全部 33 条，解压长度与 Z0 头一致
    // ------------------------------------------------------------------

    #[test]
    fn gadat000_all_33_entries() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");

        assert_eq!(archive.entries().len(), 33, "gadat000 应有 33 条");

        let mut z0_count = 0;
        let mut raw_count = 0;
        let mut total = 0usize;

        for (i, entry) in archive.entries().iter().enumerate() {
            let meta = archive.meta(entry).expect("读元信息失败");
            let bytes = archive
                .read(entry)
                .unwrap_or_else(|e| panic!("第 {i} 条（hash {:08X}）读取失败: {e}", entry.hash));

            assert_eq!(bytes.len(), meta.logical_size() as usize, "第 {i} 条长度不符");
            match meta.storage {
                Storage::Z0 { .. } => z0_count += 1,
                Storage::Raw => raw_count += 1,
            }
            total += bytes.len();
        }

        // docs/02 §4.1 实测：gadat000 = 29 个 Z0 + 4 条原样
        assert_eq!(z0_count, 29, "Z0 条目数应为 29");
        assert_eq!(raw_count, 4, "原样条目数应为 4");
        println!("gadat000: 33 条，解压共 {total} 字节（Z0={z0_count}, raw={raw_count}）");
    }

    // ------------------------------------------------------------------
    // 验收 3：gadat010.pak 的 43 条
    // ------------------------------------------------------------------

    #[test]
    fn gadat010_all_43_entries() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 10).expect("打开 gadat010 失败");

        assert_eq!(archive.entries().len(), 43, "gadat010 应有 43 条");
        // 这个容器横跨两个分卷，正好验证「分卷按需打开」
        assert_eq!(archive.volumes().len(), 2, "gadat010 应有 2 个分卷");
        assert!(archive.volumes().contains_key(&0));
        assert!(archive.volumes().contains_key(&1));

        for (i, entry) in archive.entries().iter().enumerate() {
            let bytes = archive
                .read(entry)
                .unwrap_or_else(|e| panic!("第 {i} 条读取失败: {e}"));
            assert_eq!(bytes.len(), entry.size as usize, "第 {i} 条原样存储，长度应为 size");
            // docs/02 §4.1：gadat010 全部原样存储，且全是 WAV
            assert_eq!(&bytes[0..4], b"RIFF", "第 {i} 条应是 RIFF 波形");
        }
    }

    // ------------------------------------------------------------------
    // 验收 4：改坏一个字节后 CRC32 必须报错
    // ------------------------------------------------------------------

    #[test]
    fn corrupted_byte_fails_crc_on_real_data() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");

        // 找第一条 Z0 条目
        let entry = archive
            .entries()
            .iter()
            .find(|e| matches!(archive.meta(e).map(|m| m.storage), Ok(Storage::Z0 { .. })))
            .copied()
            .expect("gadat000 里应当有 Z0 条目");

        // 原样可解
        let good = archive.read(&entry).expect("完好数据应当解压成功");
        assert!(!good.is_empty());

        // 复制一份 Z0 块，改坏 deflate 数据里的一个字节
        let mut stored = archive.read_stored(&entry).expect("读原始存储字节失败");
        let payload_start = Z0_HEADER_LEN;
        assert!(stored.len() > payload_start + 16, "样本太短，不足以改坏");
        // 改中间一个字节：既破坏长度也可能破坏内容，两种都必须被抓住
        let mid = payload_start + (stored.len() - payload_start) / 2;
        stored[mid] ^= 0xFF;

        let err = decode_block(&stored).expect_err("改坏一个字节后必须报错");
        let msg = err.to_string();
        assert!(
            msg.contains("CRC32") || msg.contains("解压") || msg.contains("长度不符"),
            "错误应当指明 CRC/解压/长度，实际: {msg}"
        );
    }

    /// 改坏真实分卷里 Z0 头的 CRC 字段也要被抓到（证明不盲信头部）。
    #[test]
    fn corrupted_header_on_real_data() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");
        let entry = archive
            .entries()
            .iter()
            .find(|e| matches!(archive.meta(e).map(|m| m.storage), Ok(Storage::Z0 { .. })))
            .copied()
            .expect("应当有 Z0 条目");

        let mut stored = archive.read_stored(&entry).expect("读原始字节失败");
        stored[6] ^= 0xFF; // 改坏头部 CRC 的最高字节
        let err = decode_block(&stored).expect_err("头部 CRC 被改坏必须报错");
        assert!(err.to_string().contains("CRC32"), "实际: {err}");
    }

    // ------------------------------------------------------------------
    // 全库一致性（重一些，验证「解压长度 == 头记录长度」这条主断言）
    // ------------------------------------------------------------------

    /// 遍历所有 IPF 容器，逐条解压并校验 CRC（22930 条全覆盖）。
    ///
    /// 这条测试很重（会读约 1.5 GiB 分卷、解压约 600 MiB），默认 `#[ignore]`，
    /// 用 `cargo test --offline -- --ignored full_library` 手动跑。
    #[test]
    #[ignore = "全库 22930 条，耗时较长，手动运行"]
    fn full_library_all_entries_verify() {
        let Some(dir) = dat_dir() else { return };

        let ids = [
            0u32, 1, 2, 10, 11, 12, 20, 30, 31, 32, 41, 42,
        ];
        let mut entries = 0usize;
        let mut z0 = 0usize;
        let mut raw = 0usize;
        let mut decoded = 0u64;

        for id in ids {
            let archive = HubArchive::open(&dir, id).unwrap_or_else(|e| panic!("打开 {id} 失败: {e}"));
            for entry in archive.entries() {
                let meta = archive.meta(entry).expect("元信息失败");
                let bytes = archive
                    .read(entry)
                    .unwrap_or_else(|e| panic!("{id}/{:08X} 读取失败: {e}", entry.hash));
                assert_eq!(
                    bytes.len(),
                    meta.logical_size() as usize,
                    "{id}/{:08X} 长度不符",
                    entry.hash
                );
                match meta.storage {
                    Storage::Z0 { .. } => z0 += 1,
                    Storage::Raw => raw += 1,
                }
                decoded += bytes.len() as u64;
                entries += 1;
            }
        }

        println!(
            "全库: {entries} 条（Z0={z0}, raw={raw}），解压共 {decoded} 字节"
        );
        // docs/02 §4.1 实测总计
        assert_eq!(entries, 22930, "全库条目数应为 22930");
        assert_eq!(z0, 7200, "Z0 条目数应为 7200");
        assert_eq!(raw, 15730, "原样条目数应为 15730");
    }

    // ------------------------------------------------------------------
    // 容器结构校验
    // ------------------------------------------------------------------

    /// 索引长度强校验：`8 + 12*count` 必须精确等于文件大小。
    #[test]
    fn index_size_is_exact_for_all_real_paks() {
        let Some(dir) = dat_dir() else { return };
        for id in [0u32, 1, 2, 10, 11, 12, 20, 30, 31, 32, 41, 42] {
            let pak = dir.join(format!("gadat{id:03}.pak"));
            let bytes = std::fs::read(&pak).expect("读索引失败");
            let entries = parse_index(&bytes).unwrap_or_else(|e| panic!("{}: {e}", pak.display()));
            assert_eq!(
                INDEX_HEADER_LEN + ENTRY_LEN * entries.len(),
                bytes.len(),
                "{} 的索引长度应当精确吻合",
                pak.display()
            );
        }
    }

    /// 分卷末条目必须精确贴到卷尾（实测 29 卷全部成立）。
    #[test]
    fn volumes_end_exactly_at_file_length() {
        let Some(dir) = dat_dir() else { return };
        for id in [0u32, 1, 2, 10, 12] {
            let archive = HubArchive::open(&dir, id).unwrap_or_else(|e| panic!("打开 {id}: {e}"));
            for (&vol, &len) in archive.volumes() {
                let end = archive
                    .entries()
                    .iter()
                    .filter(|e| e.volume() == vol)
                    .map(|e| e.local_offset() as u64 + e.size as u64)
                    .max()
                    .unwrap_or(0);
                assert_eq!(end, len, "gadat{id:03} p{vol:02} 末条目未贴到卷尾");
            }
        }
    }

    /// hash 在单个容器内升序且无重复（`docs/02` §2.3）。
    #[test]
    fn hashes_are_sorted_and_unique() {
        let Some(dir) = dat_dir() else { return };
        for id in [0u32, 1, 2, 10, 11, 12] {
            let archive = HubArchive::open(&dir, id).unwrap_or_else(|e| panic!("打开 {id}: {e}"));
            let hashes: Vec<u32> = archive.entries().iter().map(|e| e.hash).collect();
            let mut sorted = hashes.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(hashes, sorted, "gadat{id:03} 的 hash 应升序且无重复");
        }
    }

    /// 二分查找必须能命中每一条（并验证 `find_by_hash` 与线性扫描一致）。
    #[test]
    fn hash_lookup_finds_every_entry() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");
        for entry in archive.entries() {
            let found = archive.find_by_hash(entry.hash).expect("二分查找应当命中");
            assert_eq!(found, entry);
        }
        assert!(archive.find_by_hash(0xFFFF_FFFF).is_none(), "不存在的 hash 应当返回 None");
    }

    /// `logical_size()` 只读 10 字节头部即可，不需要解压。
    #[test]
    fn logical_size_reads_only_header() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");
        for entry in archive.entries() {
            let meta = archive.meta(entry).expect("元信息失败");
            match meta.storage {
                Storage::Z0 { original_size, .. } => {
                    assert_eq!(meta.logical_size(), original_size);
                }
                Storage::Raw => assert_eq!(meta.logical_size(), entry.size),
            }
        }
    }

    /// 魔数嗅探：gadat000 的 Z0 条目解开后都是 IIDX，
    /// 且嗅探只解出前几个字节（不需要整条解压）。
    #[test]
    fn sniff_detects_iidx() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");
        let mut iidx = 0;
        for entry in archive.entries() {
            let magic = archive.sniff(entry).expect("嗅探失败");
            if &magic == b"IIDX" {
                iidx += 1;
            }
        }
        // docs/02 §4.4：gadat000 的条目全是 IIDX
        assert_eq!(iidx, 33, "gadat000 应当全部是 IIDX");
    }

    /// `AssetSource` 实现：按 hash 读、按 `size` 拿长度、`contains` 判存在。
    ///
    /// 注意 `HubArchive` 自己也有一个 `read(&Entry)`（规格要求的接口），
    /// 它会**遮蔽** trait 里的 `read(&AssetKey)`，所以下面用全限定名调用 trait 方法。
    #[test]
    fn asset_source_impl() {
        use asset_source::{AssetKey, AssetSource};
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 0).expect("打开 gadat000 失败");

        let entry = archive.entries()[0];
        let key = AssetKey::hash(entry.hash);

        assert!(archive.contains(&key));
        let size = archive.size(&key).expect("size 应当可读");
        let bytes = AssetSource::read(&archive, &key).expect("read 应当成功");
        assert_eq!(bytes.len() as u32, size);
        assert_eq!(AssetSource::resolve_hash(&archive, &key), Some(entry.hash));

        // 不存在的 hash
        let missing = AssetKey::hash(0xFFFF_FFFF);
        assert!(!archive.contains(&missing));
        assert!(AssetSource::read(&archive, &missing).is_err());
    }

    /// 分卷缺失时打开容器必须报 `Corrupt`，而不是等到读取才炸。
    #[test]
    fn missing_volume_is_detected_on_open() {
        let Some(dir) = dat_dir() else { return };
        // 拷一份索引到临时目录，但不拷分卷
        let tmp = std::env::temp_dir().join(format!("ga_fmt_hub_test_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).expect("建临时目录");
        std::fs::copy(dir.join("gadat000.pak"), tmp.join("gadat000.pak")).expect("拷索引");

        let err = HubArchive::open(&tmp, 0).expect_err("缺分卷应当打开失败");
        assert!(
            err.to_string().contains("分卷缺失") || err.to_string().contains("分卷"),
            "实际: {err}"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// 截断的分卷必须被抓到（末条目贴不到卷尾）。
    #[test]
    fn truncated_volume_is_detected() {
        let Some(dir) = dat_dir() else { return };
        let tmp = std::env::temp_dir().join(format!("ga_fmt_hub_trunc_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).expect("建临时目录");
        std::fs::copy(dir.join("gadat000.pak"), tmp.join("gadat000.pak")).expect("拷索引");
        // 拷一个被截断的分卷
        let vol = std::fs::read(dir.join("gadat000.p00")).expect("读分卷");
        std::fs::write(tmp.join("gadat000.p00"), &vol[..vol.len() / 2]).expect("写截断分卷");

        let err = HubArchive::open(&tmp, 0).expect_err("截断分卷应当打开失败");
        assert!(
            err.to_string().contains("分卷") || err.to_string().contains("越界"),
            "实际: {err}"
        );

        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// 端到端：把整条资源拿去做「长度 + 实际重算 CRC」的独立校验。
    #[test]
    fn z0_header_matches_actual_crc() {
        let Some(dir) = dat_dir() else { return };
        let archive = HubArchive::open(&dir, 2).expect("打开 gadat002 失败");
        // gadat002 全部是 Z0（docs/02 §4.1）
        let mut checked = 0;
        for entry in archive.entries().iter().take(64) {
            let stored = archive.read_stored(entry).expect("读原始字节");
            let header = Z0Header::parse(&stored).expect("应当是 Z0 块");
            let bytes = archive.read(entry).expect("解压失败");
            assert_eq!(bytes.len(), header.original_size as usize);
            assert_eq!(crc32(&bytes), header.crc32);
            checked += 1;
        }
        assert_eq!(checked, 64);
    }
}
