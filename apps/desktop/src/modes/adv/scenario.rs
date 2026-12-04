//! 剧本表 `id.tbl`：**`IDSxxxx` → `.scn` 文件名** 的唯一来源。
//!
//! # 这是什么
//!
//! 原版 `ga_base.tbl` 的 `BASE:SCE_ID` 记着 `dat\gadat001.pak+id.tbl`
//! （实测：`ga_base.tbl` 的 62 条记录里 `SCE_ID key=C755057A`）。
//! 那张表有 **800 个段**，每段两个键：
//!
//! ```text
//! [ID_0001]  CODE = 'IDS0001'   FILENAME = '0000.scn'
//! [ID_0100]  CODE = 'IDS0100'   FILENAME = '0100.scn'
//! [ID_0002]  CODE = 'IDS0002'   FILENAME = 'a011.scn'   ← 不是所有都是纯数字
//! ```
//!
//! 段名是 `ID_%04d`（`0x4E2E24` 那个格式串），由**剧本号**格式化而来。
//!
//! # 为什么必须有这张表（不能从 `IDSxxxx` 字符串推文件名）
//!
//! 看起来 `IDS0100` → `0100.scn` 是显然的，实测 **800 条里有 40 条不成立**：
//!
//! ```text
//! IDS0002 → a011.scn     IDS1122 → 11A0.scn
//! IDS0108 → 01X0.scn     IDS1136 → 11C0.scn
//! IDS9100 → 91A0.scn     IDS1032 → 10A0.scn
//! ```
//!
//! 这些是「分支/结局」剧本，文件名带字母后缀。按字符串推会**整片取不到**，
//! 而且只在玩到那些分支时才暴露 —— 正是 `docs/59` A7 警告的「错只会在
//! 玩到后面才暴露」。
//!
//! **表里给什么用什么。**
//!
//! # 与原版的差异（用户授权「逻辑很糟糕可以不用」）
//!
//! 原版还有一张 `s_offset.tbl`（`BASE:SCE_OFFSET`），是「标签名 → 绝对字节偏移」。
//! 我们**不复刻**它：`.scn` 解析时本来就要建标签表，直接得到 `HashMap<名字, 位置>`
//! 语义等价，且不会因为文本改动而整体错位。
//!
//! 但 `id.tbl` **必须**读 —— 它是唯一能回答「这段剧情在哪个文件」的数据源。
//!
//! # 机器码依据
//!
//! | 行为 | 地址 |
//! |---|---|
//! | 读 `BASE:SCE_ID` 取到 `id.tbl` | `0x41C307`（`push 0x4E2E2C` = `"SCE_ID"`） |
//! | 剧本号 → 段名 `ID_%04d` | `0x41C35A`（`push 0x4E2E24` = `"ID_%04d"`） |
//! | 打开该段 | `0x41C36E`（`call impl_OpenSection`） |
//! | 段内取 `FILENAME` | `0x41C380`（`push 0x4E2E18` = `"FILENAME"`） |
//! | 段内取 `CODE` | `0x41C389`（`push 0x4E2E10` = `"CODE"`） |
//! | 段内取 `SCE_OFFSET` | `0x41C40D`（`push 0x4E2E04` = `"SCE_OFFSET"`） |
//!
//! 这四条 `push` 就是 [`Entry`] 三个字段加段名的全部来源。

use std::collections::HashMap;

use crate::assets_source::Assets;

/// `id.tbl` 的条目名（`Assets::read_path` 按名字哈希在所有容器里找）。
///
/// 为什么不先查 `ga_base.tbl:SCE_ID`：那条链最终只换来 `gadat001.pak+id.tbl`
/// 这一个字符串，而 [`Assets`] 本来就是按名字找容器条目。多一跳只多一个失败点。
/// 与 [`super::bg`] / [`super::face`] 读表的方式一致。
const ID_TABLE: &str = "id.tbl";

/// `id.tbl` 里每个段的键名（`0x4E2E18` / `0x4E2E10`）。
const KEY_FILENAME: &str = "FILENAME";
const KEY_CODE: &str = "CODE";

/// 一条剧本记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// 段名（`ID_0001`）—— 原版用 `"ID_%04d"` 由剧本号格式化出来的那个。
    pub section: String,
    /// 场景键（`IDS0001`）。脚本里 `>XXXX->IDS0001` 的 `->` 右边就是这个。
    pub code: String,
    /// 文件名（`0000.scn`）。**这是唯一权威来源**，不要从 `code` 推。
    pub filename: String,
}

/// 解析好的 `id.tbl`：`CODE → 文件名` 与 `段名 → Entry`。
#[derive(Debug, Clone, Default)]
pub struct ScenarioTable {
    /// `IDS0001` → Entry
    by_code: HashMap<String, Entry>,
    /// `ID_0001` → Entry（原版按剧本号查走这条路）
    by_section: HashMap<String, Entry>,
}

/// 读表失败的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableError {
    /// `Assets` 层面读不到（容器缺失 / 名字表不在）。
    Read(String),
    /// 读到字节了但不是合法 IIDX。
    Parse(String),
}

impl std::fmt::Display for TableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(m) => write!(f, "读不到 {ID_TABLE}：{m}"),
            Self::Parse(m) => write!(f, "{ID_TABLE} 解析失败：{m}"),
        }
    }
}

impl ScenarioTable {
    /// 从容器里读 `id.tbl` 并解析。
    pub fn load(assets: &Assets) -> Result<Self, TableError> {
        let bytes = assets.read_path(ID_TABLE).map_err(TableError::Read)?;
        Self::parse(&bytes)
    }

    /// 从原始字节解析。
    ///
    /// `fmt_tbl` 的 `MAX_SECTIONS` 是 **4096**，足够容纳这张 800 段的表
    /// （工具侧 `tools/iidx_dump.py` 的 `nsec <= 256` 上限是**那个工具的**限制，
    /// 不是格式限制 —— 用它 dump `id.tbl` 会静默跳过，别被误导）。
    ///
    /// # 为什么用 `entries_in` 而不是每段 `get_str` 两遍
    ///
    /// `get_str` 每调一次都要二分找段 + 二分找键；800 段 × 2 = 1600 次。
    /// `entries_in` 一次拿到该段全部条目，按名字挑出 `CODE` / `FILENAME`，
    /// 复杂度从 `O(段数 × 键数 × log)` 降到 `O(段数 × 段内键数)`。
    pub fn parse(bytes: &[u8]) -> Result<Self, TableError> {
        let table =
            fmt_tbl::Iidx::parse(bytes).map_err(|e| TableError::Parse(format!("{e}")))?;
        let mut by_code = HashMap::new();
        let mut by_section = HashMap::new();
        for section in table.sections() {
            let mut filename: Option<String> = None;
            let mut code: Option<String> = None;
            for e in table.entries_in(section) {
                // 值按 Latin-1 读（原版这几个字段全是 ASCII，与
                // `resource_index::ResourceIndex::parse` 同一套处理）。
                let Some(name) = e.name else { continue };
                let Some(v) = std::str::from_utf8(e.value).ok() else {
                    continue;
                };
                if name.eq_ignore_ascii_case(KEY_FILENAME) {
                    filename = Some(v.to_owned());
                } else if name.eq_ignore_ascii_case(KEY_CODE) {
                    code = Some(v.to_owned());
                }
            }
            // 每段必须有 CODE + FILENAME（`id.tbl` 实测 800 段**全部**都有，
            // 一个不缺）。缺任一个说明这张表不是 `id.tbl`，跳过而不是 panic。
            let (Some(filename), Some(code)) = (filename, code) else {
                continue;
            };
            let entry = Entry {
                section: section.to_owned(),
                code: code.clone(),
                filename,
            };
            by_code.insert(code, entry.clone());
            by_section.insert(section.to_owned(), entry);
        }
        Ok(Self {
            by_code,
            by_section,
        })
    }

    /// `IDS0001` → Entry。
    ///
    /// 这是跨文件跳转的唯一查询入口：`>XXXX->IDSyyyy` 的 `->` 右边就是 `code`。
    pub fn by_code(&self, code: &str) -> Option<&Entry> {
        self.by_code.get(code)
    }

    /// `ID_0001` → Entry（原版按剧本号查走这条路）。
    pub fn by_section(&self, section: &str) -> Option<&Entry> {
        self.by_section.get(section)
    }

    /// 剧本号 → Entry（原版 `0x41C35A` 的 `ID_%04d` 那一步）。
    ///
    /// 新游戏走的就是这条路：存档头里那个 `1` → `ID_0001` → `0000.scn`。
    pub fn by_number(&self, number: u32) -> Option<&Entry> {
        self.by_section(&format!("ID_{number:04}"))
    }

    /// 表里有多少条记录。
    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    /// 是否为空表（读到了但一条记录都没有 = 数据不对）。
    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }

    /// 把 `id.tbl` 里的 `FILENAME` 换成**容器里真实存在**的文件名。
    ///
    /// # 为什么需要这一步：`X` 是通配符
    ///
    /// `id.tbl` 有 5 条的 `FILENAME` 字面就带 `X`：
    ///
    /// ```text
    /// IDS0108 → 01X0.scn      IDS9113 → 91X0.scn
    /// IDS9311 → 93X0.scn      IDS9412 → 94X0.scn
    /// IDS9512 → 95X0.scn
    /// ```
    ///
    /// 而容器里**没有** `01X0.scn` 这个文件 —— 真实文件是 `0190.scn`。
    /// 跳这些剧本的语句是 `>0190->IDS0108`：左边那个 `0190` 才是磁盘上
    /// 真实存在的那一份。
    ///
    /// 所以 `X` 的语义是「匹配实际文件号的那一位」：
    /// `01X0` 的第 3 位取 `0190` 的第 3 位 = `9` → `0190.scn`。
    ///
    /// # 数据规模（实测）
    ///
    /// - 5 个带 `X` 的 `FILENAME`
    /// - 全库只有 2 条跳转落到它们身上（`>0190->IDS0108`、`>91X0->IDS9113`）
    ///
    /// 数量少但**不能跳过**：跳过去的那两条都是结局分支。
    ///
    /// # 参数
    ///
    /// `hint` 是跳转语句左边的 4 位前缀（没有时传空串）。
    /// 有 hint 就用 hint 的对应位替换 `X`；没有 hint 就返回 `None`，
    /// 由调用方决定降级 —— **不猜**。
    pub fn resolve_filename(&self, entry: &Entry, hint: &str) -> Option<String> {
        if !entry.filename.contains('X') && !entry.filename.contains('x') {
            return Some(entry.filename.clone());
        }
        // 只有形如 `NNXN.scn` 的才走替换；其它形态照原样返回，由容器查找决定成败
        let stem = entry.filename.rsplit_once('.').map(|(s, _)| s)?;
        let ext = entry.filename.rsplit_once('.').map(|(_, e)| e)?;
        if stem.chars().count() != hint.chars().count() || hint.is_empty() {
            return None;
        }
        let mut out = String::with_capacity(stem.len());
        for (a, b) in stem.chars().zip(hint.chars()) {
            if a == 'X' || a == 'x' {
                out.push(b);
            } else {
                out.push(a);
            }
        }
        Some(format!("{out}.{ext}"))
    }
}

// ======================================================================
// 新游戏的起点
// ======================================================================

/// **新游戏**第一个剧本的编号。
///
/// # 这个 `1` 是从哪里来的（不是猜的）
///
/// 三条机器码证据串成一条链，每一环都独立可验证：
///
/// **环 1 — 新游戏把「当前剧本号」写成 1**（`sub_41AD20` 的 case 1）：
///
/// ```asm
/// sub_406AA0(v25);                          ; v25 = {1, 1, 1, 0, 0, 0, 0}
/// qmemcpy(*(game+776) + 144, v25, 0x1C);    ; 776=0x308, 144=0x90
/// ```
///
/// `sub_406AA0`（`0x406AA0`，实测 28 字节）逐条是：
///
/// ```asm
/// mov dword[ecx],1 ; mov [ecx+4],1 ; mov [ecx+8],1
/// mov [ecx+0xC],0  ; mov [ecx+0x10],0 ; mov [ecx+0x14],0 ; mov [ecx+0x18],0
/// ```
///
/// 所以 `v25[2] = 1` 是**硬编码常量**，不存在运行时变量。
///
/// **环 2 — ADV 场景初始化从同一个 `+0x90` 读出它**（`sub_41C250`）：
///
/// ```asm
/// 0x41C2A8  mov esi, [esi+0x308]   ; esi = *(game+0x308)
/// 0x41C2AE  mov ecx, 7
/// 0x41C2B3  add esi, 0x90          ; ← 与环 1 的 qmemcpy 目标同一个偏移
/// 0x41C2BD  rep movsd              ; 拷 7 个 dword 到帧上
/// 0x41C2BF  mov ecx, [esp+0x44]    ; v25[2]
/// 0x41C2C8  mov [ebp+0x5d8], ecx   ; this->剧本号 = v25[2]
/// ```
///
/// **环 3 — 那个数被格式化成段名去查 `id.tbl`**：
///
/// ```asm
/// 0x41C301  push 0x105 / push buf / push 0x4E2E2C  ; "SCE_ID"   → 取表名
/// 0x41C35A  push 0x4E2E24                          ; "ID_%04d"  → 段名
/// 0x41C36E  call impl_OpenSection                  ; 打开 ID_0001
/// 0x41C380  push 0x4E2E18                          ; "FILENAME" → 取文件名
/// ```
///
/// ⇒ `1` → `ID_0001` → `id.tbl[ID_0001].FILENAME` = **`0000.scn`**。
///
/// # 为什么是常量而不是查 `ga_base.tbl`
///
/// `ga_base.tbl` 里没有任何「新游戏从哪开始」的键（62 条记录逐条看过：
/// 只有 `SCE_ID` / `SCE_OFFSET` / `SCENARIO` 这类「表在哪」的元数据）。
/// 起点由**存档头那个初值 1** 决定，所以这里如实写成常量，再由
/// [`ScenarioTable::by_number`] 去表里换文件名 —— 而不是把 `0000.scn`
/// 硬编码进来（那样 40 条带字母分支的剧本就永远对不上）。
pub const NEW_GAME_SCENARIO_NUMBER: u32 = 1;

/// 新游戏的第一个场景键（`IDS0001`）。
///
/// 与 [`NEW_GAME_SCENARIO_NUMBER`] 是同一件事的两种表示：
/// `id.tbl[ID_0001].CODE` 实测就是 `IDS0001`。留成常量是因为
/// [`rt_vm::Vm::start`] 要的是场景键而不是文件名。
pub const NEW_GAME_SCENE: &str = "IDS0001";

/// 新游戏应当装载的脚本文件名。
///
/// # 为什么不直接返回字面量
///
/// 走 [`ScenarioTable::by_number`] 才是原版的路径（环 3 的机器码）。
/// 表读不到时返回 `None` 由调用方如实报错 —— 「表缺失」和
/// 「这段剧情就在 `0100.scn`」是两件事，不该被一个兜底常量掩盖。
pub fn new_game_script(table: &ScenarioTable) -> Option<Entry> {
    table.by_number(NEW_GAME_SCENARIO_NUMBER).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 真数据里的第一条：`ID_0001 → IDS0001 → 0000.scn`。
    ///
    /// 这条是「新游戏从哪开始」的落点，值得单独钉住。
    #[test]
    fn real_table_new_game_entry() {
        let Ok(assets) = Assets::open_default() else {
            eprintln!("跳过：没有资源目录");
            return;
        };
        let Ok(table) = ScenarioTable::load(&assets) else {
            eprintln!("跳过：读不到 id.tbl");
            return;
        };
        assert_eq!(
            table.len(),
            800,
            "id.tbl 实测 800 条记录（800 段 × CODE+FILENAME），实际 {}",
            table.len()
        );
        let entry = new_game_script(&table).expect("ID_0001 必须存在");
        assert_eq!(entry.code, "IDS0001");
        assert_eq!(entry.filename, "0000.scn");
        assert_eq!(entry.section, "ID_0001");
    }

    /// **反例**：`IDS0100` 能推出 `0100.scn`，但 `IDS0002` **不能**推成 `0002.scn`。
    ///
    /// 这条钉住「必须查表、不能从字符串推」：
    /// 实测 800 条里有 40 条的 `FILENAME` 不是纯 4 位数字。
    ///
    /// # 🔴 2026-12 修正：连「看起来最像纯数字」的那几个都推不出来

    ///
    /// 本测试初版把 `IDS0100`/`IDS0101`/`IDS0102`/`IDS1100` 全列进「取数字拼
    /// `.scn` 就能得到」的组。**跑起来连红两次**，抓出两个反例：
    ///
    /// ```text
    /// 第一次：IDS0101 → 真实 "0110.scn"，断言写的是 "0101.scn"
    /// 第二次：IDS0102 → 真实 "0120.scn"，断言写的是 "0102.scn"
    /// ```
    ///
    /// # 规律（实测值，不是推断）

    ///
    /// | CODE | FILENAME |
    /// |---|---|
    /// | `IDS0100` | `0100.scn` |
    /// | `IDS0101` | **`0110.scn`** |
    /// | `IDS0102` | **`0120.scn`** |
    ///
    /// `IDS` 后面的 4 位看起来是「章号 + 小节号」，但文件名是
    /// **章号 + 小节号 × 10**（`0101` → `0110`，`0102` → `0120`）。
    /// 也就是说两者的编号体系**不是同一个**，中间隔着一次换算。
    ///
    /// ⇒ **绝对不能从 CODE 推 FILENAME。必须查 `id.tbl`。**
    ///
    /// 这个测试现在的形状就是最直接的证明：能推的只剩 2 个（`IDS0100`/`IDS1100`，
    /// 都是 `x0` 结尾），其余全部落在「推不了」那一组。
    #[test]
    fn real_table_filename_cannot_be_derived_from_code() {
        let Ok(assets) = Assets::open_default() else {
            eprintln!("跳过：没有资源目录");
            return;
        };
        let Ok(table) = ScenarioTable::load(&assets) else {
            eprintln!("跳过：读不到 id.tbl");
            return;
        };
        // 能推的那些。**这个列表必须逐条用真实表验证过** ——
        // 一旦有人凭直觉往里加，测试马上会红（已经发生过两次）。
        for code in ["IDS0100", "IDS1100"] {
            let e = table.by_code(code).expect("这些键必须存在");
            let digits: String = code.chars().filter(char::is_ascii_digit).collect();
            assert_eq!(
                e.filename,
                format!("{digits}.scn"),
                "{code} 的 FILENAME 与「取数字拼 .scn」一致"
            );
        }
        // 推不了的那些（真数据）
        let cases = [
            // 实测：IDS0101 → 0110.scn、IDS0102 → 0120.scn
            // 这两个是本测试第一版写错、连续两次断言失败抓出来的。
            ("IDS0101", "0110.scn"),
            ("IDS0102", "0120.scn"),
            ("IDS0002", "a011.scn"),
            ("IDS0108", "01X0.scn"),
            ("IDS1122", "11A0.scn"),
            ("IDS1136", "11C0.scn"),
        ];
        for (code, want) in cases {
            let e = table.by_code(code).unwrap_or_else(|| panic!("{code} 必须存在"));
            assert_eq!(
                e.filename, want,
                "{code} 的文件名是 {want}，不是「取数字拼 .scn」"
            );
        }
    }

    /// 读不到资源时不 panic、返回 `Err`。
    #[test]
    fn missing_assets_is_err_not_panic() {
        let assets = Assets::open_dir(std::path::Path::new(r"Z:\definitely\not\here"));
        match assets {
            Err(_) => {}
            Ok(a) => {
                let r = ScenarioTable::load(&a);
                assert!(r.is_err(), "空目录里不该读得到 id.tbl");
            }
        }
    }

    /// 解析坏数据返回 `Err` 而不是 panic。
    #[test]
    fn garbage_bytes_err_not_panic() {
        let r = ScenarioTable::parse(b"not an iidx at all");
        assert!(r.is_err());
    }
}
