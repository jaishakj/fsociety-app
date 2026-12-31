//! Lightweight performance instrumentation, shared ambient loop tracking,
//! 8-second load watchdog state, and a single coalesced background wakeup
//! thread for scroll-idle ambient resume and watchdog expiry (zero polling
//! frames while idle).

use makepad_widgets::makepad_platform::thread::SignalToUI;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub(crate) const LOAD_WATCHDOG_SECS: f64 = 8.0;
pub(crate) const AMBIENT_RESUME_SECS: f64 = 0.22;
#[cfg(debug_assertions)]
pub(crate) const HUD_UPDATE_INTERVAL_SECS: f64 = 0.5;

// Low-end Mali-G52 performance budget invariants.
pub(crate) const BUDGET_SETTLED_LOOPS: u32 = 0;
pub(crate) const BUDGET_BACKDROP_CAPTURE: bool = false;
pub(crate) const BUDGET_3D_MASCOT_ENABLED: bool = false;
pub(crate) const BUDGET_IMAGE_RAM_MIB: usize = 24;
pub(crate) const BUDGET_GLASS_QUAD_MAX: u32 = 8;

const _: () = assert!(BUDGET_SETTLED_LOOPS == 0);
const _: () = assert!(!BUDGET_BACKDROP_CAPTURE);
const _: () = assert!(!BUDGET_3D_MASCOT_ENABLED);
const _: () = assert!(!crate::glass::BACKDROP_CAPTURE_ENABLED);
const _: () = assert!(crate::glass::GLASS_QUAD_BUDGET <= BUDGET_GLASS_QUAD_MAX);
const _: () = assert!(crate::glass::GOVERNOR_WINDOW_FRAMES == 60);
const _: () = assert!(crate::glass::GOVERNOR_JANK_MS == 20.0);
const _: () = assert!(crate::glass::GOVERNOR_DOWNGRADE_JANK_RATIO == 0.15);
const _: () = assert!(crate::glass::GOVERNOR_UPGRADE_JANK_RATIO == 0.03);
const _: () = assert!(crate::glass::GOVERNOR_UPGRADE_STABLE_WINDOWS == 4);
const _: () = assert!(crate::images::MEMORY_CACHE_BUDGET == BUDGET_IMAGE_RAM_MIB * 1024 * 1024);

#[cfg(test)]
pub(crate) fn idle_budget_satisfied(loops: u32) -> bool {
    loops == BUDGET_SETTLED_LOOPS && !BACKDROP_REFRACT_ACTIVE.load(Ordering::Relaxed)
}

// Bitmask slots for every animation loop so settled screens can prove 0 active loops.
pub(crate) const LOOP_APP_MOTION: u32 = 1 << 0;
pub(crate) const LOOP_HERO_MASCOT: u32 = 1 << 1; // shared by Hope & Reality 2D LiveMascot
pub(crate) const LOOP_KICKS_MASCOT: u32 = 1 << 2;
pub(crate) const LOOP_KICKS_STAGE: u32 = 1 << 3;
pub(crate) const LOOP_PRODUCT_STAGE: u32 = 1 << 4;
pub(crate) const LOOP_EDITORIAL_STAGE: u32 = 1 << 5;
pub(crate) const LOOP_VAULT_PROGRESS: u32 = 1 << 6;
pub(crate) const LOOP_URGENCY_BADGE: u32 = 1 << 7;
pub(crate) const LOOP_FIREFLIES: u32 = 1 << 8;
pub(crate) const LOOP_SKELETON: u32 = 1 << 9;

const FRAME_WINDOW: usize = 120;

static ACTIVE_LOOPS: AtomicU32 = AtomicU32::new(0);
static DECODE_COUNT: AtomicU64 = AtomicU64::new(0);
static BACKDROP_REFRACT_ACTIVE: AtomicBool = AtomicBool::new(false);
static AMBIENT_START_BITS: AtomicU64 = AtomicU64::new(0);
static AMBIENT_START_INIT: OnceLock<()> = OnceLock::new();

pub(crate) fn set_loop_active(bit: u32, active: bool) {
    if active {
        ACTIVE_LOOPS.fetch_or(bit, Ordering::Relaxed);
    } else {
        ACTIVE_LOOPS.fetch_and(!bit, Ordering::Relaxed);
    }
}

pub(crate) fn active_loops() -> u32 {
    ACTIVE_LOOPS.load(Ordering::Relaxed).count_ones()
}

pub(crate) fn record_decode() {
    DECODE_COUNT.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn decode_count() -> u64 {
    DECODE_COUNT.load(Ordering::Relaxed)
}

pub(crate) fn set_backdrop_refract_active(active: bool) {
    BACKDROP_REFRACT_ACTIVE.store(active, Ordering::Relaxed);
}

pub(crate) fn backdrop_label() -> &'static str {
    if BACKDROP_REFRACT_ACTIVE.load(Ordering::Relaxed) {
        "dock+search"
    } else {
        "opaque"
    }
}

/// Shared monotonic ambient clock quantized to 30 fps so every ambient shader
/// reads one unified phase instead of drifting on independent widget timers.
pub(crate) fn shared_ambient_time(now: f64, step_secs: f64) -> f32 {
    AMBIENT_START_INIT.get_or_init(|| {
        AMBIENT_START_BITS.store(now.to_bits(), Ordering::Relaxed);
    });
    let start = f64::from_bits(AMBIENT_START_BITS.load(Ordering::Relaxed));
    let elapsed = (now - start).max(0.0);
    let step = step_secs.max(1.0 / 120.0);
    ((elapsed / step).floor() * step) as f32
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FrameSummary {
    pub samples: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub over_50ms: u32,
}

pub(crate) struct FrameTracker {
    ring: [f64; FRAME_WINDOW],
    len: usize,
    cursor: usize,
    over_50ms: u32,
    #[cfg(debug_assertions)]
    last_hud_update: f64,
}

impl Default for FrameTracker {
    fn default() -> Self {
        Self {
            ring: [0.0; FRAME_WINDOW],
            len: 0,
            cursor: 0,
            over_50ms: 0,
            #[cfg(debug_assertions)]
            last_hud_update: 0.0,
        }
    }
}

impl FrameTracker {
    pub(crate) fn record_ms(&mut self, ms: f64) {
        if !ms.is_finite() || ms <= 0.0 || ms > 5_000.0 {
            return;
        }
        self.ring[self.cursor] = ms;
        self.cursor = (self.cursor + 1) % FRAME_WINDOW;
        if self.len < FRAME_WINDOW {
            self.len += 1;
        }
        if ms > 50.0 {
            self.over_50ms = self.over_50ms.saturating_add(1);
        }
    }

    pub(crate) fn summary(&self) -> FrameSummary {
        if self.len == 0 {
            return FrameSummary::default();
        }
        let mut sorted = self.ring[..self.len].to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p50_idx = ((sorted.len() - 1) as f64 * 0.50).round() as usize;
        let p95_idx = ((sorted.len() - 1) as f64 * 0.95).round() as usize;
        FrameSummary {
            samples: sorted.len(),
            p50_ms: sorted[p50_idx],
            p95_ms: sorted[p95_idx],
            max_ms: sorted[sorted.len() - 1],
            over_50ms: self.over_50ms,
        }
    }

    pub(crate) fn reset_window(&mut self) {
        self.len = 0;
        self.cursor = 0;
        self.over_50ms = 0;
    }

    #[cfg(debug_assertions)]
    pub(crate) fn hud_due(&mut self, now: f64) -> bool {
        if now - self.last_hud_update >= HUD_UPDATE_INTERVAL_SECS {
            self.last_hud_update = now;
            true
        } else {
            false
        }
    }
}

pub(crate) fn format_summary_line(
    route: &str,
    frames: FrameSummary,
    img: crate::images::ImageStats,
    backdrop: &str,
    loops: u32,
) -> String {
    let ram_mib = img.mem_used_bytes as f64 / (1024.0 * 1024.0);
    format!(
        "[PERF] route={route} n={} p50={:.1}ms p95={:.1}ms max={:.1}ms >50ms={} q={} hits={}m/{}d/{}miss dec={} cancel={} ram={:.1}MiB backdrop={backdrop} loops={loops}",
        frames.samples,
        frames.p50_ms,
        frames.p95_ms,
        frames.max_ms,
        frames.over_50ms,
        img.queue_depth,
        img.mem_hits,
        img.disk_hits,
        img.misses,
        decode_count(),
        img.cancelled,
        ram_mib,
    )
}

#[cfg(debug_assertions)]
pub(crate) fn format_hud_line(
    frames: FrameSummary,
    img: crate::images::ImageStats,
    backdrop: &str,
    loops: u32,
) -> String {
    let ram_mib = img.mem_used_bytes as f64 / (1024.0 * 1024.0);
    format!(
        "p50 {:.1} · p95 {:.1}ms | q{} h{}m/{}d/{}x dec{} | {:.1}M | {backdrop} | L{loops}",
        frames.p50_ms,
        frames.p95_ms,
        img.queue_depth,
        img.mem_hits,
        img.disk_hits,
        img.misses,
        decode_count(),
        ram_mib,
    )
}

/// Tracks start times for active network loads so none can spin past 8 seconds.
#[derive(Default)]
pub(crate) struct LoadWatchdog {
    pub shop: Option<f64>,
    pub home_dress: Option<f64>,
    pub home_category: Option<f64>,
    pub shoes: Option<f64>,
    pub reality_topics: Option<f64>,
    pub reality_concepts: Option<f64>,
    pub product: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ExpiredLoads {
    pub shop: bool,
    pub home_dress: bool,
    pub home_category: bool,
    pub shoes: bool,
    pub reality_topics: bool,
    pub reality_concepts: bool,
    pub product: bool,
}

impl ExpiredLoads {
    pub(crate) fn any(self) -> bool {
        self.shop
            || self.home_dress
            || self.home_category
            || self.shoes
            || self.reality_topics
            || self.reality_concepts
            || self.product
    }
}

impl LoadWatchdog {
    pub(crate) fn take_expired(&mut self, now: f64, timeout_secs: f64) -> ExpiredLoads {
        let expired = |slot: &mut Option<f64>| -> bool {
            if slot.is_some_and(|started| now - started >= timeout_secs) {
                *slot = None;
                true
            } else {
                false
            }
        };
        ExpiredLoads {
            shop: expired(&mut self.shop),
            home_dress: expired(&mut self.home_dress),
            home_category: expired(&mut self.home_category),
            shoes: expired(&mut self.shoes),
            reality_topics: expired(&mut self.reality_topics),
            reality_concepts: expired(&mut self.reality_concepts),
            product: expired(&mut self.product),
        }
    }
}

/// Single lazy background wakeup thread that stays parked on a Condvar with
/// 0% CPU when idle and signals the UI thread once when the earliest deadline
/// (scroll-idle ambient resume or 8s load watchdog) arrives.
#[derive(Clone)]
pub(crate) struct WakeScheduler {
    state: std::sync::Arc<(Mutex<Option<Instant>>, Condvar)>,
}

impl WakeScheduler {
    pub(crate) fn new() -> Self {
        let state = std::sync::Arc::new((Mutex::new(None::<Instant>), Condvar::new()));
        let worker_state = std::sync::Arc::clone(&state);
        let _ = std::thread::Builder::new()
            .name("fsociety-wake".to_owned())
            .spawn(move || {
                let (lock, cv) = &*worker_state;
                let Ok(mut deadline_slot) = lock.lock() else {
                    return;
                };
                loop {
                    let Some(deadline) = *deadline_slot else {
                        match cv.wait(deadline_slot) {
                            Ok(guard) => deadline_slot = guard,
                            Err(_) => return,
                        }
                        continue;
                    };
                    let now = Instant::now();
                    if now >= deadline {
                        *deadline_slot = None;
                        drop(deadline_slot);
                        SignalToUI::set_ui_signal();
                        deadline_slot = match lock.lock() {
                            Ok(guard) => guard,
                            Err(_) => return,
                        };
                        continue;
                    }
                    let wait = deadline.saturating_duration_since(now);
                    match cv.wait_timeout(deadline_slot, wait) {
                        Ok((guard, _)) => deadline_slot = guard,
                        Err(_) => return,
                    }
                }
            });
        Self { state }
    }

    pub(crate) fn schedule_after(&self, delay: Duration) {
        let target = Instant::now() + delay;
        let (lock, cv) = &*self.state;
        if let Ok(mut slot) = lock.lock() {
            if slot.is_none_or(|existing| target < existing) {
                *slot = Some(target);
                cv.notify_one();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_tracker_computes_p50_p95_and_slow_count() {
        let mut tracker = FrameTracker::default();
        for i in 1..=20 {
            tracker.record_ms(i as f64);
        }
        tracker.record_ms(62.5);
        let summary = tracker.summary();
        assert_eq!(summary.samples, 21);
        assert!((summary.p50_ms - 11.0).abs() < 0.01);
        assert!(summary.p95_ms >= 20.0);
        assert!((summary.max_ms - 62.5).abs() < 0.01);
        assert_eq!(summary.over_50ms, 1);
    }

    #[test]
    fn loop_bitmask_counts_active_loops_without_drift() {
        ACTIVE_LOOPS.store(0, Ordering::Relaxed);
        set_loop_active(LOOP_HERO_MASCOT, true);
        set_loop_active(LOOP_HERO_MASCOT, true);
        set_loop_active(LOOP_FIREFLIES, true);
        assert_eq!(active_loops(), 2);
        set_loop_active(LOOP_HERO_MASCOT, false);
        assert_eq!(active_loops(), 1);
        set_loop_active(LOOP_FIREFLIES, false);
        assert_eq!(active_loops(), 0);
    }

    #[test]
    fn load_watchdog_expires_only_after_8_seconds() {
        let mut wd = LoadWatchdog {
            shop: Some(10.0),
            product: Some(15.0),
            ..LoadWatchdog::default()
        };
        let early = wd.take_expired(17.9, LOAD_WATCHDOG_SECS);
        assert!(!early.any());
        let hit = wd.take_expired(18.0, LOAD_WATCHDOG_SECS);
        assert!(hit.shop);
        assert!(!hit.product);
        assert!(wd.shop.is_none());
        assert_eq!(wd.product, Some(15.0));
    }

    #[test]
    fn summary_line_contains_all_required_perf_fields() {
        let summary = FrameSummary {
            samples: 30,
            p50_ms: 11.2,
            p95_ms: 16.4,
            max_ms: 24.0,
            over_50ms: 0,
        };
        let img = crate::images::ImageStats {
            mem_hits: 12,
            disk_hits: 4,
            network_fetches: 3,
            misses: 7,
            cancelled: 2,
            queue_depth: 1,
            mem_used_bytes: 18 * 1024 * 1024,
        };
        let line = format_summary_line("/shop", summary, img, "dock+search", 0);
        assert!(line.contains("route=/shop"));
        assert!(line.contains("p50=11.2ms"));
        assert!(line.contains("p95=16.4ms"));
        assert!(line.contains("q=1"));
        assert!(line.contains("hits=12m/4d/7miss"));
        assert!(line.contains("backdrop=dock+search"));
        assert!(line.contains("loops=0"));
    }

    #[test]
    fn perf_budget_enforces_zero_idle_loops_and_no_backdrop_capture() {
        BACKDROP_REFRACT_ACTIVE.store(false, Ordering::Relaxed);
        assert_eq!(backdrop_label(), "opaque");
        assert!(idle_budget_satisfied(0));
        assert!(!idle_budget_satisfied(1));
    }

    #[test]
    fn frame_tracker_ignores_nan_negative_zero_and_huge_samples() {
        let mut tracker = FrameTracker::default();
        for bad in [f64::NAN, -5.0, 0.0, f64::INFINITY, 9_999.0] {
            tracker.record_ms(bad);
        }
        assert_eq!(tracker.summary().samples, 0);
        tracker.record_ms(16.0);
        assert_eq!(tracker.summary().samples, 1);
    }
}
