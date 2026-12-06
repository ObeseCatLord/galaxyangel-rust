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
use crate::audio::{gain, play_with_stop, PlayRequest, STOP_FADE_OUT_MS};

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
        let failures = Arc::clone(&self.failures);
        let wav_for_thread = wav_name.to_string();

        self.stop = stop;
        self.handle = Some(std::thread::spawn(move || {
            // 播到播完（循环则一直播）或被打断；失败只进诊断，不 panic。
            if let Err(e) = play_with_stop(&lib, &req, Some(stop_for_thread)) {
                note(&failures, format!("{wav_for_thread} 播放失败：{e}"));
            }
        }));
        self.started += 1;
        true
    }

    /// 请求停止并**等这一路收尾**（含 100 ms 淡出）。
    ///
    /// 关窗 / 离开鉴赏走这条路：等是值得的，换来「关窗不咔」。
    /// 换曲**不走**这里（[`Self::play_track`] 内部用非阻塞的 detach 收尾），
    /// 否则每次换曲都要同步等一个缓冲 + 淡出，UI 会顿一下。
    pub(crate) fn stop(&mut self) {
        self.stops += 1;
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

    /// 此刻是不是真的有一路在响。
    ///
    /// 判据是「线程还活着」，不是「刚才请求过播放」：
    /// 没有声卡时 `play_with_stop` 会立刻返回错误，线程随即结束，
    /// 于是这里正确地给出 `false` —— 界面不该显示一个假的播放状态。
    pub(crate) fn is_playing(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| !h.is_finished())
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
}
