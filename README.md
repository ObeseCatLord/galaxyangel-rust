# Galaxy Angel（Rust 原生跨平台移植）

《银河天使》（Galaxy Angel，2002 / Iks 引擎）的原生 Rust 重制与 1:1 逆向移植工程。  
**原版资源保持只读、不改包、不入库**，通过 Rust + `wgpu` + `rodio` 在现代平台上直接解析原版容器并 1:1 复刻引擎行为。

---

## ✨ 核心特性

- **原版容器直读**：内存流式解析 `gadat*.pak` / `.p00..pNN` 分卷归档、Z0 压缩与文件名哈希表，无需解包。
- **2D UI 与动画引擎（`.rat` / `.tan` / `.prm`）**：
  - 双时间轴关键帧插值（`effect_tick` + `loop_tick`）、`center_xy` 缩放锚点、四态按钮（`%s` / `%sf` / `%sl` / `%sb`）与多帧 `.tan` 动画。
  - 原生 `BlendMode::Alpha` 与 `BlendMode::Additive`（`flags & 0x02`）渲染管线。
- **完整标题与子界面闭环**：
  - 主标题（`ptscr00.rat` 入退场动画与标题 BGM）
  - 系统设置（`poscr01..04.rat` + `GAS1` 读写 + 静音开关联动 `%sb`）
  - 存取档（`pfscr00/10.rat` + 11 槽 `SaveLoad.tbl` 章节摘要 + `GAP0` 读写）
  - 鉴赏模式（`pxscr00..09.rat` + `Album.tbl` + BGM 播放器 + 200ms 切歌/翻页/看图渐变）
- **ADV 剧情引擎**：`*.scn` 剧本虚拟机、立绘/背景/特效合成、字库渲染、语音/BGM/SE 多通道音频、Backlog 与即时存取档恢复。

---

## 📁 仓库结构

```text
apps/
  desktop/       桌面端主程序（winit + wgpu + rodio，标题/设置/存档/鉴赏/ADV）
crates/
  asset-source/  只读资源访问抽象层
  fmt-hub/       IPF 分卷容器与 Z0 解压
  fmt-image/     T32 / TBM / PRM / TAN 图像解码
  fmt-rat/       RAT 场景动画描述表解析
  fmt-font/      原版点阵字库与颜色表
  fmt-save/      GAS1 设置档 & GAP0 进度档解析
  fmt-scn/       ADV 脚本解析
  rt-gfx/        基于 wgpu 的 2D 渲染器（Alpha / Additive 混合、截图回读）
  rt-rat-scene/  RAT 帧规划器与按钮状态机
  rt-vm/         ADV 脚本虚拟机
docs/            无头逆向规格书与工程决策记录
reverse/         逆向符号映射表（symbols.toml）
tools/           逆向辅助、容器探测与校验脚本
```

---

## 🛠️ 本地构建与运行

> 本项目不分发任何原版游戏资源，运行前请将原版 `Dat` 目录路径写入 `assets_local` 或设置 `GA_ASSET_ROOT` 环境变量。

```powershell
# 加载本地工具链环境并运行离线测试
. .\tools\env.ps1
cargo test --offline -p desktop --bins --quiet
cargo test --offline -p desktop --test behavior_evidence --quiet

# 构建并运行 Release 版本
cargo build --release --offline -p desktop
.\target\release\desktop.exe
```

---

## 🔗 关联仓库

- **逆向反编译参考库（私有）**：[`icey9527/galaxyangel-re-dump`](https://github.com/icey9527/galaxyangel-re-dump)  
  存放从原版可执行文件提取的 IDA 反编译伪代码索引，主仓库保持纯净的 Rust 代码与逆向规格文档。
