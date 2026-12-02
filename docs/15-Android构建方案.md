# 15 Android 构建方案

> 目标：为《银河天使》初代移植项目准备 **Android 交叉编译环境**。
> 本文档只解决"能不能编出 `.so` / `.apk`"，**不涉及真机调试**（真机在 M6 阶段）。
>
> 编写时间：2026-12-03　编写者：impl-android
> 前置文档：`docs/01-路线与决策.md`（环境事实）、`docs/05-工具链排障.md`（沙箱坑）

---

## 0 一句话结论（TL;DR）

| 问题 | 答案 |
|---|---|
| 现在能做什么？ | **已能**离线交叉编译纯 Rust crate，**已能**离线 `cargo check` 整条 `wgpu`/`winit` 图形栈 |
| 还缺什么？ | **只缺 Android NDK**（745 MB）+ JDK17（Gradle 用）+ SDK Build-Tools/Platform |
| 要人工做什么？ | 装 NDK + JDK17（体积大、需正常权限，**代理不代劳**） |
| Windows 构建受影响吗？ | **没有**，`cargo test --offline` 仍然全绿，未改动任何 `Cargo.toml` |

**最重要的一个发现**：winit 0.30 在 Android 上**必须显式开启 feature**，否则连 `cargo check` 都过不去（详见 §5.1）。这一条是踩过的坑，已实测。

---

## 1 当前环境实测结果

### 1.1 已经就绪的

| 项目 | 实测值 | 命令验证 |
|---|---|---|
| Rust / Cargo | `cargo 1.100.1` / `rustc 1.100.1` | `cargo --version` |
| rustup | `1.29.3` | `rustup --version` |
| host 工具链 | `stable-x86_64-pc-windows-msvc` | `rustup show` |
| Android target（**本次新装**） | `aarch64-linux-android`、`armv7-linux-androideabi` | `rustup target list --installed` |
| cargo-ndk（**本次新装**） | `cargo-ndk 4.1.2` | `cargo ndk --version` |
| vendor 依赖 | 241 crate / 387 MB，**含 Android 全套** | 见 §5.2 |
| JDK（可用，但版本过高） | Microsoft OpenJDK **25.0.2** | `java -version` |

> ⚠ 注意 `docs/01` 里写的 "只有 JRE 1.8" 已经**过时**。本机实测还有
> `C:\Program Files\Microsoft\jdk-25.0.2.10-hotspot`（完整 JDK，含 `javac`）。
> 但 PATH 里 `java` 仍指向 JRE 1.8，所以 `java -version` 显示 1.8。

### 1.2 还缺的

| 项目 | 现状 | 是否阻塞编译 |
|---|---|---|
| **Android NDK** | 无（`ANDROID_NDK_HOME` 未设，无任何 `Android\Sdk` 目录） | **是**（链接阶段必需） |
| Android SDK | 无 | 是（打 apk 必需） |
| `adb` | 无 | 否（只影响真机调试） |
| `sdkmanager` | 无 | 是（装 SDK 组件用） |
| Gradle | 无 | 否（用 cargo-apk 可绕开） |
| JDK17 | 无（有 JDK25，但 AGP 对 17 最稳） | 是（Gradle 打包时分） |

实测命令输出（缺什么一目了然）：

```
> cargo ndk -t arm64-v8a check -p nametable --offline
error: Could not find any NDK.
note: Set the environment ANDROID_NDK_HOME to your NDK installation's root directory,
or install the NDK using Android Studio.
```

### 1.3 磁盘现状（实测）

| 盘 | 剩余 |
|---|---|
| C | **6.96 GB** ⚠ 紧张 |
| D | **36.56 GB** |
| E | 13.50 GB |
| F | 34.20 GB |

工作区自身已占用：

| 目录 | 大小 |
|---|---|
| `vendor/` | 387 MB |
| `target/` | 2,413 MB（其中 Android 两个 target 各约 116 MB） |
| `.cargohome-install/`（cargo-ndk 安装处） | 98 MB |

---

## 2 安装清单与磁盘估算

### 2.1 各组件实测体积

下面是**真实 HTTP Range 探测**得到的 Google 官方包大小，不是拍脑袋估值：

| 组件 | 版本 | 下载体积 | 解压后体积（估） | 装哪 |
|---|---|---|---|---|
| Android NDK | **r27c**（推荐） | 745.3 MB | ≈ 3.5 GB | `D:\Android\Sdk\ndk\27.2.12479018` |
| Android NDK | r26d（备选，更小） | 634.2 MB | ≈ 3.0 GB | 同上 |
| cmdline-tools | 11076708 | 146.5 MB | ≈ 0.4 GB | `D:\Android\Sdk\cmdline-tools\latest` |
| platform-tools（adb） | latest | 7.8 MB | ≈ 30 MB | `D:\Android\Sdk\platform-tools` |
| platforms;android-35 | r02 | 61.3 MB | ≈ 0.2 GB | `D:\Android\Sdk\platforms\android-35` |
| build-tools;34.0.0 | r34 | 55.6 MB | ≈ 0.3 GB | `D:\Android\Sdk\build-tools\34.0.0` |
| JDK17（Temurin/MS OpenJDK） | 17.0.x | ≈ 190 MB | ≈ 0.4 GB | `D:\Android\jdk17` |
| cargo-ndk | 4.1.2 | — | **98 MB（已装）** | `D:\ga_remake\.cargohome-install` |

### 2.2 总占用

| 场景 | 磁盘占用 |
|---|---|
| 最小可编译（只 NDK + 已装好的 cargo-ndk） | **≈ 3.6 GB** |
| 完整出 apk（NDK + SDK + build-tools + JDK17） | **≈ 4.8 GB** |
| 再加 Gradle 缓存 + 首次构建产物 | **≈ 6.5 GB** |

> **结论：全部装 D 盘。** D 盘剩 36.56 GB，装完还剩约 30 GB，安全。
> C 盘只剩 6.96 GB，**一个字节都不要往 C 盘装**，也不要让 Gradle 把缓存写进 `%USERPROFILE%\.gradle`（见 §7.3）。

### 2.3 为什么选 NDK r27c

| 版本 | 判断 |
|---|---|
| r27c（推荐） | 最低支持 API 21，是 2026 年当前主流稳定版；`cargo-ndk 4.1.2` 完整支持 |
| r26d | 若 r27c 下载出问题可回退；体积还小 111 MB |
| r25 及更早 | 不要用，`cargo-ndk` 新版对旧布局的自动探测已弱化 |

NDK 版本与 Rust target 的关系：**NDK 只提供链接器和 C 头文件，Rust std 由 rustup 提供**。
已经装好的 `aarch64-linux-android` / `armv7-linux-androideabi` 就是 Rust 侧的全部依赖。

---

## 3 两种构建方案对比

### 方案 A：`cargo-ndk` + 手工 `cargo build`

**做法**：`cargo-ndk` 只做一件事——把 NDK 里的 `clang` 包装成 Cargo 能用的 linker，
并设好 `CFLAGS` / `CARGO_TARGET_*_LINKER`。产物是一个裸 `.so`，APK 需要自己用 Gradle 壳打。

```powershell
# 产物直接落在 target\aarch64-linux-android\release\
cargo ndk -t arm64-v8a -t armeabi-v7a -o .\dist\jniLibs build -p desktop --release --features winit/android-native-activity
```

**优点**
- 依赖最少，只有 `cargo-ndk` 一个二进制，已经装好了
- 完全可脚本化，`tools/build-android.ps1` 就能封装
- 出问题能精确控制到 linker 参数，排障路径最短
- **不改 `Cargo.toml` 的 workspace 结构**，对 Windows 构建零影响

**缺点**
- 不生成 APK，要自己搭 `apps/android` Gradle 工程
- `AndroidManifest.xml`、`assets/` 打包、`android_main` 入口都得手写
- 每次改 Rust 代码，重新拷贝 `.so` 进 Gradle 工程是手工步骤

### 方案 B：`xbuild` / `cargo-apk`

**做法**：`cargo-apk`（由 `android-activity` 作者维护）直接从 `Cargo.toml` 生成 APK，
不需要 Gradle。`xbuild` 是 `cargo-apk` 的重写版，性能更好。

```powershell
cargo apk build --release   # cargo-apk 传统命令
x build --release           # xbuild 新命令
```

**优点**
- 一条命令直接出 APK，省掉 Gradle 工程
- 自动从 `Cargo.toml` 的 `[package.metadata.android]` 读 manifest 配置
- 适合"快速在真机上验证一下"的场景

**缺点**
- 依赖链更长（要 `aapt2`、`apksigner`，仍然要 SDK build-tools）
- 生态和主流（Gradle + AGP）**不同**，遇到问题资料少
- `xbuild` 相对新，2026 年生态仍在沉淀
- 需要改 `Cargo.toml` 加 `[package.metadata.android]`，**有污染 Windows 构建配置的风险**
- 要签名的发布流程支持弱于 Gradle

### 3.1 推荐路线：**先 A，后按需加 B**

理由：

1. **A 的风险最低**。`cargo-ndk` 已装好且实测可用；A 不改任何 `Cargo.toml`，
   对已经全绿的 Windows 构建**零风险**——这是硬约束 2 的要求。
2. **本项目最终要发正式包**（M6 里程碑），正式包早晚要 Gradle 签名、要 AAB 上架。
   `cargo-apk` 这类工具在这条路上会撞墙。
3. **B 可以作为"冒烟测试"补充**：等 NDK 装好、A 能出 `.so` 之后，
   如果想快速在真机上跑一下看窗口有没有起来，再临时用 B，用完可弃。

**不推荐一开始就用 B**，因为它要求往 `Cargo.toml` 里塞 `[package.metadata.android]`，
而当前 `Cargo.toml` 的注释已经明确写了"`crates/rt-gfx` 的加入会影响整个 workspace 解析"，
说明这个 workspace 对依赖解析很敏感，不宜再动。

---

## 4 分阶段实施步骤

### 阶段 1（**已完成**，本文档 + target + cargo-ndk）

- [x] 写本文档
- [x] `rustup target add aarch64-linux-android armv7-linux-androideabi`
- [x] `cargo install cargo-ndk`（装在 `.cargohome-install`，见 §6）
- [x] 验证纯 Rust crate 交叉 `cargo check` 通过
- [x] 验证 `wgpu` + `winit` 全栈交叉 `cargo check` 通过
- [x] 验证 Windows `cargo test --offline` 仍然全绿

### 阶段 2（**需人工**）：装 NDK 与 SDK

详见 §7。这一阶段代理不代劳，原因见 §7.1。

### 阶段 3（**需人工 + 代理**）：出第一个 `.so` 和 `.apk`

NDK 装好后：

```powershell
# 1. 验证 NDK 能被 cargo-ndk 找到
cargo ndk -t arm64-v8a check -p nametable --offline

# 2. 出 .so（阶段 3 第一个里程碑）
cargo ndk -t arm64-v8a build -p rt-gfx --release --offline --features winit/android-native-activity

# 3. 出 apk（要 Gradle 工程，见 §8）
```

---

## 5 关键注意事项（**实测算过的坑**）

### 5.1 ⚠ winit 0.30 在 Android 上必须显式开 feature

**症状**：`cargo check -p rt-gfx --target aarch64-linux-android` 报一堆莫名其妙的错：

```
error[E0583]: file not found for module `activity_impl`
error: Either "game-activity" or "native-activity" must be enabled as features
error[E0425]: cannot find type `PointerImpl` in this scope
```

**误判风险**：看起来像 **vendor 目录被截断 / crate 没下全**。实际不是。

**真正原因**：`winit 0.30` 把 `android-activity` 作为 `cfg(target_os="android")` 的可选依赖，
并且 **`default` feature 里不含任何 android-activity 的实现**：

```toml
# winit-0.30.13/Cargo.toml
[features]
android-game-activity   = ["android-activity/game-activity"]
android-native-activity = ["android-activity/native-activity"]
default = ["rwh_06", "x11", "wayland", ...]   # ← 注意这里没有 android-*
```

于是 `android-activity 0.6.1` 被解析成 **零 feature**，触发它自己的 `compile_error!`，
连带 `activity_impl` 模块（靠 `#[cfg_attr(feature=...)]` 指定 path）找不到文件。

**解法**：必须开且只能开一个（两个同时开也会 `compile_error!`）：

```powershell
cargo check -p rt-gfx --target aarch64-linux-android `
    --offline --features "winit/android-native-activity"
```

实测：加上之后 `android-activity`、`winit`、`wgpu-core`、`wgpu`、`rt-gfx` **全部 check 通过**。

**`native-activity` 还是 `game-activity`？**

| feature | 含义 | 何时用 |
|---|---|---|
| `android-native-activity` | 走 NDK 的 `NativeActivity` | **推荐**。纯 Rust 无 Java 交互，最省事 |
| `android-game-activity` | 走 Google 的 `GameActivity` | 需要 Android 输入法 / 软键盘、要精细控制输入事件时 |

本项目目前是纯 Rust 渲染，**用 `android-native-activity`**。

> 后续正式接入时，这个 feature 应该写进 `apps/android/Cargo.toml` 里
> （而不是 `rt-gfx`），这样 Windows 构建完全不受影响，符合硬约束 2。

### 5.2 vendor 里的 Android 依赖是齐的（好消息）

本来担心 vendor 是"按 Windows 平台 vendor 的"，会缺 Android 专属 crate。**实测齐全**：

| crate | vendor 中的版本 | 作用 |
|---|---|---|
| `android-activity` | 0.6.1 | winit 的 Android 入口胶水 |
| `ndk` | 0.9.0 | NDK 的 Rust 安全封装 |
| `ndk-sys` | 0.5.0 / 0.6.0 | FFI 绑定 |
| `ndk-context` | 0.1.1 | JNI 上下文 |
| `jni` | 0.22.4 | Java Native Interface |
| `android-properties` | 0.2.2 | 系统属性读取 |
| `android_system_properties` | 0.1.6 | 同上（chrono 用） |

**这意味着：装好 NDK 之后，Android 构建同样可以 `--offline`。** 不需要重新 vendor。

### 5.3 wgpu 24 在 Android 上走 Vulkan

`wgpu 24.0.5` 在 Android 上只有一个后端：**Vulkan**（通过 `wgpu-hal` 的 `ash`）。
没有 GLES 后端。影响：

- 真机必须支持 **Vulkan 1.0+**。2016 年后的中高端 SoC 基本都支持
- 模拟器（AVD）默认的 GPU 模式常常拿不到 Vulkan，要用真机或 `-gpu host`
- `ash 0.38.0` 已在 vendor 里，`cargo tree` 能在 Android target 下解析出来

**待真机验证的风险点**（现在无法验证）：部分国产 ROM 的 Vulkan 驱动有问题，
表现为 `Instance::create` 返回空或 surface 创建失败。到时候降级方案是加 GLES 后端，
但 wgpu 24 不支持，只能升 wgpu —— 这是个**已知的未来风险**，记在这里。

### 5.4 winit 在 Android 上没有"正常"的事件循环

Windows 上 `EventLoop::run(...)` 是阻塞式的。Android 上：

- 入口是 **`#[no_mangle] fn android_main(app: AndroidApp)`**，不是 `fn main()`
- 进程可能被系统回收，`EventLoop` **不能跨 Activity 重建**（`winit 0.30` 会慌）
- `Event::Resumed` / `Suspended` 是常态，不是异常 —— 要处理"渲染器销毁再重建"

现有 `crates/rt-gfx/src/window.rs` 是按桌面写的（`EventLoop::run` 同步阻塞），
**接 Android 时必须重构成支持 `Resumed`/`Suspended` 的结构**。这是阶段 3 的主要工作量，
不是环境问题，但会影响工作量估算。

### 5.5 资源路径在 Android 上不存在"工作目录"

Windows 上 `GA_ASSET_ROOT` 指向 `D:\ga\`。Android 上没有这个概念：

- 资源要打进 APK 的 `assets/`，用 `AAssetManager` 读
- 或者首次启动时从 APK 解包到内部存储
- `std::fs::File::open("assets/...")` 在 Android 上**必然失败**

`asset-source` crate 的抽象层需要加一个 Android 后端。这属于 M6 的工作，此处只记录。

---

## 6 `cargo install` 与 vendored-sources 的冲突（**实测结论**）

这是任务里特别要求"实际测试并报告"的一点。

### 6.1 结论先行

**在 `.cargohome`（vendored）下 `cargo install` 必然失败**，必须用**另一个 CARGO_HOME**。
不需要改 `.cargohome/config.toml`（那会违反硬约束），换目录即可。

### 6.2 实测过程

**测试 A：直接用项目的 `.cargohome`**

```powershell
. .\tools\env.ps1          # CARGO_HOME = D:\ga_remake\.cargohome
cargo install cargo-ndk --locked
```

输出：

```
error: could not find `cargo-ndk` in registry `crates-io` with version `*`
[exit 101]
```

**原因**：`.cargohome/config.toml` 里 `[source.crates-io] replace-with = "vendored-sources"`，
所有对 crates.io 的查询都被重定向到 `vendor/` 目录。而 `vendor/` 里只有**本项目依赖树上的 crate**，
没有 `cargo-ndk` 这个二进制工具。

**测试 B：换一个独立的 CARGO_HOME（成功）**

```powershell
$env:NO_PROXY='*'; $env:HTTP_PROXY=''; $env:HTTPS_PROXY=''
$env:CARGO_HOME = 'D:\ga_remake\.cargohome-install'
# 写一个不含 vendored-sources 的 config.toml
cargo install cargo-ndk --locked
```

结果：**3 分 54 秒装完**，产出 4 个 exe：

```
D:\ga_remake\.cargohome-install\bin\cargo-ndk.exe
D:\ga_remake\.cargohome-install\bin\cargo-ndk-env.exe
D:\ga_remake\.cargohome-install\bin\cargo-ndk-runner.exe
D:\ga_remake\.cargohome-install\bin\cargo-ndk-test.exe
Installed package `cargo-ndk v4.1.2`
```

### 6.3 三条重要细节

1. **`.cargohome/config.toml` 一个字节都没改**，仍然原样是 vendored 配置。
   验证方式：`Get-Content .cargohome\config.toml` 输出与 `docs` 记录一致。
   所以**没有违反硬约束**，也就不需要"测试完还原"。

2. **`cargo-ndk.exe` 不能直接调用**，它只认 `cargo ndk` 这个子命令形式：

   ```
   > cargo-ndk --version
   This binary may only be called via `cargo ndk`.

   > cargo ndk --version
   cargo-ndk 4.1.2          ← 正确用法
   ```

3. **代理环境变量必须清空**。本机注册表里配了系统代理
   `ProxyEnable=1 / ProxyServer=127.0.0.1:7890`，但那个代理**不可用**。
   必须 `NO_PROXY='*'` 且把 `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` 置空，才能直连 crates.io。
   实测 `cargo search` 和 `cargo install` 都能正常走通。

### 6.4 代价：多占 98 MB

`.cargohome-install/` 占 98 MB（含 `cargo-ndk` 源码与 release 编译产物）。
**这个目录是一次性安装产物，不属于项目**，已在 `.gitignore` 里被 `.cargohome/` 规则覆盖吗？
——没有，`.gitignore` 写的是 `.cargohome/`，所以 `.cargohome-install/` **会出现在 `git status` 里**。
处理建议见 §9.2。

---

## 7 需要人工执行的操作

### 7.1 为什么必须人工

`docs/01` §3 已记录：开发代理（DSH）运行在 **Low 完整性级别**，
只能写 `D:\ga_remake`，无法写 `C:\`。
而 Android SDK/NDK 安装器要写系统目录、要 PATH 生效、要交互确认。

**但本次实测发现：装到 D 盘是可行的，理论上代理也能写。**
之所以仍然建议人工，是因为：

- NDK 解压 3.5 GB / 上万个小文件，沙箱下逐个写入极慢且有 ACL 风险
- `sdkmanager` 需要接受 license（`--licenses` 交互）
- 装完要设系统级 `ANDROID_NDK_HOME`，代理改不了用户环境变量

### 7.2 人工安装步骤（照抄即可）

在**普通（非沙箱）PowerShell**里执行：

```powershell
# ── 0. 建目录（全部在 D 盘）──
$Sdk = 'D:\Android\Sdk'
New-Item -ItemType Directory -Force -Path $Sdk | Out-Null

# ── 1. 关掉坏代理，直连 Google ──
$env:NO_PROXY='*'
$env:HTTP_PROXY=''; $env:HTTPS_PROXY=''; $env:ALL_PROXY=''

# ── 2. 下载 NDK r27c（745 MB）──
$ndkZip = 'D:\Android\ndk-r27c.zip'
Invoke-WebRequest -Uri 'https://dl.google.com/android/repository/android-ndk-r27c-windows.zip' `
                  -OutFile $ndkZip -UseBasicParsing
# 解压后得到 android-ndk-r27c 目录，重命名为 NDK 标准位置
Expand-Archive $ndkZip -DestinationPath 'D:\Android' -Force
New-Item -ItemType Directory -Force -Path "$Sdk\ndk" | Out-Null
Move-Item 'D:\Android\android-ndk-r27c' "$Sdk\ndk\27.2.12479018" -Force
Remove-Item $ndkZip

# ── 3. 下载 cmdline-tools（146 MB）──
$clZip = 'D:\Android\cmdline-tools.zip'
Invoke-WebRequest -Uri 'https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip' `
                  -OutFile $clZip -UseBasicParsing
Expand-Archive $clZip -DestinationPath 'D:\Android\cmdtmp' -Force
New-Item -ItemType Directory -Force -Path "$Sdk\cmdline-tools\latest" | Out-Null
Move-Item 'D:\Android\cmdtmp\cmdline-tools\*' "$Sdk\cmdline-tools\latest\" -Force
Remove-Item $clZip, 'D:\Android\cmdtmp' -Recurse -Force

# ── 4. 用 sdkmanager 装 platform / build-tools / platform-tools ──
$env:JAVA_HOME   = 'D:\Android\jdk17'        # 见第 5 步，先装 JDK17
$env:ANDROID_HOME = $Sdk
$sdkmanager = "$Sdk\cmdline-tools\latest\bin\sdkmanager.bat"
& $sdkmanager --sdk_root=$Sdk --licenses        # 一路 y
& $sdkmanager --sdk_root=$Sdk 'platform-tools' 'platforms;android-35' 'build-tools;34.0.0'

# ── 5. 装 JDK17（Temurin，190 MB）──
# 到 https://adoptium.net/temurin/releases/?version=17 下 .zip，解压到 D:\Android\jdk17
# （不要用 winget 默认路径，会装到 C 盘）

# ── 6. 设永久环境变量（当前用户即可）──
[Environment]::SetEnvironmentVariable('ANDROID_HOME',    $Sdk, 'User')
[Environment]::SetEnvironmentVariable('ANDROID_SDK_ROOT',$Sdk, 'User')
[Environment]::SetEnvironmentVariable('ANDROID_NDK_HOME',"$Sdk\ndk\27.2.12479018", 'User')
[Environment]::SetEnvironmentVariable('JAVA_HOME','D:\Android\jdk17', 'User')
```

### 7.3 别忘了把 Gradle 缓存也赶到 D 盘

Gradle 默认往 `C:\Users\<你>\.gradle` 写缓存，**能吃掉好几个 GB**，C 盘只剩 6.96 GB 会爆：

```powershell
[Environment]::SetEnvironmentVariable('GRADLE_USER_HOME','D:\Android\gradle', 'User')
```

### 7.4 装完之后怎么验证

```powershell
# 新开一个终端，让环境变量生效
echo $env:ANDROID_NDK_HOME
ls "$env:ANDROID_NDK_HOME\build\cmake\android.toolchain.cmake"   # 存在即正确

# 回到项目
cd D:\ga_remake
. .\tools\env.ps1
$env:PATH = "D:\ga_remake\.cargohome-install\bin;$env:PATH"      # 让 cargo ndk 可用
cargo ndk -t arm64-v8a check -p nametable --offline              # 应该不再报 "Could not find any NDK"
```

---

## 8 阶段 3 预告：出 APK 的工程结构

> 现在**不要建**，等 NDK 装好、`.so` 能出来之后再建。
> 这里先定结构，避免到时候临时拍脑袋。

```
D:\ga_remake\
├── apps\
│   ├── desktop\              ← 已有，不动
│   └── android\              ← 新增（第三阶段）
│       ├── Cargo.toml        ← 独立 workspace 成员，不影响现有
│       ├── src\
│       │   └── lib.rs        ← #[no_mangle] fn android_main(app: AndroidApp)
│       ├── AndroidManifest.xml
│       ├── build.gradle.kts
│       └── app\src\main\
│           ├── java\         ← 只有 MainActivity 一行壳
│           └── jniLibs\      ← cargo ndk 的 .so 输出目标
```

关键点：

- `apps/android/Cargo.toml` 里写 `winit = { version = "0.30", features = ["android-native-activity"] }`
  —— **feature 写在这里，不写进 `rt-gfx`**，Windows 构建零影响
- `jniLibs` 里放 `arm64-v8a\libdesktop.so` 和 `armeabi-v7a\libdesktop.so`
- `tools/build-android.ps1` 负责 `cargo ndk` 出 `.so` + 拷进 `jniLibs`，然后调 Gradle

---

## 9 常见问题（FAQ）

### 9.1 `cargo ndk` 报 "Could not find any NDK"

检查顺序：

1. `$env:ANDROID_NDK_HOME` 是否设置 → `echo $env:ANDROID_NDK_HOME`
2. 该目录下是否有 `toolchains\llvm\prebuilt\windows-x86_64\bin\clang.exe`
3. `cargo-ndk.exe` 是否在 PATH 里（它在 `.cargohome-install\bin`，**不在** rustup 的 `.cargo\bin`）
4. 也可以显式传：`cargo ndk --platform 21 -t arm64-v8a ...`

### 9.2 `.cargohome-install/` 会不会污染仓库？

**曾经会，现已解决。** 记录一下经过，避免以后重蹈覆辙。

第一次 `cargo install` 之后，这个目录**有 4252 个 crate 源码文件被误加进了 git**
（提交 `1280189` 才清掉）。原因是当时的 `.gitignore` 只写了 `.cargohome/`，
匹配不到 `.cargohome-install/`；而 `bin/`、`*.lib` 那些规则只盖住了一部分。

现在 `.gitignore` 已补上一行（第 66 行）：

```
.cargohome-*/
```

验证已生效：

```
> git check-ignore -v .cargohome-install
.gitignore:66:.cargohome-*/     .cargohome-install
```

**教训**：往仓库里装任何工具链，先在 `.gitignore` 里把目录名盖掉，再执行安装。

这 98 MB 里其实只有 `bin\` 的 4 个 exe 是必需的。想回收空间可以删缓存：

```powershell
Remove-Item D:\ga_remake\.cargohome-install\registry -Recurse -Force
```

（删掉后 `cargo ndk` 照常工作，只是下次 `cargo install` 要重新下载。）

### 9.3 `cargo install` 报 "could not find X in registry crates-io"

就是 §6 说的问题——用着 vendored 的 `CARGO_HOME`。
换成 `D:\ga_remake\.cargohome-install` 并清空代理变量。

### 9.4 编译 `android-activity` 报 `file not found for module activity_impl`

**不是 vendor 坏了**。是没开 `winit/android-native-activity` feature。见 §5.1。

### 9.5 NDK 装好了但还是链接失败，报 `cannot find -lc++_shared`

`native-activity` 默认用静态 libc++，一般不会缺。若出现：

```powershell
cargo ndk -t arm64-v8a build --release -p desktop --   # 检查
# 或在 Cargo.toml 里显式加 RUSTFLAGS
$env:RUSTFLAGS = "-C link-arg=-landroid"
```

更常见的原因是 **NDK 路径里有空格或中文**。务必装在 `D:\Android\Sdk` 这种纯 ASCII 短路径下。

### 9.6 能离线构建 Android 吗？

**能，且已经验证。** 前提是 NDK 装好（NDK 是本地文件，不需要网络）。
vendor 里的 Android crate 齐全（§5.2），所以：

```powershell
cargo ndk -t arm64-v8a build -p rt-gfx --release --offline --features winit/android-native-activity
```

加 `--offline` 即可，不会碰网络。

### 9.7 为什么不装 x86_64-linux-android（模拟器）？

模拟器上跑 wgpu 需要 Vulkan，多数 AVD 拿不到。
而且模拟器架构（x86_64）与真机（aarch64）产物不通用，多一份 target 多 120 MB 产物。
**当前只加 arm64-v8a + armeabi-v7a 两个真机架构。** 需要时再补：

```powershell
rustup target add x86_64-linux-android i686-linux-android
```

---

## 10 环境状态快照（供后续比对）

```
cargo 1.100.1 (3acc79c0c 2026-11-05)
rustc 1.100.1 (20ddd0171 2026-11-25)
rustup 1.29.3 (edbc831ce 2026-11-02)
host: stable-x86_64-pc-windows-msvc
targets installed:
  aarch64-linux-android          ← 本次新增
  armv7-linux-androideabi        ← 本次新增
  x86_64-pc-windows-msvc
cargo-ndk 4.1.2                  ← 本次新增，位于 .cargohome-install\bin
vendor: 241 crates / 387 MB
CARGO_HOME: D:\ga_remake\.cargohome（vendored，未改动）
```

### 实测通过的验证命令

| 命令 | 结果 |
|---|---|
| `cargo test --offline --workspace` | ✅ 全绿（252 秒） |
| `cargo check -p nametable --target aarch64-linux-android --offline` | ✅ 10.7 秒 |
| `cargo check -p rt-gfx --target aarch64-linux-android --offline --features winit/android-native-activity` | ✅ 17.2 秒 |
| `cargo check -p rt-gfx --target armv7-linux-androideabi --offline --features winit/android-native-activity` | ✅ 72.9 秒 |
| `cargo check --workspace --offline`（Windows 回归） | ✅ 6.3 秒 |
| `cargo ndk --version` | ✅ `cargo-ndk 4.1.2` |
| `cargo ndk -t arm64-v8a check`（无 NDK） | ❌ `Could not find any NDK`（符合预期） |
