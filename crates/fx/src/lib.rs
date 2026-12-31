//! Deterministic animation primitives used by the native port.

use chrono::{DateTime, FixedOffset};

pub mod motion;
pub use motion::{
    fast_out_slow_in, is_global_reduced_motion, set_global_reduced_motion, tokens, MotionId,
    MotionScheduler, MotionSpec, MotionValue, SpringSpec, TweenSpec, DEFAULT_VALUE_EPSILON,
    DEFAULT_VELOCITY_EPSILON, MAX_FRAME_DT, MAX_SPRING_SUBSTEP_DT, UNIT_VALUE_EPSILON,
    UNIT_VELOCITY_EPSILON,
};

pub fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn power3_out(progress: f32) -> f32 {
    let t = clamp01(progress);
    1.0 - (1.0 - t).powi(3)
}

pub fn power2_in_out(progress: f32) -> f32 {
    let t = clamp01(progress);
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
    }
}

pub fn power2_in(progress: f32) -> f32 {
    let t = clamp01(progress);
    t * t
}

pub fn power1_out(progress: f32) -> f32 {
    let t = clamp01(progress);
    1.0 - (1.0 - t).powi(2)
}

/// Evaluate a CSS cubic-bezier easing, solving the x curve with bisection.
pub fn cubic_bezier(progress: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = clamp01(progress);
    if x == 0.0 || x == 1.0 {
        return x;
    }
    let sample = |t: f32, a: f32, b: f32| {
        let inv = 1.0 - t;
        3.0 * inv * inv * t * a + 3.0 * inv * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if sample(mid, x1, x2) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    sample((lo + hi) * 0.5, y1, y2)
}

pub fn ease_out_soft(progress: f32) -> f32 {
    cubic_bezier(progress, 0.16, 1.0, 0.3, 1.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    Linear,
    Power3Out,
    Power1Out,
    Power2In,
    Power2InOut,
    CssEaseInOut,
    OutSoft,
    FastOutSlowIn,
}

impl Ease {
    pub fn sample(self, progress: f32) -> f32 {
        match self {
            Self::Linear => clamp01(progress),
            Self::Power3Out => power3_out(progress),
            Self::Power1Out => power1_out(progress),
            Self::Power2In => power2_in(progress),
            Self::Power2InOut => power2_in_out(progress),
            Self::CssEaseInOut => cubic_bezier(progress, 0.42, 0.0, 0.58, 1.0),
            Self::OutSoft => ease_out_soft(progress),
            Self::FastOutSlowIn => fast_out_slow_in(progress),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireflySpec {
    pub x_percent: f32,
    pub y_percent: f32,
    pub drift_x: f32,
    pub drift_y: f32,
    pub duration: f32,
    pub delay: f32,
    pub size: f32,
    pub glow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireflyFrame {
    pub x_percent: f32,
    pub y_percent: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub opacity: f32,
    pub scale: f32,
    pub size: f32,
    pub glow: f32,
}

impl FireflySpec {
    /// Exact deterministic field parameters from `FireflyField.tsx`.
    pub fn at(index: usize) -> Self {
        let i = index as i32;
        Self {
            x_percent: (4 + ((i * 47) % 92)) as f32,
            y_percent: (5 + ((i * 61) % 88)) as f32,
            drift_x: ((i * 17) % 65 - 32) as f32,
            drift_y: ((i * 29) % 55 - 27) as f32,
            duration: 13.0 + (index % 6) as f32 * 2.0,
            delay: -((index % 8) as f32 * 1.4),
            size: 2.0 + (index % 2) as f32,
            glow: (8 + ((i * 7) % 10)) as f32,
        }
    }

    /// Sample the CSS 0/48/100% keyframes and alternate direction. Pass a
    /// frozen `elapsed` value while paused to resume without a time jump.
    pub fn sample(self, elapsed: f32) -> FireflyFrame {
        let elapsed = if elapsed.is_finite() { elapsed } else { 0.0 };
        let duration = self.duration.max(0.001);
        let local = (elapsed - self.delay).max(0.0);
        let iteration = (local / duration).floor() as u64;
        let mut phase = (local % duration) / duration;
        if iteration % 2 == 1 {
            phase = 1.0 - phase;
        }

        let (from, to, segment_progress) = if phase <= 0.48 {
            (
                (0.12, 0.0, 0.0, 0.72),
                (0.68, 0.55, 0.7, 1.08),
                phase / 0.48,
            )
        } else {
            (
                (0.68, 0.55, 0.7, 1.08),
                (0.28, 1.0, 1.0, 0.84),
                (phase - 0.48) / 0.52,
            )
        };
        let p = Ease::CssEaseInOut.sample(segment_progress);
        let mix = |a: f32, b: f32| a + (b - a) * p;
        FireflyFrame {
            x_percent: self.x_percent,
            y_percent: self.y_percent,
            offset_x: self.drift_x * mix(from.1, to.1),
            offset_y: self.drift_y * mix(from.2, to.2),
            opacity: mix(from.0, to.0),
            scale: mix(from.3, to.3),
            size: self.size,
            glow: self.glow,
        }
    }
}

pub fn firefly_field(elapsed: f32, paused_at: Option<f32>) -> [FireflyFrame; 18] {
    let sample_time = paused_at.unwrap_or(elapsed);
    std::array::from_fn(|index| FireflySpec::at(index).sample(sample_time))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Position {
    Seconds(f32),
    Relative(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub start: f32,
    pub duration: f32,
    pub from: f32,
    pub to: f32,
    pub ease: Ease,
}

impl Tween {
    pub fn sample(self, time: f32) -> f32 {
        let p = if self.duration <= 0.0 {
            if time >= self.start {
                1.0
            } else {
                0.0
            }
        } else {
            (time - self.start) / self.duration
        };
        self.from + (self.to - self.from) * self.ease.sample(p)
    }

    pub fn end(self) -> f32 {
        self.start + self.duration.max(0.0)
    }
}

/// Small timeline with absolute seconds and `+=`-style relative positions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    tweens: Vec<Tween>,
    cursor: f32,
}

impl Timeline {
    pub fn add(&mut self, position: Position, duration: f32, from: f32, to: f32, ease: Ease) {
        let start = match position {
            Position::Seconds(seconds) => seconds.max(0.0),
            Position::Relative(offset) => (self.cursor + offset).max(0.0),
        };
        let tween = Tween {
            start,
            duration: duration.max(0.0),
            from,
            to,
            ease,
        };
        self.cursor = self.cursor.max(tween.end());
        self.tweens.push(tween);
        self.tweens.sort_by(|a, b| a.start.total_cmp(&b.start));
    }

    /// Return the latest starting tween's value. Overlapping tweens are retained;
    /// the caller may query a specific track separately when it needs channels.
    pub fn sample(&self, time: f32) -> Option<f32> {
        self.tweens
            .iter()
            .rev()
            .find(|tween| time >= tween.start)
            .map(|tween| tween.sample(time))
    }

    pub fn tweens(&self) -> &[Tween] {
        &self.tweens
    }

    pub fn duration(&self) -> f32 {
        self.tweens
            .iter()
            .map(|tween| tween.end())
            .fold(0.0, f32::max)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShowreelScene {
    pub opacity: f32,
    pub image_scale: f32,
    pub image_x_percent: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShowreelFrame {
    pub visible: bool,
    pub overlay_opacity: f32,
    pub logo_opacity: f32,
    pub logo_y: f32,
    pub logo_scale: f32,
    pub rule_scale_x: f32,
    pub progress: f32,
    pub scenes: [ShowreelScene; 3],
    pub outro_opacity: f32,
    pub outro_scale: f32,
}

/// Source-timed 15-second IntroShowreel choreography. Rendering remains the
/// caller's responsibility, so the same sampled values can drive any widget.
pub fn intro_showreel(time: f32, skipped: bool) -> ShowreelFrame {
    let t = if time.is_finite() { time.max(0.0) } else { 0.0 };
    let scene_starts = [1.2, 5.1, 9.1];
    let mut scenes = [ShowreelScene::default(); 3];
    for (index, start) in scene_starts.into_iter().enumerate() {
        let incoming = tween(t, start, 0.75, 0.0, 1.0, Ease::Power3Out);
        let outgoing = tween(t, start + 3.2, 0.58, 1.0, 0.0, Ease::Power1Out);
        let fade = if t < start {
            0.0
        } else if t < start + 3.2 {
            incoming
        } else {
            outgoing
        };
        let direction = if index % 2 == 0 { 1.0 } else { -1.0 };
        let image_progress = Ease::Linear.sample((t - start) / 4.0);
        let image_x_percent = if t <= start + 3.2 {
            direction * 2.0 * (1.0 - Ease::Power3Out.sample(image_progress))
        } else {
            tween(t, start + 3.2, 0.58, 0.0, -direction * 2.0, Ease::Power1Out)
        };
        scenes[index] = ShowreelScene {
            opacity: fade,
            image_scale: 1.12 + (1.0 - 1.12) * Ease::Power3Out.sample(image_progress),
            image_x_percent,
        };
    }

    let natural_opacity = if t < 14.62 {
        1.0
    } else {
        tween(t, 14.62, 0.38, 1.0, 0.0, Ease::Power2In)
    };
    let outro_progress = Ease::Power3Out.sample((t - 12.5) / 0.85);
    let frame = ShowreelFrame {
        visible: !skipped && t < 15.0,
        overlay_opacity: if skipped { 0.0 } else { natural_opacity },
        logo_opacity: tween(t, 0.0, 0.8, 0.0, 1.0, Ease::Power3Out),
        logo_y: 18.0 * (1.0 - Ease::Power3Out.sample(t / 0.8)),
        logo_scale: 0.96 + 0.04 * Ease::Power3Out.sample(t / 0.8),
        rule_scale_x: tween(t, 0.55, 0.8, 0.0, 1.0, Ease::Power2InOut),
        progress: (t / 15.0).clamp(0.0, 1.0),
        scenes,
        outro_opacity: outro_progress,
        outro_scale: 0.97 + 0.03 * outro_progress,
    };
    if skipped {
        ShowreelFrame {
            visible: false,
            ..frame
        }
    } else {
        frame
    }
}

fn tween(time: f32, start: f32, duration: f32, from: f32, to: f32, ease: Ease) -> f32 {
    let progress = if time < start {
        0.0
    } else {
        (time - start) / duration
    };
    from + (to - from) * ease.sample(progress)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchTilt {
    pub rotate_y_degrees: f32,
    pub rotate_x_degrees: f32,
    pub text_x: f32,
}

impl TouchTilt {
    /// Map touch position within the hero (-1..1 on each axis) to the web
    /// hero's maximum perspective tilt and text parallax.
    pub fn from_normalized_touch(x: f32, y: f32) -> Self {
        Self {
            rotate_y_degrees: x.clamp(-1.0, 1.0) * 6.0,
            rotate_x_degrees: -y.clamp(-1.0, 1.0) * 6.0,
            text_x: -x.clamp(-1.0, 1.0) * 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
}

impl Spring {
    /// One semi-implicit Euler step, with elapsed time capped to avoid a resume jump.
    pub fn step(self, position: f32, velocity: f32, target: f32, dt: f32) -> (f32, f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 1.0 / 30.0)
        } else {
            0.0
        };
        let mass = self.mass.max(0.001);
        let acceleration = (self.stiffness.max(0.0) * (target - position)
            - self.damping.max(0.0) * velocity)
            / mass;
        let velocity = velocity + acceleration * dt;
        (position + velocity * dt, velocity)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown {
    pub expired: bool,
    pub days: u64,
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
}

pub fn diwali_countdown(end_at: &str, now: DateTime<FixedOffset>) -> Option<Countdown> {
    let end = DateTime::parse_from_rfc3339(end_at).ok()?;
    let remaining_ms = (end - now).num_milliseconds().max(0) as u64;
    let remaining = remaining_ms / 1_000;
    Some(Countdown {
        expired: remaining_ms == 0,
        days: remaining / 86_400,
        hours: ((remaining % 86_400) / 3_600) as u8,
        minutes: ((remaining % 3_600) / 60) as u8,
        seconds: (remaining % 60) as u8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn easing_endpoints_and_midpoints_are_stable() {
        assert_eq!(power3_out(0.0), 0.0);
        assert_eq!(power3_out(1.0), 1.0);
        assert!((power3_out(0.5) - 0.875).abs() < 1e-6);
        assert_eq!(power2_in_out(0.0), 0.0);
        assert_eq!(power2_in_out(0.5), 0.5);
        assert_eq!(ease_out_soft(0.0), 0.0);
        assert!((ease_out_soft(1.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn timeline_supports_absolute_and_relative_positions_and_overlap() {
        let mut timeline = Timeline::default();
        timeline.add(Position::Seconds(0.0), 1.0, 0.0, 1.0, Ease::Linear);
        timeline.add(Position::Seconds(0.5), 1.0, 10.0, 20.0, Ease::Linear);
        timeline.add(Position::Relative(0.25), 0.5, 4.0, 8.0, Ease::Linear);
        assert_eq!(timeline.tweens()[2].start, 1.75);
        assert_eq!(timeline.duration(), 2.25);
        assert!((timeline.sample(0.75).unwrap() - 12.5).abs() < 1e-6);
    }

    #[test]
    fn spring_uses_stiffness_damping_and_mass() {
        let spring = Spring {
            stiffness: 380.0,
            damping: 30.0,
            mass: 0.5,
        };
        let (x1, v1) = spring.step(0.0, 0.0, 1.0, 1.0 / 60.0);
        let (x2, _) = spring.step(x1, v1, 1.0, 1.0 / 60.0);
        assert!(x1 > 0.0);
        assert!(x2 > x1);
    }

    #[test]
    fn intro_showreel_tracks_source_timing_and_skip() {
        let beginning = intro_showreel(0.0, false);
        assert!(beginning.visible);
        assert_eq!(beginning.logo_opacity, 0.0);
        let middle = intro_showreel(1.95, false);
        assert!(middle.scenes[0].opacity > 0.99);
        assert!(middle.progress > 0.12 && middle.progress < 0.14);
        assert!(!intro_showreel(3.0, true).visible);
        assert!(!intro_showreel(15.0, false).visible);
    }

    #[test]
    fn touch_tilt_clamps_at_the_web_hero_limits() {
        assert_eq!(
            TouchTilt::from_normalized_touch(1.5, -2.0),
            TouchTilt {
                rotate_y_degrees: 6.0,
                rotate_x_degrees: 6.0,
                text_x: -12.0,
            }
        );
    }

    #[test]
    fn firefly_layout_matches_source_and_pause_freezes_the_field() {
        let first = FireflySpec::at(0);
        assert_eq!(
            first,
            FireflySpec {
                x_percent: 4.0,
                y_percent: 5.0,
                drift_x: -32.0,
                drift_y: -27.0,
                duration: 13.0,
                delay: 0.0,
                size: 2.0,
                glow: 8.0,
            }
        );
        assert_eq!(firefly_field(2.0, Some(0.0)), firefly_field(0.0, None));
        assert_eq!(firefly_field(0.0, None).len(), 18);
    }

    #[test]
    fn diwali_countdown_splits_time_and_clamps_at_expiry() {
        let now = FixedOffset::east_opt(19_800)
            .unwrap()
            .with_ymd_and_hms(2026, 11, 7, 23, 59, 0)
            .unwrap();
        let countdown = diwali_countdown("2026-11-08T00:00:00+05:30", now).unwrap();
        assert_eq!(
            countdown,
            Countdown {
                expired: false,
                days: 0,
                hours: 0,
                minutes: 1,
                seconds: 0
            }
        );
        let after = now + chrono::Duration::minutes(2);
        assert_eq!(
            diwali_countdown("2026-11-08T00:00:00+05:30", after).unwrap(),
            Countdown {
                expired: true,
                days: 0,
                hours: 0,
                minutes: 0,
                seconds: 0,
            }
        );
        assert!(diwali_countdown("not a date", now).is_none());
    }

    #[test]
    fn fx_primitives_handle_nan_and_infinity_without_corrupting_output() {
        assert_eq!(clamp01(f32::NAN), 0.0);
        assert_eq!(clamp01(f32::INFINITY), 0.0);
        assert_eq!(clamp01(f32::NEG_INFINITY), 0.0);
        let firefly = FireflySpec::at(0).sample(f32::NAN);
        assert!(firefly.opacity.is_finite());
        assert!(firefly.scale.is_finite());
        let reel = intro_showreel(f32::NAN, false);
        assert!(reel.progress.is_finite());
        assert!(reel.overlay_opacity.is_finite());
        let spring = Spring {
            stiffness: 380.0,
            damping: 30.0,
            mass: 0.5,
        };
        let (x, v) = spring.step(1.0, 2.0, 3.0, f32::NAN);
        assert!(x.is_finite());
        assert!(v.is_finite());
    }
}
