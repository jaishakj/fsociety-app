//! Analytic SDF Liquid Glass chrome and adaptive quality governor.
//!
//! Full-screen backdrop capture is permanently banned in this repo: there is
//! no live window capture pass, no blur pass, and no texture sampling anywhere
//! in this module. Instead, `WaterDropGlass` renders one lightweight `DrawQuad`
//! per chrome element using an analytic rounded-rect SDF fragment shader
//! (polynomial `smoothstep` only; no `pow`, `exp`, or `log`).
//!
//! The centre is genuinely alpha see-through (`GLASS_CENTRE_ALPHA = 0.72`) over
//! normal Makepad alpha blending — **not** true optical refraction. Edge depth,
//! specular top/bottom rims, inner bottom shadow, a 0.5dp hairline, and a
//! subtle RGB-split rim tint fringe (`GLASS_COLOUR_SPLIT = 0.030`) are all
//! computed analytically from fragment coordinates and uniforms.

use makepad_widgets::*;

/// Permanently `false`: live full-screen backdrop capture is banned.
pub(crate) const BACKDROP_CAPTURE_ENABLED: bool = false;
const _: () = assert!(!BACKDROP_CAPTURE_ENABLED);

/// Maximum number of analytic glass chrome quads intended on screen at once.
pub(crate) const GLASS_QUAD_BUDGET: u32 = 8;
const _: () = assert!(GLASS_QUAD_BUDGET >= 2 && GLASS_QUAD_BUDGET <= 12);

/// Dark translucent centre alpha (`0.72`). Chosen to let scrolled content show
/// through via normal alpha blending while preserving readability of light
/// `PAPER` / `GLASS_EDGE_LIGHT` dock labels over bright product photography.
pub const GLASS_CENTRE_ALPHA: f32 = 0.72;
#[allow(dead_code)]
pub const GLASS_OPAQUE_ALPHA: f32 = 1.0;

/// Edge-band thickness (dp), sourced from theme tokens (`26.0`).
pub const GLASS_EDGE_BAND_DP: f32 = fsociety_theme::GLASS_EDGE_THICKNESS;

/// Per-channel RGB-split rim tint offset (`0.030`), sourced from theme tokens.
pub const GLASS_COLOUR_SPLIT: f32 = fsociety_theme::GLASS_COLOUR_SPLIT;

/// Subtle cool contrast/saturation-fake tint lift in the glass centre
/// (derived from `GLASS_SATURATION = 1.16` without sampling the backdrop).
#[allow(dead_code)]
pub const GLASS_SATURATION_LIFT: f32 = 0.06;

/// Specular rim and inner shadow strengths at rest (`press_lift = 0.0`).
#[allow(dead_code)]
pub const GLASS_SPECULAR_TOP_STRENGTH: f32 = 0.28;
#[allow(dead_code)]
pub const GLASS_SPECULAR_BOT_STRENGTH: f32 = 0.12;
#[allow(dead_code)]
pub const GLASS_INNER_SHADOW_STRENGTH: f32 = 0.30;
#[allow(dead_code)]
pub const GLASS_HAIRLINE_ALPHA: f32 = 0.22;
#[allow(dead_code)]
pub const GLASS_FRINGE_STRENGTH: f32 = 0.24;

// Adaptive quality governor thresholds.
pub const GOVERNOR_WINDOW_FRAMES: usize = 60;
pub const GOVERNOR_JANK_MS: f64 = 20.0;
pub const GOVERNOR_DOWNGRADE_JANK_RATIO: f64 = 0.15;
pub const GOVERNOR_UPGRADE_JANK_RATIO: f64 = 0.03;
pub const GOVERNOR_UPGRADE_STABLE_WINDOWS: u32 = 4;
pub const GOVERNOR_COOLDOWN_SECS: f64 = 5.0;
pub const GOVERNOR_EMA_ALPHA: f64 = 0.12;

const _: () = assert!(GOVERNOR_WINDOW_FRAMES == 60);
const _: () = assert!(GOVERNOR_JANK_MS > 16.0);
const _: () = assert!(GOVERNOR_DOWNGRADE_JANK_RATIO > GOVERNOR_UPGRADE_JANK_RATIO);
const _: () = assert!(GOVERNOR_UPGRADE_STABLE_WINDOWS >= 2);
const _: () = assert!(GOVERNOR_COOLDOWN_SECS > 0.0);

/// Analytic glass rendering quality tier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlassQualityTier {
    /// Full analytic SDF glass: translucent centre, specular rims, inner
    /// bottom shadow, hairline, and RGB-split chromatic fringe.
    #[default]
    Full,
    /// Cheaper analytic SDF glass: translucent centre, simplified rim, and
    /// hairline with chromatic fringe and inner shadow disabled.
    Reduced,
    /// Solid opaque fill (`PANEL`) with identical geometry and 0.5dp hairline.
    Opaque,
}

impl GlassQualityTier {
    /// Shader uniform value mapped to `DrawLiquidGlass.quality_tier`.
    pub const fn as_uniform(self) -> f32 {
        match self {
            Self::Full => 0.0,
            Self::Reduced => 1.0,
            Self::Opaque => 2.0,
        }
    }

    #[allow(dead_code)]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Full => "analytic-full",
            Self::Reduced => "analytic-reduced",
            Self::Opaque => "opaque",
        }
    }

    const fn downgrade(self) -> Self {
        match self {
            Self::Full => Self::Reduced,
            Self::Reduced | Self::Opaque => Self::Opaque,
        }
    }

    const fn upgrade(self) -> Self {
        match self {
            Self::Opaque => Self::Reduced,
            Self::Reduced | Self::Full => Self::Full,
        }
    }
}

/// Pure-Rust, zero-allocation adaptive quality governor.
///
/// Tracks a frame-time EMA and a 60-frame jank window (`>20ms`).
/// Downgrades quickly when jank ratio is `>=15%`; upgrades slowly only after
/// 4 consecutive stable windows (`<=3%` janky) and a cooldown period.
/// Reduced-motion, reduced-transparency, or low-memory overrides force `Opaque`.
#[derive(Clone, Debug, Default)]
pub struct GlassQualityGovernor {
    auto_tier: GlassQualityTier,
    reduced_motion: bool,
    reduced_transparency: bool,
    low_memory: bool,
    ema_ms: f64,
    ema_initialized: bool,
    window_frames: usize,
    window_janky: usize,
    last_jank_ratio: f64,
    stable_windows: u32,
    last_change_secs: Option<f64>,
}

impl GlassQualityGovernor {
    pub fn effective_tier(&self) -> GlassQualityTier {
        if self.reduced_motion || self.reduced_transparency || self.low_memory {
            GlassQualityTier::Opaque
        } else {
            self.auto_tier
        }
    }

    #[cfg(test)]
    pub fn ema_ms(&self) -> f64 {
        self.ema_ms
    }

    #[cfg(test)]
    pub fn last_jank_ratio(&self) -> f64 {
        self.last_jank_ratio
    }

    /// Update forced-opaque accessibility/system overrides.
    /// Returns `Some(new_tier)` if the effective tier changed.
    pub fn set_overrides(
        &mut self,
        now_secs: f64,
        reduced_motion: bool,
        reduced_transparency: bool,
        low_memory: bool,
    ) -> Option<GlassQualityTier> {
        let before = self.effective_tier();
        self.reduced_motion = reduced_motion;
        self.reduced_transparency = reduced_transparency;
        self.low_memory = low_memory;
        let after = self.effective_tier();
        if before != after {
            self.last_change_secs = Some(now_secs);
            self.stable_windows = 0;
            Some(after)
        } else {
            None
        }
    }

    /// Record one frame duration in milliseconds and the monotonic timestamp.
    /// Returns `Some(new_tier)` only when the effective quality tier changed.
    pub fn record_frame(&mut self, ms: f64, now_secs: f64) -> Option<GlassQualityTier> {
        if !ms.is_finite() || !now_secs.is_finite() || ms <= 0.0 || ms > 5_000.0 {
            return None;
        }
        if !self.ema_initialized {
            self.ema_ms = ms;
            self.ema_initialized = true;
        } else {
            self.ema_ms += GOVERNOR_EMA_ALPHA * (ms - self.ema_ms);
        }

        self.window_frames += 1;
        if ms > GOVERNOR_JANK_MS {
            self.window_janky += 1;
        }
        if self.window_frames < GOVERNOR_WINDOW_FRAMES {
            return None;
        }

        let jank_ratio = self.window_janky as f64 / self.window_frames as f64;
        self.last_jank_ratio = jank_ratio;
        self.window_frames = 0;
        self.window_janky = 0;

        let before = self.effective_tier();
        let cooldown_ready = self
            .last_change_secs
            .is_none_or(|last| now_secs - last >= GOVERNOR_COOLDOWN_SECS);

        if jank_ratio >= GOVERNOR_DOWNGRADE_JANK_RATIO {
            self.stable_windows = 0;
            let next = self.auto_tier.downgrade();
            if next != self.auto_tier && cooldown_ready {
                self.auto_tier = next;
                self.last_change_secs = Some(now_secs);
            }
        } else if jank_ratio <= GOVERNOR_UPGRADE_JANK_RATIO {
            self.stable_windows = self.stable_windows.saturating_add(1);
            if self.stable_windows >= GOVERNOR_UPGRADE_STABLE_WINDOWS && cooldown_ready {
                let next = self.auto_tier.upgrade();
                if next != self.auto_tier {
                    self.auto_tier = next;
                    self.last_change_secs = Some(now_secs);
                    self.stable_windows = 0;
                }
            }
        } else {
            // Dead-band hysteresis between 3% and 15%: reset upgrade streak.
            self.stable_windows = 0;
        }

        let after = self.effective_tier();
        (before != after).then_some(after)
    }
}

/// Polynomial smoothstep matching the fragment shader (no `pow`/`exp`/`log`).
#[cfg(test)]
pub fn smoothstep_poly(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = edge1 - edge0;
    if span.abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Analytic edge weight in `0.0..=1.0` for inside distance `depth` and `band`.
/// Strictly `1.0` at the outer rim (`depth = 0`) and `0.0` in the flat centre
/// (`depth >= band`).
#[cfg(test)]
pub fn edge_band_weight(depth: f32, band: f32) -> f32 {
    let b = band.max(1.0);
    1.0 - smoothstep_poly(0.0, 1.0, (depth / b).clamp(0.0, 1.0))
}

/// Analytic specular rim profile peaking at the outer rim and zero in centre.
#[cfg(test)]
pub fn specular_rim_profile(depth: f32, band: f32, press_lift: f32) -> f32 {
    let b = band.max(1.0);
    let t = (depth / b).clamp(0.0, 1.0);
    let rim = 1.0 - smoothstep_poly(0.0, 0.35, t);
    let lift = press_lift.clamp(0.0, 1.0);
    rim * GLASS_SPECULAR_TOP_STRENGTH * (1.0 + 0.55 * lift)
}

/// RGB channel edge-distance offsets `(r_offset, g_offset, b_offset)` in dp
/// scaled by `split * band` for analytic chromatic fringe (no texture fetch).
#[cfg(test)]
pub fn chromatic_fringe_offsets(split: f32, band: f32) -> (f32, f32, f32) {
    let s = split.clamp(0.0, 0.25);
    let b = band.max(1.0);
    (-s * b, 0.0, s * b)
}

script_mod! {
    use mod.prelude.widgets_internal.*

    let theme_tint = #(ScriptValue::from_color(fsociety_theme::GLASS_TINT.to_rgba_u32()))
    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_edge = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.to_rgba_u32()))

    set_type_default() do #(DrawLiquidGlass::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(theme_tint)
        opaque_color: uniform(theme_panel)
        border_color: uniform(theme_edge)
        border_size: uniform(0.5)
        border_radius: uniform(15.5)
        edge_band: uniform(26.0)
        colour_split: uniform(0.030)
        centre_alpha: uniform(0.72)
        quality_tier: uniform(0.0)
        press_lift: uniform(0.0)

        pixel: fn() {
            let size = max(self.rect_size, vec2(1.0, 1.0))
            let p_px = self.pos * size
            let half = size * 0.5
            let inset = self.border_size
            let r_max = max(min(half.x, half.y) - inset, 1.0)
            let r = min(self.border_radius, r_max)

            // Analytic rounded-rect signed distance field (aspect-correct px).
            let q = abs(p_px - half) - (half - vec2(r + inset, r + inset))
            let sd = length(max(q, vec2(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r
            let depth = max(-sd, 0.0)

            let sdf = Sdf2d.viewport(p_px)
            let box_w = max(size.x - inset * 2.0, 1.0)
            let box_h = max(size.y - inset * 2.0, 1.0)
            sdf.box_all(inset, inset, box_w, box_h, r, r, r, r)

            let tier = self.quality_tier
            let is_opaque = step(1.5, tier)
            let is_full = 1.0 - step(0.5, tier)
            let lift = clamp(self.press_lift, 0.0, 1.0)

            // Base tint with subtle cool lift to mimic contrast in dark chrome.
            var rgb = self.color.xyz + vec3(0.02, 0.025, 0.04) * 0.06 * (1.0 - is_opaque)
            var alpha = mix(self.centre_alpha, 1.0, is_opaque)

            if is_opaque < 0.5 {
                let band = max(self.edge_band, 1.0)
                let edge_t = clamp(depth / band, 0.0, 1.0)
                let ny = self.pos.y
                let top_mask = 1.0 - smoothstep(0.0, 0.55, ny)
                let bot_mask = smoothstep(0.45, 1.0, ny)

                // Specular top rim and softer bottom rim (rise with press_lift).
                let top_rim = (1.0 - smoothstep(0.0, 0.35, edge_t)) * top_mask
                let bot_rim = (1.0 - smoothstep(0.0, 0.55, edge_t)) * bot_mask
                let spec_boost = 1.0 + 0.55 * lift
                let rim_light = (top_rim * 0.28 + bot_rim * 0.12) * spec_boost
                rgb = rgb + self.border_color.xyz * rim_light
                alpha = clamp(alpha + (top_rim * 0.12 + bot_rim * 0.06) * (1.0 - is_opaque), 0.0, 1.0)

                if is_full > 0.5 {
                    // Inner bottom shadow for subtle lens depth.
                    let inner_band = smoothstep(0.04, 0.25, edge_t) * (1.0 - smoothstep(0.25, 0.90, edge_t))
                    let shadow = inner_band * bot_mask * 0.30 * (1.0 + 0.40 * lift)
                    rgb = rgb * (1.0 - shadow)

                    // Analytic RGB-split chromatic fringe along the rim (no texture fetch).
                    let shift = clamp(self.colour_split, 0.0, 0.25) * band
                    let t_r = clamp(max(depth - shift, 0.0) / band, 0.0, 1.0)
                    let t_g = edge_t
                    let t_b = clamp((depth + shift) / band, 0.0, 1.0)
                    let f_r = (1.0 - smoothstep(0.0, 0.38, t_r)) * top_mask
                    let f_g = (1.0 - smoothstep(0.0, 0.38, t_g)) * top_mask
                    let f_b = (1.0 - smoothstep(0.0, 0.38, t_b)) * top_mask
                    let fringe = vec3(f_r - f_g, 0.0, f_b - f_g) * 0.24 * (1.0 + 0.35 * lift)
                    rgb = clamp(rgb + fringe, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                }
            } else {
                rgb = self.opaque_color.xyz
            }

            let hairline_a = mix(0.22 + 0.12 * lift, 0.16, is_opaque)
            sdf.fill_keep(vec4(rgb, alpha))
            sdf.stroke(vec4(self.border_color.xyz, hairline_a), self.border_size)
            return sdf.result
        }
    }

    mod.widgets.WaterDropGlassBase = #(WaterDropGlassWidget::register_widget(vm))
    mod.widgets.WaterDropGlass = set_type_default() do mod.widgets.WaterDropGlassBase{
        width: Fill
        height: Fit
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawLiquidGlass {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    color: Vec4f,
    #[live]
    opaque_color: Vec4f,
    #[live]
    border_color: Vec4f,
    #[live]
    border_size: f32,
    #[live]
    border_radius: f32,
    #[live]
    edge_band: f32,
    #[live]
    colour_split: f32,
    #[live]
    centre_alpha: f32,
    #[live]
    quality_tier: f32,
    #[live]
    press_lift: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct WaterDropGlassWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawLiquidGlass,
    #[rust]
    area: Area,
}

impl WaterDropGlassWidget {
    pub fn set_quality_tier(&mut self, cx: &mut Cx, tier: GlassQualityTier) {
        let next = tier.as_uniform();
        if (self.draw_bg.quality_tier - next).abs() > 0.01 {
            self.draw_bg.quality_tier = next;
            self.area.redraw(cx);
        }
    }

    pub fn set_press_lift(&mut self, cx: &mut Cx, press_lift: f32) {
        let next = press_lift.clamp(0.0, 1.0);
        if (self.draw_bg.press_lift - next).abs() > 0.005 {
            self.draw_bg.press_lift = next;
            self.area.redraw(cx);
        }
    }
}

impl Widget for WaterDropGlassWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x > 1.0 && rect.size.y > 1.0 {
            self.draw_bg.edge_band = GLASS_EDGE_BAND_DP;
            self.draw_bg.colour_split = GLASS_COLOUR_SPLIT;
            self.draw_bg.centre_alpha = GLASS_CENTRE_ALPHA;
            self.draw_bg.draw_abs(cx, rect);
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

/// Apply the adaptive quality tier to a `WaterDropGlass` widget, redrawing once
/// only if the tier actually changed.
pub(crate) fn set_glass_quality_tier(cx: &mut Cx, widget: &WidgetRef, tier: GlassQualityTier) {
    if let Some(mut glass) = widget.borrow_mut::<WaterDropGlassWidget>() {
        glass.set_quality_tier(cx, tier);
    }
}

/// Modulate press/drag specular and shadow rise on a `WaterDropGlass` widget.
#[allow(dead_code)]
pub(crate) fn set_glass_press_lift(cx: &mut Cx, widget: &WidgetRef, press_lift: f32) {
    if let Some(mut glass) = widget.borrow_mut::<WaterDropGlassWidget>() {
        glass.set_press_lift(cx, press_lift);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_window(gov: &mut GlassQualityGovernor, frames_ms: f64, start_secs: f64) -> f64 {
        let mut t = start_secs;
        for _ in 0..GOVERNOR_WINDOW_FRAMES {
            t += frames_ms / 1000.0;
            let _ = gov.record_frame(frames_ms, t);
        }
        t
    }

    #[test]
    fn analytic_profile_is_flat_in_centre_and_peaks_at_rim() {
        assert!((edge_band_weight(0.0, 26.0) - 1.0).abs() < 1e-6);
        assert!((edge_band_weight(26.0, 26.0)).abs() < 1e-6);
        assert!((edge_band_weight(40.0, 26.0)).abs() < 1e-6);
        assert!(specular_rim_profile(1.0, 26.0, 0.0) > specular_rim_profile(8.0, 26.0, 0.0));
        assert!((specular_rim_profile(26.0, 26.0, 1.0)).abs() < 1e-6);
        assert!(specular_rim_profile(1.0, 26.0, 1.0) > specular_rim_profile(1.0, 26.0, 0.0));
        let (r, g, b) = chromatic_fringe_offsets(GLASS_COLOUR_SPLIT, GLASS_EDGE_BAND_DP);
        assert!((r + b).abs() < 1e-6);
        assert!(g.abs() < 1e-6);
        assert!((b - 0.78).abs() < 1e-4);
    }

    #[test]
    fn tier_uniform_mapping_matches_shader() {
        assert_eq!(GlassQualityTier::Full.as_uniform(), 0.0);
        assert_eq!(GlassQualityTier::Reduced.as_uniform(), 1.0);
        assert_eq!(GlassQualityTier::Opaque.as_uniform(), 2.0);
    }

    #[test]
    fn governor_downgrades_fast_at_15pct_jank() {
        let mut gov = GlassQualityGovernor::default();
        assert_eq!(gov.effective_tier(), GlassQualityTier::Full);
        let mut t = 0.0;
        let mut changed = None;
        for i in 0..GOVERNOR_WINDOW_FRAMES {
            let ms = if i < 9 { 24.0 } else { 12.0 }; // 9/60 = 15%
            t += 0.016;
            if let Some(next) = gov.record_frame(ms, t) {
                changed = Some(next);
            }
        }
        assert_eq!(changed, Some(GlassQualityTier::Reduced));
        assert_eq!(gov.effective_tier(), GlassQualityTier::Reduced);
        assert!(gov.last_jank_ratio() >= 0.15);
        assert!(gov.ema_ms() > 0.0);
    }

    #[test]
    fn governor_upgrades_slow_after_four_stable_windows_and_cooldown() {
        let mut gov = GlassQualityGovernor::default();
        let mut t = push_window(&mut gov, 25.0, 0.0);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Reduced);

        // Immediately send 3 stable windows: still Reduced.
        for _ in 0..3 {
            t = push_window(&mut gov, 12.0, t);
            assert_eq!(gov.effective_tier(), GlassQualityTier::Reduced);
        }
        // Advance past cooldown and send 4th stable window: upgrades to Full.
        t += GOVERNOR_COOLDOWN_SECS;
        let _ = push_window(&mut gov, 12.0, t);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Full);
    }

    #[test]
    fn governor_cooldown_prevents_flicker() {
        let mut gov = GlassQualityGovernor::default();
        let mut t = push_window(&mut gov, 25.0, 0.0);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Reduced);

        // Immediate second janky window inside 5s cooldown must NOT downgrade again.
        t = push_window(&mut gov, 25.0, t);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Reduced);

        // After cooldown expires, janky window downgrades to Opaque.
        t += GOVERNOR_COOLDOWN_SECS;
        let _ = push_window(&mut gov, 25.0, t);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Opaque);
    }

    #[test]
    fn governor_overrides_force_opaque() {
        let mut gov = GlassQualityGovernor::default();
        assert_eq!(
            gov.set_overrides(1.0, true, false, false),
            Some(GlassQualityTier::Opaque)
        );
        assert_eq!(gov.effective_tier(), GlassQualityTier::Opaque);
        assert_eq!(
            gov.set_overrides(2.0, false, true, false),
            None // still forced Opaque
        );
        assert_eq!(
            gov.set_overrides(3.0, false, false, true),
            None // still forced Opaque
        );
        assert_eq!(
            gov.set_overrides(4.0, false, false, false),
            Some(GlassQualityTier::Full)
        );
    }

    #[test]
    fn governor_ignores_nan_negative_inf_and_huge_frame_times() {
        let mut gov = GlassQualityGovernor::default();
        for bad_ms in [
            f64::NAN,
            -16.0,
            0.0,
            f64::INFINITY,
            f64::NEG_INFINITY,
            10_000.0,
        ] {
            for _ in 0..GOVERNOR_WINDOW_FRAMES {
                assert_eq!(gov.record_frame(bad_ms, 1.0), None);
            }
        }
        assert_eq!(gov.effective_tier(), GlassQualityTier::Full);
        assert_eq!(gov.ema_ms(), 0.0);
        assert_eq!(gov.record_frame(16.0, f64::NAN), None);
        assert_eq!(gov.effective_tier(), GlassQualityTier::Full);
    }
}
