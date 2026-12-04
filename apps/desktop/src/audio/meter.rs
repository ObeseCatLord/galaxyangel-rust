//! 内存取样：给 [`PcmSink`] 套一层「每次提交时记一下当前占用了多少」。
//!
//! # 为什么在 sink 里取样，而不是在播放前后各取一次
//!
//! 「播放前后各取一次」只能证明**峰值没超过历史峰值**，证明不了
//! 「播放期间没有囤数据」。真正的流式证据是：
//!
//! > 整个 100 秒里，**每一次**提交时的占用都≈基线，没有单调上升。
//!
//! 所以在 [`PcmSink::submit`] 里采样 —— 那是「刚好解码完一块、准备交给设备」
//! 的时刻，正是「会不会囤」的关键点。一个缓冲 46 ms，全程约 21 次/秒，
//! 采样本身的开销（一次 `K32GetProcessMemoryInfo`）可以忽略。
//!
//! # 平台
//!
//! 非 Windows 上 [`process_committed_bytes`] 返回 `None`，采样层原样透传，
//! 不影响播放逻辑。

use crate::audio::player::PcmSink;
use fmt_audio::AudioError;

/// 当前进程的**已提交私有内存**（字节）。拿不到返回 `None`。
#[cfg(target_os = "windows")]
pub fn process_committed_bytes() -> Option<u64> {
    use std::mem::size_of;
    use windows_sys::Win32::System::ProcessStatus::{
        K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    counters.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut counters,
            size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
    };
    if ok == 0 {
        return None;
    }
    // 用 `PagefileUsage`（= 提交流量）而不是 `WorkingSetSize`：
    // 后者会把「被换页出去的」排除掉，而我们要的是「进程一共要了多少内存」。
    Some(counters.PagefileUsage as u64)
}

#[cfg(not(target_os = "windows"))]
pub fn process_committed_bytes() -> Option<u64> {
    None
}

/// 采样结果。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemSample {
    /// 播放开始前的已提交内存（基线）。
    pub baseline: Option<u64>,
    /// 播放期间采样到的**最大**已提交内存。
    pub peak: Option<u64>,
    /// 采样次数。
    pub samples: u32,
    /// 第一次采样值（判断有没有单调上升时用）。
    pub first: Option<u64>,
    /// 最后一次采样值。
    pub last: Option<u64>,
}

impl MemSample {
    /// 峰值相对基线的增量（字节）。
    ///
    /// 峰值低于基线时返回 0：可能是别的阶段（打开容器）已经占过更多，
    /// 这不代表播放「省内存」，只是「没有创新高」。
    pub fn extra(&self) -> Option<u64> {
        self.peak.zip(self.baseline).map(|(p, b)| p.saturating_sub(b))
    }

    /// 采样期间的漂移（最后一次 − 第一次）。
    ///
    /// 这是**流式**最直接的证据：如果是「整块解进内存」，最后一次会比
    /// 第一次高出整个文件的大小（`title.wav` 4.4 MB → 8.8 MB PCM）。
    pub fn drift(&self) -> Option<i64> {
        self.last
            .zip(self.first)
            .map(|(l, f)| l as i64 - f as i64)
    }
}

/// 给任意 [`PcmSink`] 套上内存采样。
pub struct MeteredSink<S: PcmSink> {
    /// 被包装的真实设备。
    inner: S,
    /// 采样记录。
    sample: MemSample,
}

impl<S: PcmSink> MeteredSink<S> {
    /// 包一层，并在 `submit` 时采样。
    pub fn new(inner: S) -> Self {
        let baseline = process_committed_bytes();
        Self {
            inner,
            sample: MemSample {
                baseline,
                first: None,
                last: None,
                peak: baseline,
                samples: 0,
            },
        }
    }

    /// 采样记录。
    pub const fn sample(&self) -> MemSample {
        self.sample
    }

    /// 拿回内层设备（`Drop` 时用真实的 sink 关设备，不要关到包装层）。
    pub fn into_inner(self) -> S {
        self.inner
    }

    /// `drain` 之后再采一次样，确保「收尾」这段也被覆盖。
    pub fn sample_once(&mut self) -> Option<u64> {
        let v = process_committed_bytes()?;
        self.sample.samples += 1;
        if self.sample.first.is_none() {
            self.sample.first = Some(v);
        }
        self.sample.last = Some(v);
        self.sample.peak = Some(self.sample.peak.map_or(v, |p| p.max(v)));
        Some(v)
    }
}

impl<S: PcmSink> PcmSink for MeteredSink<S> {
    fn free_buffer(&mut self, buffer_bytes: usize) -> Result<&mut [u8], AudioError> {
        self.inner.free_buffer(buffer_bytes)
    }

    fn submit(&mut self, len: usize, frames: usize) -> Result<(), AudioError> {
        // 先采样再提交：这是「刚好解完一块」的时刻，最能看出囤不囤。
        let _ = self.sample_once();
        self.inner.submit(len, frames)
    }

    fn drain(&mut self) -> Result<(), AudioError> {
        let r = self.inner.drain();
        let _ = self.sample_once();
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 透传 sink：记账用。
    struct NullSink {
        calls: u32,
        buf: Vec<u8>,
    }

    impl PcmSink for NullSink {
        fn free_buffer(&mut self, buffer_bytes: usize) -> Result<&mut [u8], AudioError> {
            self.buf.resize(buffer_bytes, 0);
            Ok(&mut self.buf)
        }
        fn submit(&mut self, _len: usize, _frames: usize) -> Result<(), AudioError> {
            self.calls += 1;
            Ok(())
        }
        fn drain(&mut self) -> Result<(), AudioError> {
            Ok(())
        }
    }

    /// 包装层不得改变 sink 的可观测行为（调用次数一致）。
    #[test]
    fn wrapper_is_transparent() {
        let mut m = MeteredSink::new(NullSink {
            calls: 0,
            buf: Vec::new(),
        });
        for _ in 0..5 {
            let b = m.free_buffer(64).unwrap();
            assert_eq!(b.len(), 64);
            m.submit(64, 32).unwrap();
        }
        m.drain().unwrap();
        assert_eq!(m.inner.calls, 5, "提交次数必须原样透传");
        assert_eq!(m.sample.samples, 6, "5 次 submit + 1 次 drain");
    }

    /// `extra()` 在峰值低于基线时必须给 0（不能是负数或饱和成巨大值）。
    #[test]
    fn extra_never_underflows() {
        let s = MemSample {
            baseline: Some(1000),
            peak: Some(400),
            samples: 1,
            first: Some(900),
            last: Some(400),
        };
        assert_eq!(s.extra(), Some(0));
        assert_eq!(s.drift(), Some(-500));
    }

    /// 没有测量能力（非 Windows）时全部是 `None`，而不是假装测到了 0。
    #[test]
    fn no_measurement_is_none_not_zero() {
        let s = MemSample::default();
        assert_eq!(s.extra(), None);
        assert_eq!(s.drift(), None);
    }
}
