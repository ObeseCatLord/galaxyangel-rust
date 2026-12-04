# 56 ADV 按钮系统（`Adv.tbl` #0..#27）

> 产出：`uibtn`　日期：2026-12-04
> 代码：`apps/desktop/src/modes/adv/ui_buttons.rs`（新建，2371 行含测试）
> 格式层扩展：`crates/fmt-tbl/src/lib.rs` 的 `get_by_id` / `get_by_id_str` / `ids_in`（+185 行）
> 模块声明：`apps/desktop/src/modes/adv/mod.rs` 加 6 行（`mod ui_buttons;` + 注释，**不接线**）
> 数据源：`D:\ga\Dat\gadat032.pak` / `gadat000.pak`（**只读**，未改动任何字节）
> 复现工具：`target/uibtn_*.py`（9 个临时脚本，按约定放 `target/`，见 §10）

---

## 0 结论摘要

| 问题 | 结论 | 强度 |
|---|---|---|
| 28 个 ordinal 下标是什么 | `id=0..27`，值全是贴图名；22 个 `.t32` + 6 个 `.tan` | 全量验证（40 条记录逐条读） |
| 三组 × 三态怎么来的 | 22 个 T32 按 T32 头的 `pos` 聚类：A 组 y≈357、B 组 y≈389~395、C 组 x=566 竖排 | 实测 |
| A 组是不是对话界面那排按钮 | **是**。三个矩形都完整落在 `TALK_WIN`（122,341,504,134）内，顶边距 16/19/16，从左到右 `Auto→↕→✕` | 与原版截图吻合 + 算术断言 |
| `f` 态是什么 | **纯换色的同一张图**：alpha 通道逐字节相同（6/6 对，差异像素 0/529、0/920） | 逐字节实测 |
| `f` 何时出现 | **未确认** | — |
| `b` 态是什么 | **同 alpha、降低对比度**：外框不变，内部图案整体压暗压平（sd 43.8→30.8，p90 145→105）。alpha 覆盖率**完全不变**（0.955/0.758 与常态逐位相同） | 像素统计实测（`target/uibtn_fill.py`） |
| `b` 何时出现 | **弱推断**：C 组这批的头 `status` 从 `0x01000D00` → `0x01000C00`，像"按下" | 推断 |
| 哪些槽有 `b` 态 | **只有 4 个**：`id=9/19/26/27`。9 个槽里 5 个没有 | 全量验证 |
| C 组 `b` 态的归属 | `id=26`(pabtn22b) → **↑** 槽，`id=27`(pabtn23b) → **↓** 槽（**交叉**，不是同号对同号） | 位置 + 像素双重印证 |
| `.tan`（`l` 变体） | `TAN ` 格式，本任务**不实现**；头部结构已观察（见 §5），但**没有逐字段验证** | 已记录，未实现 |

**一句话**：「三组九态」这个说法在**文件层面**不成立 —— 实际是 **22 张 T32**（9 个常态 + 9 个 `f` + 4 个 `b`）+ **6 个 TAN**（2 个 `l` + 4 个光标）。9×3=27 个槽位组合里有 **5 个格子是空的**。

---

## 1 28 项逐条对照表

`id` = `Adv.tbl` 的 ordinal 下标，`key == id`（`docs/11` §1.4）。
全部数字可用 `python target\uibtn_probe.py` 重算。

| id | 值 | 类型 | pos (x,y) | 尺寸 | priority | 归属 |
|---:|---|---|---|---|---|---|
| 0 | `pacsr.tan` | TAN 4524B | — | — | — | 光标（另一任务） |
| 1 | `pabtn03.t32` | T32 | (534,357) | **40×23** | 4384 | A `Auto` 常态 |
| 2 | `pabtn02.t32` | T32 | (574,360) | 23×23 | 4384 | A `↕` 常态 |
| 3 | `pabtn01.t32` | T32 | (597,357) | 23×23 | 4384 | A `✕` 常态 |
| 4 | `pacsr.tan` | TAN 4524B | — | — | — | 光标 |
| 5 | `pabtn03f.t32` | T32 | (534,357) | 40×23 | **4386** | A `Auto` f |
| 6 | `pabtn02f.t32` | T32 | (574,360) | 23×23 | **4386** | A `↕` f |
| 7 | `pabtn01f.t32` | T32 | (597,357) | 23×23 | **4386** | A `✕` f |
| 8 | `pabtn03l.tan` | **TAN 30052B** | (534,357)† | (40×23)† | (4385)† | A `Auto` l —— **未实现** |
| 9 | `pabtn01b.t32` | T32 | (597,357) | 23×23 | 4384 | A `✕` b |
| 10 | `patcsr.tan` | TAN 4524B | — | — | — | 光标 |
| 11 | `pabtn13.t32` | T32 | (475,395) | **40×23** | 6416 | B `Auto` 常态 |
| 12 | `pabtn12.t32` | T32 | (515,389) | 23×23 | 6416 | B `↕` 常态 |
| 13 | `pabtn11.t32` | T32 | (538,395) | 23×23 | 6416 | B `✕` 常态 |
| 14 | `patcsr.tan` | TAN 4524B | — | — | — | 光标 |
| 15 | `pabtn13f.t32` | T32 | (475,395) | 40×23 | **6418** | B `Auto` f |
| 16 | `pabtn12f.t32` | T32 | (515,389) | 23×23 | **6418** | B `↕` f |
| 17 | `pabtn11f.t32` | T32 | (538,395) | 23×23 | **6418** | B `✕` f |
| 18 | `pabtn13l.tan` | **TAN 30052B** | (475,395)† | (40×23)† | (6417)† | B `Auto` l —— **未实现** |
| 19 | `pabtn11b.t32` | T32 | (538,395) | 23×23 | 6416 | B `✕` b |
| 20 | `pabtn21.t32` | T32 | (566,412) | 23×23 | 6416 | C `↰` 常态 |
| 21 | `pabtn23.t32` | T32 | (566,**342**) | 23×23 | 6416 | C `↑` 常态 |
| 22 | `pabtn22.t32` | T32 | (566,**370**) | 23×23 | 6416 | C `↓` 常态 |
| 23 | `pabtn21f.t32` | T32 | (566,412) | 23×23 | **6418** | C `↰` f |
| 24 | `pabtn23f.t32` | T32 | (566,342) | 23×23 | **6418** | C `↑` f |
| 25 | `pabtn22f.t32` | T32 | (566,370) | 23×23 | **6418** | C `↓` f |
| 26 | `pabtn22b.t32` | T32 | (566,**342**) | 23×23 | 6416 | C **`↑`** b ⚠ 交叉 |
| 27 | `pabtn23b.t32` | T32 | (566,**370**) | 23×23 | 6416 | C **`↓`** b ⚠ 交叉 |

†：TAN 头在 0x14/0x18/0x1C/0x20/0x24 处的值，**按「同名 T32 的常数」对照**读出来的，
不是从 TAN 的规格读出来的。见 §5。

---

## 2 三组语义（推断与实测分开写）

### 2.1 A 组 = 对话界面按钮栏【实测】

**证据链（三级，互相独立）**：

1. **用户给的原版截图**：`TALK_WIN` 右侧三个按钮 `Auto` + `↕` + `✕`，换算后位置
   等于 (534,357)/(574,360)/(597,357)。这条是任务书给的，我作为外部证据接受。
2. **我自己的算术复核**：三个 T32 头的 `pos` 全部**完整落在** `TALK_WIN`
   (122,341,504,134) 内；顶边距分别 16/19/16；从左到右 x 单调增 534 < 574 < 597；
   三个矩形两两不重叠。
3. **图标形状**：`pabtn03` 里能读出 `Auto` 四个字母（ASCII 亮度图），`pabtn01` 是
   **✕**，`pabtn02` 是**上下双向箭头的菱形**。与截图逐图标对上。

`ui_buttons` 的 `talk_win_overlap_confirms_group_a_is_the_talk_bar` 把 1/2 两级
变成了断言（含「顶边距必须 16/19/16」这种精确值）。

### 2.2 B 组 = 第二排【未确认】

几何上 B 组三个矩形 (475~561, 389~418) **也完整落在** `TALK_WIN` 内，
所以"第二排"是个合理的**猜想**，但：

- 没有代码证据说它何时显示；
- 与原版截图对比时，用户的截图里**只有 A 组那一排**（`pabtn11/12/13` 不在截图里）。

**所以 B 组既没被证实也没被证伪**。我按"存在但默认不显示"处理
（`Visible::TALK_BAR` 只开 A 组），并在模块文档里明确标了未确认。

### 2.3 C 组 = 竖排翻页【形状判断，非代码证据】

x 恒为 566，y = 342 / 370 / 412，是**竖排**。三个图标按 ASCII 亮度图逐个读出的形状是：

| id | 形状（逐行剖面） | 我给的语义 |
|---|---|---|
| 20 | 左侧一条长竖笔 + 右上角钩 | `↰` 返回 |
| 22 | 上宽下窄的双层箭头 | `↓` 下翻 |
| 21 | 上尖下宽的双层箭头 | `↑` 上翻 |

**这是看图看出来的，不是代码证据。** 唯一能说的强一点的话是：
三个图标里两个是**方向相反的箭头对**，一个**完全不是箭头**，
这与"上一页/下一页/返回"的界面惯例一致 —— 但那是惯例，不是逆向。

---

## 3 `f` 态 = 纯换色【逐字节实测】

对 6 对（A 组 3 对 + C 组 3 对）逐通道比对：

```text
alpha 通道逐字节相同：6/6
  pabtn01 vs pabtn01f   差异像素 0/529
  pabtn02 vs pabtn02f   差异像素 0/529
  pabtn03 vs pabtn03f   差异像素 0/920
  pabtn21 vs pabtn21f   差异像素 0/529
  pabtn22 vs pabtn22f   差异像素 0/529
  pabtn23 vs pabtn23f   差异像素 0/529
RGB 平均绝对差：73~82
priority：4384 → 4386，6416 → 6418（恒 +2，来自 T32 头，不是我加的常量）
```

**结论**：`f` 是同一形状的另一套配色（青蓝描边+深蓝底 → 品红底+金边），
**轮廓一个像素都没动**。所以「切到 `f` 态」在渲染上等价于"换一张贴图 + 层序 +2"，
不会产生任何位移。

**用途**：这条让接线层可以放心地用"交换 texture handle"实现 `f`，
不需要重新算坐标。`switching_to_focus_never_moves_a_button` 测试把这条钉住了。

**但 `f` 何时出现仍未确认** —— 可能是鼠标悬停、可能是自动播页时的闪烁、
可能是"当前激活"标记。`task-63`（`blink`）在查，我没碰。

---

## 4 C 组 `b` 态的交叉：**照位置走，不照名字**

任务书已指出 `pabtn22b` 在 y=342、`pabtn23b` 在 y=370，与常态 **22=370 / 23=342 互换**。
我做了**内容**侧验证（外框以内做归一化互相关，`|r|→1` 表示同型）：

| 文件 | 头里的 pos | vs `pabtn23`(↑) | vs `pabtn22`(↓) |
|---|---|---|---|
| `pabtn22b` | (566,**342**) | **r=+0.957** | r=+0.886 |
| `pabtn23b` | (566,**370**) | r=+0.887 | **r=+0.956** |

**位置与内容互相印证**：`pabtn22b` 就是"y=342 那个 ↑"的按下态。

如果按名字对号入座（`22b` → `22` 槽），按下时图标会从 342 **跳到** 370 —— 肉眼可见的错位。
`c_group_pressed_states_are_crossed_by_position_not_name` 测试专门钉这条。

> 这也是「T32 头的 pos 是唯一权威」这条约束的实际价值：文件名的序号不可信。

---

## 4b `b` 态与 `f` 态的**性质完全不同**（实测）

这一节纠正一个我一开始凭肉眼写错的说法。第一版我写「`b` = 青蓝实心填充」——
看起来像，但量化之后**alpha 通道三个态逐位相同**：

```text
                   alpha 覆盖率   alpha 满值率   平均 alpha
pabtn01 (常态)        0.955         0.758        218.5
pabtn01f (f)          0.955         0.758        218.5
pabtn01b (b)          0.955         0.758        218.5
```

**所以 `b` 不是「加了填充」**——轮廓一模一样，没有多画一个像素。真正变的是
**内部亮度分布**（去外框 3px，只统计 `alpha>128` 的像素）：

| 文件 | 态 | 内部均值亮度 | **标准差** | p50 | **p90** |
|---|---|---:|---:|---:|---:|
| `pabtn01` | A ✕ 常态 | 89.7 | **43.8** | 93 | **145** |
| `pabtn01f` | A ✕ f | 109.8 | **62.8** | 105 | **210** |
| `pabtn01b` | A ✕ b | 72.2 | **30.8** | 76 | **105** |
| `pabtn11` | B ✕ 常态 | 89.7 | 43.8 | 93 | 145 |
| `pabtn11b` | B ✕ b | 72.2 | 30.8 | 76 | 105 |
| `pabtn23` | C ↑ 常态 | 90.0 | 45.7 | 82 | 158 |
| `pabtn22b` | C ↑ b | 83.4 | 38.7 | 82 | 135 |

**两个态的方向相反**：

- `f`：**加大对比度**（sd 43.8→62.8，高光被提亮到 210）—— 像「点亮/高亮」
- `b`：**降低对比度**（sd 43.8→30.8，高光被压到 105）—— 像「按下/失效」

这**支持**（但不是证明）`f`=悬停/激活、`b`=按下的常见 UI 惯例。
`b` 的 `status` 字段也从 `0x01000D00` 变成 `0x01000C00`（C 组），与「另一种状态」相符。

**仍然未确认**：这两个态各自的**触发条件**。本条只说明「它们的像素性质是什么」，
不说明「什么时候用它」。复现：`python target\uibtn_fill.py`。

---

## 5 `.tan`：已知存在、格式不同、**未实现**

### 5.1 结论

| 文件 | 大小 | magic | 处理 |
|---|---|---|---|
| `pabtn03l.tan` | 30052 | `TAN ` | **不实现** |
| `pabtn13l.tan` | 30052 | `TAN ` | **不实现** |
| `pacsr.tan` | 4524 | `TAN ` | 光标，别的任务 |
| `patcsr.tan` | 4524 | `TAN ` | 光标，别的任务 |

**为什么不做**：`TAN ` 不是 T32，`fmt_image::sniff` 不认识它，
`assets::load_texture` 会明确报错。解码它需要先逆出 TAN 的文件结构，
那是另一个任务，且**没有本任务的任何证据**说明 `l` 何时出现。
`ButtonSet` 会把它记进 `skipped()`（带原因），**不静默丢弃**。

### 5.2 已观察到的字节结构（**只记录，不能当规格用**）

```text
TAN 头（假设与 T32 同构的 0x28 字节，未验证）：
  0x00  char[4] "TAN "
  0x04  u32     版本/标志   pabtn03l=0x01020500  pacsr=0x01020D02
  0x08  u32     ? = 1
  0x0C  u32     帧数         pabtn03l=8  pacsr=10
  0x10  u32     ? = 0
  0x14  u32     priority     pabtn03l=4385  pabtn13l=6417
                            ↑ 恰好夹在常态(4384/6416)与 f(4386/6418)之间
  0x18  i32     posX         534 / 475   ← 与同名 T32 完全一致
  0x1C  i32     posY         357 / 395   ← 与同名 T32 完全一致
  0x20  u32     W            40          ← 与同名 T32 完全一致
  0x24  u32     H            23          ← 与同名 T32 完全一致
  0x28  ...     帧数据
```

`0x0C` 的"帧数"不是猜的：文件体里能搜到**恰好这么多个** `T32 ` magic
（`pabtn03l` 8 个、`pacsr` 10 个，第一个在 0xC4=196）。

**所以"很可能是串 T32 帧 + 时间轴"** —— 但：

- 帧之间有没有时间字段？没验证；
- 8 帧按什么顺序/时长播？没验证；
- `priority=4385` 夹在中间是不是"闪烁用第三层"？没验证。

**这些都没查，本任务明确要求不实现，所以没有继续追。** 这条留给后续任务。

---

## 6 未确认清单（**不要**当成原版行为）

| # | 问题 | 状态 | 代码里的处理 |
|---|---|---|---|
| 1 | B 组何时显示 | **未确认** | 调用方传 `Visible`，`TALK_BAR` 只开 A 组 |
| 2 | C 组何时显示 | **未确认** | 同上 |
| 3 | `f` 是悬停还是闪烁 | **未确认**（`task-63` 在查） | 由调用方切 `ButtonStates` |
| 4 | `b` 的确切触发 | **弱推断**（C 组 `status` 0x01000D00→0x01000C00） | 由调用方切 |
| 5 | 缺 `b` 态的 5 个槽按下时画什么 | **未确认** | `id_or_fallback` 退回常态（**这是取舍**） |
| 6 | `↰/↓/↑` 的功能语义 | **形状判断**，非代码证据 | 只描述"长得像" |
| 7 | `.tan` 的帧时序 | **未查** | 不实现 |
| 8 | `priority` 4384 与 `TIME_WIN` 同档会不会打架 | **未验证**（两者矩形不重叠：`TIME_WIN` 在 (3,31)，A 组在 y=357） | 交给 lead 接全局层序时定 |
| 9 | B 组 priority 6416 与 `BS_WIN`(6400)/`TELOP_WIN`(6400) 的相对关系 | **未验证** | 同上 |

### 6.1 对任务书的一处纠正：`b` **不是**「青蓝实心」

任务书 §配色规律 写「`b` = 青蓝**实心**」。这条**不成立**，量化证据：

```text
                   alpha 覆盖率   alpha 满值率   平均 alpha   不透明像素数
pabtn01.t32 (常态)    0.955         0.758        218.5          417
pabtn01f.t32 (f)      0.955         0.758        218.5          417
pabtn01b.t32 (b)      0.955         0.758        218.5          417
```

三个态的 **alpha 通道逐位相同**，不透明像素数一模一样（417）。「实心填充」
意味着多出不透明像素或 alpha 变高，而这两件事都没有发生。真正变化的是
**内部亮度对比度下降**（sd 43.8→30.8、p90 145→105，见 §4b）。

这也解释了为什么肉眼会看成「实心」：内部图案被压暗压平后，整个按钮**看起来**
像一块均匀的填充色。可视化证据：`target/uibtn_b_vs_normal.png`（把 `b` 拉伸
对比度后能看清内部图案仍在）、`target/uibtn_group_a_zoom.png` 第三行。

其余关于 `b` 的描述（哪些槽有、位置交叉）任务书是**对的**，我已逐条复验。

---

## 7 格式层扩展：`fmt-tbl` 按 id 取值

### 7.1 为什么要扩展

原有 API 只有 `get(段, 名字)` / `get_by_index(段, 下标)`。`Adv.tbl` 的按钮项是
**ordinal**（`name_off == 0`），而 `get_by_index` 的判据是 `key == index`。
虽然真实数据上 `id == key` 恒成立（`docs/11` §1.4 全量验证），但「表声明的下标」
语义上就是 `id` 字段，不是 `key`。分开实现更直白，也便于将来处理两者不一致的表。

### 7.2 新增 API

| API | 判据 | 用途 |
|---|---|---|
| `get_by_id(段, id)` | `name_off == 0 && id == 期望` | 按表声明的下标取 |
| `get_by_id_str(段, id)` | 同上 + UTF-8 | 同上，返回 `String` |
| `ids_in(段)` | `name_off == 0` 的 `id` 升序去重 | 遍历稀疏下标集 |

### 7.3 怎么验证扩展是对的

**三层验证，都是可复跑的测试**：

1. **合成表钉住「与 `get_by_index` 是两个查询」**
   `get_by_id_and_get_by_index_are_distinct_queries`：
   把某条记录的 `id` 从 0 改成 7（`key` 不动），然后断言
   - `get_by_index(段, 0)` 仍命中（key 没改）
   - `get_by_id(段, 0)` 变成 `None`（id 改了）
   - `get_by_id(段, 7)` 命中同一条记录
   
   这条**只有把两者实现成不同判据才能通过**。如果两个函数是同一个东西，第三条必红。

2. **`name_off == 0` 判据钉住「不误命中 named」**
   `get_by_id_never_matches_named_entries`：named 条目的 `id` 恒为 `0xFFFFFFFF`
   （`docs/11` §1.4），所以 `get_by_id(段, 0xFFFFFFFF)` 必须返回 `None`，
   而不是"碰巧排在前面的那个名字的值"。

3. **真实数据全量核对**
   `real_table_names_match_documented_ids`（在 `ui_buttons.rs`）：
   对 `Adv.tbl` 的 `id=0..27` 逐条断言值等于 `docs/11` §4.1 的记录
   （28 个字符串，一字不差），外加 `ids_in(ADV) == [0..28)`（无跳号）
   和 `get_by_id(ADV, 28) == None`（ordinal 到 27 为止）。
   
   `ids_in_reports_sparse_ordinal_ids_sorted_and_deduped`（在 `fmt-tbl`）：
   造一个稀疏下标样本（0/10/40/40），断言 `ids_in` 升序去重 ——
   这条覆盖了"ordinal 下标稀疏"这个真实特性（`docs/11` §1.4）。

### 7.4 测试计数

- `fmt-tbl` 单测：**+4**（15 → 19）
- `desktop` 的 `ui_buttons` 模块：**25 个 `#[test]`**（默认跑 25 条，其中 1 条 `#[ignore]`）→
  **24 passed + 1 ignored**
- 全量：`cargo test --offline -p desktop --bin desktop` → **372 passed / 0 failed / 6 ignored**
- `cargo test --offline -p desktop`（含 `tests/input_audit.rs`）→ 372 + 10 全绿
- `cargo test --offline -p fmt-tbl` → 19 + 5 + 1 doc-test 全绿
- `cargo clippy --offline -p desktop --all-targets` 与 `-p fmt-tbl --all-targets`：
  `ui_buttons.rs` / 我新增的 `fmt-tbl` 代码 **0 条警告**（`fmt-tbl` 里剩下的 1 条
  `collapsible_if` 在 `parse()` 的 361 行，是改造前就有的，不在我的 diff 里）
- `rustfmt --check`：我改的 2 个 `.rs` 文件 **0 差异**
  （仓库整体有既存的格式化漂移，不是本次引入，我没去动别人的文件）

---

## 8 截图（交付证据）

全部由 `ui_buttons_render_screenshots`（`#[ignore]`）生成，落在 `target/`：

```powershell
cargo test --offline -p desktop --bin desktop ui_buttons_render_screenshots -- --ignored --nocapture
```

| 文件 | 内容 | 与原版截图的对应 |
|---|---|---|
| `target/uibtn_group_a_in_talk_win.png` | **原位**：`TALK_WIN` 底图 + A 组三个常态，品红框标出 | 对应原版截图的 `Auto`+`↕`+`✕`，位置一致 |
| `target/uibtn_group_a_crop.png` | 上一张的 460..640 × 330..420 区域 4 倍放大（临时脚本裁的，**最直观**） | 可以直接和原版截图右侧那排逐像素比 |
| `target/uibtn_three_groups_in_place.png` | **原位**：三组九个常态全开（B 在 A 下方、C 在右侧竖排） | 展示三组之间的位置关系 |
| `target/uibtn_groups_x_states_grid.png` | **对照表**：行=态，列=槽，2 倍放大。空格 = 表里没有这一态 | 三态外观逐格对比 |
| `target/uibtn_group_a_zoom.png` | A 组三态 4 倍放大：常态/f/b 三行 × Auto/↕/✕ 三列 | 看清单个按钮的三个态 |

**三组九态的可视性**：对照表图里 **22 格**（不是 27��，因为 5 个槽没有 `b` 态。
缺的格子**留空**，不画降级态去凑数 —— 凑数会让人误以为原版有那张图。

---

## 9 接线（由 lead 做）

本模块**未被绘制路径调用**（`modes/adv/mod.rs` 里只加了 `mod ui_buttons;` 让它参与
编译与测试）。接线三步：

```rust
// 1. 起场景时（与 bg_table / place_table 同一处）
let buttons = ui_buttons::ButtonSet::load_default(&assets).ok();
let button_states = ui_buttons::ButtonStates::all_normal();
let button_visible = ui_buttons::Visible::TALK_BAR;   // ← 只有 A 组是实锤

// 2. 每帧出计划
if let Some(set) = &self.buttons {
    let plan = ui_buttons::ButtonPlan::build(set, &self.button_states, self.button_visible);
    for s in &plan.sprites {
        // s.resource → 已上传的 texture；s.x/s.y 直接用（来自 T32 头）
        // s.priority 参与**全局**层序比较，不要按返回顺序硬拼
    }
}
```

**层序注意**：本模块只保证**自己内部**按 `priority` 升序。与 `TALK_WIN`(4368) /
`TIME_WIN`(4384) / `BS_WIN`(6400) 的相对关系要 lead 在 `sprites()` 里统一排。
已核实的部分：A 组 4384 > `TALK_WIN` 4368，所以按钮压正文框 —— 与截图一致。

---

## 10 复现命令

```powershell
$env:PYTHONIOENCODING='utf-8'
python target\uibtn_probe.py        # 28 项 id/文件/头部几何
python target\uibtn_tan_probe.py    # TAN vs T32 头逐字节对照
python target\uibtn_decode.py       # 解码 + f/常态对比 + 拼图
python target\uibtn_corr.py         # alpha 逐字节 + 内部图案互相关
python target\uibtn_b_state.py      # ASCII 亮度图 + 逐字节身份
python target\uibtn_b_contrast.py   # b 态对比度拉伸 ASCII
python target\uibtn_fill.py         # ★ b/f/常态的 alpha 与内部亮度分布量化（§4b）
python target\uibtn_profile.py      # 像素载荷身份 + 每行亮度剖面
python target\uibtn_identity.py     # T32 逐字节身份 + TAN 内嵌 T32 计数
```

Rust 侧：

```powershell
cargo test --offline -p desktop --bin desktop ui_buttons        # 24 条（+1 ignored）
cargo test --offline -p desktop --bin desktop ui_buttons_render_screenshots -- --ignored  # 出图
```
