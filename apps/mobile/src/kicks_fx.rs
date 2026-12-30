use fsociety_fx::TouchTilt;
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) const AMBIENT_MIN_FRAME_SECS: f64 = 1.0 / 30.0;
const SCROLL_PAUSE_WINDOW_SECS: f64 = 0.18;
static AMBIENT_PAUSED_UNTIL_BITS: AtomicU64 = AtomicU64::new(0);

/// Notify ambient loops that a scroll/transition is active so they pause cleanly
/// without jumping their shader clock on resume.
pub(crate) fn notify_scroll_activity(now: f64) {
    let until = now + SCROLL_PAUSE_WINDOW_SECS;
    AMBIENT_PAUSED_UNTIL_BITS.store(until.to_bits(), Ordering::Relaxed);
}

pub(crate) fn is_ambient_paused(now: f64) -> bool {
    let until = f64::from_bits(AMBIENT_PAUSED_UNTIL_BITS.load(Ordering::Relaxed));
    now < until
}

script_mod! {
    use mod.prelude.widgets_internal.*

    set_type_default() do #(DrawKicksStage::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        pulse: 0.0
        motion_scale: 1.0
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        mint_color: vec4(0.17, 0.90, 0.66, 1.0)
        violet_color: vec4(0.55, 0.36, 0.96, 1.0)
        magenta_color: vec4(1.0, 0.18, 0.58, 1.0)
        base_color: vec4(0.039, 0.047, 0.063, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(18.0, min(w, h) * 0.15)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let aspect = w / h
            let p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5)

            // Luminous cyber-editorial studio contrast wash (Volt top beam + Royal Violet rim).
            let top_beam = (1.0 - smoothstep(0.0, 0.88, length(uv - vec2(0.84, 0.24)))) * 0.26
            let center_aura = (1.0 - smoothstep(0.0, 0.62, length((uv - vec2(0.5, 0.56)) * vec2(1.0, 1.35)))) * 0.22
            let bot_left_wash = (1.0 - smoothstep(0.0, 0.85, length(uv - vec2(0.16, 0.86)))) * 0.28
            var col = self.base_color.xyz
                + self.volt_color.xyz * top_beam
                + self.violet_color.xyz * (bot_left_wash + center_aura * 0.55)

            // Perspective 3D cyber floor grid receding toward Kaiyo's sneakers (uv.y >= 0.72).
            if uv.y > 0.68 {
                let fy = max((uv.y - 0.66) * 2.9, 0.06)
                let gx = (uv.x - 0.5) / fy
                let gz = 1.0 / fy - t * 0.65
                let grid_x = 1.0 - smoothstep(0.0, 0.045, abs(fract(gx * 2.2) - 0.5))
                let grid_z = 1.0 - smoothstep(0.0, 0.055, abs(fract(gz * 0.75) - 0.5))
                let floor_fade = smoothstep(0.68, 0.88, uv.y) * (1.0 - smoothstep(0.92, 1.0, uv.y))
                let grid_glow = clamp(grid_x + grid_z, 0.0, 1.0) * floor_fade * (0.28 + self.pulse * 0.35)
                col = col + mix(self.volt_color.xyz, self.mint_color.xyz, 0.4) * grid_glow
            }

            // Smooth Nike-poster diagonal kinetic energy ribbons sweeping behind Kaiyo.
            let wave1 = sin(p.x * 2.4 + t * 1.35) * 0.16 + (p.x * -0.18) + 0.04
            let ribbon1 = 1.0 - smoothstep(0.010, 0.080, abs(p.y - wave1))
            let wave2 = cos(p.x * 2.0 - t * 1.05) * 0.17 + (p.x * 0.16) - 0.05
            let ribbon2 = 1.0 - smoothstep(0.010, 0.090, abs(p.y - wave2))
            col = col + self.volt_color.xyz * (ribbon1 * (0.28 + self.pulse * 0.38))
            col = col + self.violet_color.xyz * (ribbon2 * (0.28 + self.pulse * 0.25))

            // Floating 3D isometric faceted prism shards orbiting cleanly in upper/side depth.
            let s1_c = vec2(0.14, 0.46 + 0.025 * sin(t * 1.7))
            let s1_p = vec2((uv.x - s1_c.x) * aspect, uv.y - s1_c.y)
            let s1_d = abs(s1_p.x) + abs(s1_p.y) * 1.25
            let shard1 = 1.0 - smoothstep(0.032, 0.040, s1_d)
            let facet_mix = smoothstep(-0.002, 0.002, s1_p.x)
            let shard1_edge = smoothstep(0.036, 0.028, s1_d) * mix(0.24, 0.08, facet_mix)
            col = col + mix(self.violet_color.xyz, vec3(0.95, 0.98, 1.0), 0.45) * (shard1 * 0.22 + shard1_edge)

            let s2_c = vec2(0.87, 0.58 + 0.028 * cos(t * 1.45))
            let s2_p = vec2((uv.x - s2_c.x) * aspect, uv.y - s2_c.y)
            let s2_d = abs(s2_p.x) + abs(s2_p.y) * 1.15
            let shard2 = 1.0 - smoothstep(0.028, 0.035, s2_d)
            col = col + self.volt_color.xyz * (shard2 * 0.38)

            // Illuminated 3D sneaker turntable glow plate anchored beneath Kaiyo's soles (uv.y ~ 0.88).
            let podium_d = (uv - vec2(0.5, 0.885)) / vec2(0.34, 0.058)
            let podium_glow = (1.0 - smoothstep(0.08, 1.0, dot(podium_d, podium_d))) * (0.36 + self.pulse * 0.48)
            col = col + mix(self.volt_color.xyz, self.mint_color.xyz, 0.35) * podium_glow

            // Crisp expanding sneaker-stomp shockwave triggered cleanly on tap / Flex.
            if self.pulse > 0.005 {
                let stomp_p = vec2((uv.x - 0.5) * aspect, (uv.y - 0.86) * 2.1)
                let wave_r = (1.0 - self.pulse) * 0.78 + 0.08
                let shock_d = abs(length(stomp_p) - wave_r)
                let shock = (1.0 - smoothstep(0.0, 0.06, shock_d)) * self.pulse
                col = col + self.volt_color.xyz * (shock * 0.90)
            }

            // Clean architectural rail tick motif along top edge only.
            let rail_top = 1.0 - smoothstep(0.008, 0.018, uv.y)
            let stripe = fract(uv.x * 16.0 - t * 0.38)
            let bar = smoothstep(0.45, 0.55, stripe) * (1.0 - smoothstep(0.84, 0.92, stripe))
            col = mix(col, self.volt_color.xyz * 0.52, bar * rail_top * 0.55)

            // Apple Liquid Glass top specular dome + obsidian/volt corner rim shimmer.
            let rim_mix = clamp(uv.x * 0.65 + uv.y * 0.35, 0.0, 1.0)
            let rim_col = mix(self.volt_color.xyz, self.violet_color.xyz, rim_mix)
            let dome = (1.0 - smoothstep(0.0, 0.40, uv.y)) * 0.06
            col = col + vec3(dome, dome, dome)

            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.98))
            sdf.stroke(vec4(rim_col, 0.44 + self.pulse * 0.34), 1.15)
            return sdf.result
        }
    }

    set_type_default() do #(DrawKicksSpotlight::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        motion_scale: 1.0
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        violet_color: vec4(0.55, 0.36, 0.96, 1.0)
        mint_color: vec4(0.17, 0.90, 0.66, 1.0)
        base_color: vec4(0.075, 0.086, 0.118, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(18.0, min(w, h) * 0.15)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let p = uv - vec2(0.5, 0.5)

            // Studio spotlight aura framing the centered flagship sneaker plate.
            let upper_aura = (1.0 - smoothstep(0.0, 0.78, length(uv - vec2(0.5, 0.35)))) * 0.26
            let volt_glint = (1.0 - smoothstep(0.0, 0.70, length(uv - vec2(0.86, 0.84)))) * 0.16
            var col = self.base_color.xyz
                + self.violet_color.xyz * upper_aura
                + self.volt_color.xyz * volt_glint

            // Twin delicate animated suspension cords rising subtly behind the sneaker lightbox.
            let sway = sin(t * 1.4) * 0.018 * smoothstep(0.0, 0.36, uv.y)
            let cord_l = 1.0 - smoothstep(0.0015, 0.007, abs(uv.x - (0.37 + sway)))
            let cord_r = 1.0 - smoothstep(0.0015, 0.007, abs(uv.x - (0.63 + sway * 0.85)))
            let cord_mask = (1.0 - smoothstep(0.14, 0.30, uv.y)) * smoothstep(0.02, 0.08, uv.y)
            col = col + vec3(0.86, 0.94, 1.0) * ((cord_l + cord_r) * cord_mask * 0.42)

            // Subtle top specular dome + obsidian chrome hairline border.
            let top_dome = (1.0 - smoothstep(0.0, 0.38, uv.y)) * 0.05
            col = col + vec3(top_dome, top_dome, top_dome)
            let rim = mix(vec3(0.95, 0.96, 0.98), self.violet_color.xyz, clamp(p.y + 0.5, 0.0, 1.0))
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.96))
            sdf.stroke(vec4(rim, 0.20), 1.0)
            return sdf.result
        }
    }

    mod.widgets.KicksStageBase = #(KicksStageWidget::register_widget(vm))
    mod.widgets.KicksStage = set_type_default() do mod.widgets.KicksStageBase{
        width: Fill
        height: Fill
    }

    mod.widgets.KicksSpotlightBase = #(KicksSpotlightWidget::register_widget(vm))
    mod.widgets.KicksSpotlight = set_type_default() do mod.widgets.KicksSpotlightBase{
        width: Fill
        height: Fill
    }

    set_type_default() do #(DrawProductStage::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        motion_scale: 1.0
        touch_uv: vec2(0.5, 0.45)
        tilt: vec2(0.0, 0.0)
        flash: 0.0
        cop_pulse: 0.0
        is_footwear: 0.0
        angle_index: 0.0
        angle_count: 1.0
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        signal_color: vec4(1.0, 0.18, 0.26, 1.0)
        mint_color: vec4(0.17, 0.90, 0.66, 1.0)
        violet_color: vec4(0.55, 0.36, 0.96, 1.0)
        base_color: vec4(0.055, 0.062, 0.082, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(16.0, min(w, h) * 0.12)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let aspect = w / h
            let accent = mix(self.signal_color.xyz, self.volt_color.xyz, self.is_footwear)
            let secondary = mix(vec3(0.46, 0.12, 0.20), self.violet_color.xyz, self.is_footwear)

            // Studio spotlight tracks touch tilt for 2.5D depth inspection.
            let light_center = clamp(
                self.touch_uv + vec2(self.tilt.x * 0.16, -self.tilt.y * 0.16),
                vec2(0.12, 0.12),
                vec2(0.88, 0.88)
            )
            let spot_d = length((uv - light_center) * vec2(aspect, 1.0))
            let spot_glow = (1.0 - smoothstep(0.0, 0.82, spot_d)) * 0.22
            let lower_aura = (1.0 - smoothstep(0.0, 0.80, length(uv - vec2(0.5, 0.92)))) * 0.20

            var col = self.base_color.xyz
                + accent * spot_glow
                + secondary * lower_aura

            // Perspective studio grid along lower bezel when inspecting footwear.
            if self.is_footwear > 0.5 && uv.y > 0.80 {
                let fy = max((uv.y - 0.78) * 3.8, 0.08)
                let gx = (uv.x - 0.5 + self.tilt.x * 0.08) / fy
                let gz = 1.0 / fy - t * 0.35
                let grid_x = 1.0 - smoothstep(0.0, 0.045, abs(fract(gx * 2.0) - 0.5))
                let grid_z = 1.0 - smoothstep(0.0, 0.055, abs(fract(gz * 0.75) - 0.5))
                let floor_fade = smoothstep(0.80, 0.94, uv.y) * (1.0 - smoothstep(0.96, 1.0, uv.y))
                let grid_glow = clamp(grid_x + grid_z, 0.0, 1.0) * floor_fade * 0.30
                col = col + mix(self.volt_color.xyz, self.mint_color.xyz, 0.45) * grid_glow
            }

            // Diagonal shutter sweep when cycling gallery angles.
            if self.flash > 0.005 {
                let sweep_pos = (1.0 - self.flash) * 1.6 - 0.3
                let diag = uv.x * 0.7 + uv.y * 0.3
                let beam = (1.0 - smoothstep(0.0, 0.16, abs(diag - sweep_pos))) * self.flash
                col = col + mix(vec3(0.95, 0.98, 1.0), accent, 0.45) * (beam * 0.55)
            }

            // Expanding celebration halo when adding the piece to the bag.
            if self.cop_pulse > 0.005 {
                let cp = vec2((uv.x - 0.5) * aspect, uv.y - 0.5)
                let wave_r = (1.0 - self.cop_pulse) * 0.85 + 0.08
                let ring_d = abs(length(cp) - wave_r)
                let ring = (1.0 - smoothstep(0.0, 0.055, ring_d)) * self.cop_pulse
                col = col + accent * (ring * 0.95)
            }

            // Segmented SNKRS-style gallery angle progress pills along bottom bezel.
            if self.angle_count > 1.5 && uv.y > 0.956 && uv.y < 0.986 && uv.x > 0.20 && uv.x < 0.80 {
                let bar_u = (uv.x - 0.20) / 0.60
                let seg_pos = bar_u * self.angle_count
                let seg_idx = floor(seg_pos)
                let seg_f = fract(seg_pos)
                let pill_x = smoothstep(0.08, 0.15, seg_f) * (1.0 - smoothstep(0.85, 0.92, seg_f))
                let pill_y = 1.0 - smoothstep(0.0, 0.011, abs(uv.y - 0.971))
                let is_curr = 1.0 - min(abs(seg_idx - self.angle_index), 1.0)
                let pill_col = mix(vec3(0.32, 0.35, 0.42), accent, is_curr)
                let pill_alpha = pill_x * pill_y * mix(0.45, 0.96, is_curr)
                col = mix(col, pill_col, pill_alpha)
            }

            // Subtle Liquid Glass top dome + directional accent rim.
            let dome = (1.0 - smoothstep(0.0, 0.28, uv.y)) * 0.06
            col = col + vec3(dome, dome, dome)
            let rim_mix = clamp(uv.x * 0.6 + uv.y * 0.4, 0.0, 1.0)
            let rim_col = mix(accent, vec3(0.92, 0.94, 0.98), rim_mix * 0.55)
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.97))
            sdf.stroke(vec4(rim_col, 0.34 + self.flash * 0.36 + self.cop_pulse * 0.44), 1.2)
            return sdf.result
        }
    }

    set_type_default() do #(DrawProductThumbRing::script_shader(vm)){
        ..mod.draw.DrawQuad
        active: 0.0
        is_footwear: 0.0
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        signal_color: vec4(1.0, 0.18, 0.26, 1.0)
        idle_color: vec4(0.16, 0.18, 0.22, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(8.0, min(w, h) * 0.2)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)
            let accent = mix(self.signal_color.xyz, self.volt_color.xyz, self.is_footwear)
            let fill_col = mix(self.idle_color.xyz, accent * 0.24, self.active)
            let stroke_col = mix(vec3(0.28, 0.30, 0.36), accent, self.active)
            let stroke_a = mix(0.45, 0.98, self.active)
            let stroke_w = mix(0.9, 2.0, self.active)
            sdf.fill_keep(vec4(fill_col, 0.95))
            sdf.stroke(vec4(stroke_col, stroke_a), stroke_w)
            return sdf.result
        }
    }

    mod.widgets.ProductStageBase = #(ProductStageWidget::register_widget(vm))
    mod.widgets.ProductStage = set_type_default() do mod.widgets.ProductStageBase{
        width: Fill
        height: Fill
    }

    mod.widgets.ProductThumbRingBase = #(ProductThumbRingWidget::register_widget(vm))
    mod.widgets.ProductThumbRing = set_type_default() do mod.widgets.ProductThumbRingBase{
        width: Fill
        height: Fill
    }

    set_type_default() do #(DrawEditorialStage::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        pulse: 0.0
        motion_scale: 1.0
        touch_uv: vec2(0.5, 0.45)
        accent_color: vec4(1.0, 0.18, 0.26, 1.0)
        secondary_color: vec4(0.96, 0.56, 0.24, 1.0)
        base_color: vec4(0.055, 0.058, 0.075, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(16.0, min(w, h) * 0.12)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let aspect = w / h
            let p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5)

            let spot_d = length((uv - self.touch_uv) * vec2(aspect, 1.0))
            let spot_glow = (1.0 - smoothstep(0.0, 0.85, spot_d)) * (0.24 + self.pulse * 0.16)
            let bot_aura = (1.0 - smoothstep(0.0, 0.82, length(uv - vec2(0.18, 0.90)))) * 0.20

            var col = self.base_color.xyz
                + self.accent_color.xyz * spot_glow
                + self.secondary_color.xyz * bot_aura

            // Subtle drifting studio ribbon waves behind the companion or flagship plate.
            let wave1 = sin(p.x * 2.1 + t * 1.1) * 0.14 + (p.x * -0.14) + 0.03
            let ribbon1 = 1.0 - smoothstep(0.012, 0.095, abs(p.y - wave1))
            let wave2 = cos(p.x * 1.8 - t * 0.85) * 0.15 + (p.x * 0.12) - 0.04
            let ribbon2 = 1.0 - smoothstep(0.012, 0.105, abs(p.y - wave2))
            col = col + self.accent_color.xyz * (ribbon1 * (0.18 + self.pulse * 0.28))
            col = col + self.secondary_color.xyz * (ribbon2 * (0.14 + self.pulse * 0.18))

            // Grounded studio stage ring near the lower deck.
            let ring_d = length((uv - vec2(0.5, 0.88)) / vec2(0.32, 0.056))
            let ring_a = smoothstep(1.12, 0.92, ring_d) * smoothstep(0.68, 0.88, ring_d)
            col = col + self.accent_color.xyz * (ring_a * (0.22 + self.pulse * 0.42))

            // Expanding boop / tap shockwave ring.
            if self.pulse > 0.005 {
                let cp = vec2((uv.x - 0.5) * aspect, uv.y - 0.52)
                let wave_r = (1.0 - self.pulse) * 0.82 + 0.06
                let shock_d = abs(length(cp) - wave_r)
                let shock = (1.0 - smoothstep(0.0, 0.06, shock_d)) * self.pulse
                col = col + mix(self.accent_color.xyz, self.secondary_color.xyz, 0.35) * (shock * 0.88)
            }

            let dome = (1.0 - smoothstep(0.0, 0.34, uv.y)) * 0.065
            col = col + vec3(dome, dome, dome)
            let rim_mix = clamp(uv.x * 0.6 + uv.y * 0.4, 0.0, 1.0)
            let rim_col = mix(self.accent_color.xyz, vec3(0.94, 0.95, 0.98), rim_mix * 0.62)
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.97))
            sdf.stroke(vec4(rim_col, 0.32 + self.pulse * 0.42), 1.15)
            return sdf.result
        }
    }

    mod.widgets.EditorialStageBase = #(EditorialStageWidget::register_widget(vm))
    mod.widgets.EditorialStage = set_type_default() do mod.widgets.EditorialStageBase{
        width: Fill
        height: Fill
    }

    set_type_default() do #(DrawVaultProgressBar::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        progress: 0.0
        motion_scale: 1.0
        volt_mode: 0.0
        signal_color: vec4(1.0, 0.18, 0.26, 1.0)
        amber_color: vec4(0.96, 0.56, 0.24, 1.0)
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        mint_color: vec4(0.17, 0.90, 0.66, 1.0)
        track_color: vec4(0.08, 0.09, 0.12, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(h * 0.5, 4.0)
            sdf.box_all(0.5, 0.5, max(w - 1.0, 1.0), max(h - 1.0, 1.0), r, r, r, r)

            let uv = self.pos
            let p = clamp(self.progress, 0.0, 1.0)
            let fill_mask = 1.0 - smoothstep(max(p - 0.015, 0.0), min(p + 0.015, 1.0), uv.x)
            let has_fill = smoothstep(0.0, 0.02, p)

            let start_c = mix(self.signal_color.xyz, self.volt_color.xyz, self.volt_mode)
            let end_c = mix(self.amber_color.xyz, self.mint_color.xyz, self.volt_mode)
            let grad_c = mix(start_c, end_c, clamp(uv.x / max(p, 0.05), 0.0, 1.0))

            let shimmer_x = fract(self.time * 0.42 * self.motion_scale) * 1.4 - 0.2
            let shimmer = (1.0 - smoothstep(0.0, 0.14, abs(uv.x - shimmer_x))) * 0.32 * self.motion_scale
            let tip_glow = (1.0 - smoothstep(0.0, 0.055, abs(uv.x - p))) * 0.52 * has_fill

            let fill_col = grad_c + vec3(shimmer, shimmer, shimmer) + end_c * tip_glow
            let bar_col = mix(self.track_color.xyz, fill_col, fill_mask * has_fill)
            let final_col = clamp(bar_col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.96))
            sdf.stroke(vec4(mix(vec3(0.28, 0.30, 0.36), end_c, has_fill * 0.45), 0.42), 0.8)
            return sdf.result
        }
    }

    mod.widgets.VaultProgressBarBase = #(VaultProgressBarWidget::register_widget(vm))
    mod.widgets.VaultProgressBar = set_type_default() do mod.widgets.VaultProgressBarBase{
        width: Fill
        height: 8
        volt_mode: 0.0
    }

    set_type_default() do #(DrawUrgencyBadge::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        tone: 0.0
        motion_scale: 1.0
        signal_color: vec4(1.0, 0.18, 0.26, 1.0)
        amber_color: vec4(0.96, 0.56, 0.24, 1.0)
        volt_color: vec4(0.72, 1.0, 0.10, 1.0)
        mint_color: vec4(0.17, 0.90, 0.66, 1.0)
        base_color: vec4(0.085, 0.095, 0.125, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(h * 0.5, 11.0)
            sdf.box_all(0.5, 0.5, max(w - 1.0, 1.0), max(h - 1.0, 1.0), r, r, r, r)

            let is_hot = 1.0 - smoothstep(0.1, 0.5, abs(self.tone - 1.0))
            let is_dead = 1.0 - smoothstep(0.1, 0.5, abs(self.tone - 2.0))
            let is_volt = 1.0 - smoothstep(0.1, 0.5, abs(self.tone - 3.0))
            let hot_mix = mix(self.signal_color.xyz, self.amber_color.xyz, 0.32)
            let base_accent = mix(self.mint_color.xyz, hot_mix, is_hot)
            let accent = mix(base_accent, self.volt_color.xyz, is_volt)
            let dot_col = mix(accent, vec3(0.42, 0.44, 0.50), is_dead)

            let pulse = 0.5 + 0.5 * sin(self.time * 4.4 * self.motion_scale)
            let sweep_x = fract(self.time * 0.48 * self.motion_scale) * 1.5 - 0.25
            let shimmer = (1.0 - smoothstep(0.0, 0.18, abs(self.pos.x - sweep_x)))
                * (is_hot * 0.24 + is_volt * 0.14)
                * self.motion_scale

            let dp = self.pos * self.rect_size - vec2(9.0, h * 0.5)
            let dot_r = length(dp)
            let dot_core = 1.0 - smoothstep(2.0, 3.0, dot_r)
            let halo_r = 3.2 + pulse * 2.4 * clamp(is_hot + is_volt * 0.7, 0.0, 1.0)
            let dot_halo = (1.0 - smoothstep(1.8, halo_r, dot_r))
                * (0.26 + pulse * 0.36)
                * (1.0 - is_dead)

            let tint_amt = is_hot * 0.18 + is_volt * 0.10
            var col = mix(self.base_color.xyz, accent, tint_amt) + accent * (shimmer + dot_halo)
            col = mix(col, dot_col, dot_core)
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))

            sdf.fill_keep(vec4(final_col, mix(0.92, 0.72, is_dead)))
            let stroke_a = mix(0.28, 0.76 + pulse * 0.18, clamp(is_hot + is_volt * 0.55, 0.0, 1.0))
                * (1.0 - is_dead * 0.5)
            sdf.stroke(vec4(dot_col, stroke_a), 0.9)
            return sdf.result
        }
    }

    mod.widgets.UrgencyBadgeBase = #(UrgencyBadgeWidget::register_widget(vm))
    mod.widgets.UrgencyBadge = set_type_default() do mod.widgets.UrgencyBadgeBase{
        width: Fill
        height: 22
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKicksStage {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    pulse: f32,
    #[live]
    motion_scale: f32,
    #[live]
    volt_color: Vec4f,
    #[live]
    mint_color: Vec4f,
    #[live]
    violet_color: Vec4f,
    #[live]
    magenta_color: Vec4f,
    #[live]
    base_color: Vec4f,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawKicksSpotlight {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    motion_scale: f32,
    #[live]
    volt_color: Vec4f,
    #[live]
    violet_color: Vec4f,
    #[live]
    mint_color: Vec4f,
    #[live]
    base_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct KicksStageWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawKicksStage,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    pulse: f32,
    #[rust]
    last_time: Option<f64>,
}

impl KicksStageWidget {
    pub fn set_active(&mut self, cx: &mut Cx, active: bool, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.draw_bg.motion_scale = if reduced_motion { 0.0 } else { 1.0 };
        if self.active == active {
            return;
        }
        self.active = active;
        self.last_time = None;
        let running = active && !reduced_motion;
        crate::perf::set_loop_active(crate::perf::LOOP_KICKS_STAGE, running);
        self.next_frame = if running {
            cx.new_next_frame()
        } else {
            NextFrame::default()
        };
        self.area.redraw(cx);
    }

    pub fn resume_if_active(&mut self, cx: &mut Cx) {
        if self.active && !self.reduced_motion && self.next_frame.0 == 0 {
            self.last_time = None;
            self.next_frame = cx.new_next_frame();
        }
    }

    pub fn trigger_pulse(&mut self, cx: &mut Cx) {
        self.pulse = 1.0;
        self.draw_bg.pulse = 1.0;
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
    }
}

impl Widget for KicksStageWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            if self.active && visible && (!self.reduced_motion || self.pulse > 0.005) {
                let paused = is_ambient_paused(next.time) && self.pulse <= 0.005;
                if paused {
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_KICKS_STAGE, false);
                    return;
                }
                crate::perf::set_loop_active(crate::perf::LOOP_KICKS_STAGE, true);
                let elapsed = self
                    .last_time
                    .map(|prev| (next.time - prev).max(0.0))
                    .unwrap_or(AMBIENT_MIN_FRAME_SECS);
                if self.pulse <= 0.005 && elapsed < AMBIENT_MIN_FRAME_SECS {
                    self.next_frame = cx.new_next_frame();
                    return;
                }
                let dt = elapsed.clamp(0.0, 0.05) as f32;
                self.last_time = Some(next.time);
                if self.pulse > 0.0 {
                    self.pulse = decay_pulse(self.pulse, dt);
                    self.draw_bg.time += dt;
                } else {
                    self.draw_bg.time =
                        crate::perf::shared_ambient_time(next.time, AMBIENT_MIN_FRAME_SECS);
                }
                self.draw_bg.pulse = self.pulse;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_KICKS_STAGE, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct KicksSpotlightWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawKicksSpotlight,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
}

impl KicksSpotlightWidget {
    pub fn set_active(&mut self, cx: &mut Cx, active: bool, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.draw_bg.motion_scale = 0.0;
        if self.active == active {
            return;
        }
        self.active = active;
        self.next_frame = NextFrame::default();
        self.area.redraw(cx);
    }
}

impl Widget for KicksSpotlightWidget {
    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {
        // Spotlight stays static so KicksStage + 3D Kaiyo stay within Shoes frame budget.
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.motion_scale = 0.0;
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawProductStage {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    motion_scale: f32,
    #[live]
    touch_uv: Vec2f,
    #[live]
    tilt: Vec2f,
    #[live]
    flash: f32,
    #[live]
    cop_pulse: f32,
    #[live]
    is_footwear: f32,
    #[live]
    angle_index: f32,
    #[live]
    angle_count: f32,
    #[live]
    volt_color: Vec4f,
    #[live]
    signal_color: Vec4f,
    #[live]
    mint_color: Vec4f,
    #[live]
    violet_color: Vec4f,
    #[live]
    base_color: Vec4f,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawProductThumbRing {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    active: f32,
    #[live]
    is_footwear: f32,
    #[live]
    volt_color: Vec4f,
    #[live]
    signal_color: Vec4f,
    #[live]
    idle_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ProductStageWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawProductStage,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    is_footwear: bool,
    #[rust]
    angle_index: usize,
    #[rust]
    angle_count: usize,
    #[rust(vec2(0.5, 0.45))]
    touch_uv: Vec2f,
    #[rust(vec2(0.5, 0.45))]
    target_touch_uv: Vec2f,
    #[rust]
    tilt: Vec2f,
    #[rust]
    target_tilt: Vec2f,
    #[rust]
    flash: f32,
    #[rust]
    cop_pulse: f32,
    #[rust]
    last_time: Option<f64>,
}

impl ProductStageWidget {
    fn sync_uniforms(&mut self) {
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.is_footwear = if self.is_footwear { 1.0 } else { 0.0 };
        self.draw_bg.angle_index = self.angle_index as f32;
        self.draw_bg.angle_count = self.angle_count.max(1) as f32;
        self.draw_bg.touch_uv = self.touch_uv;
        self.draw_bg.tilt = self.tilt;
        self.draw_bg.flash = self.flash;
        self.draw_bg.cop_pulse = self.cop_pulse;
    }

    fn set_state(
        &mut self,
        cx: &mut Cx,
        active: bool,
        is_footwear: bool,
        angle_index: usize,
        angle_count: usize,
        reduced_motion: bool,
    ) {
        self.reduced_motion = reduced_motion;
        self.is_footwear = is_footwear;
        self.angle_index = angle_index;
        self.angle_count = angle_count.max(1);
        if self.active != active {
            self.active = active;
            self.last_time = None;
            if !active {
                self.target_touch_uv = vec2(0.5, 0.45);
                self.target_tilt = vec2(0.0, 0.0);
                self.flash = 0.0;
                self.cop_pulse = 0.0;
                self.next_frame = NextFrame::default();
            } else if !reduced_motion {
                self.next_frame = cx.new_next_frame();
            }
        }
        self.sync_uniforms();
        self.area.redraw(cx);
    }

    fn trigger_flash(&mut self, cx: &mut Cx) {
        self.flash = 1.0;
        self.sync_uniforms();
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
    }

    fn trigger_cop(&mut self, cx: &mut Cx) {
        self.cop_pulse = 1.0;
        self.flash = 0.75;
        self.sync_uniforms();
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
    }

    fn update_pointer(&mut self, cx: &mut Cx, abs: DVec2) {
        if !self.area.is_valid(cx) {
            return;
        }
        let rect = self.area.clipped_rect(cx);
        if rect.size.x <= 4.0 || rect.size.y <= 4.0 || !rect.contains(abs) {
            return;
        }
        let u = ((abs.x - rect.pos.x) / rect.size.x).clamp(0.0, 1.0) as f32;
        let v = ((abs.y - rect.pos.y) / rect.size.y).clamp(0.0, 1.0) as f32;
        self.target_touch_uv = vec2(u, v);
        let tilt = TouchTilt::from_normalized_touch(u * 2.0 - 1.0, v * 2.0 - 1.0);
        self.target_tilt = vec2(tilt.rotate_y_degrees / 6.0, tilt.rotate_x_degrees / 6.0);
        if self.active && !self.reduced_motion && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn release_pointer(&mut self) {
        self.target_touch_uv = vec2(0.5, 0.45);
        self.target_tilt = vec2(0.0, 0.0);
    }
}

impl Widget for ProductStageWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start | TouchState::Move => self.update_pointer(cx, touch.abs),
                        TouchState::Stop | TouchState::Cancel => self.release_pointer(),
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => self.update_pointer(cx, e.abs),
            Event::MouseMove(e) => self.update_pointer(cx, e.abs),
            Event::MouseUp(e) if e.button.is_primary() => self.release_pointer(),
            _ => {}
        }

        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            let has_fx = self.flash > 0.005
                || self.cop_pulse > 0.005
                || (self.touch_uv.x - self.target_touch_uv.x).abs() > 0.002
                || (self.touch_uv.y - self.target_touch_uv.y).abs() > 0.002
                || (self.tilt.x - self.target_tilt.x).abs() > 0.002
                || (self.tilt.y - self.target_tilt.y).abs() > 0.002;
            if self.active && visible && (!self.reduced_motion || has_fx) {
                if !has_fx && is_ambient_paused(next.time) {
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_PRODUCT_STAGE, false);
                    return;
                }
                let elapsed = self
                    .last_time
                    .map(|prev| (next.time - prev).max(0.0))
                    .unwrap_or(AMBIENT_MIN_FRAME_SECS);
                if !has_fx && elapsed < AMBIENT_MIN_FRAME_SECS {
                    self.next_frame = cx.new_next_frame();
                    return;
                }
                let dt = elapsed.clamp(0.0, 0.05) as f32;
                self.last_time = Some(next.time);
                let lerp_k = (dt * 10.0).clamp(0.0, 1.0);
                self.touch_uv = vec2(
                    self.touch_uv.x + (self.target_touch_uv.x - self.touch_uv.x) * lerp_k,
                    self.touch_uv.y + (self.target_touch_uv.y - self.touch_uv.y) * lerp_k,
                );
                self.tilt = vec2(
                    self.tilt.x + (self.target_tilt.x - self.tilt.x) * lerp_k,
                    self.tilt.y + (self.target_tilt.y - self.tilt.y) * lerp_k,
                );
                if self.flash > 0.0 {
                    self.flash = decay_pulse(self.flash, dt * 1.35);
                }
                if self.cop_pulse > 0.0 {
                    self.cop_pulse = decay_pulse(self.cop_pulse, dt * 0.85);
                }
                self.draw_bg.time =
                    crate::perf::shared_ambient_time(next.time, AMBIENT_MIN_FRAME_SECS);
                self.sync_uniforms();
                self.area.redraw(cx);
                if !has_fx && !self.is_footwear {
                    // Non-footwear PDP backdrop stays completely still once interactive fx settle.
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_PRODUCT_STAGE, false);
                } else {
                    crate::perf::set_loop_active(crate::perf::LOOP_PRODUCT_STAGE, true);
                    self.next_frame = cx.new_next_frame();
                }
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_PRODUCT_STAGE, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.sync_uniforms();
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct ProductThumbRingWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawProductThumbRing,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    is_footwear: bool,
}

impl ProductThumbRingWidget {
    fn set_state(&mut self, cx: &mut Cx, active: bool, is_footwear: bool) {
        if self.active == active && self.is_footwear == is_footwear {
            return;
        }
        self.active = active;
        self.is_footwear = is_footwear;
        self.draw_bg.active = if active { 1.0 } else { 0.0 };
        self.draw_bg.is_footwear = if is_footwear { 1.0 } else { 0.0 };
        self.area.redraw(cx);
    }
}

impl Widget for ProductThumbRingWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.active = if self.active { 1.0 } else { 0.0 };
        self.draw_bg.is_footwear = if self.is_footwear { 1.0 } else { 0.0 };
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawEditorialStage {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    pulse: f32,
    #[live]
    motion_scale: f32,
    #[live]
    touch_uv: Vec2f,
    #[live]
    accent_color: Vec4f,
    #[live]
    secondary_color: Vec4f,
    #[live]
    base_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct EditorialStageWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawEditorialStage,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust(vec2(0.5, 0.45))]
    touch_uv: Vec2f,
    #[rust(vec2(0.5, 0.45))]
    target_touch_uv: Vec2f,
    #[rust]
    pulse: f32,
    #[rust]
    last_time: Option<f64>,
}

impl EditorialStageWidget {
    fn sync_uniforms(&mut self) {
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.touch_uv = self.touch_uv;
        self.draw_bg.pulse = self.pulse;
    }

    pub fn set_active(&mut self, cx: &mut Cx, active: bool, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        if self.active == active {
            self.sync_uniforms();
            return;
        }
        self.active = active;
        self.last_time = None;
        if !active {
            self.pulse = 0.0;
            self.target_touch_uv = vec2(0.5, 0.45);
            self.next_frame = NextFrame::default();
        } else if !reduced_motion {
            self.next_frame = cx.new_next_frame();
        }
        self.sync_uniforms();
        self.area.redraw(cx);
    }

    pub fn trigger_pulse(&mut self, cx: &mut Cx) {
        self.pulse = 1.0;
        self.sync_uniforms();
        if self.active && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.area.redraw(cx);
    }

    fn update_pointer(&mut self, cx: &mut Cx, abs: DVec2) {
        if !self.area.is_valid(cx) {
            return;
        }
        let rect = self.area.clipped_rect(cx);
        if rect.size.x <= 4.0 || rect.size.y <= 4.0 || !rect.contains(abs) {
            return;
        }
        let u = ((abs.x - rect.pos.x) / rect.size.x).clamp(0.0, 1.0) as f32;
        let v = ((abs.y - rect.pos.y) / rect.size.y).clamp(0.0, 1.0) as f32;
        self.target_touch_uv = vec2(u, v);
        if self.active && !self.reduced_motion && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
    }
}

impl Widget for EditorialStageWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start | TouchState::Move => self.update_pointer(cx, touch.abs),
                        TouchState::Stop | TouchState::Cancel => {
                            self.target_touch_uv = vec2(0.5, 0.45);
                        }
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => self.update_pointer(cx, e.abs),
            Event::MouseMove(e) => self.update_pointer(cx, e.abs),
            Event::MouseUp(e) if e.button.is_primary() => {
                self.target_touch_uv = vec2(0.5, 0.45);
            }
            _ => {}
        }

        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            if self.active && visible && (!self.reduced_motion || self.pulse > 0.005) {
                let paused = is_ambient_paused(next.time) && self.pulse <= 0.005;
                if paused {
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_EDITORIAL_STAGE, false);
                    return;
                }
                crate::perf::set_loop_active(crate::perf::LOOP_EDITORIAL_STAGE, true);
                let elapsed = self
                    .last_time
                    .map(|prev| (next.time - prev).max(0.0))
                    .unwrap_or(AMBIENT_MIN_FRAME_SECS);
                if self.pulse <= 0.005 && elapsed < AMBIENT_MIN_FRAME_SECS {
                    self.next_frame = cx.new_next_frame();
                    return;
                }
                let dt = elapsed.clamp(0.0, 0.05) as f32;
                self.last_time = Some(next.time);
                let lerp_k = (dt * 9.0).clamp(0.0, 1.0);
                self.touch_uv = vec2(
                    self.touch_uv.x + (self.target_touch_uv.x - self.touch_uv.x) * lerp_k,
                    self.touch_uv.y + (self.target_touch_uv.y - self.touch_uv.y) * lerp_k,
                );
                if self.pulse > 0.0 {
                    self.pulse = decay_pulse(self.pulse, dt * 1.1);
                }
                self.draw_bg.time =
                    crate::perf::shared_ambient_time(next.time, AMBIENT_MIN_FRAME_SECS);
                self.sync_uniforms();
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_EDITORIAL_STAGE, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.sync_uniforms();
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawVaultProgressBar {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    progress: f32,
    #[live]
    motion_scale: f32,
    #[live]
    volt_mode: f32,
    #[live]
    signal_color: Vec4f,
    #[live]
    amber_color: Vec4f,
    #[live]
    volt_color: Vec4f,
    #[live]
    mint_color: Vec4f,
    #[live]
    track_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct VaultProgressBarWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live(0.0)]
    volt_mode: f32,
    #[redraw]
    #[live]
    draw_bg: DrawVaultProgressBar,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    progress: f32,
    #[rust]
    target_progress: f32,
    #[rust]
    last_time: Option<f64>,
}

impl VaultProgressBarWidget {
    fn sync_uniforms(&mut self) {
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.progress = self.progress;
        self.draw_bg.volt_mode = self.volt_mode;
    }

    pub fn set_progress(&mut self, cx: &mut Cx, progress: f32, active: bool, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
        self.target_progress = clamp_progress(progress);
        if reduced_motion {
            self.progress = self.target_progress;
        }
        let changed = self.active != active || (self.progress - self.target_progress).abs() > 0.002;
        self.active = active;
        if !active {
            self.last_time = None;
            self.next_frame = NextFrame::default();
        } else if !reduced_motion && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.sync_uniforms();
        if changed || reduced_motion {
            self.area.redraw(cx);
        }
    }
}

impl Widget for VaultProgressBarWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 2.0
            };
            if self.active && visible && !self.reduced_motion {
                let progressing = (self.progress - self.target_progress).abs() > 0.002;
                if !progressing {
                    // Settled progress bars request zero frames.
                    self.progress = self.target_progress;
                    self.sync_uniforms();
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_VAULT_PROGRESS, false);
                    return;
                }
                crate::perf::set_loop_active(crate::perf::LOOP_VAULT_PROGRESS, true);
                let elapsed = self
                    .last_time
                    .map(|prev| (next.time - prev).max(0.0))
                    .unwrap_or(AMBIENT_MIN_FRAME_SECS);
                let dt = elapsed.clamp(0.0, 0.05) as f32;
                self.last_time = Some(next.time);
                let lerp_k = (dt * 8.0).clamp(0.0, 1.0);
                self.progress += (self.target_progress - self.progress) * lerp_k;
                self.draw_bg.time =
                    crate::perf::shared_ambient_time(next.time, AMBIENT_MIN_FRAME_SECS);
                self.sync_uniforms();
                self.area.redraw(cx);
                if (self.progress - self.target_progress).abs() > 0.002 {
                    self.next_frame = cx.new_next_frame();
                } else {
                    self.progress = self.target_progress;
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_VAULT_PROGRESS, false);
                }
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_VAULT_PROGRESS, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.sync_uniforms();
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn resume_kicks_stage_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<KicksStageWidget>() {
        stage.resume_if_active(cx);
    }
}

pub(crate) fn resume_product_stage_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<ProductStageWidget>() {
        if stage.active && stage.is_footwear && !stage.reduced_motion && stage.next_frame.0 == 0 {
            stage.last_time = None;
            stage.next_frame = cx.new_next_frame();
        }
    }
}

pub(crate) fn resume_editorial_stage_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<EditorialStageWidget>() {
        if stage.active && !stage.reduced_motion && stage.next_frame.0 == 0 {
            stage.last_time = None;
            stage.next_frame = cx.new_next_frame();
        }
    }
}

pub(crate) fn resume_urgency_badge_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut badge) = widget.borrow_mut::<UrgencyBadgeWidget>() {
        if badge.wants_animation() && badge.next_frame.0 == 0 {
            badge.next_frame = cx.new_next_frame();
        }
    }
}

pub(crate) fn set_kicks_stage_active(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut stage) = widget.borrow_mut::<KicksStageWidget>() {
        stage.set_active(cx, active, reduced_motion);
    }
}

pub(crate) fn trigger_kicks_stage_pulse(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<KicksStageWidget>() {
        stage.trigger_pulse(cx);
    }
}

pub(crate) fn set_kicks_spotlight_active(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut spotlight) = widget.borrow_mut::<KicksSpotlightWidget>() {
        spotlight.set_active(cx, active, reduced_motion);
    }
}

pub(crate) fn set_product_stage_state(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    is_footwear: bool,
    angle_index: usize,
    angle_count: usize,
    reduced_motion: bool,
) {
    if let Some(mut stage) = widget.borrow_mut::<ProductStageWidget>() {
        stage.set_state(
            cx,
            active,
            is_footwear,
            angle_index,
            angle_count,
            reduced_motion,
        );
    }
}

pub(crate) fn trigger_product_stage_flash(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<ProductStageWidget>() {
        stage.trigger_flash(cx);
    }
}

pub(crate) fn trigger_product_stage_cop(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<ProductStageWidget>() {
        stage.trigger_cop(cx);
    }
}

pub(crate) fn set_product_thumb_active(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    is_footwear: bool,
) {
    if let Some(mut ring) = widget.borrow_mut::<ProductThumbRingWidget>() {
        ring.set_state(cx, active, is_footwear);
    }
}

pub(crate) fn set_editorial_stage_active(
    cx: &mut Cx,
    widget: &WidgetRef,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut stage) = widget.borrow_mut::<EditorialStageWidget>() {
        stage.set_active(cx, active, reduced_motion);
    }
}

pub(crate) fn trigger_editorial_stage_pulse(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut stage) = widget.borrow_mut::<EditorialStageWidget>() {
        stage.trigger_pulse(cx);
    }
}

pub(crate) fn set_vault_progress(
    cx: &mut Cx,
    widget: &WidgetRef,
    progress: f32,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut bar) = widget.borrow_mut::<VaultProgressBarWidget>() {
        bar.set_progress(cx, progress, active, reduced_motion);
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawUrgencyBadge {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    tone: f32,
    #[live]
    motion_scale: f32,
    #[live]
    signal_color: Vec4f,
    #[live]
    amber_color: Vec4f,
    #[live]
    volt_color: Vec4f,
    #[live]
    mint_color: Vec4f,
    #[live]
    base_color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct UrgencyBadgeWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawUrgencyBadge,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    tone: f32,
}

impl UrgencyBadgeWidget {
    fn wants_animation(&self) -> bool {
        // Pulse strictly for genuinely low stock (1..=3); normal in-stock kicks stay static.
        self.active && !self.reduced_motion && (self.tone - 1.0).abs() < 0.05
    }

    fn sync_uniforms(&mut self) {
        self.draw_bg.tone = self.tone;
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
    }

    pub fn set_state(&mut self, cx: &mut Cx, tone: f32, active: bool, reduced_motion: bool) {
        let changed = self.active != active
            || self.reduced_motion != reduced_motion
            || (self.tone - tone).abs() > 0.05;
        self.tone = tone;
        self.active = active;
        self.reduced_motion = reduced_motion;
        if !self.wants_animation() {
            self.next_frame = NextFrame::default();
        } else if self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        self.sync_uniforms();
        if changed {
            self.area.redraw(cx);
        }
    }
}

impl Widget for UrgencyBadgeWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 2.0
            };
            if self.wants_animation() && visible {
                if is_ambient_paused(next.time) {
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(crate::perf::LOOP_URGENCY_BADGE, false);
                    return;
                }
                crate::perf::set_loop_active(crate::perf::LOOP_URGENCY_BADGE, true);
                let quantized =
                    crate::perf::shared_ambient_time(next.time, AMBIENT_MIN_FRAME_SECS);
                if (self.draw_bg.time - quantized).abs() >= AMBIENT_MIN_FRAME_SECS as f32 * 0.5 {
                    self.draw_bg.time = quantized;
                    self.sync_uniforms();
                    self.area.redraw(cx);
                }
                self.next_frame = cx.new_next_frame();
            } else {
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(crate::perf::LOOP_URGENCY_BADGE, false);
            }
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.sync_uniforms();
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn urgency_tone_for_stock(stock: u32, is_kicks: bool, show_badges: bool) -> f32 {
    if !show_badges {
        return if is_kicks { 3.0 } else { 0.0 };
    }
    match stock {
        0 => 2.0,
        1..=3 => 1.0,
        _ if is_kicks => 3.0,
        _ => 0.0,
    }
}

pub(crate) fn set_urgency_badge(
    cx: &mut Cx,
    widget: &WidgetRef,
    tone: f32,
    active: bool,
    reduced_motion: bool,
) {
    if let Some(mut badge) = widget.borrow_mut::<UrgencyBadgeWidget>() {
        badge.set_state(cx, tone, active, reduced_motion);
    }
}

pub(crate) fn clamp_progress(progress: f32) -> f32 {
    progress.clamp(0.0, 1.0)
}

pub(crate) fn decay_pulse(pulse: f32, dt: f32) -> f32 {
    (pulse - dt.max(0.0) * 1.8).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::{clamp_progress, decay_pulse, urgency_tone_for_stock};
    use fsociety_fx::TouchTilt;

    #[test]
    fn shockwave_pulse_decays_cleanly_to_zero() {
        let mid = decay_pulse(1.0, 0.25);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(decay_pulse(mid, 1.0), 0.0);
    }

    #[test]
    fn product_stage_touch_tilt_bounds_stay_normalized() {
        let tilt = TouchTilt::from_normalized_touch(2.0, -2.0);
        assert!((tilt.rotate_y_degrees / 6.0 - 1.0).abs() < 1e-6);
        assert!((tilt.rotate_x_degrees / 6.0 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn vault_progress_clamps_to_unit_interval() {
        assert_eq!(clamp_progress(-0.4), 0.0);
        assert_eq!(clamp_progress(0.65), 0.65);
        assert_eq!(clamp_progress(1.8), 1.0);
    }

    #[test]
    fn urgency_tone_maps_stock_and_vault_states() {
        assert_eq!(urgency_tone_for_stock(0, false, true), 2.0);
        assert_eq!(urgency_tone_for_stock(2, false, true), 1.0);
        assert_eq!(urgency_tone_for_stock(2, true, true), 1.0);
        assert_eq!(urgency_tone_for_stock(8, false, true), 0.0);
        assert_eq!(urgency_tone_for_stock(8, true, true), 3.0);
        assert_eq!(urgency_tone_for_stock(1, false, false), 0.0);
        assert_eq!(urgency_tone_for_stock(1, true, false), 3.0);
    }
}
