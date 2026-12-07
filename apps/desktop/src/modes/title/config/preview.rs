//! `CONFIG` 的三路试听（非阻塞、流式、无容器/无设备时静默降级）。
//!
//! 对应原版三个更新函数里的那三行 `SetVolume(值槽) + PlayWave(0xBB8)`：
//!
//! | 行 | 更新函数 | 试听 wav | 容器 |
//! |---|---|---|---|
//! | BGM | `sub_40D600` | `BGM_A01.wav` | `dat\gadat010.pak+` |
//! | VOICE | `sub_40D690` | `GA101111.wav` | `dat\gadat011.pak+` |
//! | SE | `sub_40D710` | `sea_0108.wav` | `dat\gadat012.pak+` |
//!
//! 三条证据都在 `docs/35` §3.2 的表里（`this+152/148/144` 三个 wave 槽 +
//! `0x40cee8`/`0x40cde8`/`0x40cd4f` 三个加载点），`docs/97` §3.3 的备注列复述了同一件事。
//!
//! # 为什么不能同步播
//!
//! `waveOutOpen` 在没有声卡的机器上会阻塞几百毫秒（`audio::player` 的文档记了实测）。
//! 设置界面里点一下音量档就卡半秒，滑杆会「跳」。所以与
//! [`crate::audio::sys_sfx`] 同一套做法：**一路声音一个后台线程 + 一个停止标志**，
//! `play()` 只是 `spawn` 就返回。
//!
//! # 三路各自一个槽，还是一个槽？
//!
//! 原版三行各有**自己的** wave 槽（`this+152/148/144`），所以「BGM 还在响时点 SE」
//! 是两个声音叠加。但拖动同一行时是「停前音再播新的」（`sub_40D690/40D710` 的注释
//! 明说「未静音时**停前音**并播放试听」）。本模块按**行**分三个槽：
//! 同行重播先停旧的，跨行互不打断 —— 这与原版三个 wave 槽的行为一致。
//!
//! # 失败的表现
//!
//! 无声，**不 panic、不返回 Err 给渲染路径**：没有声卡 / 容器缺失的机器
//! 仍然要能改设置。失败原因进 [`ConfigPreviewAudio::diagnostics`]，由需要的人去打。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::audio::library::Library;
use crate::audio::{gain, play_with_stop, PlayRequest};

/// 一次试听要播哪个 wav、用什么增益。
///
/// `gain` 就是 `docs/97` §3.3 值表里那个**原值**（`700` / `3050` …），
/// 原版 `SetVolume` 直接吃它，不做归一化（`docs/35` §3.6 的脚注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PreviewKind {
    /// BGM 行（`+0x14`）：`BGM_A01.wav`。
    Bgm {
        /// 该档的增益值（`docs/97` §3.3 的 `0x4D3A60` 表）。
        gain: i32,
    },
    /// VOICE 行（`+0x1C`）：`GA101111.wav`。
    Voice {
        /// 该档的增益值（`0x4D3A90` 表）。
        gain: i32,
    },
    /// SE 行（`+0x24`）：`sea_0108.wav`。
    Se {
        /// 该档的增益值（`0x4D3AC0` 表）。
        gain: i32,
    },
}

impl PreviewKind {
    /// 三路资源名 —— **这张表是唯一写死文件名的地方**。
    ///
    /// 来源：`config.tbl` 的 `SOUND` 段（`docs/35` §3.2：`BGM -> BGM_A01.wav`、
    /// `VOICE -> GA101111.wav`、`SE -> sea_0108.wav`，各自的 `PATH` 前缀指向
    /// `gadat010/011/012.pak`）。将来接线读表时，把这三个常量换成查表即可 ——
    /// 调用方不需要改。
    pub(crate) const fn file_name(self) -> &'static str {
        match self {
            Self::Bgm { .. } => "BGM_A01.wav",
            Self::Voice { .. } => "GA101111.wav",
            Self::Se { .. } => "sea_0108.wav",
        }
    }

    /// 该档的增益值。
    pub(crate) const fn gain(self) -> i32 {
        match self {
            Self::Bgm { gain } | Self::Voice { gain } | Self::Se { gain } => gain,
        }
    }

    /// 哪一行（决定用哪个播放槽）。
    pub(crate) const fn row(self) -> PreviewRow {
        match self {
            Self::Bgm { .. } => PreviewRow::Bgm,
            Self::Voice { .. } => PreviewRow::Voice,
            Self::Se { .. } => PreviewRow::Se,
        }
    }

    /// 播放请求：只有 BGM 行循环 + 3000 ms 淡入（原版 `PlayWave(值槽, 1, 0xBB8)`），
    /// BGM 停止走 500 ms 淡出（`SetFadeOut(..., 0x1F4)`）；VOICE / SE 只播一次，停止走 100 ms 淡出。
    pub(crate) fn request(self) -> PlayRequest {
        let is_bgm = matches!(self, Self::Bgm { .. });
        PlayRequest {
            key: asset_source::AssetKey::path(self.file_name()),
            gain: self.gain(),
            fade_in_ms: gain::DEFAULT_FADE_IN_MS,
            looping: is_bgm,
            max_secs: None,
            fade_out_ms: if is_bgm {
                crate::audio::CONFIG_STOP_FADE_OUT_MS
            } else {
                crate::audio::STOP_FADE_OUT_MS
            },
        }
    }
}

/// 三个播放槽的身份（下标 0/1/2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PreviewRow {
    /// BGM 行。
    Bgm,
    /// VOICE 行。
    Voice,
    /// SE 行。
    Se,
}

impl PreviewRow {
    /// 槽下标。
    const fn index(self) -> usize {
        match self {
            Self::Bgm => 0,
            Self::Voice => 1,
            Self::Se => 2,
        }
    }

    /// 槽下标（测试用：`index` 是私有实现细节，但「三路不同槽」是要断言的语义）。
    #[cfg(test)]
    pub(crate) const fn index_for_test(self) -> usize {
        self.index()
    }
}

/// 一路试听（一个线程 + 一个停止标志）。
///
/// 与 `audio::sys_sfx::SysSfxChannel` 同形，但**刻意不复用那个类型**：
/// 那个是「三路系统音效」的槽，语义是 `se_id`；这里是「三个设置行的试听」，
/// 语义是「行」。共用一个类型会让两边的 `restart` 语义互相牵制。
struct PreviewChannel {
    /// 停止标志（`true` = 请收尾）。
    stop: Arc<AtomicBool>,
    /// 播放线程句柄。
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Default for PreviewChannel {
    fn default() -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            handle: None,
        }
    }
}

impl PreviewChannel {
    /// 停掉上一路并起新的一路。
    ///
    /// 旧线程已经结束就 `join` 回收；还在跑就 `detach`（停止标志已置，
    /// 它会在 ≤ 一个缓冲 + 100 ms 淡出内退出）—— 拖动滑块时不能同步等设备。
    fn restart(&mut self, lib: Arc<Library>, req: PlayRequest) {
        self.request_stop();
        if let Some(h) = self.handle.take() {
            if h.is_finished() {
                let _ = h.join();
            }
        }
        self.stop = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&self.stop);
        self.handle = Some(std::thread::spawn(move || {
            // 播完就好；失败静默（无声卡的机器不该因为调了音量而报错）。
            let _ = play_with_stop(&lib, &req, Some(stop));
        }));
    }

    /// 请求停止（非阻塞）。
    fn request_stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// 停止并等线程收尾（`Drop` 用：这里等换来「关界面不咔」）。
    fn stop(&mut self) {
        self.request_stop();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for PreviewChannel {
    fn drop(&mut self) {
        self.stop();
    }
}

/// 三路试听播放器（`CONFIG` 界面持有一个，关界面时 `Drop` 停播）。
pub(crate) struct ConfigPreviewAudio {
    /// 打开的容器（`None` = 打不开 → 之后每次 `play` 都是空操作）。
    lib: Option<Arc<Library>>,
    /// 三个槽（下标 = [`PreviewRow::index`]）。
    channels: [PreviewChannel; 3],
    /// 请求过多少次播放 / 实际起过多少条线程（诊断用）。
    requested: u64,
    started: u64,
    /// 失败原因（只在诊断时读）。
    failures: Vec<String>,
}

impl ConfigPreviewAudio {
    /// 用默认数据目录打开（正常路径）。
    ///
    /// **不因为失败而返回 `Err`**：返回一个「什么都播不出来」的实例，
    /// 让渲染/输入路径完全不用分支。
    pub(crate) fn open() -> Self {
        Self::open_with(ConfigPreviewAudio::default_library())
    }

    /// 用现成的容器打开（测试 / 复用调用方的 `Library`）。
    pub(crate) fn open_with(lib: Result<Library, String>) -> Self {
        let (lib, failures) = match lib {
            Ok(l) => (Some(Arc::new(l)), Vec::new()),
            Err(e) => (None, vec![format!("设置试听不可用（容器打不开）：{e}")]),
        };
        Self {
            lib,
            channels: std::array::from_fn(|_| PreviewChannel::default()),
            requested: 0,
            started: 0,
            failures,
        }
    }

    /// 默认容器（抽成函数是为了让 `open_with` 能被单测调用）。
    fn default_library() -> Result<Library, String> {
        Library::open_default()
    }

    /// 试听一路。**非阻塞**：起播线程之后立刻返回。
    ///
    /// 返回是否真的起了线程（`false` = 没有容器，静默降级）。
    pub(crate) fn play(&mut self, kind: PreviewKind) -> bool {
        self.requested += 1;
        let Some(lib) = self.lib.as_ref() else {
            return false;
        };
        self.channels[kind.row().index()].restart(Arc::clone(lib), kind.request());
        self.started += 1;
        true
    }

    /// 停止全部试听（不等线程收尾，界面切换时用）。
    pub(crate) fn request_stop_all(&self) {
        for ch in &self.channels {
            ch.request_stop();
        }
    }

    /// 请求过多少次 / 实际起了多少条线程。
    pub(crate) const fn counts(&self) -> (u64, u64) {
        (self.requested, self.started)
    }

    /// 失败原因（容器打不开 …）。
    pub(crate) fn diagnostics(&self) -> &[String] {
        &self.failures
    }

    /// 有没有可用的容器（`false` = 所有 `play` 都是空操作）。
    pub(crate) const fn is_available(&self) -> bool {
        self.lib.is_some()
    }
}

impl Drop for ConfigPreviewAudio {
    fn drop(&mut self) {
        // `channels` 的 `Drop` 会逐个 `stop`；这里不重复（避免两次 stop 语义分叉）。
        self.request_stop_all();
    }
}
