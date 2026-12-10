use makepad_widgets::*;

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
        self.next_frame = if active && !reduced_motion {
            cx.new_next_frame()
        } else {
            NextFrame::default()
        };
        self.area.redraw(cx);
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
                let dt = self
                    .last_time
                    .map(|prev| (next.time - prev).clamp(0.0, 0.05) as f32)
                    .unwrap_or(1.0 / 60.0);
                self.last_time = Some(next.time);
                if self.pulse > 0.0 {
                    self.pulse = decay_pulse(self.pulse, dt);
                }
                self.draw_bg.time = next.time as f32;
                self.draw_bg.pulse = self.pulse;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
            }
        }
        if self.active
            && !self.reduced_motion
            && matches!(event, Event::Scroll(_))
            && self.next_frame.0 == 0
        {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        if self.active && !self.reduced_motion && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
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
        self.draw_bg.motion_scale = if reduced_motion { 0.0 } else { 1.0 };
        if self.active == active {
            return;
        }
        self.active = active;
        self.next_frame = if active && !reduced_motion {
            cx.new_next_frame()
        } else {
            NextFrame::default()
        };
        self.area.redraw(cx);
    }
}

impl Widget for KicksSpotlightWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 4.0 && rect.size.y > 4.0
            };
            if self.active && visible && !self.reduced_motion {
                self.draw_bg.time = next.time as f32;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.next_frame = NextFrame::default();
            }
        }
        if self.active
            && !self.reduced_motion
            && matches!(event, Event::Scroll(_))
            && self.next_frame.0 == 0
        {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.motion_scale = if self.reduced_motion { 0.0 } else { 1.0 };
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        if self.active && !self.reduced_motion && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
        DrawStep::done()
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

pub(crate) fn decay_pulse(pulse: f32, dt: f32) -> f32 {
    (pulse - dt.max(0.0) * 1.8).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::decay_pulse;

    #[test]
    fn shockwave_pulse_decays_cleanly_to_zero() {
        let mid = decay_pulse(1.0, 0.25);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(decay_pulse(mid, 1.0), 0.0);
    }
}
