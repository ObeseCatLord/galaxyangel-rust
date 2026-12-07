//! 说话人名字表：编号 → 人名。
//!
//! # 数据来源
//!
//! `ga_base.tbl:BASE.ADV_SYS` → `dat\gadat000.pak+adv_sys.tbl`
//! → 该表的 `SPEAKER` 段，70 条记录。
//!
//! 键是 3 位十进制编号字符串（`"001"`、`"020"`、`"070"` …），
//! 值是 **GBK 编码**的人名，例如：
//!
//! ```text
//!   001 = 塔克特          (GBK CB FE BF CB CC D8)
//!   002 = 梅尔优
//!   003 = 兰花
//!   004 = 薄荷
//!   005 = 佛特
//!   010 = 夏多漾
//!   011 = 希瓦
//!   020 = 船员
//!   030 = 对立的作业员
//! ```
//!
//! # 为什么不在代码里写死
//!
//! 名表是**游戏数据**，不是程序常量。写死有两个坏处：
//! 1. 汉化版/日文版的人名不同
//! 2. mod 想改名做不到
//!
//! 所以一律从表里读，代码里一个人名都不出现。
//!
//! # 和脚本的关系
//!
//! `.scn` 的对话块里说话人是**编号**（`@1(` 那行的参数），
//! 之前没解出名表时只能显示 `#1`；现在能显示「塔克特」了。

// 2026-12-04：已接入 `--adv` 模式（`modes/adv.rs` 的 `load_speaker_names`
// → `AdvScene::speakers` → `adv_text::render_adv_layer_typed`）。
// `parse` / `get_or_placeholder` / `len` 现在都有真实调用点；
// 只剩 `is_empty` 是给 clippy 的 `len_without_is_empty` 配对的，保留。
#![allow(dead_code, reason = "is_empty 与 len 配对；其余成员已被 --adv 模式调用")]

use std::collections::HashMap;

/// 说话人名字表。
pub struct SpeakerNames {
    /// 编号 → 名字。编号是脚本里给的那个整数。
    names: HashMap<u32, String>,
}

impl SpeakerNames {
    /// 从 `adv_sys.tbl` 的原始字节解析。
    ///
    /// 只读 `SPEAKER` 段，其他段忽略。
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        let tbl = fmt_tbl::Iidx::parse(data).map_err(|e| format!("解析 adv_sys.tbl 失败：{e}"))?;

        let mut names = HashMap::new();
        for e in tbl.entries_in("SPEAKER") {
            // 键是 "001" 这种十进制字符串
            let Some(key) = e.name else { continue };
            let Ok(id) = key.trim().parse::<u32>() else {
                continue;
            };
            // 值是 GBK 字节
            let name = decode_gbk(e.value);
            if !name.is_empty() {
                names.insert(id, name);
            }
        }

        if names.is_empty() {
            return Err("SPEAKER 段里一条有效记录都没有".to_string());
        }
        Ok(Self { names })
    }

    #[cfg(test)]
    pub fn from_pairs(pairs: &[(u32, &str)]) -> Self {
        Self {
            names: pairs.iter().map(|&(id, s)| (id, s.to_owned())).collect(),
        }
    }

    /// 查名字。查不到返回 `None`（调用方可决定显示 `#n` 还是留空）。
    pub fn get(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(|s| s.as_str())
    }

    /// 查名字，查不到就用 `#n` 占位（保持旧行为）。
    ///
    /// 这样即使将来遇到名表里没有的编号，界面也不会空白。
    pub fn get_or_placeholder(&self, id: u32) -> String {
        match self.get(id) {
            Some(n) => n.to_string(),
            None => format!("#{id}"),
        }
    }

    /// 表里有多少个名字。
    pub fn len(&self) -> usize {
        self.names.len()
    }

    /// 是否为空（构造时已排除，留着满足 clippy）。
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// GBK 解码。用 `fmt_font` 已有的解码器，不重复实现。
///
/// 失败时退回 Latin-1（不丢信息），这样至少不会 panic。
///
/// # 🔴 只裁 ASCII 空白，**不能**用 `str::trim()`
///
/// `str::trim()` 按 Unicode `White_Space` 裁，而 **U+3000（表意空格）属于该集合**。
///
/// 实测（`rustc` 直接跑）：`"\u{3000}".trim().len() == 0`，即**整串被吃光**。
///
/// 而 `adv_sys.tbl` 的 **`094` 号说话人的值就是单个 U+3000**
/// （GBK `A1 A1`，语义是「旁白」）—— 用 `trim()` 会把这条记录变成空串，
/// 后续 `names.get(94)` 拿到 `None`，于是 **119 次旁白（分布在 67 个脚本里）
/// 会在说话人栏显示字面的 `#94`**。
///
/// 这个 bug 存在了很久没被发现，因为单元测试用的是
/// `assert!(sp.len() >= 60)` 这种宽松断言 —— 69 条也满足 `>= 60`。
/// 见 `docs/61-Speaker键范围核查.md` §6。
///
/// 现在改成只裁 ASCII 空白与 NUL：那些是真实的填充字节，
/// 而 U+3000 是**内容**，必须保留。
fn decode_gbk(bytes: &[u8]) -> String {
    let (s, _consumed) = fmt_font::gbk::decode_script_text(bytes);
    if s.is_empty() && !bytes.is_empty() {
        // 全解码失败：退回 Latin-1 保证不丢字节
        return bytes.iter().map(|&b| b as char).collect();
    }
    s.trim_matches(|c: char| c.is_ascii_whitespace() || c == '\0')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 真数据：从容器里读 adv_sys.tbl，验证几个已知角色名。
    #[test]
    fn real_speaker_table_has_known_names() {
        let dir = fmt_hub::data_dir();
        if !dir.is_dir() {
            return;
        }
        let Ok(arch) = fmt_hub::HubArchive::open(&dir, 0) else {
            return;
        };
        let Some(entry) = arch.find_by_hash(nametable::filehash("adv_sys.tbl")) else {
            return;
        };
        let Ok(bytes) = arch.read_all(entry) else {
            return;
        };
        let Ok(sp) = SpeakerNames::parse(&bytes) else {
            panic!("adv_sys.tbl 的 SPEAKER 段应能解析");
        };

        // 70 条记录（实测）。
        //
        // 🔴 这里原来是 `assert!(sp.len() >= 60)` —— **宽松断言掩盖了真 bug**：
        // `094` 号的值是单个 U+3000，被 `str::trim()` 吃掉后整条消失，
        // 于是只有 69 条，但仍然满足 `>= 60`，测试照样绿。
        // 现在钉死为**精确 70**，少一条就红。
        assert_eq!(
            sp.len(),
            70,
            "adv_sys.tbl 的 SPEAKER 段实测 70 条（docs/61 §2），实际 {}",
            sp.len()
        );

        // 🔴 `094` = 单个 U+3000，语义是「旁白」，用了 119 次（67 个脚本）。
        // 这条专门防 `decode_gbk` 里那个 `trim()` 回归。
        assert_eq!(
            sp.get(94),
            Some("\u{3000}"),
            "094 号说话人的值是单个表意空格 U+3000（旁白）。\
             若这里拿不到，说明 decode_gbk 又用了 str::trim() —— \
             那会让 119 次旁白显示成字面的 #94"
        );

        // 前 5 个主角
        assert_eq!(sp.get(1), Some("塔克特"));
        assert_eq!(sp.get(2), Some("梅尔优"));
        assert_eq!(sp.get(3), Some("兰花"));
        assert_eq!(sp.get(4), Some("薄荷"));
        assert_eq!(sp.get(5), Some("佛特"));

        // 复数名字（注意 020/021/022 是「船员A/B/C」，不是同名）
        assert_eq!(sp.get(20), Some("船员A"));
        assert_eq!(sp.get(21), Some("船员B"));
        assert_eq!(sp.get(22), Some("船员C"));
        assert_eq!(sp.get(30), Some("对立的作业员"));
    }

    /// 编号不存在时用 `#n` 占位，不 panic。
    #[test]
    fn missing_speaker_falls_back_to_placeholder() {
        let sp = SpeakerNames {
            names: HashMap::new(),
        };
        assert_eq!(sp.get(999), None);
        assert_eq!(sp.get_or_placeholder(999), "#999");
    }

    /// 有名字时不该出现 `#`。
    #[test]
    fn known_speaker_has_no_hash_prefix() {
        let mut m = HashMap::new();
        m.insert(2u32, "梅尔优".to_string());
        let sp = SpeakerNames { names: m };
        assert_eq!(sp.get_or_placeholder(2), "梅尔优");
        assert!(!sp.get_or_placeholder(2).starts_with('#'));
    }
}
