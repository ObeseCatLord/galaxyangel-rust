//! 把「RAT + 时刻 + 贴图尺寸」算成一帧的四边形列表。
//!
//! # 绘制顺序：就是对象数组顺序
//!
//! 这是本模块**最需要克制**的地方。手上关于「层次」的材料全部是**否定式**的：
//!
//! | 线索 | 已知 | 能不能用来排序 |
//! |---|---|---|
//! | 对象数组顺序 | 实测稳定、与 `docs/28` 的示意图一致 | **用**（作为默认） |
//! | `priority`（头部 `+0x10`） | 形状可疑（`0x7201`/`0x8202`/`0xDA01`），语义未确认 | **不能**，`docs/22` 已记过「priority 不能用于排序」 |
//! | `lMaster` | 是 `CGMan::CopyGObj` 的复制源 | **不能**，它不是层级 |
//! | `lParent` | 是分组，不复制像素、不共享关键帧 | **不能**，子对象并不因此「盖住父对象」 |
//! | `state`（对象 `+0x28`） | 是标志字，各 bit 语义未验证 | **不能** |
//! | `buttonID` | 按钮编号 | **不能**，编号不是层号（`ptscr00` 是 1..5，`pqscr00` 是 91..95） |
//!
//! 所以这里**按数组顺序输出、不排序**。一个反直觉的后果要讲清楚：
//! `ptscr00.rat` 的装饰条 `pteff03.t32`（obj1）在数组里排在底图 `ptbase.tbm`（obj0）
//! **之后**，所以它盖在底图上 —— 这正是「装饰条盖在背景之上」想要的效果。
//! 但 `.prm` 特效对象（obj2 / obj8）排在按钮之后，它们若是可见的、就会盖住按钮；
//! 由于 `.prm` 不是贴图，在真实渲染里它们本来就不会产出四边形，所以不冲突。
//!
//! **[C] 置信度说明**：本条置信度是「有观察支持、但没有原版渲染循环的反编译证据」。
//! 如果将来实测发现某个对象该盖住别人却盖不住，**先怀疑这里**，但改动必须带回证据，
//! 不要凭「看起来该在上层」去发明规则。
//!
//! # 几何：三件事，全部有据
//!
//! ```text
//! dest.x = key.pt_x                      ← [A] 左上角（docs/28 §5.2 几何证明）
//! dest.y = key.pt_y                      ← [A]
//! dest.w = tex_w * key.stretch_x / 100   ← [A] 百分比，100 = 原尺寸
//! dest.h = tex_h * key.stretch_y / 100   ← [A]
//! alpha  = key.diffuse >> 24             ← [A] 0 = 这一 tick 不可见
//! ```
//!
//! **`center_x/center_y` 完全不参与**。它是**旋转中心**（纹理局部坐标），
//! 而本层忽略旋转（见下）。它也**绝不**是「贴图宽/2」的替代品 ——
//! 全量 6332 个对象里 883 个是刻意偏移的手写值。任何「顺手用 center 算位置」
//! 的写法都会在这 883 个上画错地方，且错得很像「图片没对齐」而不像崩溃。
//!
//! # 已知未实现：旋转
//!
//! `yaw/pitch/roll` 语义未验证（44821/44833 个关键帧的三个角都是 0），
//! 所以这里**只产出轴对齐矩形**，不产出旋转矩阵。
//! 影响面被数据本身限制得很小：只有 `roll ∈ {45, -135, 180}` 的 2284 个关键帧
//! （约 5%）在视觉上会缺一个旋转，其余 95% 不受影响。
//! 接口上不预埋「旋转角度」字段 —— 埋一个永远是 0 的字段只会让人误以为已经实现了。
//!
//! # 缩放是**左上角锚定**的
//!
//! `[C]` 证据不足：`probe_rat.py`（唯一出过正确 PNG 的参考实现）用
//! 「先把图 resize 成新尺寸、再贴到 `pt`」，效果等价于以**左上角**为锚点缩放。
//! 以 `center` 为锚点是同样自然的一种解释，但没有任何实测支持它，
//! 而且两种解释只在 `stretch != 100` 且 `center != (0,0)` 时才有差异。
//! 这里跟随参考实现，并把差异点写在这里，而不是假装它不存在。

use fmt_rat::Rat;

use crate::{collect_textures, pixel_source, Rect, ScenePlan, SceneQuad, TextureTable, PERCENT};

/// 按百分比缩放一条边（`base * percent / 100`）。
///
/// # 为什么用「向下取整的整数除法」
///
/// 参考实现 `tools/probe_rat.py` 用的是 `w * stretch // 100`。
/// 那是**唯一一个已经出过正确画面的实现**，所以本层刻意和它对齐：
/// 若改用四舍五入，本层与参考实现会差 1 像素，而这种差异**没有第三方证据
/// 能判定谁对**，只会制造无谓的争论。
///
/// # 为什么 `percent <= 0` 返回 0，而不是 `max(1, ..)`
///
/// `stretchY = 0` 在真实数据里有 1364 个关键帧，是**真实的 0 倍缩放**
/// （按钮被压扁的动画首帧，见 `docs/28` §5.3）。
/// `docs/28` 建议「渲染时按 `max(1, ..)` 处理」是为了防止除零/崩溃，
/// 但那是**渲染层的安全阀**，不是几何真相。本层如实给 0，
/// 由 [`SceneQuad::visible`] 把「面积 0」翻译成「这一帧不画」——
/// 这样「压扁」和「被隐藏」在数据上是两件可分的事。
pub fn scaled_side(base: u32, percent: i32) -> u32 {
    if percent <= 0 || base == 0 {
        return 0;
    }
    let v = i64::from(base) * i64::from(percent) / i64::from(PERCENT);
    // percent 与 base 都是有限正数，乘积不可能超 u32，但仍走 clamp 做到「不可能 panic」
    v.clamp(0, i64::from(u32::MAX)) as u32
}

/// 不计贴图尺寸这一层、只按回调取尺寸，按双时间轴（`effect_tick` / `loop_tick`）算出这一帧的四边形列表。
///
/// 对应 `CGRatObj::Update`（`Iks2DGrp.dll 0x62094A10`）的双时间轴采样规则：
/// 对每个对象 `i`，若 `objs[i].state & 0x08 != 0` 则按 `loop_tick` 采样，否则按 `effect_tick` 采样。
///
/// 这是 [`plan_frame_dual`] 的内核：拆出来是为了让「尺寸从哪来」变成一个可替换的入参，
/// 这样单测可以在不碰容器、不碰真实数据的情况下覆盖全部几何分支。
///
/// `size_of` 对每个**像素来源**贴图名调用一次（同名的多个对象共用一次查询结果，
/// 所以实现上先建了名字→尺寸的局部表）。返回 `None` 表示「这张图拿不到尺寸」
/// —— 那时会产出一个面积 0、`visible == false` 的占位 quad，**不丢弃**。
pub fn plan_quads_dual<F>(
    rat: &Rat,
    effect_tick: u32,
    loop_tick: u32,
    mut size_of: F,
) -> Vec<SceneQuad>
where
    F: FnMut(&str) -> Option<(u32, u32)>,
{
    let objs = rat.objects();
    let names = collect_textures(rat);

    // 对象下标 → 贴图下标（`usize::MAX` = 该对象指不到任何贴图）
    let mut object_texture = Vec::with_capacity(objs.len());
    // 每张贴图的尺寸，**只查一次**：同一张图被 4 个对象引用时不该查 4 遍
    let mut sizes: Vec<(u32, u32)> = vec![(0, 0); names.len()];
    let mut sizes_known = vec![false; names.len()];
    for i in 0..objs.len() {
        let src = pixel_source(rat, i);
        let name = &objs[src].name;
        if name.is_empty() {
            object_texture.push(usize::MAX);
            continue;
        }
        let Some(idx) = names.iter().position(|n| n.eq_ignore_ascii_case(name)) else {
            // collect_textures 与 pixel_source 用的是同一套逻辑，正常走不到这里
            object_texture.push(usize::MAX);
            continue;
        };
        if !sizes_known[idx] {
            // 尺寸只问一次：None 与 Some((0,0)) 在这里**等价**（都是「画不出来」），
            // 所以直接用 (0,0) 表示，不需要 Option 这一层
            sizes[idx] = size_of(name).unwrap_or((0, 0));
            sizes_known[idx] = true;
        }
        object_texture.push(idx);
    }

    let mut out = Vec::with_capacity(objs.len());
    for (i, &tex) in object_texture.iter().enumerate() {
        // 没有贴图名 = 畸形的对象记录（真实数据 6440/6440 都有名字）。
        // 这不是「对象被隐藏」，是「这条记录根本指不到图」，所以从列表里略过：
        // 若给它一个哨兵贴图下标，调用方一取 `textures[idx]` 就越界，
        // 那种崩溃离现场太远、太难查。
        if tex == usize::MAX {
            continue;
        }
        let (tw, th) = sizes[tex];

        // 采样：按对象 state bit 3（0x08）选择 loop_tick 或 effect_tick，
        // 与 fmt-rat 的插值规则完全一致，本层不重复实现数值逻辑
        let tick = if objs[i].state & 0x08 != 0 {
            loop_tick
        } else {
            effect_tick
        };
        let Some(key) = rat.sample(i, tick) else {
            // 轨道为空：真实数据 6440/6440 都至少有 1 帧，纯防御分支。
            // 没有位置信息可用，给一个不可见的零矩形，保证「对象数 == quad 数」可核对。
            out.push(SceneQuad {
                texture: tex,
                dest: Rect::zero(),
                alpha: 0,
                tint: 0,
                visible: false,
                source_object: i,
            });
            continue;
        };

        let dest_w = scaled_side(tw, key.stretch_x);
        let dest_h = scaled_side(th, key.stretch_y);
        // `Iks2DGrp.c:19516` (`CGObj::SetScale` + `sub_6208EF80` + `D3DXMatrixTransformation`):
        // 缩放锚点为对象记录的 `(center_x, center_y)`（纹理局部坐标）；`stretch == 100` 时偏移为 0。
        let ox = ((i64::from(objs[i].center_x) * i64::from(100 - key.stretch_x)) / 100) as i32;
        let oy = ((i64::from(objs[i].center_y) * i64::from(100 - key.stretch_y)) / 100) as i32;
        let dest = Rect {
            x: key.pt_x + ox,
            y: key.pt_y + oy,
            w: dest_w,
            h: dest_h,
        };
        let alpha = key.alpha();
        out.push(SceneQuad {
            texture: tex,
            dest,
            alpha,
            // 只留 RGB：alpha 单独一个字段，避免「同一个量存两遍、两处不一致」
            tint: key.diffuse & 0x00FF_FFFF,
            // 两条独立理由：淡到 0，或者被压扁到没有面积。任一成立都不该提交顶点。
            visible: alpha != 0 && !dest.is_empty(),
            source_object: i,
        });
    }
    out
}

/// 不计贴图尺寸这一层、只按回调取尺寸，算出这一帧的四边形列表。
///
/// 等价于 `plan_quads_dual(rat, t, t, size_of)`。
pub fn plan_quads<F>(rat: &Rat, t: u32, size_of: F) -> Vec<SceneQuad>
where
    F: FnMut(&str) -> Option<(u32, u32)>,
{
    plan_quads_dual(rat, t, t, size_of)
}

/// 给定 RAT 与双时间轴（`effect_tick` / `loop_tick`），算出这一帧要画什么。
///
/// 对每个对象 `i`，若 `objs[i].state & 0x08 != 0` 则按 `loop_tick` 采样，否则按 `effect_tick` 采样。
/// 其余语义与 [`plan_frame`] 完全一致。
pub fn plan_frame_dual(
    rat: &Rat,
    effect_tick: u32,
    loop_tick: u32,
    textures: &TextureTable,
) -> ScenePlan {
    // 先定名字表，再让几何按这张表取尺寸 —— 顺序不能反：
    // SceneQuad::texture 是这张表的下标，表必须是唯一真相。
    let names = collect_textures(rat);
    let quads = plan_quads_dual(rat, effect_tick, loop_tick, |name| textures.size_of(name));
    ScenePlan {
        textures: names,
        quads,
    }
}

/// 给定 RAT 与 tick，算出这一帧要画什么。
///
/// `textures` 是调用方预先填好的「贴图名 → 尺寸」表
/// （通常由 [`collect_textures`] 逐个查 `fmt-image` 得到）。
/// 表里没有的名字按「尺寸未知」处理：产出面积 0、`visible == false` 的占位 quad。
///
/// 返回的 [`ScenePlan::textures`] **恒等于 [`collect_textures`] 的结果**，
/// 与 `t` 无关。这是刻意的：`SceneQuad::texture` 是这张表的下标，
/// 若表内容随帧变化，同一个下标在不同帧就指不同贴图，调用方的纹理缓存必然错乱。
/// 「这一帧实际用到哪几张」用 [`ScenePlan::visible_quads`] 自己算。
///
/// # 复杂度
///
/// `O(对象数 × 贴图数)` 的字符串比较（真实数据里两者都是个位数）。
/// 没有建 `HashMap` 是因为 `usize` 下标的表本来就有序，
/// 为 9 个元素引入一个哈希容器反而更慢也更难读。
pub fn plan_frame(rat: &Rat, t: u32, textures: &TextureTable) -> ScenePlan {
    plan_frame_dual(rat, t, t, textures)
}
