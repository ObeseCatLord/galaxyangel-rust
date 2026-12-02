# 13 IIDX 格式探查记录（lead 初步）

> `impl-tbl` 子代理失败后，lead 做的可行性探查。**结论未完成**，
> 已移交给 `rev-iidx` 继续。本文件只记录**已验证的事实**，供接手者省时间。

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
