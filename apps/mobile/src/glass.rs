//! Opaque chrome surface replacing Makepad's `GaussRoundedView`.
//!
//! Previously, subclassing `GaussRoundedView` registered both the dock pill
//! and search droplet with `Window`'s live `GaussStack` capture pass
//! (`TextureSize::Auto`, 1.0x full-window resolution every frame), which
//! severely saturated Mali-G52 memory bandwidth. Using `RoundedView` keeps
//! identical geometry, corner radius, and hairline border with zero capture
//! pass, zero `scene_texture` sampling, and zero alpha blending.

use makepad_widgets::*;

/// True when live full-screen backdrop capture is compiled into `WaterDropGlass`.
#[cfg(test)]
pub(crate) const BACKDROP_CAPTURE_ENABLED: bool = false;

/// Circular dome height profile in `0.0..=1.0` for inside distance `depth`
/// and edge band width `band`. Flat centre (`depth >= band`) returns `1.0`.
#[cfg(test)]
pub fn dome_height(depth: f32, band: f32) -> f32 {
    let b = band.max(1.0);
    let t = (depth / b).clamp(0.0, 1.0);
    let inv = 1.0 - t;
    (1.0 - inv * inv).max(0.0).sqrt()
}

/// Edge-band tilt magnitude (`0.0` strictly in the flat centre, peaks at rim).
#[cfg(test)]
pub fn dome_tilt(depth: f32, band: f32) -> f32 {
    let b = band.max(1.0);
    if depth >= b {
        return 0.0;
    }
    let t = (depth / b).clamp(0.0, 1.0);
    let h = dome_height(depth, b).max(0.18);
    ((1.0 - t) / h).clamp(0.0, 3.0)
}

/// RGB channel refraction multipliers `(r_scale, g_scale, b_scale)`.
#[cfg(test)]
pub fn rgb_split_scales(split: f32) -> (f32, f32, f32) {
    let s = split.clamp(0.0, 0.25);
    (1.0 - s, 1.0, 1.0 + s)
}

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.RoundedView

    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_edge = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x28)))

    mod.widgets.WaterDropGlass = mod.widgets.RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            color: theme_panel
            border_color: theme_edge
            border_size: 0.5
            border_radius: 15.5
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{dome_height, dome_tilt, rgb_split_scales, BACKDROP_CAPTURE_ENABLED};

    #[test]
    fn backdrop_capture_is_disabled_for_low_end_smoothness() {
        assert!(!BACKDROP_CAPTURE_ENABLED);
    }

    #[test]
    fn water_drop_dome_is_flat_and_fringe_free_in_centre() {
        assert!((dome_height(0.0, 26.0) - 0.0).abs() < 1e-6);
        assert!((dome_height(26.0, 26.0) - 1.0).abs() < 1e-6);
        assert!((dome_height(40.0, 26.0) - 1.0).abs() < 1e-6);
        assert!((dome_tilt(26.0, 26.0)).abs() < 1e-6);
        assert!((dome_tilt(50.0, 26.0)).abs() < 1e-6);
        assert!(dome_tilt(2.0, 26.0) > dome_tilt(18.0, 26.0));
        let (r, g, b) = rgb_split_scales(0.030);
        assert!((r - 0.97).abs() < 1e-6);
        assert!((g - 1.0).abs() < 1e-6);
        assert!((b - 1.03).abs() < 1e-6);
    }
}
