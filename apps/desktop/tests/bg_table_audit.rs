//! `Bg.tbl` 全表审计：**三段 434 条记录，一条都不许「没被提到」**。
//!
//! # 这个文件为什么存在
//!
//! 用户给出的判断标准：
//!
//! > 真正的风险**不是**硬编码文件名（那容易发现），而是**写死的清单**：
//! > `WINDOW_KEYS` 这种只有 10 项的常量，变种多一项，代码永远看不见。
//!
//! `Adv.tbl`（40 条）与 `Face.tbl`（591 条）已按这个思路审计过，分别在
//! `adv_table_audit.rs` / `face_table_audit.rs`。本文件做 `Bg.tbl`。
//!
//! `Bg.tbl` 的特殊之处**不在规模**，而在于它是全工程唯一一张
//! **两个段指向两个不同容器**的表。围绕这一点出过真实事故：
//! 整表只取一个 `PATH` 前缀 ⇒ 218 张背景全部指向 `gadat032`（场景名条的包）
//! ⇒ 画面全黑。见 `bg.rs` 模块文档。
//!
//! 所以本审计除了「逐条登记」这个基本功，还有一条**专门针对前缀**的守卫：
//! 前缀一旦互换，[`prefixes_are_per_section_and_mutually_exclusive`] 与
//! [`a_swapped_prefix_table_is_rejected_by_the_audit_itself`] 同时变红。
//!
//! # 覆盖方式：逐条登记（不分组、不抽样）
//!
//! 用户对审计的唯一要求是：
//!
//! > **审计的价值在于「让遗漏变成测试红」。如果做出来只是把已知的重复一遍，等于没做。**
//!
//! 所以这里选择了**最贵但唯一可信**的做法：把 434 条记录**一条一条**写进
//! [`COVERAGE`]（生成脚本一次性产出，不留在仓库里），然后在运行期拿它去和
//! **真实解析出来的 `Bg.tbl`** 逐条比对。
//!
//! 为什么不分组（例如「218 个 BG 键，编号 0..706 稀疏」）：分组断言只能证明
//! 「我抽查的那几条对」，证明不了「没有一条被漏掉」。而漏掉的那条恰恰就是
//! 变种里多出来的那条 —— 也就是用户真正担心的东西。
//!
//! 正确性**不依赖生成脚本可重复**：登记表是写死的字面量，
//! [`every_record_in_the_real_table_is_registered`] 每次运行都重新解析真实
//! `Bg.tbl` 来核对，所以表一变，测试立刻红。
//!
//! # 实测事实（下表全部由本文件的测试在**运行期**复核，不是抄文档）
//!
//! | 段 | 记录数 | 数字键 | 键跨度 | 空洞 | 可达 | 悬空 | 段前缀 |
//! |---|---:|---:|---|---:|---:|---:|---|
//! | `BG` | 219 | 218 | 0..706 | 489 | 204 | 14 | `dat\gadat030.pak+` |
//! | `PLACE` | 213 | 212 | 0..699 | 488 | 208 | 4 | `dat\gadat032.pak+` |
//! | `PLACE_NO_CHANGE` | 2 | 2 | 300..301 | 0 | — | — | **无 `PATH`** |
//! | **合计** | **434** | **432** | | | **412** | **18** | |
//!
//! 「可达」= 值按 `nametable::filehash`（**大小写不敏感**）算出 hash 后，
//! 在**全部 42 个在场容器**里至少命中一次。「悬空」= 表里有、哪儿都没有。
//!
//! # 本审计与 `docs/33` 的关系
//!
//! `docs/33-背景与立绘.md` §1 记的是 `BG` 段 **219**、`PLACE` 段 **213**。
//! 任务书写的是「219/213」。**本文件不引用这两个数字，自己量一遍**：
//! 结论一致（219/213 是**记录数**，含各自那一条 `PATH`；数字键是 218/212）。
//! 差别在于口径 —— 把 `PATH` 算进「记录数」才是对的，因为 `PATH` 也是一条
//! 要被人管的记录，而它恰好是整张表最危险的那一条。
//!
//! # 已知限制
//!
//! [`Evidence`] 是**间接证据**（段名/接口名出现在消费者源码里），不是运行期
//! 绘图实测。它能防「完全没人管」，防不了「接了线但画错了」。真正的验收
//! 仍然是跑起来看画面 —— `bg.rs` / `place.rs` 自己的测试负责那一层。

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// 登记表
// ---------------------------------------------------------------------------

/// `Bg.tbl` 的三个段。
///
/// 用枚举而不是裸字符串：写错段名编译期就红，不必等运行期比对。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Bg,
    Place,
    PlaceNoChange,
}

impl Section {
    /// 表里的段名。
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bg => "BG",
            Self::Place => "PLACE",
            Self::PlaceNoChange => "PLACE_NO_CHANGE",
        }
    }

    /// 段前缀（`PATH` 值）。`PLACE_NO_CHANGE` 没有 `PATH`，返回 `None`。
    ///
    /// **这是段级的**：不能整表取一个。整表取会拿到 `PLACE` 的
    /// `dat\gadat032.pak+`，218 张背景一张都取不到（见模块文档）。
    pub const fn path(self) -> Option<&'static str> {
        match self {
            Self::Bg => Some("dat\\gadat030.pak+"),
            Self::Place => Some("dat\\gadat032.pak+"),
            Self::PlaceNoChange => None,
        }
    }

    /// 记录总数（含 `PATH` 那一条）。
    pub const fn record_count(self) -> usize {
        match self {
            Self::Bg => 219,
            Self::Place => 213,
            Self::PlaceNoChange => 2,
        }
    }

    /// 数字键数（不含 `PATH`）。
    pub const fn numeric_key_count(self) -> usize {
        match self {
            Self::Bg => 218,
            Self::Place => 212,
            Self::PlaceNoChange => 2,
        }
    }

    /// 值在容器里找得到的记录数。`PLACE_NO_CHANGE` 的值是空串，无从谈起。
    pub const fn reachable(self) -> usize {
        match self {
            Self::Bg => 204,
            Self::Place => 208,
            Self::PlaceNoChange => 0,
        }
    }

    /// 值在全部容器里都找不到的记录数（原版数据删减的残留）。
    pub const fn absent(self) -> usize {
        match self {
            Self::Bg => 14,
            Self::Place => 4,
            Self::PlaceNoChange => 0,
        }
    }
}

/// 一条记录「有代码管它」的**证据类型**。
///
/// 三态不够用了：`Bg.tbl` 有三条 `PATH` 之外的记录既不是「按值读图」，
/// 也不是「数据缺失」，所以要能区分具体的消费方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    /// 段前缀被解析（`BgTable::parse` / `PlaceTable::parse` 的 `PATH` 分支）。
    PathReader,
    /// `BG` 段的值经 `BgTable::lookup` → `load_bg` 读成背景。
    BgReader,
    /// `PLACE` 段的值经 `PlaceTable::lookup` → `load_place` 读成场景名条。
    PlaceReader,
    /// `PLACE_NO_CHANGE` 的键被收进「保持不换」集合（`PlaceLookup::Keep`）。
    KeepFlag,
}

/// 一条 `Bg.tbl` 记录在代码里的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// 有代码从表里读它。括号里是**证据类型**。
    Implemented(Evidence),
    /// 表里**有值**，但被另一段抢先命中，运行期这条路永远走不到。
    ///
    /// 目前只有 `PLACE` 段的 `300` / `301`：它们有值（都指向 `pap004i.t32`），
    /// 但 `PlaceTable::lookup` 先查 `PLACE_NO_CHANGE`，命中就返回 `Keep`，
    /// **根本不会去看 `PLACE` 段**。这不是 bug —— 原版也是这个顺序 ——
    /// 而是一个**必须被记录**的事实：改顺序就会把「不换名条」变成「换成 Pap004i」。
    Shadowed(&'static str),
    /// 表里有这个键、值也是形态合法的文件名，但**任何容器里都没有它**。
    /// **必须写清为什么**（`&'static str` 就是那段说明）。
    DataAbsent(&'static str),
}

/// 一条记录的登记项。
#[derive(Debug, Clone, Copy)]
pub struct Record {
    pub section: Section,
    /// 表里的键。数字键是 3 位十进制串；`PATH` 条目就填 `"PATH"`。
    pub key: &'static str,
    /// 表里的**值**，小写形态。
    ///
    /// 登记值而不只登记键：变种把「键对、值改了」也是真实风险 ——
    /// 代码会安静地去读另一张图。`nametable::filehash` 大小写不敏感，
    /// 所以这里统一小写，比对时同样小写化。
    pub value: &'static str,
    pub status: Status,
}

/// `BG` 段的悬空说明。
const BG_DANGLING: &str = "\
表里有这个键、值也是形态合法的 `.tbm` 文件名，但该 hash 在**全部 42 个在场容器**\
（22930 个唯一 hash）里都不存在。这是原版制作期**删减掉的残留键**，不是本实现漏做：\
`bg.rs` 报 `BgMissing::NoAsset`，`is_expected_absence()` 为真 ⇒ 调用方安静少画一张背景。\
同一个 `filehash` 算法能找到另外 204 个键，所以不是哈希算法问题。\
要让它显示只能换数据源（补回被删的贴图），改代码没有任何作用。";

/// `PLACE` 段的悬空说明。
const PLACE_DANGLING: &str = "\
表里有这个键、值是形态合法的 `.t32`，但该 hash 在全部 42 个在场容器里都不存在。\
与 `BG` 段那 14 条是同一类「制作期删减残留」：`place.rs` 报 `PlaceMissing::NoAsset`、\
`is_expected_absence()` 为真 ⇒ 安静不画这条场景名条。`pap004i.t32`（被引用 142 次）\
在容器里是有的，说明不是整族缺失，而是这几个号单独被删。";

/// `PLACE` 段 `300`/`301` 被 `PLACE_NO_CHANGE` 遮蔽的说明。
const SHADOWED_BY_NO_CHANGE: &str = "\
`PLACE` 段的 `300`/`301` **有值**（都指向 `pap004i.t32`），但 `PlaceTable::lookup` \
**先**查 `PLACE_NO_CHANGE`，而 `300`/`301` 正好在那个段里 ⇒ 直接返回 `PlaceLookup::Keep`，\
永远走不到 `PLACE` 段的这两个值。这不是缺陷，是原版顺序（先 `OpenSection(\
`PLACE_NO_CHANGE`)` 再 `GetStrFromKey`，命中就 `CopyGObj` 沿用旧图）。\
登记它的意义：**顺序反了**就会把「不换名条」变成「换成 Pap004i」。\
`pap004i.t32` 在本段另有 141 次引用，所以遮蔽不会让这张图失去可达性。";

/// **`Bg.tbl` 全部 434 条记录，逐条登记。**
///
/// 数值来自 `tools/iidx_dump.py` 对真实表的一次性生成；正确性由
/// [`every_record_in_the_real_table_is_registered`] 在运行期对真实表核对。
pub const COVERAGE: &[Record] = &[
    // ============ BG 段：219 条（含 PATH） ============
    Record { section: Section::Bg,            key: "PATH", value: "dat\\gadat030.pak+",  status: Status::Implemented(Evidence::PathReader) },
    Record { section: Section::Bg,            key: "000",  value: "pjbk001i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "001",  value: "pjbk001i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "002",  value: "pjbk002i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "003",  value: "pjbk001i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "004",  value: "pjbk004i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "005",  value: "pjbk005i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "006",  value: "pjbk006i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "007",  value: "pjbk007i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "008",  value: "pjbk008i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "009",  value: "pjbk009i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "010",  value: "pjbk010i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "011",  value: "pjbk011i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "012",  value: "pjbk012i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "013",  value: "pjbk013i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "014",  value: "pjbk014i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "015",  value: "pjbk015i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "016",  value: "pjbk016i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "017",  value: "pjbk017i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "018",  value: "pjbk018i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "019",  value: "pjbk019i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "020",  value: "pjbk020i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "021",  value: "pjbk021i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "022",  value: "pjbk022i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "023",  value: "pjbk023i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "024",  value: "pjbk024i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "025",  value: "pjbk025i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "026",  value: "pjbk026i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "027",  value: "pjbk027i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "028",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "029",  value: "pjbk029i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "030",  value: "pjbk030i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "031",  value: "pjbk031i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "051",  value: "pjbk051i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "052",  value: "pjbk052i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "053",  value: "pjbk053i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "054",  value: "pjbk054i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "055",  value: "pjbk055i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "056",  value: "pjbk056i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "057",  value: "pjbk057i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "058",  value: "pjbk058i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "059",  value: "pjbk059i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "060",  value: "pjbk060i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "061",  value: "pjbk061i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "062",  value: "pjbk062i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "063",  value: "pjbk063i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "064",  value: "pjbk064i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "065",  value: "pjbk065i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "066",  value: "pjbk066i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "067",  value: "pjbk067i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "068",  value: "pjbk068i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "069",  value: "pjbk069i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "070",  value: "pjbk066i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "105",  value: "pjbk105i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "106",  value: "pjbk106i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "107",  value: "pjbk107i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "108",  value: "pjbk108i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "111",  value: "pjbk111i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "112",  value: "pjbk112i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "123",  value: "pjbk123i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "125",  value: "pjbk125i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "126",  value: "pjbk126i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "127",  value: "pjbk127i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "128",  value: "pjbk128i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "200",  value: "pjbk200i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "201",  value: "pjbk201i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "202",  value: "pjbk202i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "203",  value: "pjbk203i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "300",  value: "pjbk998i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "301",  value: "pjbk999i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "400",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "401",  value: "pjbk998i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "402",  value: "pjbk998i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "403",  value: "pjbk999i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "404",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "405",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "406",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "407",  value: "pjbk028i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "410",  value: "pjbk500i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "411",  value: "pjbk501i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "412",  value: "pjbk502i.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "499",  value: "pjbk300i.tbm",        status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "500",  value: "pjc2_01a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "501",  value: "pjc2_01b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "502",  value: "pjc2_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "503",  value: "pjc2_03a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "504",  value: "pjc2_03b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "505",  value: "pjc2_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "506",  value: "pjc2_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "507",  value: "pjc2_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "508",  value: "pjc2_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "509",  value: "pjc2_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "510",  value: "pjc2_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "511",  value: "pjc2_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "512",  value: "pjc2_11.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "513",  value: "pjc2_12a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "514",  value: "pjc2_12b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "515",  value: "pjc2_13a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "516",  value: "pjc2_13b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "517",  value: "pjc2_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "518",  value: "pjc2_15a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "519",  value: "pjc2_15b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "520",  value: "pjc2_16.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "530",  value: "pjc3_01a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "531",  value: "pjc3_01b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "532",  value: "pjc3_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "533",  value: "pjc3_03.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "534",  value: "pjc3_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "535",  value: "pjc3_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "536",  value: "pjc3_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "537",  value: "pjc3_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "538",  value: "pjc3_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "539",  value: "pjc3_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "540",  value: "pjc3_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "541",  value: "pjc3_11a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "542",  value: "pjc3_11b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "543",  value: "pjc3_12.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "544",  value: "pjc3_13a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "545",  value: "pjc3_13b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "546",  value: "pjc3_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "547",  value: "pjc3_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "560",  value: "pjc4_01a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "561",  value: "pjc4_01b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "562",  value: "pjc4_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "563",  value: "pjc4_03.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "564",  value: "pjc4_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "565",  value: "pjc4_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "566",  value: "pjc4_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "567",  value: "pjc4_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "568",  value: "pjc4_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "569",  value: "pjc4_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "570",  value: "pjc4_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "571",  value: "pjc4_16.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "572",  value: "pjc4_11.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "573",  value: "pjc4_12.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "574",  value: "pjc4_13a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "575",  value: "pjc4_13b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "576",  value: "pjc4_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "577",  value: "pjc4_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "590",  value: "pjc5_01a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "591",  value: "pjc5_01b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "592",  value: "pjc5_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "593",  value: "pjc5_03.tbm",         status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "594",  value: "pjc5_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "595",  value: "pjc5_16.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "596",  value: "pjc5_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "597",  value: "pjc5_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "598",  value: "pjc5_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "599",  value: "pjc5_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "600",  value: "pjc5_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "601",  value: "pjc5_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "602",  value: "pjc5_11.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "603",  value: "pjc5_12.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "604",  value: "pjc5_13.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "605",  value: "pjc5_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "606",  value: "pjc5_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "620",  value: "pjc6_01a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "621",  value: "pjc6_01b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "622",  value: "pjc6_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "623",  value: "pjc6_03.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "624",  value: "pjc6_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "625",  value: "pjc6_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "626",  value: "pjc6_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "627",  value: "pjc6_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "628",  value: "pjc6_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "629",  value: "pjc6_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "630",  value: "pjc6_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "631",  value: "pjc6_11.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "632",  value: "pjc6_12a.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "633",  value: "pjc6_12b.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "634",  value: "pjc6_12c.tbm",        status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "635",  value: "pjc6_13.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "636",  value: "pjc6_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "637",  value: "pjc6_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "650",  value: "pjc1_01.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "651",  value: "pjc1_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "652",  value: "pjc1_03.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "653",  value: "pjc1_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "654",  value: "pjc1_19.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "655",  value: "pjc1_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "656",  value: "pjc1_06.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "657",  value: "pjc1_07.tbm",         status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "658",  value: "pjc1_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "659",  value: "pjc1_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "660",  value: "pjc1_12.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "661",  value: "pjc1_13.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "662",  value: "pjc1_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "663",  value: "pjc1_16.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "664",  value: "pjc1_18.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "665",  value: "pjc1_20.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "666",  value: "pjc1_21.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "667",  value: "pjc1_22.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "680",  value: "pjc7_01.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "681",  value: "pjc7_02.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "682",  value: "pjc7_03.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "683",  value: "pjc7_04.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "684",  value: "pjc7_05.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "685",  value: "pjc7_06.tbm",         status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "686",  value: "pjc7_07.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "687",  value: "pjc7_08.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "688",  value: "pjc7_09.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "689",  value: "pjc7_10.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "690",  value: "pjc7_11.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "691",  value: "pjc7_12.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "692",  value: "pjc7_13.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "693",  value: "pjc7_14.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "694",  value: "pjc7_15.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "695",  value: "pjc7_16.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "696",  value: "pjc7_19.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "697",  value: "pjc7_17.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "698",  value: "pjc7_18.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "699",  value: "pjc7_20.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "700",  value: "pjc7_99.tbm",         status: Status::DataAbsent(BG_DANGLING) },
    Record { section: Section::Bg,            key: "701",  value: "pjc7_21.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "702",  value: "pjc7_22.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "703",  value: "pjc7_23.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "704",  value: "pjc7_24.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "705",  value: "pjc7_25.tbm",         status: Status::Implemented(Evidence::BgReader) },
    Record { section: Section::Bg,            key: "706",  value: "pjc7_26.tbm",         status: Status::Implemented(Evidence::BgReader) },

    // ============ PLACE 段：213 条（含 PATH） ============
    Record { section: Section::Place,         key: "PATH", value: "dat\\gadat032.pak+",  status: Status::Implemented(Evidence::PathReader) },
    Record { section: Section::Place,         key: "000",  value: "pap000i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "001",  value: "pap001i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "002",  value: "pap002i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "003",  value: "pap003i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "004",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "005",  value: "pap005i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "006",  value: "pap006i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "007",  value: "pap007i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "008",  value: "pap008i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "009",  value: "pap009i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "010",  value: "pap010i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "011",  value: "pap011i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "012",  value: "pap012i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "013",  value: "pap013i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "014",  value: "pap014i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "015",  value: "pap015i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "016",  value: "pap016i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "017",  value: "pap017i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "018",  value: "pap018i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "019",  value: "pap019i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "020",  value: "pap020i.t32",         status: Status::DataAbsent(PLACE_DANGLING) },
    Record { section: Section::Place,         key: "021",  value: "pap021i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "022",  value: "pap022i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "023",  value: "pap023i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "024",  value: "pap024i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "025",  value: "pap025i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "026",  value: "pap026i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "027",  value: "pap027i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "028",  value: "pap028i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "029",  value: "pap029i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "030",  value: "pap030i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "031",  value: "pap031i.t32",         status: Status::DataAbsent(PLACE_DANGLING) },
    Record { section: Section::Place,         key: "051",  value: "pap051i.t32",         status: Status::DataAbsent(PLACE_DANGLING) },
    Record { section: Section::Place,         key: "052",  value: "pap052i.t32",         status: Status::DataAbsent(PLACE_DANGLING) },
    Record { section: Section::Place,         key: "053",  value: "pap053i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "054",  value: "pap054i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "055",  value: "pap055i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "056",  value: "pap056i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "057",  value: "pap057i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "058",  value: "pap058i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "059",  value: "pap059i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "060",  value: "pap060i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "061",  value: "pap061i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "062",  value: "pap062i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "063",  value: "pap063i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "064",  value: "pap064i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "065",  value: "pap065i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "066",  value: "pap066i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "067",  value: "pap067i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "068",  value: "pap068i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "069",  value: "pap069i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "070",  value: "pap057i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "105",  value: "pap005i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "106",  value: "pap006i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "107",  value: "pap007i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "108",  value: "pap008i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "111",  value: "pap011i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "112",  value: "pap012i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "123",  value: "pap023i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "125",  value: "pap025i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "126",  value: "pap006i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "127",  value: "pap007i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "128",  value: "pap007i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "200",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "201",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "202",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "203",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "300",  value: "pap004i.t32",         status: Status::Shadowed(SHADOWED_BY_NO_CHANGE) },
    Record { section: Section::Place,         key: "301",  value: "pap004i.t32",         status: Status::Shadowed(SHADOWED_BY_NO_CHANGE) },
    Record { section: Section::Place,         key: "400",  value: "pap016i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "401",  value: "pap013i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "402",  value: "pap006i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "403",  value: "pap006i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "404",  value: "pap015i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "405",  value: "pap017i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "406",  value: "pap018i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "407",  value: "pap019i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "499",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "500",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "501",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "502",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "503",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "504",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "505",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "506",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "507",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "508",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "509",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "510",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "511",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "512",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "513",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "514",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "515",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "516",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "517",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "518",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "519",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "530",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "531",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "532",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "533",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "534",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "535",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "536",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "537",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "538",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "539",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "540",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "541",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "542",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "543",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "544",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "545",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "546",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "547",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "560",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "561",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "562",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "563",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "564",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "565",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "566",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "567",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "568",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "569",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "570",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "571",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "572",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "573",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "574",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "575",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "576",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "577",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "590",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "591",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "592",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "593",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "594",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "595",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "596",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "597",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "598",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "599",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "600",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "601",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "602",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "603",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "604",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "605",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "606",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "620",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "621",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "622",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "623",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "624",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "625",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "626",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "627",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "628",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "629",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "630",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "631",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "632",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "633",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "634",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "635",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "636",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "637",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "650",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "651",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "652",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "653",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "654",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "655",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "656",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "657",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "658",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "659",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "660",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "661",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "662",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "663",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "664",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "665",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "666",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "667",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "668",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "669",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "670",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "671",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "672",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "680",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "681",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "682",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "683",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "684",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "685",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "686",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "687",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "688",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "689",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "690",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "691",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "692",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "693",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "694",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "695",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "696",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "697",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "698",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },
    Record { section: Section::Place,         key: "699",  value: "pap004i.t32",         status: Status::Implemented(Evidence::PlaceReader) },

    // ============ PLACE_NO_CHANGE 段：2 条（无 PATH） ============
    Record { section: Section::PlaceNoChange, key: "300",  value: "",                    status: Status::Implemented(Evidence::KeepFlag) },
    Record { section: Section::PlaceNoChange, key: "301",  value: "",                    status: Status::Implemented(Evidence::KeepFlag) },
];

// ---------------------------------------------------------------------------
// 实测常量
// ---------------------------------------------------------------------------

/// 全表记录数（实测 434 = 219 + 213 + 2）。
pub const TOTAL_RECORDS: usize = 434;

/// 全表数字键数（实测 432 = 218 + 212 + 2）。
pub const TOTAL_NUMERIC_KEYS: usize = 432;

/// `BG` 段悬空键（表里有、全部容器里都没有）。
///
/// 实测 14 条。生成时逐一在 **42 个在场容器 / 22930 个唯一 hash** 里查过。
pub const BG_DANGLING_KEYS: [&str; 14] = [
    "000", "001", "002", "003", "020", "031", "051", "052", "112", "499", "593", "657", "685",
    "700",
];

/// `PLACE` 段悬空键（实测 4 条）。
pub const PLACE_DANGLING_KEYS: [&str; 4] = ["020", "031", "051", "052"];

/// `PLACE_NO_CHANGE` 的键（实测 2 条，值是空串）。
pub const NO_CHANGE_KEYS: [&str; 2] = ["300", "301"];

/// 只出现在 `BG` 段的键（实测 11 条）。脚本 `\SceneChg` 会请求它们，
/// 但它们**没有**场景名条。
pub const BG_ONLY_KEYS: [&str; 11] = [
    "410", "411", "412", "520", "700", "701", "702", "703", "704", "705", "706",
];

/// 只出现在 `PLACE` 段的键（实测 5 条）。有场景名条、**没有**背景。
pub const PLACE_ONLY_KEYS: [&str; 5] = ["668", "669", "670", "671", "672"];

/// 两段都有的键数（实测 207）。
pub const KEYS_IN_BOTH_SECTIONS: usize = 207;

// ---------------------------------------------------------------------------
// 源码文本（审计用）
// ---------------------------------------------------------------------------

const BG_RS: &str = include_str!("../src/modes/adv/bg.rs");
const PLACE_RS: &str = include_str!("../src/modes/adv/place.rs");
const ADV_MOD_RS: &str = include_str!("../src/modes/adv/mod.rs");

// ---------------------------------------------------------------------------
// 真实数据访问
// ---------------------------------------------------------------------------

/// 真实 `Bg.tbl` 的原始字节。
///
/// 复刻 `Assets::open_default` 的做法：容器 `0..=200` 依次打开、按 hash 找。
/// **不写死「在 gadat000 里」** —— 那是安装布局，不是表格式。
fn real_table_bytes() -> Option<Vec<u8>> {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return None;
    }
    let hash = nametable::filehash("Bg.tbl");
    for id in 0..=200u32 {
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, id) else {
            continue;
        };
        let Some(entry) = arch.find_by_hash(hash) else {
            continue;
        };
        return arch.read_all(entry).ok();
    }
    None
}

/// 真实表某一段的 `(键, 值)` 列表（值已小写化）。
///
/// 返回 `None` 表示资源目录不可用或解析失败 —— 调用方一律 `else { return }`。
fn real_section(bytes: &[u8], section: &str) -> Option<Vec<(String, String)>> {
    let tbl = fmt_tbl::Iidx::parse(bytes).ok()?;
    let mut out = Vec::new();
    for e in tbl.entries_in(section) {
        let Some(name) = e.name else { continue };
        out.push((name.to_string(), e.value_latin1().to_ascii_lowercase()));
    }
    Some(out)
}

/// 在场容器的 `(容器号 → hash 集合)`。
///
/// **不限定 gadat030/032**：悬空判定必须问「全库有没有」，
/// 只看一个包会把「其实在别的包里」误判成悬空。
fn present_containers() -> BTreeMap<u32, BTreeSet<u32>> {
    let dir = fmt_hub::data_dir();
    let mut out = BTreeMap::new();
    if !dir.is_dir() {
        return out;
    }
    for id in 0..=200u32 {
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, id) else {
            continue;
        };
        out.insert(id, arch.entries().iter().map(|e| e.hash).collect());
    }
    out
}

/// 从 `PATH` 值里取出容器号（`dat\gadat030.pak+` → `30`）。
///
/// **从表里读**，不是硬编码 30/32：变种换了容器号，这里跟着变。
fn pak_id_from_path(path: &str) -> Option<u32> {
    let name = path.rsplit(['\\', '/']).next()?;
    let stem = name.strip_suffix("pak+")?;
    let digits: String = stem
        .trim_end_matches('.')
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

/// 登记表按 `(段, 键)` 索引。
///
/// **建索引这一步本身就是一次检查**：`BTreeMap` 的 `collect` 遇到重复键会
/// 静默覆盖，所以调用方必须先用 [`registered_map_is_duplicate_free`] 确认
/// 没有覆盖发生，然后再信这个 map。见
/// [`every_record_in_the_real_table_is_registered`] 里的用法。
fn registered_map() -> BTreeMap<(Section, &'static str), &'static Record> {
    COVERAGE.iter().map(|r| ((r.section, r.key), r)).collect()
}

/// 建索引时不能有键被覆盖 —— 有重复说明登记表写重了。
fn registered_map_is_duplicate_free() -> bool {
    registered_map().len() == COVERAGE.len()
}

/// 一段的「真实表 vs 登记表」差异。
///
/// 把比对抽成纯函数，是为了能**用一个造出来的坏输入证明它抓得住**
/// （见 [`the_diff_catches_a_variant_with_one_extra_record`]）。
/// 只在真实数据上跑一遍，只能证明「现在是对的」，证不了「错了会被发现」。
#[derive(Debug, Default)]
struct SectionDiff {
    /// 真实表有、登记表没有 —— **变种多出来的那一条会落在这里**。
    unregistered: Vec<String>,
    /// 登记表有、真实表没有 —— 登记过期。
    stale: Vec<String>,
    /// 键对、值不同 —— `(键, 登记值, 真实值)`。
    changed: Vec<(String, String, String)>,
}

impl SectionDiff {
    fn is_empty(&self) -> bool {
        self.unregistered.is_empty() && self.stale.is_empty() && self.changed.is_empty()
    }
}

/// 比对一个段：真实表给 `(键, 值)`，登记表给该段的记录。
fn diff_section(real: &[(String, String)], registered: &[&Record]) -> SectionDiff {
    let mut diff = SectionDiff::default();

    let reg: BTreeMap<&str, &str> = registered
        .iter()
        .map(|r| (r.key, r.value))
        .collect();
    let real_map: BTreeMap<&str, &str> = real
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();

    for (key, value) in &real_map {
        match reg.get(key) {
            None => diff.unregistered.push(key.to_string()),
            Some(want) if want != value => {
                diff.changed
                    .push((key.to_string(), want.to_string(), value.to_string()));
            }
            Some(_) => {}
        }
    }
    for key in reg.keys() {
        if !real_map.contains_key(key) {
            diff.stale.push(key.to_string());
        }
    }
    diff
}

// ---------------------------------------------------------------------------
// 测试：登记表 vs 真实表
// ---------------------------------------------------------------------------

/// ★ **核心测试**：真实 `Bg.tbl` 的**每一条**记录都登记过，登记表也没有多余条目。
///
/// 这是「全表审计」的立足点。变种多一条 / 少一条 / 改了值，这里先红，
/// 而且报错直接给出差集 —— 不是「某个抽样断言碰巧挂了」。
#[test]
fn every_record_in_the_real_table_is_registered() {
    let Some(bytes) = real_table_bytes() else {
        return; // 没有资源目录：别的测试仍会验证登记表的内部一致性
    };

    for section in [Section::Bg, Section::Place, Section::PlaceNoChange] {
        let real = real_section(&bytes, section.name())
            .unwrap_or_else(|| panic!("真实表里没有 {} 段", section.name()));

        assert_eq!(
            real.len(),
            section.record_count(),
            "{} 段真实有 {} 条记录，实测常量记的是 {}",
            section.name(),
            real.len(),
            section.record_count()
        );

        // 登记表按 `(段, 键)` 建索引后查这一段的条目。
        // 用共享的 `registered_map()`（而不是就地过滤 `COVERAGE`）是为了让
        // 「建索引时有没有键被静默覆盖」这件事只有**一处**答案 ——
        // 有重复键时 map 会比 `COVERAGE` 短，那条由
        // `coverage_table_is_internally_consistent` 负责报红。
        let index = registered_map();
        let reg: Vec<&Record> = index
            .iter()
            .filter(|((s, _), _)| *s == section)
            .map(|(_, r)| *r)
            .collect();

        let diff = diff_section(&real, &reg);

        // ① 真实表里有、登记表里没有 —— **这正是本审计唯一要防的事**
        assert!(
            diff.unregistered.is_empty(),
            "{} 段有 {} 条记录**没被登记**（全表审计要防的就是这个）：{:?}\n\
             变种里多出来的记录会落进这个缺口，代码永远看不见它。",
            section.name(),
            diff.unregistered.len(),
            diff.unregistered
        );

        // ② 登记表里有、真实表里没有 —— 登记过期或段归属错了
        assert!(
            diff.stale.is_empty(),
            "{} 段登记了 {} 条真实表里没有的键：{:?}\n\
             登记表过期了，或者这些键其实属于别的段。",
            section.name(),
            diff.stale.len(),
            diff.stale
        );

        // ③ 键对、值被改了 —— 代码会安静地去读另一张图
        assert!(
            diff.changed.is_empty(),
            "{} 段有 {} 条记录的值与真实表不符（键, 登记, 真实）：{:?}",
            section.name(),
            diff.changed.len(),
            diff.changed
        );

        assert!(diff.is_empty(), "{} 段仍有未发现的差异", section.name());
    }
}

/// ★ **证明审计抓得住遗漏**：造几个坏输入，判据必须当场报错。
///
/// # 这条测试在防什么
///
/// 上面的测试跑的都是**真实数据**。真实数据现在是这个样子，所以它们通过 ——
/// 但这只证明「今天是对的」，**证不了「明天错了会被发现」**。
///
/// 用户对审计的要求是：
///
/// > **审计的价值在于「让遗漏变成测试红」。如果做出来只是把已知的重复一遍，等于没做。**
///
/// 所以这里**故意造四种坏输入**，逐一确认 [`diff_section`] 抓得住：
///
/// 1. 真实表多一条（变种新增记录）→ 必须报 `unregistered`
/// 2. 登记表多一条（登记过期）    → 必须报 `stale`
/// 3. 某个值被改（换了一份不认识的表）→ 必须报 `changed`
/// 4. 整段被换掉                  → 两个方向都要报
///
/// 这四种覆盖了「键集」与「值」两个维度的全部偏差方向。
/// 没有这条，整个审计只是把已知数据抄了一遍。
#[test]
fn the_diff_catches_a_variant_with_one_extra_record() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let real = real_section(&bytes, "BG").expect("段应存在");
    let index = registered_map();
    let reg: Vec<&Record> = index
        .iter()
        .filter(|((s, _), _)| *s == Section::Bg)
        .map(|(_, r)| *r)
        .collect();

    // 基线：真实的「真实表 + 登记表」必须无差异，否则下面四条证明无效
    let base = diff_section(&real, &reg);
    assert!(
        base.is_empty(),
        "基线就有差异，那下面的反例证明不可信：{base:?}"
    );

    // ── 坏输入 1：变种里多了一条记录 ──────────────────────────────
    let mut extra = real.clone();
    extra.push(("707".to_string(), "pjc9_99z.tbm".to_string()));
    let d = diff_section(&extra, &reg);
    assert_eq!(
        d.unregistered,
        vec!["707".to_string()],
        "★ 变种多了一条记录，判据必须报「没被登记」。\
         报不出来就说明这份审计只能重复已知，防不住用户真正担心的那件事。\
         实际：{d:?}"
    );
    assert!(d.stale.is_empty() && d.changed.is_empty(), "只该报漏登记");

    // ── 坏输入 2：登记表里多了一条（登记过期）────────────────────
    let mut real_minus = real.clone();
    real_minus.retain(|(k, _)| k != "004");
    let d = diff_section(&real_minus, &reg);
    assert_eq!(
        d.stale,
        vec!["004".to_string()],
        "★ 真实表没有、登记表有，判据必须报「登记过期」。实际：{d:?}"
    );
    assert!(d.unregistered.is_empty() && d.changed.is_empty());

    // ── 坏输入 3：键对、值被改（换了一份不认识的表）──────────────
    let mut tampered = real.clone();
    for (k, v) in tampered.iter_mut() {
        if k == "005" {
            *v = "pjc0_00z.tbm".to_string();
        }
    }
    let d = diff_section(&tampered, &reg);
    assert_eq!(
        d.changed,
        vec![(
            "005".to_string(),
            "pjbk005i.tbm".to_string(),
            "pjc0_00z.tbm".to_string()
        )],
        "★ 值被改，判据必须报「登记值与真实值不一致」—— \
         值变了意味着代码会安静地去读另一张图。实际：{d:?}"
    );
    assert!(d.unregistered.is_empty() && d.stale.is_empty());

    // ── 坏输入 4：整段被换掉（换了一份完全不认识的表）────────────
    let wiped = vec![("999".to_string(), "zzz.tbm".to_string())];
    let d = diff_section(&wiped, &reg);
    assert_eq!(
        d.unregistered.len(),
        1,
        "整段被换掉时，新表里的键要报漏登记。实际：{d:?}"
    );
    assert_eq!(
        d.stale.len(),
        reg.len(),
        "整段被换掉时，原登记表的每一条都要报过期。实际：{}",
        d.stale.len()
    );
    assert!(!d.is_empty(), "整段被换掉却判成无差异 —— 判据失效了");
}

/// 段集变了（变种新增/删除整段）必须能被发现。
///
/// 前缀是**段级**的，所以「多一个段」不只是多几条记录 ——
/// 它可能带来**第三个前缀**，而 `bg.rs` / `place.rs` 都只认自己那一个。
#[test]
fn a_third_section_would_change_the_section_set() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let tbl = fmt_tbl::Iidx::parse(&bytes).expect("真实表应能解析");

    let real_sections: BTreeSet<&str> = tbl.sections().into_iter().collect();
    let registered: BTreeSet<&str> = [Section::Bg, Section::Place, Section::PlaceNoChange]
        .into_iter()
        .map(|s| s.name())
        .collect();

    assert_eq!(
        real_sections, registered,
        "真实表的段集与登记不符。多出来的段可能带来**第三个前缀**，\
         而两个消费者各自只认自己那一个 —— 需要先想清楚谁来读它。\n\
         多出来的：{:?}\n登记里缺的：{:?}",
        real_sections.difference(&registered).collect::<Vec<_>>(),
        registered.difference(&real_sections).collect::<Vec<_>>()
    );

    assert_eq!(
        real_sections.len(),
        3,
        "实测恰 3 个段，实际 {}",
        real_sections.len()
    );

    // 每个段都必须有数字键（空段说明解析或数据有问题）
    for name in &real_sections {
        let n = tbl
            .entries_in(name)
            .filter(|e| e.name.is_some_and(|n| n != "PATH"))
            .count();
        assert!(n > 0, "段 `{name}` 一条数字键都没有");
    }
}

/// 登记表内部一致：键不重、段总数对得上、数字键都是 3 位十进制。
#[test]
fn coverage_table_is_internally_consistent() {
    assert_eq!(
        COVERAGE.len(),
        TOTAL_RECORDS,
        "登记表应有 {TOTAL_RECORDS} 条，实际 {}",
        COVERAGE.len()
    );

    // 键不重复（同一段内）—— 同时验证建索引时没有被静默覆盖
    let mut seen = BTreeSet::new();
    for r in COVERAGE {
        assert!(
            seen.insert((r.section, r.key)),
            "{} 段的 `{}` 被重复登记了",
            r.section.name(),
            r.key
        );
    }
    assert!(
        registered_map_is_duplicate_free(),
        "登记表有重复的 (段, 键)，`registered_map()` 建索引时会被静默覆盖 —— \
         那样后面拿它做的比对就漏了一条"
    );

    // 每段条数
    for section in [Section::Bg, Section::Place, Section::PlaceNoChange] {
        let n = COVERAGE.iter().filter(|r| r.section == section).count();
        assert_eq!(
            n,
            section.record_count(),
            "{} 段登记了 {n} 条，实测是 {}",
            section.name(),
            section.record_count()
        );
    }

    // 数字键形态：3 位 ASCII 十进制；`PATH` 例外
    let mut numeric = 0usize;
    for r in COVERAGE {
        if r.key == "PATH" {
            continue;
        }
        numeric += 1;
        assert_eq!(r.key.len(), 3, "`{}` 不是 3 位键", r.key);
        assert!(
            r.key.chars().all(|c| c.is_ascii_digit()),
            "`{}` 不是纯数字键",
            r.key
        );
        // 值：小写（`filehash` 大小写不敏感，统一小写便于比对）
        assert_eq!(
            r.value,
            r.value.to_ascii_lowercase(),
            "{} 段 `{}` 的值没有小写化：{:?}",
            r.section.name(),
            r.key,
            r.value
        );
    }
    assert_eq!(numeric, TOTAL_NUMERIC_KEYS, "数字键总数");
}

/// 段前缀的实测值 + **两段前缀必须互不相同且各自唯一**。
///
/// 这是本表最危险的一条：整表取一个前缀 ⇒ 218 张背景全指向 `gadat032` ⇒ 全黑。
#[test]
fn prefixes_are_per_section_and_mutually_exclusive() {
    assert_eq!(Section::Bg.path(), Some("dat\\gadat030.pak+"));
    assert_eq!(Section::Place.path(), Some("dat\\gadat032.pak+"));
    assert_eq!(
        Section::PlaceNoChange.path(),
        None,
        "PLACE_NO_CHANGE 实测**没有** PATH —— 它只存键、值全是空串"
    );

    // 两段的容器号必须不同
    let bg_pak = pak_id_from_path(Section::Bg.path().unwrap()).expect("BG 前缀应能拆出容器号");
    let place_pak =
        pak_id_from_path(Section::Place.path().unwrap()).expect("PLACE 前缀应能拆出容器号");
    assert_ne!(
        bg_pak, place_pak,
        "两段的容器号相同（都是 {bg_pak}）—— \
         如果这是真的，本表就不需要区段前缀了，审计的前提要重写"
    );
    assert_eq!(bg_pak, 30, "BG 段实测在 gadat030");
    assert_eq!(place_pak, 32, "PLACE 段实测在 gadat032");

    // 真实表里也必须是这个形态（防止常量与真实表脱钩）
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    for section in [Section::Bg, Section::Place] {
        let vals: Vec<String> = real_section(&bytes, section.name())
            .expect("段应存在")
            .into_iter()
            .filter(|(k, _)| k == "PATH")
            .map(|(_, v)| v)
            .collect();
        assert_eq!(vals.len(), 1, "{} 段应恰有 1 条 PATH", section.name());
        assert_eq!(
            vals[0],
            section.path().unwrap(),
            "{} 段的真实 PATH 与登记不符",
            section.name()
        );
    }

    // PLACE_NO_CHANGE 段在真实表里**不能**有 PATH
    let nc_paths = real_section(&bytes, "PLACE_NO_CHANGE")
        .expect("段应存在")
        .into_iter()
        .filter(|(k, _)| k == "PATH")
        .count();
    assert_eq!(nc_paths, 0, "PLACE_NO_CHANGE 段不该有 PATH");
}

/// **前缀互换 ⇒ 全部失效**。这是「前缀按段取」这条设计真的在起作用的证据。
///
/// 如果哪天有人把 `BG` 的前缀改成 `gadat032`（或反之），会立刻撞上这条：
/// 两段的载荷在错误容器里**一个都找不到**，不是「找到一部分」。
///
/// 实测：`BG` 的 218 个值在 `gadat032` 里命中 **0** 个；
/// `PLACE` 的 212 个值在 `gadat030` 里命中 **0** 个。
/// 所以这条断言的判别力是 100% —— 互换没有任何一条能侥幸通过。
#[test]
fn a_swapped_prefix_finds_nothing_in_either_direction() {
    let containers = present_containers();
    if containers.is_empty() {
        return;
    }
    let Some(bytes) = real_table_bytes() else {
        return;
    };

    for (section, wrong_section) in [
        (Section::Bg, Section::Place),
        (Section::Place, Section::Bg),
    ] {
        let wrong_pak = pak_id_from_path(wrong_section.path().unwrap()).expect("应能拆容器号");
        let Some(wrong_hashes) = containers.get(&wrong_pak) else {
            continue; // 这个容器不在场，跳过
        };

        let real = real_section(&bytes, section.name()).expect("段应存在");
        let numeric: Vec<&(String, String)> = real.iter().filter(|(k, _)| k != "PATH").collect();
        assert!(
            !numeric.is_empty(),
            "{} 段应有数字键",
            section.name()
        );

        let hits = numeric
            .iter()
            .filter(|(_, v)| {
                !v.is_empty() && wrong_hashes.contains(&nametable::filehash(v))
            })
            .count();

        assert_eq!(
            hits,
            0,
            "{} 段的 {} 个值里，有 {hits} 个跑到了 {} 段的容器 gadat{wrong_pak:03} 里。\n\
             这条测试的前提是「两段的载荷绝不交叉」—— 它一旦不成立，\
             「前缀必须按段取」就不再是从数据里推出来的结论，\
             而是碰巧。请先查清是数据变了还是登记错了。",
            section.name(),
            numeric.len(),
            wrong_section.name()
        );
    }
}

/// 每个可达键都真的能在**自己段**的容器里取到载荷，且载荷头形态正确。
///
/// - `BG` 段的 204 条：`TBM `，640×480，6 个分块；
/// - `PLACE` 段的 206 条（去掉被遮蔽的 300/301）：`T32 `，1 个分块。
///
/// 这里不比对具体文件名（那会变成硬编码清单），只比**结构**：
/// 表里给什么，代码就去取什么，取到的东西形态对不对。
#[test]
fn every_reachable_key_resolves_to_a_well_formed_payload() {
    let containers = present_containers();
    if containers.is_empty() {
        return;
    }
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let dir = fmt_hub::data_dir();

    for section in [Section::Bg, Section::Place] {
        let pak = pak_id_from_path(section.path().unwrap()).expect("应能拆容器号");
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, pak) else {
            continue;
        };

        let real = real_section(&bytes, section.name()).expect("段应存在");
        let mut checked = 0usize;
        for (key, value) in real.iter().filter(|(k, _)| k != "PATH") {
            if value.is_empty() {
                continue;
            }
            let hash = nametable::filehash(value);
            let Some(entry) = arch.find_by_hash(hash) else {
                continue; // 悬空条目由下一条测试负责
            };
            let data = arch
                .read_all(entry)
                .unwrap_or_else(|e| panic!("{} 段的 `{key}`（{value}）读不出：{e}", section.name()));

            let (want_magic, want_parts) = match section {
                Section::Bg => (*b"TBM ", 6u32),
                Section::Place => (*b"T32 ", 1u32),
                Section::PlaceNoChange => unreachable!(),
            };
            assert!(
                data.len() > 0x24,
                "{} 段的 `{key}`（{value}）载荷只有 {} 字节，不够一个头",
                section.name(),
                data.len()
            );
            assert_eq!(
                &data[..4],
                &want_magic,
                "{} 段的 `{key}`（{value}）magic 不是 {:?}",
                section.name(),
                String::from_utf8_lossy(&want_magic)
            );
            let w = u32::from_le_bytes([data[0x14], data[0x15], data[0x16], data[0x17]]);
            let h = u32::from_le_bytes([data[0x18], data[0x19], data[0x1A], data[0x1B]]);
            let parts = u32::from_le_bytes([data[0x1C], data[0x1D], data[0x1E], data[0x1F]]);
            assert_eq!(
                parts,
                want_parts,
                "{} 段的 `{key}`（{value}）分块数 {parts}，实测全是 {want_parts}",
                section.name()
            );
            if section == Section::Bg {
                assert_eq!(
                    (w, h),
                    (640, 480),
                    "{} 段的 `{key}`（{value}）尺寸 {w}×{h}，实测全是 640×480",
                    section.name()
                );
            }
            checked += 1;
        }

        assert_eq!(
            checked,
            section.reachable(),
            "{} 段实测 {checked} 条可达，登记常量记的是 {}",
            section.name(),
            section.reachable()
        );
    }
}

/// 悬空键必须**恰好**是登记的那几条，且真的在**所有**容器里都找不到。
///
/// 这条比「能不能加载」更严：它要求「悬空」这个词是**证据充分**的 ——
/// 不是只在 `gadat030` 里没找到就说它悬空。
#[test]
fn dangling_keys_are_exactly_the_registered_ones() {
    let containers = present_containers();
    if containers.is_empty() {
        return;
    }
    let all_hashes: BTreeSet<u32> = containers.values().flatten().copied().collect();
    let Some(bytes) = real_table_bytes() else {
        return;
    };

    for (section, expected) in [
        (Section::Bg, &BG_DANGLING_KEYS[..]),
        (Section::Place, &PLACE_DANGLING_KEYS[..]),
    ] {
        let real = real_section(&bytes, section.name()).expect("段应存在");
        let mut absent: Vec<String> = Vec::new();
        for (key, value) in real.iter().filter(|(k, _)| k != "PATH") {
            if value.is_empty() || !all_hashes.contains(&nametable::filehash(value)) {
                absent.push(key.clone());
            }
        }
        absent.sort();

        let mut want: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(
            absent, want,
            "{} 段的悬空键与登记不符。\n实际悬空：{absent:?}\n登记为：{want:?}\n\
             全库 {} 个容器、{} 个唯一 hash 都查过了",
            section.name(),
            containers.len(),
            all_hashes.len()
        );
    }
}

/// 被登记成 `DataAbsent` 的记录，必须**真的**取不到；
/// 登记成 `Implemented` 的，必须**真的**取得到。
///
/// 「状态诚实」的总闸：登记表说了什么，数据就得是什么。
#[test]
fn statuses_match_the_container_reality() {
    let containers = present_containers();
    if containers.is_empty() {
        return;
    }
    let all_hashes: BTreeSet<u32> = containers.values().flatten().copied().collect();

    for r in COVERAGE {
        match r.status {
            Status::DataAbsent(reason) => {
                assert!(
                    !all_hashes.contains(&nametable::filehash(r.value)),
                    "{} 段的 `{}`（{}）标成 DataAbsent，但容器里**有**它 —— \
                     可达的条目必须真去读，不能拿「数据缺失」盖住",
                    r.section.name(),
                    r.key,
                    r.value
                );
                assert!(
                    reason.len() >= 30,
                    "{} 段的 `{}` 标成 DataAbsent，但原因只有 {} 个字。\
                     写清「为什么没有 + 调用方怎么降级 + 改代码有没有用」",
                    r.section.name(),
                    r.key,
                    reason.len()
                );
                assert!(
                    r.value.ends_with(".tbm") || r.value.ends_with(".t32"),
                    "{} 段的 `{}` 值 {:?} 形态就不像资源名 —— \
                     那说明它不是「数据缺失」而是「表数据坏了」，两回事",
                    r.section.name(),
                    r.key,
                    r.value
                );
            }
            Status::Implemented(_) => {
                if r.key == "PATH" {
                    assert!(
                        pak_id_from_path(r.value).is_some(),
                        "{} 段的 PATH 值 {:?} 拆不出容器号",
                        r.section.name(),
                        r.value
                    );
                    continue;
                }
                if r.section == Section::PlaceNoChange {
                    assert!(
                        r.value.is_empty(),
                        "PLACE_NO_CHANGE 的 `{}` 值应为空串，实际 {:?}",
                        r.key,
                        r.value
                    );
                    continue;
                }
                assert!(
                    all_hashes.contains(&nametable::filehash(r.value)),
                    "{} 段的 `{}`（{}）标成 Implemented，但全库容器里都没有它 —— \
                     要么它其实缺失（改成 DataAbsent），要么容器不全",
                    r.section.name(),
                    r.key,
                    r.value
                );
            }
            Status::Shadowed(reason) => {
                // 被遮蔽的前提：**键在 PLACE_NO_CHANGE 里**，且**值本身是可达的**
                assert!(
                    NO_CHANGE_KEYS.contains(&r.key),
                    "`{}` 标成 Shadowed，但它不在 PLACE_NO_CHANGE 的键集里 —— \
                     遮蔽的前提不成立",
                    r.key
                );
                assert!(
                    !r.value.is_empty() && all_hashes.contains(&nametable::filehash(r.value)),
                    "PLACE 段的 `{}` 标成 Shadowed，但它的值 {:?} 本身取不到。\
                     遮蔽的前提是「值其实有，只是走不到」",
                    r.key,
                    r.value
                );
                assert!(
                    reason.len() >= 30,
                    "`{}` 的遮蔽说明太短（{} 字）",
                    r.key,
                    reason.len()
                );
            }
        }
    }
}

/// 被遮蔽的 300/301 必须**恰好**两条，且它们在 `PLACE` 段的值确实存在。
///
/// 这条单独拎出来，是因为 `Shadowed` 是本审计唯一的「有值但走不到」状态：
/// 它是**顺序敏感**的证明 —— `PlaceTable::lookup` 先查 `PLACE_NO_CHANGE`，
/// 顺序反了就会把「不换名条」变成「换成 Pap004i」。
#[test]
fn no_change_shadows_exactly_two_place_keys() {
    let shadowed: Vec<&Record> = COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Shadowed(_)))
        .collect();
    assert_eq!(
        shadowed.len(),
        NO_CHANGE_KEYS.len(),
        "被遮蔽的应恰好是 PLACE_NO_CHANGE 那 {} 条，实际 {} 条",
        NO_CHANGE_KEYS.len(),
        shadowed.len()
    );

    for r in &shadowed {
        assert_eq!(r.section, Section::Place, "遮蔽只可能发生在 PLACE 段");
        assert!(
            NO_CHANGE_KEYS.contains(&r.key),
            "被遮蔽的键 `{}` 不在 PLACE_NO_CHANGE 里",
            r.key
        );
    }

    // 遮蔽不丢载荷：这两条指向的文件在本段别处还被大量引用
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let real = real_section(&bytes, "PLACE").expect("段应存在");
    for r in &shadowed {
        let same_value = real
            .iter()
            .filter(|(k, v)| k != "PATH" && *v == r.value)
            .count();
        assert!(
            same_value > 2,
            "PLACE 段的 `{}` 指向 {}，但同一个值在本段只有 {same_value} 处引用。\
             如果遮蔽的是唯一引用的文件，遮蔽就变成真丢失了",
            r.key,
            r.value
        );
    }
}

/// `PLACE_NO_CHANGE` 的两条：值是空串，且在 `PLACE` 段里**也有同名键**。
///
/// 「同名键同时存在于两段」正是遮蔽成立的结构前提。
#[test]
fn no_change_keys_have_empty_values_and_shadow_real_place_entries() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let nc = real_section(&bytes, "PLACE_NO_CHANGE").expect("段应存在");
    let place = real_section(&bytes, "PLACE").expect("段应存在");

    assert_eq!(nc.len(), NO_CHANGE_KEYS.len(), "PLACE_NO_CHANGE 条数");
    for (key, value) in &nc {
        assert!(
            value.is_empty(),
            "PLACE_NO_CHANGE 的 `{key}` 值应为空串（实测 val_len=1，只有 NUL），实际 {value:?}"
        );
        assert!(
            NO_CHANGE_KEYS.contains(&key.as_str()),
            "`{key}` 不在登记的 NO_CHANGE_KEYS 里"
        );
        let in_place = place.iter().find(|(k, _)| k == key);
        assert!(
            in_place.is_some(),
            "`{key}` 只在 PLACE_NO_CHANGE 里、PLACE 段没有 —— \
             那样就不存在遮蔽关系，Shadowed 状态要改"
        );
        assert!(
            !in_place.unwrap().1.is_empty(),
            "`{key}` 在 PLACE 段的值是空的 —— 那遮蔽就没有意义（本来也取不到）"
        );
    }
}

/// 键的稀疏性：**不能用「从 0 递增到查不到为止」遍历**。
///
/// 两段的键都有大量空洞（`BG` 489 个、`PLACE` 488 个）。
/// 按递增遍历会在第一个空洞就停 —— 只测了十几条却绿着。
/// 这条把空洞数钉住，谁改成递增遍历就会看到这个数字对不上。
#[test]
fn numeric_keys_are_sparse_not_contiguous() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };

    // (段, 最小键, 最大键, 空洞数, 连续区间数)
    let expected: [(Section, u32, u32, usize, usize); 2] =
        [(Section::Bg, 0, 706, 489, 17), (Section::Place, 0, 699, 488, 16)];

    for (section, want_min, want_max, want_holes, want_runs) in expected {
        let mut keys: Vec<u32> = real_section(&bytes, section.name())
            .expect("段应存在")
            .into_iter()
            .filter(|(k, _)| k != "PATH")
            .filter_map(|(k, _)| k.parse::<u32>().ok())
            .collect();
        keys.sort_unstable();

        assert_eq!(keys.len(), section.numeric_key_count(), "数字键数");
        assert_eq!(*keys.first().unwrap(), want_min, "{} 段最小键", section.name());
        assert_eq!(*keys.last().unwrap(), want_max, "{} 段最大键", section.name());

        let span = (want_max - want_min + 1) as usize;
        let holes = span - keys.len();
        assert_eq!(
            holes,
            want_holes,
            "{} 段空洞数应为 {want_holes}，实际 {holes}（跨度 {span}，键数 {}）",
            section.name(),
            keys.len()
        );

        let runs = keys.windows(2).filter(|w| w[1] != w[0] + 1).count() + 1;
        assert_eq!(
            runs,
            want_runs,
            "{} 段应有 {want_runs} 段连续区间，实际 {runs}",
            section.name()
        );

        // 空洞存在 ⇒ 递增遍历是错的
        assert!(
            holes > 0,
            "{} 段假设有空洞却没测出来 —— 这条测试的前提要重写",
            section.name()
        );
    }
}

/// 跨段关系：207 个键两段都有，11 个只在 `BG`，5 个只在 `PLACE`。
///
/// 「只在 `BG`」= 脚本会请求一张背景，但**没有**场景名条；
/// 「只在 `PLACE`」= 有条名条、**没有**背景。两者都是必须记录的事实：
/// 消费者遇到它们时的降级路径完全不同。
#[test]
fn sections_overlap_exactly_as_registered() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };
    let keys = |s: &str| -> BTreeSet<String> {
        real_section(&bytes, s)
            .expect("段应存在")
            .into_iter()
            .filter(|(k, _)| k != "PATH")
            .map(|(k, _)| k)
            .collect()
    };
    let bg = keys("BG");
    let place = keys("PLACE");

    let both: BTreeSet<&String> = bg.intersection(&place).collect();
    assert_eq!(
        both.len(),
        KEYS_IN_BOTH_SECTIONS,
        "两段共有的键数应为 {KEYS_IN_BOTH_SECTIONS}，实际 {}",
        both.len()
    );

    let bg_only: BTreeSet<&str> = bg
        .iter()
        .filter(|k| !place.contains(*k))
        .map(|k| k.as_str())
        .collect();
    let want: BTreeSet<&str> = BG_ONLY_KEYS.iter().copied().collect();
    assert_eq!(
        bg_only, want,
        "只在 BG 段的键不符。\n实际：{bg_only:?}\n登记：{want:?}"
    );

    let place_only: BTreeSet<&str> = place
        .iter()
        .filter(|k| !bg.contains(*k))
        .map(|k| k.as_str())
        .collect();
    let want: BTreeSet<&str> = PLACE_ONLY_KEYS.iter().copied().collect();
    assert_eq!(
        place_only, want,
        "只在 PLACE 段的键不符。\n实际：{place_only:?}\n登记：{want:?}"
    );

    // PLACE_NO_CHANGE ⊆ PLACE —— 遮蔽的前提
    let nc = keys("PLACE_NO_CHANGE");
    assert!(
        nc.iter().all(|k| place.contains(k)),
        "PLACE_NO_CHANGE 的键必须都能在 PLACE 段找到（否则不存在遮蔽），\
         多出来的：{:?}",
        nc.iter().filter(|k| !place.contains(*k)).collect::<Vec<_>>()
    );
}

/// ★ **前缀反转的反例证明**：手工造一张「前缀互换」的表，审计必须判它错。
///
/// # 为什么要有这条
///
/// 上面几条用的都是**真实数据**。真实数据是现在这个样子，只证明了
/// 「现在的数据下前缀是对的」，证不了「前缀取错了会被发现」。
///
/// 所以这里**自己造一张表**：拿真实 `Bg.tbl` 的字节，把两段的 `PATH` 值
/// 对调，再用 `bg.rs` / `place.rs` 的真实解析逻辑（`fmt_tbl::Iidx::parse` +
/// 按段取 `PATH`）去读。它必须**当场判错** —— 而且错在**具体的段**上。
///
/// 这就是用户要的「让遗漏变成测试红」：这条测试不是重复已知，
/// 而是**造一个错误输入，证明审计抓得住它**。
#[test]
fn a_swapped_prefix_table_is_rejected_by_the_audit_itself() {
    let Some(bytes) = real_table_bytes() else {
        return;
    };

    let bg_path = Section::Bg.path().unwrap().as_bytes().to_vec();
    let place_path = Section::Place.path().unwrap().as_bytes().to_vec();

    // 造一张互换的表：直接改名字池里的字节（两个 PATH 长度不同，所以要
    // 造一份新表：把值长度也一起改）。
    let Some(swapped) = swap_path_values(&bytes, &bg_path, &place_path) else {
        // 造不出来（表结构变了）就明确说一声，不静默跳过
        eprintln!("⚠ 无法构造互换表（Bg.tbl 结构变了），本条跳过");
        return;
    };

    // ① 互换后的表仍能被 IIDX 解析（说明它是一张**合法**的表，不是坏字节）
    let tbl = fmt_tbl::Iidx::parse(&swapped).expect("互换表应当仍是合法 IIDX");

    // ② 按段取 PATH，两段都拿到了**对方**的前缀 ⇒ 审计一眼就能看出
    let got_bg = tbl
        .entries_in("BG")
        .find(|e| e.name == Some("PATH"))
        .map(|e| e.value_latin1())
        .expect("BG 段应有 PATH");
    let got_place = tbl
        .entries_in("PLACE")
        .find(|e| e.name == Some("PATH"))
        .map(|e| e.value_latin1())
        .expect("PLACE 段应有 PATH");

    assert_eq!(
        got_bg,
        Section::Place.path().unwrap(),
        "构造失败：BG 段的 PATH 没有被换成 PLACE 的值"
    );
    assert_eq!(
        got_place,
        Section::Bg.path().unwrap(),
        "构造失败：PLACE 段的 PATH 没有被换成 BG 的值"
    );

    // ③ **审计判据**：互换后，两段的值在「自己段拿到的前缀」所指的容器里
    //    一个都找不到。这正是「218 张背景全黑」的机器可判定形式。
    let containers = present_containers();
    if containers.is_empty() {
        return;
    }
    for (section, wrong_path) in [
        (Section::Bg, got_bg),
        (Section::Place, got_place),
    ] {
        let pak = pak_id_from_path(&wrong_path).expect("互换后的前缀仍应能拆出容器号");
        let Some(hashes) = containers.get(&pak) else {
            continue;
        };
        let real = real_section(&bytes, section.name()).expect("段应存在");
        let numeric: Vec<&(String, String)> =
            real.iter().filter(|(k, _)| k != "PATH").collect();
        let hits = numeric
            .iter()
            .filter(|(_, v)| !v.is_empty() && hashes.contains(&nametable::filehash(v)))
            .count();
        assert_eq!(
            hits,
            0,
            "★ 前缀互换后 {} 段仍有 {hits} 条能取到载荷 —— \
             那么「前缀按段取」就是可有可无的，本审计反例失败。\
             实际指向：{wrong_path}",
            section.name()
        );

        // 而**正确**的前缀下必须全部取得到（否则真实数据本身有问题）
        let right_pak = pak_id_from_path(section.path().unwrap()).expect("应能拆容器号");
        let Some(right_hashes) = containers.get(&right_pak) else {
            continue;
        };
        let right_hits = numeric
            .iter()
            .filter(|(_, v)| !v.is_empty() && right_hashes.contains(&nametable::filehash(v)))
            .count();
        assert_eq!(
            right_hits,
            section.reachable(),
            "★ 正确前缀下 {} 段应有 {} 条能取到，实际 {right_hits}",
            section.name(),
            section.reachable()
        );
    }
}

/// 把真实表里两段的 `PATH` 值对调，返回一张新的表字节。
///
/// 两个值长度不同（`dat\gadat030.pak+` vs `dat\gadat032.pak+`，其实**长度相同**），
/// 所以直接原地改名字池字节即可。长度不同时返回 `None`（本测试会明说跳过）。
fn swap_path_values(bytes: &[u8], a: &[u8], b: &[u8]) -> Option<Vec<u8>> {
    if a.len() != b.len() {
        return None;
    }
    // 值在池里可能出现多次（`PATH` 值通常唯一），把所有 a 出现处换成 b、
    // 所有 b 出现处换成 a —— 必须同时做，否则会互相污染。
    let mut out = bytes.to_vec();
    let mut hits_a = 0usize;
    let mut hits_b = 0usize;
    let mut i = 0usize;
    while i + a.len() <= out.len() {
        if &out[i..i + a.len()] == a {
            out[i..i + a.len()].copy_from_slice(b);
            hits_a += 1;
            i += a.len();
        } else if &out[i..i + a.len()] == b {
            out[i..i + a.len()].copy_from_slice(a);
            hits_b += 1;
            i += a.len();
        } else {
            i += 1;
        }
    }
    if hits_a == 0 || hits_b == 0 {
        return None;
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 测试：状态诚实（源码侧证据）
// ---------------------------------------------------------------------------

/// 标 `Implemented(Evidence::BgReader)` 的，`bg.rs` 必须真的有按段读 + 查表 + 加载。
///
/// 「实现了」这句话太空，真正的证据是**代码里真有这条路**：
/// 段名常量、按段取 `PATH`、按键查值、把值交给资源层。
#[test]
fn bg_reader_evidence_points_at_real_code() {
    let ev = Evidence::BgReader;

    // 段名以字面量出现（不是靠外部传参猜段）
    assert!(
        BG_RS.contains("\"BG\""),
        "`bg.rs` 里应有 BG 段名字面量"
    );
    // 按段取 PATH
    assert!(
        BG_RS.contains("entries_in("),
        "`bg.rs` 必须**按段**取条目（`entries_in`），\
         整表取正是「218 张背景全指 gadat032」那个 bug 的成因"
    );
    // 查表
    assert!(BG_RS.contains("fn lookup"), "`bg.rs` 应有查表函数");
    // 端到端加载
    assert!(BG_RS.contains("fn load_bg"), "`bg.rs` 应有 load_bg");

    let n = COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented(ev))
        .count();
    assert_eq!(n, Section::Bg.reachable(), "BgReader 条数应等于 BG 段可达数");
}

/// 标 `Implemented(Evidence::PlaceReader)` 的，`place.rs` 必须真有那条路，
/// 且**没有**被错误地标成 `Keep`。
#[test]
fn place_reader_evidence_points_at_real_code() {
    let ev = Evidence::PlaceReader;

    assert!(PLACE_RS.contains("\"PLACE\""), "`place.rs` 里应有 PLACE 段名");
    assert!(
        PLACE_RS.contains("\"PLACE_NO_CHANGE\""),
        "`place.rs` 里应有 PLACE_NO_CHANGE 段名 —— 遮蔽顺序由它决定"
    );
    assert!(
        PLACE_RS.contains("entries_in("),
        "`place.rs` 必须**按段**取条目"
    );
    assert!(PLACE_RS.contains("fn lookup"), "`place.rs` 应有查表函数");
    assert!(PLACE_RS.contains("fn load_place"), "`place.rs` 应有 load_place");

    let n = COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented(ev))
        .count();
    // PLACE 段可达 208，减去被遮蔽的 2 条
    assert_eq!(
        n,
        Section::Place.reachable() - NO_CHANGE_KEYS.len(),
        "PlaceReader 条数应等于 PLACE 段可达数（208）减去被遮蔽的 2 条"
    );
}

/// `KeepFlag` 的 2 条必须真在 `PLACE_NO_CHANGE` 段，且 `place.rs` 有 `Keep` 分支。
#[test]
fn keep_flag_evidence_points_at_real_code() {
    assert!(
        PLACE_RS.contains("Keep"),
        "`place.rs` 应有 `PlaceLookup::Keep` 分支"
    );
    assert!(
        PLACE_RS.contains("PLACE_NO_CHANGE"),
        "`place.rs` 应读 PLACE_NO_CHANGE 段"
    );

    let keep: Vec<&Record> = COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented(Evidence::KeepFlag))
        .collect();
    assert_eq!(keep.len(), NO_CHANGE_KEYS.len(), "KeepFlag 条数");
    for r in keep {
        assert_eq!(
            r.section,
            Section::PlaceNoChange,
            "KeepFlag 只可能来自 PLACE_NO_CHANGE 段"
        );
    }
}

/// 两个消费者都真的接进了 `mod.rs` —— 否则「实现了」只是库里的死代码。
#[test]
fn both_consumers_are_wired_into_the_adv_mode() {
    assert!(
        ADV_MOD_RS.contains("bg::load_bg"),
        "`mod.rs` 里没有调用 `bg::load_bg` —— 背景没有接线，\
         「已实现」这句话不成立"
    );
    assert!(
        ADV_MOD_RS.contains("place::load_place"),
        "`mod.rs` 里没有调用 `place::load_place` —— 场景名条没有接线"
    );
}

/// `PATH` 只有**两条**（`BG` / `PLACE` 各一条），且都不在 `PLACE_NO_CHANGE` 里。
///
/// 这条防的是「哪天有人给 `PLACE_NO_CHANGE` 也补一个 `PATH`」：
/// 那会让「无前缀」这个实测事实失效，而 `place.rs` 的 `no_change` 逻辑
/// 正是建立在「它只有键」之上的。
#[test]
fn exactly_two_path_records_exist() {
    let paths: Vec<&Record> = COVERAGE.iter().filter(|r| r.key == "PATH").collect();
    assert_eq!(paths.len(), 2, "PATH 应恰好 2 条");

    let sections: BTreeSet<Section> = paths.iter().map(|r| r.section).collect();
    assert_eq!(
        sections,
        [Section::Bg, Section::Place].into_iter().collect(),
        "PATH 必须分属 BG 与 PLACE 两段"
    );
    assert!(
        !sections.contains(&Section::PlaceNoChange),
        "PLACE_NO_CHANGE 不该有 PATH"
    );

    // 两条 PATH 的值必须不同（否则不需要分段）
    assert_ne!(
        paths[0].value, paths[1].value,
        "两段的 PATH 值相同 —— 那「前缀按段取」就没有意义了"
    );
}

// ---------------------------------------------------------------------------
// 摘要
// ---------------------------------------------------------------------------

/// 打印覆盖摘要（`cargo test -- --nocapture` 可见）。
///
/// 故意做成**逐条**打印：434 行输出很啰嗦，但这正是「一条都不许没被提到」
/// 的字面体现 —— 想知道哪条没人管，看这份清单就行。
#[test]
fn print_coverage_summary() {
    println!();
    println!("=== Bg.tbl 覆盖情况（{TOTAL_RECORDS} 条记录）===");
    for section in [Section::Bg, Section::Place, Section::PlaceNoChange] {
        let rows: Vec<&Record> = COVERAGE.iter().filter(|r| r.section == section).collect();
        println!(
            "\n[{}] {} 条（数字键 {}，PATH {}）",
            section.name(),
            rows.len(),
            section.numeric_key_count(),
            if section.path().is_some() { 1 } else { 0 }
        );
        if let Some(p) = section.path() {
            println!("  段前缀: {p}");
        }
        for r in rows {
            let mark = match r.status {
                Status::Implemented(e) => match e {
                    Evidence::PathReader => "🔑 PATH",
                    Evidence::BgReader => "✅ 背景",
                    Evidence::PlaceReader => "✅ 名条",
                    Evidence::KeepFlag => "✅ 保持",
                },
                Status::Shadowed(_) => "🟡 遮蔽",
                Status::DataAbsent(_) => "⬜ 缺失",
            };
            if r.key == "PATH" {
                println!("  {mark:<8} {}", r.value);
            } else {
                println!("  {mark:<8} {} -> {}", r.key, r.value);
            }
        }
    }

    let impl_n = COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Implemented(_)))
        .count();
    let shadow_n = COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Shadowed(_)))
        .count();
    let absent_n = COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::DataAbsent(_)))
        .count();

    println!("\n--- 汇总 ---");
    println!("  记录总数        : {TOTAL_RECORDS}");
    println!("  数字键          : {TOTAL_NUMERIC_KEYS}");
    println!("  已实现          : {impl_n}");
    println!("  被遮蔽          : {shadow_n}");
    println!("  数据缺失        : {absent_n}");
    println!("  其中 BG 悬空    : {}", BG_DANGLING_KEYS.len());
    println!("  其中 PLACE 悬空 : {}", PLACE_DANGLING_KEYS.len());
    println!("  两段共有键      : {KEYS_IN_BOTH_SECTIONS}");
    println!("  仅 BG 的键      : {}", BG_ONLY_KEYS.len());
    println!("  仅 PLACE 的键   : {}", PLACE_ONLY_KEYS.len());
    println!();
}
