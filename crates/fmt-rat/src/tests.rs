//! 单元测试：手工构造 RAT 字节 + 各种畸形输入。
//!
//! 真实数据回归在 `tests/real_data.rs`（需要 `D:\ga\Dat`）。
//! 这里的原则是**不依赖游戏数据**也要把布局、边界、插值全部覆盖到，
//! 这样没有资源的机器上 `cargo test` 同样有意义。

use super::*;

// ---------------------------------------------------------------- 构造器

/// 一条对象记录的可变字段（名字之外的 6 个 32 位字段）。
#[derive(Clone, Copy)]
struct Obj {
    name: &'static str,
    l_parent: i32,
    l_master: i32,
    state: u32,
    button_id: i32,
    center: (i32, i32),
}

impl Obj {
    fn plain(name: &'static str) -> Self {
        Self {
            name,
            l_parent: -1,
            l_master: -1,
            state: 0x3000,
            button_id: -1,
            center: (320, 240),
        }
    }
}

/// 一个关键帧的可变字段（默认值挑成真实数据里最常见的形态）。
fn key(pos: i32, stretch: (i32, i32), pt: (i32, i32), diffuse: u32) -> Key {
    Key {
        pos,
        diffuse,
        yaw: 0,
        pitch: 0,
        roll: 0,
        stretch_x: stretch.0,
        stretch_y: stretch.1,
        sound_id: -1,
        pt_x: pt.0,
        pt_y: pt.1,
    }
}

fn write_key(out: &mut Vec<u8>, k: &Key) {
    for v in [
        k.pos,
        k.diffuse as i32,
        k.yaw,
        k.pitch,
        k.roll,
        k.stretch_x,
        k.stretch_y,
        k.sound_id,
        k.pt_x,
        k.pt_y,
    ] {
        out.extend_from_slice(&v.to_le_bytes());
    }
}

/// 按规格拼一张 RAT。`tracks` 与 `objs` 一一对应。
fn build(header: (u16, u16, u32, u16, u16, u32), objs: &[Obj], tracks: &[&[Key]]) -> Vec<u8> {
    assert_eq!(objs.len(), tracks.len());
    let (fps, state16, frame, fade_in, fade_out, priority) = header;

    let mut out = Vec::new();
    out.extend_from_slice(&RAT_MAGIC);
    out.extend_from_slice(&fps.to_le_bytes());
    out.extend_from_slice(&state16.to_le_bytes());
    out.extend_from_slice(&frame.to_le_bytes());
    out.extend_from_slice(&fade_in.to_le_bytes());
    out.extend_from_slice(&fade_out.to_le_bytes());
    out.extend_from_slice(&priority.to_le_bytes());
    out.extend_from_slice(&(objs.len() as u32).to_le_bytes());

    for o in objs {
        let mut name = [0u8; 32];
        let b = o.name.as_bytes();
        assert!(b.len() <= 32);
        name[..b.len()].copy_from_slice(b);
        out.extend_from_slice(&name);
        for v in [
            o.l_parent,
            o.l_master,
            o.state as i32,
            o.button_id,
            o.center.0,
            o.center.1,
        ] {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }

    for (i, keys) in tracks.iter().enumerate() {
        out.extend_from_slice(&(i as u32).to_le_bytes());
        out.extend_from_slice(&(keys.len() as u32).to_le_bytes());
        for k in keys.iter() {
            write_key(&mut out, k);
        }
    }
    out
}

/// 最小合法样本：1 个对象 1 帧，48 字节头+记录 + 8+40 轨道 = 96 字节。
fn minimal() -> Vec<u8> {
    build(
        (60, 0, 100, 10, 20, 0x1521),
        &[Obj::plain("ptbase.tbm")],
        &[&[key(0, (100, 100), (0, 0), 0xFFFF_FFFF)]],
    )
}

// ---------------------------------------------------------------- 头部

#[test]
fn parses_every_header_field() {
    let raw = build(
        (60, 0x1712, 300, 60, 120, 0x8202),
        &[Obj::plain("ptbase.tbm")],
        &[&[key(0, (100, 100), (0, 0), 0)]],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.fps, 60);
    assert_eq!(r.state16, 0x1712);
    assert_eq!(r.frame, 300);
    assert_eq!(r.fade_in, 60);
    assert_eq!(r.fade_out, 120);
    assert_eq!(r.priority, 0x8202);
    assert_eq!(r.num_objects(), 1);
}

#[test]
fn header_is_exactly_24_bytes() {
    // 0x18 之后紧接着第一条记录：名字要能被读出来
    let raw = minimal();
    assert_eq!(
        raw.len(),
        HEADER_LEN + OBJECT_LEN + TRACK_HEADER_LEN + KEY_LEN
    );
    assert_eq!(Rat::parse(&raw).unwrap().objects()[0].name, "ptbase.tbm");
}

#[test]
fn priority_keeps_whole_word_verbatim() {
    // 0x10 的形状可疑（docs/28 里只有「反编译存进 this[3]」这一条证据），
    // 本 crate 的契约就是**原样**保留，不拆位、不枚举。
    for v in [
        0u32,
        0x0411,
        0x1521,
        0x7201,
        0x8202,
        0xDA01,
        0xE101,
        0xFFFF_FFFF,
    ] {
        let raw = build(
            (60, 0, 10, 0, 0, v),
            &[Obj::plain("a.tbm")],
            &[&[key(0, (100, 100), (0, 0), 0)]],
        );
        assert_eq!(Rat::parse(&raw).unwrap().priority, v, "priority 被改写了");
    }
}

#[test]
fn end_tick_falls_back_to_frame_minus_one_only_when_fade_out_is_zero() {
    // 反编译：if (!fade_out) end = frame - 1;
    let make = |frame: u32, fade_out: u16| {
        let raw = build(
            (60, 0, frame, 0, fade_out, 0),
            &[Obj::plain("a.tbm")],
            &[&[key(0, (100, 100), (0, 0), 0)]],
        );
        Rat::parse(&raw).unwrap()
    };
    assert_eq!(make(300, 120).end_tick(), 120, "fadeOut 非 0 就该用它");
    assert_eq!(make(300, 0).end_tick(), 299, "fadeOut==0 该退到 frame-1");
    // frame==0 的畸形数据不能下溢 panic
    assert_eq!(make(0, 0).end_tick(), 0);
}

#[test]
fn millis_and_ticks_follow_fps_without_dividing_by_zero() {
    let raw = build(
        (60, 0, 300, 0, 0, 0),
        &[Obj::plain("a.tbm")],
        &[&[key(0, (100, 100), (0, 0), 0)]],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.millis_per_frame(), Some(16));
    assert_eq!(r.tick_to_millis(0), Some(0));
    assert_eq!(r.tick_to_millis(60), Some(1000));
    assert_eq!(r.tick_to_millis(65), Some(1083));

    // fps == 0：原版会除零，这里必须给 None 而不是 panic
    let raw = build(
        (0, 0, 300, 0, 0, 0),
        &[Obj::plain("a.tbm")],
        &[&[key(0, (100, 100), (0, 0), 0)]],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.millis_per_frame(), None);
    assert_eq!(r.tick_to_millis(60), None);
}

// ---------------------------------------------------------------- 对象记录

#[test]
fn parses_object_record_fields_in_order() {
    let raw = build(
        (60, 0, 300, 0, 0, 0),
        &[
            Obj {
                name: "pteff03.t32",
                l_parent: 0,
                l_master: -1,
                state: 0x3001,
                button_id: -1,
                center: (320, 240),
            },
            Obj {
                name: "ptbtn00.t32",
                l_parent: -1,
                l_master: 7,
                state: 0x3002,
                button_id: 1,
                center: (91, 15),
            },
        ],
        &[
            &[key(0, (100, 100), (0, 0), 0)],
            &[key(0, (100, 100), (0, 0), 0)],
        ],
    );
    let r = Rat::parse(&raw).unwrap();
    let a = &r.objects()[0];
    assert_eq!(a.name, "pteff03.t32");
    assert_eq!(a.l_parent, 0);
    assert_eq!(a.l_master, -1);
    assert_eq!(a.state, 0x3001);
    assert_eq!(a.button_id, -1);
    assert_eq!((a.center_x, a.center_y), (320, 240));

    let b = &r.objects()[1];
    assert_eq!(b.name, "ptbtn00.t32");
    assert_eq!(b.l_parent, -1);
    assert_eq!(b.l_master, 7);
    assert_eq!(b.state, 0x3002);
    assert_eq!(b.button_id, 1);
    assert_eq!((b.center_x, b.center_y), (91, 15));
}

#[test]
fn center_is_read_verbatim_and_never_derived_from_width() {
    // docs/28 §4.2：centerX/Y 是逐对象手写值，883/6332 个不等于 w/2。
    // 这里造一个「明显不是半宽」的值，证明解析器不做任何优化。
    let raw = build(
        (60, 0, 10, 0, 0, 0),
        &[Obj {
            name: "pveff00.t32",
            l_parent: -1,
            l_master: -1,
            state: 0x3000,
            button_id: -1,
            // 960x128 的图 → (400, 0)，既不是 w/2 也不是 h/2
            center: (400, 0),
        }],
        &[&[key(0, (100, 100), (0, 0), 0)]],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].center_x, 400);
    assert_eq!(r.objects()[0].center_y, 0);
}

#[test]
fn name_stops_at_first_nul_and_ignores_tail_garbage() {
    // 实测 4064/6440 条记录在首个 NUL 之后有残留字节（docs/28 §4 说的
    // 「NUL 补齐」与实测不符）。解析必须在首个 NUL 处截断，且**不报错**。
    let mut raw = build(
        (60, 0, 10, 0, 0, 0),
        &[Obj::plain("ptbase.tbm")],
        &[&[key(0, (100, 100), (0, 0), 0)]],
    );
    // 名字字段是 +0x18..+0x38；"ptbase.tbm" 11 字节，从第 11 字节起塞垃圾
    raw[0x18 + 11..0x18 + 32].copy_from_slice(&[
        0xDE, 0xAD, 0xBE, 0xEF, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
    ]);
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].name, "ptbase.tbm");
}

#[test]
fn name_is_latin1_so_no_byte_is_lost() {
    let mut raw = minimal();
    // 改成 "p\xCB\xFE.tbm"：高位字节不是合法 ASCII，但绝不能丢
    raw[0x18..0x18 + 32].fill(0);
    raw[0x18] = b'p';
    raw[0x19] = 0xCB;
    raw[0x1A] = 0xFE;
    raw[0x1B] = b'.';
    raw[0x1C] = b't';
    raw[0x1D] = b'b';
    raw[0x1E] = b'm';
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].name, "p\u{00cb}\u{00fe}.tbm");
}

#[test]
fn extension_is_lowercased_and_missing_dot_is_none() {
    let raw = build(
        (60, 0, 0, 0, 0, 0),
        &[
            Obj::plain("pfeff00.PRM"),
            Obj::plain("noext"),
            Obj::plain("a.b.c"),
        ],
        &[
            &[key(0, (100, 100), (0, 0), 0)],
            &[key(0, (100, 100), (0, 0), 0)],
            &[key(0, (100, 100), (0, 0), 0)],
        ],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].extension().as_deref(), Some("prm"));
    assert_eq!(r.objects()[1].extension(), None);
    assert_eq!(r.objects()[2].extension().as_deref(), Some("c"));
}

#[test]
fn object_index_lookup_is_case_insensitive() {
    let raw = build(
        (60, 0, 0, 0, 0, 0),
        &[Obj::plain("ptbase.tbm"), Obj::plain("ptbtn00.t32")],
        &[
            &[key(0, (100, 100), (0, 0), 0)],
            &[key(0, (100, 100), (0, 0), 0)],
        ],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.object_index("PTBASE.TBM"), Some(0));
    assert_eq!(r.object_index("ptbtn00.t32"), Some(1));
    assert_eq!(r.object_index("nope.t32"), None);
}

// ---------------------------------------------------------------- 关键帧

#[test]
fn parses_all_ten_key_fields_in_order() {
    let k = Key {
        pos: 17,
        diffuse: 0x80FF_FFFF,
        yaw: -90,
        pitch: 45,
        roll: -135,
        stretch_x: 250,
        stretch_y: 0,
        sound_id: 303,
        pt_x: 229,
        pt_y: 407,
    };
    let raw = build((60, 0, 300, 0, 0, 0), &[Obj::plain("a.t32")], &[&[k]]);
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].keys, vec![k]);
}

#[test]
fn tracks_are_read_in_object_order_and_keep_their_owner() {
    // 轨道按**对象序号**排，不按 l_parent 归组。这里让对象 0 有父指向 1，
    // 但轨道顺序仍是 0,1,2 —— 顺序错了就会解到别处（并且多半 EOF 对不上）。
    let raw = build(
        (60, 0, 100, 0, 0, 0),
        &[
            Obj {
                name: "child.t32",
                l_parent: 1,
                ..Obj::plain("child.t32")
            },
            Obj::plain("parent.tbm"),
        ],
        &[
            &[
                key(0, (100, 100), (0, 0), 0),
                key(10, (100, 100), (5, 6), 0),
            ],
            &[key(0, (100, 100), (9, 9), 0)],
        ],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].keys.len(), 2);
    assert_eq!(r.objects()[0].keys[1].pt_x, 5);
    assert_eq!(r.objects()[1].keys.len(), 1);
    assert_eq!(r.objects()[1].keys[0].pt_x, 9);
    // owner 原样保留
    assert_eq!(r.objects()[0].track_owner, 0);
    assert_eq!(r.objects()[1].track_owner, 1);
}

#[test]
fn zero_objects_is_valid_and_consumes_only_the_header() {
    let raw = build((60, 0, 0, 0, 0, 0), &[], &[]);
    assert_eq!(raw.len(), HEADER_LEN);
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.num_objects(), 0);
    assert!(r.objects().is_empty());
    assert_eq!(r.total_keys(), 0);
}

#[test]
fn zero_keys_track_is_allowed() {
    let raw = build((60, 0, 0, 0, 0, 0), &[Obj::plain("a.tbm")], &[&[]]);
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.objects()[0].keys.len(), 0);
    // 没有帧就没有采样结果
    assert!(r.sample(0, 0).is_none());
    assert!(r.key_at(0, 0).is_none());
}

#[test]
fn parsed_len_always_equals_input_length() {
    let raw = build(
        (60, 0, 300, 0, 0, 0x1521),
        &[Obj::plain("a.tbm"), Obj::plain("b.t32")],
        &[
            &[
                key(0, (100, 100), (0, 0), 0),
                key(25, (108, 108), (0, 0), 0),
            ],
            &[key(0, (100, 100), (229, 255), 0)],
        ],
    );
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.parsed_len(), raw.len(), "EOF 自检通过后必须完全吻合");
    assert_eq!(r.total_keys(), 3);
}

// ---------------------------------------------------------------- 采样 / 插值

#[test]
fn key_at_returns_last_keyframe_at_or_before_t() {
    let raw = build(
        (60, 0, 300, 0, 0, 0),
        &[Obj::plain("a.t32")],
        &[&[
            key(0, (100, 100), (0, 0), 0),
            key(10, (100, 100), (10, 10), 0),
            key(20, (100, 100), (20, 20), 0),
        ]],
    );
    let r = Rat::parse(&raw).unwrap();
    // t 早于首帧 → 首帧（场景开始前就摆在那里）
    assert_eq!(r.key_at(0, -5).unwrap().pos, 0);
    assert_eq!(r.key_at(0, 0).unwrap().pos, 0);
    assert_eq!(r.key_at(0, 9).unwrap().pos, 0);
    assert_eq!(r.key_at(0, 10).unwrap().pos, 10);
    assert_eq!(r.key_at(0, 19).unwrap().pos, 10);
    assert_eq!(r.key_at(0, 20).unwrap().pos, 20);
    assert_eq!(r.key_at(0, 9999).unwrap().pos, 20);
    // 越界对象
    assert!(r.key_at(1, 0).is_none());
}

#[test]
fn sample_returns_the_exact_keyframe_when_t_lands_on_one() {
    let k0 = key(0, (150, 0), (229, 134), 0);
    let k1 = key(10, (100, 100), (229, 134), 0xFFFF_FFFF);
    let raw = build((60, 0, 25, 0, 0, 0), &[Obj::plain("a.t32")], &[&[k0, k1]]);
    let r = Rat::parse(&raw).unwrap();
    assert_eq!(r.sample(0, 0), Some(k0));
    assert_eq!(r.sample(0, 10), Some(k1));
}

#[test]
fn sample_interpolates_position_and_scale_linearly() {
    let raw = build(
        (60, 0, 25, 0, 0, 0),
        &[Obj::plain("a.t32")],
        &[&[
            key(0, (0, 100), (0, 0), 0),
            key(10, (100, 200), (100, 40), 0),
        ]],
    );
    let r = Rat::parse(&raw).unwrap();
    let half = r.sample(0, 5).unwrap();
    assert_eq!(half.stretch_x, 50);
    assert_eq!(half.stretch_y, 150);
    assert_eq!(half.pt_x, 50);
    assert_eq!(half.pt_y, 20);

    // 1/4 处：25 / 125 / 25 / 10
    let quarter = r.sample(0, 2).unwrap(); // 2/10 = 1/5
    assert_eq!(quarter.stretch_x, 20);
    assert_eq!(quarter.pt_x, 20);
    // 时间戳保持左侧帧，sample(t).pos <= t 恒成立
    assert!(quarter.pos <= 2);
}

#[test]
fn sample_interpolates_diffuse_per_channel_not_as_integer() {
    // 若把 0x00FFFFFF → 0xFFFFFFFF 当整数插值：
    //   整数差 = 0xFF000000，一半 = 0x7F800000，结果 0x7FFFFFFF，R/G/B 全变。
    // 正确做法是只让 A 变：0x80FFFFFF。
    let raw = build(
        (60, 0, 25, 0, 0, 0),
        &[Obj::plain("a.t32")],
        &[&[
            key(0, (100, 100), (0, 0), 0x00FF_FFFF),
            key(10, (100, 100), (0, 0), 0xFFFF_FFFF),
        ]],
    );
    let r = Rat::parse(&raw).unwrap();
    let mid = r.sample(0, 5).unwrap();
    assert_eq!(mid.diffuse, 0x80FF_FFFF, "只该改 alpha 通道");
    assert_eq!(mid.alpha(), 0x80);
    assert!(!mid.is_invisible());
    assert_eq!(r.sample(0, 0).unwrap().alpha(), 0);
    assert!(r.sample(0, 0).unwrap().is_invisible());
}

#[test]
fn sample_keeps_angles_and_sound_from_the_left_keyframe() {
    // 角度/音效是「离散值」，转向未知、编号不能取平均，所以取左侧原值
    let mut a = key(0, (100, 100), (0, 0), 0);
    a.yaw = 0;
    a.roll = 45;
    a.sound_id = 301;
    let mut b = key(10, (100, 100), (0, 0), 0);
    b.yaw = -90;
    b.roll = 180;
    b.sound_id = 303;
    let raw = build((60, 0, 25, 0, 0, 0), &[Obj::plain("a.t32")], &[&[a, b]]);
    let r = Rat::parse(&raw).unwrap();
    let mid = r.sample(0, 4).unwrap();
    assert_eq!(mid.yaw, 0, "角度不该插值");
    assert_eq!(mid.roll, 45, "角度不该插值");
    assert_eq!(mid.sound_id, 301, "音效编号不该插值");
    assert_eq!(mid.pos, 0);
}

#[test]
fn sample_clamps_to_first_and_last_keyframe() {
    let raw = build(
        (60, 0, 100, 0, 0, 0),
        &[Obj::plain("a.t32")],
        &[&[
            key(10, (100, 100), (1, 2), 0),
            key(20, (100, 100), (3, 4), 0),
        ]],
    );
    let r = Rat::parse(&raw).unwrap();
    // 早于首帧 → 首帧
    let before = r.sample(0, 0).unwrap();
    assert_eq!((before.pt_x, before.pt_y), (1, 2));
    // 晚于末帧 → 末帧（保持，而不是消失）
    let after = r.sample(0, 9999).unwrap();
    assert_eq!((after.pt_x, after.pt_y), (3, 4));
}

#[test]
fn sample_of_out_of_range_object_is_none() {
    let raw = minimal();
    let r = Rat::parse(&raw).unwrap();
    assert!(r.sample(1, 0).is_none());
    assert!(r.sample(usize::MAX, 0).is_none());
}

// ---------------------------------------------------------------- 插值原语

#[test]
fn lerp_i32_rounds_to_nearest_and_clamps_at_ends() {
    assert_eq!(lerp_i32(0, 100, 0, 10), 0);
    assert_eq!(lerp_i32(0, 100, 10, 10), 100);
    assert_eq!(lerp_i32(0, 100, 5, 10), 50);
    // 四舍五入：0.5 进位、0.4 不进
    assert_eq!(lerp_i32(0, 1, 5, 10), 1);
    assert_eq!(lerp_i32(0, 1, 4, 10), 0);
    // 负数对称
    assert_eq!(lerp_i32(0, -100, 5, 10), -50);
    assert_eq!(lerp_i32(0, -1, 5, 10), -1);
    assert_eq!(lerp_i32(0, -1, 4, 10), 0);
    // 退化权重
    assert_eq!(lerp_i32(7, 9, 0, 0), 7, "den==0 该返回 a");
    assert_eq!(lerp_i32(7, 9, -3, 10), 7, "负权重该返回 a");
    assert_eq!(lerp_i32(7, 9, 20, 10), 9, "超权重该返回 b");
}

#[test]
fn lerp_i32_survives_extreme_i32_ends() {
    // delta 可达 2^32，用 i64 算会溢出；这里必须给出正确的中点。
    // 精确中点 = -2147483648 + (2^32-1)/2 = -0.5，按四舍五入到 0。
    assert_eq!(lerp_i32(i32::MIN, i32::MAX, 1, 2), 0);
    assert_eq!(lerp_i32(i32::MIN, i32::MIN, 1, 2), i32::MIN);
    assert_eq!(lerp_i32(i32::MAX, i32::MAX, 1, 2), i32::MAX);
    // 不 panic、不越界
    let _ = lerp_i32(i32::MIN, i32::MAX, i64::MAX, i64::MAX);
}

// ---------------------------------------------------------------- 边界 / 畸形

#[test]
fn rejects_short_and_wrong_magic() {
    assert!(matches!(Rat::parse(&[]), Err(RatError::TooShort { .. })));
    assert!(matches!(
        Rat::parse(b"RAT "),
        Err(RatError::TooShort { need: 24, got: 4 })
    ));
    let short = &minimal()[..HEADER_LEN - 1];
    assert!(matches!(Rat::parse(short), Err(RatError::TooShort { .. })));

    let mut bad = minimal();
    bad[..4].copy_from_slice(b"PRM ");
    assert!(matches!(Rat::parse(&bad), Err(RatError::BadMagic(_))));
    assert_eq!(
        Rat::parse(&bad).unwrap_err().to_string(),
        "RAT 魔数不对: [50, 52, 4D, 20]（应为 \"RAT \"）"
    );
}

#[test]
fn is_rat_is_a_cheap_prefilter() {
    assert!(is_rat(&minimal()));
    assert!(!is_rat(b"RAT "));
    assert!(!is_rat(b"PRM "));
    // 前 24 字节合法但后面被截断：is_rat 仍返回真，完整解析才报错
    assert!(is_rat(&minimal()[..HEADER_LEN]));
}

#[test]
fn huge_num_objects_is_rejected_before_allocating() {
    let mut raw = minimal();
    raw[0x14..0x18].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    match Rat::parse(&raw) {
        Err(RatError::ObjectTablePastEof { count, need, got }) => {
            assert_eq!(count, 0xFFFF_FFFF);
            // 0x18 + 0xFFFFFFFF * 56，必须用 u64 算，不能溢出
            assert_eq!(need, HEADER_LEN as u64 + 0xFFFF_FFFFu64 * OBJECT_LEN as u64);
            assert_eq!(got, raw.len());
        }
        other => panic!("期望 ObjectTablePastEof，实际 {other:?}"),
    }
}

#[test]
fn object_table_that_just_fits_but_leaves_no_room_for_tracks_is_an_error() {
    // 2 个对象但只有 1 个对象的记录空间
    let mut raw = minimal();
    raw[0x14..0x18].copy_from_slice(&2u32.to_le_bytes());
    assert!(matches!(
        Rat::parse(&raw),
        Err(RatError::ObjectTablePastEof { count: 2, .. })
    ));
}

#[test]
fn huge_key_count_is_rejected_before_allocating() {
    let mut raw = minimal();
    // 轨道头在 0x18+56；keyCount 在 +4
    let at = HEADER_LEN + OBJECT_LEN + 4;
    raw[at..at + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    match Rat::parse(&raw) {
        Err(RatError::KeysPastEof { index, count, .. }) => {
            assert_eq!(index, 0);
            assert_eq!(count, 0xFFFF_FFFF);
        }
        other => panic!("期望 KeysPastEof，实际 {other:?}"),
    }
}

#[test]
fn truncated_track_header_is_reported_with_its_index() {
    let raw = build(
        (60, 0, 0, 0, 0, 0),
        &[Obj::plain("a.tbm"), Obj::plain("b.tbm")],
        &[&[], &[]],
    );
    // 砍掉第二条轨道头的最后 1 字节
    let cut = &raw[..raw.len() - 1];
    match Rat::parse(cut) {
        Err(RatError::TrackHeaderPastEof { index, .. }) => assert_eq!(index, 1),
        other => panic!("期望 TrackHeaderPastEof，实际 {other:?}"),
    }
}

#[test]
fn trailing_bytes_are_a_hard_error_not_a_tolerated_padding() {
    // 这是本 crate 的正确定义所在：958/958 精确到 EOF，多一字节即布局理解错误。
    let mut raw = minimal();
    raw.push(0);
    match Rat::parse(&raw) {
        Err(RatError::TrailingBytes { consumed, len }) => {
            assert_eq!(consumed as usize, raw.len() - 1);
            assert_eq!(len, raw.len());
        }
        other => panic!("期望 TrailingBytes，实际 {other:?}"),
    }
    // 多一大堆也一样
    let mut raw = minimal();
    raw.extend_from_slice(&[0xAA; 512]);
    assert!(matches!(
        Rat::parse(&raw),
        Err(RatError::TrailingBytes { .. })
    ));
}

#[test]
fn every_truncation_of_a_valid_sample_errors_without_panic() {
    let raw = build(
        (60, 0, 300, 60, 120, 0x1521),
        &[Obj::plain("ptbase.tbm"), Obj::plain("ptbtn00.t32")],
        &[
            &[
                key(0, (108, 108), (0, 0), 0),
                key(25, (100, 100), (0, 0), 0),
            ],
            &[key(0, (100, 100), (229, 255), 0)],
        ],
    );
    for cut in 0..raw.len() {
        // 截断一律 Err（不能 panic、不能假装成功）
        assert!(
            Rat::parse(&raw[..cut]).is_err(),
            "截到 {cut} 字节竟然解析成功了"
        );
    }
    assert!(Rat::parse(&raw).is_ok());
}

#[test]
fn random_bit_flips_never_panic() {
    // 确定性 LCG，不引依赖。翻转任意一位只允许「解析失败」或「解析成别的东西」，
    // **不允许 panic / 越界**。
    let base = build(
        (60, 0x1712, 300, 60, 120, 0x8202),
        &[Obj::plain("ptbase.tbm"), Obj::plain("ptbtn00.t32")],
        &[
            &[
                key(0, (108, 108), (0, 0), 0),
                key(25, (100, 100), (0, 0), 0),
            ],
            &[key(0, (100, 100), (229, 255), 0)],
        ],
    );
    let mut state = 0x1234_5678u32;
    for _ in 0..2000 {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let pos = (state as usize) % base.len();
        let bit = ((state >> 16) as u8) % 8;
        let mut bad = base.clone();
        bad[pos] ^= 1 << bit;
        let _ = Rat::parse(&bad);
    }
}

// ---------------------------------------------------------------- 错误显示

#[test]
fn error_messages_carry_actionable_numbers() {
    let mut raw = minimal();
    raw.push(0);
    let e = Rat::parse(&raw).unwrap_err();
    let s = e.to_string();
    assert!(s.contains("解到"), "错误信息该说明解到哪: {s}");
    assert!(s.contains("残留"), "错误信息该说明剩多少: {s}");

    // Error trait 可用（能被 ? 包进 Box<dyn Error>）
    fn takes_err(_: Box<dyn std::error::Error>) {}
    takes_err(Box::new(e));
}
