# 审计：源码组织与可维护性

> 审计对象：`D:\ga_remake`，任务 `task-5`
> 审计快照：commit **`e4e744f`**（`feat: 资源访问收敛到 Assets，为 mod 覆盖层留口`）
> 审计方式：只读。所有结论都带 `file:line`；没看到证据的标 **待确认**，不当成结论。
> 口径：`RUST` = `.rs`，行数为 `Get-Content | Measure-Object -Line` 的物理行数（含空行）。
>
> **共 27 项**：高严重度 **6**（H1–H6）、中 **14**（M7–M20）、低/待确认 **7**（L21–L27）。
> 其中 5 项在审计期间被其它 agent 并发修掉，已在正文对应条目标注 ✅。
>
> ⚠ **重要提醒**：审计期间 `apps/desktop/src/{main,ui_layout,adv_text,adv_driver,assets_source}.rs`、
> `Cargo.toml`、`docs/{14,19,23}`、`reverse/symbols.toml`、`tools/rev_db.py` 被**其它 agent 持续修改**
> （`git status` 从 3 个文件涨到 10 个）。本文行号以 `e4e744f` 为准。
> 若后续提交使行号漂移，请以**函数名/常量名**检索，不要按行号硬找。
>
> **收尾核对（截至本文定稿）**：以下 5 条在审计过程中**已被并发修掉**，
> 保留在文中是为了完整记录审计发现，不必再改：
> M15（`Cargo.toml` 重复成员 + 失效注释）、M18（`rev_export.py` 幽灵引用，`rev_db.py:117` 与 `docs/19:134` 均已改成 `rev_sync.py`）、
> M11 的一部分（`adv_text::is_ambient` 已删）、L25（`docs/14` 的 `Surf`/`read_all` 已修）、
> L26（`docs/23` 已把 `main.rs` 改成 933 行、把 `fmt-tbl → fmt-hub` 标注为 dev-dependency）。
> 其余条目在 `e4e744f` 上仍然成立。

**规模总览**（实测，非估算）

| 文件 | 行数 | 其中测试 | 实现 |
|---|---:|---:|---:|
| `crates/scn-parser/src/parser.rs` | 1436 | 145 | 1291 |
| `crates/fmt-hub/src/inflate.rs` | 1217 | — | — |
| `crates/rt-vm/src/vm.rs` | 1162 | — | — |
| `apps/desktop/src/ui_layout.rs` | 1049 | 390 | 659 |
| `crates/fmt-tbl/src/lib.rs` | 943 | — | — |
| **`apps/desktop/src/main.rs`** | **933** | **142** | **791** |
| `crates/fmt-font/src/layout.rs` | 790 | — | — |
| `crates/fmt-hub/src/archive.rs` | 750 | — | — |
| `crates/rt-gfx/src/renderer.rs` | 723 | — | — |

> **先纠正一个前提**：任务书说「`main.rs` 是最大文件」。**实测不是。**
> - 全仓最大：`crates/scn-parser/src/parser.rs` 1436 行，`main.rs` 排第 6。
> - **即使在 `apps/desktop` 内部**，`ui_layout.rs` 1049 行也大于 `main.rs` 933 行。
>
> 但**头号风险仍然是 `main.rs`**，只不过理由不是「行数最大」，而是
> **「实现代码里混了几件互不相关的事」**：791 行实现承载 7 个独立模式（见 H1）。
> `ui_layout.rs` 虽然多 116 行，但 390 行是测试，剩下的 659 行职责单一
> （加载 UI 窗口 + 排序 + 产出绘制列表）。**行数不是判据，职责数目才是。**

---

## 一、高严重度

### H1. `main.rs` 791 行实现里塞了 7 个独立模式，且随模式增加线性膨胀

**证据**：`apps/desktop/src/main.rs` 933 行（实现 791 行 / 测试 L792–L933 共 142 行）。
上表是 9 个函数，但它们服务的是 **7 个互斥模式**（`print_help` 是公共的，
`report` 只是 `headless` 的打印部分）。7 个模式之间**除了 `data_dir()` 没有任何共享状态**：

| 函数 | 行范围 | 行数 | 职责 |
|---|---|---:|---|
| `main` | L37–L101 | 65 | 命令行分发（手写字符串匹配） |
| `print_help` | L103–L126 | 24 | 帮助文本（与真实开关不同步，见 M14） |
| `headless` | L135–L154 | 20 | 模式① 单贴图 headless |
| `report` | L169–L212 | 44 | （`headless` 的打印部分，不单独成模式） |
| `headless_ui` | L222–L382 | **161** | 模式② 三层链路报告 + 矩形核对 + 验收门 |
| `windowed` | L389–L441 | 53 | 模式③ 单贴图窗口 |
| `windowed_ui` | L465–L575 | **111** | 模式④ 10 窗口窗口模式 |
| `dump_window` | L582–L624 | 43 | 模式⑤ 调试导出 PNG |
| `windowed_adv` | L651–L790 | **140** | 模式⑥ 脚本 + UI + 文字 + GPU 上传 |

（模式⑦ 是 `--help`，由 `print_help` 承担。）

**为什么是头号风险**：这 7 个模式各自独立持有「加载 → 报错 → 开窗 → 收尾」四个步骤
（重复证据见 M10），每加一个模式就要再抄一份 ~100 行的骨架。`--adv` 已经是第 6 个模式，
`docs/21` 还规划了 Battle / Cutscene 两个模式 —— 按现在的写法，那两个模式落地时
`main.rs` 会直接奔 1200 行以上。

**注意**：这条**不是**按行数判的。论行数 `ui_layout.rs`（1049）比 `main.rs` 还大，
但它的 659 行实现只做一件事（加载 + 排序 + 绘制列表）。**判据是职责数目，不是行数。**

**建议改法**（`docs/23-可维护性与扩展性.md` §4 已给出同方向的结构，此处只补审计侧的落点）：
```
src/main.rs        只留 main() + 一行 match → < 60 行
src/cli.rs         struct Cli { ui, headless, adv, script, mode, hide, by_priority, dump_window }
                   一个 Cli::parse(&[String]) -> Result<Cli, String>，替掉现在 6 处 args.iter().any(...)
src/modes/plain.rs  windowed  + headless
src/modes/ui.rs     windowed_ui + headless_ui（合并，两者共用 load_windows + 同一套核对逻辑）
src/modes/adv.rs    windowed_adv
src/modes/dump.rs   dump_window
src/modes/mod.rs    pub fn run(cli: Cli) -> ExitCode
```
**改动风险**：**低**。纯搬运 + 抽参数结构体，不改任何行为逻辑；
`--headless --ui` 的验收输出逐字节可对比（已有 10/10 通过的基线）。
唯一要小心的是 `windowed_*` 里闭包捕获的 `pending` / `driver` / `mode`，
搬进模块时改成结构体字段即可。

---

### H2. mod 的覆盖层根本插不进去：6 处仍直接 `HubArchive::open`，绕开 `AssetSource`

**证据**：`apps/desktop/src/assets_source.rs:6` 自己写着
> 「`desktop` 里的代码**曾经**直接调 `HubArchive::open`，绕过 trait —— 共 8 处」

但实测**现在仍有 6 处**在 `Assets` 之外直接开容器：

| # | 位置 | 用途 |
|---:|---|---|
| 1 | `apps/desktop/src/assets.rs:81` | `load_texture_from_pak` |
| 2 | `apps/desktop/src/assets.rs:95` | `load_texture_from`（遍历 `TEXTURE_PAKS`） |
| 3 | `apps/desktop/src/ui_layout.rs:261` | `read_named_any` 扫 `TABLE_PAKS` |
| 4 | `apps/desktop/src/ui_layout.rs:318` | 按 `Adv.tbl` 的 `PATH` 开贴图容器 |
| 5 | `apps/desktop/src/ui_layout.rs:383` | `resolve_chain` 开表容器 |
| 6 | `apps/desktop/src/ui_layout.rs:465` | `decode_windows_ordered` 开表容器 |

只有脚本加载这一条路走了 `Assets`（`main.rs:630-634`）。也就是说
`e4e744f` 那个「为 mod 覆盖层留口」的提交**只覆盖了 `.scn`，没覆盖贴图和表** ——
而 mod 最想换的恰恰是贴图和文本。

**建议改法**：给 `Assets` 加两个方法，然后把 6 处替换掉：
```rust
// apps/desktop/src/assets_source.rs
pub fn read_named(&self, path: &str) -> Option<Vec<u8>>;          // 表/脚本
pub fn open_pak_source(&self, pak: u32) -> Option<&dyn AssetSource>; // 指定容器
```
`ui_layout.rs:246` 的 `read_named(arch, name)` 与 `assets.rs:113` 的 `decode_from(archive,..)`
改成收 `&dyn AssetSource`；`resolve_in` / `decode_resolved` 的 `dir: &Path` 参数整体换成
`&Assets`。改完后 `HubArchive` 只出现在 `assets_source.rs` 里（单点）。

**改动风险**：**中**。会动到 UI 三层链路的打开顺序，而那 10/10 的矩形验收正是靠它。
好在 `--headless --ui` 有一个逐窗口打印 + 硬断言的验收口（`main.rs:364-378`），
改完直接跑它对照即可。**建议先做这一步的一个小切片（只改 `assets.rs` 两处）验证，再推广。**

---

### H3. 窗口矩形表在 3 个地方各存一份，改一个数字要同步改 3 处

**证据**：同一组 10 行 `(pos_x, pos_y, w, h)` 出现在：

| 位置 | 形式 |
|---|---|
| `apps/desktop/src/ui_layout.rs:71-82` | Rust `pub const EXPECTED_RECTS` |
| `tools/verify_ui_shot.ps1:24-35` | PowerShell `[ordered]@{ 'TALK_WIN' = @(122,341,504,134) }` |
| `docs/16-M3计划.md:52-62` | Markdown 表格 |

三份的数值目前一致（已逐项核对）。但只要有一个窗口资源换个版本、或
`docs/11` §6.2 修正一个数字，就得记得改三处；漏改 Rust 侧 → 验收失败，
漏改 PowerShell 侧 → 截图校验假通过。

**建议改法**：以 Rust 为单一事实源，导出一份机器可读文件供工具读：
```
apps/desktop/src/bin/gen_rects.rs   → 写 target/ui_rects.json（由 cargo run 生成，不入库）
tools/verify_ui_shot.ps1            → 读 target/ui_rects.json，去掉内嵌表
docs/16-M3计划.md 的表格            → 标注「以 ui_layout.rs:EXPECTED_RECTS 为准」
```
更省事的过渡方案：PowerShell 侧改成 `Select-String` 解析 `ui_layout.rs` 的
`EXPECTED_RECTS`。**不引入新依赖、不加构建步骤**，符合项目「零外部依赖」约束。

**改动风险**：**低**。只动工具与文档，不碰运行时。

---

### H4. 资源目录写死在代码里 + 6 个 Python 工具各写一份；`.gitignore` 承诺的配置机制不存在

**证据**：

| 位置 | 内容 |
|---|---|
| `crates/fmt-hub/src/archive.rs:50` | `pub const DEFAULT_DAT_DIR: &str = r"D:\ga\Dat";` |
| `crates/fmt-hub/src/archive.rs:53-57` | `data_dir()` 只认环境变量 `GA_DAT_DIR` |
| `apps/desktop/src/main.rs:125` | 帮助文本把 `D:\ga\Dat` 写成人读的常量 |
| `tools/iidx_dump.py:26` | `DAT = r"D:\ga\Dat"` |
| `tools/probe_hub.py:37` | `DAT = r"D:\ga\Dat"` |
| `tools/probe_icons.py:24` | `DAT = Path(r"D:\ga\Dat")` |
| `tools/probe_iidx.py:23` | `DAT = r"D:\ga\Dat"` |
| `tools/verify_hash.py:19` | `DAT = Path(r"D:\ga\Dat")` |
| `tools/verify_z0.py:19` | `DAT = Path(r"D:\ga\Dat")` |

而 `.gitignore:3` 写着：

> `# 运行期通过 GA_ASSET_ROOT 或 config/asset_root.txt 指向资源目录。`

**实测**：`GA_ASSET_ROOT` 在全仓库只出现这一次（`docs/15-Android构建方案.md:307` 提到名字），
`config/` 目录不存在，`config/asset_root.txt` 也没有。**这行注释描述的是一个不存在的机制。**

**为什么卡 mod**：mod 的标准形态是「原版目录 + mod 目录」双根（`docs/23` §5.4）。
只有一个 `GA_DAT_DIR` 环境变量意味着：想加载 mod 就必须把 mod 文件拷进原版 `Dat/`，
那就直接违反章程 C1（资源原样不动）。环境变量本身也不好用——Android/iOS 上没有这个概念
（`docs/15:307` 已经指出这点）。

**建议改法**：
1. `fmt-hub` 加 `pub fn data_root() -> DataRoot`，读**优先级链**：
   `--dat-dir` 命令行参数 → `GA_DAT_DIR` 环境变量 → 可执行文件同级的 `config/asset_root.txt` → 编译期默认值。
2. 6 个 Python 工具统一 `DAT = os.environ.get("GA_DAT_DIR", r"D:\ga\Dat")`，
   或抽一个 `tools/_paths.py` 提供 `DAT`（顺带解决 M17 的重复问题）。
3. 删掉或实现 `.gitignore:3` 那句注释。

**改动风险**：**低**（新增优先级分支，默认行为不变）。**不要**先动默认值 `D:\ga\Dat`，
否则现有本机环境立刻跑不起来。

---

### H5. 模式→窗口表是猜的，且写死成 `&'static [&'static str]`，无法被配置覆盖

**证据**：`apps/desktop/src/adv_text.rs:145-151`
```rust
pub fn ambient_windows(self) -> &'static [&'static str] {
    match self {
        Self::Story    => &["TALK_WIN", "FACE_WIN"],
        Self::ShipWalk => &["TALK_WIN", "FACE_WIN", "PLACE_WIN", "TIME_WIN", "SEMICOLON"],
        Self::Battle | Self::Cutscene => &[],
    }
}
```
该函数自己的注释（`adv_text.rs:124-128`）已如实承认：

> `# ⚠ 这是推测，不是从原版代码里读出来的`
> `TODO(lead): 这张表是按"窗口尺寸/位置/模式语义"猜的，没有 IDA 证据。`

**两层问题叠在一起**：
1. **正确性**：这是推测值，`Battle`/`Cutscene` 直接返回空（等于没实现）。
   一旦逆向出真实规则，这张表要改。
2. **可覆盖性**：写成 `&'static [...]` 意味着**任何外部配置都改不了它** ——
   连「让玩家自己决定显示哪些 HUD」这种最小 mod 需求都做不到。

**建议改法**（分两步，第二步可延后）：
```rust
// 第一步：把「表」和「查表」分开，表变成可注入数据
pub struct WindowRules { ambient: HashMap<GameMode, Vec<String>> }
impl WindowRules {
    pub fn builtin() -> Self;              // 现在的硬编码值，作为 default
    pub fn from_iidx(tbl: &Iidx) -> Self;  // 将来从 Adv.tbl 读
    pub fn shows(&self, mode: GameMode, key: &str) -> bool;
}
```
`AdvDriver` / `windowed_adv` 持有一个 `WindowRules` 而不是直接调静态方法。

**改动风险**：**中**。第二步（从 IIDX 读）在逆向结论出来前**不要做**——
现在做等于把猜测写成配置。第一步（结构上可注入、默认值不变）风险低。

---

### H6. 说话人编号 → 名字是 `format!("#{n}")` 占位，且是 `fn` 而不是表

**证据**：`apps/desktop/src/adv_text.rs:100-102`
```rust
fn speaker_name(n: u32) -> String {
    format!("#{n}")
}
```
调用点 `adv_text.rs:79`。注释（L97-99）如实说明真实人名表还没解出来。

**为什么列在高严重度**：不是因为它是占位（占位是对的，章程第二条允许），
而是因为**它的形状挡住了解出之后的路**：
- 它是个返回 `String` 的私有函数 → 解出人名表后要么改成 `&'static str`（然后
  `format!` 的分配就白费了），要么内部塞一个 `OnceLock<HashMap>` 全局（不可注入、不可测）；
- 调用点 `adv_text.rs:79` 直接 `let name = speaker_name(n);` → 将来
  「同一编号在不同模式/不同关卡显示不同名字」时无处插参数。

**建议改法**：现在就把签名改成收一个可选的表，占位实现作为 `None` 分支：
```rust
pub trait SpeakerNames { fn name_of(&self, id: u32) -> Option<&str>; }
fn speaker_name(names: Option<&dyn SpeakerNames>, n: u32) -> String {
    names.and_then(|t| t.name_of(n)).map(str::to_owned).unwrap_or_else(|| format!("#{n}"))
}
```
这样解出 `adv_sys.tbl` 的人名表（`fmt-tbl/src/lib.rs:35` 提到该表存在）后，
只要实现一个 trait，`render_adv_layer` 一行不用改。

**改动风险**：**低**。默认 `None` 时输出与现在逐字节相同，现有测试
（`adv_driver.rs` / `adv_text.rs` 的 `lines_are_utf8_after_layout` 等）不受影响。

---

## 二、中严重度

### M7. `WINDOW_KEYS` / `DRAW_ORDER` 是把窗口数量焊死在类型里的定长数组

**证据**：
- `apps/desktop/src/ui_layout.rs:54` — `pub const WINDOW_KEYS: [&str; 10]`
- `apps/desktop/src/ui_layout.rs:71` — `pub const EXPECTED_RECTS: [(&str, i32, i32, u32, u32); 10]`
- `apps/desktop/src/ui_layout.rs:107` — `pub const DRAW_ORDER: [&str; 10]`

`10` 这个数字因此漏到了业务代码里：
- `apps/desktop/src/main.rs:356` — `"合计：加载 {} / 10，…"`
- `apps/desktop/src/main.rs:372` — `if matched < 8 {`（见 M12）
- `apps/desktop/src/ui_layout.rs:737`、`ui_layout.rs:768` — 测试里 `>= 8`

**为什么卡 mod**：mod 想加一个自定义窗口（比如「成就提示」），
必须改这三处定长数组的**类型字面量**，否则编译不过。

**建议改法**：`[&str; 10]` → `&[&str]` 或 `Vec<&str>`，长度从实际数据来；
`/ 10` 改成 `/{total}`。这是纯机械替换，编译器会帮你找齐所有调用点。

**改动风险**：**低**。唯一要留神的是 `expected_rect` / `layer_rank` 的线性查找
（`ui_layout.rs:121-135`）逻辑不变，只改容器类型。

---

### M8. 贴图容器清单硬编码，且清单与真实数据范围严重不符（待确认）

**证据**：`apps/desktop/src/assets.rs:22`
```rust
pub const TEXTURE_PAKS: [u32; 5] = [30, 31, 32, 41, 42];
```

**实测真实数据**（`Get-ChildItem D:\ga\Dat -Filter gadat*.pak`，共 42 个）：

```
000 001 002 010 011 012 020 030 031 032 041 042
100..111 114..124 126..132
```

`TEXTURE_PAKS` 只覆盖 `030/031/032/041/042` 这 5 个，**完全不包含 100–132 这 27 个容器**。
`assets.rs:20-21` 的注释说「换语言版 / 换盘时容器号可能变，多开几个索引的代价只有几百 KiB」——
但它列的恰恰是「按 SH 版实测」的固定 5 个，与注释的意图（换版本也稳）自相矛盾。

**待确认**（我没有解包资源，无法判定）：100–132 里到底有没有 T32/TBM 贴图。
`docs/02` 里也许有说明，但我没有看到可以直接引用的结论，**所以不写成结论**。
如果那些容器里确实有贴图，那么现在这 5 个的硬编码会导致「某些贴图永远加载不到」。

**建议改法**：
```rust
/// 优先从 ga_base.tbl 的 TEX32 段枚举容器号；退路是扫描目录。
fn texture_paks(assets: &Assets) -> Vec<u32>;
```
至少把 `[30,31,32,41,42]` 改成「扫描数据目录里所有 `gadat*.pak`」，
与 `assets_source.rs:64`（`for id in 0..=200u32`）的既有做法一致。

**���动风险**：**中**。枚举更多容器 = 更多 `HubArchive::open`，
可能引入「同名资源在多个容器里重复」的歧义。**必须先确认 100–132 的内容再改。**

---

### M9. 超长函数（> 80 行）共 24 个，其中 12 个在生产代码、3 个在 `main.rs`

**证据**（脚本按花括号配平实测全仓 24 个，下表列前 14）：

| 函数 | 位置 | 行数 | 类别 |
|---|---|---:|---|
| `step` | `crates/rt-vm/src/vm.rs:447-662` | **216** | 生产·核心 |
| `all_real_scn_run_without_panic_or_infinite_loop` | `crates/rt-vm/tests/real_data.rs:211-374` | 164 | 测试 |
| `headless_ui` | `apps/desktop/src/main.rs:222-382` | **161** | 生产·编排 |
| `parse` | `crates/fmt-tbl/src/lib.rs:245-394` | 150 | 生产·解析 |
| `tbm16_bit_structure_is_three_5bit_channels` | `crates/fmt-image/tests/real_data.rs:496-640` | 145 | 测试 |
| `unclosed_scene_is_an_error` | `crates/scn-parser/src/parser.rs:1292-1436` | 145 | 测试 |
| `windowed_adv` | `apps/desktop/src/main.rs:651-790` | **140** | 生产·编排 |
| `stats_match_docs_04` | `crates/scn-parser/tests/real_data.rs:133-264` | 132 | 测试 |
| `new` | `crates/rt-gfx/src/renderer.rs:150-280` | 131 | 生产·初始化 |
| `loading_every_script_removes_cross_file_actions` | `crates/rt-vm/tests/real_data.rs:381-503` | 123 | 测试 |
| `variables_and_conditionals_work_on_real_data` | `crates/rt-vm/tests/real_data.rs:510-625` | 116 | 测试 |
| `main` | `crates/rt-vm/examples/trace.rs:22-135` | 114 | 示例 |
| `windowed_ui` | `apps/desktop/src/main.rs:465-575` | **111** | 生产·编排 |
| `decode_until` | `crates/fmt-hub/src/inflate.rs:286-393` | 108 | 生产·解码 |

其余 10 个（109 / 102 / 102 / 95 / 93 / 86 / 85 / 83 / 82 / 82 行）分布：
`fmt-image/tests/real_data.rs:380`、`rt-vm/examples`、`fmt-font/examples/render_demo.rs:47`、
`rt-vm/src/instr.rs:137`、`fmt-image/src/header.rs:153`、`fmt-image/tests/common/mod.rs:71`、
`scn-parser/src/parser.rs:456`、`rt-gfx/src/renderer.rs:283`、`ui_layout.rs:296`、
`rt-vm/tests/real_data.rs:123`。

**判断**：测试函数长**不算问题**（10 个超长函数里 10 个是测试/示例，它们本来就该一条到底）。
真正要管的是 3 个：
- `vm.rs:447` `step`（216 行）—— 核心解释器循环，**风险最高、优先级最低**（改动=可能改变语义）；
- `main.rs:222` `headless_ui`（161 行）—— 报告 + 核对 + 验收门三件事混在一起；
- `main.rs:651` `windowed_adv`（140 行）—— 已经是 5 段编号注释的流水线
  （`// 1) 脚本` … `// 5) 上传`，`main.rs:660-728`）。

另外 `fmt-tbl::parse`（150 行）虽然长，但它是「按段位顺次读 `nsec` 个段」的线性流程，
拆开反而更难对照格式表，**建议保持原样**。

**建议改法**：`main.rs` 的两个随 H1 一起消失（自然落到 `modes/ui.rs` 与 `modes/adv.rs` 里
再按 `// 1)…5)` 拆成 5 个小函数）。`vm.rs:step` **不要动**——它有 318 个真实脚本
的回归，收益不抵风险，只在函数头加一张「分支 → 原版 VA」索引表改善可读性。

**改动风险**：`main.rs` 侧**低**；`vm.rs:step` 侧**高**，本轮不做。

---

### M10. 重复逻辑：`match app.run()` 三份、错误块四份、矩形边界两处

**证据**：

**（a）`match app.run()` 收尾块 3 份，实质相同**
- `main.rs:428-440`（`windowed`）：`Ok → "窗口已关闭。" + SUCCESS`，`Err → eprintln + FAILURE`（+ 额外提示 2 行）
- `main.rs:563-575`（`windowed_ui`）：同上，无额外提示
- `main.rs:780-789`（`windowed_adv`）：同上，无额外提示

**（b）`加载 UI 窗口失败` 错误块 4 份**
- `main.rs:251`、`main.rs:473`、`main.rs:586`、`main.rs:698` —— 全是
  `eprintln!("加载 UI 窗口失败：{e}"); return ExitCode::FAILURE;`
  （前两处还各带 2 行「先用 --headless 试试」的提示，后两处没有）

**（c）`load_windows` 调用 4 次，其中 2 次参数完全相同**
- `main.rs:248`（用 `order` 参数）、`main.rs:470`（用 `order`）、
  `main.rs:583`（硬编码 `Layered`）、`main.rs:695`（硬编码 `Layered`）

**（d）矩形右下角算术 3 处**
- `main.rs:195,197`（`report`）
- `main.rs:270-272`（`headless_ui`）
- `ui_layout.rs:499-500`（`UiWindow` 的边界方法）

**建议改法**：
```rust
// 一处收尾
fn run_app(app: App) -> ExitCode { match app.run() { … } }
// 一处加载
fn load_ui() -> Result<UiLoadReport, String> {
    load_windows(DrawOrder::Layered).map_err(|e| format!("加载 UI 窗口失败：{e}"))
}
// 一处边界
impl fmt_image::Header { pub fn x1(&self)->i32{…} pub fn y1(&self)->i32{…} }
```
最后一条尤其值得做：`x1/y1` 现在是 3 处手写、2 种写法（一种在 `main.rs` 用元组，
一种在 `ui_layout.rs` 用方法），是典型的「改一处漏一处」隐患。

**改动风险**：**低**。纯抽取，无行为变化。但 `main.rs:195` 那处是在
`println!` 参数里内联的，抽出来时要保持输出格式完全一致。

---

### M11. 死代码 / 未被外部使用的 `pub` 接口

**证据**：

| 项 | 位置 | 状态 |
|---|---|---|
| `AdvState::ready` | `apps/desktop/src/adv_driver.rs:69` | `never used`（clippy 实测） |
| ~~`is_ambient`~~ | ~~`apps/desktop/src/adv_text.rs:183`~~ | ✅ **已删**（审计期间被并发修复） |
| `Assets::dir` | `apps/desktop/src/assets_source.rs:85` | `never used`（clippy 实测） |
| `Assets::contains` | `apps/desktop/src/assets_source.rs:131` | `never used`（clippy 实测） |
| `Assets::size` | `apps/desktop/src/assets_source.rs:137` | `never used`（clippy 实测） |
| `Assets.dir` 字段 | `apps/desktop/src/assets_source.rs:47` | `field is never read`（clippy 实测）——**只为 `dir()` 存在，删 `dir()` 就连带删它** |
| `Assets::layer_count` / `read_path` | `apps/desktop/src/assets_source.rs:91`、`:97` | **仅测试用**（`open_default` 的三个测试）；`read_path` 在非测试代码里零调用 |
| `UiLayout::load` | `apps/desktop/src/ui_layout.rs:550` | `#[allow(dead_code)]`（L549） |
| `UiLayout::draw` | `apps/desktop/src/ui_layout.rs:586` | `#[allow(dead_code)]`（L585） |
| `NameTable`（整个类型） | `crates/nametable/src/lib.rs:80-209` | 外部只用到 `filehash`（`assets.rs:118`、`ui_layout.rs:247`、`fmt-hub/archive.rs:580,597`）；`load_text/binary`、`name_of`、`hash_of`、`coverage` 只在本 crate 测试里出现 |

> 注：`assets_source.rs` 这 5 项（`dir`/`contains`/`size`/`dir` 字段/`layer_count`）是
> `e4e744f` 新引入的「先建接口、暂不接线」的典型形态。它不是错误，但**必须**在文档里
> 说明「这是给覆盖层预留的，不是忘了删」，否则下一个审计者还会再报一次。

**关于 `NameTable`**：这是**有意的**——`nametable/src/lib.rs:11-13` 说明
「`list.txt` 不在 `.pak` 里」且要求「缺失时必须能降级」。所以它属于「为将来准备、
现在不用」的接口。但要注意：`tools/verify_hash.py:20` 里 `list.txt` 的默认路径是

```python
DEFAULT_LIST = Path(r"E:\GalaxyAngelXbox\bin\Debug\net8.0\list.txt")
```

**这个路径在别的机器上不存在**，而 `NameTable` 就是为读它准备的。也就是说：
这个接口现在既没有数据源（`list.txt` 不在仓库，章程 C4 也不许放），也没有调用者。
**建议**：在 `nametable/src/lib.rs` 顶部明确写「本类型当前无调用者，等 `list.txt` 就位后接入」，
否则下一个人会以为它在用。

**建议改法**：删 `ready` / `is_ambient`（各 1–2 行，删掉 clippy 立刻少 2 条）；
`assets_source.rs` 的 5 项**二选一**——要么在 `e4e744f` 的后续提交里立刻接线（推荐，
H2 正好要用到 `contains`/`size`），要么连 `dir` 字段一起删掉、需要时再从 git 捞；
`UiLayout::load` / `draw` 若确认短期不用，连 `#[allow(dead_code)]` 一起删。

**改动风险**：**极低**（删的都是无调用点的代码）。但**不要**删 `NameTable` 的方法，
也不要删 `assets_source::layer_count`（3 个测试靠它）。

---

### M12. 魔法数字：验收门槛 `8`、容器扫描上界 `200`、`10` 硬编码在字符串里

**证据**：

| 数字 | 位置 | 含义 | 问题 |
|---:|---|---|---|
| `8` | `apps/desktop/src/main.rs:372` | `if matched < 8` | 「至少 8/10 吻合」的验收门。为什么是 8 不是 7 或 9？无注释 |
| `200` | `apps/desktop/src/assets_source.rs:64` | `for id in 0..=200u32` | 真实最大容器号是 **132**（实测目录）。`200` 是拍脑袋 |
| `10` | `main.rs:356` | `"合计：加载 {} / 10"` | 与 `WINDOW_KEYS` 长度重复（见 M7） |
| `8` | `ui_layout.rs:737`、`ui_layout.rs:768` | 测试里 `>= 8` | 同上，测试也钉了同一个魔数 |

**另**：`main.rs:161` 的错误提示
```rust
eprintln!("  检查目录是否存在，且里面有 gadat030/031/032/041/042.pak");
```
把 `TEXTURE_PAKS`（`assets.rs:22`）**抄成了人读字符串**。改清单时必然漏改这一处。

**建议改法**：
```rust
/// headless UI 验收门槛：10 个窗口里至少要有几个矩形吻合。
/// 定 8（而不是 10）是因为 docs/11 §6.2 里 SEL_WIN1/2 与 TIME_WIN 的矩形
/// 曾在不同版本间有 1–2 px 出入 —— 待确认，见 docs/17。
const MIN_MATCHED_WINDOWS: usize = 8;

/// 容器号扫描上界。实测 D:\ga\Dat 最大编号 132（42 个 pak）。
const MAX_PAK_ID: u32 = 200;
```
（上面 `MIN_MATCHED_WINDOWS` 的理由是我从现状**推断**的，**待确认**——`8` 的真实来历
在任何注释或文档里都找不到。请负责人确认后再写死注释。）

`main.rs:161` 改成用 `TEXTURE_PAKS` 拼字符串。

**改动风险**：**极低**。

---

### M13. 模块级文档过时：`main.rs` 说「两种模式」，实际 5 种

**证据**：`apps/desktop/src/main.rs:3`
```rust
//! 两种模式：
//!
//! ```text
//! cargo run --offline -p desktop              # 开窗，画 pawwin.t32
//! cargo run --offline -p desktop -- --headless # 不开窗，只打印尺寸与像素统计
//! ```
```
但 `main()`（`main.rs:37-101`）实际支持 **5 个互斥入口**：
`--help` / `--headless`(±`--ui`) / `--dump-window` / `--adv`(±`--script`/`--mode`) /
`--ui` / 默认。`print_help`（L103–L126）也只列了 4 个（漏 `--dump-window`，见 M14）。

**另一个过时点**：`main.rs:20` 说「这里只做编排与命令行解析」，但同一文件里
有 142 行测试、44 行的 `report` 打印逻辑、以及 `dump_window`（L582–L624）里的
**PNG 编码调用与目录创建**——那已经是实打实的 IO 逻辑，不叫「编排」。

**建议改法**：模块文档改成一张「开关 → 入口函数」表，并把
`（docs/14 §2 分工表）` 放在表格下面。随 H1 拆分时这条自然解决。

**改动风险**：**零**（只改注释）。

---

### M14. `--dump-window` 没进 `--help`，帮助文本与实现已经漂移

**证据**：
- 实现在 `main.rs:67-76`（`args.iter().position(|a| a == "--dump-window")`）
- 帮助文本 `main.rs:103-126` **完全没有这一项**
- 实测 `cargo run -p desktop -- --help` 输出（我跑过）：确实没有 `--dump-window`

另外帮助里说
```
--adv --mode story|shipwalk|battle|cutscene
              游戏模式（默认 story）。不同模式显示不同的 UI 窗口集。
              story   = 对话框 + 立绘框
              shipwalk = 再加地点/时间 HUD（舰内游走）
```
`battle` / `cutscene` 只提了名字，没提「目前返回空窗口集」这个事实
（`adv_text.rs:149` 返回 `&[]`）。用户加 `--mode battle` 会看到**一个窗口都没有**，
而帮助里没有预警。

**建议改法**：`print_help` 补 `--dump-window KEY`；
`--mode` 那两行补一句「battle / cutscene 的窗口集尚未逆向，目前不显示任何常驻窗口」。
随 H1 拆分时把 help 与 `Cli` 结构体放在同一文件里，两者就不会再漂移。

**改动风险**：**零**。

---

### M15. 项目级配置有两处硬伤：`Cargo.toml` 成员重复 + 一段已失效的注释

> ✅ **审计期间已被并发修复**（现 `Cargo.toml` 去重后 10 个成员，失效注释已删）。
> 记录保留，用于说明这类残留有多容易被忽略。

**证据**（`e4e744f` 时的 `Cargo.toml`）：

**（a）`fmt-tbl` 被列了两次**
```
L7   "crates/fmt-tbl",
L8   "crates/fmt-image",
L9   "crates/fmt-tbl",     ← 重复
```
`cargo` 目前不报错（去重后正常工作），但这是纯粹的复制粘贴残留。

**（b）L16–L20 的注释与 L13 的事实相反**
```
L13    "crates/rt-gfx",        ← 已经在 members 里
L16 # 注意：crates/rt-gfx 在 vendor 依赖之前**不加入 members**。
L17 # 它依赖 wgpu/winit，而当前环境无法拉 crates.io，一旦加入会让
L18 # 整个 workspace 的 `cargo test --offline` 全部失败（依赖在 workspace
L19 # 层面解析，一个成员缺依赖就全挂）。
L20 # vendor 完成后由 tools/vendor-deps.ps1 自动加入。
```
注释说「不加入 / 将来由脚本自动加入」，但 `rt-gfx` 已经在 L13、且 vendor 已完成
（`tool/env.ps1`、`vendor/` 目录都在）。**这段注释会误导下一个人**去怀疑
「rt-gfx 是不是不该在 members 里」。

**建议改法**：删 L9 重复行；L16–L20 改成一句现状说明
（例如「rt-gfx 依赖 wgpu/winit，需要 vendor/ 就位后才能离线构建；vendor 由
`tools/vendor-deps.ps1` 生成，见 docs/05」）。

**改动风险**：**零**（不影响构建）。改完请立刻 `cargo test --offline --workspace` 复核。

---

### M16. lint 严格度在 crate 之间不一致（5 个有、4 个没有）

**证据**：

| crate | `#![forbid(unsafe_code)]` | `#![deny|warn(missing_docs)]` |
|---|:---:|:---:|
| `asset-source` | ❌ | ❌ |
| `nametable` | ❌ | ❌ |
| `fmt-hub` | ❌ | ❌ |
| `fmt-tbl` | ❌ | ❌ |
| `fmt-image` | ✅ L77 | ✅ `warn` L78 |
| `scn-parser` | ✅ L66 | ✅ `deny` L69 |
| `fmt-font` | ✅ L64 | ✅ `warn` L65 |
| `rt-vm` | ✅ L72 | ✅ `deny` L73 |
| `rt-gfx` | ✅ L21 | ✅ `warn` L22 |
| `desktop`(bin) | ❌ | ❌ |

**后果**：`asset-source` / `nametable` / `fmt-hub` / `fmt-tbl` 四个底层 crate
**没有强制文档**。而 `docs/23` §6.3 要求「每个 crate 的 `lib.rs` 顶部必须有模块级文档，
写清负责什么、不负责什么、依赖谁、对应文档编号」。没有 lint 兜底，这条规矩靠自觉。

**建议改法**：先加 `#![warn(missing_docs)]`（`warn` 不是 `deny`，不会打断构建），
等警告清零后再升到 `deny`。`forbid(unsafe_code)` 四个 crate 目前都是纯安全代码，
直接加即可。

**改动风险**：**低**。`warn` 级别不会让 CI 失败；`forbid(unsafe_code)` 若真有
`unsafe` 会立刻编译失败（**这是好事**，能立刻发现）。

---

### M17. Python 工具：`parse_int` 复制 4 份、IPF 索引解析复制 6 份、IIDX 哈希复制 2 份

**证据**：

**（a）`parse_int` 4 份，且实现是错的**
- `tools/rev_add.py:27-30`
- `tools/rev_query.py:32-33`
- `tools/rev_retire.py:17-18`
- `tools/rev_update.py:22-23`

`rev_query` / `rev_retire` / `rev_update` 三个是逐字节相同的：
```python
def parse_int(s: str) -> int:
    return int(s, 16) if s.lower().startswith("0x") else int(s, 16)
```
**两个分支都是 `int(s, 16)`** —— 判断等于没写。`rev_add.py:28` 还多了 `s = s.strip()`，
所以 4 份里 1 份带 strip、3 份不带，行为不一致。
后果：`--va 4197996`（十进制写法）会被当成十六进制 `0x4197996` 解析，
指向一个完全错误的地址，**而且不会报错**。

**（b）IPF 索引解析（`"IPF "` + `u32 count` + `count×{hash,off,size}`）复制 6 份**
- `tools/iidx_dump.py:67-75`
- `tools/probe_hub.py:80-94`
- `tools/probe_iidx.py:26-31`
- `tools/probe_icons.py:58`
- `tools/verify_z0.py:40`
- `tools/verify_hash.py:47-56`

六份各自用 `struct.unpack_from("<III", …)` 手撸同样的布局。

**（c）IIDX 哈希复制 2 份**
- `tools/iidx_dump.py:33-54`
- `crates/fmt-tbl/src/lib.rs:79-95`（Rust）

两份都是 `v2/v3 + 0xFFF9D7` 算法。Python 侧的还没加 `KEY_FLAG` 的说明
（`iidx_dump.py:57-59` 有 `key_hash`，注释对，但与 Rust 侧无交叉校验）。

**建议改法**：新建 `tools/_ga.py`（下划线前缀 = 内部模块，符合「不留一次性脚本」的章程 C5）：
```python
"""GA 工具的共用底层：路径、IPF 索引、IIDX 哈希。只依赖标准库。"""
DAT = Path(os.environ.get("GA_DAT_DIR", r"D:\ga\Dat"))
def parse_int(s: str) -> int:      # 修正：无 0x 前缀时先试十进制
    s = s.strip()
    return int(s, 16) if s.lower().startswith("0x") else int(s, 0)
def load_ipf_index(pak: Path): ... # 6 处共用
def iidx_hash(name: str) -> int: ...
```
然后 6 个工具 `from _ga import ...`。**注意修正 `parse_int` 会改变现有脚本的行为**，
属于修 bug，但要在 PR 里单独说明。

**改动风险**：**低**（工具不进构建链），但 `parse_int` 的修正**可能改变历史操作的结果**，
建议加一条 `tests/` 或至少有 `python tools/verify_hash.py` 这类自检脚本覆盖。

---

### M18. `rev_db.py` 在生成的文件头里指向一个不存在的脚本；`docs/19` 也引用了它

> ✅ **审计期间已被并发修复**（`tools/rev_db.py:117` 已改为 `tools/rev_sync.py --export`，
> `docs/19:134-135` 也已同步）。记录保留。

**证据**（`e4e744f` 时）：
- `tools/rev_db.py:117` 往 `reverse/symbols.toml` 头部写入
  ```
  # ⚠ 本文件由 tools/rev_export.py 从 reverse/rev.db 生成。
  ```
- 实测 `tools/rev_export.py` **不存在**（`Test-Path` = False；`tools/` 下 26 个文件无此项）
- 实际执行导出的是 `tools/rev_sync.py:22`（`--export` 走 `rev_db.write_toml`，L27）
- `docs/19-知识库架构v2.md:135` 也写着 `python tools/rev_export.py`

**后果**：`reverse/symbols.toml` 是「单一事实源」，每次生成都会把这个错误脚本名
重新写进去。照文档操作的人会撞 `No such file or directory`。

**建议改法**：`rev_db.py:117` 与 `docs/19:135` 都改成 `tools/rev_sync.py --export`。

**改动风险**：**零**（改字符串）。但 `symbols.toml` 已经生成了错误文本，
需要在下次 `rev_sync.py --export` 后一起更新。

---

### M19. `probe_iidx.py` 里的 IIDX 布局注释与 `fmt-tbl` 的权威结论冲突

**证据**：

`tools/probe_iidx.py:66-71`：
```
Layout (measured, see docs):
    0x00 'IIDX'          0x04 version (=1)
    0x08 tag (u32)       0x0C flags (0)
    0x10 record count N
    0x14 N * 20-byte records {tag, tag|0x80000000, link, a, b}
```
并据此在 `probe_iidx.py:76` 断言 `struct.unpack_from("<I", buf, 4)[0] == 1`。

`crates/fmt-tbl/src/lib.rs:22-24` 的权威结论：
```
注意**没有 version 字段、没有 flags 字段**，各段位置也不是固定的：
记录区跟随 `nsec` 移动…`+0x04` 那个数字是**段数**，不是版本号。
```
记录区长 **24** 字节（`fmt-tbl/src/lib.rs:17`、`L184`、`L350`），不是 20。

**后果**：`probe_iidx.py` 会把所有 `nsec != 1` 的表判成「非 IIDX」直接返回 `None`
（`probe_iidx.py:76-77`）。`ga_base.tbl` 的 `nsec = 5`（`fmt-tbl/src/lib.rs:23`），
所以 **`probe_iidx.py` 对 `ga_base.tbl` 会静默返回 `None`** —— 一个「探测工具」
在最常见的输入上不出声。

**建议改法**：`probe_iidx.py` 的解析整体换成读 `fmt-tbl` 的结论，或直接废弃它、
改为调用 `tools/iidx_dump.py`（后者已经是正确布局，`iidx_dump.py:125` 的 `parse`）。
**这是「探测期的错误结论没清理」的典型残留**，同一坑很可能还有别处。

**改动风险**：**低**（工具不进构建链）。但**必须先确认** `probe_iidx.py` 是否
仍在被 `docs/` 引用为证据来源，避免删掉后某个结论失去复现手段。

---

### M20. 代码引用 `docs/16`，而 `docs/09` 已把 `docs/16` 标为「已过期」

**证据**：

引用 `docs/16 §2` 的代码：
- `apps/desktop/src/main.rs:55`（注释）
- `apps/desktop/src/main.rs:354`（**println 输出，用户可见**）
- `apps/desktop/src/ui_layout.rs:84`（`DRAW_ORDER` 文档）
- `apps/desktop/src/ui_layout.rs:407`（`DrawOrder` 文档）
- `crates/fmt-font/src/font.rs:30`
- `crates/fmt-font/src/lib.rs:60`

而 `docs/09-交接状态.md:209`：
```
| 16 | M3 计划 | 已过期（M3 已完成） |
```

**后果**：`DRAW_ORDER`（`ui_layout.rs:107-118`）的**唯一出处**是一份已过期的
计划文档。我在 `docs/17-渲染策略.md`（156 行）里搜过 `DRAW_ORDER` / `6400` / `绘序` / `层次`，
**零命中**——`docs/17` 讲的是缩放与画质策略（开头写「原版分块渲染…要不要优化」），
不覆盖绘制顺序。所以 `DRAW_ORDER` 的理由现在**没有任何有效出处**。

**建议改法**：把 `DRAW_ORDER` 的完整理由（priority 6400 会互相遮挡、
`ui_layout.rs:88-105` 那张表）**搬进 `ui_layout.rs` 自己的文档注释或 `docs/17`**，
然后代码里只引用新位置。`main.rs:354` 的 println 也要跟着改
（它是给用户看的验收输出，引用了过期文档不太好）。

**改动风险**：**零**（纯文档与字符串）。

---

## 三、低严重度 / 待确认

### L21. `assets_source.rs` 自己的首注声明与实测不符（「共 8 处」）

`assets_source.rs:6` 说「曾经…共 8 处」。实测现在是 **6 处**在 `Assets` 之外
（清单见 H2；第 7 处是 `assets_source.rs:65` 自己，属合法）。
「曾经」是过去时，读起来像是已经改完，容易让人以为覆盖层已就位。建议改成
「仍有 6 处待收敛，清单见 docs/… §…」。

### L22. `Assets::open_dir` 用 `0..=200` 全量试开，每次运行都重复打开 42 个容器索引

`assets_source.rs:64`。`Assets::open_default()` 在 `windowed_adv` 里被调用
（`main.rs:631`），一次打开 42 个 `gadat*.pak` 索引并 `scan_volumes`
（`archive.rs:176` → 每个容器 `fs::metadata` 每个分卷）。
**这是可接受的现状**（只有启动一次），但如果将来做成「每次换场景都新建 `Assets`」
就会变成明显卡顿。**建议**：`Assets` 作为 `OnceLock` 或显式复用，别每次重建。

### L23. 贴图加载路径按 `PATH` 前缀精确找，失败后回退全扫，最多开 5 次容器

`ui_layout.rs:396-403`（`load_resource`）。逻辑正确，但 `assets.rs:79` 的
`load_texture_from_pak` 失败后 `ui_layout.rs:399` 立刻 `.or_else(...)` 再扫 5 个，
最坏情况一次加载开 6 次同一个 `.pak`。**建议**：`Assets` 缓存已打开的 `HubArchive`
（现在 `assets_source.rs:65` 每次 `open_default` 都新开，无缓存）。**低优先**。

### L24. `--hide` 参数解析用 `zip(skip(1))`，重复键或末尾缺值会静默吃掉

`main.rs:48-53`：
```rust
let hide: Vec<String> = args.iter()
    .zip(args.iter().skip(1))
    .filter(|(a, _)| a.as_str() == "--hide")
    .map(|(_, key)| key.clone())
    .collect();
```
`--hide` 出现在最后一个参数时，`skip(1)` 少一个元素，这个 `--hide` 会被**静默丢弃**。
没有报错。**待确认**：实际用起来影响很小（`--hide` 总是后跟 KEY），
但 `Cli::parse` 化时顺手加上「缺值报错」即可。

### L25. `docs/14-模块职责边界.md` 有两处与现状不符

> ✅ **审计期间已被并发修复**（「`apps/` 为空」与 `Surf` 都已改）。
> **但请注意**：`docs/14:46`、`:50` 现在写的是 `fmt_hub::read_all(&arch, "ga_base.tbl")` ——
> 这个自由函数**仍不存在**（真实是 `HubArchive::read_all` 方法，`archive.rs:216`）。
> **这条可能没改干净，建议复查。**

**证据**（`e4e744f` 时）：
- `docs/14:97`：「`apps/` 为空，还没到那一步」——**实际 `apps/desktop/src/` 有 6 个文件、2894 行**
- `docs/14:54-55`：
  ```rust
  let surface = fmt_image::Surf::decode(&fmt_hub::read_all(&arch, tex_name)?)?;
  let rect = surface.header;
  ```
  实测 `fmt_image::Surf` **不存在**（真实是 `fmt_image::Surface`，
  `fmt-image/src/lib.rs:105`），`fmt_hub::read_all` 这个**自由函数也不存在**
  （真实是 `HubArchive::read_all` 方法，`archive.rs:216`）。
  照这段抄代码会直接编译不过。

**建议**：`docs/14:97` 改成「已存在，见 `apps/desktop/src/`」；
`docs/14:54-55` 改成真实 API。

### L26. `docs/23` 的两处事实偏差（这份文档是「可维护性」的权威，偏差影响最大）

> ✅ **审计期间已被并发修复**（`docs/23:131` 已改为 933 行，`docs/23:46-52` 已把
> `fmt-tbl → fmt-hub` 明确标注为 dev-dependency）。记录保留。

**证据**（`e4e744f` 时）：

- `docs/23:129`：`main.rs` **~1050 行** —— 实测 933 行
- `docs/23:50`：「`fmt-tbl → fmt-hub`」—— 实测是 **dev-dependency**
  （`crates/fmt-tbl/Cargo.toml:13-15`，只在 `[dev-dependencies]` 里），
  正常依赖是**零**（`Cargo.toml:9-10` 写明「零外部依赖」）。这条把方向说反了，
  会误导人以为格式层之间有正常依赖。

> 已核对**没有**问题的部分：`docs/23:15-38` 的目录树是准确的，
> 包含 `assets_source.rs`（L24），与实测 6 个文件一致。

### L27. `crates/rt-gfx` 可缩放窗口但渲染不缩放，画面会按左上角偏移

`window.rs:164`：`.with_resizable(true)`；`window.rs:208-213` 收到 `Resized` 就
`renderer.resize(…)`。但 `renderer.rs:541-549` 的 `resize` 只改 `config` 与
`globals.screen`，坐标仍按 640×480 的屏幕像素直接映射（`renderer.rs:676-677` 的
着色器 `pos / screen * 2 - 1`）。所以把窗口拉大后，内容会贴着左上角、
不再居中也不放大。**这是功能缺口不是 bug**（`docs/17` 可能有规划），
但既然窗口是可缩放的，用户一定会遇到。**待确认**：是否需要「按整数倍缩放 + 黑边」。

---

## 四、建议的重构顺序（按「收益 / 风险」比，不按文件名）

排序依据：**收益**（解掉多少后续工作的阻塞）× **风险**（改动面 × 有无回归网）。

| # | 动作 | 收益 | 风险 | 依据 | 状态 |
|---|---|---|---|---|---|
| **1** | **删死代码 + 修文档错字** | 立竿见影、零行为变化；clippy 少 3 条 | **零** | M11 / L25 | 🟡 M15/M18/L25/L26 已被并发修掉，**只剩 `ready` + `assets_source` 的 5 项** |
| **2** | **拆 `main.rs` → `cli.rs` + `modes/`** | 后续每加一个模式省 ~100 行；`--dump-window` 与 help 自动同步 | **低**（纯搬运） | H1 / M13 / M14 |
| **3** | **抽 3 处重复：`run_app`、`load_ui`、`Header::x1/y1`** | 消除「改一处漏一处」的隐患 | **低**（行为不变） | M10 |
| **4** | **把 6 处 `HubArchive::open` 收敛到 `Assets`** | **这才是 mod 覆盖层真正的前提**；也是把 H2 的坑填上 | **中**（动 UI 三层链路，有 10/10 验收网兜底） | H2 / L21 |
| **5** | **窗口表去重（Rust → 工具读同一份）** | 改一个矩形不再要改 3 处 | **低**（只动工具与文档） | H3 / M7 |
| **6** | **数据根路径优先级链 + Python 侧统一读 `GA_DAT_DIR`** | mod 双根的前提；顺带修 6 处硬编码 | **低**（默认值不变） | H4 |
| **7** | **`GameMode` 窗口表结构化（可注入，默认值不变）** | 为「逆向出真实规则」和「mod 改 HUD」同时留口 | **中**（要严格只做「结构上可注入」，**不要**现在去填猜测值） | H5 |
| **8** | **`SpeakerNames` trait 化（占位实现保留）** | 解出人名表后零返工 | **低** | H6 |
| **9** | **Python 工具抽 `tools/_ga.py` 并修 `parse_int`** | 6 处 IPF + 4 处 parse_int + 1 处哈希收敛 | **低**（工具不进构建链；`parse_int` 修正属修 bug，单独提交） | M17 / M19 |
| **10** | **补 `warn(missing_docs)` + `forbid(unsafe_code)` 到 4 个底层 crate** | 让 `docs/23` §6.3 的规矩有 lint 兜底 | **低** | M16 |
| **11** | **`TEXTURE_PAKS` 改成枚举/扫描** | 消除「贴图加载不到」的潜在盲区 | **中**（**必须先确认 100–132 容器内容**） | M8 |
| **12** | **拆 `vm.rs:step`（216 行）/ `fmt-tbl::parse`（150 行）** | 可读性 | **高**（`step` 有 318 真实脚本回归，语义极难保证） | M9 |

### 为什么是这个顺序

1. **1–3 是纯收益**：不改变任何运行时行为，`cargo test --offline --workspace`
   （实测 **27 个测试二进制、356 passed / 0 failed**，见下方基线）能逐条验证。
   剩余量已很小：M15/M18/L25/L26 被并发修掉后，第 1 步只剩 `ready` + `assets_source`
   的 5 项，**半小时能做完**；顺手能让 clippy 从 24 条 warning 降到 **19 条左右**。
2. **4 排在第 2 位梯队之首**：它是 H2 的解法，也是**唯一一件「越晚做越贵」的事** ——
   每多写一个直接 `HubArchive::open` 的调用点，将来收敛就多一处。
   `e4e744f` 已经开了头（只覆盖脚本），顺着做完成本最低。
3. **5–6 是「让配置能覆盖」的最小动作**，但都不需要动运行时语义。
4. **7–8 是「为将来留口」**，做了以后逆向结论出来不用返工。
   但**注意**：`GameMode` 的**内容**现在仍是猜测（`adv_text.rs:124-128` 自己说了），
   **只做结构不改值**。
5. **11 有前置条件**（先确认容器内容），**12 收益最低风险最高**，都放最后。

### 回归基线（供重构后对照）

实测于 `e4e744f`，`cargo test --offline --workspace`：

```
27 个测试二进制，356 passed / 0 failed / 3 ignored
（逐包：3 + 27 + 66 + 5 + 58 + 6 + 33 + 15 + 15 + 5 + 7 + 4 + 9 + 3 + 3 + 36 + 45 + 8 + 0 + 1 + 2 + 1 + 1 + 0 + 0 + 2 + 1）
```

`cargo run --offline -p desktop -- --headless --ui`：
```
合计：加载 10 / 10，矩形吻合 10，其中超出 640×480 的 0 个
✅ headless UI 验收通过：10/10 个窗口矩形与 docs/11 §6.2 一致
```

`cargo clippy --offline --workspace --all-targets`：**0 error**，**24 条 warning**
（去重后按文件：`nametable` 1、`scn-parser` 2+2+2、`fmt-tbl` 3+6、`desktop` 4）。
其中 `desktop` 的 4 条**全是死代码**（`ready` / `Assets::dir` / `Assets::contains` /
`Assets::size` / `Assets.dir` 字段），也就是 M11 说的那批——**修完 M11 就少 4 条**。
（实测时还有 `is_ambient` 那条，审计期间已被并发删除，故不计入。）

**任何重构后，上面三个输出必须保持一致。**

---

## 五、明确「没有发现」的项（避免后续重复审计）

为免下一个人以为漏了，把**查过但没有问题**的项目列出来：

| 检查项 | 结论 | 依据 |
|---|---|---|
| 依赖方向倒挂（底 → 上） | **无**。9 个 crate 的 `[dependencies]` 全部单向：`asset-source`(0) → `nametable`(0) → `fmt-hub`(asset-source, nametable) → `fmt-tbl`(0) → `fmt-image`(0) → `scn-parser`(0) → `fmt-font`(ab_glyph) → `rt-vm`(scn-parser) → `rt-gfx`(fmt-image, wgpu, winit) → `desktop`(全部) | 逐个读 `crates/*/Cargo.toml` |
| 底层 crate 反向依赖 apps | **无** | 同上 |
| `unsafe` 代码 | **无**（5 个 crate 有 `forbid`，其余 4 个也没写 `unsafe`） | 全仓 grep `unsafe` 无实现处 |
| T32 头被多处重复解析 | **无**，只 `fmt-image/src/header.rs:153` 一处；UI 层确实只读 `Header` | 与 `docs/14` §2 的规矩一致 |
| `filehash` / `iidx_hash` 混用 | **无**，两者用途分明（前者小写化、后者不），各自单点 | `nametable/src/lib.rs:31` vs `fmt-tbl/src/lib.rs:79` |
| 测试覆盖 | **健康**。27 个测试二进制、356 个测试；有真实数据回归（`tests/real_data.rs` × 4 个 crate） | 实测 `cargo test --offline --workspace` |
| 模块文档覆盖率 | **高**。抽查 12 个 `lib.rs` / 主要模块，全部有模块级文档、且带 `docs/` 编号指引 | 逐个读 |

---

## 六、一句话结论

**结构性风险只有一个，就是 `main.rs`；而 mod 的真正堵点是 H2（6 处绕过 `AssetSource`）。**
其余 20 来条都是「配置没外置」「文档已漂移」「工具里复制粘贴」这类低风险清理，
可以随手做、也可以攒着做。
**建议第一步**：做 §四 的 **1 + 2**（清掉剩余死代码 / 拆 `main.rs`），
这两步合计约半天、零行为风险、有 27 个测试二进制兜底。
**第二步**立刻跟进 **4**（把 6 处 `HubArchive::open` 收敛到 `Assets`）——
那是这个项目「将来做 mod 会不会卡住」的唯一硬阻塞点。

**不要做的事**：现在就去填 `GameMode` 的窗口表或解 `SpeakerNames`
（`adv_text.rs:124-128` 已注明是猜测）—— 只把结构留好，值等逆向结论。
也不要动 `rt-vm::step`：它有 318 个真实脚本的回归，收益不抵风险。
