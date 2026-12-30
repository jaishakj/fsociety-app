//! Water-drop Liquid Glass material built on Makepad's `GaussRoundedView`.
//!
//! Backdrop route (Makepad rev `506ec051`, zero forked widgets):
//! - Subclassing `mod.widgets.GaussRoundedView` registers the widget with
//!   `Window`'s live `GaussStack` capture pass (`TextureSize::Auto`, 1.0x window
//!   resolution, refreshed live every frame during scroll — never a static
//!   snapshot).
//! - Texture slot 0 holds the **unblurred** `scene_texture`. Our shader reads
//!   slot 0 directly (`GLASS_BLUR = 0.0`) so the flat centre stays optically
//!   sharp with zero frost and zero milky wash.
//! - Refraction (`GLASS_REFRACTION = 6.5`) and RGB colour split
//!   (`GLASS_COLOUR_SPLIT = 0.030`) act strictly inside the circular-dome outer
//!   edge band (`GLASS_EDGE_THICKNESS = 26.0` points, capped on small capsules).
//! - Solid fallback (`opaque_surface = 1.0` for Reduced Motion, or
//!   `has_gauss == 0.0` under `MAKEPAD_NO_GAUSS=1`) keeps identical geometry with
//!   zero layout shift.

use makepad_widgets::*;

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
    use mod.widgets.GaussRoundedView

    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_edge = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.to_rgba_u32()))
    let glass_refraction = #(fsociety_theme::GLASS_REFRACTION)
    let glass_edge_thickness = #(fsociety_theme::GLASS_EDGE_THICKNESS)
    let glass_colour_split = #(fsociety_theme::GLASS_COLOUR_SPLIT)
    let glass_saturation = #(fsociety_theme::GLASS_SATURATION)
    let glass_tint = #(fsociety_theme::GLASS_TINT_ALPHA)

    mod.widgets.WaterDropGlass = mod.widgets.GaussRoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            corner_radius: 15.5
            blur_level: 0.0
            edge_blur_level: 0.0
            lensing_effect: 1.0
            lensing_strength: glass_refraction
            lensing_width: glass_edge_thickness
            diffraction_strength: glass_colour_split
            wet_saturation: uniform(glass_saturation)
            refraction_scale: uniform(1.0)
            tint_color: #ffffff
            tint_alpha: glass_tint
            fallback_color: theme_panel
            border_color: theme_edge
            border_alpha: 0.22
            border_width: 0.5
            rim_alpha: 0.42
            rim_width: 1.4
            inner_shadow_alpha: 0.14
            inner_shadow_band: 4.0
            shadow_color: #00000052
            shadow_alpha: 0.65
            shadow_radius: 16.0
            shadow_sigma: 6.0
            shadow_offset: vec2(0.0, 4.0)
            opaque_surface: 0.0

            sample_sharp: fn(uv: vec2) -> vec4 {
                let source_uv = vec2(uv.x, mix(uv.y, 1.0 - uv.y, self.source_y_flip))
                let safe_uv = clamp(source_uv, vec2(0.0, 0.0), vec2(1.0, 1.0))
                return self.scene_texture.sample(safe_uv)
            }

            boost_wet_saturation: fn(rgb: vec3, sat: float) -> vec3 {
                let luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722))
                return clamp(mix(vec3(luma, luma, luma), rgb, sat), vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            }

            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size3)
                sdf.box(
                    self.sdf_rect_pos.x
                    self.sdf_rect_pos.y
                    self.sdf_rect_size.x
                    self.sdf_rect_size.y
                    max(1.0, self.corner_radius)
                )
                if sdf.shape > -1.0 {
                    let m = self.shadow_radius
                    let o = self.shadow_offset + self.rect_shift
                    let sigma = mix(self.shadow_radius * 0.5, self.shadow_sigma, step(0.001, self.shadow_sigma))
                    let v = GaussShadow.rounded_box_shadow(
                        vec2(m) + o
                        self.rect_size2 + o
                        self.pos * (self.rect_size3 + vec2(m))
                        max(sigma, 0.5)
                        self.corner_radius * 2.0
                    )
                    sdf.clear(self.shadow_color * (v * self.shadow_alpha))
                }

                let screen_pos = self.rect_pos2 + self.pos * self.rect_size3

                // Fast solid chrome fallback: skip all 3 scene_texture taps, dome math,
                // saturation boost, inner shadow, and rim shading on opaque surfaces.
                if self.opaque_surface > 0.5 {
                    let noise = (Math.random_2d(screen_pos) - 0.5) * 0.002
                    sdf.fill_keep(vec4(self.fallback_color.rgb + noise, 1.0))
                    if self.border_width > 0.0 {
                        sdf.stroke(vec4(self.border_color.rgb, max(self.border_alpha, 0.16)), self.border_width)
                    }
                    return sdf.result * self.layer_opacity
                }

                // Water-drop cross-section: flat crystal-clear centre, curved
                // circular dome strictly inside the outer `T` point edge band.
                let depth = max(-sdf.shape, 0.0)
                let normal = self.rounded_edge_normal(sdf.shape)
                let band = min(max(self.lensing_width, 1.0), max(min(self.sdf_rect_size.x, self.sdf_rect_size.y) * 0.48, 1.0))
                let t = clamp(depth / band, 0.0, 1.0)
                let inv = 1.0 - t
                let dome_h = sqrt(max(1.0 - inv * inv, 0.0))
                let slope = clamp(inv / max(dome_h, 0.18), 0.0, 3.0)
                let in_band = 1.0 - step(band, depth)
                let live_mask = in_band * clamp(self.lensing_effect, 0.0, 1.0) * (1.0 - self.opaque_surface)

                // Displace inward & magnify strictly inside the edge band; zero in centre.
                let src = max(self.source_size, vec2(1.0, 1.0))
                let base_uv = clamp(screen_pos / src, vec2(0.0, 0.0), vec2(1.0, 1.0))
                let shift_px = self.lensing_strength * self.refraction_scale * slope * live_mask
                let offset = (normal * shift_px) / src

                // RGB colour split acts strictly along `offset` (zero fringe in flat centre).
                let split = clamp(self.diffraction_strength, 0.0, 0.25)
                let sr = self.sample_sharp(base_uv + offset * (1.0 - split))
                let sg = self.sample_sharp(base_uv + offset)
                let sb = self.sample_sharp(base_uv + offset * (1.0 + split))
                let wet_rgb = self.boost_wet_saturation(vec3(sr.r, sg.g, sb.b), self.wet_saturation)

                let fallback = vec4(self.fallback_color.rgb, 1.0)
                let transmitted = fallback.mix(vec4(wet_rgb, 1.0), self.has_gauss * (1.0 - self.opaque_surface))
                let material = transmitted.rgb.mix(self.tint_color.rgb, self.tint_alpha)

                // Subtle bottom inner shadow + crisp top-left specular hairline rim.
                let inner = (1.0 - smoothstep(0.0, max(self.inner_shadow_band, 0.01), depth))
                    * (0.25 + 0.75 * max(normal.y, 0.0))
                    * self.inner_shadow_alpha * (1.0 - self.opaque_surface)
                let light = normalize(vec2(-0.22, -1.0))
                let top_facing = pow(max(dot(normal, light), 0.0), 0.9)
                let bot_facing = pow(max(dot(normal, -light), 0.0), 1.4) * 0.35
                let rim = (1.0 - smoothstep(0.0, max(self.rim_width, 0.01), depth))
                    * (top_facing + bot_facing) * self.rim_alpha * (1.0 - self.opaque_surface)
                let shaded = (material * (1.0 - inner)).mix(vec3(1.0, 1.0, 1.0), clamp(rim, 0.0, 0.85))
                let noise = (Math.random_2d(screen_pos) - 0.5) * 0.002
                let fill_alpha = mix(0.92, 1.0, max(self.has_gauss, self.opaque_surface))
                sdf.fill_keep(vec4(shaded + noise, fill_alpha))

                if self.border_width > 0.0 {
                    let seal = mix(self.border_alpha, max(self.border_alpha, 0.16), self.opaque_surface)
                    sdf.stroke(vec4(self.border_color.rgb, seal), self.border_width)
                }
                return sdf.result * self.layer_opacity
            }
        }
    }
}

/// Toggle a `WaterDropGlass` (`GaussRoundedView`) surface between live
/// refraction and its identical-geometry solid fallback (Reduced Motion).
pub(crate) fn set_glass_opaque_surface(cx: &mut Cx, widget: &WidgetRef, opaque: bool) {
    let val = if opaque { 1.0_f32 } else { 0.0_f32 };
    if let Some(mut glass) = widget.borrow_mut::<GaussRoundedView>() {
        glass
            .draw_bg
            .draw_vars
            .set_uniform(cx, live_id!(opaque_surface), &[val]);
        glass.redraw(cx);
    }
}

/// Scale refraction strength live (for droplet lift on press/drag or fallback).
pub(crate) fn set_glass_refraction_scale(cx: &mut Cx, widget: &WidgetRef, scale: f32) {
    if let Some(mut glass) = widget.borrow_mut::<GaussRoundedView>() {
        glass.draw_bg.draw_vars.set_uniform(
            cx,
            live_id!(refraction_scale),
            &[scale.clamp(0.0, 2.0)],
        );
        glass.redraw(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{dome_height, dome_tilt, rgb_split_scales};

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
