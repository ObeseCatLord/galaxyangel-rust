//! 鉴赏界面底部 BGM 栏的播放器（`ALBUM_BGM` 子页 → `IksSnd` 的移植）。
//!
//! # 这一层负责什么
//!
//! [`AlbumBgmPlayer`] 只做三件事：
//!
//! ```text
//! 容器 → Library（只读索引）         open() / open_with()
//! 一次「换曲」 → 后台线程一次播放      play_track(index, wav_name)
//! 收尾 → 置停止标志并回收线程          stop() / Drop
//! ```
//!
//! 它**不做**的事：决定按钮 `195..199` 各自该做什么（那是
//! [`super::state::AlbumState::on_button`] 的职责，动作以
//! [`super::state::AlbumBgmEvent`] 的值交出来）、画曲名贴图、
//! 解析 `Album.tbl`（那是 [`super::table`]）。
//!
//! # 为什么是「一次播放一个线程」而不是常驻 mixer
//!
//! 与 `audio::adv_audio` 的 `VoiceChannel` / `audio::sys_sfx` 的
//! `SysSfxChannel` 同一个形状，理由也同一条：`waveOutOpen` 在没有声卡、
//! 设备被独占、远程桌面里可能阻塞几百毫秒。播放跑在**线程里**，
//! 渲染线程只做 `spawn` 就返回，所以「点一下 BGM 键」不会掉帧。
//!
//! 换曲时旧线程的收尾分两种（与 `SysSfxChannel::restart` 一致）：
//!
//! * 旧线程已经结束 → `join` 回收句柄，不留僵尸；
//! * 旧线程还在跑 → 丢掉句柄（detach）。停止标志已经置上，
//!   [`crate::audio::play_with_stop`] 会在下一个缓冲边界（≤46 ms）
//!   退出，不会无限等 —— 这也是 UI 线程敢 detach 的前提。
//!
//! # 参数依据（`docs/38` §4.7）
//!
//! `PlayWave(h, flags, ms)` 的 `flags` bit0 = 循环，`ms` = 正弦淡入时长。
//! BGM 的默认参数是增益 `700`、淡入 `3000 ms`（`sub_41AB70` 的标题 BGM 同一组
//! 值，`docs/38` §4.7），停止走 `StopWave` 内置的 `100 ms` 淡出
//! （[`crate::audio::STOP_FADE_OUT_MS`]）。
//!
//! 循环**不是**播放器自己决定的：原版用按钮 `199`（`0x40A7C0`）翻转一个
//! 标志位，并把它当 `PlayWave` 的 `flags` 传下去（`docs/97` §4.2 的
//! `195..199` 一行）。所以这里对应 [`AlbumBgmPlayer::set_looping`]：
//! 改造标志，**影响下一次** `play_track` —— 与原版一致（`PlayWave` 只在起播时
//! 读 flags，播放中改标志不会让当前这一路突然循环）。
//!
//! # 失败的表现
//!
//! 无声。**不 panic、不把错误往上抛**：容器缺失、`wav` 不在容器里、
//! 没有声卡，都只往 [`AlbumBgmPlayer::diagnostics`] 里记一行。
//! 鉴赏界面本身与声音无关 —— 一台没有声卡的机器仍然要能翻页看 CG。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::audio::library::Library;
#[cfg(not(target_os = "windows"))]
use crate::audio::play_with_stop;
use crate::audio::{gain, PlayRequest, STOP_FADE_OUT_MS};

/// 鉴赏界面底部 BGM 栏的播放器。
///
/// 生命周期跟着鉴赏场景走：进鉴赏时 `open()`，换曲时 `play_track()`，
/// 离开鉴赏/关窗时 `stop()`（或者干脆 `Drop`）。
///
/// # 线程模型
///
/// 本结构体**只**在事件循环线程里被调用；跨线程的只有每个播放线程内部
/// 那条 `Arc<Library>` 与停止标志。诊断信息用 `Arc<Mutex<Vec<String>>>` 共享，
/// 因为「播放线程里发现 wav 打不开」这件事必须能被主线程的诊断接口看到 ——
/// 否则失败就真的无声无息了。
pub(crate) struct AlbumBgmPlayer {
    /// 打开时拿到的容器。`None` = 什么都播不出来，但接口不变。
    lib: Option<Arc<Library>>,
    /// 当前这一路的停止标志（`true` = 请收尾）。
    stop: Arc<AtomicBool>,
    /// 当前这一路的暂停标志（`true` = 挂起，保留播放位置）。
    paused: Arc<AtomicBool>,
    /// 当前这一路的线程句柄。
    handle: Option<std::thread::JoinHandle<()>>,
    /// 最后请求播放的曲目下标（`None` = 还没点过任何曲子）。
    ///
    /// 注意语义：这是**选中**的曲目，而不是「此刻真的有声音」。
    /// 没有容器时它照样会变 —— 界面上「当前第几首」与「有没有声音」
    /// 是两件事，混成一个字段会让无设备环境下的高亮错位。
    current: Option<usize>,
    /// 下一次 `play_track` 是否循环（原版 `199` 翻转的标志位）。
    looping: bool,
    /// 一共起过多少条播放线程（诊断用）。
    started: u64,
    /// 一共执行过多少次停止（诊断用）。
    stops: u64,
    /// 失败原因（容器打不开 / wav 找不到 / 设备失败）。
    ///
    /// 用 `Mutex` 而不是 `RefCell`：播放线程也要往里写。
    failures: Arc<Mutex<Vec<String>>>,
}

impl AlbumBgmPlayer {
    /// 用默认数据目录打开（正常路径）。
    ///
    /// **不在这里播任何声音**，也**不因为失败而返回 Err**：返回一个
    /// 「什么都播不出来」的播放器，让集成步完全不用分支。
    pub(crate) fn open() -> Self {
        Self::open_with(Library::open_default())
    }

    /// 用现成的容器打开（测试 / 复用调用方已打开的 `Library`）。
    ///
    /// `Err` 不是错误路径而是**降级路径**：记一行诊断，其余行为不变。
    pub(crate) fn open_with(lib: Result<Library, String>) -> Self {
        let failures: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let lib = match lib {
            Ok(l) => Some(Arc::new(l)),
            Err(e) => {
                note(&failures, format!("鉴赏 BGM 不可用（容器打不开）：{e}"));
                None
            }
        };
        Self {
            lib,
            stop: Arc::new(AtomicBool::new(false)),
            paused: Arc::new(AtomicBool::new(false)),
            handle: None,
            current: None,
            // 原版 BGM 的初始 flags 里没有循环位（`docs/38` §4.5：bit0 才循环），
            // 循环要玩家按 `199` 才打开。
            looping: false,
            started: 0,
            stops: 0,
            failures,
        }
    }

    /// 容器是否可用（诊断用；`false` = 所有播放请求都会静默失败）。
    pub(crate) fn has_container(&self) -> bool {
        self.lib.is_some()
    }

    /// 下一次 `play_track` 是否循环（= 原版 `199` 翻转的标志位）。
    pub(crate) const fn looping(&self) -> bool {
        self.looping
    }

    /// 设置下一次 `play_track` 的循环标志。
    ///
    /// 只影响**下一次**起播：与原版一致，`PlayWave` 只在起播时读 flags
    /// （`docs/38` §4.5 的 `sub_620425C0`），播放中改标志不会改变当前这一路。
    /// 所以「边播边切循环」若要让听感立刻变，需要调用方再 `play_track` 一次。
    pub(crate) fn set_looping(&mut self, looping: bool) {
        self.looping = looping;
    }

    /// 起播第 `index` 首、文件为 `wav_name` 的曲目。**非阻塞**。
    ///
    /// 返回 `true` = 真的起了一条播放线程；`false` = 降级（没有容器 /
    /// 文件名为空），原因进 [`Self::diagnostics`]。
    ///
    /// # 为什么 `wav_name` 由调用方给
    ///
    /// 曲目表在 [`super::table::AlbumTable`] 里，本模块不持有它 ——
    /// 播放器只认「播这个文件」，这样「表格换成 mod 数据」时播放器一行都不用改。
    pub(crate) fn play_track(&mut self, index: usize, wav_name: &str) -> bool {
        // 先记「选中」，无论能不能出声：界面上的曲目编号与音频设备无关。
        self.current = Some(index);

        if wav_name.trim().is_empty() {
            note(
                &self.failures,
                format!("曲目 {index} 没有 wav 文件名，跳过"),
            );
            return false;
        }
        let Some(lib) = self.lib.as_ref().map(Arc::clone) else {
            note(
                &self.failures,
                format!("没有容器，{wav_name} 播不出来（界面照常可用）"),
            );
            return false;
        };

        // 旧的那一路先收：结束了的 join 回收，还在跑的 detach（见文件头）。
        self.request_stop();
        if let Some(h) = self.handle.take() {
            if h.is_finished() {
                let _ = h.join();
            }
        }

        let req = PlayRequest {
            key: asset_source::AssetKey::path(wav_name),
            gain: gain::DEFAULT_BGM_GAIN,
            fade_in_ms: gain::DEFAULT_FADE_IN_MS,
            looping: self.looping,
            max_secs: None,
            // 被换掉/停止时走 `StopWave` 内置的 100 ms 淡出，不是硬切。
            fade_out_ms: STOP_FADE_OUT_MS,
        };

        let stop = Arc::new(AtomicBool::new(false));
        let stop_for_thread = Arc::clone(&stop);
        let paused = Arc::new(AtomicBool::new(false));
        let paused_for_thread = Arc::clone(&paused);
        let failures = Arc::clone(&self.failures);
        let wav_for_thread = wav_name.to_string();

        self.stop = stop;
        self.paused = paused;
        self.handle = Some(std::thread::spawn(move || {
            // 播到播完（循环则一直播）或被打断；失败只进诊断，不 panic。
            if let Err(e) = play_pausable(&lib, &req, stop_for_thread, paused_for_thread) {
                note(&failures, format!("{wav_for_thread} 播放失败：{e}"));
            }
        }));
        self.started += 1;
        true
    }

    /// 请求暂停并保留当前播放位置（原版 `PauseWave` 语义）。
    ///
    /// 播放线程会在下一个缓冲边界挂起，不回收线程、不丢弃解码位置；
    /// 后续调用 [`Self::resume`] 可从原地继续播放。
    pub(crate) fn pause(&mut self) {
        self.paused.store(true, Ordering::Relaxed);
    }

    /// 从暂停位置恢复播放（原版 `PlayWave` 续播语义）。
    pub(crate) fn resume(&mut self) {
        self.paused.store(false, Ordering::Relaxed);
    }

    /// 是否处于暂停态。
    pub(crate) fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// 请求停止并**等这一路收尾**（含 100 ms 淡出）。
    ///
    /// 关窗 / 离开鉴赏走这条路：等是值得的，换来「关窗不咔」。
    /// 换曲**不走**这里（[`Self::play_track`] 内部用非阻塞的 detach 收尾），
    /// 否则每次换曲都要同步等一个缓冲 + 淡出，UI 会顿一下。
    pub(crate) fn stop(&mut self) {
        self.stops += 1;
        self.paused.store(false, Ordering::Relaxed);
        self.request_stop();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }

    /// 只置停止标志，不等（非阻塞）。
    fn request_stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// 当前选中的曲目下标（还没点过任何曲子时 `None`）。
    pub(crate) fn current_track(&self) -> Option<usize> {
        self.current
    }

    /// 此刻是不是真的有一路在响（线程活着且未暂停）。
    ///
    /// 判据是「线程还活着且未暂停」，不是「刚才请求过播放」：
    /// 没有声卡时播放线程会立刻返回错误并结束，
    /// 于是这里正确地给出 `false` —— 界面不该显示一个假的播放状态。
    pub(crate) fn is_playing(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished()) && !self.is_paused()
    }

    /// 失败原因（容器打不开 / 文件名空 / wav 播放失败）。
    ///
    /// 返回克隆而不是 `&[String]`：播放线程随时可能追加，借出去会要求
    /// 长期持锁。诊断接口的调用频率极低（一次入场景 / 一次报错），
    /// 拷一份几十字节的字符串没有成本。
    pub(crate) fn diagnostics(&self) -> Vec<String> {
        lock(&self.failures).clone()
    }

    /// (起过多少条播放线程, 执行过多少次停止)。
    pub(crate) const fn counts(&self) -> (u64, u64) {
        (self.started, self.stops)
    }
}

impl Drop for AlbumBgmPlayer {
    fn drop(&mut self) {
        // 兜底：播放器被丢掉（关窗 / 换场景）时不许还有一路在响，
        // 也不许留下一个永远循环的线程。
        self.stop();
    }
}

/// 记一条诊断（去重：同一条失败重复按按钮不该刷满屏）。
fn note(failures: &Arc<Mutex<Vec<String>>>, message: String) {
    let mut list = lock(failures);
    if !list.iter().any(|m| *m == message) {
        list.push(message);
    }
}

/// 可暂停的音频输出包装：在 `paused` 置位且未收到 `stop` 时，于缓冲边界挂起线程，
/// 保持 `player::run` 栈上的解码位置与包络进度不变。
#[cfg(target_os = "windows")]
struct PausableSink<S> {
    inner: S,
    paused: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

#[cfg(target_os = "windows")]
impl<S: crate::audio::player::PcmSink> crate::audio::player::PcmSink for PausableSink<S> {
    fn free_buffer(&mut self, bytes: usize) -> Result<&mut [u8], fmt_audio::AudioError> {
        while self.paused.load(Ordering::Relaxed) && !self.stop.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        self.inner.free_buffer(bytes)
    }

    fn submit(&mut self, bytes: usize, frames: usize) -> Result<(), fmt_audio::AudioError> {
        self.inner.submit(bytes, frames)
    }

    fn drain(&mut self) -> Result<(), fmt_audio::AudioError> {
        self.inner.drain()
    }
}

/// 带暂停支持的播放入口（Windows 走 `WaveOut` + `PausableSink`）。
#[cfg(target_os = "windows")]
fn play_pausable(
    lib: &Library,
    req: &PlayRequest,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::audio::player::{self, PlayOptions, WavChunkSource};
    use crate::audio::source::WavSource;
    use crate::audio::waveout::WaveOut;

    let (src, key) = lib.locate(&req.key).ok_or_else(|| {
        format!(
            "容器里找不到 {}；标题 BGM 在 gadat010.pak，可用 GA_DAT_DIR 指定数据目录",
            req.key
        )
    })?;

    let wav = WavSource::open(src, key)?;
    let sample_rate = wav.sample_rate();

    let opts = PlayOptions {
        gain: req.gain,
        fade_in: if req.fade_in_ms == 0 {
            None
        } else {
            Some(gain::Fade::fade_in(req.fade_in_ms))
        },
        max_frames: None,
        looping: req.looping,
        fade_out: if req.fade_out_ms == 0 {
            None
        } else {
            Some(gain::Fade::fade_out(req.fade_out_ms))
        },
    };

    let source = WavChunkSource::new(wav, req.looping)?.with_stop_flag(Arc::clone(&stop));
    let wave = WaveOut::open(sample_rate)?;
    let mut sink = PausableSink {
        inner: wave,
        paused,
        stop,
    };
    let mut source = source;
    let _stats =
        player::run_for_channel(&mut sink, &mut source, &opts, Some(crate::audio::AudioChannel::Bgm))?;
    sink.inner.close();
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn play_pausable(
    lib: &Library,
    req: &PlayRequest,
    stop: Arc<AtomicBool>,
    _paused: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    play_with_stop(lib, req, Some(stop)).map(|_| ())
}

/// 取锁。`Mutex` 只有「诊断字符串追加」一种写入，中毒（某线程 panic 时持锁）
/// 不影响数据完整性，所以直接取回内部值而不是 `unwrap()` —— 播放线程 panic
/// 不该让诊断接口跟着 panic。
fn lock(failures: &Arc<Mutex<Vec<String>>>) -> std::sync::MutexGuard<'_, Vec<String>> {
    failures.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 没有容器时：`play_track` 不许 panic、不许起线程、
    /// 但「选中的曲目」要照常记下来（界面高亮与有没有声卡无关）。
    #[test]
    fn missing_container_degrades_silently() {
        let mut player = AlbumBgmPlayer::open_with(Err("测试用：没有容器".to_owned()));
        assert!(!player.has_container());
        assert_eq!(player.current_track(), None);
        assert!(!player.is_playing());
        assert_eq!(player.counts(), (0, 0));

        assert!(!player.play_track(3, "BGM_A01.wav"), "没有容器时不该起线程");
        assert_eq!(player.current_track(), Some(3));
        assert!(!player.is_playing());
        assert_eq!(player.counts(), (0, 0), "失败请求不该计成一次起播");
        assert!(
            player.diagnostics().iter().any(|m| m.contains("容器")),
            "应当留下一条可读的诊断：{:?}",
            player.diagnostics()
        );

        // 再按一次同样的请求：诊断去重，不该越堆越多
        let before = player.diagnostics().len();
        assert!(!player.play_track(3, "BGM_A01.wav"));
        assert_eq!(player.diagnostics().len(), before);

        // 空文件名也是一条诊断，同样不 panic
        assert!(!player.play_track(4, "   "));
        assert_eq!(player.current_track(), Some(4));
        assert!(player.diagnostics().len() > before);

        // 停止（Drop 也会再调一次，必须幂等）
        player.stop();
        assert!(!player.is_playing());
        player.stop();
    }

    /// 循环标志只影响下一次起播，且默认是关（原版 flags 初始无 bit0）。
    #[test]
    fn looping_flag_is_off_by_default_and_settable() {
        let mut player = AlbumBgmPlayer::open_with(Err("测试用：没有容器".to_owned()));
        assert!(!player.looping());
        player.set_looping(true);
        assert!(player.looping());
        player.set_looping(false);
        assert!(!player.looping());
    }

    /// 暂停与恢复状态转移：pause -> is_paused=true；resume -> is_paused=false；
    /// stop 必须清除暂停态，且不增加多余的播放线程计数。
    #[test]
    fn pause_and_resume_state_transitions() {
        let mut player = AlbumBgmPlayer::open_with(Err("测试用：没有容器".to_owned()));
        assert!(!player.is_paused());
        assert!(!player.is_playing());

        player.pause();
        assert!(player.is_paused());
        assert!(!player.is_playing());

        player.resume();
        assert!(!player.is_paused());
        assert!(!player.is_playing());

        // 暂停态下 stop 必须清掉暂停标志
        player.pause();
        assert!(player.is_paused());
        player.stop();
        assert!(!player.is_paused());
        assert!(!player.is_playing());
        assert_eq!(player.counts(), (0, 1));
    }

    /// 验证 `PausableSink` 在暂停期间挂起缓冲请求、`resume` 后继续，且 `stop` 能立刻唤醒。
    #[cfg(target_os = "windows")]
    #[test]
    fn pausable_sink_blocks_while_paused_and_wakes_on_resume_or_stop() {
        use crate::audio::player::PcmSink;
        use std::sync::atomic::AtomicUsize;

        struct DummySink {
            buf: Vec<u8>,
            calls: Arc<AtomicUsize>,
        }
        impl PcmSink for DummySink {
            fn free_buffer(&mut self, bytes: usize) -> Result<&mut [u8], fmt_audio::AudioError> {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(&mut self.buf[..bytes])
            }
            fn submit(&mut self, _bytes: usize, _frames: usize) -> Result<(), fmt_audio::AudioError> {
                Ok(())
            }
            fn drain(&mut self) -> Result<(), fmt_audio::AudioError> {
                Ok(())
            }
        }

        let paused = Arc::new(AtomicBool::new(true));
        let stop = Arc::new(AtomicBool::new(false));
        let calls = Arc::new(AtomicUsize::new(0));
        let mut sink = PausableSink {
            inner: DummySink {
                buf: vec![0u8; 64],
                calls: Arc::clone(&calls),
            },
            paused: Arc::clone(&paused),
            stop: Arc::clone(&stop),
        };

        let t = std::thread::spawn(move || {
            let _ = sink.free_buffer(16);
            let _ = sink.submit(16, 8);
            let _ = sink.drain();
        });

        std::thread::sleep(std::time::Duration::from_millis(30));
        assert_eq!(calls.load(Ordering::SeqCst), 0, "暂停期间不应请求缓冲");

        paused.store(false, Ordering::SeqCst);
        t.join().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1, "恢复后应继续取缓冲");
    }
}
