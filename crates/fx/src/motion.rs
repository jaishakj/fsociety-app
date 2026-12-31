//! Retargetable motion values, tokens, and frame scheduler for UI choreography.

use crate::{clamp01, cubic_bezier, Ease};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

/// Maximum frame delta accepted by a motion step (1/30 s) so a dropped frame
/// never causes a physics lurch on resume.
pub const MAX_FRAME_DT: f32 = 1.0 / 30.0;

/// Maximum substep duration for spring integration (1/240 s) so stiff springs
/// (700-900) remain stable at both 60 Hz and 30 Hz.
pub const MAX_SPRING_SUBSTEP_DT: f32 = 1.0 / 240.0;

/// Default settle threshold for pixel-space translations.
pub const DEFAULT_VALUE_EPSILON: f32 = 0.5;
/// Default settle velocity threshold for pixel-space translations (px/s).
pub const DEFAULT_VELOCITY_EPSILON: f32 = 0.5;

/// Default settle threshold for unit-range animations (opacity, scale, progress).
pub const UNIT_VALUE_EPSILON: f32 = 0.001;
/// Default settle velocity threshold for unit-range animations (units/s).
pub const UNIT_VELOCITY_EPSILON: f32 = 0.005;

/// Global reduced-motion flag mirrored from app settings (and, in the future,
/// optionally Android system settings).
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);

pub fn set_global_reduced_motion(enabled: bool) {
    REDUCED_MOTION.store(enabled, Ordering::Relaxed);
}

pub fn is_global_reduced_motion() -> bool {
    REDUCED_MOTION.load(Ordering::Relaxed)
}

/// Critically damped or underdamped spring specification (unit mass = 1.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSpec {
    pub damping_ratio: f32,
    pub stiffness: f32,
}

impl SpringSpec {
    pub const fn new(damping_ratio: f32, stiffness: f32) -> Self {
        Self {
            damping_ratio,
            stiffness,
        }
    }

    /// Integrate one clamped frame delta using substeps of at most `1/240 s`.
    pub fn step(self, mut value: f32, mut velocity: f32, target: f32, dt: f32) -> (f32, f32) {
        let clamped_dt = if dt.is_finite() {
            dt.clamp(0.0, MAX_FRAME_DT)
        } else {
            0.0
        };
        if clamped_dt <= 0.0 {
            return (value, velocity);
        }
        let stiffness = self.stiffness.max(0.0);
        let damping = 2.0 * self.damping_ratio.max(0.0) * stiffness.sqrt();
        let steps = (clamped_dt / MAX_SPRING_SUBSTEP_DT).ceil().max(1.0) as usize;
        let h = clamped_dt / steps as f32;
        for _ in 0..steps {
            let accel = stiffness * (target - value) - damping * velocity;
            velocity += accel * h;
            value += velocity * h;
        }
        (value, velocity)
    }
}

/// Deterministic timed tween specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TweenSpec {
    pub duration_ms: u32,
    pub ease: Ease,
}

impl TweenSpec {
    pub const fn new(duration_ms: u32, ease: Ease) -> Self {
        Self { duration_ms, ease }
    }
}

/// Motion driver specification for a [`MotionValue`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotionSpec {
    Spring(SpringSpec),
    Tween(TweenSpec),
}

/// FastOutSlowIn cubic-bezier (0.4, 0.0, 0.2, 1.0) used for fades and reveals.
pub fn fast_out_slow_in(progress: f32) -> f32 {
    cubic_bezier(progress, 0.4, 0.0, 0.2, 1.0)
}

/// Named motion tokens (single source of truth; avoid magic durations in screens).
pub mod tokens {
    use super::{Ease, SpringSpec, TweenSpec};

    /// Pushed pages only (180 ms, FastOutSlowIn). Tab swaps are instant.
    pub const PAGE_FADE: TweenSpec = TweenSpec::new(180, Ease::FastOutSlowIn);
    /// Small chrome/text crossfades (160 ms, within 150-200 ms).
    pub const FADE_SMALL: TweenSpec = TweenSpec::new(160, Ease::FastOutSlowIn);
    /// Medium surface/content crossfades (240 ms, within 220-260 ms).
    pub const FADE_MEDIUM: TweenSpec = TweenSpec::new(240, Ease::FastOutSlowIn);
    /// Large surface transitions (360 ms, within 320-420 ms; max normal UI is 450 ms).
    pub const FADE_LARGE: TweenSpec = TweenSpec::new(360, Ease::FastOutSlowIn);
    /// Decoded image reveal crossfade from placeholder (200 ms).
    pub const IMAGE_CROSSFADE: TweenSpec = TweenSpec::new(200, Ease::FastOutSlowIn);
    /// Reduced-motion short linear fade for fades that should not hard-cut (120 ms).
    pub const REDUCED_MOTION_FADE: TweenSpec = TweenSpec::new(120, Ease::Linear);
    /// Shared skeleton shimmer sweep duration in milliseconds (1400 ms linear).
    pub const SHIMMER_DURATION_MS: u32 = 1400;

    /// Large surface travel: sheets, product open, shared-element flight (~0.45 s, no bounce).
    pub const SPRING_SHEET: SpringSpec = SpringSpec::new(1.0, 195.0);
    /// Selection chrome: dock pill, segmented control, chip travel (one soft overshoot).
    pub const SPRING_SELECT: SpringSpec = SpringSpec::new(0.72, 320.0);
    /// Press scale in/out (stiff, critically damped).
    pub const SPRING_PRESS: SpringSpec = SpringSpec::new(1.0, 900.0);
    /// Menus, popovers, and search panel (within 0.72-1.0 / 420-600).
    pub const SPRING_MENU: SpringSpec = SpringSpec::new(0.84, 480.0);
    /// Pager/gallery settle and swipe-row return (critically damped).
    pub const SPRING_SETTLE: SpringSpec = SpringSpec::new(1.0, 400.0);
    /// Settings switch thumb travel (0.78 / 700).
    pub const SPRING_SWITCH: SpringSpec = SpringSpec::new(0.78, 700.0);
    /// Segmented control sliding pill (0.8 / 400).
    pub const SPRING_SEGMENT: SpringSpec = SpringSpec::new(0.8, 400.0);
}

/// An interruptible animated scalar value supporting velocity-preserving retargeting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionValue {
    value: f32,
    velocity: f32,
    target: f32,
    spec: MotionSpec,
    value_epsilon: f32,
    velocity_epsilon: f32,
    tween_from: f32,
    tween_elapsed: f32,
    settled: bool,
}

impl MotionValue {
    /// Create a settled pixel-space value driven by a spring.
    pub fn spring(initial: f32, spec: SpringSpec) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            spec: MotionSpec::Spring(spec),
            value_epsilon: DEFAULT_VALUE_EPSILON,
            velocity_epsilon: DEFAULT_VELOCITY_EPSILON,
            tween_from: initial,
            tween_elapsed: 0.0,
            settled: true,
        }
    }

    /// Create a settled pixel-space value driven by a tween.
    pub fn tween(initial: f32, spec: TweenSpec) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            spec: MotionSpec::Tween(spec),
            value_epsilon: DEFAULT_VALUE_EPSILON,
            velocity_epsilon: DEFAULT_VELOCITY_EPSILON,
            tween_from: initial,
            tween_elapsed: 0.0,
            settled: true,
        }
    }

    /// Create a settled unit-range (`0..1`) value driven by a spring.
    pub fn unit_spring(initial: f32, spec: SpringSpec) -> Self {
        Self::spring(initial, spec).with_tolerance(UNIT_VALUE_EPSILON, UNIT_VELOCITY_EPSILON)
    }

    /// Create a settled unit-range (`0..1`) value driven by a tween.
    pub fn unit_tween(initial: f32, spec: TweenSpec) -> Self {
        Self::tween(initial, spec).with_tolerance(UNIT_VALUE_EPSILON, UNIT_VELOCITY_EPSILON)
    }

    /// Override settle thresholds (value epsilon and velocity epsilon).
    pub fn with_tolerance(mut self, value_epsilon: f32, velocity_epsilon: f32) -> Self {
        self.value_epsilon = value_epsilon.max(0.0);
        self.velocity_epsilon = velocity_epsilon.max(0.0);
        self
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn spec(&self) -> MotionSpec {
        self.spec
    }

    pub fn is_settled(&self) -> bool {
        self.settled
    }

    /// Snap immediately to the current target and clear velocity.
    pub fn snap(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
        self.tween_from = self.target;
        self.tween_elapsed = 0.0;
        self.settled = true;
    }

    /// Set position directly (e.g. 1:1 finger tracking), halting motion cleanly.
    pub fn set_immediate(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
        self.tween_from = value;
        self.tween_elapsed = 0.0;
        self.settled = true;
    }

    /// Retarget while preserving current `value` and `velocity`.
    pub fn set_target(&mut self, target: f32) {
        if (self.target - target).abs() <= self.value_epsilon
            && (self.value - target).abs() <= self.value_epsilon
            && self.velocity.abs() <= self.velocity_epsilon
        {
            self.target = target;
            self.snap();
            return;
        }
        self.target = target;
        if matches!(self.spec, MotionSpec::Tween(_)) {
            self.tween_from = self.value;
            self.tween_elapsed = 0.0;
        }
        self.settled = false;
    }

    /// Switch motion spec and retarget while preserving current `value` and `velocity`.
    pub fn retarget(&mut self, target: f32, spec: MotionSpec) {
        self.spec = spec;
        self.set_target(target);
    }

    /// Hand a release velocity (e.g. from finger lift) into a spring toward `target`.
    pub fn release(&mut self, target: f32, velocity: f32, spec: SpringSpec) {
        self.spec = MotionSpec::Spring(spec);
        self.velocity = velocity;
        self.target = target;
        if (self.value - target).abs() <= self.value_epsilon
            && self.velocity.abs() <= self.velocity_epsilon
        {
            self.snap();
        } else {
            self.settled = false;
        }
    }

    /// Advance the animation by `dt` seconds. Returns `true` if still active.
    pub fn step(&mut self, dt: f32, reduced_motion: bool) -> bool {
        if self.settled {
            return false;
        }
        if reduced_motion {
            self.snap();
            return false;
        }
        let clamped_dt = if dt.is_finite() {
            dt.clamp(0.0, MAX_FRAME_DT)
        } else {
            0.0
        };
        match self.spec {
            MotionSpec::Spring(spec) => {
                let (next_val, next_vel) =
                    spec.step(self.value, self.velocity, self.target, clamped_dt);
                self.value = next_val;
                self.velocity = next_vel;
                if (self.value - self.target).abs() <= self.value_epsilon
                    && self.velocity.abs() <= self.velocity_epsilon
                {
                    self.snap();
                    return false;
                }
                true
            }
            MotionSpec::Tween(spec) => {
                let duration_secs = spec.duration_ms as f32 / 1000.0;
                self.tween_elapsed += clamped_dt;
                if duration_secs <= 0.0 || self.tween_elapsed >= duration_secs {
                    self.snap();
                    return false;
                }
                let progress = clamp01(self.tween_elapsed / duration_secs);
                let next_val =
                    self.tween_from + (self.target - self.tween_from) * spec.ease.sample(progress);
                self.velocity = if clamped_dt > 1e-6 {
                    (next_val - self.value) / clamped_dt
                } else {
                    0.0
                };
                self.value = next_val;
                true
            }
        }
    }
}

/// Identifier for a registered [`MotionValue`] inside [`MotionScheduler`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MotionId(pub u64);

/// Single frame scheduler that ticks only currently unsettled [`MotionValue`]s
/// and reports when all values have settled so callers stop requesting frames.
#[derive(Clone, Debug, Default)]
pub struct MotionScheduler {
    values: BTreeMap<MotionId, MotionValue>,
    active: Vec<MotionId>,
    reduced_motion: bool,
}

impl MotionScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_reduced_motion(&mut self, enabled: bool) {
        self.reduced_motion = enabled;
        set_global_reduced_motion(enabled);
        if enabled {
            for id in self.active.drain(..) {
                if let Some(value) = self.values.get_mut(&id) {
                    value.snap();
                }
            }
        }
    }

    pub fn reduced_motion(&self) -> bool {
        self.reduced_motion
    }

    /// Insert or replace a motion value. Marks it active only if unsettled.
    pub fn insert(&mut self, id: MotionId, mut value: MotionValue) {
        if self.reduced_motion && !value.is_settled() {
            value.snap();
        }
        let is_active = !value.is_settled();
        self.values.insert(id, value);
        if is_active {
            self.mark_active(id);
        } else {
            self.active.retain(|active_id| *active_id != id);
        }
    }

    /// Retarget an existing motion value, preserving its current value and velocity.
    pub fn retarget(&mut self, id: MotionId, target: f32) -> bool {
        let Some(value) = self.values.get_mut(&id) else {
            return false;
        };
        value.set_target(target);
        if self.reduced_motion {
            value.snap();
        }
        let is_active = !value.is_settled();
        if is_active {
            self.mark_active(id);
        }
        is_active
    }

    /// Retarget an existing value with a new spec while preserving value and velocity.
    pub fn retarget_with(&mut self, id: MotionId, target: f32, spec: MotionSpec) -> bool {
        let Some(value) = self.values.get_mut(&id) else {
            return false;
        };
        value.retarget(target, spec);
        if self.reduced_motion {
            value.snap();
        }
        let is_active = !value.is_settled();
        if is_active {
            self.mark_active(id);
        }
        is_active
    }

    /// Hand a release velocity into a spring target.
    pub fn release(&mut self, id: MotionId, target: f32, velocity: f32, spec: SpringSpec) -> bool {
        let Some(value) = self.values.get_mut(&id) else {
            return false;
        };
        value.release(target, velocity, spec);
        if self.reduced_motion {
            value.snap();
        }
        let is_active = !value.is_settled();
        if is_active {
            self.mark_active(id);
        }
        is_active
    }

    /// Set a value directly for 1:1 finger tracking and remove it from active ticks.
    pub fn set_immediate(&mut self, id: MotionId, value: f32) -> bool {
        let Some(entry) = self.values.get_mut(&id) else {
            return false;
        };
        entry.set_immediate(value);
        self.active.retain(|active_id| *active_id != id);
        true
    }

    pub fn get(&self, id: MotionId) -> Option<&MotionValue> {
        self.values.get(&id)
    }

    pub fn value(&self, id: MotionId) -> Option<f32> {
        self.values.get(&id).map(MotionValue::value)
    }

    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    pub fn is_idle(&self) -> bool {
        self.active.is_empty()
    }

    /// Tick all active values by `dt` seconds. Returns `true` if at least one
    /// value remains unsettled and the caller should request another frame.
    pub fn tick(&mut self, dt: f32) -> bool {
        let reduced = self.reduced_motion;
        self.active.retain(|id| {
            let Some(value) = self.values.get_mut(id) else {
                return false;
            };
            value.step(dt, reduced)
        });
        !self.active.is_empty()
    }

    fn mark_active(&mut self, id: MotionId) {
        if !self.active.contains(&id) {
            self.active.push(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tokens::*;
    use super::*;

    #[test]
    fn retarget_preserves_current_value_and_velocity() {
        let mut mv = MotionValue::spring(0.0, SPRING_SELECT);
        mv.set_target(100.0);
        for _ in 0..5 {
            assert!(mv.step(1.0 / 60.0, false));
        }
        let mid_value = mv.value();
        let mid_velocity = mv.velocity();
        assert!(mid_value > 0.0 && mid_value < 100.0);
        assert!(mid_velocity > 0.0);

        mv.set_target(0.0);
        assert_eq!(mv.value(), mid_value);
        assert_eq!(mv.velocity(), mid_velocity);
        assert!(!mv.is_settled());
    }

    #[test]
    fn stiff_spring_is_stable_and_settles_at_60hz_and_30hz() {
        for (hz, max_frames) in [(60.0f32, 120), (30.0f32, 60)] {
            let dt = 1.0 / hz;
            let mut mv = MotionValue::spring(0.0, SPRING_PRESS);
            mv.set_target(100.0);
            let mut settled = false;
            for _ in 0..max_frames {
                let active = mv.step(dt, false);
                assert!(mv.value().is_finite());
                assert!(
                    mv.value() <= 100.5,
                    "critically damped spring overshot: {}",
                    mv.value()
                );
                if !active {
                    settled = true;
                    break;
                }
            }
            assert!(settled, "SPRING_PRESS failed to settle at {hz} Hz");
            assert_eq!(mv.value(), 100.0);
            assert_eq!(mv.velocity(), 0.0);
            assert!(mv.is_settled());
        }
    }

    #[test]
    fn settle_snaps_exactly_and_scheduler_stops_when_idle() {
        let mut scheduler = MotionScheduler::new();
        let id = MotionId(1);
        scheduler.insert(id, MotionValue::spring(0.0, SPRING_SETTLE));
        assert!(scheduler.is_idle());
        assert!(scheduler.retarget(id, 200.0));
        assert_eq!(scheduler.active_count(), 1);

        let mut still_running = true;
        for _ in 0..180 {
            still_running = scheduler.tick(1.0 / 60.0);
            if !still_running {
                break;
            }
        }
        assert!(!still_running);
        assert!(scheduler.is_idle());
        assert_eq!(scheduler.active_count(), 0);
        assert_eq!(scheduler.value(id), Some(200.0));
    }

    #[test]
    fn reduced_motion_snaps_springs_and_tweens_immediately() {
        let mut spring = MotionValue::spring(0.0, SPRING_SHEET);
        spring.set_target(320.0);
        assert!(!spring.step(1.0 / 60.0, true));
        assert_eq!(spring.value(), 320.0);
        assert_eq!(spring.velocity(), 0.0);
        assert!(spring.is_settled());

        let mut tween = MotionValue::unit_tween(0.0, PAGE_FADE);
        tween.set_target(1.0);
        assert!(!tween.step(1.0 / 60.0, true));
        assert_eq!(tween.value(), 1.0);
        assert!(tween.is_settled());

        let mut scheduler = MotionScheduler::new();
        let id = MotionId(42);
        scheduler.insert(id, MotionValue::spring(0.0, SPRING_SELECT));
        scheduler.retarget(id, 120.0);
        scheduler.set_reduced_motion(true);
        assert!(scheduler.is_idle());
        assert_eq!(scheduler.value(id), Some(120.0));
    }

    #[test]
    fn dt_clamp_prevents_large_dropped_frame_lurch() {
        let mut normal = MotionValue::spring(0.0, SPRING_SHEET);
        let mut huge_dt = MotionValue::spring(0.0, SPRING_SHEET);
        normal.set_target(200.0);
        huge_dt.set_target(200.0);

        normal.step(MAX_FRAME_DT, false);
        huge_dt.step(1.5, false);

        assert_eq!(normal.value(), huge_dt.value());
        assert_eq!(normal.velocity(), huge_dt.velocity());
    }

    #[test]
    fn tween_computes_velocity_for_mid_flight_spring_handoff() {
        let mut mv = MotionValue::unit_tween(0.0, PAGE_FADE);
        mv.set_target(1.0);
        assert!(mv.step(0.06, false));
        let v_before = mv.velocity();
        assert!(v_before > 0.0);
        mv.retarget(0.0, MotionSpec::Spring(SPRING_MENU));
        assert_eq!(mv.velocity(), v_before);
    }

    #[test]
    fn fast_out_slow_in_endpoints_match_unit_curve() {
        assert_eq!(fast_out_slow_in(0.0), 0.0);
        assert_eq!(fast_out_slow_in(1.0), 1.0);
        assert!(fast_out_slow_in(0.5) > 0.7);
    }

    #[test]
    fn spring_and_motion_value_ignore_nan_and_negative_dt() {
        let mut mv = MotionValue::spring(5.0, SPRING_SELECT);
        mv.set_target(10.0);
        assert!(mv.step(f32::NAN, false));
        assert!(mv.value().is_finite());
        assert!(mv.velocity().is_finite());
        assert!(mv.step(-1.0, false));
        assert_eq!(mv.value(), 5.0);
    }
}
