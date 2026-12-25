use std::{
    sync::{
        Arc, LazyLock,
        atomic::{AtomicBool, AtomicIsize, Ordering},
    },
    time::{Duration, Instant},
};

use parking_lot::Mutex;

use crate::{
    VsyncWorker,
    window::{WindowPresentation, covers, window_presentation},
};
use anyhow::{Context, Result};
use gpui::FrameRequestSource;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Dwm::{DWM_TIMING_INFO, DwmFlush, DwmGetCompositionTimingInfo},
    System::Performance::QueryPerformanceFrequency,
    UI::WindowsAndMessaging::GetForegroundWindow,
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
    /// When the frame asked for may draw, and the end of the window's rate limit.
    asked: Mutex<(
        Option<gpui_scheduler::Instant>,
        Option<gpui_scheduler::Instant>,
    )>,
    mirrored: AtomicBool,
    /// Fork: the latest scene has not reached the window swap chain.
    pub(crate) needs_window_frame: AtomicBool,
    /// The window that may cover this one, 0 for none.
    cover: AtomicIsize,
    worker: Arc<VsyncWorker>,
}

impl FrameDemand {
    pub(crate) fn new(worker: Arc<VsyncWorker>) -> Self {
        Self {
            asked: Mutex::default(),
            mirrored: AtomicBool::new(false),
            needs_window_frame: AtomicBool::new(false),
            cover: AtomicIsize::new(0),
            worker,
        }
    }

    // Fork: the worker may have gone idle during the first offscreen draw.
    pub(crate) fn defer_presentation(&self) {
        if !self.needs_window_frame.swap(true, Ordering::AcqRel) {
            self.worker.wake();
        }
    }

    pub(crate) fn request(&self) {
        let (asked, limit) = &mut *self.asked.lock();
        if asked.is_none() {
            let now = gpui_scheduler::Instant::now();
            *asked = Some(limit.map_or(now, |limit| limit.max(now)));
            self.worker.wake();
        }
    }

    /// No frame draws before `until`; lifted, one that waits comes at once.
    pub(crate) fn limit(&self, until: Option<gpui_scheduler::Instant>) {
        let (asked, limit) = &mut *self.asked.lock();
        *limit = until;
        if let (Some(asked), None) = (asked, until) {
            *asked = gpui_scheduler::Instant::now();
            self.worker.wake();
        }
    }

    /// How long the frame asked for still waits, zero once it may draw; `None` when none is asked for.
    pub(crate) fn wait(&self, now: gpui_scheduler::Instant) -> Option<Duration> {
        Some((self.asked.lock().0?).saturating_duration_since(now))
    }

    pub(crate) fn take(&self) {
        self.asked.lock().0 = None;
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

    pub(crate) fn set_cover(&self, cover: Option<isize>) {
        self.cover.store(cover.unwrap_or(0), Ordering::Release);
        self.worker.wake();
    }

    /// How `hwnd`, this window, is presented, its cover counted.
    pub(crate) fn presentation(&self, hwnd: HWND) -> WindowPresentation {
        let cover = HWND(self.cover.load(Ordering::Acquire) as _);
        let covered = || {
            // SAFETY: takes nothing, and the handle is only compared.
            !cover.is_invalid() && unsafe { GetForegroundWindow() } == cover && covers(cover, hwnd)
        };
        match window_presentation(hwnd) {
            WindowPresentation::Visible if covered() => WindowPresentation::Covered,
            presentation => presentation,
        }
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
    let rate = timing_info.rateRefresh;
    first_plausible_interval([
        (timing_info.qpcRefreshPeriod, *QPC_TICKS_PER_SECOND),
        (rate.uiDenominator as u64, rate.uiNumerator as u64),
    ])
    .context("no plausible refresh period")
}

/// Fork: the rate's few ticks a second rounded to zero a microsecond and the division panicked.
/// An impossibly low interval is skipped: 29 microseconds were seen (from a qpcRefreshPeriod of 60).
fn first_plausible_interval(periods: [(u64, u64); 2]) -> Option<Duration> {
    periods
        .into_iter()
        .filter_map(|(counts, per_second)| (counts * 1_000_000).checked_div(per_second))
        .map(Duration::from_micros)
        .find(|interval| *interval >= VSYNC_INTERVAL_THRESHOLD)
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
        demand.take();
        assert!(worker.woken_by(|| demand.request()));
    }

    #[test]
    fn a_frame_waits_for_the_limits_end_until_it_is_lifted() {
        let worker = Arc::new(VsyncWorker::default());
        let demand = FrameDemand::new(worker.clone());
        let now = gpui_scheduler::Instant::now;
        let end = now() + Duration::from_secs(60);
        assert_eq!(demand.wait(now()), None);
        demand.limit(Some(end));
        assert!(worker.woken_by(|| demand.request()));
        assert!(demand.wait(now()).unwrap() > Duration::ZERO);
        assert_eq!(demand.wait(end), Some(Duration::ZERO));
        assert!(worker.woken_by(|| demand.limit(None)));
        assert_eq!(demand.wait(now()), Some(Duration::ZERO));
        demand.take();
        assert!(!worker.woken_by(|| demand.limit(None)));
        // A limit that has ended holds nothing back.
        demand.limit(Some(now()));
        demand.request();
        assert_eq!(demand.wait(now()), Some(Duration::ZERO));
    }

    #[test]
    fn a_cover_set_or_gone_wakes_the_worker() {
        let worker = Arc::new(VsyncWorker::default());
        let demand = FrameDemand::new(worker.clone());
        demand.request();
        for cover in [Some(1), None] {
            assert!(worker.woken_by(|| demand.set_cover(cover)));
        }
    }

    #[test]
    fn an_implausible_period_falls_back_to_the_rate() {
        const QPC: u64 = 10_000_000;
        let interval = |period, rate| first_plausible_interval([(period, QPC), rate]);
        assert_eq!(
            interval(166_667, (1, 60)),
            Some(Duration::from_micros(16_666))
        );
        assert_eq!(
            interval(60, (1001, 120_000)),
            Some(Duration::from_micros(8_341))
        );
        assert_eq!(interval(0, (1, 0)), None);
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
