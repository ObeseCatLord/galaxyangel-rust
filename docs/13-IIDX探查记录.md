# 13 IIDX 格式探查记录（lead 初步）

> ⚠ **本文件的推测部分已被 `docs/11-IIDX格式与UI配置.md` 完全取代，且有多处被推翻。**
> 保留本文件只为记录踩过的坑。**以 `docs/11` 为准。**
>
> 我的三个错误：
> 1. ❌ 以为魔数后那个 u32 是 version/flags → 实际是 **section 数**（没有 version 字段）
> 2. ❌ 以为 `0x08` 起是记录表 → 实际是 **section 表**（`nsec×8` 字节），
>    记录表在 section 表之后。这就是"offset 0x1D4 与记录区 0x34 矛盾"的根源
> 3. ❌ 以为 IIDX 用一个未知 hash 算法 → 实际就是 `filehash` **不加小写化**的版本

---

## 已解决（`rev-iidx` 的结论，我已独立验证）

### hash 算法

```python
def iidx_hash(s):            # 注意：不转小写
    MASK=0xFFFFFFFF; MOD=0xFFF9D7
    v2=v3=0
    for ch in s:
        c=ord(ch); v3=(v3+c)&MASK; v2=(c+(v2<<8))&MASK
        if v2 & 0xFF800000: v2%=MOD
    return (v2|(v3<<24))&MASK
```

**我的独立验证**：

| 输入 | 结果 | 小端字节 |
|---|---|---|
| `ADV` | `0xDB414456` | `56 44 41 DB` = `"VDA"` + `0xDB` ✓ |
| `BASE` | `0x1B42E9D7` | `D7 E9 42 1B` ✓ |

> `BASE` 这条是**独立旁证**：我在本文件 §已验证 里记录的
> `ga_base.tbl` 头部第一个值就是 `D7 E9 42 1B`，与 `hash("BASE")` 精确吻合。

**记录键再 `| 0x80000000`**（区分"按名字索引"与"按下标索引"）。

### `VDA` 之谜

`ADV` 的 hash = `0xDB414456`，小端写出 = `56 44 41 DB`。
前三个字节 `56 44 41` 就是 `"VDA"`，第四字节 `0xDB` 是字符和 `0x41+0x44+0x56`。

**因为 `v2 = c + (v2<<8)` 对 ≤4 字符的串恰好等价于"ASCII 大端打包"**，
所以短名字的 hash 小端写出来就是名字的字节反序。这不是巧合，是算法性质。

### IIDX 完整结构（`docs/11` §1）

```
+0x00  "IIDX"
+0x04  u32 section_count
+0x08  section[nsec × 8]  { u32 hash, u32 name_off }      按 hash 升序
...    u32 record_count
...    record[nrec × 24]  { section, key, id, name_off, val_off, val_len }
...    u32 pool_len
...    byte[n]            pool：NUL 分隔串池，名字\0值\0 平铺
```

**没有 version 字段、没有 flags 字段。**

### 值是字符串，坐标在下一层

`ADV` 段的值是**资源名**（`pawwin.t32` 等），**不是坐标**。
真正的像素矩形在**那个 T32 纹理自己的头部** `posX/posY/W/H` 里。

所以 UI 布局要**两层拼起来**：
```
IIDX 层：键 → 纹理名
T32 头：纹理 → 屏幕矩形 (posX, posY, W, H)
```

---

## 以下为 lead 最初探查的原始记录（**已被取代，仅存档**）


---

## 已验证

### `ga_base.tbl` 的定位与内容

```
filehash("ga_base.tbl") = 0x32829922
位置：gadat000.pak 索引第 6 条（idx=6）
压缩：1458 字节（Z0）
解压：3565 字节
魔数：IIDX + u32LE 5
```

### `ga_base.tbl` 是**全局资源索引**

把功能名映射到资源路径。ASCII 串实测（节选）：

| 键 | 值 |
|---|---|
| `ADV_SND` | `dat\gadat000.pak+adv_sound.tbl` |
| `ADV_SYS` | `dat\gadat000.pak+adv_sys.tbl` |
| **`ADV`** | **`dat\gadat000.pak+Adv.tbl`** |
| `CONFIG` | `dat\gadat000.pak+config.tbl` |
| `MOVIE` | `dat\gadat000.pak+movie.tbl` |
| `SAVELOAD` | `dat\gadat000.pak+SaveLoad.tbl` |
| `TITLE` | `dat\gadat000.pak+title.tbl` |
| `DIALOG` | `dat\gadat000.pak+dialog.tbl` |
| `EYECATCH` | `dat\gadat000.pak+EyeCatch.tbl` |
| `PARAM` | `dat\gadat000.pak+param.tbl` |
| `MENU` | `dat\gadat000.pak+Menu.tbl` |
| `FACE` | `dat\gadat000.pak+Face.tbl` |
| `RESULT` | `dat\gadat000.pak+Result.tbl` |
| `ALBUM` | `dat\gadat000.pak+Album.tbl` |
| `SCE_ID` | `dat\gadat001.pak+id.tbl` |
| `SCE_OFFSET` | `dat\gadat001.pak+s_offset.tbl` |
| `SAVEDATA` | `save\ga%02d.sav` |

另有 **TEX32 / TEX16 两套并列配置**（16 位/32 位纹理各一套），
说明游戏在两种色深下有不同的 UI 资源表。

### 由此产生的**重要架构认知**

`rev-ui` 说 `sub_40ED80` 用 `GetStrFromKey` 从 `ga_base.tbl:ADV` 取窗口配置。
**但实测 `ga_base.tbl:ADV` 的值是一个文件路径（`Adv.tbl`），不是矩形。**

所以真实链路是**三层**：

```
ga_base.tbl ──ADV──> "dat\gadat000.pak+Adv.tbl"
                          │
                          └──> TALK_WIN / FACE_WIN / TIME_WIN / ...
                                   的值（矩形 或 资源名）
```

**这修正了 `docs/10-UI交互逻辑.md` 的单层假设。**

### `Adv.tbl` 的内容

```
filehash("Adv.tbl") → gadat000 内可找到
解压后：1572 字节
魔数：IIDX + u32LE 1
内容：大量 "VDA" 三字节模式（0x56 0x44 0x41）
```

---

## 核心未解问题

### IIDX 内部 hash **不是** `filehash`

| 输入 | `filehash` 结果 | 字节序 | IIDX 里存的 |
|---|---|---|---|
| `ADV` | `0x3B616476` | `76 64 61 3B` | `56 44 41` (`VDA`) |

`VDA` = `ADV` 的**字节反序**。若按小端读成 u32 是 `0x00414456`。

已知线索：
- Iks 的 `Hash.Filehash` 是 `v2 | (v3<<24)`，`v3` 是字符累加和
- `ADV` 字符和 = `0x41+0x44+0x56 = 0xDB`，不匹配 `VDA` 的形态

**这是 `rev-iidx` 要解决的首要问题。**

### 推测的记录结构（**未验证**）

```
头部：IIDX(4) + u32 version(4) + N×(u32 hash, u32 offset)
记录：(24 字节)
  +00 u32  父/section hash
  +04 u32  key hash
  +08 u32  -1 或索引
  +0C u32  name offset
  +10 u32  value offset
  +14 u32  value length
```

实测 `ga_base.tbl` 的记录区疑似从 `0x34` 开始，`0x30` 处是 `62`（可能是记录数）。
但 `offset` 字段（0、0x1D4、0x40E、0x664、0x679）与"记录从 0x34 开始"矛盾，
**说明头部布局还没搞对**。

---

## 给接手者的建议

1. 先用 Python 把 `Adv.tbl`（1572 字节，很小）**逐字节画出来**，比大文件好解
2. `ga_base.tbl` 和 `Adv.tbl` 的魔数后那个 u32（分别是 5 和 1）值得注意，
   可能是 **section 数**
3. hash 算法可以从 IDA 的 `CIdxRead::impl_GetStrFromKey` / `impl_GetIntFromKey`
   附近找（`GA_chs_window.exe.i64` 里已有这些符号名）
4. **不要急于写 Rust**，先把格式用 Python 验证通，再实现

---

## 可复现的探查脚本片段

```python
import struct, zlib
from pathlib import Path
DAT = Path(r'D:\ga\Dat')

def filehash(s):
    MASK=0xFFFFFFFF; MOD=0xFFF9D7
    v2=v3=0
    for ch in s.lower():
        c=ord(ch); v3=(v3+c)&MASK; v2=(c+(v2<<8))&MASK
        if v2 & 0xFF800000: v2%=MOD
    return (v2|(v3<<24))&MASK

def grab(pakid, fname):
    h=filehash(fname)
    raw=(DAT/('gadat%03d.pak'%pakid)).read_bytes()
    cnt=struct.unpack_from('<I',raw,4)[0]
    for i in range(cnt):
        hh,o,sz=struct.unpack_from('<III',raw,8+i*12)
        if hh==h:
            part=DAT/('gadat%03d.p%02d'%(pakid,o>>28)); local=o&0x0FFFFFFF
            with part.open('rb') as f: f.seek(local); blob=f.read(sz)
            if blob[:2]==b'Z0': return zlib.decompress(blob[10:],-15)
            return blob
    return None

data = grab(0, 'ga_base.tbl')   # 3565 字节
adv  = grab(0, 'Adv.tbl')       # 1572 字节
```
