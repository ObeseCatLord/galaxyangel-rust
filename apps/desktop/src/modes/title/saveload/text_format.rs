//! 槽位文本格式化与绘制基点（`FillSlotText` `0x00415940`）。
//!
//! # 原版的两条格式串
//!
//! `0x004D4088..0x004D4098` 是五个指向 GBK 格式串的指针（用 `pefile` 解引用核实过）：
//!
//! | 指针槽位 | 字符串 | 用处 |
//! |---|---|---|
//! | `0x004D4088` | `'%4d/%02.2d/%02.2d %2.2d:%2.2d 第'` | 有存档：时间前缀 |
//! | `0x004D408C` | `'章 %1.24s'` | 有存档：章节号 + 标题（**24 字节**） |
//! | `0x004D4090` | `'----/--/-- --:-- 第'` | 空存档：时间前缀 |
//! | `0x004D4094` | `'--'` | 空存档：章节号占位 |
//! | `0x004D4098` | `'章 ------------------------'` | 空存档：**24 个** `-` |
//!
//! 章节号那一段有个二分支（`0x00415A07: cmp eax, 0xA`）：
//!
//! ```text
//! [slot+0x20] < 10  →  GetStrFromIdx/查表 0x004D409C[chapter]   → '１'..'９'
//! [slot+0x20] >= 10 →  wsprintf("%2d", chapter)                → '10' / '12'
//! ```
//!
//! 那张表是 10 个指针：`[0]` 指向空串（`0x004EBE0C`）、`[1..=9]` 依次是
//! 全角 `'１'..'９'`（GBK 3 字节）。所以**章节 0 会变成一个空串**，
//! 而真实存档的章节号是 `1..=10`（见 [`super::slots`] 的模块文档）。
//!
//! # 这一行怎么定位
//!
//! `FillSlotText` 收了两个参数（`ret 8`），读一次就清楚：
//!
//! ```asm
//! 0x00415A58: mov ebx, [esp+0x90]       ; 第 2 个参数 = y
//! 0x00415A68: push 0                    ; 亮/暗？
//! 0x00415A6A: push ebx                  ; y
//! 0x00415A6B: push 0x50                 ; w = 80
//! 0x00415A6D: push eax                  ; x   ← 来自上一段的 GetRect+Move
//! 0x00415A72: call CreateTextObj
//! ```
//!
//! 而 `x` 来自两次 `GetRect` + `Move`（`0x00415AD4..0x00415AE6`），`y` 是在
//! `0x004150D4..0x00415144` 的循环里由 `+0x1E`（**30**）累加出来的，
//! 初值 `0x4E`（**78**）—— 注意 `78` 与 `.rat` 里槽位按钮的 `73`
//! 差 `5`：按钮矩形是 `(66, 73)` 高 27，文字基线比按钮顶低 5 像素。
//!
//! 本模块的 [`SLOT_TEXT_X`] / [`SLOT_TEXT_Y0`] 用的是**按钮矩形原点**
//! `(66, 73)`（`docs/95` §2.2 的实测坐标），因为它才是「第 i 槽在哪」的
//! 唯一真相；`78` 那个文字 y 是在它之上的 +5 偏移，见
//! [`SLOT_TEXT_Y_OFFSET`]。
//!
//! # 三条文字对象
//!
//! `FillSlotText` 一共 `CreateTextObj` 了三次（宽度 `80` / `0` / `0x124`），
//! 分别对应时间前缀、章节号、`章 + 标题` —— 原版靠三个独立 GObj 拼成一行，
//! 所以每段可以单独换色/淡入。本模块把它们保留成三条
//! [`SlotTextLine`]，让上层可以用 `fmt-font` 的 `draw_lines` 一次画完，
//! 也可以按需给某一段换色。

use rt_rat_scene::RatButtonManager;

use super::slots::{SlotMeta, SlotTable, SLOT_COUNT};

/// 第 `i` 槽的屏幕基点 **x**（`docs/95` §2.2：`pffbt00..10.t32` @ `x = 66`）。
pub(crate) const SLOT_TEXT_X: i32 = 66;

/// 第 0 槽的屏幕基点 **y**（`docs/95` §2.2：`y = 73 + 30*i`）。
pub(crate) const SLOT_TEXT_Y0: i32 = 73;

/// 槽与槽之间的行距（`docs/95` §2.2 的 `30`，也是 `0x00415135: add edx, 0x1e`）。
pub(crate) const SLOT_TEXT_STEP: i32 = 30;

/// 文字相对按钮矩形顶部的 y 偏移。
///
/// `FillSlotText` 的循环初值是 `0x4E = 78`，而按钮顶是 `73` —— 差 `5`。
/// 这个差值就是 `GetRect` + `Move` 之后文字对象相对按钮的落点。
pub(crate) const SLOT_TEXT_Y_OFFSET: i32 = 5;

/// 槽位文字的字号（原版 `CreateFontA(-20, "黑体")`，见 `docs/10` §3.1）。
///
/// 与正文同号：`fmt-font` 的 [`fmt_font::BODY_CELL_HEIGHT`] 就是 `20.0`。
///
/// 当前用的是 `fmt_font::BODY_CELL_HEIGHT`（同一个值）；这里保留具名常量
/// 是为了让「槽位该用多大字」在代码里仍是一个可被单独引用的**决定**。
#[allow(
    dead_code,
    reason = "与 fmt_font::BODY_CELL_HEIGHT 同值；保留为槽位字号的独立声明"
)]
pub(crate) const SLOT_TEXT_CELL_HEIGHT: f32 = 20.0;

/// 章节标题最多取多少个 GBK **字节**（`%1.24s` 的 `24`）。
///
/// 中文一个字 2 字节，所以最多 12 个汉字。截断必须按字节算才对得上原版。
pub(crate) const SUMMARY_MAX_CHARS: usize = 24;

/// 空槽那一行的标题占位：[`EMPTY_SUMMARY`]。注意它是 **24 个** `-`（`0x004E2484`）。
pub(crate) const EMPTY_SUMMARY: &str = "------------------------";

/// 一行文字在屏幕上的一段。
///
/// 原版用三个 `CreateTextObj` 拼一行（宽度 `80` / `0` / `0x124`），
/// 这里保留同样的分段，但把每段的 `x` 预算出来而不是靠调用方自己拼。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SlotTextLine {
    /// 槽索引（`0..11`）。
    pub(crate) slot: usize,
    /// 本段的屏幕基点。
    pub(crate) origin: (i32, i32),
    /// 本段文字（已解码的 UTF-8）。
    pub(crate) text: String,
}

/// 第 `slot` 槽（`0..11`）的屏幕基点 `(x, y)`。
///
/// 越界时按算式外推（`y = 73 + 30*slot`）：调用方拿它画诊断行时
/// 不希望「第 12 槽」静默跑到第 0 槽的位置。合法性判断用
/// [`super::SaveLoadMode::slot_button_id`]。
pub(crate) fn slot_text_origin(slot_idx: usize) -> (i32, i32) {
    (SLOT_TEXT_X, SLOT_TEXT_Y0 + SLOT_TEXT_STEP * slot_idx as i32)
}

/// 按原版 `%1.24s` 的规则截断标题：**按 GBK 字节算**，不切开一个汉字。
///
/// 超过 24 字节就一路砍到 `<= 24`。中文字按 2 字节算（`fmt_font::byte_width`
/// 的判据与 GBK 实际的字节长度恒等，见其文档）。
pub(crate) fn truncate_summary(text: &str) -> String {
    let mut used = 0usize;
    let mut out = String::new();
    for ch in text.chars() {
        let w = fmt_font::line_width(ch);
        if used + w > SUMMARY_MAX_CHARS {
            break;
        }
        used += w;
        out.push(ch);
    }
    out
}

/// 章节号的显示形式：`< 10` 用全角 `'１'..'９'`，`>= 10` 用两位十进制。
///
/// 依据 `0x00415A07..0x00415A2E`：`cmp eax, 0xA / jge` 之后一边查
/// `0x004D409C[chapter]` 表、一边 `wsprintf("%2d", chapter)`。
///
/// 章节 `0` 在表里命中 `0x004EBE0C`（一个空串），所以返回空串 ——
/// **不**把它当 `1`，也**不**当成 `'０'`（表里根本没有全角零）。
pub(crate) fn format_chapter(chapter: u32) -> String {
    const FULLWIDTH_DIGITS: [char; 9] = ['１', '２', '３', '４', '５', '６', '７', '８', '９'];
    match chapter {
        0 => String::new(),
        1..=9 => FULLWIDTH_DIGITS[(chapter - 1) as usize].to_string(),
        n => format!("{n}"),
    }
}

/// 一个槽的整行显示文本。
///
/// * 有存档：`"2025/03/04 20:29 第２章 <标题>"`（时间戳 + 全角章节号 + 24 字节标题）
/// * 空存档：`"----/--/-- --:-- 第--章 ------------------------"`
///
/// # 与原版格式串的对应
///
/// 原版是三次 `wsprintf` 拼到同一行（`CreateTextObj` 三次），拼出来的整行是
///
/// ```text
/// "%4d/%02.2d/%02.2d %2.2d:%2.2d 第" + <章节> + "章 %1.24s"
/// ```
///
/// 注意 `%4d` / `%2.2d` 都**不补零**（`%4d` 补空格、`%2.2d` 是「至少 2 位、
/// 不足补 0」），所以年份 `2025` 原样 4 位、月 `3` 补成 `03`。
/// 这里用等价的 Rust 格式化：年份照样 4 位、其余补零。
///
/// 标题为空时（[`SlotMeta::summary`] 还没查表填上）原版会 `%1.24s` 拿到空串，
/// 行尾就停在 `"章 "` 之后 —— 这里**同样不补占位**，让「标题还没接上」是可
/// 见的，而不是被一串假文字盖住。
pub(crate) fn format_slot_line(meta: Option<&SlotMeta>) -> String {
    let Some(meta) = meta else {
        return format!("----/--/-- --:-- 第--章 {EMPTY_SUMMARY}");
    };
    let t = &meta.time;
    let chapter = meta.chapter.map(format_chapter).unwrap_or_default();
    let summary = truncate_summary(&meta.summary);
    format!(
        "{:04}/{:02}/{:02} {:02}:{:02} 第{}章 {}",
        t.year, t.month, t.day, t.hour, t.minute, chapter, summary
    )
}

/// 把 11 个槽拆成逐段可绘制的行（供上层用 `fmt-font` 叠加渲染）。
///
/// 每槽当前产出一段：整行一条。原版的三段（宽 80 / 0 / 0x124）在
/// 「只用系统字体画一整行」的场景里没必要拆开 —— 拆开反而要求调用方知道
/// 每段各占多少像素。等将来要做「时间戳暗、章节号亮」这类分色时，
/// 再把 [`SlotTextLine`] 拆细即可（它本来就是「一段同色文字」的形状）。
///
/// 空槽也产出（[`EMPTY_SUMMARY`] 那 24 个 `-` 是原版画出来的，
/// 不是「没画」），因为原版的 11 行**总是**全画出来 —— 空槽靠 `%sb` 换图与
/// 破折号文字共同表达「这里没有存档」。
pub(crate) fn slot_text_lines(table: &SlotTable) -> Vec<SlotTextLine> {
    (0..SLOT_COUNT)
        .map(|slot| SlotTextLine {
            slot,
            origin: slot_text_origin(slot),
            text: format_slot_line(table.slot(slot)),
        })
        .collect()
}

/// 把槽位文字直接叠加渲染到一张画布上（`fmt-font` 的软件光栅）。
///
/// 这是「上层怎么用 [`slot_text_lines`]」的参考实现，也是视觉验收的手段：
/// 绘画布 → 存 PNG，人眼确认 11 行真的落在 `(66, 73 + 30*i)`。
///
/// 返回实际画上去的字形数（缺字体的机器上返回 `0`，不报错 ——
/// 文字渲染是「有字体就画」的可选能力，见 `fmt-font` 的模块文档）。
///
/// `dim_slots` 里列出的槽会被画成 `dim_color`（用于「空槽 / 禁用」的视觉提示）。
/// 它吃的是槽索引而不是按钮编号：调用方已经有 [`SlotTable::disabled_button_ids`]，
/// 两者之间的换算用 [`super::button_id_to_slot`]。
pub(crate) fn draw_slot_texts(
    canvas: &mut fmt_font::Canvas,
    font: &fmt_font::SystemFont,
    table: &SlotTable,
    dim_slots: &[usize],
    dim_color: [u8; 3],
    color: [u8; 3],
) -> usize {
    let mut drawn = 0usize;
    for line in slot_text_lines(table) {
        let rgb = if dim_slots.contains(&line.slot) {
            dim_color
        } else {
            color
        };
        let mut x = line.origin.0;
        // 文字基线比按钮顶低 5 像素（`0x4E` vs `73`），见模块文档
        let y = line.origin.1 + SLOT_TEXT_Y_OFFSET;
        for ch in line.text.chars() {
            if let Some(bmp) = font.rasterize_supersampled(ch, 1) {
                canvas.draw_glyph(&bmp, x, y, rgb, 1.0);
                drawn += 1;
            }
            x += font.advance(ch).round() as i32;
        }
    }
    drawn
}

/// 把「哪些槽被禁用」同步成文字颜色选择时用的槽索引（[`draw_slot_texts`] 的入参形状）。
///
/// 放在这里而不是让调用方自己 `map`：`button_id_to_slot` 是唯一的换算，
/// 多写一遍就多一处能把 `Load` 的 `210` 基号错用到 `Save` 上的地方。
pub(crate) fn dim_slots_for(table: &SlotTable, mode: super::SaveLoadMode) -> Vec<usize> {
    table
        .disabled_button_ids(mode)
        .into_iter()
        .filter_map(super::button_id_to_slot)
        .collect()
}

/// 一次性画好槽位文字，并按模式把「空槽禁用 / 最新槽锁定」同步给按钮管理器。
///
/// **这是给集成层准备的唯一入口**：它把
/// [`SlotTable::sync_button_states`] 与 [`draw_slot_texts`] 串起来，
/// 免得调用方漏掉其中一步（漏掉同步的话读档模式的空槽还是能点）。
///
/// 返回 `(画上去的字形数, 被禁用的按钮, 被锁定的按钮)`。
pub(crate) fn render_slots(
    canvas: &mut fmt_font::Canvas,
    font: &fmt_font::SystemFont,
    table: &SlotTable,
    mode: super::SaveLoadMode,
    mgr: &mut RatButtonManager,
    dim_color: [u8; 3],
    color: [u8; 3],
) -> (usize, Vec<i32>, Option<i32>) {
    let dim = dim_slots_for(table, mode);
    let drawn = draw_slot_texts(canvas, font, table, &dim, dim_color, color);
    let (disabled, locked) = table.sync_button_states(mode, mgr);
    (drawn, disabled, locked)
}
