//! 真实数据回归：直接从 `D:\ga\Dat` 里取 RAT 载荷（**只读**，不落任何解包文件）。
//!
//! 目录不存在时整组测试跳过（无数据机器上 `cargo test --offline` 仍然全绿），
//! 风格与 `fmt-tbl` / `fmt-image` / `scn-parser` 的 `tests/real_data.rs` 一致。
//!
//! 这里的每个断言都对着 `docs/28-rat格式.md` 的实测数字：
//! 一旦有人改错字段宽度/顺序，`docs/28` 里那些数字会立刻对不上。

use std::path::PathBuf;

use fmt_hub::{data_dir, HubArchive};
use fmt_rat::{Rat, RatError, HEADER_LEN, KEY_LEN, OBJECT_LEN, TRACK_HEADER_LEN};

/// `.rat` 只出现在这两个容器里（`docs/28` §2；32 位版与 16 位版）。
const RAT_PAKS: [u32; 2] = [32, 42];

/// 真实资源目录；不存在就跳过。
fn dat_dir() -> Option<PathBuf> {
    let dir = data_dir();
    if dir.join("gadat032.pak").is_file() {
        Some(dir)
    } else {
        None
    }
}

/// 按文件名从容器里取一条载荷（容器 hash 是小写文件名的 `filehash`）。
fn load(arch: &HubArchive, name: &str) -> Option<Vec<u8>> {
    let h = nametable::filehash(&name.to_ascii_lowercase());
    let e = arch.find_by_hash(h)?;
    arch.read_all(e).ok()
}

/// 遍历一个容器里所有 RAT 载荷（`(hash, 解压后字节)`）。
fn rat_payloads(arch: &HubArchive) -> Vec<(u32, Vec<u8>)> {
    let mut out = Vec::new();
    for e in arch.entries() {
        // RAT 载荷最大实测 5008 字节，压缩后几十字节到几 KB；先按 size 粗筛，
        // 避免对音频那种大条目做无谓的解压
        if e.size == 0 || e.size > 1 << 16 {
            continue;
        }
        let Ok(raw) = arch.read_all(e) else { continue };
        if fmt_rat::is_rat(&raw) {
            out.push((e.hash, raw));
        }
    }
    out.sort_by_key(|(h, _)| *h);
    out
}

// ---------------------------------------------------------------- 1. 单张：标题菜单

#[test]
fn ptscr00_title_scene_matches_docs_28() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).expect("打开 gadat032");
    let raw = load(&arch, "ptscr00.rat").expect("ptscr00.rat 必须在 gadat032 里");

    assert_eq!(raw.len(), 2160, "解压后字节数（docs/28 实测）");
    assert_eq!(&raw[..4], b"RAT ");

    let rat = Rat::parse(&raw).expect("ptscr00.rat 必须能精确解到 EOF");
    // 头部：docs/28 §6 与 probe_rat.py 的输出逐字段一致
    assert_eq!(rat.fps, 60);
    assert_eq!(rat.state16, 0x1712);
    assert_eq!(rat.frame, 300);
    assert_eq!(rat.fade_in, 60);
    assert_eq!(rat.fade_out, 120);
    assert_eq!(rat.priority, 0x8202);
    assert_eq!(rat.num_objects(), 9);

    // ◀ EOF 自检的结果也在这里复核一遍
    assert_eq!(rat.parsed_len(), raw.len());

    // 9 个对象的名字与顺序（docs/28 §1 的示意图 + §5.2 的几何证明）
    let names: Vec<&str> = rat.objects().iter().map(|o| o.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "ptbase.tbm",
            "pteff03.t32",
            "pteff01.prm",
            "ptbtn00.t32",
            "ptbtn01.t32",
            "ptbtn02.t32",
            "ptbtn03.t32",
            "ptbtn04.t32",
            "pteff02.prm",
        ]
    );

    // 底图：满屏 640x480，起始左上角 (0,0)
    let base = &rat.objects()[0];
    assert_eq!(base.l_parent, -1);
    assert_eq!(base.l_master, -1);
    assert_eq!(base.state, 0x3000);
    assert_eq!(base.button_id, -1);
    assert_eq!((base.center_x, base.center_y), (320, 240));

    // 装饰条挂在底图上（lParent=0），且它自己的关键帧独立
    let eff = &rat.objects()[1];
    assert_eq!(eff.l_parent, 0);
    assert_eq!(eff.keys.len(), 4);
    assert_eq!((eff.keys[0].pt_x, eff.keys[0].pt_y), (17, 88));
    assert_eq!(eff.keys[0].stretch_x, 108);

    // 5 个按钮：buttonID 1..5 单调，x/y 每 38 像素一行
    let buttons: Vec<_> = rat.objects().iter().filter(|o| o.button_id != -1).collect();
    assert_eq!(buttons.len(), 5);
    for (i, b) in buttons.iter().enumerate() {
        assert_eq!(b.button_id, i as i32 + 1);
        assert_eq!((b.center_x, b.center_y), (91, 15));
        assert_eq!(b.keys[0].pt_x, 229);
        assert_eq!(b.keys[0].pt_y, 255 + 38 * i as i32);
        // 首帧全是 0x00FFFFFF（还不可见），到 t≈51−59 才全不透明（docs/28 §5.4）
        assert_eq!(b.keys[0].diffuse, 0x00FF_FFFF);
        assert!(b.keys[0].is_invisible());
    }

    // .prm 是特效参数，不是贴图（docs/28 §8 末尾）
    assert_eq!(rat.objects()[2].extension().as_deref(), Some("prm"));
    assert_eq!(rat.objects()[0].extension().as_deref(), Some("tbm"));
    assert_eq!(rat.objects()[1].extension().as_deref(), Some("t32"));
}

#[test]
fn ptscr00_menu_is_fully_visible_at_tick_59() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();
    let raw = load(&arch, "ptscr00.rat").unwrap();
    let rat = Rat::parse(&raw).unwrap();

    // docs/28 §6：5 个按钮的淡入是**错峰**的，各自停在 A=0 的时长不同，
    // 直到最后一个（btn5: 48→59）到 255 才全部可见。这是真实性检查 ——
    // 若采样或插值错了，这个时序就对不上。
    let alpha_at = |t: u32| -> Vec<u8> {
        (0..rat.num_objects())
            .filter(|&i| rat.objects()[i].button_id != -1)
            .map(|i| rat.sample(i, t).unwrap().alpha())
            .collect()
    };
    assert_eq!(alpha_at(0), vec![0, 0, 0, 0, 0], "t=0 五个按钮全不可见");
    assert_eq!(alpha_at(25), vec![0, 0, 0, 0, 0], "t=25 仍全不可见");
    assert_eq!(
        alpha_at(40),
        vec![0, 0, 0, 0, 0],
        "t=40 是 btn1 的淡入起点，仍是 0"
    );

    // ---- 淡入是**线性插值**，不是阶跃 ----
    //
    // 真实关键帧（用 probe_rat.py 直接 dump 出来的）：
    //   btn1: pos 40(A=0) -> 51(A=255)
    //   btn2: pos 42(A=0) -> 53(A=255)
    //   btn3: pos 44(A=0) -> 55(A=255)
    //   btn4: pos 46(A=0) -> 57(A=255)
    //   btn5: pos 48(A=0) -> 59(A=255)
    //
    // 所以 t=50 时 btn1 处于 40..51 的插值中段：
    //   (50-40)/(51-40) * 255 = 231.8 -> 232
    // 而 btn2..5 各自的起点还没到，仍是 0。
    assert_eq!(
        alpha_at(50),
        vec![232, 185, 139, 93, 46],
        "t=50 五个按钮都在各自的插值段里，alpha 递减 —— 这正是错峰淡入"
    );
    // 验算：btn2 (50-42)/(53-42)*255 = 185.4 -> 185
    //       btn3 (50-44)/(55-44)*255 = 139.1 -> 139
    //       btn4 (50-46)/(57-46)*255 = 92.7  -> 93
    //       btn5 (50-48)/(59-48)*255 = 46.4  -> 46

    // btn5 手算是 (51-48)/(59-48)*255 = 69.5，实现用四舍五入 -> 70。
    // （用截断会得 69；四舍五入更接近真实亮度，这里按实现钉住。）
    assert_eq!(
        alpha_at(51),
        vec![255, 209, 162, 116, 70],
        "btn1 到顶，其余继续"
    );
    assert_eq!(alpha_at(56), vec![255, 255, 255, 232, 185], "前三个到顶");
    assert_eq!(alpha_at(58), vec![255, 255, 255, 255, 232], "第四个到顶");
    assert_eq!(alpha_at(59), vec![255; 5], "t=59 五个按钮全部不透明");
    // 之后还有一次整体淡出（t=72 起逐个回 0），所以 t=65 已经能看到 btn1 在暗下去。
    // 这一条同时证明 sample() 是真插值而不是取前一帧的阶跃值。
    let at65 = alpha_at(65);
    assert_eq!(at65[0], 162, "btn1 在 61→72 之间线性淡出");
    assert_eq!(&at65[1..], &[255, 255, 255, 255]);
    // 阶跃语义（不插值）在同一时刻给的是 255 —— 差异说明插值真的生效
    assert_eq!(rat.key_at(3, 65).unwrap().alpha(), 255);
}

// ---------------------------------------------------------------- 2. 另外两张

#[test]
fn pkscr01_chapter_scene_uses_lmaster_copies() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();
    let raw = load(&arch, "pkscr01.rat").expect("pkscr01.rat");
    let rat = Rat::parse(&raw).expect("pkscr01.rat 必须精确到 EOF");

    assert_eq!(raw.len(), 3264);
    assert_eq!(rat.frame, 171);
    assert_eq!(rat.fade_in, 145);
    assert_eq!(rat.fade_out, 171);
    assert_eq!(rat.num_objects(), 10);

    // 这是 lMaster（复制源）最典型的样本：第 2 个 pkchap01.tbm 是真身，
    // 后面 3 个是它的副本；pkttl01.tbm 同理（docs/28 §4.1）
    let ratt: Vec<_> = rat
        .objects()
        .iter()
        .map(|o| (o.name.as_str(), o.l_master))
        .collect();
    assert_eq!(
        ratt,
        [
            ("pkbase00.tbm", -1),
            ("pkeff00.prm", -1),
            ("pkchap01.tbm", -1),
            ("pkchap01.tbm", 2),
            ("pkchap01.tbm", 2),
            ("pkchap01.tbm", 2),
            ("pkttl01.tbm", -1),
            ("pkttl01.tbm", 6),
            ("pkttl01.tbm", 6),
            ("pkttl01.tbm", 6),
        ]
    );
    // 副本各有自己的关键帧（不是共享）
    assert_eq!(rat.objects()[2].keys.len(), 5);
    assert_eq!(rat.objects()[3].keys.len(), 8);
}

#[test]
fn pqscr00_pause_menu_flattens_itself_in_the_first_frames() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();
    let raw = load(&arch, "pqscr00.rat").expect("pqscr00.rat");
    let rat = Rat::parse(&raw).expect("pqscr00.rat 必须精确到 EOF");

    assert_eq!(raw.len(), 2352);
    assert_eq!(rat.frame, 25);
    assert_eq!(rat.fade_in, 11);
    assert_eq!(rat.fade_out, 23);
    assert_eq!(rat.num_objects(), 7);

    // docs/28 §5.3 的「压扁」序列：t=0 (150,0) → t=7 (250,20) → t=10 (100,100)
    let base = &rat.objects()[1];
    assert_eq!(base.name, "pqbase.t32");
    let seq: Vec<(i32, i32, i32)> = base
        .keys
        .iter()
        .map(|k| (k.pos, k.stretch_x, k.stretch_y))
        .collect();
    assert_eq!(
        seq,
        [
            (0, 150, 0),
            (4, 150, 0),
            (7, 250, 20),
            (10, 100, 100),
            (12, 100, 100),
            (14, 150, 30),
            (17, 300, 0),
        ]
    );
    // stretchY=0 是真实 0 倍缩放，不是「未设置」：这 7 帧里有 3 帧是 0
    assert_eq!(base.keys.iter().filter(|k| k.stretch_y == 0).count(), 3);

    // 5 个按钮都挂在 base 上（lParent=1），buttonID 是 91..95
    for (i, b) in rat.objects().iter().skip(2).enumerate() {
        assert_eq!(b.l_parent, 1);
        assert_eq!(b.button_id, 91 + i as i32);
        assert_eq!(b.state, 0x3003);
    }
}

// ---------------------------------------------------------------- 3. 全量自检

/// 958/958 精确到 EOF —— 本 crate 最重要的一条真实数据断言。
///
/// 同时把这批数据的结构性不变量一起验了：
/// * `track_owner` 恒等于对象序号；
/// * 关键帧按 `pos` 严格递增；
/// * `lParent`/`lMaster` 的取值要么是 `-1`，要么是范围内的对象下标。
#[test]
fn every_rat_payload_in_both_paks_parses_exactly_to_eof() {
    let Some(dir) = dat_dir() else { return };
    let mut payloads = 0usize;
    let mut objects = 0usize;
    let mut keys = 0usize;
    let mut per_pak = Vec::new();

    for pak in RAT_PAKS {
        let Ok(arch) = HubArchive::open(&dir, pak) else {
            continue;
        };
        let raws = rat_payloads(&arch);
        per_pak.push((pak, raws.len()));
        for (hash, raw) in raws {
            payloads += 1;
            let rat = Rat::parse(&raw)
                .unwrap_or_else(|e| panic!("pak{pak} hash={hash:08X} 解析失败: {e}"));
            // ★ 这就是 EOF 自检的结果：解析器内部已强制 consumed == len
            assert_eq!(rat.parsed_len(), raw.len(), "pak{pak} hash={hash:08X}");

            for (i, obj) in rat.objects().iter().enumerate() {
                objects += 1;
                assert_eq!(
                    obj.track_owner, i as u32,
                    "轨道 owner 应等于对象序号: {}{i}",
                    obj.name
                );
                let w = rat.num_objects() as i32;
                for r in [obj.l_parent, obj.l_master] {
                    assert!(
                        r == -1 || (0..w).contains(&r),
                        "{} 的 lParent/lMaster={r} 越界（共 {w} 个对象）",
                        obj.name
                    );
                }
                for pair in obj.keys.windows(2) {
                    assert!(
                        pair[0].pos < pair[1].pos,
                        "{} 的关键帧 pos 未严格递增: {} → {}",
                        obj.name,
                        pair[0].pos,
                        pair[1].pos
                    );
                }
                keys += obj.keys.len();
            }
        }
    }

    // 真实数据的规模（工具测得：32 → 479 张 / 42 → 479 张，共 958）
    assert_eq!(payloads, 958, "RAT 载荷总数（每 pak {per_pak:?}）");
    assert_eq!(per_pak, [(32, 479), (42, 479)]);
    // 两项归一后的统计（两个 pak 里同一张场景各存一份，所以是 2 倍）
    assert_eq!(objects, 6440);
    assert_eq!(keys, 44833);
}

#[test]
fn every_object_name_resolves_to_something_in_the_container() {
    let Some(dir) = dat_dir() else { return };
    let arch32 = HubArchive::open(&dir, 32).unwrap();
    let arch42 = HubArchive::open(&dir, 42).ok();

    // 名字是「同容器里的独立条目」—— docs/28 §1 的核心结论。
    // 这里验证它不是内部块名：绝大多数名字能用 filehash 在容器里查回来。
    let mut total = 0usize;
    let mut found = 0usize;
    for (_, raw) in rat_payloads(&arch32) {
        let rat = Rat::parse(&raw).unwrap();
        for obj in rat.objects() {
            total += 1;
            let h = nametable::filehash(&obj.name.to_ascii_lowercase());
            let hit32 = arch32.find_by_hash(h).is_some();
            let hit42 = arch42.as_ref().and_then(|a| a.find_by_hash(h)).is_some();
            if hit32 || hit42 {
                found += 1;
            }
        }
    }
    // 32 位容器里的场景引用的就是 32 位贴图，覆盖率应接近 100%（这里只要求大样本）
    assert!(total > 3000, "样本太少: {total}");
    assert!(
        found * 100 >= total * 99,
        "只有 {found}/{total} 个名字能在容器里查到"
    );
}

// ---------------------------------------------------------------- 4. centerX/Y 不是 w/2

/// 证明 `centerX/Y` 是**逐对象手写**的，不是算出来的 `宽/2`。
///
/// 用真实贴图头里的宽高对照：
/// * `ptscr00.rat` 的 `pteff03.t32` 是 **600×132**，但它的 `center` 是 `(320,240)`——
///   宽半=300、高半=66，两者都不是；
/// * 全量（pak32 的 3163 个可测对象里）有 **440 个**刻意不等于 `宽高/2`。
///
/// 任何「顺手优化成 w/2」的实现都会在这里翻车。
#[test]
fn center_xy_is_hand_authored_not_width_over_two() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();
    let raw = load(&arch, "ptscr00.rat").unwrap();
    let rat = Rat::parse(&raw).unwrap();

    for obj in rat.objects() {
        if obj.name != "pteff03.t32" {
            continue;
        }
        let payload = load(&arch, &obj.name).expect("pteff03.t32 必须在 gadat032 里");
        let hdr = fmt_image::Header::parse(&payload).expect("pteff03.t32 是合法 T32");
        assert_eq!((hdr.width, hdr.height), (600, 132));
        assert_eq!((obj.center_x, obj.center_y), (320, 240));
        assert_ne!(
            (obj.center_x, obj.center_y),
            (hdr.width as i32 / 2, hdr.height as i32 / 2),
            "centerX/Y 绝不能是 w/2 —— 它就是 (320,240)"
        );
        return;
    }
    panic!("ptscr00.rat 里没有 pteff03.t32");
}

/// 全量统计：确实存在大量「center ≠ 宽高/2」的对象，而且数量级与 docs/28 §4.2 一致。
#[test]
fn many_real_objects_have_offcentre_rotation_centres() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();

    let mut measurable = 0usize;
    let mut not_half = 0usize;
    for (_, raw) in rat_payloads(&arch) {
        let rat = Rat::parse(&raw).unwrap();
        for obj in rat.objects() {
            let Some(payload) = load(&arch, &obj.name) else {
                continue;
            };
            let Ok(hdr) = fmt_image::Header::parse(&payload) else {
                continue; // .prm / .tan 不是贴图
            };
            measurable += 1;
            if (obj.center_x, obj.center_y) != (hdr.width as i32 / 2, hdr.height as i32 / 2) {
                not_half += 1;
            }
        }
    }
    // 工具实测（pak32）：3163 个可测对象，440 个不等于半宽半高
    assert_eq!(measurable, 3163, "可测对象数");
    assert_eq!(not_half, 440, "刻意偏移的对象数");
}

// ---------------------------------------------------------------- 5. 交叉容器

/// `gadat042` 是同一批场景的 **16 位**版：结构完全一样，只是引用的贴图名换了
/// （32 位是 `pbp001i.t32`，16 位是 `Cbp001i.t32`）。
///
/// 这条测试的意义是：**描述表格式不随位深变**，`fmt-rat` 不需要 32/16 两套代码。
#[test]
fn pak42_is_the_16bit_variant_with_the_same_layout() {
    let Some(dir) = dat_dir() else { return };
    let Ok(arch32) = HubArchive::open(&dir, 32) else {
        return;
    };
    let Ok(arch42) = HubArchive::open(&dir, 42) else {
        return; // 只有 32 位版的精简安装：跳过
    };

    let mut ext32 = std::collections::BTreeMap::new();
    let mut ext42 = std::collections::BTreeMap::new();
    let mut firsts42 = Vec::new();
    let mut firsts32 = Vec::new();

    for (_, raw) in rat_payloads(&arch32) {
        let rat = Rat::parse(&raw).expect("两个容器里的 RAT 都必须精确到 EOF");
        assert_eq!(rat.parsed_len(), raw.len());
        for obj in rat.objects() {
            let e = obj.extension().unwrap_or_else(|| "<no-ext>".to_string());
            *ext32.entry(e).or_insert(0usize) += 1;
        }
        firsts32.push(
            rat.objects()
                .first()
                .map(|o| o.name.clone())
                .unwrap_or_default(),
        );
    }
    for (_, raw) in rat_payloads(&arch42) {
        let rat = Rat::parse(&raw).expect("两个容器里的 RAT 都必须精确到 EOF");
        assert_eq!(rat.parsed_len(), raw.len());
        for obj in rat.objects() {
            let e = obj.extension().unwrap_or_else(|| "<no-ext>".to_string());
            *ext42.entry(e).or_insert(0usize) += 1;
        }
        firsts42.push(
            rat.objects()
                .first()
                .map(|o| o.name.clone())
                .unwrap_or_default(),
        );
    }

    // 两侧的扩展名构成一致（t32 为主、tbm 次之、prm 是特效参数）
    assert_eq!(
        ext32.keys().collect::<Vec<_>>(),
        ext42.keys().collect::<Vec<_>>(),
        "32/16 位版本的资源类型构成应一致"
    );
    assert!(ext32.get("t32").copied().unwrap_or(0) > 2000);
    assert!(ext32.get("tbm").copied().unwrap_or(0) > 100);
    assert_eq!(ext32.get("prm"), ext42.get("prm"));

    // 16 位版的贴图名带 `c`/`C` 前缀（和 32 位版是**不同**的一批条目）
    //
    // 实测分布（479 个 .rat 的首对象名首字母）：
    //   pak32: 小写 p x479，大写 0
    //   pak42: 大写 C x337，小写 c x142
    //
    // 所以前缀**大小写混用**，不是统一的 `C`。原先断言「>400 个大写」是错的，
    // 真实情况是「大写 C 占多数、小写 c 占少数」。这里按实测值钉住。
    assert_eq!(firsts42.len(), 479);
    let upper_c = firsts42.iter().filter(|n| n.starts_with('C')).count();
    let lower_c = firsts42.iter().filter(|n| n.starts_with('c')).count();
    assert_eq!(upper_c, 337, "16 位版大写 C 前缀的数量");
    assert_eq!(lower_c, 142, "16 位版小写 c 前缀的数量");
    assert_eq!(upper_c + lower_c, 479, "16 位版首对象名全部是 c/C 前缀");
    // 32 位版则统一是小写 p 前缀
    assert_eq!(firsts32.len(), 479);
    assert_eq!(
        firsts32.iter().filter(|n| n.starts_with('p')).count(),
        479,
        "32 位版首对象名全部是小写 p 前缀: {:?}",
        &firsts32[..5]
    );
}

// ---------------------------------------------------------------- 6. 错误路径在真实数据上也成立

#[test]
fn truncating_a_real_payload_always_errors() {
    let Some(dir) = dat_dir() else { return };
    let arch = HubArchive::open(&dir, 32).unwrap();
    let raw = load(&arch, "pqscr00.rat").unwrap();

    // 每个截断点都必须报错（说明 EOF 自检真的在工作，而不是靠运气对上）
    for cut in 0..HEADER_LEN + 4 {
        assert!(Rat::parse(&raw[..cut]).is_err(), "截到 {cut} 竟然成功了");
    }
    // 尾部多一字节也算错
    let mut longer = raw.clone();
    longer.push(0);
    assert!(matches!(
        Rat::parse(&longer),
        Err(RatError::TrailingBytes { .. })
    ));

    // 顺手校验一个「差 1 字节」的位置：正好少一个 key 的尾部
    let one_key_short = &raw[..raw.len() - KEY_LEN];
    assert!(Rat::parse(one_key_short).is_err());
}

#[test]
fn record_and_key_sizes_are_the_documented_ones() {
    // 这三个常量是 docs/28 §3–§5 的全部尺寸前提，改动会立刻让 958 张样本对不上
    assert_eq!(HEADER_LEN, 0x18);
    assert_eq!(OBJECT_LEN, 56);
    assert_eq!(TRACK_HEADER_LEN, 8);
    assert_eq!(KEY_LEN, 40);
}
