//! 从 `.rat` 收集它引用的贴图名，以及「哪个对象真正提供像素」。
//!
//! # `lMaster` 到底是什么（这决定了本模块的全部逻辑）
//!
//! `Object::l_master != -1` 表示这个对象**复制另一个对象的像素**
//! （反编译：`CGMan::CopyGObj(obj_list[l_master])`，见 `docs/28` §4.2）。
//! 它不是层级关系 —— 副本**有自己的关键帧**，只是不自己去开图。
//!
//! 实测（`pkscr01.rat` 最典型）：
//!
//! ```text
//! obj2 pkchap01.tbm  lMaster=-1   ← 真身，负责开图
//! obj3 pkchap01.tbm  lMaster= 2   ← 副本
//! obj4 pkchap01.tbm  lMaster= 2   ← 副本
//! obj5 pkchap01.tbm  lMaster= 2   ← 副本
//! ```
//!
//! 副本的 `name` **恰好和真身同名**（958 张样本里都如此），
//! 所以「用副本自己的名字」和「用真身的名字」在这批数据上结果相同。
//! 本模块仍然**沿链解析**，原因有两个：
//!
//! 1. 名字相同是**观察**不是**保证**。哪天某张 `.rat` 里副本的名字是空的/陈旧的，
//!    照着名字去找就会静默拿到「没有这张图」，而照 `lMaster` 走永远是对的；
//! 2. 解析一次就能回答「这 4 个对象其实只该上传 1 张图」，
//!    这正是调用方做纹理去重时需要的答案。
//!
//! # `lParent` 为什么不在这里处理
//!
//! `lParent` 是**分组**（把对象挂进父对象所在的组、组计数 +1），
//! **不复制像素、也不共享关键帧**。既然贴图来源和变换都不继承，
//! 它在「收集贴图」这件事上没有任何作用 —— 所以本模块完全不看它。
//! 渲染侧同理（见 [`crate::plan`]）。

use fmt_rat::Rat;

/// 沿 `lMaster` 链找出**真正提供像素**的对象下标。
///
/// 返回的对象满足「自己 `lMaster == -1`」或者「链已不可信」。
///
/// 之所以公开：调用方排查「为什么两个对象长得一样」时需要它 ——
/// 「obj5 其实在画 obj2 的图」这件事只有查链才看得出来。
///
/// 防御：
/// * `l_master` 越界（真实数据里 0 例，但格式层不做越界假设）→ 停在当前对象；
/// * 环（`a → b → a`）→ 走 `objects.len()` 步后强制停，**不会死循环**。
///   真实数据里 `l_master` 恒指向更小的下标（反编译也是先建真身再复制），
///   所以环只可能出现在被改坏的数据里；但「可能死循环」的代码不该进渲染路径。
pub fn pixel_source(rat: &Rat, index: usize) -> usize {
    let objs = rat.objects();
    let n = objs.len();
    let mut cur = index;
    // 步数上限 = 对象数：合法的链最长也不可能超过它
    for _ in 0..n {
        let Some(obj) = objs.get(cur) else {
            return index;
        };
        let master = obj.l_master;
        if master < 0 || master as usize >= n || master as usize == cur {
            return cur;
        }
        cur = master as usize;
    }
    // 环或超长链：退回原对象，宁可多上传一张图也不要卡死
    index
}

/// 从一张 RAT 收集它引用的全部贴图名，**去重、保持首次出现顺序**。
///
/// 顺序是「按对象数组顺序、以 `lMaster` 解析后的像素来源名去重」。
/// 保持首次出现顺序而不是排序，有两个原因：
/// * 调用方常拿返回的下标当纹理槽位，稳定 = 不抖动；
/// * 顺序本身就是「谁先画谁后画」的信息，排序会把这个信息抹掉。
///
/// # 是否过滤 `.prm` / `.tan`
///
/// **不过滤**。它们是特效参数不是贴图（`fmt_image::Header::parse` 会拒绝），
/// 但仍然出现在 `objects` 里、仍然有自己的关键帧 —— 由本层替调用方决定
/// 「这不是图，跳过」等于把格式知识藏起来。调用方用
/// [`SceneQuad::visible`](crate::SceneQuad::visible) 或
/// [`Object::extension`](fmt_rat::Object::extension) 自行判断即可。
///
/// # 例子（真实数据）
///
/// ```text
/// pkscr01.rat（10 个对象，含 4 个 pkchap01 副本 + 4 个 pkttl01 副本）
///   → ["pkbase00.tbm", "pkeff00.prm", "pkchap01.tbm", "pkttl01.tbm"]   ← 只有 4 个
/// ```
pub fn collect_textures(rat: &Rat) -> Vec<String> {
    let objs = rat.objects();
    let mut out: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for i in 0..objs.len() {
        let name = &objs[pixel_source(rat, i)].name;
        if name.is_empty() {
            // 空名字：真实数据里没出现，但不要往表里塞一个「空贴图」
            continue;
        }
        let key = name.to_ascii_lowercase();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(name.clone());
    }
    out
}

#[cfg(test)]
mod text_tests {
    use fmt_rat::Rat;

    use super::{collect_textures, pixel_source};

    /// 造一张最小的 RAT：手工拼字节，不依赖任何真实数据。
    ///
    /// 参数是 `(名字, lParent, lMaster)`，每个对象给 1 个关键帧（全 0）。
    fn build(objs: &[(&str, i32, i32)]) -> Rat {
        let mut b = Vec::new();
        b.extend_from_slice(b"RAT ");
        b.extend_from_slice(&60u16.to_le_bytes()); // fps
        b.extend_from_slice(&0u16.to_le_bytes()); // state16
        b.extend_from_slice(&100u32.to_le_bytes()); // frame
        b.extend_from_slice(&10u16.to_le_bytes()); // fade_in
        b.extend_from_slice(&20u16.to_le_bytes()); // fade_out
        b.extend_from_slice(&0u32.to_le_bytes()); // priority
        b.extend_from_slice(&(objs.len() as u32).to_le_bytes());

        for (name, parent, master) in objs {
            let mut rec = [0u8; 32];
            let bytes = name.as_bytes();
            let n = bytes.len().min(31);
            rec[..n].copy_from_slice(&bytes[..n]);
            b.extend_from_slice(&rec);
            b.extend_from_slice(&parent.to_le_bytes());
            b.extend_from_slice(&master.to_le_bytes());
            b.extend_from_slice(&0x3000u32.to_le_bytes()); // state
            b.extend_from_slice(&(-1i32).to_le_bytes()); // buttonID
            b.extend_from_slice(&0i32.to_le_bytes()); // centerX
            b.extend_from_slice(&0i32.to_le_bytes()); // centerY
        }
        for (i, _) in objs.iter().enumerate() {
            b.extend_from_slice(&(i as u32).to_le_bytes()); // owner
            b.extend_from_slice(&1u32.to_le_bytes()); // keyCount
            b.extend_from_slice(&[0u8; 40]); // 1 个全 0 的关键帧
        }
        Rat::parse(&b).expect("手工构造的 RAT 必须合法")
    }

    #[test]
    fn collects_names_in_first_appearance_order() {
        let rat = build(&[("a.tbm", -1, -1), ("b.t32", -1, -1), ("c.t32", -1, -1)]);
        assert_eq!(collect_textures(&rat), ["a.tbm", "b.t32", "c.t32"]);
    }

    #[test]
    fn duplicates_are_collapsed_keeping_the_first_spelling() {
        let rat = build(&[("Pkchap01.tbm", -1, -1), ("pkchap01.tbm", -1, 0)]);
        // 大小写不同但同一张图 → 只留首次出现的拼写
        assert_eq!(collect_textures(&rat), ["Pkchap01.tbm"]);
    }

    #[test]
    fn master_chain_resolves_to_the_real_pixel_owner() {
        // obj1/obj2 自己没名字（空），像素全靠 master=0 的 pkchap01.tbm
        let rat = build(&[("pkchap01.tbm", -1, -1), ("", -1, 0), ("", -1, 1)]);
        assert_eq!(pixel_source(&rat, 0), 0);
        assert_eq!(pixel_source(&rat, 1), 0, "一跳");
        assert_eq!(pixel_source(&rat, 2), 0, "两跳必须走到底，不能停在中间");
        assert_eq!(collect_textures(&rat), ["pkchap01.tbm"]);
    }

    #[test]
    fn out_of_range_master_stops_at_the_object_itself() {
        // lMaster=99 越界：格式层不保证不越界，这一层必须自己防
        let rat = build(&[("a.t32", -1, 99), ("b.t32", -1, -1)]);
        assert_eq!(pixel_source(&rat, 0), 0);
        assert_eq!(collect_textures(&rat), ["a.t32", "b.t32"]);
    }

    #[test]
    fn a_master_cycle_terminates_instead_of_hanging() {
        // a → b → a：真实数据里没有，但死循环不能出现在渲染路径上
        let rat = build(&[("a.t32", -1, 1), ("b.t32", -1, 0)]);
        let got = collect_textures(&rat);
        assert_eq!(got.len(), 2, "环上两个都要在，且不能卡死");
        assert_eq!(got, ["a.t32", "b.t32"]);
    }

    #[test]
    fn self_master_is_treated_as_no_master() {
        let rat = build(&[("a.t32", -1, 0)]);
        assert_eq!(pixel_source(&rat, 0), 0);
        assert_eq!(collect_textures(&rat), ["a.t32"]);
    }

    #[test]
    fn empty_names_are_skipped_rather_than_added() {
        let rat = build(&[("", -1, -1), ("a.t32", -1, -1)]);
        assert_eq!(collect_textures(&rat), ["a.t32"]);
    }

    #[test]
    fn an_empty_rat_yields_no_textures() {
        let rat = build(&[]);
        assert!(collect_textures(&rat).is_empty());
    }
}
