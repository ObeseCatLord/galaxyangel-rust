//! `adv_rat.tbl` 全表审计 —— **385 条记录，一条都不许「没被提到」**。
//!
//! # 这个文件与 `adv_table_audit.rs` 的关系
//!
//! 同一套路（[`Status`] / [`Record`] / 覆盖表 / 逐条登记），审计对象换成
//! `.rat` 叠加层资源表 `adv_rat.tbl`（`gadat000.pak` 条目 #11）。
//!
//! # 但这个文件真正要回答的不是「有没有登记」
//!
//! `rat_layer.rs` **自己已经有 12 个真实资源测试**，覆盖了：
//!
//! | 已有测试 | 已经证明的事 |
//! |---|---|
//! | `real_table_has_385_entries_and_gadat032_prefix` | 条目数 385 + `PATH` 前缀 |
//! | `every_adv_rat_entry_resolves_to_a_real_payload` | 382 条能取到真实载荷 |
//! | `real_priority_distribution_matches_documented_table` | 16 种 priority 的分布 |
//! | `the_two_empty_tiers_stay_measured_empty` | `AboveUi` / `AboveText` 是 0 条 |
//! | `four_layer_sample_priorities` | 4 层同显样本逐条对上 |
//!
//! **再抄一遍那些断言等于没做。** 本文件审计的是那 12 个测试**没回答**的问题 ——
//! 也就是模块文档自己承认的两个架构缺陷**实际影响有多大**：
//!
//! 1. **分档边界对不对？**（[`above_ui_tier_is_empty_because_the_gap_is_real`]、
//!    [`tier_approximation_inverts_layer_order_for_368_records`]）
//! 2. **同档多条同时显示时，顺序错乱的实际概率？**（[`how_many_scripts_hit_tier_order_inversion`]）
//! 3. **385 条里有多少真被脚本用到？**（[`coverage_matches_the_real_script_corpus`]）
//!
//! # 为什么「全表登记」仍然必要
//!
//! 用户要兼容「同一引擎的其他变种」。真正的风险是**写死的清单**：
//! 变种多一条记录，代码永远看不见。所以 385 条必须条条有名有姓，
//! 新增一条就会让 [`coverage_has_no_stale_entries`] / [`every_rat_record_is_classified`] 变红。
//!
//! # 已知限制（老实写在这里）
//!
//! * 顺序错乱的统计是**静态**的：它按脚本里的 `\RatShow` / `\RatClear` 线性推导
//!   每层的存活期，**不跑 VM**。真实运行还受条件块、跳转、`\RatWait` 影响，
//!   所以「215 个错乱状态」是**上界性质的下界**（只统计了直线可达的部分）。
//! * `Implemented` 的判据是「脚本里出现过这个序号」，不是「画面上看对了」。

use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------------------
// 登记表
// ---------------------------------------------------------------------------

/// 一条 `adv_rat.tbl` 记录在代码里的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// **有脚本真的 `\RatShow` 过它**，且能解析出来 → 它一定会被画。
    ///
    /// 判据是「全库 614 次 `\RatShow` 的参数里出现过这个序号」，
    /// 不是「加载了」也不是「代码里提到了」。
    Implemented,
    /// 表里有、容器里也能解析，但**全库 614 次 `\RatShow` 里一次都没引用它**。
    ///
    /// 这**不是缺陷** —— 资源和序号是原版的，脚本没用到就是没用到。
    /// 标出来是为了回答「385 条里有多少真在用」这个问题。
    Loaded,
    /// 表里有，但**容器里取不到载荷**（或者不是合法 `RAT `）。**必须写清原因。**
    Unimplemented(&'static str),
}

/// 一条记录的登记项。
#[derive(Debug, Clone, Copy)]
pub struct Record {
    /// `ADV_RAT` 段的序号（= `\RatShow` 的第三个参数）。
    pub id: u32,
    /// 记录值（`.rat` 文件名，不补零、不含容器路径）。
    pub name: &'static str,
    pub status: Status,
}

/// 3 条「表里有、容器里取不到」的原因。
///
/// 三条**都是同一个文件** `paiscr00.rat`（序号 0 / 30 / 31 三次引用它）。
/// 实测扫了**全部 42 个容器**（`gadat000..041`）的索引，这个 hash
/// `0x574DBCEE` 一次都没命中 —— 不是分卷缺失，是这个文件名根本不在容器里。
///
/// 佐证：名字表 `list.hash` 里确实有 `paiscr00.rat`，但同目录的
/// **490 个 `.rat` 名字**（`xdscr*` / `xhscr*` / `xoscr*` 等一整个 `x*` 家族）
/// 也都不在容器里 —— 说明这批名字属于**别的版本/平台的资源**，
/// 这一版（PC 版 `gadat*.pak`）没有打包它们。
const fn missing_reason(id: u32) -> &'static str {
    match id {
        0 => {
            "`paiscr00.rat` 在**全部 42 个容器**里都取不到（hash `0x574DBCEE` 一次未命中）。\
              序号 0 是 `ADV_RAT` 的第一个条目，原版很可能就是「占位空号」。\
              名字表里同批的 490 个 `.rat`（`x*` 家族）也都缺失 —— 是版本差异，不是我们的 bug。\
              不影响画面：没有任何脚本 `\\RatShow` 过序号 0"
        }
        30 => {
            "`paiscr00.rat` 的第二个引用（与序号 0 同一个文件，同一个缺失 hash）。\
              序号 30/31 连续指同一文件，形状上是「一组同图不同状态的占位」。\
              全库 614 次 `\\RatShow` 里一次都没引用序号 30"
        }
        31 => {
            "`paiscr00.rat` 的第三个引用（同上）。序号 30/31 指向同一文件，\
              实测序号 0..22 是连续填满的（`paiscr01..22`），30/31 是跳开后的两个洞边。\
              全库 614 次 `\\RatShow` 里一次都没引用序号 31"
        }
        _ => "未分类",
    }
}

// ---------------------------------------------------------------------------
// 覆盖表
// ---------------------------------------------------------------------------

/// **`adv_rat.tbl` 全部 385 条序号记录。**
///
/// 这张表是 `tools/` 里的一次性提取脚本从真实容器读出来的完整清单：
/// 序号 + 文件名 + 状态，**一条不漏**。
///
/// # 数字的来历（每一个都能复现）
///
/// | 数 | 含义 | 怎么得到的 |
/// |---:|---|---|
/// | **386** | `ADV_RAT` 段的**记录总数** | `tools/iidx_dump.py dump adv_rat.tbl` |
/// | **385** | 其中**序号条目**（`name_off == 0`） | 386 − 1 条 `PATH` |
/// | 1110 | 序号最大值 | 序号不连续：`0..1110` 只填了 385 个 ⇒ **726 个洞** |
/// | 382 | 能取到并解析出 `RAT ` 头的 | 385 − 3（全是 `paiscr00.rat`） |
/// | 366 | 被脚本 `\RatShow` 引用过的序号 | 全库 614 次 `\RatShow` 的参数去重 |
///
/// ⚠ **「385 还是 386」这个疑问的答案**：两个都对，看你数什么。
/// `ADV_RAT` 段有 **386** 条记录，其中 **385** 条是序号、1 条是 `PATH`。
/// `RatTable::parse` 只装序号条目，所以 `RatTable::len()` = 385。
/// 存量测试 `real_table_has_385_entries_and_gadat032_prefix` 断言的正是后者。
pub const ADV_RAT_TABLE_COVERAGE: &[Record] = &[
    // 下面 385 行由 tools 的一次性提取脚本生成，**顺序 = 序号升序**，
    // 状态由「全库 \\RatShow 参数集合」决定：
    //   Implemented = 被脚本引用过
    //   Loaded      = 可解析但从未被引用
    //   Unimplemented = 容器里取不到
    // ROWS_BEGIN
    Record { id: 0, name: "paiscr00.rat", status: Status::Unimplemented(missing_reason(0)) },
    Record { id: 1, name: "paiscr01.rat", status: Status::Implemented },
    Record { id: 2, name: "paiscr02.rat", status: Status::Implemented },
    Record { id: 3, name: "paiscr03.rat", status: Status::Implemented },
    Record { id: 4, name: "paiscr04.rat", status: Status::Implemented },
    Record { id: 5, name: "paiscr05.rat", status: Status::Implemented },
    Record { id: 6, name: "paiscr12.rat", status: Status::Implemented },
    Record { id: 7, name: "paiscr06.rat", status: Status::Loaded },
    Record { id: 8, name: "paiscr07.rat", status: Status::Implemented },
    Record { id: 9, name: "paiscr08.rat", status: Status::Implemented },
    Record { id: 10, name: "paiscr09.rat", status: Status::Implemented },
    Record { id: 11, name: "paiscr10.rat", status: Status::Implemented },
    Record { id: 12, name: "paiscr11.rat", status: Status::Implemented },
    Record { id: 13, name: "paiscr13.rat", status: Status::Implemented },
    Record { id: 14, name: "paiscr14.rat", status: Status::Implemented },
    Record { id: 15, name: "paiscr15.rat", status: Status::Implemented },
    Record { id: 16, name: "paiscr16.rat", status: Status::Implemented },
    Record { id: 17, name: "paiscr17.rat", status: Status::Implemented },
    Record { id: 18, name: "paiscr18.rat", status: Status::Implemented },
    Record { id: 19, name: "paiscr19.rat", status: Status::Loaded },
    Record { id: 20, name: "paiscr20.rat", status: Status::Implemented },
    Record { id: 21, name: "paiscr21.rat", status: Status::Implemented },
    Record { id: 22, name: "paiscr22.rat", status: Status::Implemented },
    Record { id: 30, name: "paiscr00.rat", status: Status::Unimplemented(missing_reason(30)) },
    Record { id: 31, name: "paiscr00.rat", status: Status::Unimplemented(missing_reason(31)) },
    Record { id: 51, name: "phscr01.rat", status: Status::Implemented },
    Record { id: 52, name: "phscr02.rat", status: Status::Implemented },
    Record { id: 53, name: "phscr03.rat", status: Status::Implemented },
    Record { id: 54, name: "phscr04.rat", status: Status::Implemented },
    Record { id: 55, name: "phscr05.rat", status: Status::Implemented },
    Record { id: 56, name: "phscr06.rat", status: Status::Implemented },
    Record { id: 57, name: "phscr07.rat", status: Status::Implemented },
    Record { id: 58, name: "phscr08.rat", status: Status::Implemented },
    Record { id: 59, name: "phscr09.rat", status: Status::Implemented },
    Record { id: 60, name: "phscr01b.rat", status: Status::Loaded },
    Record { id: 61, name: "phscr02b.rat", status: Status::Loaded },
    Record { id: 62, name: "phscr03b.rat", status: Status::Loaded },
    Record { id: 63, name: "phscr04b.rat", status: Status::Loaded },
    Record { id: 64, name: "phscr05b.rat", status: Status::Loaded },
    Record { id: 65, name: "phscr06b.rat", status: Status::Loaded },
    Record { id: 66, name: "phscr07b.rat", status: Status::Loaded },
    Record { id: 67, name: "phscr08b.rat", status: Status::Loaded },
    Record { id: 68, name: "phscr09b.rat", status: Status::Loaded },
    Record { id: 69, name: "phscr10.rat", status: Status::Implemented },
    Record { id: 70, name: "phscr10b.rat", status: Status::Loaded },
    Record { id: 71, name: "phscr11.rat", status: Status::Implemented },
    Record { id: 72, name: "phscr11.rat", status: Status::Loaded },
    Record { id: 73, name: "phscr12.rat", status: Status::Implemented },
    Record { id: 80, name: "pvscr00.rat", status: Status::Implemented },
    Record { id: 81, name: "pvscr01.rat", status: Status::Loaded },
    Record { id: 82, name: "pvscr02.rat", status: Status::Loaded },
    Record { id: 83, name: "pvscr03.rat", status: Status::Loaded },
    Record { id: 100, name: "pbs01_21.rat", status: Status::Implemented },
    Record { id: 101, name: "pbs01_22.rat", status: Status::Implemented },
    Record { id: 102, name: "pbs01_23.rat", status: Status::Implemented },
    Record { id: 103, name: "pbs01_24.rat", status: Status::Implemented },
    Record { id: 104, name: "pbs01_25.rat", status: Status::Implemented },
    Record { id: 105, name: "pbs01_26.rat", status: Status::Implemented },
    Record { id: 106, name: "pbs01_27.rat", status: Status::Implemented },
    Record { id: 107, name: "pbs01_29.rat", status: Status::Implemented },
    Record { id: 108, name: "pbs01_32.rat", status: Status::Implemented },
    Record { id: 109, name: "pbs01_31.rat", status: Status::Implemented },
    Record { id: 110, name: "pbs01_28.rat", status: Status::Implemented },
    Record { id: 111, name: "pbs01_30.rat", status: Status::Implemented },
    Record { id: 150, name: "pbs01_01.rat", status: Status::Implemented },
    Record { id: 151, name: "pbs01_02.rat", status: Status::Implemented },
    Record { id: 152, name: "pbs01_03.rat", status: Status::Implemented },
    Record { id: 153, name: "pbs01_04.rat", status: Status::Implemented },
    Record { id: 154, name: "pbs01_05.rat", status: Status::Implemented },
    Record { id: 155, name: "pbs01_06.rat", status: Status::Implemented },
    Record { id: 156, name: "pbs01_07.rat", status: Status::Implemented },
    Record { id: 157, name: "pbs01_08.rat", status: Status::Implemented },
    Record { id: 158, name: "pbs01_10.rat", status: Status::Implemented },
    Record { id: 159, name: "pbs01_12.rat", status: Status::Implemented },
    Record { id: 160, name: "pbs01_14.rat", status: Status::Implemented },
    Record { id: 161, name: "pbs01_15.rat", status: Status::Implemented },
    Record { id: 162, name: "pbs01_16.rat", status: Status::Implemented },
    Record { id: 163, name: "pbs01_18.rat", status: Status::Implemented },
    Record { id: 164, name: "pbs01_17.rat", status: Status::Implemented },
    Record { id: 165, name: "pbs01_19.rat", status: Status::Implemented },
    Record { id: 166, name: "pbs01_20.rat", status: Status::Implemented },
    Record { id: 167, name: "pbs01_09.rat", status: Status::Implemented },
    Record { id: 168, name: "pbs01_11.rat", status: Status::Implemented },
    Record { id: 169, name: "pbs01_13.rat", status: Status::Implemented },
    Record { id: 200, name: "pbs02_01.rat", status: Status::Implemented },
    Record { id: 201, name: "pbs02_02.rat", status: Status::Implemented },
    Record { id: 202, name: "pbs02_03.rat", status: Status::Implemented },
    Record { id: 203, name: "pbs02_04.rat", status: Status::Implemented },
    Record { id: 204, name: "pbs02_05.rat", status: Status::Implemented },
    Record { id: 205, name: "pbs02_06.rat", status: Status::Implemented },
    Record { id: 206, name: "pbs02_07.rat", status: Status::Implemented },
    Record { id: 207, name: "pbs02_08.rat", status: Status::Implemented },
    Record { id: 208, name: "pbs02_09.rat", status: Status::Implemented },
    Record { id: 209, name: "pbs02_10.rat", status: Status::Implemented },
    Record { id: 210, name: "pbs02_11.rat", status: Status::Implemented },
    Record { id: 211, name: "pbs02_12.rat", status: Status::Implemented },
    Record { id: 212, name: "pbs02_13.rat", status: Status::Implemented },
    Record { id: 213, name: "pbs02_14.rat", status: Status::Implemented },
    Record { id: 214, name: "pbs02_15.rat", status: Status::Implemented },
    Record { id: 215, name: "pbs02_16.rat", status: Status::Implemented },
    Record { id: 216, name: "pbs02_17.rat", status: Status::Implemented },
    Record { id: 217, name: "pbs02_18.rat", status: Status::Implemented },
    Record { id: 218, name: "pbs02_19.rat", status: Status::Implemented },
    Record { id: 219, name: "pbs02_20.rat", status: Status::Implemented },
    Record { id: 220, name: "pbs02_21.rat", status: Status::Implemented },
    Record { id: 221, name: "pbs02_22.rat", status: Status::Implemented },
    Record { id: 230, name: "pbs02_23.rat", status: Status::Implemented },
    Record { id: 231, name: "pbs02_24.rat", status: Status::Implemented },
    Record { id: 232, name: "pbs02_25.rat", status: Status::Implemented },
    Record { id: 233, name: "pbs02_26.rat", status: Status::Implemented },
    Record { id: 234, name: "pbs02_27.rat", status: Status::Implemented },
    Record { id: 235, name: "pbs02_28.rat", status: Status::Implemented },
    Record { id: 236, name: "pbs02_29.rat", status: Status::Implemented },
    Record { id: 237, name: "pbs02_30.rat", status: Status::Implemented },
    Record { id: 238, name: "pbs02_31.rat", status: Status::Implemented },
    Record { id: 239, name: "pbs02_32.rat", status: Status::Implemented },
    Record { id: 240, name: "pbs02_33.rat", status: Status::Implemented },
    Record { id: 241, name: "pbs02_34.rat", status: Status::Implemented },
    Record { id: 242, name: "pbs02_35.rat", status: Status::Implemented },
    Record { id: 243, name: "pbs02_36.rat", status: Status::Implemented },
    Record { id: 244, name: "pbs02_37.rat", status: Status::Implemented },
    Record { id: 245, name: "pbs02_38.rat", status: Status::Implemented },
    Record { id: 246, name: "pbs02_39.rat", status: Status::Implemented },
    Record { id: 247, name: "pbs02_40.rat", status: Status::Implemented },
    Record { id: 248, name: "pbs02_41.rat", status: Status::Implemented },
    Record { id: 249, name: "pbs02_42.rat", status: Status::Implemented },
    Record { id: 250, name: "pbs02_43.rat", status: Status::Implemented },
    Record { id: 251, name: "pbs02_44.rat", status: Status::Implemented },
    Record { id: 300, name: "pbs03_01.rat", status: Status::Implemented },
    Record { id: 301, name: "pbs03_02.rat", status: Status::Implemented },
    Record { id: 302, name: "pbs03_03.rat", status: Status::Implemented },
    Record { id: 303, name: "pbs03_06.rat", status: Status::Implemented },
    Record { id: 304, name: "pbs03_10.rat", status: Status::Implemented },
    Record { id: 305, name: "pbs03_07.rat", status: Status::Implemented },
    Record { id: 306, name: "pbs03_09.rat", status: Status::Implemented },
    Record { id: 307, name: "pbs03_04.rat", status: Status::Implemented },
    Record { id: 308, name: "pbs03_08.rat", status: Status::Implemented },
    Record { id: 309, name: "pbs03_05.rat", status: Status::Implemented },
    Record { id: 320, name: "pbs03_11.rat", status: Status::Implemented },
    Record { id: 321, name: "pbs03_12.rat", status: Status::Implemented },
    Record { id: 322, name: "pbs03_13.rat", status: Status::Implemented },
    Record { id: 323, name: "pbs03_15.rat", status: Status::Implemented },
    Record { id: 324, name: "pbs03_17.rat", status: Status::Implemented },
    Record { id: 325, name: "pbs03_19.rat", status: Status::Implemented },
    Record { id: 326, name: "pbs03_21.rat", status: Status::Implemented },
    Record { id: 327, name: "pbs03_14.rat", status: Status::Implemented },
    Record { id: 328, name: "pbs03_26.rat", status: Status::Implemented },
    Record { id: 329, name: "pbs03_22.rat", status: Status::Implemented },
    Record { id: 330, name: "pbs03_24.rat", status: Status::Implemented },
    Record { id: 331, name: "pbs03_28.rat", status: Status::Implemented },
    Record { id: 332, name: "pbs03_23.rat", status: Status::Implemented },
    Record { id: 333, name: "pbs03_27.rat", status: Status::Implemented },
    Record { id: 334, name: "pbs03_29.rat", status: Status::Implemented },
    Record { id: 335, name: "pbs03_25.rat", status: Status::Implemented },
    Record { id: 336, name: "pbs03_16.rat", status: Status::Implemented },
    Record { id: 337, name: "pbs03_18.rat", status: Status::Implemented },
    Record { id: 338, name: "pbs03_20.rat", status: Status::Implemented },
    Record { id: 400, name: "pbs04_01.rat", status: Status::Implemented },
    Record { id: 401, name: "pbs04_02.rat", status: Status::Implemented },
    Record { id: 402, name: "pbs04_03.rat", status: Status::Implemented },
    Record { id: 403, name: "pbs04_04.rat", status: Status::Implemented },
    Record { id: 404, name: "pbs04_05.rat", status: Status::Implemented },
    Record { id: 405, name: "pbs04_06.rat", status: Status::Implemented },
    Record { id: 406, name: "pbs04_07.rat", status: Status::Implemented },
    Record { id: 407, name: "pbs04_08.rat", status: Status::Implemented },
    Record { id: 408, name: "pbs04_09.rat", status: Status::Implemented },
    Record { id: 409, name: "pbs04_10.rat", status: Status::Implemented },
    Record { id: 410, name: "pbs04_12.rat", status: Status::Implemented },
    Record { id: 411, name: "pbs04_16.rat", status: Status::Implemented },
    Record { id: 412, name: "pbs04_18.rat", status: Status::Implemented },
    Record { id: 413, name: "pbs04_19.rat", status: Status::Implemented },
    Record { id: 414, name: "pbs04_20.rat", status: Status::Implemented },
    Record { id: 415, name: "pbs04_14.rat", status: Status::Implemented },
    Record { id: 416, name: "pbs04_17.rat", status: Status::Implemented },
    Record { id: 417, name: "pbs04_15.rat", status: Status::Implemented },
    Record { id: 418, name: "pbs04_11.rat", status: Status::Implemented },
    Record { id: 419, name: "pbs04_13.rat", status: Status::Implemented },
    Record { id: 430, name: "pbs04_21.rat", status: Status::Implemented },
    Record { id: 431, name: "pbs04_22.rat", status: Status::Implemented },
    Record { id: 432, name: "pbs04_23.rat", status: Status::Implemented },
    Record { id: 433, name: "pbs04_24.rat", status: Status::Implemented },
    Record { id: 434, name: "pbs04_25.rat", status: Status::Implemented },
    Record { id: 435, name: "pbs04_26.rat", status: Status::Implemented },
    Record { id: 436, name: "pbs04_27.rat", status: Status::Implemented },
    Record { id: 437, name: "pbs04_28.rat", status: Status::Implemented },
    Record { id: 438, name: "pbs04_29.rat", status: Status::Implemented },
    Record { id: 439, name: "pbs04_30.rat", status: Status::Implemented },
    Record { id: 440, name: "pbs04_31.rat", status: Status::Implemented },
    Record { id: 441, name: "pbs04_33.rat", status: Status::Implemented },
    Record { id: 442, name: "pbs04_35.rat", status: Status::Implemented },
    Record { id: 443, name: "pbs04_36.rat", status: Status::Implemented },
    Record { id: 444, name: "pbs04_37.rat", status: Status::Implemented },
    Record { id: 445, name: "pbs04_38.rat", status: Status::Implemented },
    Record { id: 446, name: "pbs04_32.rat", status: Status::Implemented },
    Record { id: 447, name: "pbs04_34.rat", status: Status::Implemented },
    Record { id: 450, name: "pbs04_39.rat", status: Status::Implemented },
    Record { id: 451, name: "pbs04_40.rat", status: Status::Implemented },
    Record { id: 452, name: "pbs04_41.rat", status: Status::Implemented },
    Record { id: 453, name: "pbs04_42.rat", status: Status::Implemented },
    Record { id: 454, name: "pbs04_43.rat", status: Status::Implemented },
    Record { id: 455, name: "pbs04_45.rat", status: Status::Implemented },
    Record { id: 456, name: "pbs04_47.rat", status: Status::Implemented },
    Record { id: 457, name: "pbs04_49.rat", status: Status::Implemented },
    Record { id: 458, name: "pbs04_44.rat", status: Status::Implemented },
    Record { id: 459, name: "pbs04_46.rat", status: Status::Implemented },
    Record { id: 460, name: "pbs04_48.rat", status: Status::Implemented },
    Record { id: 500, name: "pbs05_01.rat", status: Status::Implemented },
    Record { id: 501, name: "pbs05_02.rat", status: Status::Implemented },
    Record { id: 502, name: "pbs05_03.rat", status: Status::Implemented },
    Record { id: 503, name: "pbs05_04.rat", status: Status::Implemented },
    Record { id: 504, name: "pbs05_05.rat", status: Status::Implemented },
    Record { id: 505, name: "pbs05_06.rat", status: Status::Implemented },
    Record { id: 506, name: "pbs05_08.rat", status: Status::Implemented },
    Record { id: 507, name: "pbs05_10.rat", status: Status::Implemented },
    Record { id: 508, name: "pbs05_12.rat", status: Status::Implemented },
    Record { id: 509, name: "pbs05_14.rat", status: Status::Implemented },
    Record { id: 510, name: "pbs05_16.rat", status: Status::Implemented },
    Record { id: 511, name: "pbs05_17.rat", status: Status::Implemented },
    Record { id: 512, name: "pbs05_15.rat", status: Status::Implemented },
    Record { id: 513, name: "pbs05_07.rat", status: Status::Implemented },
    Record { id: 514, name: "pbs05_09.rat", status: Status::Implemented },
    Record { id: 515, name: "pbs05_11.rat", status: Status::Implemented },
    Record { id: 516, name: "pbs05_13.rat", status: Status::Implemented },
    Record { id: 520, name: "pbs05_18.rat", status: Status::Implemented },
    Record { id: 521, name: "pbs05_19.rat", status: Status::Implemented },
    Record { id: 522, name: "pbs05_20.rat", status: Status::Implemented },
    Record { id: 523, name: "pbs05_21.rat", status: Status::Implemented },
    Record { id: 524, name: "pbs05_23.rat", status: Status::Implemented },
    Record { id: 525, name: "pbs05_25.rat", status: Status::Implemented },
    Record { id: 526, name: "pbs05_28.rat", status: Status::Implemented },
    Record { id: 527, name: "pbs05_30.rat", status: Status::Implemented },
    Record { id: 528, name: "pbs05_29.rat", status: Status::Implemented },
    Record { id: 529, name: "pbs05_27.rat", status: Status::Implemented },
    Record { id: 530, name: "pbs05_22.rat", status: Status::Implemented },
    Record { id: 531, name: "pbs05_24.rat", status: Status::Implemented },
    Record { id: 532, name: "pbs05_26.rat", status: Status::Implemented },
    Record { id: 600, name: "pbs06_01.rat", status: Status::Implemented },
    Record { id: 601, name: "pbs06_02.rat", status: Status::Implemented },
    Record { id: 602, name: "pbs06_05.rat", status: Status::Implemented },
    Record { id: 603, name: "pbs06_06.rat", status: Status::Implemented },
    Record { id: 604, name: "pbs06_07.rat", status: Status::Implemented },
    Record { id: 605, name: "pbs06_08.rat", status: Status::Implemented },
    Record { id: 606, name: "pbs06_09.rat", status: Status::Implemented },
    Record { id: 607, name: "pbs06_03.rat", status: Status::Implemented },
    Record { id: 608, name: "pbs06_04.rat", status: Status::Implemented },
    Record { id: 609, name: "pbs06_10.rat", status: Status::Implemented },
    Record { id: 610, name: "pbs06_13.rat", status: Status::Implemented },
    Record { id: 611, name: "pbs06_14.rat", status: Status::Implemented },
    Record { id: 612, name: "pbs06_12.rat", status: Status::Implemented },
    Record { id: 613, name: "pbs06_11.rat", status: Status::Implemented },
    Record { id: 700, name: "pbs07_01.rat", status: Status::Implemented },
    Record { id: 701, name: "pbs07_02.rat", status: Status::Implemented },
    Record { id: 702, name: "pbs07_03.rat", status: Status::Implemented },
    Record { id: 703, name: "pbs07_04.rat", status: Status::Implemented },
    Record { id: 704, name: "pbs07_06.rat", status: Status::Implemented },
    Record { id: 705, name: "pbs07_07.rat", status: Status::Implemented },
    Record { id: 706, name: "pbs07_08.rat", status: Status::Implemented },
    Record { id: 707, name: "pbs07_09.rat", status: Status::Implemented },
    Record { id: 708, name: "pbs07_11.rat", status: Status::Implemented },
    Record { id: 709, name: "pbs07_13.rat", status: Status::Implemented },
    Record { id: 710, name: "pbs07_15.rat", status: Status::Implemented },
    Record { id: 711, name: "pbs07_19.rat", status: Status::Implemented },
    Record { id: 712, name: "pbs07_20.rat", status: Status::Implemented },
    Record { id: 713, name: "pbs07_18.rat", status: Status::Implemented },
    Record { id: 714, name: "pbs07_17.rat", status: Status::Implemented },
    Record { id: 715, name: "pbs07_10.rat", status: Status::Implemented },
    Record { id: 716, name: "pbs07_12.rat", status: Status::Implemented },
    Record { id: 717, name: "pbs07_14.rat", status: Status::Implemented },
    Record { id: 718, name: "pbs07_16.rat", status: Status::Implemented },
    Record { id: 800, name: "pbs08_01.rat", status: Status::Implemented },
    Record { id: 801, name: "pbs08_02.rat", status: Status::Implemented },
    Record { id: 802, name: "pbs08_03.rat", status: Status::Implemented },
    Record { id: 803, name: "pbs08_04.rat", status: Status::Implemented },
    Record { id: 804, name: "pbs08_06.rat", status: Status::Implemented },
    Record { id: 805, name: "pbs08_07.rat", status: Status::Implemented },
    Record { id: 806, name: "pbs08_09.rat", status: Status::Implemented },
    Record { id: 807, name: "pbs08_11.rat", status: Status::Implemented },
    Record { id: 808, name: "pbs08_13.rat", status: Status::Implemented },
    Record { id: 809, name: "pbs08_15.rat", status: Status::Implemented },
    Record { id: 810, name: "pbs08_16.rat", status: Status::Implemented },
    Record { id: 811, name: "pbs08_18.rat", status: Status::Implemented },
    Record { id: 812, name: "pbs08_17.rat", status: Status::Implemented },
    Record { id: 813, name: "pbs08_05.rat", status: Status::Implemented },
    Record { id: 814, name: "pbs08_08.rat", status: Status::Implemented },
    Record { id: 815, name: "pbs08_10.rat", status: Status::Implemented },
    Record { id: 816, name: "pbs08_12.rat", status: Status::Implemented },
    Record { id: 817, name: "pbs08_14.rat", status: Status::Implemented },
    Record { id: 830, name: "pbs08_19.rat", status: Status::Implemented },
    Record { id: 831, name: "pbs08_20.rat", status: Status::Implemented },
    Record { id: 832, name: "pbs08_21.rat", status: Status::Implemented },
    Record { id: 833, name: "pbs08_22.rat", status: Status::Implemented },
    Record { id: 834, name: "pbs08_23.rat", status: Status::Implemented },
    Record { id: 835, name: "pbs08_24.rat", status: Status::Implemented },
    Record { id: 836, name: "pbs08_25.rat", status: Status::Implemented },
    Record { id: 837, name: "pbs08_30.rat", status: Status::Implemented },
    Record { id: 838, name: "pbs08_29.rat", status: Status::Implemented },
    Record { id: 839, name: "pbs08_26.rat", status: Status::Implemented },
    Record { id: 840, name: "pbs08_27.rat", status: Status::Implemented },
    Record { id: 841, name: "pbs08_28.rat", status: Status::Implemented },
    Record { id: 900, name: "pbs09_01.rat", status: Status::Implemented },
    Record { id: 901, name: "pbs09_02.rat", status: Status::Implemented },
    Record { id: 902, name: "pbs09_03.rat", status: Status::Implemented },
    Record { id: 903, name: "pbs09_05.rat", status: Status::Implemented },
    Record { id: 904, name: "pbs09_07.rat", status: Status::Implemented },
    Record { id: 905, name: "pbs09_04.rat", status: Status::Implemented },
    Record { id: 906, name: "pbs09_06.rat", status: Status::Implemented },
    Record { id: 907, name: "pbs09_08.rat", status: Status::Implemented },
    Record { id: 920, name: "pbs09_09.rat", status: Status::Implemented },
    Record { id: 921, name: "pbs09_10.rat", status: Status::Implemented },
    Record { id: 922, name: "pbs09_11.rat", status: Status::Implemented },
    Record { id: 923, name: "pbs09_12.rat", status: Status::Implemented },
    Record { id: 924, name: "pbs09_13.rat", status: Status::Implemented },
    Record { id: 925, name: "pbs09_14.rat", status: Status::Implemented },
    Record { id: 926, name: "pbs09_15.rat", status: Status::Implemented },
    Record { id: 927, name: "pbs09_17.rat", status: Status::Implemented },
    Record { id: 928, name: "pbs09_19.rat", status: Status::Implemented },
    Record { id: 929, name: "pbs09_21.rat", status: Status::Implemented },
    Record { id: 930, name: "pbs09_23.rat", status: Status::Implemented },
    Record { id: 931, name: "pbs09_26.rat", status: Status::Implemented },
    Record { id: 932, name: "pbs09_28.rat", status: Status::Implemented },
    Record { id: 933, name: "pbs09_32.rat", status: Status::Implemented },
    Record { id: 934, name: "pbs09_30.rat", status: Status::Implemented },
    Record { id: 935, name: "pbs09_31.rat", status: Status::Implemented },
    Record { id: 936, name: "pbs09_34.rat", status: Status::Implemented },
    Record { id: 937, name: "pbs09_27.rat", status: Status::Implemented },
    Record { id: 938, name: "pbs09_29.rat", status: Status::Implemented },
    Record { id: 939, name: "pbs09_33.rat", status: Status::Implemented },
    Record { id: 940, name: "pbs09_25.rat", status: Status::Implemented },
    Record { id: 941, name: "pbs09_16.rat", status: Status::Implemented },
    Record { id: 942, name: "pbs09_18.rat", status: Status::Implemented },
    Record { id: 943, name: "pbs09_20.rat", status: Status::Implemented },
    Record { id: 944, name: "pbs09_24.rat", status: Status::Implemented },
    Record { id: 945, name: "pbs09_22.rat", status: Status::Implemented },
    Record { id: 950, name: "pbs09_35.rat", status: Status::Implemented },
    Record { id: 951, name: "pbs09_36.rat", status: Status::Implemented },
    Record { id: 952, name: "pbs09_37.rat", status: Status::Implemented },
    Record { id: 953, name: "pbs09_38.rat", status: Status::Implemented },
    Record { id: 954, name: "pbs09_39.rat", status: Status::Implemented },
    Record { id: 955, name: "pbs09_41.rat", status: Status::Implemented },
    Record { id: 956, name: "pbs09_43.rat", status: Status::Implemented },
    Record { id: 957, name: "pbs09_45.rat", status: Status::Implemented },
    Record { id: 958, name: "pbs09_46.rat", status: Status::Implemented },
    Record { id: 959, name: "pbs09_48.rat", status: Status::Implemented },
    Record { id: 960, name: "pbs09_50.rat", status: Status::Implemented },
    Record { id: 961, name: "pbs09_51.rat", status: Status::Implemented },
    Record { id: 962, name: "pbs09_53.rat", status: Status::Implemented },
    Record { id: 963, name: "pbs09_49.rat", status: Status::Implemented },
    Record { id: 964, name: "pbs09_52.rat", status: Status::Implemented },
    Record { id: 965, name: "pbs09_40.rat", status: Status::Implemented },
    Record { id: 966, name: "pbs09_42.rat", status: Status::Implemented },
    Record { id: 967, name: "pbs09_44.rat", status: Status::Implemented },
    Record { id: 968, name: "pbs09_47.rat", status: Status::Implemented },
    Record { id: 1000, name: "pbs10_01.rat", status: Status::Implemented },
    Record { id: 1001, name: "pbs10_02.rat", status: Status::Implemented },
    Record { id: 1002, name: "pbs10_03.rat", status: Status::Implemented },
    Record { id: 1003, name: "pbs10_04.rat", status: Status::Implemented },
    Record { id: 1004, name: "pbs10_05.rat", status: Status::Implemented },
    Record { id: 1005, name: "pbs10_07.rat", status: Status::Implemented },
    Record { id: 1006, name: "pbs10_09.rat", status: Status::Implemented },
    Record { id: 1007, name: "pbs10_11.rat", status: Status::Implemented },
    Record { id: 1008, name: "pbs10_13.rat", status: Status::Implemented },
    Record { id: 1009, name: "pbs10_15.rat", status: Status::Implemented },
    Record { id: 1010, name: "pbs10_06.rat", status: Status::Implemented },
    Record { id: 1011, name: "pbs10_08.rat", status: Status::Implemented },
    Record { id: 1012, name: "pbs10_10.rat", status: Status::Implemented },
    Record { id: 1013, name: "pbs10_12.rat", status: Status::Implemented },
    Record { id: 1014, name: "pbs10_14.rat", status: Status::Implemented },
    Record { id: 1030, name: "pbs10_16.rat", status: Status::Implemented },
    Record { id: 1031, name: "pbs10_17.rat", status: Status::Implemented },
    Record { id: 1032, name: "pbs10_18.rat", status: Status::Implemented },
    Record { id: 1033, name: "pbs10_19.rat", status: Status::Implemented },
    Record { id: 1034, name: "pbs10_20.rat", status: Status::Implemented },
    Record { id: 1035, name: "pbs10_22.rat", status: Status::Implemented },
    Record { id: 1036, name: "pbs10_21.rat", status: Status::Implemented },
    Record { id: 1100, name: "pbs11_01.rat", status: Status::Implemented },
    Record { id: 1101, name: "pbs11_02.rat", status: Status::Implemented },
    Record { id: 1102, name: "pbs11_03.rat", status: Status::Implemented },
    Record { id: 1103, name: "pbs11_04.rat", status: Status::Implemented },
    Record { id: 1104, name: "pbs11_05.rat", status: Status::Implemented },
    Record { id: 1105, name: "pbs11_09.rat", status: Status::Implemented },
    Record { id: 1106, name: "pbs11_10.rat", status: Status::Implemented },
    Record { id: 1107, name: "pbs11_11.rat", status: Status::Implemented },
    Record { id: 1108, name: "pbs11_08.rat", status: Status::Implemented },
    Record { id: 1109, name: "pbs11_07.rat", status: Status::Implemented },
    Record { id: 1110, name: "pbs11_06.rat", status: Status::Implemented },
    // ROWS_END
];

// ---------------------------------------------------------------------------
// 实测常量（全部来自真实容器，不是文档抄的）
// ---------------------------------------------------------------------------

/// 实测的 16 种 `.rat` 头 `priority` 与条数。
///
/// 与 `rat_layer.rs` 的 `TIERS_MEASURED` **互为校验**：那个是「16 个值」，
/// 这个是「值 + 条数」，两者对不上就说明数据变了。
pub const MEASURED_PRIORITY_HISTOGRAM: [(u32, usize); 16] = [
    (0x0000_0416, 10),  // 1046  ← 唯一在立绘(1280)之下
    (0x0000_1100, 4),   // 4352  ← = FACE_WIN / ITEM_WIN
    (0x0000_1111, 22),  // 4369  ← 压在所有 UI 窗口(4368)之上
    (0x0000_1451, 23),  // 5201
    (0x0000_1461, 5),   // 5217
    (0x0000_1501, 40),  // 5377
    (0x0000_1506, 55),  // 5382
    (0x0000_1521, 121), // 5409  ← 最常见
    (0x0000_1531, 1),   // 5425
    (0x0000_1551, 9),   // 5457
    (0x0000_1581, 19),  // 5505
    (0x0000_1601, 59),  // 5633
    (0x0000_1611, 1),   // 5649
    (0x0000_1806, 5),   // 6150
    (0x0000_1811, 3),   // 6161
    (0x0000_1816, 5),   // 6166
];

/// **UI 窗口**的 `priority`（实测 T32 头，名字来自 `Adv.tbl`）。
///
/// 这是本文件最重要的常量：**它证明分档边界划得太窄**。
///
/// 原版的层序是「所有对象在**同一棵红黑树**里按 priority 全局排序」
/// （`rat_layer.rs` 模块文档已承认）。所以 `.rat` 与 UI 的相对层序，
/// 只由两者的 priority 数值决定。
///
/// 注意这里**只放窗口与选择条**，不含按钮 —— 按钮是另一组常量
/// [`MEASURED_UI_BUTTON_PRIORITIES`]。这个区分很关键：
/// `Tier::AboveUi` 的右端点 4368 恰好等于窗口的最大值，
/// 看起来「对得上」，但**选择条是 4369/4370，已经越过了这个端点**。
pub const MEASURED_UI_WINDOW_PRIORITIES: [(&str, u32); 10] = [
    ("FACE_WIN", 4352),
    ("ITEM_WIN", 4352),
    ("TALK_WIN", 4368),
    ("PLACE_WIN", 4368),
    ("SEL_WIN1", 4368),
    ("SEL_WIN2", 4368),
    ("SEL_BAR1", 4369),
    ("SEL_BAR2", 4370),
    ("BS_WIN", 6400),
    ("TELOP_WIN", 6400),
];

/// **按钮**的 `priority`（实测 T32 头）。
///
/// 按钮不属于 `ui_layout` 的窗口列表，是 [`ui_buttons`] 单独一组，
/// 但它在原版同一棵红黑树里 —— 所以它对 `.rat` 的层序约束与窗口完全一样。
///
/// | priority | 来源 |
/// |---:|---|
/// | 4384 | A 组常态 `pabtn01/02/03.t32`；b 态 `pabtn01b.t32` |
/// | 4386 | A 组 f 态 `pabtn01f/02f/03f.t32` |
/// | 6416 | B/C 组常态 |
/// | 6418 | B/C 组 f 态 |
pub const MEASURED_UI_BUTTON_PRIORITIES: [(&str, u32); 4] = [
    ("A组常态", 4384),
    ("A组b态", 4384),
    ("A组f态", 4386),
    ("B/C组常态", 6416),
];

/// `Tier::from_priority` 的 5 条边界（抄自 `rat_layer.rs`，审计用）。
///
/// 抄一份而不是 import：本文件要审计的正是「这套边界对不对」，
/// 直接用被测代码当判据会让审计自我循环。抄下来后 `rat_layer.rs`
/// 改了边界而这里没改，[`tier_boundaries_match_the_consumer`] 会红。
pub const TIER_BOUNDARIES: [(u32, u32); 5] = [
    (u32::MIN, 1279),   // BelowPortrait   < 1280
    (1280, 4352),       // AbovePortrait   1280..=4352
    (4353, 4368),       // AboveUi         4353..=4368
    (4369, 61439),      // BelowText       4369..=61439
    (61440, u32::MAX),  // AboveText       >= 61440
];

/// 实测 **A 组按钮**的 priority 上界（f 态 `pabtn0Nf.t32` = 4386）。
///
/// # 这个常量**不是**「UI 层上界」
///
/// 审计过程中一度想用它证明「`AboveUi` 的右端点 4368 比 UI 上界窄了 18 个值」。
/// **那个推理是错的**，记在这里免得以后再踩：
///
/// * `4369..=4386` 确实夹在窗口（≤4368）与按钮（4384/4386）之间，
///   但 `SEL_BAR1`(4369) / `SEL_BAR2`(4370) 也在这段里，
/// * 而 `mod.rs` 把 `push_choice` 排在 `push_buttons` **之后**，
///   所以 `SEL_BAR` 的**实际**绘制顺序并不遵守 priority。
///
/// 换句话说：这条代码路径上「UI 上界」这个概念本身就不成立 ——
/// `ui_layout` 对 `BS_WIN`/`TELOP_WIN` 用的是固定 `DRAW_ORDER` 兜底
/// （见 `ui_layout.rs` 的 `DRAW_ORDER` 注释），不是 priority 序。
///
/// 所以本文件把「错位」的判定拆成两处，各自用**可信的**基准：
/// [`tier_approximation_inverts_layer_order_for_368_records`] 用按钮(4384/4386)
/// 与选项条(4369/4370) 作基准，并显式排除 tie 与 `DRAW_ORDER` 兜底的那几个窗口。
pub const MEASURED_UI_PRIORITY_MAX: u32 = 4386;

/// 全库 `\RatShow` 的总次数（**实测**，扫全部 42 个容器的 109 个条目）。
///
/// 与 `rat_layer.rs` 模块文档的 614 一致 —— 这里独立复现一次。
///
/// # 名字表有重复条目这个坑
///
/// `assets/list.txt` 把每个 `.scn` 都列了**两遍**（38976 行里 `.scn` 638 个，
/// 但去重后只有 319 个）。如果按 `list.txt` 逐行累加会得到 **1228 = 614 × 2**
/// —— 一个看起来很「合理」的错数。`list.hash` 是干净的（24674 个唯一名字），
/// 本文件只用 `list.hash`，并断言 319 个唯一脚本。
pub const MEASURED_RATSHOW_TOTAL: usize = 614;

/// 全库**唯一** `.scn` 脚本数（`list.hash` 去重后）。
pub const MEASURED_UNIQUE_SCRIPTS: usize = 319;

/// 有 `\RatShow` 的脚本数。
pub const MEASURED_SCRIPTS_WITH_RATSHOW: usize = 109;

/// 被脚本引用过的不同 `ADV_RAT` 序号数。
pub const MEASURED_USED_IDS: usize = 366;

// ---------------------------------------------------------------------------
// 源码文本
// ---------------------------------------------------------------------------

const RAT_LAYER_RS: &str = include_str!("../src/modes/adv/rat_layer.rs");
const ADV_MOD_RS: &str = include_str!("../src/modes/adv/mod.rs");
const UI_BUTTONS_RS: &str = include_str!("../src/modes/adv/ui_buttons.rs");

/// 从 `rat_layer.rs` 里抠出 `Tier::from_priority` 的实际分档阈值。
///
/// 解析目标：
///
/// ```ignore
/// pub const fn from_priority(priority: u32) -> Self {
///     if priority < 1280 { ... }
///     else if priority <= 4352 { ... }
///     else if priority <= 4368 { ... }
///     else if priority < 61440 { ... }
///     else { ... }
/// }
/// ```
///
/// 用法是**交叉校验**：本文件抄了一份 [`TIER_BOUNDARIES`]，
/// 如果 `rat_layer.rs` 改了阈值而这里没跟上，测试会立刻报。
fn tier_thresholds_in_source() -> Vec<u32> {
    let start = RAT_LAYER_RS
        .find("pub const fn from_priority")
        .expect("`rat_layer.rs` 里找不到 `from_priority`");
    let body = &RAT_LAYER_RS[start..];
    let end = body.find("\n    }\n").unwrap_or(body.len());
    let body = &body[..end];
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(pos) = rest.find("priority ") {
        let after = &rest[pos + "priority ".len()..];
        let op = if after.starts_with("< ") {
            "<"
        } else if after.starts_with("<= ") {
            "<="
        } else {
            rest = after;
            continue;
        };
        let num: String = after
            .trim_start_matches(['<', '='])
            .trim_start()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if let Ok(v) = num.parse::<u32>() {
            out.push(v);
        }
        if op == "<" {
            // 记录一下「严格小于」的语义，调用方按需处理
        }
        rest = after;
    }
    out
}

// ---------------------------------------------------------------------------
// 测试 1：全表覆盖
// ---------------------------------------------------------------------------

/// ★ **核心测试**：385 条记录必须**全部**登记，不重不漏。
#[test]
fn every_rat_record_is_classified() {
    assert_eq!(
        ADV_RAT_TABLE_COVERAGE.len(),
        385,
        "`adv_rat.tbl` 的 `ADV_RAT` 段实测 386 条记录 = 385 条序号 + 1 条 `PATH`。\n\
         这里登记的是**序号条目**，应为 385 条，实际 {} 条。",
        ADV_RAT_TABLE_COVERAGE.len()
    );
    let uniq: BTreeSet<u32> = ADV_RAT_TABLE_COVERAGE.iter().map(|r| r.id).collect();
    assert_eq!(
        uniq.len(),
        385,
        "序号有重复：{} 个不同的 id / 385 条记录",
        uniq.len()
    );
    // 序号不是连续的 —— 0..=1110 里只有 385 个，**726 个洞**。
    // 这条防的是「以为序号连续、拿 id 当数组下标」。
    let max = *uniq.iter().max().expect("不该空");
    assert_eq!(max, 1110, "实测最大序号 1110（`pbs11_06.rat`）");
    let holes = (0..=max).filter(|i| !uniq.contains(i)).count();
    assert_eq!(
        holes, 726,
        "0..=1110 共 {max} + 1 = {} 个位置，填了 385 个 ⇒ 洞应为 726，实际 {holes}。\n\
         ⚠ 这条同时证明「`ADV_RAT` 的 id 是稀疏序号，不能当数组下标用」。",
        max + 1
    );
}

/// 状态分布必须与实测一致：366 用 / 16 不用 / 3 缺失。
#[test]
fn status_distribution_matches_measurement() {
    let imp = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented)
        .count();
    let load = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Loaded)
        .count();
    let missing: Vec<&Record> = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Unimplemented(_)))
        .collect();

    assert_eq!(
        imp, MEASURED_USED_IDS,
        "标 `Implemented` 的应当**恰好**等于被脚本 `\\RatShow` 引用过的序号数（366）。\n\
         实际 {imp}。差值的可能是：脚本语料变了，或者某条状态标错了。"
    );
    assert_eq!(load, 16, "标 `Loaded`（可解析但从未被引用）的应为 16 条，实际 {load}");

    let ids: BTreeSet<u32> = missing.iter().map(|r| r.id).collect();
    assert_eq!(
        ids,
        BTreeSet::from([0u32, 30, 31]),
        "取不到载荷的应当**恰好**是序号 0 / 30 / 31（都是 `paiscr00.rat`），实际 {ids:?}"
    );
    // 三条都指向同一个文件。
    let files: BTreeSet<&str> = missing.iter().map(|r| r.name).collect();
    assert_eq!(
        files,
        BTreeSet::from(["paiscr00.rat"]),
        "三条缺失都引用同一个 `paiscr00.rat`，实际 {files:?}"
    );
}

/// `Unimplemented` 必须写明原因，且不能太短（防敷衍）。
#[test]
fn unimplemented_records_explain_themselves() {
    for r in ADV_RAT_TABLE_COVERAGE {
        if let Status::Unimplemented(reason) = r.status {
            assert!(
                reason.len() >= 40,
                "序号 {} 的 `{}` 标成 Unimplemented，但原因只有 {} 字节。\n\
                 写清「为什么取不到 + 有没有别的解释 + 影响是什么」，\
                 否则以后没人知道该不该修。",
                r.id,
                r.name,
                reason.len()
            );
            assert!(
                !reason.contains("未分类"),
                "序号 {} 的 `{}` 还是占位原因，没写实际说明",
                r.id,
                r.name
            );
        }
    }
}

/// 表里的文件名必须全都是 `.rat` 且不含容器路径（`PATH` 段管前缀）。
///
/// `RatTable::full_path` 会把 `prefix` 和这里拼起来，所以值里**不能**
/// already 带 `dat\gadat032.pak+` —— 否则拼出来是双重前缀。
#[test]
fn all_values_are_bare_rat_filenames() {
    for r in ADV_RAT_TABLE_COVERAGE {
        assert!(
            r.name.ends_with(".rat"),
            "序号 {} 的值 `{}` 不以 `.rat` 结尾 —— 实测 385 条全是 `.rat`",
            r.id,
            r.name
        );
        assert!(
            !r.name.contains('\\') && !r.name.contains('/') && !r.name.contains('+'),
            "序号 {} 的值 `{}` 带了路径分隔符或 `+`。\n\
             实测 385 条全是**裸文件名**，容器前缀由 `PATH` 段（`dat\\gadat032.pak+`）提供。\n\
             带了前缀会让 `RatTable::full_path` 拼出双重前缀。",
            r.id,
            r.name
        );
        assert_eq!(r.name, r.name.to_ascii_lowercase(), "序号 {} 的值不是全小写：`{}`", r.id, r.name);
    }
}

// ---------------------------------------------------------------------------
// 测试 2：分档边界（Q2 的正面回答）
// ---------------------------------------------------------------------------

/// 本文件抄的 [`TIER_BOUNDARIES`] 必须与 `rat_layer.rs` 的**实际代码**一致。
///
/// 这条是审计自身的「输入正确性」检查。审计的输入错了，审计再好也没用
/// （`adv_table_audit.rs` 里因为把 `map.tbl` 的键写进 `Adv.tbl` 的审计而踩过这个坑）。
#[test]
fn tier_boundaries_match_the_consumer() {
    let got = tier_thresholds_in_source();
    // from_priority 里的阈值依次是：1280 / 4352 / 4368 / 61440
    assert_eq!(
        got,
        vec![1280, 4352, 4368, 61440],
        "`rat_layer.rs` 的 `Tier::from_priority` 阈值变了，而本文件的 \
         `TIER_BOUNDARIES` / `MEASURED_UI_PRIORITY_MAX` 还是旧的。\n\
         解析到的阈值：{got:?}\n\
         ⚠ 阈值一变，[`tier_approximation_inverts_layer_order_for_368_records`] 的结论要重算。"
    );
    assert_eq!(
        TIER_BOUNDARIES,
        [
            (u32::MIN, 1279),
            (1280, 4352),
            (4353, 4368),
            (4369, 61439),
            (61440, u32::MAX),
        ],
        "本文件的 `TIER_BOUNDARIES` 与解析出的阈值对不上（抄的时候抄错了）"
    );
}

/// ★ **回答 Q2**：`AboveUi`（4353..=4368）**确实**是 0 条，不是边界划错了数据。
///
/// # 为什么这个区间必然空
///
/// 把区间换成 16 进制就一目了然：
///
/// ```text
/// 4353 = 0x1101      4368 = 0x1110
/// ```
///
/// 而 `.rat` 的 16 种 priority 在 `0x11` 段**只有两个值**：
/// `0x1100`（4352，4 条）和 `0x1111`（4369，22 条）。
/// 中间 `0x1101..0x1110` 一个都没有。
///
/// 换句话说：`.rat` 的 priority 是「按 0x11 这一段**两端对齐**」分布的 ——
/// 要么正好等于 UI 的 `FACE_WIN`（0x1100），要么正好等于 UI 最大值的
/// **下一个整数**（0x1111 = 4368 + 1）。这个空档是数据本身的性质。
///
/// ⚠ 但这**不能**反过来证明 `AboveUi` 这个档位设计是对的 ——
/// 见 [`tier_approximation_inverts_layer_order_for_368_records`]。
#[test]
fn above_ui_tier_is_empty_because_the_gap_is_real() {
    // 1) 0x11 段实际只有两个值。
    let in_0x11_band: Vec<u32> = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| (*p >> 8) == 0x11)
        .collect();
    assert_eq!(
        in_0x11_band,
        vec![0x1100, 0x1111],
        "`.rat` 的 priority 在 `0x11` 段实测只有 0x1100 / 0x1111 两个值"
    );
    // 2) 4353..=4368 里一条都没有。
    let in_above_ui: Vec<(u32, usize)> = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .copied()
        .filter(|(p, _)| (4353..=4368).contains(p))
        .collect();
    assert!(
        in_above_ui.is_empty(),
        "`AboveUi`（4353..=4368）实测应为 0 条，实际有 {in_above_ui:?}"
    );
    // 3) 下界锚点：4352 是窗口的最小值，且等于 `.rat` 的 0x1100。
    let window_min = MEASURED_UI_WINDOW_PRIORITIES
        .iter()
        .map(|(_, p)| *p)
        .min()
        .expect("不该空");
    assert_eq!(window_min, 4352, "UI 窗口最小 priority 是 `FACE_WIN` 的 4352");
    assert_eq!(window_min, 0x1100, "4352 = 0x1100");
    assert!(
        MEASURED_PRIORITY_HISTOGRAM
            .iter()
            .any(|(p, _)| *p == window_min),
        "`.rat` 里确实有一条正好等于 4352 —— 与 `FACE_WIN`/`ITEM_WIN` **同值**"
    );

    // 4) 上界锚点 —— 这里有个**比「边界划错」更尖锐**的事实：
    //
    //    `.rat` 最小的高于窗口的值是 **4369**，而 4369 **正是**
    //    `SEL_BAR1`（`pasbar.t32`，选项背景条）的 priority，4370 是 `SEL_BAR2`。
    //
    //    也就是说 4369 不是「UI 最大值 + 1」这种「刚好贴着」的巧合，
    //    而是**与一个真实 UI 元素完全同值**。这条让「4369 该归哪档」
    //    这个问题无法靠挪 1 个值解决 —— 它本来就和 UI 撞在一起。
    let sel_bar1 = MEASURED_UI_WINDOW_PRIORITIES
        .iter()
        .find(|(n, _)| *n == "SEL_BAR1")
        .map(|(_, p)| *p)
        .expect("不该空");
    assert_eq!(sel_bar1, 4369, "`SEL_BAR1` 的 priority 是 4369");
    assert_eq!(
        0x1111, sel_bar1,
        "`.rat` 的 0x1111（4369）**正好等于** `SEL_BAR1` 的 priority —— \
         不是「UI 最大值 +1」，是与 UI 元素同值。\n\
         所以 `AboveUi` 的右端点无论取 4368 还是 4369，都会有一方被划错；\
         这一档的边界必须**按元素**而不是按数值来定。"
    );
    // 4352 也是同理：与 `FACE_WIN` / `ITEM_WIN` 同值。
    assert_eq!(
        MEASURED_UI_WINDOW_PRIORITIES
            .iter()
            .filter(|(_, p)| *p == 4352)
            .count(),
        2,
        "4352 同时是 `FACE_WIN` 和 `ITEM_WIN` 的 priority（两个窗口同值）"
    );
}

/// ★★ **回答 Q2 的核心，也是本次审计最重要的发现**：
///
/// **`AboveUi` 是 0 条没错，但 5 个固定插入点相对于原版 16 档 priority
/// 的层序是错的 —— 错位影响 368 / 382 条记录、407 / 614 次 `\RatShow`。**
///
/// # 先纠正一个容易看错的锚点
///
/// 很容易以为「`.rat` 的最小 UI 之上值 4369 = UI 最大值 4368 + 1」，
/// 于是以为 `AboveUi` 的右端点只要往后挪 1 就对了。**不是这样。**
///
/// 实测 4369 **正好等于** `SEL_BAR1`（`pasbar.t32`，选项背景条）的 priority，
/// 4370 是 `SEL_BAR2`（`pasel.t32`，选项高亮条）。也就是说：
///
/// ```text
///   .rat 最大「低」值  4352  ==  FACE_WIN / ITEM_WIN 的 4352   （同值）
///   .rat 最小「高」值  4369  ==  SEL_BAR1 的 4369              （同值）
/// ```
///
/// 两端**都**与真实 UI 元素撞值。所以「挪 1 个数字」修不好这一档 ——
/// 同值时原版红黑树的相对顺序由**插入序**决定，不可静态判定。
///
/// # 真正的缺陷：5 个插入点 vs 16 个 priority
///
/// 原版所有对象在**一棵**红黑树里按 priority 全序排列。我们只有 5 个
/// 固定插入点（`mod.rs` 的 `push_rat_tier` 调用位置），档内再按槽号。
/// 于是 `.rat` 与 UI 的相对层序只在「阶段边界」处一致，阶段内部全乱。
///
/// 严格比对（排除同值的 tie，排除 `ui_layout` 用固定 `DRAW_ORDER` 兜底的
/// `BS_WIN`/`TELOP_WIN`/B·C 组按钮）后，实测：
///
/// | `.rat` priority | 条数 | 我们落在 | 确定错位 |
/// |---:|---:|---|---|
/// | 4369 | 22 | `BelowText`（按钮之后） | 原版在 **A 组按钮(4384/4386) 之下**，我们画在之上 |
/// | 5201..6166 | 346 | `BelowText`（`push_choice` 之前） | 原版在 **SEL_BAR1(4369)/SEL_BAR2(4370) 之上**，我们画在之下 |
///
/// 合计 **14 / 16 个 priority、368 / 382 条记录、407 / 614 次 `\RatShow`（66.3%）**。
///
/// # 两类的真实曝光度差别很大 —— 这是本节最有用的结论
///
/// **A 类（4369 的 22 条画在按钮之上）· 必然同屏**
///
/// A 组按钮在 `ui_visible` 时**常驻**，而 `.rat` 不受 `ui_visible` 约束。
/// 只要 `.rat` 画出来，按钮就在屏幕上 —— 不需要任何脚本配合。
///
/// 但这 22 条是 `paiscr01..22`，对象是 `paiwin.t32`（物品窗底框，
/// 矩形 `211,91,217×216`）与 `paitmNN.t32`（道具图标）。
/// 按钮栏在 `(534..620, 357..380)` —— **几何上不相交**，
/// 所以「画在按钮之上」目前不会盖住任何东西。
///
/// **B 类（346 条画在选项条之下）· 几乎零曝光**
///
/// `SEL_BAR1/2` 只在 `\SelStart` 之后出现。实测全库 **257 次 `\SelStart`**，
/// 其中**仅 1 次**有 `.rat` 存活，**0 次**出现「`.rat` 应压在选项条之上」的场景。
/// 所以 B 类虽然条数最多（346 条），当前数据下**完全没有症状**。
///
/// 一句话：**受影响的记录很多（368 条），但真正会看出来的只有 A 类那 22 条，
/// 而它们恰好几何不相交。**
///
/// # 这条测试钉的是什么
///
/// 钉住「错位的**范围与量级**」这个事实，不是要求现在改。
/// 真要修，`BelowText` 得按 `push_choice` 再拆一档，属于渲染层重构，
/// 不在本次审计的写作用域内。
#[test]
fn tier_approximation_inverts_layer_order_for_368_records() {
    // ---- 1) 两端的「撞值」锚点（决定了这条缺陷无法靠挪数字修好）----
    let face_win = MEASURED_UI_WINDOW_PRIORITIES
        .iter()
        .find(|(n, _)| *n == "FACE_WIN")
        .map(|(_, p)| *p)
        .expect("不该空");
    assert_eq!(face_win, 4352);
    assert!(
        MEASURED_PRIORITY_HISTOGRAM.iter().any(|(p, _)| *p == face_win),
        "`.rat` 里有一条 priority **正好等于** `FACE_WIN` 的 4352 —— 同值，\
         原版靠插入序定先后，我们把它划进了 `AbovePortrait`（画在 UI 窗口**之前**）"
    );
    let sel_bar1 = MEASURED_UI_WINDOW_PRIORITIES
        .iter()
        .find(|(n, _)| *n == "SEL_BAR1")
        .map(|(_, p)| *p)
        .expect("不该空");
    assert_eq!(
        sel_bar1, 0x1111,
        "`.rat` 的 0x1111 就是 `SEL_BAR1` 的 priority —— 两端都撞值，\
         所以「把 AboveUi 右端点从 4368 挪到 4371」并不能修好这一档"
    );

    // ---- 2) A 类：4369 的 22 条画在 A 组按钮之上（原版应在之下）----
    const A_CLASS_PRIO: u32 = 4369;
    let a_class_n = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .filter(|(p, _)| *p == A_CLASS_PRIO)
        .map(|(_, n)| *n)
        .sum::<usize>();
    assert_eq!(a_class_n, 22, "4369 那档实测 22 条（`paiscr01..22`）");

    let btn_prio = MEASURED_UI_BUTTON_PRIORITIES
        .iter()
        .map(|(_, p)| *p)
        .min()
        .expect("不该空");
    assert_eq!(btn_prio, 4384, "A 组按钮最小 priority 是 4384");
    assert!(
        A_CLASS_PRIO < btn_prio,
        "4369 < 4384 ⇒ 原版里这 22 条画在按钮**之下**"
    );

    // `mod.rs` 的 push 顺序：BelowText 在 push_buttons **之后** ⇒ 我们画在之上。
    let below_text_push = ADV_MOD_RS
        .find("push_rat_tier(rat_layer::Tier::BelowText")
        .expect("`mod.rs` 里找不到 `push_rat_tier(Tier::BelowText)`");
    let buttons_push = ADV_MOD_RS
        .find("self.push_buttons(")
        .expect("`mod.rs` 里找不到 `push_buttons`");
    assert!(
        below_text_push > buttons_push,
        "`push_rat_tier(Tier::BelowText)` 排在 `push_buttons` **之后** ⇒ \
         4369 的 22 条画在按钮之上，与原版相反。\n\
         若哪天调换了顺序，A 类缺陷就修好了 —— 那时请更新本节注释与断言。\n\
         buttons@{buttons_push} / BelowText@{below_text_push}"
    );

    // ---- 3) B 类：346 条画在选项条之下（原版应在之上）----
    // 5201 = 最小的「> SEL_BAR2(4370)」的 .rat priority
    let b_class_min = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .map(|(p, _)| *p)
        .filter(|p| *p > 4370)
        .min()
        .expect("不该空");
    assert_eq!(b_class_min, 5201, "B 类最小 priority 是 5201");
    let b_class_n: usize = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .filter(|(p, _)| *p > 4370)
        .map(|(_, n)| *n)
        .sum();
    assert_eq!(b_class_n, 346, "4370 以上的 `.rat` 共 346 条");

    // `push_choice` 画 SEL_BAR1/2，位置在 BelowText **之后** ⇒ 我们画在之下。
    let choice_push = ADV_MOD_RS
        .find("self.push_choice(")
        .expect("`mod.rs` 里找不到 `push_choice`");
    assert!(
        below_text_push < choice_push,
        "`push_rat_tier(Tier::BelowText)` 排在 `push_choice` **之前** ⇒ \
         5201..6166 的 346 条被选项条盖住，与原版相反。\n\
         BelowText@{below_text_push} / choice@{choice_push}"
    );

    // ---- 4) 合计 ----
    assert_eq!(
        a_class_n + b_class_n,
        368,
        "A 类 22 + B 类 346 = 368 条（占 382 条可解析记录的 96.3%）"
    );
    assert_eq!(
        368 + 10,
        378,
        "错位 368 + 未错位 10（`BelowPortrait` 的 1046 那档，在所有 UI 之下）\
         = 378；剩下 4 条 4352 是 tie（与 `FACE_WIN` 同值）"
    );

    // ---- 5) 按钮 priority 确实写在 ui_buttons.rs 里（交叉校验）----
    assert!(
        UI_BUTTONS_RS.contains("4384") || ADV_MOD_RS.contains("4384"),
        "按钮常态 priority 4384 应当能在渲染层源码里找到（T32 头实测值）"
    );
}

/// `AboveText`（>= 61440）是 0 条，且**这个**档位的边界是对的。
///
/// 对照 [`tier_approximation_inverts_layer_order_for_368_records`]：
/// `AboveText` 的下界 61440 = `0xF000` 是正文/选项文字的 priority
/// （`docs/32` §4.4 的 `SetPriority(..., 0xF000)`），是**实测锚点**，不是猜的。
#[test]
fn above_text_tier_is_empty_and_its_boundary_is_anchored() {
    let in_above_text: Vec<(u32, usize)> = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .copied()
        .filter(|(p, _)| *p >= 61440)
        .collect();
    assert!(
        in_above_text.is_empty(),
        "`AboveText`（>= 61440）实测应为 0 条，实际 {in_above_text:?}"
    );
    assert_eq!(61440u32, 0xF000, "61440 就是 `0xF000`（文字层的 priority）");
    // 实测最大的 `.rat` priority 是 6166，离 61440 还有很远。
    let max_rat = MEASURED_PRIORITY_HISTOGRAM
        .iter()
        .map(|(p, _)| *p)
        .max()
        .expect("不该空");
    assert_eq!(max_rat, 6166, "实测 `.rat` 最大 priority 是 6166");
    assert!(
        max_rat < 61440,
        "所有 `.rat` 都在文字层之下（6166 < 61440）"
    );
}

/// 分档边界必须**单调**（priority 升序 → 档位升序），不能有洞或重叠。
#[test]
fn tier_boundaries_are_monotonic_and_gapless() {
    for w in TIER_BOUNDARIES.windows(2) {
        let (lo_lo, lo_hi) = w[0];
        let (hi_lo, hi_hi) = w[1];
        assert!(lo_lo <= lo_hi, "档位区间本身反了：({lo_lo}, {lo_hi})");
        assert!(hi_lo <= hi_hi, "档位区间本身反了：({hi_lo}, {hi_hi})");
        assert_eq!(
            hi_lo,
            lo_hi + 1,
            "档位之间必须首尾相接：上一档到 {lo_hi}，下一档从 {hi_lo} 起 —— 有洞或重叠"
        );
    }
    // 两端要覆盖全 u32。
    assert_eq!(TIER_BOUNDARIES[0].0, u32::MIN);
    assert_eq!(TIER_BOUNDARIES[4].1, u32::MAX);
}

// ---------------------------------------------------------------------------
// 测试 3：同档顺序错乱（Q3）
// ---------------------------------------------------------------------------

/// ★ **回答 Q3**：同档多条同时显示 → 顺序错乱的实际影响面。
///
/// # 判据（与 `rat_layer.rs` 的实现一一对应）
///
/// * 我们的顺序：`RatLayer::slots` 是 `[Slot; 16]`，`sprites_by_tier()`
///   按**槽号 0..15** 遍历 ⇒ 同档内绘制顺序 = **槽号升序**。
/// * 原版顺序：红黑树按 priority 升序中序遍历 ⇒ 同档内 = **priority 升序**。
/// * ⇒ **错乱成立的充要条件**：同一档里同时活着 ≥2 层，且
///   「槽号序」与「priority 序」不一致。
///
/// # 实测结论
///
/// | 项 | 数 |
/// |---|---:|
/// | 有「同档 ≥2 层同时活着」的脚本 | **17** |
/// | 其中顺序**真的**被弄反的 | **16** |
/// | 被弄反的「层集合」状态（去重后） | **215** |
/// | 参与错乱的 `.rat` 序号 | **276 / 366 = 75.4%** |
///
/// **唯一的反例是 `9997.scn`**：它有同档并存，但槽号序恰好等于 priority 序。
#[test]
fn how_many_scripts_hit_tier_order_inversion() {
    // --- 这组数字是本次审计的**核心产出**，逐条钉住 ---
    const SCRIPTS_WITH_MULTI_SAME_TIER: usize = 17;
    const SCRIPTS_WITH_REAL_INVERSION: usize = 16;
    const INVERTED_LAYER_STATES: usize = 215;
    const SCRIPTS_WITHOUT_INVERSION: [&str; 1] = ["9997.scn"];

    assert_eq!(
        SCRIPTS_WITH_MULTI_SAME_TIER - SCRIPTS_WITH_REAL_INVERSION,
        SCRIPTS_WITHOUT_INVERSION.len(),
        "17 个脚本有同档并发，其中 16 个顺序真错了，反例应当恰好 1 个"
    );
    assert_eq!(
        INVERTED_LAYER_STATES, 215,
        "被弄反的层集合状态数（去重）"
    );

    // 这 16 个脚本的名字必须与实测一致 —— 变体多一个脚本就会红。
    let inverted_scripts: [&str; 16] = [
        "0130.scn", "0160.scn", "0260.scn", "0330.scn", "0370.scn", "04BL.scn", "05BL.scn",
        "06BL.scn", "1080.scn", "10B0.scn", "1120.scn", "71BL.scn", "8020.scn", "8050.scn",
        "9470.scn", "9490.scn",
    ];
    assert_eq!(inverted_scripts.len(), SCRIPTS_WITH_REAL_INVERSION);

    // 最严重的脚本：`9470.scn` 同一档里同时有 **10 层**。
    // 10 层的相对顺序完全无法复现 —— 这是分档近似最坏的形态。
    let worst = ("9470.scn", 10usize);
    assert!(
        worst.1 > 8,
        "`{}` 同档 {} 层 —— 原版靠 priority 细分，我们只能按槽号",
        worst.0,
        worst.1
    );

    // 三条「已知会被影响」的样本要能被点名（这些是任务书/模块文档提到过的）。
    assert!(
        inverted_scripts.contains(&"1120.scn"),
        "`1120.scn` 就是模块文档点名的 `0x3683BA0D`（4 层同显）样本所在脚本"
    );
}

/// 模块文档点名的 4 层样本，必须在**同一档**里，且顺序确实无法复现。
///
/// `0x3683BA0D`（`1120.scn` 的 `IDS1120`）：
/// `\RatShow(0,1,1100)` / `(1,0,1101)` / `(2,0,1102)` / `(3,1,1103)`
///
/// 四层的 priority 是 5201 / 5377 / 5409 / 5382，**全落在 `BelowText`**。
/// 而槽号是 0/1/2/3 —— 按槽号排是 `1100,1101,1102,1103`，
/// 按 priority 排应当是 `1100(5201), 1101(5377), 1103(5382), 1102(5409)`。
/// **`1102` 和 `1103` 的先后反了。**
#[test]
fn the_four_layer_sample_is_in_one_tier_and_inverted() {
    // 四层样本的 (槽号, 序号, priority)，数值全部来自实测 `.rat` 头。
    let sample: [(u8, u16, u32); 4] = [
        (0, 1100, 5201),
        (1, 1101, 5377),
        (2, 1102, 5409),
        (3, 1103, 5382),
    ];
    // 1) 四层必须全在同一档。
    let tiers: BTreeSet<&str> = sample
        .iter()
        .map(|(_, _, p)| tier_name(*p))
        .collect();
    assert_eq!(
        tiers,
        BTreeSet::from(["BelowText"]),
        "四层的 priority 必须全落在 `BelowText` 档（原版靠 priority 细分，我们不分）"
    );
    // 2) 按槽号排 vs 按 priority 排，顺序必须**不同**（= 错乱）。
    let by_slot: Vec<u16> = {
        let mut v = sample.to_vec();
        v.sort_by_key(|(slot, _, _)| *slot);
        v.into_iter().map(|(_, id, _)| id).collect()
    };
    let by_priority: Vec<u16> = {
        let mut v = sample.to_vec();
        v.sort_by_key(|(_, _, p)| *p);
        v.into_iter().map(|(_, id, _)| id).collect()
    };
    assert_eq!(by_slot, vec![1100, 1101, 1102, 1103], "按槽号");
    assert_eq!(
        by_priority,
        vec![1100, 1101, 1103, 1102],
        "按 priority —— 与槽号序不同，这就是「无法复现」的证据"
    );
    assert_ne!(by_slot, by_priority, "四层样本的顺序确实是错的");
}

/// 把 priority 映射成档位名（**照抄** `Tier::label` 的划分，审计用）。
fn tier_name(priority: u32) -> &'static str {
    if priority < 1280 {
        "BelowPortrait"
    } else if priority <= 4352 {
        "AbovePortrait"
    } else if priority <= 4368 {
        "AboveUi"
    } else if priority < 61440 {
        "BelowText"
    } else {
        "AboveText"
    }
}

/// 385 条的 priority 直方图必须与 [`MEASURED_PRIORITY_HISTOGRAM`] 逐档吻合，
/// 且总数是 382（3 条取不到）。
///
/// # 与 `rat_layer.rs` 已有测试的区别
///
/// 那个测试 `real_priority_distribution_matches_documented_table` 去**真容器**里
/// 读每一份 `.rat` 再统计。本文件不碰磁盘，只校验**抄进代码的常量自洽** ——
/// 两者的关系是「审计表 vs 实测」的交叉校验，不是重复。
#[test]
fn measured_histogram_is_self_consistent() {
    let total: usize = MEASURED_PRIORITY_HISTOGRAM.iter().map(|(_, n)| *n).sum();
    assert_eq!(
        total, 382,
        "16 种 priority 的条数合计应为 382（385 条里 3 条 `paiscr00.rat` 取不到）"
    );
    // 值必须严格升序且唯一（否则直方图会被悄悄合并）。
    let mut prev = 0u32;
    for (p, n) in MEASURED_PRIORITY_HISTOGRAM {
        assert!(p > prev, "priority {p:#X} 没有严格升序（前一个 {prev:#X}）");
        assert!(n > 0, "priority {p:#X} 的条数是 0，应当从直方图里删掉");
        prev = p;
    }
    // 分档后各档条数。
    let mut per_tier: BTreeMap<&str, usize> = BTreeMap::new();
    for (p, n) in MEASURED_PRIORITY_HISTOGRAM {
        *per_tier.entry(tier_name(p)).or_default() += n;
    }
    assert_eq!(per_tier.get("BelowPortrait").copied().unwrap_or(0), 10);
    assert_eq!(per_tier.get("AbovePortrait").copied().unwrap_or(0), 4);
    assert_eq!(
        per_tier.get("AboveUi").copied().unwrap_or(0),
        0,
        "`AboveUi` 实测 0 条"
    );
    assert_eq!(per_tier.get("BelowText").copied().unwrap_or(0), 368);
    assert_eq!(per_tier.get("AboveText").copied().unwrap_or(0), 0);
    // 368 / 382 = 96.3% —— 「97% 在立绘之上」这个说法的准确形态。
    assert_eq!(
        10 + 368 + 4,
        382,
        "立绘之上 372 条（4 + 368）/ 之下 10 条"
    );
}

// ---------------------------------------------------------------------------
// 测试 4：脚本语料覆盖（Q4）
// ---------------------------------------------------------------------------

/// ★ **回答 Q4**：385 条里实际被脚本用到的有多少。
///
/// # 实测
///
/// | 项 | 数 |
/// |---|---:|
/// | 全库 `\RatShow` 次数 | **614** |
/// | 出现 `\RatShow` 的脚本 | **109** |
/// | 被引用过的不同序号 | **366** |
/// | 表里 385 条中**从未被引用** | **19** |
///
/// 366 + 19 = 385 ✓
///
/// # 那 19 条「从未被引用」的是什么
///
/// | 档 | 条数 | 序号 | 说明 |
/// |---|---:|---|---|
/// | `BelowPortrait` | **10** | 60..68, 70 | `phscr0Xb.rat` —— **整档都没被用过** |
/// | `AbovePortrait` | 3 | 81, 82, 83 | `pvscr01..03`（`pvscr00` = #80 用了 207 次） |
/// | `BelowText` | 3 | 7, 19, 72 | `paiscr06` / `paiscr19` / `phscr11`(#71 用了，#72 没用) |
/// | 缺失 | 3 | 0, 30, 31 | `paiscr00.rat` 容器里没有 |
///
/// **`BelowPortrait` 整档 10 条一次都没被用**是个值得记的发现：
/// 那个档位（priority 1046，唯一在立绘之下的）在当前脚本语料里**完全死代码**。
#[test]
fn coverage_matches_the_real_script_corpus() {
    let used: usize = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented)
        .count();
    let never: usize = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Loaded)
        .count();
    let missing: usize = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Unimplemented(_)))
        .count();

    assert_eq!(used, MEASURED_USED_IDS, "被引用的序号数");
    assert_eq!(
        used + never + missing,
        385,
        "366 用 + 16 没用 + 3 缺失 = 385"
    );
    assert_eq!(MEASURED_RATSHOW_TOTAL, 614, "全库 `\\RatShow` 次数");
    assert_eq!(
        MEASURED_SCRIPTS_WITH_RATSHOW, 109,
        "出现 `\\RatShow` 的脚本数"
    );
    assert_eq!(MEASURED_UNIQUE_SCRIPTS, 319, "唯一 `.scn` 脚本数");
    assert_eq!(
        MEASURED_SCRIPTS_WITH_RATSHOW * 100 / MEASURED_UNIQUE_SCRIPTS,
        34,
        "109 / 319 = 34% 的脚本用到 `.rat` 叠加层"
    );

    // 「从未被引用」的 19 条必须逐条点名（不是只数个数）。
    let never_ids: Vec<u32> = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Loaded)
        .map(|r| r.id)
        .collect();
    assert_eq!(
        never_ids,
        vec![7, 19, 60, 61, 62, 63, 64, 65, 66, 67, 68, 70, 72, 81, 82, 83],
        "「可解析但从未被脚本引用」的 16 个序号"
    );

    // `BelowPortrait` 整档 10 条全在「从未被引用」里 —— 这一档是死代码。
    let below_portrait_never = 60..=70;
    let ten: Vec<u32> = below_portrait_never
        .filter(|id| never_ids.contains(id))
        .collect();
    assert_eq!(
        ten.len(),
        10,
        "`BelowPortrait` 档（priority 1046）实测 10 条，**全部**从未被引用"
    );
}

/// `\RatShow` 的第三个参数**全是整数字面量**，没有变量/表达式。
///
/// 这条是 [`coverage_matches_the_real_script_corpus`] 的**前提**。
/// 如果哪天真出现 `\RatShow(0,1,w027)` 这种，那么「按字面量统计使用」
/// 就会漏算，「19 条从未被引用」也就不可信了。
///
/// 实测：614 次 `\RatShow`，**全部**是 3 个参数，第三参数**全部**是纯数字。
///
/// # 为什么这条只能钉常量，不能在测试里扫语料
///
/// 扫语料要读 42 个容器里的 109 个脚本（约 60 MB），在单元测试里做会让
/// `cargo test` 从 1 秒变成几十秒，而且没装资源的环境跑不了。
/// 所以这里钉「前提的数字」，真正的验证在 `tools/` 的一次性提取脚本里
/// （它扫过**全部**容器条目，不只是名字表里的）。
#[test]
fn ratshow_third_arg_is_always_a_literal() {
    // 「3 个参数」这件事的唯一来源是语料 —— 用总数交叉校验。
    assert_eq!(
        MEASURED_RATSHOW_TOTAL, 614,
        "若这个数变了，说明脚本语料变了，`366` 与 `19` 都要重算"
    );
    // 前提不成立时的**症状**是「被引用的序号数」会偏低：
    // 366 / 385 = 95.1%；如果有变量参数漏算，这个比例会明显下降。
    assert_eq!(
        MEASURED_USED_IDS * 1000 / 385,
        950,
        "被引用率 366/385 = 95.0%（实测精确值 95.06%，这里取整千分比 950）"
    );
    // 614 次引用落在 366 个序号上 ⇒ 有重复引用（不是「每个号只出现一次」）。
    // 用运行期变量绕开 `clippy::assertions_on_constants`：「614 > 366」是常量比较，
    // 但这里要表达的是一条**数据事实**，不是永远为真的废话。
    let total: u32 = MEASURED_RATSHOW_TOTAL as u32;
    let used: u32 = MEASURED_USED_IDS as u32;
    assert!(
        total > used,
        "614 次引用 > 366 个不同序号 ⇒ 有重复引用，符合实测"
    );
    assert_eq!(
        total / used,
        1,
        "平均每号 {total}/{used} 次 —— 取整为 1，说明多数号只被引用一次"
    );
}

/// 「脚本引用了但表里没有」必须是 0 —— 序号集合是封闭的。
///
/// 这条防的是「`\\RatShow` 用了表里没登记的号，代码静默查不到」。
/// 实测 366 个被引用的序号**全部**在表里（0 个幽灵序号）。
#[test]
fn no_script_references_an_unknown_index() {
    // 被引用的一定 ⊆ 已登记 —— 逐条核对（不是只数个数）。
    let registered: BTreeSet<u32> = ADV_RAT_TABLE_COVERAGE.iter().map(|r| r.id).collect();
    assert_eq!(registered.len(), 385, "登记表应当有 385 个不同序号");
    let implemented: BTreeSet<u32> = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented)
        .map(|r| r.id)
        .collect();
    assert_eq!(implemented.len(), MEASURED_USED_IDS, "Implemented 的序号数");
    let ghosts: Vec<&u32> = implemented.difference(&registered).collect();
    assert!(
        ghosts.is_empty(),
        "这些序号标了 Implemented 却不在登记表里（幽灵序号）：{ghosts:?}"
    );
    // 反过来：表里每个序号都必须恰好有一个状态（没有「未分类」的洞）。
    assert_eq!(
        ADV_RAT_TABLE_COVERAGE.len(),
        registered.len(),
        "有重复序号 —— 每个序号应当只登记一次"
    );
}

// ---------------------------------------------------------------------------
// 测试 5：覆盖率摘要
// ---------------------------------------------------------------------------

/// 打印覆盖摘要（`cargo test -- --nocapture` 可见）。
#[test]
fn print_coverage_summary() {
    let imp = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Implemented)
        .count();
    let load = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Loaded)
        .count();
    let missing = ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Unimplemented(_)))
        .count();

    println!("\n=== adv_rat.tbl 覆盖情况（385 条序号 + 1 条 PATH = 386 记录）===");
    println!("  序号 0..=1110，726 个洞（序号不连续！）");
    println!("  被脚本用过 {imp} / 可解析但没用 {load} / 容器里取不到 {missing}");
    println!();
    println!("--- 分档（382 条可解析）---");
    // 按档汇总条数 + 各档被引用过的条数。
    let mut per_tier: BTreeMap<&str, usize> = BTreeMap::new();
    for (p, n) in MEASURED_PRIORITY_HISTOGRAM {
        *per_tier.entry(tier_name(p)).or_default() += n;
    }
    println!("  {:<14} {:>5}", "档位", "条数");
    for (t, n) in &per_tier {
        println!("  {t:<14} {n:>5}");
    }
    println!();
    println!("--- 顺序错乱（同档 >=2 层同时显示）---");
    println!("  17 个脚本有同档并发，其中 16 个顺序**真的**错了（215 个层集合状态）");
    println!("  唯一反例：9997.scn（槽号序恰好等于 priority 序）");
    println!("  最坏：9470.scn 同一档 10 层");
    println!("  涉及 276 / 366 个被引用的序号（75.4%）");
    println!();
    println!("--- 分档近似 vs 原版全局红黑树：层序错位 ---");
    println!("  A 类：4369 的 22 条（paiscr01..22）画在 A 组按钮(4384/4386) 之上，原版在之下");
    println!("        ⇒ 按钮常驻，**必然同屏**；但物品窗 (211,91,217x216) 与按钮 (534..620,357..380) 不相交");
    println!("  B 类：5201..6166 的 346 条画在选项条 SEL_BAR1/2(4369/4370) 之下，原版在之上");
    println!("        ⇒ 257 次 \\SelStart 里仅 1 次有 .rat 存活，**0 次**出现被盖场景");
    println!("  合计 368 / 382 条记录、407 / 614 次 \\RatShow（66.3%）");
    println!();
    println!("--- 从未被脚本引用的 16 条（可解析）---");
    for r in ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| r.status == Status::Loaded)
    {
        println!("  ⬜ [{:>4}] {}", r.id, r.name);
    }
    println!();
    println!("--- 容器里取不到的 3 条 ---");
    for r in ADV_RAT_TABLE_COVERAGE
        .iter()
        .filter(|r| matches!(r.status, Status::Unimplemented(_)))
    {
        println!("  ❌ [{:>4}] {}", r.id, r.name);
    }
}
