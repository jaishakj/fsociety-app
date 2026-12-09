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

            // Stealth obsidian studio depth with crisp diagonal Volt & Violet corner studio wash.
            let top_right_wash = (1.0 - smoothstep(0.0, 0.85, length(uv - vec2(0.88, 0.14)))) * 0.14
            let bot_left_wash = (1.0 - smoothstep(0.0, 0.90, length(uv - vec2(0.15, 0.88)))) * 0.20
            var col = self.base_color.xyz
                + self.volt_color.xyz * top_right_wash
                + self.violet_color.xyz * bot_left_wash

            // Smooth Nike-poster diagonal kinetic energy ribbons sweeping behind Kaiyo.
            let wave1 = sin(p.x * 2.4 + t * 1.15) * 0.15 + (p.x * -0.18) + 0.04
            let ribbon1 = 1.0 - smoothstep(0.010, 0.075, abs(p.y - wave1))
            let wave2 = cos(p.x * 2.0 - t * 0.90) * 0.16 + (p.x * 0.16) - 0.05
            let ribbon2 = 1.0 - smoothstep(0.010, 0.085, abs(p.y - wave2))
            col = col + self.volt_color.xyz * (ribbon1 * (0.22 + self.pulse * 0.34))
            col = col + self.violet_color.xyz * (ribbon2 * (0.24 + self.pulse * 0.22))

            // Illuminated 3D sneaker turntable glow plate anchored beneath Kaiyo's soles (uv.y ~ 0.88).
            let podium_d = (uv - vec2(0.5, 0.885)) / vec2(0.32, 0.055)
            let podium_glow = (1.0 - smoothstep(0.10, 1.0, dot(podium_d, podium_d))) * (0.28 + self.pulse * 0.42)
            col = col + mix(self.volt_color.xyz, self.mint_color.xyz, 0.45) * podium_glow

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
            let rim = mix(self.violet_color.xyz, self.volt_color.xyz, clamp(uv.x * 0.7 + p.y * 0.3, 0.0, 1.0))
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.96))
            sdf.stroke(vec4(rim, 0.42), 1.05)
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
