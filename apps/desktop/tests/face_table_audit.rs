//! `Face.tbl` 全表审计：**两段 589 条数字记录 + 2 条 `PATH`，一条都不许「没被提到」**。
//!
//! # 这个文件为什么存在
//!
//! 用户的要求是：本移植要能兼容**同一引擎的其他变种**。真正的风险**不是**
//! 硬编码文件名 —— 而是**写死的清单**：变种里表多一条记录，代码永远看不见。
//!
//! `Adv.tbl`（40 条）已经按这个思路审计过（`apps/desktop/tests/adv_table_audit.rs`）。
//! 本文件做 `Face.tbl`。它的规模比 `Adv.tbl` 大一个数量级，**手写登记不现实**：
//! 手抄 589 条必然漏，而「漏了一条」恰恰是这整套审计唯一要防的事。
//!
//! # 覆盖方式：生成的静态表 + 运行期核对
//!
//! 登记表 [`FACE_RECORDS`] / [`MINIFACE_RECORDS`] 是把实测 dump **一次性生成**
//! 进源码的静态数据；生成用的临时脚本不留在仓库里。
//!
//! 关键点：**正确性不依赖脚本可重复**。登记表是死的，而
//! [`every_record_in_the_table_is_registered`] 会拿它去和**运行期解析出来的真实
//! `Face.tbl`** 逐条比对（键集 + 每个键的值）。所以：
//!
//! * 变种多一条记录 ⇒ 真实表有、登记表没有 ⇒ **红**；
//! * 变种少一条 / 改了文件名 ⇒ 同样红；
//! * 换了一份完全不认识的表 ⇒ 键集不等 ⇒ 红，并且报错里直接列出差集。
//!
//! 这正是「全表审计」相对于「抽样断言」的价值：抽样只证明**抽查的那几条**对，
//! 全表登记证明**没有一条被漏掉**。
//!
//! # 实测事实（全部由本文件的测试在运行期复核，不是抄文档）
//!
//! | 段 | 记录数 | 数字键 | 键范围 | 可达 | 悬空 | PATH |
//! |---|---:|---:|---|---:|---:|---|
//! | `FACE` | 287 | 286 | 1..453 | 254 | 32 | `dat\gadat031.pak+` |
//! | `MINIFACE` | 304 | 303 | 1..751 | 282 | 21 | `dat\gadat031.pak+` |
//!
//! 「可达」= 该条目的值（按 `nametable::filehash` 的**大小写不敏感**规则）在
//! `gadat031.pak` 的索引里命中；「悬空」= 表里有、容器里没有。
//!
//! # ★ 核心前提：两段的 `PATH` **逐字节相同**
//!
//! `face.rs` 与 `portrait.rs` 的分工（小头像 / 大立绘）建立在一条实测前提上：
//! **`FACE` 与 `MINIFACE` 两段共用同一个 `PATH`（`dat\gadat031.pak+`），
//! 即大立绘与小头像在同一个容器里**。这与 `Bg.tbl` 不同（那张表段级前缀不同，
//! 曾导致 218 张背景全指向错的容器而全黑 —— 见 `bg.rs` 模块文档）。
//!
//! `face.rs` 的 `FaceTable::parse` 里有一道显式校验：两段前缀不一致就报错，
//! 因为整个 `FaceTable` 只存**一个** `prefix` 字段。本文件的
//! [`both_sections_share_a_byte_identical_prefix`] 就是**独立地**把这条前提钉住：
//! 它不引用 `face.rs` 的结论，而是自己解析真实表、自己比较两段 `PATH` 的字节。
//! 一旦某个变种把两段拆到不同容器，这条测试先红，而不是等到画面上头像不见了。
//!
//! # 数字键是**稀疏**的，不是 `0..N` 连续
//!
//! 这是本审计的实质产出之一。两段的键都从 `001` 起（**没有 `000`** ——
//! `\Face` 的 arg1 = 0 表示「不显示」，是合法编码，不是「表里没有」），
//! 但**不是连续序列**：
//!
//! | 段 | 键数 | 跨度 | 空洞 | 是否连续 |
//! |---|---:|---:|---:|---|
//! | `FACE` | 286 | 1..453（跨度 453） | 167（36 段区间） | ✗ |
//! | `MINIFACE` | 303 | 1..751（跨度 751） | 448（47 段区间） | ✗ |
//!
//! 空洞是**原版就没用这些编号**，不是删除造成的：段是 3 位十进制键的**命名条目**
//! （`name_off != 0`），编号由美术资源命名决定，天然成块（例如 `002..014` 一段、
//! `021..030` 一段之间空一截）。
//!
//! **所以遍历不能用「从 1 递增到查不到为止」**：那样会在第一个空洞就停下，
//! 只测了十几条却**绿着**。`face.rs` 的 `miniface_ids()` 正是为这件事存在的。
//! 本文件的做法是从真实表的键集出发逐条核对，且断言空洞的**确切数量**。
//!
//! # 两段的编号是**各自独立的命名空间**
//!
//! 实测有 **196** 个数字键在两段里**都存在**，而其中值相同的只有
//! **0** 个：同一个 `001` 在 `FACE` 里是 `Pjf01_01.t32`、
//! 在 `MINIFACE` 里是 `paf01_01.t32`。
//!
//! 所以**绝不能把两段合并成一张映射**：那样的 bug 不会报错，只会安静地
//! 画错图（大立绘要求 376×480，拿到的却是 102×120 的小头像）。
//! [`same_number_means_different_images_in_the_two_sections`] 钉住这一点。
//!
//! # 两个段合起来**恰好铺满**那个容器
//!
//! 实测 `FACE` 可达条目去重后
//! **239** 个 hash、`MINIFACE` **272** 个，两者**交集为空**，
//! 并集恰好等于 `gadat031.pak` 的全部 **511** 条索引。
//!
//! 这比「两段前缀字符串相同」更强：它不仅说明两段指向同一个包，还说明
//! **该包里没有第三条来路不明的资源**，也没有哪一条被两个段重复引用。
//! 变种如果把某张图挪进/挪出这个包，这条会红。
//!
//! # 值的大小写：8 条 `FACE` 值是大写开头
//!
//! `001..005,007..009` 的值写作 `Pjf01_01.t32`（大写 `P`）。这不是笔误：
//! `nametable::filehash` 与容器索引都是**大小写不敏感**的，所以它们照样命中。
//! [`uppercase_face_names_hash_to_the_same_entry`] 钉住「不需要做大小写归一化」。
//!
//! # 本文件**不**覆盖什么
//!
//! 它审计的是**表与容器的对应关系**（每条键有没有登记、指向的载荷在不在），
//! **不是**像素正确性。尺寸、alpha、pos 的逐条验证在 `face.rs` / `portrait.rs`
//! 自己的测试里（`real_all_reachable_minifaces_are_102x120` 等）。
//! 两层都要有：这里保证「没有一条被漏掉」，那里保证「被覆盖的每一条都对」。

use std::collections::BTreeSet;

// ---------------------------------------------------------------------------
// 登记表
// ---------------------------------------------------------------------------

/// 一条 `Face.tbl` 记录在代码里的状态。
///
/// 与 `adv_table_audit.rs` 同一套三态，语义完全一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// 有代码从表里读它，并且已经画在画面上了。
    Implemented,
    /// 有代码读它，但**还没确认用在哪里**。
    Loaded,
    /// 没有绘制路径。**必须写清原版依据与为什么没做。**
    Unimplemented(&'static str),
}

/// 一条记录的登记项。
#[derive(Debug, Clone, Copy)]
pub struct Record {
    /// 表里的键：3 位十进制（`001`），或 `u32::MAX` 表示 `PATH` 这类命名条目。
    pub id: u32,
    /// 记录名（数字键的键名；`PATH` 条目就是 `"PATH"`）。
    pub name: &'static str,
    /// 表里的**值**（资源文件名）。`PATH` 条目填 `PATH` 值本身。
    ///
    /// 登记值而不只登记键，是因为「键对、值被改了」也是变种风险：
    /// 代码会安静地去错的文件。
    pub value: &'static str,
    pub status: Status,
}

/// 构造一条登记的 `const fn`（让 589 条登记能一行一条）。
const fn rec(id: u32, name: &'static str, value: &'static str, status: Status) -> Record {
    Record {
        id,
        name,
        value,
        status,
    }
}

/// 已实现：`portrait.rs` 按三槽画在背景之上、UI 之下。
const S_IMPL: Status = Status::Implemented;

/// `FACE` 的悬空条目：表里有、容器里没有（原版数据缺条目）。
const S_DANGLE_FACE: Status = Status::Unimplemented(
    "表里有这个键、值也是形态合法的 `.t32`，但该 hash 在 `gadat031.pak` 的索引里不存在 —— 该包实测 511 条，全库 42 个容器逐条查过也都没有。这是**原版数据本身就缺**的条目，不是本实现漏做：`portrait.rs` 按 `PortraitMissing::NoAsset` 安静降级，这一槽不画人、照旧出字。要让它显示只能换数据源（补回被删减的贴图），改代码没有任何作用。",
);

/// `MINIFACE` 的悬空条目：同上，消费者换成 `face.rs`。
const S_DANGLE_MINI: Status = Status::Unimplemented(
    "表里有这个键、值是形态合法的 `.t32`，但该 hash 在 `gadat031.pak` 与全库 42 个容器里都不存在（本段 303 键里 21 条如此）。原版数据缺条目：`face.rs` 报 `FaceMissing::NoAsset`、`is_expected_absence()` 为真 ⇒ 安静不画头像。**不能用占位图顶替** —— 那会把「数据缺失」伪装成「这个角色有脸」。",
);

/// `MINIFACE` 731/732/733：值残缺成只剩扩展名（文件名丢了）。
const S_TRUNC_MINI: Status = Status::Unimplemented(
    "值是残缺的、只剩扩展名 `.t32`（文件名部分丢了），hash 自然不存在于任何容器。`face.rs` 的 `name.starts_with('.')` 分支提前报 `NoAsset`，不去容器里空撞一次。这三条（731/732/733）是**表数据残缺**的直接证据，也是「值形态检查不能省」的理由：只按「hash 查不查得到」判断，会把它和普通悬空混为一谈。",
);

/// 一个段的全部登记。
pub struct SectionCoverage {
    /// 段名（`Face.tbl` 里的段）。
    pub name: &'static str,
    /// 该段的 `PATH` 值。**两段必须逐字节相同** —— 见模块文档「核心前提」。
    pub path: &'static str,
    /// 该段全部记录（含 `PATH` 自己那一条）。
    pub records: &'static [Record],
}

/// **`FACE` 段全部 287 条记录**（实测）。
///
/// 逐条登记（不是分组、不是抽样）：数值来自 `tools/iidx_dump.py dump Face.tbl`
/// 的一次性生成，正确性由运行期测试对真实表核对。
pub const FACE_RECORDS: &[Record] = &[
    // ===== 命名条目：本段自己的容器前缀 =====
    rec(u32::MAX, "PATH", "dat\\gadat031.pak+", S_IMPL),
    // ===== 数字键（稀疏，见模块文档「数字键是稀疏的」）=====
    rec(1, "001", "Pjf01_01.t32", S_IMPL),
    rec(2, "002", "Pjf01_02.t32", S_DANGLE_FACE),
    rec(3, "003", "Pjf01_03.t32", S_DANGLE_FACE),
    rec(4, "004", "Pjf01_04.t32", S_DANGLE_FACE),
    rec(5, "005", "Pjf01_07.t32", S_IMPL),
    rec(7, "007", "Pjf01_05.t32", S_IMPL),
    rec(8, "008", "Pjf01_06.t32", S_IMPL),
    rec(9, "009", "Pjf01_12.t32", S_IMPL),
    rec(21, "021", "pjf02_01.t32", S_IMPL),
    rec(22, "022", "pjf02_02.t32", S_IMPL),
    rec(23, "023", "pjf02_03.t32", S_IMPL),
    rec(24, "024", "pjf02_04.t32", S_IMPL),
    rec(25, "025", "pjf02_30.t32", S_IMPL),
    rec(26, "026", "pjf02_28.t32", S_IMPL),
    rec(27, "027", "pjf02_07.t32", S_IMPL),
    rec(28, "028", "pjf02_08.t32", S_IMPL),
    rec(29, "029", "pjf02_09.t32", S_IMPL),
    rec(30, "030", "pjf02_10.t32", S_IMPL),
    rec(31, "031", "pjf02_11.t32", S_IMPL),
    rec(32, "032", "pjf02_12.t32", S_IMPL),
    rec(33, "033", "pjf02_13.t32", S_IMPL),
    rec(34, "034", "pjf02_14.t32", S_IMPL),
    rec(35, "035", "pjf02_15.t32", S_IMPL),
    rec(36, "036", "pjf02_16.t32", S_IMPL),
    rec(37, "037", "pjf02_17.t32", S_IMPL),
    rec(38, "038", "pjf02_18.t32", S_IMPL),
    rec(39, "039", "pjf02_19.t32", S_IMPL),
    rec(40, "040", "pjf02_20.t32", S_IMPL),
    rec(41, "041", "pjf02_21.t32", S_IMPL),
    rec(42, "042", "pjf02_22.t32", S_IMPL),
    rec(43, "043", "pjf02_23.t32", S_IMPL),
    rec(44, "044", "pjf02_24.t32", S_IMPL),
    rec(45, "045", "pjf02_25.t32", S_IMPL),
    rec(46, "046", "pjf02_29.t32", S_IMPL),
    rec(47, "047", "pjf02_31.t32", S_IMPL),
    rec(48, "048", "pjf02_32.t32", S_DANGLE_FACE),
    rec(49, "049", "pjf02_33.t32", S_DANGLE_FACE),
    rec(50, "050", "pjf02_40.t32", S_IMPL),
    rec(51, "051", "pjf02_45.t32", S_IMPL),
    rec(52, "052", "pjf02_43.t32", S_IMPL),
    rec(53, "053", "pjf02_34.t32", S_IMPL),
    rec(54, "054", "pjf02_35.t32", S_IMPL),
    rec(55, "055", "pjf02_41.t32", S_IMPL),
    rec(56, "056", "pjf02_42.t32", S_IMPL),
    rec(57, "057", "pjf02_44.t32", S_IMPL),
    rec(61, "061", "pjf03_01.t32", S_IMPL),
    rec(62, "062", "pjf03_02.t32", S_IMPL),
    rec(63, "063", "pjf03_03.t32", S_IMPL),
    rec(64, "064", "pjf03_30.t32", S_IMPL),
    rec(65, "065", "pjf03_31.t32", S_IMPL),
    rec(66, "066", "pjf03_06.t32", S_IMPL),
    rec(67, "067", "pjf03_32.t32", S_IMPL),
    rec(68, "068", "pjf03_08.t32", S_IMPL),
    rec(69, "069", "pjf03_09.t32", S_IMPL),
    rec(70, "070", "pjf03_10.t32", S_IMPL),
    rec(71, "071", "pjf03_11.t32", S_IMPL),
    rec(72, "072", "pjf03_12.t32", S_IMPL),
    rec(73, "073", "pjf03_13.t32", S_IMPL),
    rec(74, "074", "pjf03_14.t32", S_IMPL),
    rec(75, "075", "pjf03_15.t32", S_IMPL),
    rec(76, "076", "pjf03_16.t32", S_IMPL),
    rec(77, "077", "pjf03_17.t32", S_IMPL),
    rec(78, "078", "pjf03_18.t32", S_IMPL),
    rec(79, "079", "pjf03_19.t32", S_IMPL),
    rec(80, "080", "pjf03_20.t32", S_IMPL),
    rec(81, "081", "pjf03_21.t32", S_IMPL),
    rec(82, "082", "pjf03_22.t32", S_IMPL),
    rec(83, "083", "pjf03_23.t32", S_IMPL),
    rec(84, "084", "pjf03_24.t32", S_IMPL),
    rec(85, "085", "pjf03_25.t32", S_IMPL),
    rec(86, "086", "pjf03_26.t32", S_IMPL),
    rec(87, "087", "pjf03_27.t32", S_IMPL),
    rec(88, "088", "pjf03_33.t32", S_IMPL),
    rec(89, "089", "pjf03_34.t32", S_IMPL),
    rec(90, "090", "pjf03_35.t32", S_IMPL),
    rec(91, "091", "pjf03_36.t32", S_IMPL),
    rec(92, "092", "pjf03_37.t32", S_IMPL),
    rec(93, "093", "pjf03_38.t32", S_IMPL),
    rec(94, "094", "pjf03_39.t32", S_IMPL),
    rec(101, "101", "pjf04_01.t32", S_IMPL),
    rec(102, "102", "pjf04_02.t32", S_IMPL),
    rec(103, "103", "pjf04_23.t32", S_IMPL),
    rec(104, "104", "pjf04_24.t32", S_IMPL),
    rec(105, "105", "pjf04_25.t32", S_IMPL),
    rec(106, "106", "pjf04_06.t32", S_IMPL),
    rec(107, "107", "pjf04_07.t32", S_IMPL),
    rec(108, "108", "pjf04_08.t32", S_IMPL),
    rec(109, "109", "pjf04_09.t32", S_IMPL),
    rec(110, "110", "pjf04_10.t32", S_IMPL),
    rec(111, "111", "pjf04_11.t32", S_IMPL),
    rec(112, "112", "pjf04_12.t32", S_DANGLE_FACE),
    rec(113, "113", "pjf04_13.t32", S_IMPL),
    rec(114, "114", "pjf04_14.t32", S_DANGLE_FACE),
    rec(115, "115", "pjf04_15.t32", S_IMPL),
    rec(116, "116", "pjf04_16.t32", S_IMPL),
    rec(117, "117", "pjf04_17.t32", S_IMPL),
    rec(118, "118", "pjf04_18.t32", S_IMPL),
    rec(119, "119", "pjf04_19.t32", S_DANGLE_FACE),
    rec(120, "120", "pjf04_22.t32", S_IMPL),
    rec(121, "121", "pjf04_26.t32", S_IMPL),
    rec(122, "122", "pjf04_27.t32", S_IMPL),
    rec(123, "123", "pjf04_28.t32", S_IMPL),
    rec(124, "124", "pjf04_29.t32", S_IMPL),
    rec(125, "125", "pjf04_30.t32", S_IMPL),
    rec(126, "126", "pjf04_31.t32", S_IMPL),
    rec(127, "127", "pjf04_32.t32", S_IMPL),
    rec(128, "128", "pjf04_33.t32", S_IMPL),
    rec(141, "141", "pjf05_01.t32", S_IMPL),
    rec(142, "142", "pjf05_02.t32", S_IMPL),
    rec(143, "143", "pjf05_28.t32", S_IMPL),
    rec(144, "144", "pjf05_29.t32", S_IMPL),
    rec(145, "145", "pjf05_30.t32", S_IMPL),
    rec(146, "146", "pjf05_06.t32", S_IMPL),
    rec(147, "147", "pjf05_07.t32", S_IMPL),
    rec(148, "148", "pjf05_08.t32", S_IMPL),
    rec(149, "149", "pjf05_09.t32", S_IMPL),
    rec(150, "150", "pjf05_10.t32", S_IMPL),
    rec(151, "151", "pjf05_11.t32", S_IMPL),
    rec(152, "152", "pjf05_12.t32", S_IMPL),
    rec(153, "153", "pjf05_13.t32", S_IMPL),
    rec(154, "154", "pjf05_14.t32", S_DANGLE_FACE),
    rec(155, "155", "pjf05_15.t32", S_IMPL),
    rec(156, "156", "pjf05_16.t32", S_IMPL),
    rec(157, "157", "pjf05_17.t32", S_IMPL),
    rec(158, "158", "pjf05_18.t32", S_IMPL),
    rec(159, "159", "pjf05_19.t32", S_DANGLE_FACE),
    rec(160, "160", "pjf05_22.t32", S_IMPL),
    rec(161, "161", "pjf05_23.t32", S_IMPL),
    rec(162, "162", "pjf05_24.t32", S_IMPL),
    rec(163, "163", "pjf05_25.t32", S_IMPL),
    rec(164, "164", "pjf05_26.t32", S_DANGLE_FACE),
    rec(165, "165", "pjf05_27.t32", S_IMPL),
    rec(166, "166", "pjf05_31.t32", S_IMPL),
    rec(167, "167", "pjf05_32.t32", S_IMPL),
    rec(168, "168", "pjf05_33.t32", S_IMPL),
    rec(169, "169", "pjf05_34.t32", S_IMPL),
    rec(170, "170", "pjf05_35.t32", S_IMPL),
    rec(171, "171", "pjf05_36.t32", S_IMPL),
    rec(172, "172", "pjf05_37.t32", S_IMPL),
    rec(173, "173", "pjf05_38.t32", S_IMPL),
    rec(174, "174", "pjf05_39.t32", S_IMPL),
    rec(175, "175", "pjf05_40.t32", S_IMPL),
    rec(181, "181", "pjf06_01.t32", S_IMPL),
    rec(182, "182", "pjf06_02.t32", S_IMPL),
    rec(183, "183", "pjf06_03.t32", S_IMPL),
    rec(184, "184", "pjf06_04.t32", S_IMPL),
    rec(185, "185", "pjf06_05.t32", S_IMPL),
    rec(186, "186", "pjf06_06.t32", S_IMPL),
    rec(187, "187", "pjf06_07.t32", S_IMPL),
    rec(188, "188", "pjf06_08.t32", S_IMPL),
    rec(189, "189", "pjf06_09.t32", S_IMPL),
    rec(190, "190", "pjf06_10.t32", S_IMPL),
    rec(191, "191", "pjf06_11.t32", S_IMPL),
    rec(192, "192", "pjf06_12.t32", S_IMPL),
    rec(193, "193", "pjf06_13.t32", S_IMPL),
    rec(194, "194", "pjf06_14.t32", S_IMPL),
    rec(195, "195", "pjf06_15.t32", S_IMPL),
    rec(196, "196", "pjf06_16.t32", S_IMPL),
    rec(197, "197", "pjf06_17.t32", S_IMPL),
    rec(198, "198", "pjf06_20.t32", S_IMPL),
    rec(199, "199", "pjf06_21.t32", S_IMPL),
    rec(200, "200", "pjf06_22.t32", S_IMPL),
    rec(201, "201", "pjf06_23.t32", S_IMPL),
    rec(202, "202", "pjf06_24.t32", S_IMPL),
    rec(203, "203", "pjf06_25.t32", S_IMPL),
    rec(204, "204", "pjf06_26.t32", S_IMPL),
    rec(205, "205", "pjf06_27.t32", S_IMPL),
    rec(206, "206", "pjf06_28.t32", S_IMPL),
    rec(221, "221", "pjf07_01.t32", S_IMPL),
    rec(222, "222", "pjf07_02.t32", S_IMPL),
    rec(223, "223", "pjf07_03.t32", S_IMPL),
    rec(224, "224", "pjf07_04.t32", S_IMPL),
    rec(225, "225", "pjf07_05.t32", S_IMPL),
    rec(236, "236", "pjf08_01.t32", S_IMPL),
    rec(237, "237", "pjf08_02.t32", S_IMPL),
    rec(238, "238", "pjf08_03.t32", S_IMPL),
    rec(239, "239", "pjf08_04.t32", S_IMPL),
    rec(240, "240", "pjf08_05.t32", S_IMPL),
    rec(241, "241", "pjf08_06.t32", S_IMPL),
    rec(251, "251", "pjf09_01.t32", S_IMPL),
    rec(252, "252", "pjf09_02.t32", S_IMPL),
    rec(253, "253", "pjf09_03.t32", S_IMPL),
    rec(254, "254", "pjf09_04.t32", S_IMPL),
    rec(255, "255", "pjf09_05.t32", S_IMPL),
    rec(256, "256", "pjf09_06.t32", S_IMPL),
    rec(261, "261", "pjf10_01.t32", S_IMPL),
    rec(262, "262", "pjf10_02.t32", S_DANGLE_FACE),
    rec(263, "263", "pjf10_03.t32", S_IMPL),
    rec(264, "264", "pjf10_04.t32", S_IMPL),
    rec(265, "265", "pjf10_05.t32", S_IMPL),
    rec(271, "271", "pjf11_01.t32", S_IMPL),
    rec(272, "272", "pjf11_02.t32", S_DANGLE_FACE),
    rec(273, "273", "pjf11_03.t32", S_IMPL),
    rec(274, "274", "pjf11_04.t32", S_DANGLE_FACE),
    rec(275, "275", "pjf11_05.t32", S_DANGLE_FACE),
    rec(276, "276", "pjf11_06.t32", S_IMPL),
    rec(277, "277", "pjf11_07.t32", S_IMPL),
    rec(278, "278", "pjf11_08.t32", S_IMPL),
    rec(279, "279", "pjf11_09.t32", S_DANGLE_FACE),
    rec(280, "280", "pjf11_10.t32", S_IMPL),
    rec(281, "281", "pjf11_11.t32", S_IMPL),
    rec(282, "282", "pjf11_12.t32", S_IMPL),
    rec(283, "283", "pjf11_13.t32", S_IMPL),
    rec(286, "286", "pjf12_01.t32", S_IMPL),
    rec(287, "287", "pjf12_02.t32", S_IMPL),
    rec(288, "288", "pjf12_03.t32", S_IMPL),
    rec(289, "289", "pjf12_04.t32", S_IMPL),
    rec(290, "290", "pjf12_05.t32", S_IMPL),
    rec(291, "291", "pjf12_06.t32", S_IMPL),
    rec(296, "296", "pjf13_01.t32", S_IMPL),
    rec(297, "297", "pjf13_02.t32", S_IMPL),
    rec(298, "298", "pjf13_03.t32", S_DANGLE_FACE),
    rec(299, "299", "pjf13_05.t32", S_IMPL),
    rec(300, "300", "pjf13_06.t32", S_IMPL),
    rec(301, "301", "pjf40_01.t32", S_IMPL),
    rec(302, "302", "pjf40_04.t32", S_IMPL),
    rec(306, "306", "pjf42_01.t32", S_IMPL),
    rec(307, "307", "pjf42_02.t32", S_IMPL),
    rec(308, "308", "pjf42_03.t32", S_IMPL),
    rec(311, "311", "pjf43_01.t32", S_IMPL),
    rec(316, "316", "pjf44_01.t32", S_IMPL),
    rec(321, "321", "pjf45_01.t32", S_IMPL),
    rec(326, "326", "pjf46_01.t32", S_IMPL),
    rec(331, "331", "pjf47_01.t32", S_IMPL),
    rec(336, "336", "pjf16_01.t32", S_IMPL),
    rec(337, "337", "pjf16_02.t32", S_IMPL),
    rec(338, "338", "pjf16_03.t32", S_IMPL),
    rec(341, "341", "pjf17_01.t32", S_IMPL),
    rec(342, "342", "pjf17_02.t32", S_IMPL),
    rec(343, "343", "pjf17_03.t32", S_IMPL),
    rec(346, "346", "pjf19_01.t32", S_IMPL),
    rec(347, "347", "pjf19_02.t32", S_IMPL),
    rec(348, "348", "pjf19_03.t32", S_IMPL),
    rec(349, "349", "pjf19_04.t32", S_IMPL),
    rec(350, "350", "pjf19_05.t32", S_IMPL),
    rec(351, "351", "pjf33_01.t32", S_IMPL),
    rec(352, "352", "pjf33_02.t32", S_IMPL),
    rec(353, "353", "pjf19_06.t32", S_IMPL),
    rec(356, "356", "pjf25_01.t32", S_DANGLE_FACE),
    rec(357, "357", "pjf25_02.t32", S_DANGLE_FACE),
    rec(361, "361", "pjf24_01.t32", S_DANGLE_FACE),
    rec(362, "362", "pjf24_02.t32", S_DANGLE_FACE),
    rec(363, "363", "pjf24_03.t32", S_DANGLE_FACE),
    rec(366, "366", "pjf26_01.t32", S_IMPL),
    rec(367, "367", "pjf26_02.t32", S_IMPL),
    rec(368, "368", "pjf26_03.t32", S_IMPL),
    rec(369, "369", "pjf26_04.t32", S_IMPL),
    rec(370, "370", "pjf26_05.t32", S_IMPL),
    rec(371, "371", "pjf66_01.t32", S_IMPL),
    rec(372, "372", "pjf66_02.t32", S_DANGLE_FACE),
    rec(373, "373", "pjf66_03.t32", S_IMPL),
    rec(374, "374", "pjf66_04.t32", S_IMPL),
    rec(376, "376", "pjf64_01.t32", S_IMPL),
    rec(377, "377", "pjf64_02.t32", S_IMPL),
    rec(378, "378", "pjf64_03.t32", S_DANGLE_FACE),
    rec(379, "379", "pjf64_04.t32", S_IMPL),
    rec(381, "381", "pjf63_01.t32", S_IMPL),
    rec(382, "382", "pjf63_02.t32", S_IMPL),
    rec(385, "385", "pjf63_01.t32", S_IMPL),
    rec(390, "390", "pjf64_01.t32", S_IMPL),
    rec(391, "391", "pjf64_01.t32", S_IMPL),
    rec(392, "392", "pjf64_01.t32", S_IMPL),
    rec(393, "393", "pjf64_01.t32", S_IMPL),
    rec(394, "394", "pjf64_01.t32", S_IMPL),
    rec(395, "395", "pjf64_01.t32", S_IMPL),
    rec(396, "396", "pjf64_01.t32", S_IMPL),
    rec(397, "397", "pjf64_01.t32", S_IMPL),
    rec(398, "398", "pjf64_01.t32", S_IMPL),
    rec(399, "399", "pjf64_01.t32", S_IMPL),
    rec(400, "400", "pjf64_01.t32", S_IMPL),
    rec(401, "401", "pjf64_01.t32", S_IMPL),
    rec(402, "402", "pjf64_01.t32", S_IMPL),
    rec(403, "403", "pjf64_01.t32", S_IMPL),
    rec(410, "410", "pjf71_01.t32", S_DANGLE_FACE),
    rec(411, "411", "pjf71_02.t32", S_DANGLE_FACE),
    rec(412, "412", "pjf71_03.t32", S_DANGLE_FACE),
    rec(420, "420", "pjf72_01.t32", S_DANGLE_FACE),
    rec(421, "421", "pjf72_02.t32", S_DANGLE_FACE),
    rec(425, "425", "pjf73_01.t32", S_DANGLE_FACE),
    rec(430, "430", "pjf75_01.t32", S_DANGLE_FACE),
    rec(435, "435", "pjf76_01.t32", S_DANGLE_FACE),
    rec(440, "440", "pjf51_01.t32", S_IMPL),
    rec(450, "450", "pjf13_07.t32", S_IMPL),
    rec(451, "451", "pjf13_08.t32", S_IMPL),
    rec(452, "452", "pjf13_09.t32", S_IMPL),
    rec(453, "453", "pjf13_10.t32", S_IMPL),
];

/// **`MINIFACE` 段全部 304 条记录**（实测）。
///
/// 逐条登记（不是分组、不是抽样）：数值来自 `tools/iidx_dump.py dump Face.tbl`
/// 的一次性生成，正确性由运行期测试对真实表核对。
pub const MINIFACE_RECORDS: &[Record] = &[
    // ===== 命名条目：本段自己的容器前缀 =====
    rec(u32::MAX, "PATH", "dat\\gadat031.pak+", S_IMPL),
    // ===== 数字键（稀疏，见模块文档「数字键是稀疏的」）=====
    rec(1, "001", "paf01_01.t32", S_IMPL),
    rec(2, "002", "paf01_02.t32", S_IMPL),
    rec(3, "003", "paf01_03.t32", S_IMPL),
    rec(4, "004", "paf01_04.t32", S_IMPL),
    rec(5, "005", "paf01_05.t32", S_IMPL),
    rec(6, "006", "paf01_06.t32", S_IMPL),
    rec(7, "007", "paf01_07.t32", S_IMPL),
    rec(8, "008", "paf01_08.t32", S_IMPL),
    rec(9, "009", "paf01_09.t32", S_IMPL),
    rec(10, "010", "paf01_10.t32", S_IMPL),
    rec(11, "011", "paf01_11.t32", S_IMPL),
    rec(12, "012", "paf01_12.t32", S_IMPL),
    rec(13, "013", "paf01_13.t32", S_IMPL),
    rec(14, "014", "paf01_14.t32", S_IMPL),
    rec(21, "021", "paf02_01.t32", S_IMPL),
    rec(22, "022", "paf02_02.t32", S_IMPL),
    rec(23, "023", "paf02_03.t32", S_IMPL),
    rec(24, "024", "paf02_04.t32", S_IMPL),
    rec(25, "025", "paf02_30.t32", S_IMPL),
    rec(26, "026", "paf02_28.t32", S_IMPL),
    rec(27, "027", "paf02_07.t32", S_IMPL),
    rec(28, "028", "paf02_14.t32", S_IMPL),
    rec(29, "029", "paf02_15.t32", S_IMPL),
    rec(30, "030", "paf02_16.t32", S_IMPL),
    rec(31, "031", "paf02_17.t32", S_IMPL),
    rec(32, "032", "paf02_18.t32", S_IMPL),
    rec(33, "033", "paf02_19.t32", S_IMPL),
    rec(34, "034", "paf02_20.t32", S_IMPL),
    rec(35, "035", "paf02_21.t32", S_IMPL),
    rec(36, "036", "paf02_22.t32", S_IMPL),
    rec(37, "037", "paf02_23.t32", S_IMPL),
    rec(38, "038", "paf02_24.t32", S_IMPL),
    rec(39, "039", "paf02_25.t32", S_IMPL),
    rec(40, "040", "paf02_26.t32", S_IMPL),
    rec(41, "041", "paf02_27.t32", S_IMPL),
    rec(42, "042", "paf02_31.t32", S_IMPL),
    rec(45, "045", "paf02_20.t32", S_IMPL),
    rec(46, "046", "paf02_25.t32", S_IMPL),
    rec(47, "047", "paf02_23.t32", S_IMPL),
    rec(48, "048", "paf02_08.t32", S_IMPL),
    rec(49, "049", "paf02_09.t32", S_IMPL),
    rec(50, "050", "paf02_10.t32", S_IMPL),
    rec(51, "051", "paf02_34.t32", S_IMPL),
    rec(53, "053", "paf02_36.t32", S_IMPL),
    rec(54, "054", "paf02_37.t32", S_IMPL),
    rec(56, "056", "paf02_39.t32", S_IMPL),
    rec(57, "057", "paf02_29.t32", S_IMPL),
    rec(58, "058", "paf02_46.t32", S_IMPL),
    rec(61, "061", "paf03_01.t32", S_IMPL),
    rec(62, "062", "paf03_02.t32", S_IMPL),
    rec(63, "063", "paf03_03.t32", S_IMPL),
    rec(64, "064", "paf03_30.t32", S_IMPL),
    rec(65, "065", "paf03_31.t32", S_IMPL),
    rec(66, "066", "paf03_06.t32", S_IMPL),
    rec(67, "067", "paf03_32.t32", S_IMPL),
    rec(68, "068", "paf03_09.t32", S_IMPL),
    rec(69, "069", "paf03_14.t32", S_IMPL),
    rec(70, "070", "paf03_15.t32", S_IMPL),
    rec(71, "071", "paf03_16.t32", S_IMPL),
    rec(72, "072", "paf03_17.t32", S_IMPL),
    rec(73, "073", "paf03_18.t32", S_IMPL),
    rec(74, "074", "paf03_19.t32", S_IMPL),
    rec(75, "075", "paf03_20.t32", S_IMPL),
    rec(76, "076", "paf03_21.t32", S_IMPL),
    rec(77, "077", "paf03_22.t32", S_IMPL),
    rec(78, "078", "paf03_23.t32", S_IMPL),
    rec(79, "079", "paf03_24.t32", S_IMPL),
    rec(80, "080", "paf03_25.t32", S_IMPL),
    rec(81, "081", "paf03_26.t32", S_IMPL),
    rec(82, "082", "paf03_27.t32", S_IMPL),
    rec(83, "083", "paf03_28.t32", S_IMPL),
    rec(84, "084", "paf03_29.t32", S_IMPL),
    rec(85, "085", "paf03_08.t32", S_IMPL),
    rec(86, "086", "paf03_12.t32", S_IMPL),
    rec(87, "087", "paf03_33.t32", S_IMPL),
    rec(88, "088", "paf03_35.t32", S_IMPL),
    rec(89, "089", "paf03_39.t32", S_IMPL),
    rec(90, "090", "paf03_34.t32", S_IMPL),
    rec(91, "091", "paf03_36.t32", S_IMPL),
    rec(92, "092", "paf03_37.t32", S_IMPL),
    rec(93, "093", "paf03_38.t32", S_IMPL),
    rec(101, "101", "paf04_01.t32", S_IMPL),
    rec(102, "102", "paf04_02.t32", S_IMPL),
    rec(103, "103", "paf04_23.t32", S_IMPL),
    rec(104, "104", "paf04_24.t32", S_IMPL),
    rec(105, "105", "paf04_06.t32", S_IMPL),
    rec(106, "106", "paf04_10.t32", S_IMPL),
    rec(107, "107", "paf04_11.t32", S_IMPL),
    rec(108, "108", "paf04_12.t32", S_DANGLE_MINI),
    rec(109, "109", "paf04_13.t32", S_IMPL),
    rec(110, "110", "paf04_15.t32", S_IMPL),
    rec(111, "111", "paf04_16.t32", S_IMPL),
    rec(112, "112", "paf04_17.t32", S_IMPL),
    rec(113, "113", "paf04_18.t32", S_IMPL),
    rec(114, "114", "paf04_20.t32", S_IMPL),
    rec(115, "115", "paf04_21.t32", S_IMPL),
    rec(116, "116", "paf04_27.t32", S_IMPL),
    rec(117, "117", "paf04_28.t32", S_IMPL),
    rec(118, "118", "paf04_29.t32", S_IMPL),
    rec(119, "119", "paf04_30.t32", S_IMPL),
    rec(120, "120", "paf04_07.t32", S_IMPL),
    rec(121, "121", "paf04_08.t32", S_IMPL),
    rec(122, "122", "paf04_09.t32", S_IMPL),
    rec(123, "123", "paf04_22.t32", S_IMPL),
    rec(124, "124", "paf04_26.t32", S_IMPL),
    rec(141, "141", "paf05_01.t32", S_IMPL),
    rec(142, "142", "paf05_02.t32", S_IMPL),
    rec(143, "143", "paf05_28.t32", S_IMPL),
    rec(144, "144", "paf05_29.t32", S_IMPL),
    rec(145, "145", "paf05_30.t32", S_IMPL),
    rec(146, "146", "paf05_07.t32", S_IMPL),
    rec(147, "147", "paf05_10.t32", S_IMPL),
    rec(148, "148", "paf05_11.t32", S_IMPL),
    rec(149, "149", "paf05_12.t32", S_IMPL),
    rec(150, "150", "paf05_13.t32", S_IMPL),
    rec(152, "152", "paf05_15.t32", S_IMPL),
    rec(153, "153", "paf05_16.t32", S_IMPL),
    rec(154, "154", "paf05_17.t32", S_IMPL),
    rec(155, "155", "paf05_18.t32", S_IMPL),
    rec(157, "157", "paf05_20.t32", S_IMPL),
    rec(158, "158", "paf05_21.t32", S_IMPL),
    rec(159, "159", "paf05_22.t32", S_IMPL),
    rec(160, "160", "paf05_23.t32", S_IMPL),
    rec(161, "161", "paf05_24.t32", S_IMPL),
    rec(162, "162", "paf05_25.t32", S_IMPL),
    rec(164, "164", "paf05_27.t32", S_IMPL),
    rec(165, "165", "paf05_32.t32", S_IMPL),
    rec(166, "166", "paf05_33.t32", S_IMPL),
    rec(167, "167", "paf05_34.t32", S_IMPL),
    rec(168, "168", "paf05_35.t32", S_IMPL),
    rec(169, "169", "paf05_36.t32", S_IMPL),
    rec(170, "170", "paf05_37.t32", S_IMPL),
    rec(171, "171", "paf05_06.t32", S_IMPL),
    rec(172, "172", "paf05_08.t32", S_IMPL),
    rec(173, "173", "paf05_38.t32", S_IMPL),
    rec(174, "174", "paf05_31.t32", S_IMPL),
    rec(175, "175", "paf05_41.t32", S_IMPL),
    rec(176, "176", "paf05_42.t32", S_IMPL),
    rec(177, "177", "paf05_43.t32", S_IMPL),
    rec(178, "178", "paf05_44.t32", S_IMPL),
    rec(179, "179", "paf05_45.t32", S_IMPL),
    rec(181, "181", "paf06_01.t32", S_IMPL),
    rec(182, "182", "paf06_06.t32", S_IMPL),
    rec(183, "183", "paf06_07.t32", S_IMPL),
    rec(184, "184", "paf06_09.t32", S_IMPL),
    rec(185, "185", "paf06_10.t32", S_IMPL),
    rec(186, "186", "paf06_11.t32", S_IMPL),
    rec(187, "187", "paf06_12.t32", S_IMPL),
    rec(188, "188", "paf06_13.t32", S_IMPL),
    rec(189, "189", "paf06_14.t32", S_IMPL),
    rec(190, "190", "paf06_15.t32", S_IMPL),
    rec(191, "191", "paf06_16.t32", S_IMPL),
    rec(192, "192", "paf06_17.t32", S_IMPL),
    rec(193, "193", "paf06_18.t32", S_IMPL),
    rec(194, "194", "paf06_19.t32", S_IMPL),
    rec(195, "195", "paf06_20.t32", S_IMPL),
    rec(196, "196", "paf06_23.t32", S_IMPL),
    rec(197, "197", "paf06_24.t32", S_IMPL),
    rec(198, "198", "paf06_25.t32", S_IMPL),
    rec(199, "199", "paf06_26.t32", S_IMPL),
    rec(200, "200", "paf06_02.t32", S_IMPL),
    rec(201, "201", "paf06_03.t32", S_IMPL),
    rec(202, "202", "paf06_04.t32", S_IMPL),
    rec(203, "203", "paf06_08.t32", S_IMPL),
    rec(221, "221", "paf07_01.t32", S_IMPL),
    rec(222, "222", "paf07_02.t32", S_IMPL),
    rec(223, "223", "paf07_03.t32", S_IMPL),
    rec(224, "224", "paf07_05.t32", S_IMPL),
    rec(225, "225", "paf07_06.t32", S_IMPL),
    rec(226, "226", "paf07_07.t32", S_IMPL),
    rec(227, "227", "paf07_04.t32", S_IMPL),
    rec(236, "236", "paf08_01.t32", S_IMPL),
    rec(237, "237", "paf08_04.t32", S_IMPL),
    rec(238, "238", "paf08_05.t32", S_IMPL),
    rec(239, "239", "paf08_02.t32", S_IMPL),
    rec(240, "240", "paf08_03.t32", S_IMPL),
    rec(251, "251", "paf09_01.t32", S_IMPL),
    rec(252, "252", "paf09_02.t32", S_IMPL),
    rec(253, "253", "paf09_03.t32", S_IMPL),
    rec(254, "254", "paf09_04.t32", S_IMPL),
    rec(255, "255", "paf09_05.t32", S_IMPL),
    rec(256, "256", "paf09_06.t32", S_IMPL),
    rec(266, "266", "paf10_01.t32", S_IMPL),
    rec(267, "267", "paf10_02.t32", S_DANGLE_MINI),
    rec(268, "268", "paf10_03.t32", S_IMPL),
    rec(269, "269", "paf10_05.t32", S_IMPL),
    rec(281, "281", "paf11_01.t32", S_IMPL),
    rec(282, "282", "paf11_02.t32", S_DANGLE_MINI),
    rec(283, "283", "paf11_03.t32", S_IMPL),
    rec(284, "284", "paf11_04.t32", S_DANGLE_MINI),
    rec(285, "285", "paf11_05.t32", S_DANGLE_MINI),
    rec(286, "286", "paf11_11.t32", S_IMPL),
    rec(287, "287", "paf11_12.t32", S_IMPL),
    rec(288, "288", "paf11_13.t32", S_IMPL),
    rec(289, "289", "paf11_06.t32", S_IMPL),
    rec(290, "290", "paf11_07.t32", S_IMPL),
    rec(291, "291", "paf11_08.t32", S_IMPL),
    rec(311, "311", "paf12_01.t32", S_IMPL),
    rec(312, "312", "paf12_03.t32", S_IMPL),
    rec(313, "313", "paf12_04.t32", S_IMPL),
    rec(314, "314", "paf12_06.t32", S_IMPL),
    rec(315, "315", "paf12_02.t32", S_IMPL),
    rec(316, "316", "paf12_05.t32", S_IMPL),
    rec(331, "331", "paf13_01.t32", S_IMPL),
    rec(332, "332", "paf13_02.t32", S_IMPL),
    rec(334, "334", "paf13_05.t32", S_IMPL),
    rec(335, "335", "paf13_06.t32", S_IMPL),
    rec(336, "336", "paf13_07.t32", S_IMPL),
    rec(337, "337", "paf13_08.t32", S_IMPL),
    rec(338, "338", "paf13_09.t32", S_IMPL),
    rec(339, "339", "paf13_10.t32", S_IMPL),
    rec(351, "351", "paf40_01.t32", S_IMPL),
    rec(352, "352", "paf40_02.t32", S_DANGLE_MINI),
    rec(353, "353", "paf40_03.t32", S_IMPL),
    rec(354, "354", "paf40_04.t32", S_IMPL),
    rec(361, "361", "paf42_01.t32", S_IMPL),
    rec(362, "362", "paf42_02.t32", S_IMPL),
    rec(363, "363", "paf42_03.t32", S_IMPL),
    rec(364, "364", "paf42_04.t32", S_IMPL),
    rec(381, "381", "paf43_01.t32", S_IMPL),
    rec(382, "382", "paf43_02.t32", S_IMPL),
    rec(383, "383", "paf43_03.t32", S_IMPL),
    rec(384, "384", "paf43_04.t32", S_IMPL),
    rec(401, "401", "paf44_01.t32", S_IMPL),
    rec(402, "402", "paf44_02.t32", S_IMPL),
    rec(403, "403", "paf44_03.t32", S_IMPL),
    rec(404, "404", "paf44_04.t32", S_IMPL),
    rec(421, "421", "paf45_01.t32", S_IMPL),
    rec(422, "422", "paf45_02.t32", S_IMPL),
    rec(423, "423", "paf45_03.t32", S_IMPL),
    rec(441, "441", "paf46_01.t32", S_IMPL),
    rec(442, "442", "paf46_02.t32", S_IMPL),
    rec(443, "443", "paf46_03.t32", S_IMPL),
    rec(461, "461", "paf47_01.t32", S_IMPL),
    rec(462, "462", "paf47_02.t32", S_IMPL),
    rec(463, "463", "paf47_03.t32", S_IMPL),
    rec(481, "481", "paf15_01.t32", S_IMPL),
    rec(482, "482", "paf15_02.t32", S_IMPL),
    rec(491, "491", "paf16_01.t32", S_IMPL),
    rec(492, "492", "paf16_02.t32", S_IMPL),
    rec(493, "493", "paf16_03.t32", S_IMPL),
    rec(501, "501", "paf17_01.t32", S_IMPL),
    rec(502, "502", "paf17_02.t32", S_IMPL),
    rec(503, "503", "paf17_03.t32", S_IMPL),
    rec(521, "521", "paf19_01.t32", S_IMPL),
    rec(522, "522", "paf19_02.t32", S_IMPL),
    rec(523, "523", "paf19_03.t32", S_IMPL),
    rec(524, "524", "paf19_04.t32", S_IMPL),
    rec(525, "525", "paf19_05.t32", S_IMPL),
    rec(541, "541", "paf33_01.t32", S_IMPL),
    rec(542, "542", "paf33_02.t32", S_IMPL),
    rec(561, "561", "paf25_01.t32", S_IMPL),
    rec(562, "562", "paf25_02.t32", S_IMPL),
    rec(581, "581", "paf24_01.t32", S_IMPL),
    rec(582, "582", "paf24_02.t32", S_IMPL),
    rec(583, "583", "paf24_03.t32", S_IMPL),
    rec(601, "601", "paf26_01.t32", S_IMPL),
    rec(602, "602", "paf26_02.t32", S_IMPL),
    rec(603, "603", "paf26_03.t32", S_IMPL),
    rec(604, "604", "paf26_04.t32", S_IMPL),
    rec(605, "605", "paf26_05.t32", S_IMPL),
    rec(621, "621", "paf66_01.t32", S_IMPL),
    rec(622, "622", "paf66_02.t32", S_DANGLE_MINI),
    rec(623, "623", "paf66_03.t32", S_IMPL),
    rec(624, "624", "paf66_04.t32", S_IMPL),
    rec(631, "631", "paf64_01.t32", S_IMPL),
    rec(632, "632", "paf64_02.t32", S_IMPL),
    rec(633, "633", "paf64_03.t32", S_DANGLE_MINI),
    rec(634, "634", "paf64_04.t32", S_IMPL),
    rec(641, "641", "paf63_01.t32", S_IMPL),
    rec(642, "642", "paf63_02.t32", S_IMPL),
    rec(645, "645", "paf77_01.t32", S_IMPL),
    rec(651, "651", "paf20_01.t32", S_IMPL),
    rec(652, "652", "paf20_02.t32", S_DANGLE_MINI),
    rec(653, "653", "paf20_03.t32", S_IMPL),
    rec(666, "666", "paf21_01.t32", S_IMPL),
    rec(667, "667", "paf21_02.t32", S_DANGLE_MINI),
    rec(668, "668", "paf21_03.t32", S_IMPL),
    rec(681, "681", "paf22_01.t32", S_IMPL),
    rec(682, "682", "paf22_02.t32", S_DANGLE_MINI),
    rec(683, "683", "paf22_03.t32", S_IMPL),
    rec(696, "696", "paf69_01.t32", S_DANGLE_MINI),
    rec(706, "706", "paf70_01.t32", S_DANGLE_MINI),
    rec(707, "707", "paf70_02.t32", S_DANGLE_MINI),
    rec(716, "716", "paf64_01.t32", S_IMPL),
    rec(720, "720", "paf80_01.t32", S_IMPL),
    rec(721, "721", "paf80_02.t32", S_IMPL),
    rec(722, "722", "paf80_03.t32", S_IMPL),
    rec(723, "723", "paf64_01.t32", S_IMPL),
    rec(724, "724", "paf64_01.t32", S_IMPL),
    rec(725, "725", "paf64_01.t32", S_IMPL),
    rec(726, "726", "paf79_01.t32", S_IMPL),
    rec(727, "727", "paf64_01.t32", S_IMPL),
    rec(728, "728", "paf64_01.t32", S_IMPL),
    rec(729, "729", "paf64_01.t32", S_IMPL),
    rec(730, "730", "paf78_01.t32", S_IMPL),
    rec(731, "731", ".t32", S_TRUNC_MINI),
    rec(732, "732", ".t32", S_TRUNC_MINI),
    rec(733, "733", ".t32", S_TRUNC_MINI),
    rec(740, "740", "paf74_01.t32", S_DANGLE_MINI),
    rec(741, "741", "paf74_01.t32", S_DANGLE_MINI),
    rec(750, "750", "paf75_01.t32", S_DANGLE_MINI),
    rec(751, "751", "paf76_01.t32", S_DANGLE_MINI),
];

/// 两段（顺序固定，测试按这个顺序报错）。
pub const COVERAGE: [SectionCoverage; 2] = [
    SectionCoverage {
        name: "FACE",
        path: "dat\\gadat031.pak+",
        records: FACE_RECORDS,
    },
    SectionCoverage {
        name: "MINIFACE",
        path: "dat\\gadat031.pak+",
        records: MINIFACE_RECORDS,
    },
];

/// 真正消费这两段的源码（审计用：标 `Implemented` 必须有读者）。
///
/// `desktop` 是 binary crate（没有 `lib.rs`），集成测试**不能**调 `crate::modes::adv::*`，
/// 所以这里按源码文本核对，而不是按函数调用。
const FACE_RS: &str = include_str!("../src/modes/adv/face.rs");
const PORTRAIT_RS: &str = include_str!("../src/modes/adv/portrait.rs");

// ---------------------------------------------------------------------------
// 实测常量（与真实数据核对；不一致就红）
// ---------------------------------------------------------------------------

/// `FACE` 段记录数（含 `PATH`）。
pub const FACE_RECORD_COUNT: usize = 287;
/// `MINIFACE` 段记录数（含 `PATH`）。
pub const MINIFACE_RECORD_COUNT: usize = 304;

/// `FACE` 数字键数。
pub const FACE_KEY_COUNT: usize = 286;
/// `MINIFACE` 数字键数。
pub const MINIFACE_KEY_COUNT: usize = 303;

/// `FACE` 段内、容器里**能命中**的条目数。
pub const FACE_REACHABLE: usize = 254;
/// `MINIFACE` 段内、容器里**能命中**的条目数。
pub const MINIFACE_REACHABLE: usize = 282;

/// `gadat031.pak` 的索引条目数（两段可达 hash 的并集，实测相等）。
pub const PACK_ENTRY_COUNT: usize = 511;

/// `FACE` 键的范围与空洞形态（**不是 `0..N` 连续**）。
pub const FACE_KEY_MIN: u32 = 1;
/// 同上：最大键。
pub const FACE_KEY_MAX: u32 = 453;
/// 该范围内的空洞个数（原版就没用的编号）。
pub const FACE_KEY_HOLES: usize = 167;
/// 空洞压缩成连续区间后的区间数。
pub const FACE_HOLE_RUNS: usize = 36;

/// `MINIFACE` 键的最小值。
pub const MINIFACE_KEY_MIN: u32 = 1;
/// `MINIFACE` 键的最大值。
pub const MINIFACE_KEY_MAX: u32 = 751;
/// 同上：空洞个数。
pub const MINIFACE_KEY_HOLES: usize = 448;
/// 同上：空洞区间数。
pub const MINIFACE_HOLE_RUNS: usize = 47;

/// 在两段里**都存在**的数字键个数（编号各自独立，值全不相同）。
pub const KEYS_IN_BOTH_SECTIONS: usize = 196;

/// `FACE` 实测悬空号（表里有、`gadat031` 里没有）。
pub const FACE_DANGLING_IDS: [u32; 32] = [
    2, 3, 4, 48, 49, 112, 114, 119, 154, 159, 164, 262, 272, 274, 275, 279, 298, 356, 357, 361,
    362, 363, 372, 378, 410, 411, 412, 420, 421, 425, 430, 435,
];

/// `MINIFACE` 实测悬空号。
pub const MINIFACE_DANGLING_IDS: [u32; 21] = [
    108, 267, 282, 284, 285, 352, 622, 633, 652, 667, 682, 696, 706, 707, 731, 732, 733, 740, 741,
    750, 751,
];

/// 值残缺成 `".t32"` 的 `MINIFACE` 号（文件名丢了，只剩扩展名）。
pub const MINIFACE_TRUNCATED_IDS: [u32; 3] = [731, 732, 733];

// ---------------------------------------------------------------------------
// 真实数据访问（独立于被测模块，不依赖 `crate::`）
// ---------------------------------------------------------------------------

/// `Face.tbl` 的原始字节。
///
/// 复刻 `Assets::open_default` 的做法：容器 `0..=200` 依次打开、按 hash 找。
/// 不写死「在 `gadat000` 里」—— 那是安装布局，不是表格式。
fn real_face_table_bytes() -> Option<Vec<u8>> {
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return None;
    }
    let hash = nametable::filehash("face.tbl");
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

/// 解析好的真实 `Face.tbl`；没有资源目录时返回 `None`（测试跳过）。
fn real_table() -> Option<Vec<u8>> {
    real_face_table_bytes()
}

/// 真实表里某一段的 `(键 → 值)`。
///
/// 返回 `None` 表示资源不可用或解析失败 —— 调用方一律 `else { return }`。
fn real_section(bytes: &[u8], section: &str) -> Option<Vec<(String, String)>> {
    let tbl = fmt_tbl::Iidx::parse(bytes).ok()?;
    let mut out = Vec::new();
    for e in tbl.entries_in(section) {
        let Some(name) = e.name else {
            continue;
        };
        out.push((name.to_string(), e.value_latin1()));
    }
    Some(out)
}

/// 从 `PATH` 值里取出容器号（形如 `dat\gadat031.pak+` 时得到 `31`）。
///
/// 这是**从表里读**容器号，不是硬编码 31：变种换了容器号，这里跟着变。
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

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

/// ★ **核心测试**：真实表里的每一条记录都登记过，登记表里也没有多余条目。
///
/// 这是「全表审计」的立足点：拿**运行期解析出来的真实表**和静态登记表比对。
/// 变种多一条/少一条/改了值，这里先红，而且报错直接给出差集。
#[test]
fn every_record_in_the_table_is_registered() {
    let Some(bytes) = real_table() else {
        // 没有资源目录：只验证登记表自身的内部一致性（见下一条测试）。
        return;
    };
    for cov in &COVERAGE {
        let real = real_section(&bytes, cov.name)
            .unwrap_or_else(|| panic!("真实表里没有 {} 段", cov.name));
        let real_named = real.len();
        assert_eq!(
            real_named,
            cov.records.len(),
            "{} 段真实有 {real_named} 条记录，登记表 {} 条",
            cov.name,
            cov.records.len()
        );

        // 逐条比对：登记表里每一条都必须在真实表里**同名同值**。
        let real_map: std::collections::BTreeMap<&str, &str> =
            real.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        for r in cov.records {
            let got = real_map.get(r.name).unwrap_or_else(|| {
                panic!(
                    "{} 段登记了 {}，但真实表里没有这个键 —— 登记是过期的，或者它属于别的段",
                    cov.name, r.name
                )
            });
            assert_eq!(
                *got, r.value,
                "{} 段的 {}：登记值 {:?} 与真实值 {:?} 不一致",
                cov.name, r.name, r.value, got
            );
        }

        // 反向：真实表里有的键，登记表不能漏（上面的数量相等 + 上面这条
        // 已证明「登记 ⊆ 真实」，数量又相等 ⇒ 集合相等。这里再显式算一次差集，
        // 为了报错更好读：漏掉的具体是哪些号。
        let registered: BTreeSet<&str> = cov.records.iter().map(|r| r.name).collect();
        let missing: Vec<&str> = real_map
            .keys()
            .filter(|k| !registered.contains(**k))
            .copied()
            .collect();
        assert!(
            missing.is_empty(),
            "{} 段有 {} 条记录**没被登记**（这正是本审计要防的漏项）：{:?}",
            cov.name,
            missing.len(),
            missing
        );
    }
}

/// 登记表自身：条数、键唯一、值形态、数字键的补零往返都对。
///
/// 没有资源目录时这是唯一能跑的覆盖测试，所以它不依赖真实数据。
#[test]
fn coverage_table_is_internally_consistent() {
    assert_eq!(COVERAGE.len(), 2, "`Face.tbl` 实测恰好两个段");
    assert_eq!(
        COVERAGE[0].records.len(),
        FACE_RECORD_COUNT,
        "FACE 段登记 {} 条，实测应为 {FACE_RECORD_COUNT}",
        COVERAGE[0].records.len()
    );
    assert_eq!(
        COVERAGE[1].records.len(),
        MINIFACE_RECORD_COUNT,
        "MINIFACE 段登记 {} 条，实测应为 {MINIFACE_RECORD_COUNT}",
        COVERAGE[1].records.len()
    );

    for (cov, want_keys) in [
        (&COVERAGE[0], FACE_KEY_COUNT),
        (&COVERAGE[1], MINIFACE_KEY_COUNT),
    ] {
        // `PATH` 恰好一条
        let paths: Vec<&Record> = cov.records.iter().filter(|r| r.id == u32::MAX).collect();
        assert_eq!(paths.len(), 1, "{} 段应恰好登记 1 条 PATH", cov.name);
        assert_eq!(paths[0].name, "PATH");
        assert_eq!(paths[0].value, cov.path, "{} 段的 PATH 值", cov.name);

        // 数字键数
        let nums: Vec<u32> = cov
            .records
            .iter()
            .filter(|r| r.id != u32::MAX)
            .map(|r| r.id)
            .collect();
        assert_eq!(nums.len(), want_keys, "{} 段数字键数", cov.name);

        // 键唯一
        let uniq: BTreeSet<u32> = nums.iter().copied().collect();
        assert_eq!(uniq.len(), nums.len(), "{} 段有重复的数字键", cov.name);

        // 键名 == 补零后的键（`lookup` / `lookup_face` 都用 `format!("{id:03}")` 查）
        for r in cov.records.iter().filter(|r| r.id != u32::MAX) {
            assert_eq!(
                r.name,
                format!("{:03}", r.id),
                "{} 段的键 {} 名字应为三位补零（查表用 %03d 补回来）",
                cov.name,
                r.id
            );
        }

        // 值形态：要么是 `名字.t32`，要么是已知残缺值 `\".t32\"`
        for r in cov.records.iter().filter(|r| r.id != u32::MAX) {
            let ok = r.value.ends_with(".t32");
            assert!(
                ok,
                "{} 段 {} 的值 {:?} 不是 .t32 —— 形态变了要看清楚",
                cov.name, r.name, r.value
            );
        }
    }
}

/// ★ **核心前提**：两段的 `PATH` **逐字节相同**，且确实指向同一个容器。
///
/// # 为什么这条是本文件的中心
///
/// `face.rs` 的 `FaceTable` 只有**一个** `prefix` 字段（大小头像共用一个包），
/// 它在 `parse` 里显式校验两段前缀一致；`portrait.rs` 的三槽立绘也直接用这个前缀。
/// 这条前提如果错了，症状是「头像或立绘整体取不到」—— 而 `Bg.tbl` 就是这么
/// 出过 218 张背景全黑的。
///
/// 本测试**不引用** `face.rs` 的结论：它自己解析真实表、自己逐字节比较。
#[test]
fn both_sections_share_a_byte_identical_prefix() {
    let Some(bytes) = real_table() else {
        return;
    };
    let tbl = fmt_tbl::Iidx::parse(&bytes).expect("Face.tbl 应是合法 IIDX");

    let path_of = |section: &str| -> Vec<u8> {
        tbl.entries_in(section)
            .find(|e| e.name == Some("PATH"))
            .unwrap_or_else(|| panic!("{section} 段没有 PATH（没有它就无法定位容器）"))
            .value
            .to_vec()
    };
    let face = path_of("FACE");
    let mini = path_of("MINIFACE");

    assert_eq!(
        face,
        mini,
        "★ face.rs 的核心假设是「两段共用同一个 PATH」。实测不符：\n\
         FACE     = {:?}\n\
         MINIFACE = {:?}\n\
         ⇒ 大立绘与小头像**不在同一个包**，FaceTable 的单 prefix 设计必须改成段级前缀。\
         这是真 bug，不是文档问题。",
        String::from_utf8_lossy(&face),
        String::from_utf8_lossy(&mini)
    );

    // 与登记表里的字面量也一致（防止登记表与真实表各自漂移）
    let as_str = String::from_utf8_lossy(&face).to_string();
    assert_eq!(as_str, COVERAGE[0].path, "FACE 段 PATH 与登记表不一致");
    assert_eq!(as_str, COVERAGE[1].path, "MINIFACE 段 PATH 与登记表不一致");

    // 形态：必须是「dat\gadatNNN.pak+」这种容器前缀，且两段解析出**同一个**容器号
    let face_pak = pak_id_from_path(&as_str).expect("PATH 应能解析出容器号");
    let mini_pak = pak_id_from_path(COVERAGE[1].path).expect("同上");
    assert_eq!(face_pak, mini_pak, "两段的容器号也相同（同一个 pak）");
    assert!(
        as_str.starts_with("dat") && as_str.ends_with("pak+"),
        "PATH 形态应是 `dat\\gadatNNN.pak+`（容器前缀），实际 {as_str:?}"
    );

    // 两段真的都从同一个容器里取得到东西（不是「前缀相同但容器是空的」）
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return;
    }
    let arch = fmt_hub::HubArchive::open(&dir, face_pak).expect("PATH 指向的容器应能打开");
    assert!(
        !arch.entries().is_empty(),
        "容器 {face_pak:03} 是空的 —— 前缀相同但取不到任何资源"
    );
}

/// ★ **大立绘与小头像确实同包**：两段可达条目**划分**该容器的全部索引。
///
/// 比「前缀字符串相同」更强：
///
/// * `FACE` 可达去重 **239** 个 hash、
///   `MINIFACE` **272** 个；
/// * 两者**交集为空**（一张图不会同时是大立绘和小头像）；
/// * 并集 == `gadat031.pak` 全部 **511** 条索引。
///
/// 这条同时钉住三件事：同包（分工成立）、无重叠（不会画错图）、
/// 无第三条来路（包里的资源全都从这张表来）。
#[test]
fn both_sections_partition_the_shared_pack() {
    // 真实表本身不用，但必须先确认资源目录可用（否则下面的容器断言没有意义）
    if real_table().is_none() {
        return;
    }
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return;
    }
    let pak = pak_id_from_path(COVERAGE[0].path).expect("FACE 段 PATH 应能解析出容器号");
    assert_eq!(
        pak_id_from_path(COVERAGE[1].path),
        Some(pak),
        "两段必须指向同一个容器（大立绘与小头像同包）"
    );
    let arch = fmt_hub::HubArchive::open(&dir, pak).expect("容器应能打开");
    let in_pack: BTreeSet<u32> = arch.entries().iter().map(|e| e.hash).collect();

    let mut face_hits = BTreeSet::new();
    let mut mini_hits = BTreeSet::new();
    for (cov, sink) in [
        (&COVERAGE[0], &mut face_hits),
        (&COVERAGE[1], &mut mini_hits),
    ] {
        for r in cov.records.iter().filter(|r| r.id != u32::MAX) {
            let h = nametable::filehash(r.value);
            if in_pack.contains(&h) {
                sink.insert(h);
            }
        }
    }

    // 交集为空：同一张图不会既是大立绘又是小头像
    let both: Vec<u32> = face_hits.intersection(&mini_hits).copied().collect();
    assert!(
        both.is_empty(),
        "★ 有 {} 个 hash 同时出现在两段（大立绘与小头像共用同一张图？）：{both:?}",
        both.len()
    );

    // 并集 == 容器全部条目：包里没有第三条来路
    let union: BTreeSet<u32> = face_hits.union(&mini_hits).copied().collect();
    let extra: Vec<u32> = in_pack.difference(&union).copied().collect();
    assert!(
        extra.is_empty(),
        "★ 容器里还有 {} 条资源**不被两段任何键引用**（表外的资源，来路不明）：{extra:?}",
        extra.len()
    );
    assert_eq!(
        union.len(),
        in_pack.len(),
        "两段可达 hash 的并集 {} != 容器条目数 {}",
        union.len(),
        in_pack.len()
    );

    // 与实测常量核对
    assert_eq!(in_pack.len(), PACK_ENTRY_COUNT, "容器条目数");
    assert_eq!(face_hits.len(), 239, "FACE 可达去重 hash 数");
    assert_eq!(mini_hits.len(), 272, "MINIFACE 可达去重 hash 数");
}

/// **数字键是稀疏的**：既有空洞、也不是 `0..N` 连续 —— 这是本审计的实质产出。
///
/// # 为什么必须钉住「不连续」
///
/// 遍历靠「从 1 递增直到查不到」会在第一个空洞停下，**只测了十几条却绿着**。
/// `face.rs` 的 `miniface_ids()` 就是为这件事加的；本测试从真实键集出发，
/// 断言空洞的**确切数量**与**确切区间数**。
///
/// 空洞不是删除造成的：段由美术资源命名决定编号，天然成块（`002..014` 一段，
/// `021..030` 一段，中间空一截）。
#[test]
fn numeric_keys_are_sparse_not_contiguous() {
    // 登记表侧：空洞是**静态数据**，没有资源目录也能验
    for (cov, (lo, hi, holes, runs)) in [
        (
            &COVERAGE[0],
            (FACE_KEY_MIN, FACE_KEY_MAX, FACE_KEY_HOLES, FACE_HOLE_RUNS),
        ),
        (
            &COVERAGE[1],
            (
                MINIFACE_KEY_MIN,
                MINIFACE_KEY_MAX,
                MINIFACE_KEY_HOLES,
                MINIFACE_HOLE_RUNS,
            ),
        ),
    ] {
        let ids: BTreeSet<u32> = cov
            .records
            .iter()
            .filter(|r| r.id != u32::MAX)
            .map(|r| r.id)
            .collect();
        assert_eq!(
            *ids.iter().next().expect("非空"),
            lo,
            "{} 段最小键",
            cov.name
        );
        assert_eq!(
            *ids.iter().next_back().expect("非空"),
            hi,
            "{} 段最大键",
            cov.name
        );

        // `000` 不是键：0 = 「不显示 / 空槽」，是**合法编码**，不是数据缺失
        assert!(
            !ids.contains(&0),
            "{} 段不该有 000（0 是「不显示」的编码）",
            cov.name
        );
        assert_eq!(lo, 1, "{} 段的键从 001 起", cov.name);

        // 空洞数与区间数
        let missing: Vec<u32> = (lo..=hi).filter(|n| !ids.contains(n)).collect();
        assert_eq!(missing.len(), holes, "{} 段的空洞个数", cov.name);
        assert_eq!(
            count_runs(&missing),
            runs,
            "{} 段的空洞区间数（空洞成块，不是散点）",
            cov.name
        );

        // 明确「不连续」：否则上面那些断言在连续序列上也成立，就没有区分力
        assert!(
            !missing.is_empty(),
            "{} 段的键是连续的话，本测试的「稀疏」前提就不成立，要重写",
            cov.name
        );
        assert!(
            ids.len() < (hi - lo + 1) as usize,
            "{} 段键数 {} 应小于范围长度 {}",
            cov.name,
            ids.len(),
            hi - lo + 1
        );
    }

    // 真实表侧：空洞必须与真实键集算出的一致（变种改了编号这里红）
    let Some(bytes) = real_table() else {
        return;
    };
    for (cov, (lo, hi)) in [
        (&COVERAGE[0], (FACE_KEY_MIN, FACE_KEY_MAX)),
        (&COVERAGE[1], (MINIFACE_KEY_MIN, MINIFACE_KEY_MAX)),
    ] {
        let real = real_section(&bytes, cov.name).expect("段应存在");
        let nums: BTreeSet<u32> = real
            .iter()
            .filter_map(|(k, _)| k.parse::<u32>().ok())
            .collect();
        assert_eq!(
            nums.len(),
            real.len() - 1,
            "{} 段除 PATH 外应全是数字键",
            cov.name
        );
        assert_eq!(
            *nums.iter().next().expect("非空"),
            lo,
            "{} 段真实最小键",
            cov.name
        );
        assert_eq!(
            *nums.iter().next_back().expect("非空"),
            hi,
            "{} 段真实最大键",
            cov.name
        );
        let missing: Vec<u32> = (lo..=hi).filter(|n| !nums.contains(n)).collect();
        let registered_gaps: Vec<u32> = (lo..=hi)
            .filter(|n| !cov.records.iter().any(|r| r.id == *n))
            .collect();
        assert_eq!(
            missing, registered_gaps,
            "{} 段真实空洞与登记表空洞不一致",
            cov.name
        );
    }
}

/// 同一个数字在两段里**指向不同的图**（编号是各自独立的命名空间）。
///
/// # 这条防什么
///
/// 合并成一张 `id → 文件名` 映射的写法不会报错，只会**安静地画错图**：
/// 大立绘要求 376×480，拿到的却是 102×120 的小头像。
///
/// 实测 **196** 个键在两段都存在，**值全部不同**。
#[test]
fn same_number_means_different_images_in_the_two_sections() {
    let face: std::collections::BTreeMap<u32, &str> = COVERAGE[0]
        .records
        .iter()
        .filter(|r| r.id != u32::MAX)
        .map(|r| (r.id, r.value))
        .collect();
    let mini: std::collections::BTreeMap<u32, &str> = COVERAGE[1]
        .records
        .iter()
        .filter(|r| r.id != u32::MAX)
        .map(|r| (r.id, r.value))
        .collect();

    let shared: Vec<u32> = face
        .keys()
        .filter(|k| mini.contains_key(k))
        .copied()
        .collect();
    assert_eq!(shared.len(), KEYS_IN_BOTH_SECTIONS, "两段共有的数字键个数");

    let same: Vec<(u32, &str, &str)> = shared
        .iter()
        .filter(|k| face[k] == mini[k])
        .map(|k| (*k, face[k], mini[k]))
        .collect();
    assert!(
        same.is_empty(),
        "★ 有 {} 个键在两段里值相同 —— 两段不是独立编号了？取前 5 个看：{:?}",
        same.len(),
        &same[..same.len().min(5)]
    );

    // 抽样：用最小那个键把差异演示出来（报错时一眼看懂）
    let first = *shared.first().expect("实测两段有共有键");
    assert_ne!(
        face[&first], mini[&first],
        "同一个号 {first:03} 在两段必须指向不同的资源"
    );
    assert!(
        face[&first].to_ascii_lowercase().starts_with("pjf") || face[&first].starts_with("Pjf"),
        "FACE 的值应是大立绘族（pjf*.t32），实际 {:?}",
        face[&first]
    );
    assert!(
        mini[&first].starts_with("paf"),
        "MINIFACE 的值应是小头像族（paf*.t32），实际 {:?}",
        mini[&first]
    );
}

/// **每个键都要在容器里找到真实载荷**，找不到的必须正好是已登记的悬空号。
///
/// 这是「表 → 容器」这条链的逐条核对（不是抽样）：
/// 可达到 254+282 条，悬空 32+21 条，二者之和 == 键数。
///
/// 悬空不是实现缺陷，是**原版数据缺条目**：`portrait.rs` / `face.rs` 都按
/// 「可安静降级」处理（`is_expected_absence()`），本测试要求它正好是这些号、
/// 不多不少 —— 变种多补一条贴图进来，这条会红，提醒把它改成可达。
#[test]
fn every_key_resolves_to_a_real_payload_or_is_a_known_dangling_id() {
    // 真实表不用（登记表已逐条登记过），但资源目录必须可用
    if real_table().is_none() {
        return;
    }
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return;
    }
    let pak = pak_id_from_path(COVERAGE[0].path).expect("前缀应能解析出容器号");
    let arch = fmt_hub::HubArchive::open(&dir, pak).expect("容器应能打开");

    let expected_dangling = [
        (&COVERAGE[0], FACE_DANGLING_IDS.as_slice(), FACE_REACHABLE),
        (
            &COVERAGE[1],
            MINIFACE_DANGLING_IDS.as_slice(),
            MINIFACE_REACHABLE,
        ),
    ];
    for (cov, dangling, want_reachable) in expected_dangling {
        let mut reachable = 0usize;
        let mut missing = Vec::new();
        for r in cov.records.iter().filter(|r| r.id != u32::MAX) {
            match arch.find_by_hash(nametable::filehash(r.value)) {
                Some(entry) => {
                    reachable += 1;
                    // 真有载荷：读出来、认得出版头、且是 32bpp 的 T32
                    let payload = arch
                        .read_all(entry)
                        .unwrap_or_else(|e| panic!("{} {} 读取失败：{e}", cov.name, r.name));
                    let kind = fmt_image::sniff(&payload).unwrap_or_else(|| {
                        panic!("{} {}（{}）不是已知贴图", cov.name, r.name, r.value)
                    });
                    assert_eq!(
                        kind.label(),
                        "T32",
                        "{} {}（{}）应是 T32（32bpp 直通 alpha）",
                        cov.name,
                        r.name,
                        r.value
                    );
                }
                None => missing.push(r.id),
            }
        }
        assert_eq!(reachable, want_reachable, "{} 段可达条目数", cov.name);
        assert_eq!(
            missing, dangling,
            "{} 段的悬空号与实测不符（变种可能补了/删了贴图）",
            cov.name
        );
        assert_eq!(
            reachable + missing.len(),
            cov.records.len() - 1,
            "{} 段：可达 + 悬空 必须等于数字键数",
            cov.name
        );
    }
}

/// 8 条大写开头的 `FACE` 值：**大小写不敏感地**命中同一条索引。
///
/// `001..005,007..009` 的值写作 `Pjf01_01.t32`。这不是笔误，也不用在代码里
/// 做大小写归一化 —— `nametable::filehash` 本身就是小写化的。
/// 本测试钉住这条，免得以后有人为了「统一风格」改表或加一层 `to_lowercase()`。
#[test]
fn uppercase_face_names_hash_to_the_same_entry() {
    let upper: Vec<&Record> = COVERAGE[0]
        .records
        .iter()
        .filter(|r| r.id != u32::MAX && r.value.chars().any(|c| c.is_ascii_uppercase()))
        .collect();
    assert_eq!(
        upper.len(),
        8,
        "实测 FACE 段有 8 条大写开头（Pjf01_*），实际 {}",
        upper.len()
    );
    for r in upper {
        assert_eq!(
            nametable::filehash(r.value),
            nametable::filehash(&r.value.to_ascii_lowercase()),
            "{} 的值 {:?} 大小写不同应得到同一 hash（容器索引不分大小写）",
            r.name,
            r.value
        );
    }

    // 有资源目录时：这些大写名字确实能取到字节（不是「hash 相同但库里没有」）
    let dir = fmt_hub::data_dir();
    if !dir.is_dir() {
        return;
    }
    let pak = pak_id_from_path(COVERAGE[0].path).expect("前缀应能解析出容器号");
    let Ok(arch) = fmt_hub::HubArchive::open(&dir, pak) else {
        return;
    };
    let mut hit = 0;
    for r in COVERAGE[0]
        .records
        .iter()
        .filter(|r| r.id != u32::MAX && r.value.starts_with('P'))
    {
        if let Some(e) = arch.find_by_hash(nametable::filehash(r.value)) {
            assert!(!arch.read_all(e).expect("应能读出").is_empty());
            hit += 1;
        }
    }
    assert!(
        hit > 0,
        "大写名字至少要有几条真的在容器里（实测 5 条可达、3 条悬空）"
    );
}

/// 标 `Implemented` 的，代码里必须真有读它的路径；标 `Unimplemented` 的必须写清原因。
///
/// # 为什么标 `Implemented` 要查源码文本
///
/// `desktop` 没有 `lib.rs`，集成测试调不到 `crate::modes::adv::*`。所以用
/// 「段名字符串有没有出现在消费者源码里」作为间接证据 —— 与 `adv_table_audit.rs`
/// 用 `include_str!` 查 `WINDOW_KEYS` 是同一手法。
///
/// 真正的验收还是要跑起来看画面；这条能把「完全没人管」变成「测试变红」。
#[test]
fn statuses_are_honest() {
    // `FACE` 段的消费者是 `portrait.rs`，`MINIFACE` 段是 `face.rs`
    // 两个段名都出现在 `face.rs` 里 —— 因为 `FaceTable::parse` 是**两段都解析**的
    // （`FACE_SECTION` / `MINIFACE_SECTION` 两个常量），`portrait.rs` 再经
    // `lookup_face` 取用 FACE 段。这个「解析在一处、消费在两处」的分工要钉住：
    // 谁把 FACE 段的解析挪走，这条先红。
    for section in ["FACE", "MINIFACE"] {
        let quoted = format!("\"{section}\"");
        assert!(
            FACE_RS.contains(&quoted),
"`FaceTable::parse` 是两段都解析的，所以 {} 这个段名字面量必须出现在 face.rs；现在找不到 —— 要么解析被挪走了（那要把这条测试的目的改掉），要么段名改了（那 Face.tbl 的形态变了）",
            quoted
        );
    }

    // 消费端：FACE 段由 `portrait.rs` 的 `lookup_face` 取，MINIFACE 段由
    // `face.rs` 的 `lookup` 取。两者都不能是空壳。
    assert!(
        PORTRAIT_RS.contains("lookup_face"),
        "FACE 段的消费者应是 portrait.rs 的 lookup_face —— 找不到说明分工变了"
    );
    assert!(
        FACE_RS.contains("lookup_face"),
        "face.rs 也会用 lookup_face（两段的解析与查找都在那里），这条一并钉住"
    );
    assert!(
        FACE_RS.contains("table.lookup(face_id)"),
        "MINIFACE 段的消费者应是 face.rs 的 table.lookup(face_id)"
    );

    let mut implied = 0usize;
    let mut load = 0usize;
    let mut unim = 0usize;
    for cov in &COVERAGE {
        let dangling: &[u32] = match cov.name {
            "FACE" => &FACE_DANGLING_IDS,
            "MINIFACE" => &MINIFACE_DANGLING_IDS,
            other => panic!("未预期的段 {other}"),
        };
        for r in cov.records {
            match r.status {
                Status::Implemented => {
                    implied += 1;
                    // `PATH` 例外：它不是图，不参与悬空判断
                    if r.id == u32::MAX {
                        continue;
                    }
                    assert!(
                        !dangling.contains(&r.id),
                        "{} {}（{}）标成 Implemented，但它是实测悬空号 —— \
                         说明查得到才能标已实现",
                        cov.name,
                        r.name,
                        r.value
                    );
                }
                Status::Loaded => load += 1,
                Status::Unimplemented(reason) => {
                    unim += 1;
                    assert!(
                        reason.len() >= 30,
                        "{} {} 标成 Unimplemented，但原因只有 {} 个字。\
                         写清「原版是什么 + 为什么没做 + 卡在哪」",
                        cov.name,
                        r.name,
                        reason.len()
                    );
                    if r.id != u32::MAX {
                        assert!(
                            dangling.contains(&r.id),
                            "{} {} 标成 Unimplemented，但它其实**可达** —— \
                             可达的条目应当画得出来，不能拿「未实现」盖住",
                            cov.name,
                            r.name
                        );
                    }
                }
            }
        }
    }

    // 实测分布：可达的全部 Implemented，悬空的全部 Unimplemented，没有 Loaded
    assert_eq!(
        implied,
        FACE_REACHABLE + MINIFACE_REACHABLE + 2,
        "已实现 = 两段可达条目 {} + 两条 PATH",
        FACE_REACHABLE + MINIFACE_REACHABLE
    );
    assert_eq!(
        unim,
        FACE_DANGLING_IDS.len() + MINIFACE_DANGLING_IDS.len(),
        "未实现 = 两段悬空条目"
    );
    assert_eq!(load, 0, "本表没有「读了但不知道用在哪」的条目");
}

/// 值残缺的三条（731/732/733）必须**单独**标出来，不能混进普通悬空。
///
/// 它们的值是 `".t32"` —— 文件名丢了，只剩扩展名。`face.rs` 用
/// `name.starts_with('.')` 提前拦掉，不去容器里空撞一次。
/// 这类残缺值是「只按 hash 查得到与否判断」发现不了的，所以要有专门断言。
#[test]
fn truncated_miniface_values_are_called_out() {
    let mini: std::collections::BTreeMap<u32, &Record> = COVERAGE[1]
        .records
        .iter()
        .filter(|r| r.id != u32::MAX)
        .map(|r| (r.id, r))
        .collect();

    assert_eq!(MINIFACE_TRUNCATED_IDS.len(), 3, "实测 731/732/733 三条");
    for id in MINIFACE_TRUNCATED_IDS {
        let r = mini
            .get(&id)
            .unwrap_or_else(|| panic!("MINIFACE {id} 应已登记"));
        assert_eq!(r.value, ".t32", "MINIFACE {id} 的残缺值");
        assert!(
            matches!(r.status, Status::Unimplemented(_)),
            "MINIFACE {id} 的值残缺，不能标成 {:?}",
            r.status
        );
        // 悬空号里也要有它（残缺值的 hash 当然不存在）
        assert!(
            MINIFACE_DANGLING_IDS.contains(&id),
            "MINIFACE {id} 的值残缺 ⇒ hash 必然不在容器里，应同时出现在悬空号列表"
        );
    }

    // 除这三条外，两段的值都必须是完整文件名（防止别处也悄悄残缺）
    for cov in &COVERAGE {
        for r in cov.records.iter().filter(|r| r.id != u32::MAX) {
            if r.value.starts_with('.') {
                assert_eq!(cov.name, "MINIFACE", "残缺值只出现在 MINIFACE 段");
                assert!(
                    MINIFACE_TRUNCATED_IDS.contains(&r.id),
                    "{} {} 的值 {:?} 也残缺了 —— 新出现的残缺值要登记到 MINIFACE_TRUNCATED_IDS",
                    cov.name,
                    r.name,
                    r.value
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 辅助
// ---------------------------------------------------------------------------

/// 把递增序列压缩成连续区间个数（用于断言「空洞成块，不是散点」）。
fn count_runs(xs: &[u32]) -> usize {
    let mut runs = 0usize;
    let mut prev: Option<u32> = None;
    for &x in xs {
        // 不写 `is_none_or`：那要 Rust 1.82，而本工作区的 MSRV 是 1.75。
        // 也不写 `map_or`：新版 clippy 会反过来建议 `is_none_or`。
        // 「前一个不是 x-1」用 `!=` 直接表达，两种 lint 都不触发。
        if prev != Some(x.wrapping_sub(1)) {
            runs += 1;
        }
        prev = Some(x);
    }
    runs
}

/// 打印覆盖摘要（`cargo test -- --nocapture` 可见）。
#[test]
fn print_coverage_summary() {
    let total: usize = COVERAGE.iter().map(|c| c.records.len()).sum();
    let impl_n = COVERAGE
        .iter()
        .flat_map(|c| c.records)
        .filter(|r| r.status == Status::Implemented)
        .count();
    let unim = COVERAGE
        .iter()
        .flat_map(|c| c.records)
        .filter(|r| matches!(r.status, Status::Unimplemented(_)))
        .count();

    println!("\n=== Face.tbl 覆盖情况（{total} 条记录）===");
    println!("已实现 {impl_n} / 未实现（数据缺失）{unim}");
    for cov in &COVERAGE {
        println!(
            "\n[{}] {} 条  PATH={}",
            cov.name,
            cov.records.len(),
            cov.path
        );
    }
    println!("\n两段 PATH 逐字节相同: dat\\gadat031.pak+");
    println!(
"FACE    : {} 键，键范围 {FACE_KEY_MIN}..{FACE_KEY_MAX}，空洞 {FACE_KEY_HOLES} 个（{FACE_HOLE_RUNS} 段区间），可达 {FACE_REACHABLE}",
        COVERAGE[0].records.len() - 1
    );
    println!(
"MINIFACE: {} 键，键范围 {MINIFACE_KEY_MIN}..{MINIFACE_KEY_MAX}，空洞 {MINIFACE_KEY_HOLES} 个（{MINIFACE_HOLE_RUNS} 段区间），可达 {MINIFACE_REACHABLE}",
        COVERAGE[1].records.len() - 1
    );
    println!(
"两段共有的数字键 {KEYS_IN_BOTH_SECTIONS} 个（值全不相同）；两段可达 hash 互斥、并集 == gadat031 全部 {PACK_ENTRY_COUNT} 条"
    );
    println!(
        "\n悬空 FACE ({}): {:?}",
        FACE_DANGLING_IDS.len(),
        FACE_DANGLING_IDS
    );
    println!(
        "悬空 MINIFACE ({}): {:?}",
        MINIFACE_DANGLING_IDS.len(),
        MINIFACE_DANGLING_IDS
    );
    println!(
        "残缺值 MINIFACE: {:?}（值只剩 \".t32\"）",
        MINIFACE_TRUNCATED_IDS
    );
}
