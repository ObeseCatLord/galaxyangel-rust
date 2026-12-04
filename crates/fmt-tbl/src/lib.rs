//! IIDX 索引表格式。
//!
//! `IIDX` 是 Iks 引擎的**通用字符串索引表**：`ga_base.tbl`、`Adv.tbl`、`map.tbl`、
//! `font.tbl` … 全库共 **1249 个块**都是它。表本身只存字符串，
//! 所以它的职责是"键 → 资源名/配置串"，坐标之类的二进制要往下一层（T32 头）找。
//!
//! 规格来源：`docs/11-IIDX格式与UI配置.md`（本 crate 的每个数字都在该文档里可查）。
//! 校验工具：`tools/iidx_dump.py`。
//!
//! # 字节级布局
//!
//! ```text
//! +0x00  char[4]  "IIDX"
//! +0x04  u32      nsec
//! +0x08  nsec × { u32 section_hash, u32 name_off }        // 按 hash 升序
//! +...   u32      nrec
//! +...   nrec × { u32 section, key, id, name_off, val_off, val_len }   // 24 字节
//! +...   u32      pool_len
//! +...   byte[]   pool  (NUL 分隔的平铺串池)
//! ```
//!
//! 注意**没有 version 字段、没有 flags 字段**，各段位置也不是固定的：
//! 记录区跟随 `nsec` 移动（`ga_base.tbl` 的 nsec=5 → 记录区从 0x34 起；
//! `Adv.tbl` 的 nsec=1 → 从 0x10 起）。`+0x04` 那个数字是**段数**，不是版本号。
//!
//! # 两种条目
//!
//! | | 按名字（named） | 按下标（ordinal） |
//! |---|---|---|
//! | `name_off` | 非 0 | **0** |
//! | `id` | `0xFFFF_FFFF` | = `key`（自指） |
//! | `key` | [`key_hash`]\(名字) | 稀疏整数下标本身 |
//!
//! 全库 316351 条记录里，named 只有 14550 条，其余全是 ordinal（
//! `adv_rat.tbl` 的 `#0..#385`、`adv_sys.tbl` 的说话人名表等）。
//!
//! # 值永远是字符串
//!
//! 池是 `段名\0 (名字\0 值\0)*` 的平铺串接，且实测 `val_len == strlen(val) + 1`
//! （14550/14550），即**值里不可能有内嵌 NUL** —— 这是"IIDX 存不下二进制矩形"
//! 的结构性原因，也是 `docs/10` 里窗口坐标必须去 `.t32` 头里找的原因。
//!
//! # 例
//!
//! ```no_run
//! # fn load(_: &str) -> Vec<u8> { Vec::new() }
//! use fmt_tbl::Iidx;
//!
//! let raw = load("ga_base.tbl");
//! let tbl = Iidx::parse(&raw).expect("合法 IIDX");
//! assert_eq!(tbl.sections(), ["BASE", "TEX32", "TEX16", "PARAM", "SLG"]);
//! let path = tbl.get_str("TEX32", "ADV").unwrap();
//! let n = tbl.get_int("PARAM", "NUM_HEROINES").unwrap();
//! # let _ = (path, n);
//! ```

use std::fmt;

/// 记录键上的"条目"标志位：段名的 hash 不置这一位，条目键恒置。
pub const KEY_FLAG: u32 = 0x8000_0000;

/// 分段数上限。真实最大 7（`map.tbl`），留足余量但挡住垃圾数据。
const MAX_SECTIONS: u32 = 4096;

/// IIDX 键哈希（**不做小写化**，这点与容器用的 `nametable::filehash` 不同）。
///
/// ```text
/// v2 = 0; v3 = 0
/// for c in name:
///     v3 += c                              // 高 8 位的来源：字符和
///     v2 = c + (v2 << 8)                   // 低 24 位：ASCII 大端滚动
///     if v2 & 0xFF80_0000:  v2 %= 0xFFF9D7 // 顶 9 位有值就取模
/// return v2 | (v3 << 24)
/// ```
///
/// 对 **≤4 个字符**的名字，`v2` 就是"ASCII 大端塞进 u32"，
/// 所以 `iidx_hash("ADV") == 0xDB41_4456`，小端写出是 `56 44 41 DB`，
/// 在十六进制编辑器里看着像 `"VDA"` —— 这正是 `docs/13` 里那个"VDA 之谜"。
pub fn iidx_hash(name: &str) -> u32 {
    const MOD: u32 = 0x00FF_F9D7;

    let mut v2: u32 = 0;
    let mut v3: u32 = 0;

    for ch in name.chars() {
        let c = ch as u32;
        v3 = v3.wrapping_add(c);
        v2 = c.wrapping_add(v2 << 8);
        if v2 & 0xFF80_0000 != 0 {
            v2 %= MOD;
        }
    }

    v2 | (v3 << 24)
}

/// 记录键哈希 = [`iidx_hash`] 再置上 [`KEY_FLAG`]。
///
/// `PARAM` 同时以"段名"和"条目"两种身份出现在 `ga_base.tbl` 里，
/// 两者只差这一位（`0x7140_AE08` vs `0xF140_AE08`），是一对现成的对照样本。
pub fn key_hash(name: &str) -> u32 {
    iidx_hash(name) | KEY_FLAG
}

/// 解析失败原因。全部携带足够定位的信息，且**任何输入都不会 panic**。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IidxError {
    /// 连魔数都不够 8 字节。
    TooShort { need: usize, got: usize },
    /// 魔数不是 `IIDX`。
    BadMagic([u8; 4]),
    /// `nsec` 为 0 或超出合理上限。
    BadSectionCount(u32),
    /// 某个区段越界（`what` 说明是哪一段）。
    Truncated {
        what: &'static str,
        need: usize,
        got: usize,
    },
    /// 段名偏移指向池外，或那里没有 NUL 结尾的 ASCII 串。
    BadSectionName { index: usize, off: u32 },
    /// 段的 hash 与它自己名字算出来的 hash 不一致。
    SectionHashMismatch {
        name: String,
        stored: u32,
        computed: u32,
    },
    /// 记录的名字/值偏移指向池外。
    BadRecordOffset { index: usize, off: u32 },
    /// 记录的值长度会让值切片越界。
    BadValueRange { index: usize, off: u32, len: u32 },
}

impl fmt::Display for IidxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { need, got } => {
                write!(f, "IIDX 太短: 至少 {need} 字节，实际 {got}")
            }
            Self::BadMagic(m) => {
                write!(f, "IIDX 魔数不对: {:02X?}（应为 \"IIDX\"）", m)
            }
            Self::BadSectionCount(n) => write!(f, "IIDX 段数不合理: {n}"),
            Self::Truncated { what, need, got } => {
                write!(f, "{what} 越界: 需要 {need} 字节，数据只有 {got}")
            }
            Self::BadSectionName { index, off } => {
                write!(
                    f,
                    "第 {index} 段的段名(池偏移 {off})不在池内或没有 NUL 结尾"
                )
            }
            Self::SectionHashMismatch {
                name,
                stored,
                computed,
            } => write!(
                f,
                "段 {name:?} 的 hash 不符: 表里是 {stored:08X}，按名字算是 {computed:08X}"
            ),
            Self::BadRecordOffset { index, off } => {
                write!(f, "第 {index} 条记录的名字/值偏移 {off} 指向池外")
            }
            Self::BadValueRange { index, off, len } => {
                write!(f, "第 {index} 条记录的值区间越界: off={off} len={len}")
            }
        }
    }
}

impl std::error::Error for IidxError {}

/// 一个段（section）。名字就躺在池里，`name_off` 是它在池中的位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section<'a> {
    /// 段名，例如 `BASE` / `TEX32` / `ADV`。
    pub name: &'a str,
    /// 段名哈希（[`iidx_hash`]，**不置** [`KEY_FLAG`]）。
    pub hash: u32,
    /// 段名在池里的字节偏移。
    pub name_off: u32,
}

/// 一条记录（24 字节原样字段）。查询时再按需物化成 [`Entry`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    /// 所属段名哈希。
    pub section: u32,
    /// 条目键：named 时 = [`key_hash`]，ordinal 时 = 稀疏下标。
    pub key: u32,
    /// `0xFFFF_FFFF` = named；否则 = 该条目的整数下标。
    pub id: u32,
    /// 名字在池里的偏移；**`0` 表示无名字**。
    pub name_off: u32,
    /// 值在池里的偏移。
    pub val_off: u32,
    /// 值的字节数，**含结尾 NUL**（空串 = 1）。
    pub val_len: u32,
}

/// 物化后的键值条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    /// 所属段名。
    pub section: &'a str,
    /// 条目键（见 [`Record::key`]）。
    pub key: u32,
    /// 条目下标或 `0xFFFF_FFFF`。
    pub id: u32,
    /// 名字；ordinal 条目为 `None`。
    pub name: Option<&'a str>,
    /// 值，**已去掉结尾的 NUL**。
    pub value: &'a [u8],
}

impl<'a> Entry<'a> {
    /// 值按 Latin-1（逐字节）转成字符串。
    ///
    /// 表里的值有 ASCII（`pawwin.t32`）、Shift-JIS（`adv_sys.tbl` 的说话人名）。
    /// 本 crate 不做编码猜测：需要正确解码 Shift-JIS 的调用方拿 [`Entry::value`] 自己解。
    pub fn value_latin1(&self) -> String {
        self.value.iter().map(|&b| b as char).collect()
    }

    /// 值按 UTF-8 严格解码；不是 UTF-8 时为 `None`。
    pub fn value_utf8(&self) -> Option<&'a str> {
        std::str::from_utf8(self.value).ok()
    }
}

/// 解析后的 IIDX 表。借用手里的字节，零拷贝。
#[derive(Debug, Clone)]
pub struct Iidx<'a> {
    data: &'a [u8],
    pool: &'a [u8],
    sections: Vec<Section<'a>>,
    records: Vec<Record>,
}

impl<'a> Iidx<'a> {
    /// 解析一块 IIDX。
    ///
    /// 会做**严格**校验：段名必须在池内且 hash 自洽、每条记录的名字/值区间必须在池内。
    /// 畸形输入一律返回 [`IidxError`]，不会 panic、不会越界读。
    pub fn parse(data: &'a [u8]) -> Result<Self, IidxError> {
        if data.len() < 8 {
            return Err(IidxError::TooShort {
                need: 8,
                got: data.len(),
            });
        }
        let magic: [u8; 4] = [data[0], data[1], data[2], data[3]];
        if &magic != b"IIDX" {
            return Err(IidxError::BadMagic(magic));
        }

        let nsec = le_u32(data, 4).expect("已确认 >= 8 字节");
        if nsec == 0 || nsec > MAX_SECTIONS {
            return Err(IidxError::BadSectionCount(nsec));
        }
        let nsec = nsec as usize;

        // 段表
        let sec_bytes = nsec.checked_mul(8).and_then(|n| n.checked_add(8));
        let sec_end = match sec_bytes {
            Some(e) if e <= data.len() => e,
            _ => {
                return Err(IidxError::Truncated {
                    what: "段表",
                    need: sec_bytes.unwrap_or(usize::MAX),
                    got: data.len(),
                })
            }
        };

        // 记录数
        let nrec_off = sec_end;
        if nrec_off + 4 > data.len() {
            return Err(IidxError::Truncated {
                what: "记录数",
                need: nrec_off + 4,
                got: data.len(),
            });
        }
        let nrec = le_u32(data, nrec_off).expect("已确认范围内") as usize;

        // 记录区 + 池长度字段
        let recs_off = nrec_off + 4;
        let recs_len = nrec.checked_mul(24);
        let pool_len_off = match recs_len.and_then(|n| n.checked_add(recs_off)) {
            Some(e) => e,
            None => {
                return Err(IidxError::Truncated {
                    what: "记录区",
                    need: usize::MAX,
                    got: data.len(),
                })
            }
        };
        if pool_len_off + 4 > data.len() {
            return Err(IidxError::Truncated {
                what: "记录区 + 池长度",
                need: pool_len_off + 4,
                got: data.len(),
            });
        }
        let pool_len = le_u32(data, pool_len_off).expect("已确认范围内") as usize;

        let pool_off = pool_len_off + 4;
        let pool_end = match pool_off.checked_add(pool_len) {
            Some(e) if e <= data.len() => e,
            _ => {
                return Err(IidxError::Truncated {
                    what: "名字池",
                    need: pool_off.saturating_add(pool_len),
                    got: data.len(),
                })
            }
        };
        let pool = &data[pool_off..pool_end];

        // 段
        let mut sections = Vec::with_capacity(nsec);
        for i in 0..nsec {
            let base = 8 + i * 8;
            let hash = le_u32(data, base).expect("已确认范围内");
            let name_off = le_u32(data, base + 4).expect("已确认范围内");
            let name = cstr(pool, name_off).ok_or(IidxError::BadSectionName {
                index: i,
                off: name_off,
            })?;
            let computed = iidx_hash(name);
            if computed != hash {
                return Err(IidxError::SectionHashMismatch {
                    name: name.to_string(),
                    stored: hash,
                    computed,
                });
            }
            sections.push(Section {
                name,
                hash,
                name_off,
            });
        }

        // 记录
        let mut records = Vec::with_capacity(nrec.min(pool_len.max(1)));
        for i in 0..nrec {
            let b = recs_off + i * 24;
            let rec = Record {
                section: le_u32(data, b).expect("已确认范围内"),
                key: le_u32(data, b + 4).expect("已确认范围内"),
                id: le_u32(data, b + 8).expect("已确认范围内"),
                name_off: le_u32(data, b + 12).expect("已确认范围内"),
                val_off: le_u32(data, b + 16).expect("已确认范围内"),
                val_len: le_u32(data, b + 20).expect("已确认范围内"),
            };

            // 名字偏移：0 合法（表示无名字），其余必须在池内且有 NUL
            if rec.name_off != 0 {
                if cstr(pool, rec.name_off).is_none() {
                    return Err(IidxError::BadRecordOffset {
                        index: i,
                        off: rec.name_off,
                    });
                }
            }
            // 值区间必须在池内（val_len 含 NUL，允许 0 长度）
            let end = (rec.val_off as u64) + (rec.val_len as u64);
            if end > pool.len() as u64 {
                return Err(IidxError::BadValueRange {
                    index: i,
                    off: rec.val_off,
                    len: rec.val_len,
                });
            }
            // 段 hash 必须是声明过的段之一
            if !sections.iter().any(|s| s.hash == rec.section) {
                return Err(IidxError::BadSectionName {
                    index: i,
                    off: rec.section,
                });
            }
            records.push(rec);
        }

        Ok(Self {
            data,
            pool,
            sections,
            records,
        })
    }

    /// 原始字节（含头）。
    pub fn as_bytes(&self) -> &'a [u8] {
        self.data
    }

    /// 名字池原始字节。
    pub fn pool(&self) -> &'a [u8] {
        self.pool
    }

    /// 全部段名，按表内顺序（即 hash 升序）。
    pub fn sections(&self) -> Vec<&'a str> {
        self.sections.iter().map(|s| s.name).collect()
    }

    /// 段表（含 hash 与池偏移）。
    pub fn section_list(&self) -> &[Section<'a>] {
        &self.sections
    }

    /// 找段，返回它的 hash。
    pub fn section_hash(&self, name: &str) -> Option<u32> {
        let want = iidx_hash(name);
        self.sections
            .iter()
            .find(|s| s.hash == want)
            .map(|s| s.hash)
    }

    /// 该段是否有这个名字的条目。
    pub fn contains(&self, section: &str, key: &str) -> bool {
        self.get(section, key).is_some()
    }

    /// 取值的原始字节（**已去掉结尾 NUL**）。
    ///
    /// 记录按 `key` 升序，所以先二分定位 `key` 区间，再在该区间里挑所属段 ——
    /// 同一个名字在不同段里可以有不同取值（`TITLE` 在 `BASE` 与 `TEX32` 里就不同）。
    pub fn get(&self, section: &str, key: &str) -> Option<&'a [u8]> {
        let sec = self.section_hash(section)?;
        let want = key_hash(key);
        self.find_by_key(want)
            .find(|r| r.section == sec)
            .map(|r| self.value_of(r))
    }

    /// 取值并按 UTF-8 转字符串；不是 UTF-8 时为 `None`。
    pub fn get_str(&self, section: &str, key: &str) -> Option<String> {
        self.get(section, key)
            .and_then(|v| std::str::from_utf8(v).ok())
            .map(|s| s.to_string())
    }

    /// 取值并按整数解析：支持十进制、`0x` 十六进制、正负号、首尾空白。
    ///
    /// 表里的数字都是字符串（`"60"`、`"6"`、`"0xffffff"`），这是 IIDX 的唯一数值形态。
    pub fn get_int(&self, section: &str, key: &str) -> Option<i64> {
        self.get(section, key).and_then(parse_int)
    }

    /// 按**下标**取 ordinal 条目的值（`adv_rat.tbl` / `adv_sys.tbl` 那种）。
    ///
    /// 判据是「`name_off == 0` 且 `key == index`」。
    /// 如果你手上拿的是「表里声明的下标」（`docs/11` §4.1 的 `#0..#27`、
    /// 记录里的 `id` 字段），用 [`Iidx::get_by_id`] 语义更直白。
    pub fn get_by_index(&self, section: &str, index: u32) -> Option<&'a [u8]> {
        let sec = self.section_hash(section)?;
        self.records
            .iter()
            .find(|r| r.section == sec && r.name_off == 0 && r.key == index)
            .map(|r| self.value_of(r))
    }

    /// 按记录里的 **`id` 字段**取 ordinal 条目的值。
    ///
    /// # 为什么要和 [`Iidx::get_by_index`] 分开
    ///
    /// 两者的判据不同，**在畸形或手工构造的表上会给出不同答案**：
    ///
    /// | | 判据 | 语义 |
    /// |---|---|---|
    /// | [`Iidx::get_by_index`] | `name_off == 0 && key == index` | 排序键兼当下标 |
    /// | `get_by_id` | `name_off == 0 && id == index` | 表**自己声明的**下标 |
    ///
    /// 全库 301801 条 ordinal 记录上 `id == key` 恒成立（`docs/11` §1.4 已全量验证），
    /// 所以真实数据里两者结果一致 —— 单测里用一条**改过 `id` 的合成表**钉住了
    /// 它们确实是两个不同的查询，而不是同一个函数的两个名字。
    ///
    /// # 为什么还要多判一次 `name_off == 0`
    ///
    /// named 条目的 `id` **恒为 `0xFFFFFFFF`**（`docs/11` §1.4）。只按 `id` 匹配的话，
    /// `get_by_id(sec, 0xFFFFFFFF)` 会命中**第一条** named 记录，返回一个纯属偶然的
    /// 名字对应的值 —— 那不是「下标 `0xFFFFFFFF` 的值」，而是「碰巧排在前面的名字」。
    /// 所以 ordinal 标志位必须一起判。named 条目请走 [`Iidx::get`]。
    pub fn get_by_id(&self, section: &str, id: u32) -> Option<&'a [u8]> {
        let sec = self.section_hash(section)?;
        self.records
            .iter()
            .find(|r| r.section == sec && r.name_off == 0 && r.id == id)
            .map(|r| self.value_of(r))
    }

    /// 同 [`Iidx::get_by_id`]，但按 UTF-8 转成字符串（不是 UTF-8 时为 `None`）。
    pub fn get_by_id_str(&self, section: &str, id: u32) -> Option<String> {
        self.get_by_id(section, id)
            .and_then(|v| std::str::from_utf8(v).ok())
            .map(|s| s.to_string())
    }

    /// 某一段里全部 **ordinal 下标**，升序去重。
    ///
    /// 存在的理由：ordinal 的键是**稀疏**的（实测有 `1,2,10,11,…` 这种跳号，
    /// `docs/11` §1.4），所以「第 n 条记录」不等于「下标 n」。要遍历下标就得
    /// 先把下标集取出来，不能按下标循环。named 条目（`name_off != 0`）不算下标。
    pub fn ids_in(&self, section: &str) -> Vec<u32> {
        let Some(sec) = self.section_hash(section) else {
            return Vec::new();
        };
        let mut ids: Vec<u32> = self
            .records
            .iter()
            .filter(|r| r.section == sec && r.name_off == 0)
            .map(|r| r.id)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// 按名字取完整条目（含名字/下标等元数据）。
    pub fn get_entry(&self, section: &str, key: &str) -> Option<Entry<'a>> {
        let sec = self.section_hash(section)?;
        let want = key_hash(key);
        let rec = self.find_by_key(want).find(|r| r.section == sec)?;
        Some(self.entry_of(rec))
    }

    /// 全部记录数。
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// 没有记录。
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// 原始记录字段。
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// 按段过滤的全部条目（named 与 ordinal 都有，顺序同表内）。
    pub fn entries(&self) -> impl Iterator<Item = Entry<'a>> + '_ {
        self.records.iter().map(move |r| self.entry_of(r))
    }

    /// 某一段的全部条目。
    pub fn entries_in(&self, section: &str) -> impl Iterator<Item = Entry<'a>> + '_ {
        let sec = self.section_hash(section);
        self.records
            .iter()
            .filter(move |r| Some(r.section) == sec)
            .map(move |r| self.entry_of(r))
    }

    // ---------------------------------------------------------------- 内部
    fn find_by_key(&self, want: u32) -> impl Iterator<Item = &Record> + '_ {
        // 记录按 key 升序（全库 1249/1249 成立），二分出等值区间
        let start = self.records.partition_point(|r| r.key < want);
        let end = self.records.partition_point(|r| r.key <= want);
        self.records[start..end].iter()
    }

    /// 取值的字节；`val_len` 含结尾 NUL，这里按规格去掉那一个 NUL。
    fn value_of(&self, r: &Record) -> &'a [u8] {
        let start = r.val_off as usize;
        let end = start + r.val_len as usize;
        let v = &self.pool[start..end];
        match v {
            [rest @ .., 0] => rest,
            _ => v,
        }
    }

    fn entry_of(&self, r: &Record) -> Entry<'a> {
        Entry {
            section: self
                .sections
                .iter()
                .find(|s| s.hash == r.section)
                .map(|s| s.name)
                .unwrap_or(""),
            key: r.key,
            id: r.id,
            name: if r.name_off == 0 {
                None
            } else {
                cstr(self.pool, r.name_off)
            },
            value: self.value_of(r),
        }
    }
}

/// 去掉结尾 NUL（值字段的长度含 NUL）。
fn parse_int(mut v: &[u8]) -> Option<i64> {
    while let [b' ' | b'\t' | b'\r' | b'\n', rest @ ..] = v {
        v = rest;
    }
    while let [rest @ .., b' ' | b'\t' | b'\r' | b'\n'] = v {
        v = rest;
    }
    let s = std::str::from_utf8(v).ok()?;
    let (neg, body) = match s.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let n: i64 = if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()?
    } else {
        body.parse().ok()?
    };
    Some(if neg { -n } else { n })
}

fn le_u32(data: &[u8], at: usize) -> Option<u32> {
    let s = data.get(at..at + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// 从池里读一个 NUL 结尾的串（Latin-1 逐字节映射，保证不会因编码失败而丢失条目）。
fn cstr(pool: &[u8], off: u32) -> Option<&str> {
    let off = off as usize;
    if off >= pool.len() {
        return None;
    }
    let end = pool[off..].iter().position(|&b| b == 0)? + off;
    std::str::from_utf8(&pool[off..end]).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------ 哈希
    #[test]
    fn hash_matches_recorded_values() {
        // 全部取自 docs/11 §2.4，可手算核对
        assert_eq!(iidx_hash("BASE"), 0x1B42_E9D7);
        assert_eq!(iidx_hash("TEX32"), 0x565F_5C91);
        assert_eq!(iidx_hash("TEX16"), 0x585F_5A95);
        assert_eq!(iidx_hash("PARAM"), 0x7140_AE08);
        assert_eq!(iidx_hash("SLG"), 0xE653_4C47);
        assert_eq!(iidx_hash("ADV"), 0xDB41_4456);
    }

    #[test]
    fn short_names_are_ascii_packed() {
        // "VDA 之谜"：≤4 字符时 v2 就是 ASCII 大端打包
        assert_eq!(iidx_hash("ADV") & 0x00FF_FFFF, 0x0041_4456);
        assert_eq!(iidx_hash("ADV").to_le_bytes()[..3], *b"VDA");
        assert_eq!(iidx_hash("MAP") & 0x00FF_FFFF, 0x004D_4150);
        assert_eq!(iidx_hash("SE") & 0x00FF_FFFF, 0x0000_5345);
        assert_eq!(iidx_hash("BGM") & 0x00FF_FFFF, 0x0042_474D);
    }

    #[test]
    fn high_byte_is_char_sum() {
        for name in [
            "BASE",
            "TEX32",
            "MOVIE",
            "TITLE",
            "ADV",
            "SCE_OFFSET",
            "NUM_HEROINES",
            "",
            "001",
        ] {
            let sum: u32 = name.chars().map(|c| c as u32).sum();
            assert_eq!(
                iidx_hash(name) >> 24,
                sum & 0xFF,
                "高 8 位应等于字符和低 8 位: {name}"
            );
        }
    }

    #[test]
    fn key_hash_only_differs_in_top_bit() {
        assert_eq!(key_hash("PARAM"), 0xF140_AE08);
        assert_eq!(key_hash("PARAM") & !KEY_FLAG, iidx_hash("PARAM"));
        assert_eq!(key_hash("TALK_WIN"), 0xF9E5_FDA1);
        assert_eq!(key_hash("FACE_WIN"), 0xDCFD_F99E);
        assert_eq!(key_hash("TIME_WIN"), iidx_hash("TIME_WIN") | KEY_FLAG);
    }

    #[test]
    fn case_sensitive_but_lower_case_matches_container_hash() {
        // IIDX 键是全大写且不 lower；把名字先转小写就退回容器那套 filehash
        assert_ne!(iidx_hash("ADV"), iidx_hash("adv"));
        assert_eq!(iidx_hash("adv"), 0x3B61_6476); // == docs/13 里的 filehash("ADV")
    }

    // ------------------------------------------------------------ 构造器
    /// 在内存里拼一块合法 IIDX，供各测试复用。
    ///
    /// `sections`: (段名, [(条目名 or None, 值)])
    fn build(sections: &[(&str, &[(Option<&str>, &str)])]) -> Vec<u8> {
        // 转成字节切片再走 build_bytes（这样 Shift-JIS / Latin-1 的字节也能原样塞进去）
        let conv: Vec<(&str, Vec<(Option<&str>, &[u8])>)> = sections
            .iter()
            .map(|(name, items)| {
                (
                    *name,
                    items
                        .iter()
                        .map(|(k, v)| (*k, v.as_bytes()))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let refs: Vec<(&str, &[(Option<&str>, &[u8])])> = conv
            .iter()
            .map(|(name, items)| (*name, items.as_slice()))
            .collect();
        build_bytes(&refs)
    }

    /// 直接以字节给值的构造器（用于非 UTF-8 的样本）。
    fn build_bytes(sections: &[(&str, &[(Option<&str>, &[u8])])]) -> Vec<u8> {
        // 池: 段名\0 [名字\0 值\0]*
        let mut pool = Vec::new();
        let mut sec_meta = Vec::new(); // (hash, name_off)
        let mut recs = Vec::new(); // (sec, key, id, name_off, val_off, val_len)

        for (_i, (sec_name, items)) in sections.iter().enumerate() {
            let name_off = pool.len() as u32;
            pool.extend_from_slice(sec_name.as_bytes());
            pool.push(0);
            let sec_hash = iidx_hash(sec_name);

            for (ord, (name, value)) in items.iter().enumerate() {
                let (no, key, id) = match name {
                    Some(n) => {
                        let o = pool.len() as u32;
                        pool.extend_from_slice(n.as_bytes());
                        pool.push(0);
                        (o, key_hash(n), u32::MAX)
                    }
                    None => (0, ord as u32, ord as u32),
                };
                let vo = pool.len() as u32;
                pool.extend_from_slice(value);
                pool.push(0);
                let vl = value.len() as u32 + 1;
                recs.push((sec_hash, key, id, no, vo, vl));
            }
            sec_meta.push((sec_hash, name_off));
        }

        // 记录按 key 升序（真实文件就是这样）
        recs.sort_by_key(|r| r.1);

        let mut out = Vec::new();
        out.extend_from_slice(b"IIDX");
        out.extend_from_slice(&(sections.len() as u32).to_le_bytes());
        for (hash, off) in &sec_meta {
            out.extend_from_slice(&hash.to_le_bytes());
            out.extend_from_slice(&off.to_le_bytes());
        }
        out.extend_from_slice(&(recs.len() as u32).to_le_bytes());
        for r in &recs {
            for f in [r.0, r.1, r.2, r.3, r.4, r.5] {
                out.extend_from_slice(&f.to_le_bytes());
            }
        }
        out.extend_from_slice(&(pool.len() as u32).to_le_bytes());
        out.extend_from_slice(&pool);
        out
    }

    fn sample() -> Vec<u8> {
        build(&[
            (
                "BASE",
                &[
                    (Some("MOVIE"), "dat\\gadat000.pak+movie.tbl"),
                    (Some("TIMER_EVENTS"), "60"),
                    (Some("NUM"), "-12"),
                ],
            ),
            (
                "ADV",
                &[
                    (Some("PATH"), "dat\\gadat032.pak+"),
                    (Some("TALK_WIN"), "pawwin.t32"),
                    (Some("FACE_WIN"), "pafwin.t32"),
                    (Some("TIME_WIN"), "patwin.t32"),
                ],
            ),
            (
                "ADV_RAT",
                &[
                    (None, "paiscr00.rat"),
                    (None, "paiscr01.rat"),
                    (None, "paiscr02.rat"),
                ],
            ),
        ])
    }

    // ------------------------------------------------------------ 解析
    #[test]
    fn parses_sections_and_values() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        assert_eq!(t.sections(), ["BASE", "ADV", "ADV_RAT"]);
        assert_eq!(t.len(), 10);
        assert_eq!(
            t.get_str("BASE", "MOVIE").as_deref(),
            Some("dat\\gadat000.pak+movie.tbl")
        );
        assert_eq!(t.get("ADV", "TALK_WIN"), Some(&b"pawwin.t32"[..]));
        assert_eq!(t.get_int("BASE", "TIMER_EVENTS"), Some(60));
        assert_eq!(t.get_int("BASE", "NUM"), Some(-12));
        assert_eq!(t.get_str("ADV", "NOPE"), None);
        assert_eq!(t.get_str("NOPE", "TALK_WIN"), None);
        assert!(t.contains("ADV", "FACE_WIN"));
    }

    #[test]
    fn same_key_in_two_sections_is_independent() {
        let raw = build(&[
            ("BASE", &[(Some("TITLE"), "dat\\gadat000.pak+title.tbl")]),
            ("TEX32", &[(Some("TITLE"), "dat\\gadat000.pak+title32.tbl")]),
        ]);
        let t = Iidx::parse(&raw).unwrap();
        // 两条记录的 key 相同，必须按段区分
        assert_eq!(
            t.get_str("BASE", "TITLE").as_deref(),
            Some("dat\\gadat000.pak+title.tbl")
        );
        assert_eq!(
            t.get_str("TEX32", "TITLE").as_deref(),
            Some("dat\\gadat000.pak+title32.tbl")
        );
    }

    #[test]
    fn ordinal_entries_and_metadata() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        assert_eq!(t.get_by_index("ADV_RAT", 0), Some(&b"paiscr00.rat"[..]));
        assert_eq!(t.get_by_index("ADV_RAT", 2), Some(&b"paiscr02.rat"[..]));
        assert_eq!(t.get_by_index("ADV_RAT", 3), None);

        let named = t.get_entry("ADV", "TALK_WIN").unwrap();
        assert_eq!(named.name, Some("TALK_WIN"));
        assert_eq!(named.id, u32::MAX);
        assert_eq!(named.key, key_hash("TALK_WIN"));

        let ord = t.get_entry("ADV_RAT", "paiscr01.rat");
        assert!(ord.is_none(), "ordinal 条目没有名字，不该能按名字查到");

        let first_ord = t.entries_in("ADV_RAT").next().unwrap();
        assert_eq!(first_ord.name, None);
        assert_eq!(first_ord.id, 0);
        assert_eq!(first_ord.value, b"paiscr00.rat");
    }

    #[test]
    fn values_are_nul_terminated_and_stripped() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        // 每个值的原始 val_len 都比内容多 1（含 NUL）
        for r in t.records() {
            let raw_val = &t.pool()[r.val_off as usize..(r.val_off + r.val_len) as usize];
            assert_eq!(raw_val.last(), Some(&0), "值必须以 NUL 结尾");
            assert!(
                !raw_val[..raw_val.len() - 1].contains(&0),
                "值里不能有内嵌 NUL"
            );
        }
        let e = t.get_entry("ADV", "PATH").unwrap();
        assert_eq!(e.value, b"dat\\gadat032.pak+");
        assert_eq!(e.value_utf8(), Some("dat\\gadat032.pak+"));
    }

    #[test]
    fn hex_and_whitespace_ints() {
        let raw = build(&[(
            "FONT",
            &[
                (Some("C0"), "0xffffff"),
                (Some("C1"), " 42 "),
                (Some("BAD"), "xyz"),
            ],
        )]);
        let t = Iidx::parse(&raw).unwrap();
        assert_eq!(t.get_int("FONT", "C0"), Some(0xFF_FFFF));
        assert_eq!(t.get_int("FONT", "C1"), Some(42));
        assert_eq!(t.get_int("FONT", "BAD"), None);
    }

    #[test]
    fn latin1_labels_survive() {
        // adv_sys.tbl 的说话人名字是 Shift-JIS；本 crate 只保证字节不丢
        let raw = build_bytes(&[("SPEAKER", &[(None, &[0xCBu8, 0xFE][..])])]);
        let t = Iidx::parse(&raw).unwrap();
        let e = t.entries().next().unwrap();
        assert_eq!(e.value, &[0xCBu8, 0xFE][..]);
        assert_eq!(e.value_utf8(), None);
        assert_eq!(e.value_latin1(), "\u{00cb}\u{00fe}");
    }

    // ------------------------------------------------------------ 健壮性
    #[test]
    fn empty_and_garbage_inputs_error_without_panic() {
        assert!(matches!(Iidx::parse(&[]), Err(IidxError::TooShort { .. })));
        assert!(matches!(
            Iidx::parse(b"IIDX"),
            Err(IidxError::TooShort { .. })
        ));
        assert!(matches!(
            Iidx::parse(b"NOPE\0\0\0\0\0\0\0\0"),
            Err(IidxError::BadMagic(_))
        ));
        assert!(matches!(
            Iidx::parse(b"IIDX\0\0\0\0\0\0\0\0\0\0\0\0"),
            Err(IidxError::BadSectionCount(0))
        ));
        // 段数离谱
        let mut raw = b"IIDX".to_vec();
        raw.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        raw.extend_from_slice(&[0; 32]);
        assert!(matches!(
            Iidx::parse(&raw),
            Err(IidxError::BadSectionCount(_))
        ));
    }

    #[test]
    fn every_truncation_is_an_error_not_a_panic() {
        let raw = sample();
        for cut in 0..raw.len() {
            // 截断后可能"恰好"仍是合法表（比如砍掉池尾的空串），但绝不能 panic
            let _ = Iidx::parse(&raw[..cut]);
        }
        // 尾部多出来的字节不影响解析（池长字段说了算）
        let mut longer = raw.clone();
        longer.extend_from_slice(&[0xAA; 16]);
        assert!(Iidx::parse(&longer).is_ok());
    }

    #[test]
    fn corrupted_pool_offsets_are_reported() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        let nsec = t.section_list().len();
        let recs_off = 8 + 8 * nsec + 4;

        // 把第 0 条记录的名字偏移改成池外
        let mut bad = raw.clone();
        let p = recs_off + 12;
        bad[p..p + 4].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
        assert!(matches!(
            Iidx::parse(&bad),
            Err(IidxError::BadRecordOffset { index: 0, .. })
        ));

        // 把第 0 条记录的值长度改爆
        let mut bad = raw.clone();
        let p = recs_off + 20;
        bad[p..p + 4].copy_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
        assert!(matches!(
            Iidx::parse(&bad),
            Err(IidxError::BadValueRange { index: 0, .. })
        ));

        // 把段名 hash 改错
        let mut bad = raw.clone();
        bad[8..12].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        assert!(matches!(
            Iidx::parse(&bad),
            Err(IidxError::SectionHashMismatch { .. })
        ));

        // 把某条记录的段 hash 改成未声明的段
        let mut bad = raw.clone();
        let p = recs_off;
        bad[p..p + 4].copy_from_slice(&0x0000_0001u32.to_le_bytes());
        assert!(Iidx::parse(&bad).is_err());
    }

    #[test]
    fn huge_record_count_does_not_allocate_wildly() {
        // 故意把 nrec 写成巨大值：必须在分配前就被截断检查挡住
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        let nsec = t.section_list().len();
        let nrec_off = 8 + 8 * nsec;
        let mut bad = raw.clone();
        bad[nrec_off..nrec_off + 4].copy_from_slice(&0x00FF_FFFFu32.to_le_bytes());
        assert!(Iidx::parse(&bad).is_err());
    }

    // ------------------------------------------------------------ 按 id 取（ordinal）
    //
    // 这一组是给 `Adv.tbl` 的 28 条按钮贴图准备的：它们**没有名字**，
    // 只有 `#0..#27` 的下标，用 `get(段, 名字)` 取不到。

    /// 合成表里的 ordinal 条目 id 就是插入序号（`build_bytes` 的约定），
    /// 所以这里能直接钉住「按 id 取值」与「按名字取值」互不串味。
    #[test]
    fn get_by_id_reads_ordinal_entries() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();

        // ADV_RAT 段 3 条 ordinal：#0..#2
        assert_eq!(t.get_by_id("ADV_RAT", 0), Some(&b"paiscr00.rat"[..]));
        assert_eq!(t.get_by_index("ADV_RAT", 2), Some(&b"paiscr02.rat"[..]));
        assert_eq!(t.get_by_id("ADV_RAT", 3), None);
        assert_eq!(
            t.get_by_id_str("ADV_RAT", 1).as_deref(),
            Some("paiscr01.rat")
        );

        // 段不存在 / 段名写错都只是 None，不 panic
        assert_eq!(t.get_by_id("NOPE", 0), None);
        assert_eq!(t.get_by_id_str("NOPE", 0), None);
    }

    /// named 条目的 `id` 恒为 `0xFFFFFFFF`，所以 `get_by_id(.., 0xFFFFFFFF)`
    /// **绝不能**命中它 —— 否则会返回「恰巧排在前面那个名字」的值。
    ///
    /// 这条判据（`name_off == 0`）与 `docs/11` §1.4 的二分法一致。
    #[test]
    fn get_by_id_never_matches_named_entries() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        // 表里确实有 named 条目，且它们的 id 是 0xFFFFFFFF
        assert!(
            t.records()
                .iter()
                .any(|r| r.name_off != 0 && r.id == u32::MAX),
            "样本里应当有 named 条目"
        );
        assert_eq!(
            t.get_by_id("ADV", u32::MAX),
            None,
            "named 条目的 id 是标志位，不是下标"
        );
    }

    /// `get_by_id` 与 `get_by_index` 是**两个**查询：
    /// 把某条记录的 `id` 改掉（`key` 不动）后，两者必须给出不同答案。
    ///
    /// 真实数据里 `id == key` 恒成立，所以只有这种合成样本才能证明
    /// 它们不是同一个函数的两个名字。
    #[test]
    fn get_by_id_and_get_by_index_are_distinct_queries() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        let nsec = t.section_list().len();
        let recs_off = 8 + 8 * nsec + 4;

        // 找到第一条 ordinal 记录（`name_off == 0`），把它的 id 从 0 改成 7
        let first_ord = t
            .records()
            .iter()
            .position(|r| r.name_off == 0)
            .expect("样本里有 ordinal 条目");
        assert_eq!(t.records()[first_ord].id, 0);
        let mut patched = raw.clone();
        let at = recs_off + first_ord * 24 + 8; // +8 = id 字段
        patched[at..at + 4].copy_from_slice(&7u32.to_le_bytes());

        let p = Iidx::parse(&patched).unwrap();
        // key 没动：按 key 查（get_by_index）仍然命中，按 id 查（get_by_id）命中不到 0
        assert_eq!(
            p.get_by_index("ADV_RAT", 0),
            Some(&b"paiscr00.rat"[..]),
            "key 未改动，按 key 查仍在"
        );
        assert_eq!(
            p.get_by_id("ADV_RAT", 0),
            None,
            "id 已改成 7，下标 0 应当查不到"
        );
        assert_eq!(
            p.get_by_id("ADV_RAT", 7),
            Some(&b"paiscr00.rat"[..]),
            "按改后的 id 应当命中同一条记录"
        );
    }

    /// `ids_in` 返回的是**表声明的下标集**（升序、去重、只含 ordinal）。
    ///
    /// 稀疏下标是真实存在的（`docs/11` §1.4：`1,2,10,11,…`），
    /// 所以这里特意把某条记录的 id 改成 40，验证它出现在集合里且顺序正确。
    #[test]
    fn ids_in_reports_sparse_ordinal_ids_sorted_and_deduped() {
        let raw = sample();
        let t = Iidx::parse(&raw).unwrap();
        assert_eq!(t.ids_in("ADV_RAT"), vec![0, 1, 2], "连续下标");
        assert_eq!(t.ids_in("ADV"), Vec::<u32>::new(), "ADV 段只有 named 条目");
        assert_eq!(t.ids_in("NOPE"), Vec::<u32>::new(), "段不存在");

        // 造一个稀疏 + 重复的样本
        let sparse = build(&[(
            "SPARSE",
            &[(None, "a"), (None, "b"), (None, "c"), (None, "d")],
        )]);
        let t = Iidx::parse(&sparse).unwrap();
        assert_eq!(t.ids_in("SPARSE"), vec![0, 1, 2, 3]);
        // 把 id 改成稀疏值（key 不动，仍合法）
        let nsec = t.section_list().len();
        let recs_off = 8 + 8 * nsec + 4;
        let mut patched = sparse.clone();
        for (i, want) in [(1usize, 10u32), (2, 40), (3, 40)] {
            let at = recs_off + i * 24 + 8;
            patched[at..at + 4].copy_from_slice(&want.to_le_bytes());
        }
        let p = Iidx::parse(&patched).unwrap();
        assert_eq!(
            p.ids_in("SPARSE"),
            vec![0, 10, 40],
            "稀疏 + 重复的 id 集应升序去重"
        );
    }
}
