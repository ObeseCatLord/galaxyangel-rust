# 启动路径与 `ENTRY` 键

> 调研日期：2026-12-05
> HEAD：`e45ba1f`
> 二进制：`D:\ga\GA_chs.exe`，imagebase **`0x400000`**
> 状态：**只调研 + 给方案，未改任何代码**

---

## 零、结论摘要

| 问题 | 结论 | 证据级别 |
|---|---|---|
| `BASE/ENTRY` 的值 | **`"title"`** | [A] 从真实 `ga_base.tbl` 读出 |
| `"title"` 经 `0x41B240` 解析 | **`8`** | [A] 逐指令复刻 `0x41B240` 的 `esi` 语义 |
| 硬编码兜底 `type=8` 是否冗余 | **是**（`ENTRY` 存在时为 8，兜底也是 8）| [A] |
| 我们读 `ENTRY` 吗 | **不读**，靠 CLI 分派 | [A] `main.rs` 全文 |
| 行为结果是否等价 | **当前等价**（无参启动 = 标题画面）| [A] |
| `\Exit` 我们怎么处理 | **只记录 `n`，不切场景** | [A] `adv_driver.rs:823` |
| `>` 跨文件跳转 | **立即执行**（同一个 `advance()` 内）| [A] `adv_driver.rs` |

**一句话**：启动路径**碰巧对**（因为「无参 = 标题」和 `ENTRY="title"` 结果一致），
但**机制没对齐**；`\Exit` **还没有实现切换**，所以不存在「立即 vs 延迟」的现存 bug，
但将来实现时**必须做成下一帧生效**。

---

## 一、`BASE/ENTRY` 键的真实值

### 1.1 `BASE` 段在哪个文件

`ga_base.tbl` 的容器 hash = `32829922`（用 `tools/verify_hash.py` 的 `filehash` 算的），
落在 **`gadat000.pak`** 的第 6 条。

```
ga_base.tbl len = 3565 字节
magic = "IIDX"
段数 = 5
段名 = ["BASE", "TEX32", "TEX16", "PARAM", "SLG"]
```

### 1.2 `BASE` 段全部 16 条（实测 dump）

| 键 | 值 |
|---|---|
| `MOVIE` | `dat\gadat000.pak+movie.tbl` |
| `SCE_OFFSET` | `dat\gadat001.pak+s_offset.tbl` |
| **`ENTRY`** | **`title`** ★ |
| `SE` | `dat\gadat012.pak+` |
| `ADV_SND` | `dat\gadat000.pak+adv_sound.tbl` |
| `TIMER_EVENTS` | `60` |
| `CONFIG` | `dat\gadat000.pak+config.tbl` |
| `ADV_SYS` | `dat\gadat000.pak+adv_sys.tbl` |
| `SYS_SND` | `dat\gadat000.pak+ga_syssnd.idx` |
| `SCE_ID` | `dat\gadat001.pak+id.tbl` |
| `SAVEDATA` | `save\ga%02d.sav` |
| `SAVELOAD` | `dat\gadat000.pak+SaveLoad.tbl` |
| `SCENARIO` | `dat\gadat001.pak+` |
| `BGM` | `dat\gadat010.pak+` |
| `TBI` | `dat\gadat001.pak+` |
| `VOICE` | `dat\gadat011.pak+` |

⇒ **`BASE/ENTRY = "title"`**（不是 `"adv"`）。

⚠ 这解释了为什么「新游戏」是玩家从标题画面点的第一个按钮 —— 原版**根本不直接进 ADV**。

### 1.3 字符串常量确认

```
0x4D3634 -> 0x004E186C = "BASE"
0x4D3654 -> 0x004E1AB0 = "ENTRY"
```

（`0x4D3314` / `0x4D32F0` 是 IAT 槽，指向 DLL 导出，不是字符串。）

---

## 二、`0x41B240` 到底返回什么 —— **这是本轮最容易搞错的地方**

### 2.1 完整反汇编（VA `0x41B240`，17 条指令）

```asm
0041B240  A1 DC 43 4D 00        mov   eax, [0x4D43DC]     ; 第一项的值
0041B245  53                    push  ebx
0041B246  55                    push  ebp
0041B247  56                    push  esi
0041B248  57                    push  edi
0041B249  33 FF                 xor   edi, edi           ; edi = 索引
0041B24B  85 C0                 test  eax, eax
0041B24D  74 25                 je    0x41B274           ; 表空 -> 返回 0
0041B24F  8B 5C 24 14           mov   ebx, [esp+0x14]    ; ebx = 输入字符串
0041B253  8B 2D A0 33 4D 00     mov   ebp, [0x4D33A0]    ; ebp = strcmp
0041B259  BE DC 43 4D 00        mov   esi, 0x4D43DC      ; ★ 表遍历指针
0041B25E  8B 46 FC              mov   eax, [esi-4]       ; ★ 名字指针 = esi-4
0041B261  50                    push  eax
0041B262  53                    push  ebx
0041B263  FF D5                 call  ebp                ; strcmp(名字, 输入)
0041B265  85 C0                 test  eax, eax
0041B267  74 12                 je    0x41B27B           ; 相等 -> 命中
0041B269  8B 46 08              mov   eax, [esi+8]       ; 下一项的名字指针
0041B26C  83 C6 08              add   esi, 8             ; esi += 8
0041B26F  47                    inc   edi
0041B270  85 C0                 test  eax, eax
0041B272  75 EA                 jne   0x41B25E           ; 非空 -> 继续
0041B274  5F 5E 5D 33 C0 5B     pop...; xor eax,eax; ret  ; 没找到 -> 0
0041B27B  8B 04 FD DC 43 4D 00  mov   eax, [edi*8 + 0x4D43DC]  ; ★ 返回值
0041B282  5F 5E 5D 5B           pop...; ret
```

### 2.2 关键：`esi` 的语义决定了表布局

两条决定性证据：

1. `mov eax, [esi-4]` 取**名字指针** ⇒ 名字在 `esi - 4`
2. `mov eax, [edi*8 + 0x4D43DC]` 取**返回值**，而 `esi = 0x4D43DC + edi*8`
   ⇒ 返回值就在 **`esi`** 处

**⇒ 每项 8 字节 = `{名字指针 @ +0, 值 @ +4}`，
但 `esi` 指向的是「值」字段（即项 +4），所以名字要从 `esi-4` 回退着取。**

起点 `esi = 0x4D43DC` 意味着 **`0x4D43DC + 4` 才是第一项的值**，
名字指针在 `0x4D43DC` 本身。

⚠ **我在这里走错过两次**，如实记下来：
- 第一次把 `0x4D43DC` 当「值」字段，得到 `slg=1 … exit=0`，**漏掉了 `adv`** 且 `title=7`（错）
- 于是误以为「表里没有 `adv`」，与既有文档矛盾
- 正确做法：**照着 `esi` 的偏移反推字段位置**，而不是假设「基址 = 项首」

### 2.3 正确结果（逐条命中）

| # | 名字 | 值 | | # | 名字 | 值 |
|--:|---|--:|---|--:|---|--:|
| 0 | **`adv`** | **1** | | 10 | `new` | 11 |
| 1 | `slg` | 2 | | 11 | `load` | 12 |
| 2 | `slg_result` | 3 | | 12 | `save` | 13 |
| 3 | `dialog` | 4 | | 13 | `config` | 14 |
| 4 | `map` | 5 | | 14 | `appendix` | 15 |
| 5 | `eyecatch` | 6 | | 15 | `menu` | 16 |
| 6 | `chaptertitle` | 7 | | 16 | `gameover` | 17 |
| 7 | **`title`** | **8** | | 17 | `ending` | 18 |
| 8 | `movie` | 9 | | 18 | `test` | 19 |
| 9 | `param` | 10 | | 19 | `""`（空） | **0** ← 哨兵 |

### 2.4 与既有文档的对照 —— **全部吻合**

`apps/desktop/src/adv_text.rs:390` 的注释早就写着：

```
ga_base.tbl:BASE:ENTRY = "adv"/"map"/"slg"/"movie" ...
        ↓ sub_41B240 查表转类型号（adv=1 map=5 slg=2 movie=9 new=11）
```

**实测：`adv=1`、`map=5`、`slg=2`、`movie=9`、`new=11` —— 四个全对。**

⇒ 这条注释是 [A] 级正确的，本轮独立复核通过。

### 2.5 关于 `exit-chapter` 说的「矛盾」

Lead 转述：「值 6 的表项是 `chaptertitle` 而实测 type6 = `EYECATCH`，矛盾」。

**我查的结果：表里 `eyecatch=6`、`chaptertitle=7`，没有矛盾。**

原转述很可能把「表项编号」与「表项的值」搞混了 ——
`chaptertitle` 是**第 6 项（索引 5）**，它的**值**是 7。

⚠ 但「type 6 = `EYECATCH` 还是 `chaptertitle`」这件事我**没有独立验证**
（那要看 `0x405C70` 的跳转表实际调了谁，不在本轮任务范围）。
**标注：未确认**。不过表本身没矛盾，这点可以定。

### 2.6 直接当 type 用，还是有额外映射

`0x4054FE call 0x41B240` → `0x40550A mov [esi], eax` ——
**返回值直接写回 director 的 type 字段，没有任何中间映射。**

```asm
004054BA  mov dword [esi], 8        ; 兜底 type=8
004054CC  mov edx, [0x4D3634]       ; "BASE"
004054D3  call [0x4D3314]           ; OpenSection("BASE")
004054DD  mov edx, [0x4D3654]       ; "ENTRY"
004054F3  call [0x4D32F0]           ; GetStrFromKey("ENTRY")
004054FE  call 0x41B240             ; 字符串 -> 值
0040550A  mov [esi], eax            ; ★ 直接覆盖 type
0040550E  mov dword [esi], 8        ; 查不到 -> 兜底 8
00405517  call 0x405C70             ; 创建 director
```

⇒ **`ENTRY="title"` → `0x41B240` 返回 `8` → director type = 8。**

⚠ 注意 `0x41B240` **找不到时返回 0**，而 `0x40550E` 的兜底是 **8**。
所以「查不到」的处理是：`0` 会先写进 type，紧接着被 `mov [esi],8` 覆盖。
⇒ **实际语义：「`ENTRY` 键不存在 / 值不认识」→ type 8（标题画面）。**

兜底 `8` 与正常值 `8` 相同**不是巧合** —— 设计意图是「启动失败也要进一个安全画面」。

---

## 三、我们现在的启动链路

### 3.1 `main.rs` 的实际分派

```rust
match cli.action {
    Action::Help   => cli::print_help(),
    Action::Adv    => modes::adv::windowed_adv(cli.script.as_deref(), cli.mode),
    Action::Debug(cmd) => modes::debug::run(cmd),
    Action::Default => modes::title::windowed_title(None, None, false, None),
}
```

**全文没有任何地方读 `ga_base.tbl` 的 `BASE` 段，更没有读 `ENTRY`。**

启动画面由**命令行参数**决定，不是由数据决定。

### 3.2 与原版的差异

| | 原版 | 我们 |
|---|---|---|
| 谁决定初始画面 | 数据（`BASE/ENTRY`）| 命令行参数 |
| 无参启动 | 读 `ENTRY` → `title` → type 8 → 标题 | 硬编码 `Action::Default` → 标题 |
| 换了数据会怎样 | 跟随数据变（mod 可以改）| **不变** |
| 读错数据的后果 | 进错画面 | **无影响**（根本没读）|

### 3.3 结论：**行为结果当前等价，但机制不对齐**

- ✅ **玩家看到的画面是对的**（两边都是标题画面）
- ❌ **机制是硬编码的**：`ENTRY` 改成 `"adv"` 我们会照旧进标题，原版会进 ADV
- ❌ **`ENTRY` 键的值至今没有任何代码读过** —— 它是纯数据，我们的移植里是死值

**这不是当前可感知的 bug，但它是「mod 兼容性」与「规格忠实度」的缺口。**

⚠ 另一个含义：如果用户的数据包里 `ENTRY` 不是 `"title"`（比如某个改版），
我们和原版就会分叉。**这一点没有实测数据支撑（我们只有一份数据），标未确认。**

---

## 四、`\Exit` 的当前实现

### 4.1 我们只记录 `n`，不切场景

`adv_driver.rs:823`：

```rust
Action::Exit { n } => {
    self.state.last_exit_n = Some(n);
    self.side_effects += 1;
    println!("  [退出] \\Exit({n}) → {}", exit_n_meaning(n));
    // 不 return：继续取指，脚本照常往下走。
}
```

**⇒ 我们现在没有「立即切换」这个 bug，因为根本没有切换。**

### 4.2 `>` 跨文件跳转是**立即**执行的

```rust
Action::SceneChange { file, target } => {
    self.jump_to_script(&file, &target);   // ★ 在同一个 advance() 内完成
}
```

`jump_to_script` 做三件事：读容器 → 解析脚本 → `vm.add_script` + `vm.start(target)`。
**全在当次 `advance()` 里同步做完。**

### 4.3 原版是「下一帧才生效」

Lead 转述的 `exit-chapter` 结论（`docs/81` §11）：

```asm
00404CCE  mov dword [eax], ebp       ; 清空 req[0]
00404CD0  mov dword [eax+4], ebp
00404CD3  mov dword [eax+8], ebp
00404CD6  mov dword [eax+0xc], ebp   ; 清空 req[3]
00404CD9  call 0x405C70              ; 创建 director
```

**⚠ 关于这条我要提一个疑问，见 §5.1。**

### 4.4 两者的差别现在体现在哪

| 路径 | 原版 | 我们 | 有无可感知差异 |
|---|---|---|---|
| `\Exit` | 填请求，下一帧建新 director | **什么都不做** | ❌ 有：**我们根本不切** |
| `>` 同文件跳转 | 改 PC | 改 PC | ✅ 无 |
| `>` 跨文件跳转 | 换 buffer 再跳（`0x41F0EE`/`0x41F117`）| 立即换 | ⚠ **未确认**是否同帧 |

---

## 五、两个我必须提出的疑问

### 5.1 `\Exit` 那条汇编，我看不出「下一帧」

Lead 转述的片段：

```asm
00404CCE  mov dword [eax], ebp       ; 清空 req[0]
...
00404CD9  call 0x405C70              ; 创建 director
```

**`call 0x405C70` 是同步调用** —— 如果 `0x404CCE` 这一串和 `0x404CD9` 在同一个函数里连续执行，
那就是**当帧立即创建**，不是「下一帧」。

「下一帧生效」只有在以下情况才成立：这段代码位于**帧末的收尾阶段**，
新 director 在下一帧的渲染循环里才被使用。

**⚠ 我无法从 Lead 给的 12 条指令判断这一点。**
要做实，需要看 `0x404CCE` 所在的**完整函数**，确认：
1. 这个函数是谁调的（是不是 `\Exit` 的 handler？）
2. 调用点相对于「取指循环」的位置
3. `0x405C70` 之后有没有 `return`，返回值被谁消费

**⇒ 建议 `exit-chapter` 补一份 `0x404C??` 完整函数的反汇编 + 调用链。**
在拿到之前，**「`\Exit` 下一帧生效」应标为 [B] 而非 [A]。**

### 5.2 「`exit` 在表里值=0」的含义

`0x4D43DC` 那张表里**没有 `exit`**（19 项 + 哨兵）。
`exit` 出现在**相邻的另一张表**（`0x4D447C` 那组）：`exit=1`。

⚠ 两张表相隔正好 `0x4D447C - 0x4D43DC = 0xA0 = 160 字节 = 20 项 × 8`。

**这张 `0x4D447C` 表是干什么的，我没有查。** 它与 `0x41B290` 有关联
（该函数第一行也是 `mov eax,[0x4D447C]`，结构与 `0x41B240` 同构）。
**标注：未确认，但很可能不是 director type 表。**

---

## 六、方案（**本轮不实现**，等确认）

### 方案 A：启动路径对齐 —— 读 `ENTRY` 决定初始 director

**做什么**：启动时读 `ga_base.tbl` 的 `BASE/ENTRY`，经一张 19 项表转成 type，
按 type 选初始画面。`ENTRY` 缺失或不认识 → 兜底 type 8（标题）。

**优点**
- 机制忠实：改数据就能改启动画面（mod 友好）
- 消除「死值」：`ENTRY` 从此真的被消费
- 与 §2.4 已有的 `adv=1/map=5/slg=2/...` 知识直接接上

**风险 / 成本**
- 需要新建 `BASE` 段读取 + 那张 19 项表（**表可以硬编码**，它是引擎常量不是数据）
- 现在的 `Action::Default` 语义要改：从「硬编码标题」变成「查表」
- **如果实现，必须保留兜底**：表读不到 → 仍然进标题（不能因为数据缺失就白屏）

**我的建议**：**做，但优先级低**。
理由：当前行为正确，用户感知不到差异；而**风险是「让启动多一条可能失败的路径」**。
只有在「支持 mod 改 `ENTRY`」成为真实需求时才值得做。

⚠ 若要做，**必须先在 `docs/` 把 19 项表作为 [A] 级证据登记**
（本轮就是那个证据），否则下一个人会重新 dump 一遍。

### 方案 B：`\Exit` 切换延迟一帧

**做什么**：`\Exit(n)` 时**不立即**换 director，而是记一个 `pending_director: Option<u8>`，
在下一帧 `tick()` 开头消费它。

**现状**：我们**完全没有实现切换**，所以这不是「修 bug」而是「补功能」。

**关键设计决定（必须等 `\Exit` 语义做实的再定）**
- 若 §5.1 的疑问确认「同帧立即」→ 我们应当**立即**切，方案 B 作废
- 若确认「下一帧」→ 按 `pending_director` 做

**我的建议**：**先不做**，等 `exit-chapter` 把 §5.1 做实。
**理由**：这是「实现一个还不确定的语义」，属于典型的「猜着做」。

### 方案 C（更小、更稳）：先把 `ENTRY` 变成**可观测**

不改行为，只在启动时读一次 `ENTRY` 并打印：

```
[启动] BASE/ENTRY = "title" → type 8（标题画面）
```

**优点**
- 零风险（不改变任何行为）
- 立刻能验证「我们的数据和原版一致」
- 为将来方案 A 铺路（读取代码已经在了）

**我的建议**：**这个可以先做**，成本极小，收益是「把隐式假设变成显式日志」。

---

## 七、未确认清单（如实登记）

| # | 项 | 卡在哪 |
|---|---|---|
| 1 | `\Exit` 是否真的「下一帧生效」| Lead 只给了 12 条指令，看不出调用点相对帧循环的位置。需要 `0x404C??` 完整函数 |
| 2 | type 6 到底是 `EYECATCH` 还是 `chaptertitle` | 需要 `0x405C70` 的 18 路跳转表实际目标 |
| 3 | `0x4D447C` 那张表（`exit=1`）是什么 | 未查。与 `0x41B290` 相关 |
| 4 | 其它数据包里 `ENTRY` 是否也是 `title` | 我们只有一份数据，无法交叉验证 |
| 5 | 我们的跨文件 `>` 是否与原版同帧语义一致 | 原版 `0x41F0EE`/`0x41F117` 之后的时序未查 |

---

## 八、复现方式

```python
# ① 读 ga_base.tbl 的 BASE 段
#    hash = filehash("ga_base.tbl") = 0x32829922
#    在 gadat000.pak 第 6 条 → 用 fmt_tbl::Iidx::parse 解析
#    段 ["BASE","TEX32","TEX16","PARAM","SLG"]
#    BASE/ENTRY = "title"

# ② 反汇编 0x41B240（VA，不是 RVA）
python tools/disasm.py 0x41B240 -n 55 --raw

# ③ 表在 0x4D43DC，每项 8 字节，esi 指向「值」字段
#    名字指针在 esi-4，返回值在 esi
```

本轮临时写的探针（`probe_entry.rs`）已删除。

---

## 九、方案 C 已实现（2026-12-05）

Lead 批准方案 C 后落地。**代码改动只有两处，不改变任何行为。**

### 9.1 改动清单

| 文件 | 改动 |
|---|---|
| `apps/desktop/src/resource_index.rs` | 新增 `entry_type_of` 表 + `ResourceIndex::entry_type()` / `entry_raw()` + 6 条测试 |
| `apps/desktop/src/main.rs` | 新增 `report_entry_scene()` + `entry_scene_label()`，在动作分派**之前**调一次 |

### 9.2 那张 19 项表的位置与理由

放在 `resource_index.rs` 而不是新建模块，因为：
- 它**不是游戏数据**，是引擎常量（`GA_chs.exe` 的 `static` 数组 `0x4D43DC`）
- 从 `.exe` 里读这张表需要随包分发游戏主程序 —— **不该有的依赖**
- 数据侧只有 `ENTRY` 那个**字符串**可配；字符串→数字的映射属于代码

### 9.3 实机验证（真数据）

```
$ .\target\release\desktop.exe --debug windows
[启动] BASE/ENTRY = "title" → director type 8（标题画面）
=== GA 桌面壳 · ADV 界面（10 窗口）===
资源目录: D:\ga\Dat
...
```

### 9.4 失败路径验证（关键约束：**绝不许因诊断日志中断启动**）

用不存在的资源目录：

```
$env:GA_DAT_DIR='Z:\不存在的数据目录'
$ .\target\release\desktop.exe --debug windows
[启动] BASE/ENTRY 读取失败（Z:\不存在的数据目录 下一个容器都打不开。用环境变量 GA_DAT_DIR 指向资源目录。），按原版兜底进标题画面
=== GA 桌面壳 · ADV 界面（10 窗口）===
```

程序**没有在日志这一步退出**（后面的退出是「资源目录本身不存在」的既有行为）。

三种输出形态都实现了：

| 情形 | 输出 |
|---|---|
| 正常 | `[启动] BASE/ENTRY = "title" → director type 8（标题画面）` |
| 值不认识 | `[启动] BASE/ENTRY = "???" → 不认识的值（原版此处同样退回标题画面）` |
| 读不到 | `[启动] BASE/ENTRY 读取失败（<原因>），按原版兜底进标题画面` |

「键不存在」还单独有一行（`BASE/ENTRY 键不存在`）——
因为「缺键」与「值写错」对排查的意义完全不同，压成一句话会让人误判。

### 9.5 测试（6 条，全部通过）

| 测试 | 钉住什么 |
|---|---|
| `entry_type_table_matches_disassembly` | 19 项逐条核对 + 编号 1..=19 连续无缺口 |
| `adv_is_one_not_missing` | **`adv` 必须在表里且 = 1**（见 §2.2 的错位陷阱）|
| `title_is_eight_and_equals_fallback` | `title` = 8，且等于原版兜底值 |
| `entry_type_is_case_sensitive` | 原版 `strcmp` 语义，`Title`/`TITLE`/`ADV` 都必须 `None` |
| `real_data_entry_is_title_and_resolves_to_eight` | **真数据**：`ENTRY="title"` → 8 |
| `missing_entry_is_none_not_panic` | 缺键返回 `None`，不 panic（日志层依赖此契约）|

### 9.6 变异验证

把 `("adv", 1)` 改成 `("adv", 2)`（模拟「按基址=项首读错位一格」得出的错误结论）：

```
test resource_index::tests::adv_is_one_not_missing ... FAILED
    assertion `left == right` failed
      left: Some(2)   right: Some(1)

test resource_index::tests::entry_type_table_matches_disassembly ... FAILED
    assertion `left == right` failed: adv 应为 1
      left: Some(2)   right: Some(1)
```

⇒ **测试有鉴别力，已证明。** 变异已还原（`("adv", 1)`，L645）。

⚠ 还原时踩了一次老坑：Python 内联脚本的反斜杠转义出错，导致还原没执行、
测试持续红。**必须用文件方式写脚本，并在写完断言 `MUTATION` 已消失。**

### 9.7 本轮的教训

「看到 `mov esi, <基址>` 不能假设基址就是结构体开头」——
我已按 Lead 要求，这条会在 `docs/01` 由 Lead 登记。
本节 §2.2 保留了完整的犯错过程，供以后遇到同类结构时对照。


---

## 十、实现边界：`ENTRY` 目前只观测，不路由

> 由 `evidence-gate`（台账 owner）应 Lead 要求写入。
> 本节记录**一个将来会变成行为的观测点**，属于「边界声明」，不是「行为登记」。

### 10.1 当前事实：`ENTRY` 不参与任何控制流

方案 C（§九）实现后，`ENTRY` 被真的读了一次，但**只流向日志**。三条判据：

**① 唯一调用点，且函数无返回值**

```rust
104|  report_entry_scene();
106|  match cli.action {          // ← 分派在这里，与 ENTRY 无关
107|      Action::Help => ...
111|      Action::Adv  => ...
```

`fn report_entry_scene()` 的签名**没有 `-> T`**（`main.rs:144`）。
它内部 3 个 `return`（`main.rs:155`、`:163`）都是**函数内早退**，不回传任何东西。
调用之后控制流**必然**继续到 `match cli.action`。

**② 生产代码里全部消费点都只流向 `println!`**

全仓搜索 `entry_type` / `entry_raw`（`git ls-files '*.rs'`）：

```text
main.rs:161   index.entry_raw()    → 只作为 println 的 {raw:?} 参数
main.rs:166   index.entry_type()   → 只用于 match 决定打印哪一句话
其余全在 resource_index.rs 内部（定义处 / 文档注释 / #[cfg(test)] 测试）
```

**没有一个生产消费点拿它做分支决策。**

**③ 分派依据是 CLI，不是数据**

`cli.action` 由命令行参数解析决定，**在 `report_entry_scene()` 之前就已确定**。

**⇒ 实验判据：删掉 `main.rs:104` 那一行调用，程序的画面跳转行为一字不变，
只是少一行日志。**

### 10.2 ⇒ 按 `docs/01` 的标准，**这不是玩家可见行为，不登记台账**

台账（`apps/desktop/tests/behavior_evidence.rs` 的 `BEHAVIORS`）登记的是
**玩家能看见的行为**。诊断输出不是行为，是观测手段。

**不登记**，也不放进 `NON_BEHAVIOR_SITES` ——
那个列表的语义是「扫描到了但确实不是行为」，
而本节描述的是「**将来会变成行为**」，两者混在一起会让后来人分不清。

### 10.3 🔴 转化点：实现方案 A 时必须登记

一旦实现 §六 的**方案 A**（按 `ENTRY` 决定初始 director），
`resource_index::entry_type_of` 那张 19 项表**立刻从「诊断表」变成「路由表」**：

```text
数据（ga_base.tbl 的 BASE/ENTRY 字符串） → entry_type_of → director type → 进哪个画面
```

**那时它是核心行为，必须登记：**

- `location`：`apps/desktop/src/resource_index.rs:641`（`entry_type_of` 的 `TABLE`）
- `evidence`：`docs/83` §二（`0x41B240` 的反汇编，17 条指令）
- `what`：应写明「`ENTRY` 的值决定启动进入哪个 director」

**这个转化点记录在此，不在台账代码里。**
看见本节的人应知道：**现在的「不登记」是有意的，不是遗漏。**

### 10.4 本节引用的可验证位置

| 内容 | 位置 |
|---|---|
| 唯一调用点 | `apps/desktop/src/main.rs:104` |
| 函数定义（无返回值） | `apps/desktop/src/main.rs:144` |
| 日志用标签表（`u8 → &str`） | `apps/desktop/src/main.rs:183` |
| 19 项路由表 | `apps/desktop/src/resource_index.rs:641` |
| `ENTRY` 反汇编证据 | `docs/83` §二（本文件 `:80-196`） |
