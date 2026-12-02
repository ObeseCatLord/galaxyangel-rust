# 11 IIDX 格式规格与 ADV 界面窗口配置

> 产出：`rev-iidx`　日期：2026-12-03
> 数据源：`D:\ga\Dat\gadat*.pak`（**只读**，未改动任何字节）
> 代码参考：`D:\ga\GA_chs_window.exe`（结论来自 `docs/10-UI交互逻辑.md`，本次未开 IDA）
> 复现工具：`tools/iidx_dump.py`（本文件所有数字都可一条命令重算）

---

## 0 结论摘要（先看这段）

| 问题 | 结论 | 强度 |
|---|---|---|
| **IIDX 是什么** | Iks 引擎的**通用字符串索引表**。全库 **1249 个块**，`ga_base.tbl`/`Adv.tbl`/`map.tbl`/`font.tbl` 全是它 | 全量验证 |
| 头部 | `"IIDX"` + `u32 nsec` + `nsec×8` + `u32 nrec` + `nrec×24` + `u32 pool_len` + pool。**没有 version 字段、没有 flags 字段** | 全量验证 |
| 记录 | 24 字节 `{u32 section, u32 key, u32 id, u32 name_off, u32 val_off, u32 val_len}` | 全量验证 |
| **hash 算法** | `filehash()` 的**不加小写化**版本：`v2 = c + (v2<<8)`（溢出 `%=0xFFF9D7`），`v3 = Σc`，返回 `v2\|(v3<<24)`；**记录键再 `\|0x80000000`** | 67/67 + 14550/14550 + 20460/20460 |
| 那条 `VDA` 之谜 | `ADV` 的 hash = `0xDB414456`，小端写出就是 `56 44 41 DB` = `"VDA"`+`0xDB`。**它本来就是 `ADV` 的 ASCII 字节反序**，因为 `v2 = c+(v2<<8)` 对 ≤4 字符等价于"ASCII 大端打包" | 已验证 |
| 值与文件的关系 | `val_off == name_off + len(name) + 1`，池是 `名字\0值\0` 的平铺串接。**所有值都是字符串**（含 `"60"`、`"0xffffff"` 这种数字化字符串） | 14550/14550 |
| 键排序 | 记录按 `key` 升序，可直接二分 | 1249/1249 |
| **P1 窗口配置** | `ADV` 段的值是**资源名**（`pawwin.t32` 等），**不是坐标**。真正的像素矩形在**该 T32 纹理自己的头部** `posX/posY/W/H` | 实测 10 个窗口 |
| 所以 | **IIDX 层 = 键→纹理名；T32 头 = 该纹理的屏幕矩形**。两层拼起来才是完整布局，任何一层都拿不到全貌 | 已闭环 |

一句话回答"值是资源名还是二进制坐标"：**IIDX 值 100% 是资源名（字符串）**；
坐标在下一层的 T32 头里，且**和 docs/10 硬编码的文字锚点完全自洽**（见 §6.3 交叉验证）。

---

## 1 IIDX 完整字节级结构

### 1.1 总览

```
+0x00  char[4]  magic            = "IIDX" (49 49 44 58)
+0x04  u32      section_count
+0x08  struct section[section_count]      // 每个 8 字节，按 hash 升序
+0x08  ─  u32   section_hash     // = hash(section_name)（**不带** 0x80000000）
+0x0C  ─  u32   section_name_off // 相对 pool 起点
+...    u32      record_count
+...    struct record[record_count]       // 每个 24 字节，按 key 升序
+...    u32      pool_len
+...    byte[]   pool             // pool_len 字节，纯 NUL 分隔串池
```

各段的绝对位置**不是固定的**（`ga_base.tbl` 是 5 段 → 记录区从 `0x34` 起；`Adv.tbl` 是 1 段 → 从 `0x10` 起）。
这就是 `docs/13` 里"offset 0x1D4/0x40E 与记录区从 0x34 开始矛盾"的原因：
**0x08 起的 8×nsec 字节是 section 表，不是记录表**。放下它之后一切自洽。

### 1.2 section 表（nsec × 8 字节）

| 偏移 | 类型 | 含义 |
|---:|---|---|
| +0 | u32 | `hash(section_name)`，**不加** `0x80000000` |
| +4 | u32 | section 名在 pool 里的偏移 |

- section 名就躺在 pool 里，位置 = `pool_base + name_off`，就是一段普通 NUL 串。
- **section 表按 hash 升序**（1249/1249 成立），可二分。
- section 名后面紧跟的往往就是该段第一条记录的名字，但这只是写入顺序，**没有结构意义**。

### 1.3 记录表（nrec × 24 字节）

| 偏移 | 类型 | 含义 | 实测 |
|---:|---|---|---|
| +0x00 | u32 | `section_hash` | 必在 section 表里出现过（0 例外） |
| +0x04 | u32 | `key` | 见 §1.4 |
| +0x08 | u32 | `id` | **`0xFFFFFFFF` = 按名字索引；否则 = 该条目的整数下标** |
| +0x0C | u32 | `name_off` | 相对 pool；**`0` = 该条无名字**（此时名字视作 section 名） |
| +0x10 | u32 | `val_off` | 相对 pool，指向值串 |
| +0x14 | u32 | `val_len` | 值字节数**含结尾 NUL**（空串 = 1） |

### 1.4 两种条目（这是全库 316351 条记录的唯一二分法）

| | 按名字索引（named） | 按下标索引（ordinal） |
|---|---|---|
| `name_off` | ≠ 0 | **= 0** |
| `id` | `0xFFFFFFFF` | **= `key`**（自指） |
| `key` | `hash(name) \| 0x80000000` | **= 整数下标本身**（稀疏，不连续） |
| 全库条数 | 14550 | 301801 |
| 例子 | `Adv.tbl:TALK_WIN` | `adv_rat.tbl` 的 `#0..#385`、`adv_sys.tbl` 的 `#0..` |

> `id` 就是 `docs/13` 猜的"`idx_or_-1`"——**猜对了**。它和 `key` 在 ordinal 条目上恒等，
> 所以真正的判别位是 `name_off`（`0` / 非 `0`）。ordinal 的键是**稀疏 ID**（实测有 `1,2,10,11,…` 这种跳号），
> 所以**不能**当成"第 n 条"直接用数组下标索引。

### 1.5 名字池 / 值池

**只有一个池**，没有"名字池 + 值池"之分：

```
pool = <section 名>\0 (名字\0 值\0)*   // 平铺、无对齐、无索引
```

- named 条目：`val_off == name_off + strlen(name) + 1`（14550/14550 成立）→ 名字和值**物理相邻**。
- `val_len == strlen(val) + 1`（14550/14550 成立）→ **值里不可能有内嵌 NUL，因此 IIDX 装不下二进制**。
- 池尾**精确等于文件尾**（1249/1249 无尾部填充）。
- 340 个块存在空串值（pool 里出现 `\0\0`），合法。

**这条"值是纯字符串"的结论直接决定了 P1 的答案**：IIDX 在结构上就存不了 `x/y/w/h` 这样的二进制矩形，
数字化参数只能写成十进制/十六进制字符串（`"60"`、`"6"`、`"0xffffff"`）。

---

## 2 hash 算法

### 2.1 定义

```python
MASK = 0xFFFFFFFF
MOD  = 0xFFF9D7            # 16,775,639，比 2^24 略小

def iidx_hash(name):        # 注意：**不做小写化**
    v2 = v3 = 0
    for ch in name:
        c = ord(ch)
        v3 = (v3 + c) & MASK            # 高 8 位的来源：字符和
        v2 = (c + (v2 << 8)) & MASK     # 低 24 位的来源：ASCII 大端滚动
        if v2 & 0xFF800000:             # 顶 9 位任意一位有值
            v2 %= MOD
    return (v2 | (v3 << 24)) & MASK

def key_hash(name):
    return iidx_hash(name) | 0x80000000   # 记录键：置"叶子"标志位
```

### 2.2 它和容器用的 `filehash` 什么关系

**同一个函数，只差一次 `lower()`。**

| | 容器 `gadatNNN.pak` 条目 hash | IIDX 内部的键 |
|---|---|---|
| 输入大小写 | 文件名本身是小写，`Hash.Filehash` 里还 `lower()` 了一次 | 表里全是大写，**不 lower** |
| 结果 | `filehash("ga_base.tbl") = 0x32829922` | `iidx_hash("BASE") = 0x1B42E9D7` |
| 第 31 位 | 不置 | **置**（`\|0x80000000`），用于区分"段名"与"条目" |

所以 `docs/13` 说"不是 filehash"其实只差一处：**IIDX 不走小写化**。
`filehash("ADV")` 得 `0x3B616476`（因为 `'a','d','v'` 被 lower 成 `0x61,0x64,0x76`），
而 `iidx_hash("ADV") = 0xDB414456`。

### 2.3 `VDA` 之谜的解答

```
iidx_hash("ADV") = 0xDB414456
小端写出 → 56 44 41 DB → ASCII 显示 "VDA" + 0xDB
```

原因：`v2 = c + (v2 << 8)` 对 **≤4 个字符**的名字，等价于把 ASCII 按大端塞进 u32：

```
v2 = (c0<<24) | (c1<<16) | (c2<<8) | c3
"ADV" → 0x00414456      → 小端字节 56 44 41 00 → "VDA\0"
```

所以"`ADV` 的字节反序"不是某种玄学反转，就是 **u32 存 ASCII 大端 + 小端落盘** 的必然结果。
`docs/13` 的 `0x00414456` 观察完全正确，只是当时没意识到它和 `v3` 高字节是两回事。

### 2.4 验证数据（三组独立全量自检）

| 检查项 | 数据量 | 结果 |
|---|---|---|
| `ga_base.tbl` 内 5 个段名 + 62 个键 | 67 | **67/67**（含 1 个"空值键"） |
| 全库所有 IIDX 块的段名 | 20460 | **20460/20460** |
| 全库所有 named 记录的键 | 14550 | **14550/14550** |
| 高 8 位 == `Σ(char) & 0xFF`（named，再或 0x80） | 316351 | 0 例外 |

逐条样例（名字 → 键，可直接手算核对）：

| 名字 | Σ 字符 | 高字节 | 键 | 校验 |
|---|---|---:|---|---|
| `ADV` | `0x41+0x44+0x56=0xDB` | DB | `DB 414456` | 低 24 = ASCII `ADV` |
| `MAP` | `0x4D+0x41+0x50=0xDE` | DE | `DE 4D4150` | ✓ |
| `SE` | `0x53+0x45=0x98` | 98 | `98 005345` | 长度 2，`v2` 就是 ASCII `SE` 补零 |
| `TITLE` | `0x182` → `0x82` | 82 | `82 5B8E48` | `v2` 走过 1 次模 |
| `PARAM`(段) | `0x171` → `0x71` | 71 | `71 40AE08` | **段名不置 bit31** |
| `PARAM`(键) | 同上 | F1 | `F1 40AE08` | **键 = 段 hash \| 0x80000000** |
| `NUM_HEROINES` | `0x3AC` → `0xAC` | AC | `AC 522335` | 长名，`v2` 多次取模 |

> 最后一行特别有价值：`PARAM` 同时以"段名"和"键"两种身份出现，
> 两者**只差 bit31**（`0x7140AE08` vs `0xF140AE08`），
> 这一对样本直接把"bit31 是身份标志"钉死了。

---

## 3 `ga_base.tbl` 全部 section 与键

5 段 / 62 键 / pool 2021 字节。`filehash("ga_base.tbl")=0x32829922`，`gadat000.pak` idx=6，
压缩 1458 → **解压 3565 字节**。

### 3.1 段表

| # | 段名 | 段 hash | 键数 | 用途 |
|---|---|---|---:|---|
| 1 | `BASE` | `1B42E9D7` | 16 | 全局资源目录 |
| 2 | `TEX32` | `565F5C91` | 17 | 32bpp 一套 |
| 3 | `TEX16` | `585F5A95` | 17 | 16bpp 一套（与 TEX32 键名完全相同） |
| 4 | `PARAM` | `7140AE08` | 1 | 全局常量 |
| 5 | `SLG` | `E6534C47` | 11 | 策略/地图模式 |

### 3.2 BASE（16 键）

| 键 | 值 |
|---|---|
| `MOVIE` | `dat\gadat000.pak+movie.tbl` |
| `SCE_OFFSET` | `dat\gadat001.pak+s_offset.tbl` |
| `TIMER_EVENTS` | `60` ← **数字串** |
| `ENTRY` | `title` |
| `SE` | `dat\gadat012.pak+` |
| `ADV_SND` | `dat\gadat000.pak+adv_sound.tbl` |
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

> `SE`/`SCENARIO`/`BGM`/`TBI`/`VOICE` 的值是**目录前缀**（以 `+` 结尾），调用方自己拼文件名 ——
> `docs/10` 里 `"%s%s"` 的拼接行为由此得到解释。

### 3.3 TEX32 / TEX16（各 17 键，键名一一对应）

| 键 | TEX32 值 | TEX16 值 |
|---|---|---|
| `TITLE` | `dat\gadat000.pak+title.tbl` | `…+title16.tbl` |
| `CHAPTER` | `dat\gadat032.pak+pkscr%02d.rat` | `dat\gadat042.pak+ckscr%02d.rat` |
| `BG` | `dat\gadat000.pak+Bg.tbl` | `…+Bg16.tbl` |
| `FACE` | `dat\gadat000.pak+Face.tbl` | `…+Face16.tbl` |
| `DIALOG` | `dat\gadat000.pak+dialog.tbl` | `…+dialog16.tbl` |
| `MENU` | `dat\gadat000.pak+Menu.tbl` | `…+Menu16.tbl` |
| `FONT` | `dat\gadat000.pak+Font.tbl` | `…+Font16.tbl` |
| `EYECATCH` | `dat\gadat000.pak+EyeCatch.tbl` | `…+EyeCatch16.tbl` |
| `GAMEOVER` | `dat\gadat032.pak+pnscr00.rat` | `dat\gadat042.pak+cnscr00.rat` |
| **`ADV`** | **`dat\gadat000.pak+Adv.tbl`** | **`…+Adv16.tbl`** |
| `CURSOR` | `dat\gadat032.pak+pcsr00.t32` | `dat\gadat042.pak+ccsr00.t32` |
| `MAP` | `dat\gadat000.pak+Map.tbl` | `…+Map16.tbl` |
| `RESULT` | `dat\gadat000.pak+Result.tbl` | `…+Result16.tbl` |
| `RAT` | `dat\gadat000.pak+adv_rat.tbl` | `…+adv_rat16.tbl` |
| `BLANK` | `dat\gadat032.pak+blank.t32` | `dat\gadat042.pak+blank16.t32` |
| `PARAM` | `dat\gadat000.pak+param.tbl` | `…+param16.tbl` |
| `ALBUM` | `dat\gadat000.pak+Album.tbl` | `…+Album16.tbl` |

> `p*` 前缀 = 32bpp（`gadat032`），`c*` 前缀 = 16bpp（`gadat042`）。
> **`gadat032` ↔ `gadat042` 是同一套图的两种色深**（与 `docs/03` §1.3 的结论一致）。

### 3.4 PARAM / SLG

| 段 | 键 | 值 |
|---|---|---|
| `PARAM` | `NUM_HEROINES` | `6` |
| `SLG` | `BIGBOSS` | `1` |
| `SLG` | `PATH32` | `Dat\gadat002.pak+` |
| `SLG` | `PATH16` | `Dat\gadat002.pak+` |
| `SLG` | `FILES_32` | `Dat\gadat002.pak+SLGF_32.tbl` |
| `SLG` | `FILES_16` | `Dat\gadat002.pak+SLGF_16.tbl` |
| `SLG` | `SPAPARAM` | `Dat\gadat002.pak+SPAPARAM.tbl` |
| `SLG` | `SE_TBL` | `Dat\gadat002.pak+SLG_SE.tbl` |
| `SLG` | `EF_COTBL` | `Dat\gadat020.pak+EFSm2Nm.tbl` |
| `SLG` | `SE_COTBL` | `Dat\gadat002.pak+SESm2Nm.tbl` |
| `SLG` | `LOAD_32` | `Dat\gadat032.pak+pzscr00.rat` |
| `SLG` | `LOAD_16` | `Dat\gadat042.pak+czscr00.rat` |

---

## 4 `Adv.tbl` 全部键值

`filehash("adv.tbl")` → `gadat000.pak` idx=22，压缩 625 → 解压 **1572 字节**，
1 段（`ADV` = `DB414456`）、**40 条记录**、pool 588 字节。

### 4.1 前 28 条：ordinal 条目（`name_off=0`，键 = 稀疏下标）

这些是 **ADV 光标/按钮的动画帧序列**，没有名字，只有 `0..0x1B` 的下标：

| 组 | 下标 | 值 |
|---|---|---|
| 0 | `0..9` | `pacsr.tan`, `pabtn03.t32`, `pabtn02.t32`, `pabtn01.t32`, `pacsr.tan`, `pabtn03f.t32`, `pabtn02f.t32`, `pabtn01f.t32`, `pabtn03l.tan`, `pabtn01b.t32` |
| 1 | `10..19` | `patcsr.tan`, `pabtn13.t32`, `pabtn12.t32`, `pabtn11.t32`, `patcsr.tan`, `pabtn13f.t32`, `pabtn12f.t32`, `pabtn11f.t32`, `pabtn13l.tan`, `pabtn11b.t32` |
| 2 | `20..27` | `pabtn21.t32`, `pabtn23.t32`, `pabtn22.t32`, `pabtn21f.t32`, `pabtn23f.t32`, `pabtn22f.t32`, `pabtn22b.t32`, `pabtn23b.t32` |

后缀含义（直接读出来）：`f` = frame/焦点态，`l` = loop（`.tan` 动画），`b` = back/按下态。
三组 = 三种按钮组（3 列 × 3 态 + 2 个额外态）。

### 4.2 后 12 条：named 条目（真正要的窗口配置）

| 键 | 值 | 说明 |
|---|---|---|
| `PATH` | `dat\gadat032.pak+` | 前缀，下面的值都接在它后面 |
| `TALK_WIN` | `pawwin.t32` | **正文框** |
| `FACE_WIN` | `pafwin.t32` | **大立绘框** |
| `PLACE_WIN` | `papwin.t32` | **地名窗** |
| `SEL_WIN1` | `paswin1.t32` | 选项框（样式 1） |
| `SEL_WIN2` | `paswin2.t32` | 选项框（样式 2） |
| `ITEM_WIN` | `paiwin.t32` | 道具窗 |
| `BS_WIN` | `pabwin.t32` | 回想/BS 窗 |
| `TELOP_WIN` | `patel.t32` | 字幕窗 |
| `SEL_BAR1` | `pasbar.t32` | 选项光标条 |
| `SEL_BAR2` | `pasel.t32` | 选项选中条 |
| `001` | `paitm00.t32` | 道具图标（键是**字符串** `"001"`，不是下标） |

> 合计 11 + `001` = **12 个 named**，加 28 个 ordinal = 40 条，与记录数吻合。
>
> **`TIME_WIN` 和 `SEMICOLON` 都不在这里。** `Adv.tbl` 里既没有 `TIME_WIN` 也没有 `SEMICOLON`
> （`get("ADV","TIME_WIN")` 返回 `None`，已在 `crates/fmt-tbl/tests/real_data.rs` 里断言）。
> 它们在 `map.tbl` / `Map16.tbl` 的 `ADV` 段（见 §5）。
> 原因：`Adv.tbl` 是"窗口素材清单"，`map.tbl` 是"ADV 场景表（含章节/地图/角色立绘）"，
> 两者都带一个 `ADV` 段，`docs/10` 记录的 `sub_40ED80` 打开的是后者所属的那个 `CIdxRead`。

---

## 5 `map.tbl` / `Map16.tbl` 的 `ADV` 段（`SEMICOLON`、`TIME_WIN` 的真正出处）

`map.tbl`：7 段（`ADV CHARA MAP BLOCK1 BLOCK2 BLOCK3 BLOCK4`）、407 条、pool 7198 字节。
`Map16.tbl` 结构完全同构（同 407 条），只是 `p*`→`c*`、`t32`→`t32` 的色深版本。

`ADV` 段（16 条）：

| 键 | 值（`Map16.tbl` 里是 `Pa*` 大写同构） |
|---|---|
| `PATH` | `dat\gadat032.pak+` |
| `SEMICOLON` | `Patsc.t32` ← **找到了**（时间里的冒号，3×11 px） |
| `PLACE_WIN` | `Papwin.t32` |
| `FACE_WIN` | `Pafwin.t32` |
| `TALK_WIN` | `Pawwin.t32` |
| `TIME_WIN` | `Patwin.t32` |
| `0`…`9` | `Pat0.t32` … `Pat9.t32` ← **时间数字 0-9 的贴图** |

`CHARA` 段（19 条）是章节立绘：`0_0→pmchr0_0.t32`、`1_1→pmchr1_1.t32`、`1_2→pmchr1_0.t32` …（`章节_槽位`）。

> 注意 `Adv.tbl` 用**ordinal 下标**列按钮帧，`map.tbl` 用**字符串名字** `"0"`..`"9"` 列数字贴图 ——
> 同一份数据里两种索引风格并存，这正是 §1.4 那个二分法存在的理由。

---

## 6 ADV 界面窗口配置的确切结论

### 6.1 完整链路（三层，已闭环）

```
ga_base.tbl  ─ADV─▶  "dat\gadat000.pak+Adv.tbl"
                          │
                          └─ ADV.路径前缀 + ADV.TALK_WIN ─▶ "dat\gadat032.pak+pawwin.t32"
                                                                    │
                                    pawwin.t32 的 T32 头 ──▶ posX=122, posY=341, W=504, H=134
```

- **IIDX 层只给名字**（§1.5 已证明 IIDX 在结构上装不了二进制矩形）。
- **T32 层给矩形**：`docs/03` §3.2 的 T32 头里
  `+0x0C posX`、`+0x10 posY`、`+0x14 W`、`+0x18 H`，PC 版 old-LE 分支恒为 0x20 字节头。
- `docs/10` §2.1 说"`OpenGObj` 之后没有任何 `CGMan::Move`" —— **完全正确**，
  因为矩形已经在资源头里，代码不需要 Move。

### 6.2 实测矩形表（640×480 屏幕，可直接照抄）

| 键 | 资源 | `posX` | `posY` | `W` | `H` | 屏幕占用 |
|---|---|---:|---:|---:|---:|---|
| `TALK_WIN` | `pawwin.t32` | **122** | **341** | **504** | **134** | x 122–626, y 341–475 |
| `FACE_WIN` | `pafwin.t32` | **15** | **341** | **108** | **124** | x 15–123, y 341–465 |
| `TIME_WIN` | `patwin.t32` | **3** | **31** | **134** | **52** | 左上 |
| `PLACE_WIN` | `papwin.t32` | **12** | **5** | **236** | **43** | 左上 |
| `SEMICOLON` | `Patsc.t32` | **84** | **63** | **3** | **11** | 时间里的冒号 |
| `SEL_WIN1` | `paswin1.t32` | 117 | 144 | 406 | 116 | 选项框 1 |
| `SEL_WIN2` | `paswin2.t32` | 117 | 119 | 406 | 166 | 选项框 2 |
| `ITEM_WIN` | `paiwin.t32` | 211 | 91 | 217 | 216 | 道具窗 |
| `BS_WIN` | `pabwin.t32` | 61 | 7 | 523 | 454 | 回想窗 |
| `TELOP_WIN` | `patel.t32` | 61 | 79 | 519 | 329 | 字幕窗 |
| `0`…`9` | `Pat0..9.t32` | 0 | 0 | 11 | 18 | **数字由代码定位**（见 §8.2） |

**16bpp 版完全一致**（`cawwin.t32` = pos(122,341) 504×134，`cafwin.t32` = (15,341) 108×124，
`catwin.t32` = (3,31) 134×52，`capwin.t32` = (12,5) 236×43，`catsc.t32` = (84,63) 3×11），
所以**两套色深共用同一套布局**，换色深不需要改布局。

> 键的出处：`TIME_WIN` 与 `SEMICOLON` 只出现在 `map.tbl`/`Map16.tbl` 的 `ADV` 段（`Adv.tbl` 无此二键）；
> 其余键在两张表的 `ADV` 段里都有。容器哈希大小写不敏感，所以
> `map.tbl` 的 `Pawwin.t32` 与 `Adv.tbl` 的 `pawwin.t32` 指**同一个文件**，矩形表不受影响。

### 6.3 交叉验证（关键：两条独立证据链对上了）

`docs/10` §2.2 从 IDA 读出**文字锚点是硬编码**的：正文 `x=144`、`y=384/408/432`（行距 24）；说话人名 `x=172, y=349`。

拿 §6.2 的 TALK_WIN 矩形 `(122,341,504,134)` 去对：

| 文字锚点 | 相对 TALK_WIN 的偏移 | 是否落在窗内 |
|---|---|---|
| 正文 `x=144` | `144-122 = 22` px 左边距 | ✅ |
| 正文 `y=384` | `384-341 = 43` px 上边距 | ✅ |
| 正文第 3 行 `y=432`，字高约 20 | `432+20=452 ≤ 475` | ✅ 恰好不出框 |
| 说话人名 `x=172` | `172-122 = 50` px | ✅ |
| 说话人名 `y=349` | `349-341 = 8` px | ✅ 紧贴窗顶 |

正文 3 行的可用高度 = `475-384 = 91` px，字高 20 + 行距 24 → 3 行刚好（20+24+24=68，留余量）。
**两条互相独立的证据链（IDA 的硬编码锚点 / 资源头的矩形）完全吻合**，
所以 §6.2 的矩形表可以当作确定结论使用，不需要再开 IDA 复核。

### 6.4 直接回答任务里的三个问题

1. **值是资源名还是二进制坐标？** → **资源名（字符串）**。IIDX 结构上只存字符串，见 §1.5。
2. **`TALK_WIN` / `FACE_WIN` / `TIME_WIN` / `PLACE_WIN` 在哪？**
   → `TALK_WIN`/`FACE_WIN`/`PLACE_WIN` 在 `Adv.tbl` **和** `map.tbl` 的 `ADV` 段里都有；
   **`TIME_WIN` 只在 `map.tbl`** 里，**`SEMICOLON` 也只在 `map.tbl`** 里。
3. **界面布局怎么复现？**
   → 布局 = `键→资源名`（IIDX） ⊕ `资源头里的 posX/posY/W/H`（T32）。
   复刻时把 §6.2 的表直接写成常量即可，与 16/32bpp 无关。

---

## 7 对既有文档的修正

| 文档 | 原说法 | 本文件修正 |
|---|---|---|
| `13` §"核心未解问题" | "IIDX 内部 hash 不是 filehash" | **只差一次 `lower()`**，并把 bit31 置上。§2.1 |
| `13` §"推测的记录结构" | 头部 = magic + version + N×(hash,offset)，记录从 0x34 起，与 offset 矛盾 | 头部 = magic + **nsec** + nsec×8(section)，自己的记录数在 section 表**之后**，所以记录区位置随 nsec 变。§1.1 |
| `13` §"给接手者的建议 2" | "魔数后那个 u32 可能是 section 数" | **就是 section 数**。`ga_base.tbl`=5、`Adv.tbl`=1、`map.tbl`=7、`font.tbl`=7。§1.1 |
| `10` §0 表 | "四个窗口的贴图/坐标来自资源（`ga_base.tbl` 的 `ADV` 段）" | 方向对，但**路径多一层**：`ga_base.tbl:ADV` 是**文件名**，矩形在 `Adv.tbl` 指到的 **T32 头**里。§6.1 |
| `10` §2.1 [推断] | "该资源是 `.rat`（对象摆放表）" | **不是 `.rat`，是 `.t32`**。矩形在 T32 头的 `+0x0C/+0x10/+0x14/+0x18`。§6.2 已给出实测值，该推断可以升级为确认 |
| `10` §0 表"文字框布局" | 强度"确认" | **维持确认**，且新增独立交叉验证（§6.3） |

---

## 8 剩余未确认项（不要当成结论用）

1. **`TIME_WIN` 里 8 个数字对象的步进**：`Pat0..9.t32` 的 T32 头 `pos=(0,0)`，
   说明数字位置由**代码**算（`docs/10` `+4740` 是 8 个连号对象）；`TIME_WIN` 矩形 `(3,31,134,52)`、
   冒号在绝对 `(84,63)`。按 8 位 + 冒号反推步进约 `(134-?)/8`，但**没有直接证据**，
   需要 `sub_40ED80` 里 `0x40f831` 附近的循环常量才能定死。**本文件不猜。**
2. **`PLACE_WIN` 在 `(12,5,236,43)`、`TELOP_WIN` 在 `(61,79,519,329)` 会不会互相遮挡**：纯观察，无代码依据。
3. **`SEL_WIN1/2` 何时用哪个**、`ITEM_WIN`/`BS_WIN` 由哪条指令触发：属 `docs/10` §4 的范畴，本文件不覆盖。
4. **`key` 高字节里 bit31 的确切命名**（我称"叶子标志"）：语义来自"段名两侧都不置、条目恒置"的统计，
   名字是描述性的，不是从符号表读到的。

---

## 9 复现命令

```powershell
cd D:\ga_remake
$env:PYTHONIOENCODING='utf-8'

python tools\iidx_dump.py list              # 全部 1249 个 IIDX 块 + 段名
python tools\iidx_dump.py hash              # 用库内数据自检 §2.4 的三组全量校验
python tools\iidx_dump.py dump ga_base.tbl  # §3 全部段/键
python tools\iidx_dump.py dump Adv.tbl      # §4 全部键值
python tools\iidx_dump.py dump map.tbl      # §5（含 SEMICOLON / TIME_WIN）
python tools\iidx_dump.py raw Adv.tbl       # 1572 字节逐字节
```

Rust 侧：`crates/fmt-tbl`（`Iidx::parse / sections / get / get_str / get_int`），
`cargo test --offline` 内含本文件全部数字的断言。
