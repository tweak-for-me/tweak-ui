use std::{
    sync::{
        Arc, LazyLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use crate::VsyncWorker;
use anyhow::{Context, Result};
use gpui::FrameRequestSource;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo},
    System::Performance::QueryPerformanceFrequency,
};

static QPC_TICKS_PER_SECOND: LazyLock<u64> = LazyLock::new(|| {
    let mut frequency = 0;
    // On systems that run Windows XP or later, the function will always succeed and
    // will thus never return zero.
    unsafe { QueryPerformanceFrequency(&mut frequency).unwrap() };
    frequency as u64
});

const VSYNC_INTERVAL_THRESHOLD: Duration = Duration::from_millis(1);
const DEFAULT_VSYNC_INTERVAL: Duration = Duration::from_micros(16_666); // ~60Hz

/// Fork: whether a window asked for a frame. Producers on the UI thread set it and
/// the vsync worker takes it, so only a window that asked is invalidated per vblank
/// and the worker sleeps while none does.
pub(crate) struct FrameDemand {
    asked: AtomicBool,
    mirrored: AtomicBool,
    worker: Arc<VsyncWorker>,
}

impl FrameDemand {
    pub(crate) fn new(worker: Arc<VsyncWorker>) -> Self {
        Self {
            asked: AtomicBool::new(false),
            mirrored: AtomicBool::new(false),
            worker,
        }
    }

    pub(crate) fn request(&self) {
        if !self.asked.swap(true, Ordering::AcqRel) {
            self.worker.wake();
        }
    }

    /// Fork: keep demand while drawing is suspended.
    pub(crate) fn take_if_drawable(&self, drawable: bool) -> bool {
        drawable && self.asked.swap(false, Ordering::AcqRel)
    }

    /// Fork: a mirrored window stays cloaked for as long as its frames are shown elsewhere. The worker
    /// looks again: with the mirror gone, no message tells when the cloak ends.
    pub(crate) fn set_mirrored(&self, mirrored: bool) {
        self.mirrored.store(mirrored, Ordering::Release);
        self.worker.wake();
    }

    pub(crate) fn is_mirrored(&self) -> bool {
        self.mirrored.load(Ordering::Acquire)
    }
}

pub(crate) struct VSyncProvider {
    interval: Duration,
    f: Box<dyn Fn() -> bool>,
}

impl VSyncProvider {
    pub(crate) fn new() -> Self {
        let interval = get_dwm_interval()
            .context("Failed to get DWM interval")
            .log_err()
            .unwrap_or(DEFAULT_VSYNC_INTERVAL);
        let f = Box::new(|| unsafe { DwmFlush().is_ok() });
        Self { interval, f }
    }

    pub(crate) fn wait_for_vsync(&self) -> FrameRequestSource {
        let vsync_start = Instant::now();
        let wait_succeeded = (self.f)();
        let elapsed = vsync_start.elapsed();
        // DwmFlush and DCompositionWaitForCompositorClock returns very early
        // instead of waiting until vblank when the monitor goes to sleep or is
        // unplugged (nothing to present due to desktop occlusion). We use 1ms as
        // a threshold for the duration of the wait functions and fallback to
        // Sleep() if it returns before that. This could happen during normal
        // operation for the first call after the vsync thread becomes non-idle,
        // but it shouldn't happen often.
        if !wait_succeeded || elapsed < VSYNC_INTERVAL_THRESHOLD {
            log::trace!("VSyncProvider::wait_for_vsync() took less time than expected");
            std::thread::sleep(self.interval);
            FrameRequestSource::LocalSchedule
        } else {
            FrameRequestSource::NativeCallback
        }
    }
}

fn get_dwm_interval() -> Result<Duration> {
    let mut timing_info = DWM_TIMING_INFO {
        cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut timing_info) }?;
    let interval = retrieve_duration(timing_info.qpcRefreshPeriod, *QPC_TICKS_PER_SECOND);
    // Check for interval values that are impossibly low. A 29 microsecond
    // interval was seen (from a qpcRefreshPeriod of 60).
    if interval < VSYNC_INTERVAL_THRESHOLD {
        Ok(retrieve_duration(
            timing_info.rateRefresh.uiDenominator as u64,
            timing_info.rateRefresh.uiNumerator as u64,
        ))
    } else {
        Ok(interval)
    }
}

#[inline]
fn retrieve_duration(counts: u64, ticks_per_second: u64) -> Duration {
    let ticks_per_microsecond = ticks_per_second / 1_000_000;
    Duration::from_micros(counts / ticks_per_microsecond)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_demand_wakes_the_worker() {
        let worker = Arc::new(VsyncWorker::default());
        let demand = FrameDemand::new(worker.clone());
        assert!(worker.woken_by(|| demand.request()));
        assert!(!worker.woken_by(|| demand.request()));
        // Kept while the window can't be drawn, it wakes no one again until it is taken.
        assert!(!demand.take_if_drawable(false));
        assert!(!worker.woken_by(|| demand.request()));
        assert!(demand.take_if_drawable(true));
        assert!(worker.woken_by(|| demand.request()));
    }

    #[test]
    fn frame_demand_is_consumed_once() {
        let demand = FrameDemand::new(Arc::default());
        assert!(!demand.take_if_drawable(true));
        demand.request();
        assert!(demand.take_if_drawable(true));
        assert!(!demand.take_if_drawable(true));
    }

    #[test]
    fn frame_demand_is_kept_while_not_drawable() {
        let demand = FrameDemand::new(Arc::default());
        demand.request();
        assert!(!demand.take_if_drawable(false));
        assert!(demand.take_if_drawable(true));
    }

    #[test]
    fn frame_demand_requested_after_take_is_kept() {
        let demand = FrameDemand::new(Arc::default());
        demand.request();
        assert!(demand.take_if_drawable(true));
        demand.request();
        assert!(demand.take_if_drawable(true));
    }

    #[test]
    fn successful_compositor_wait_reports_native_callback() {
        let provider = VSyncProvider {
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                true
            }),
        };

        assert_eq!(
            provider.wait_for_vsync(),
            FrameRequestSource::NativeCallback
        );
    }

    #[test]
    fn failed_compositor_wait_reports_local_schedule_even_after_threshold() {
        let provider = VSyncProvider {
            interval: Duration::ZERO,
            f: Box::new(|| {
                std::thread::sleep(VSYNC_INTERVAL_THRESHOLD * 2);
                false
            }),
        };

        assert_eq!(provider.wait_for_vsync(), FrameRequestSource::LocalSchedule);
    }
}
