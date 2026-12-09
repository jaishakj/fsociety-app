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
        base_color: vec4(0.035, 0.055, 0.047, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(14.0, min(w, h) * 0.15)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let aspect = w / h
            let p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5)

            // Deep cyber-studio gradient mixing mint top sheen, obsidian core, violet base lift.
            let top_tint = (1.0 - smoothstep(0.0, 0.62, uv.y)) * 0.16
            let bot_tint = smoothstep(0.45, 1.0, uv.y) * 0.24
            var col = self.base_color.xyz
                + self.mint_color.xyz * top_tint
                + self.violet_color.xyz * bot_tint

            // Procedural 3D-feel energy ribbon arcs sweeping behind the mascot (Images 3 & 5).
            let wave1 = sin(p.x * 3.1 + t * 1.45) * 0.14 + 0.04 * cos(t * 0.8)
            let ribbon1 = 1.0 - smoothstep(0.008, 0.072, abs(p.y - wave1))
            let wave2 = cos(p.x * 2.5 - t * 1.15) * 0.17 - 0.05
            let ribbon2 = 1.0 - smoothstep(0.008, 0.085, abs(p.y - wave2))
            col = col + self.volt_color.xyz * (ribbon1 * (0.24 + self.pulse * 0.35))
            col = col + self.violet_color.xyz * (ribbon2 * (0.28 + self.pulse * 0.22))

            // Subtle perspective depth grid horizon near the sneaker floor + radial rim glow.
            let floor_glow = exp(-abs(uv.y - 0.80) * 10.0) * (0.20 + self.pulse * 0.35)
            col = col + self.mint_color.xyz * floor_glow

            // Tilted 3D perspective orbital halo behind head & mid-body (Images 1 & 5).
            let rot_a = 0.22 * sin(t * 0.72)
            let ca = cos(rot_a)
            let sa = sin(rot_a)
            let hp = p - vec2(0.0, -0.18)
            let hrot = vec2(hp.x * ca - hp.y * sa, hp.x * sa + hp.y * ca)
            let halo_d = length(hrot / vec2(0.46, 0.095))
            let halo_ring = smoothstep(1.08, 0.99, halo_d) * smoothstep(0.86, 0.96, halo_d)
            let node_angle = t * 2.1
            let node_pos = vec2(cos(node_angle) * 0.45, sin(node_angle) * 0.092)
            let node_glint = 1.0 - smoothstep(0.005, 0.055, length(hrot - node_pos))
            col = col + self.magenta_color.xyz * (halo_ring * (0.58 + self.pulse * 0.42))
            col = col + vec3(1.0, 0.96, 1.0) * (node_glint * (0.78 + self.pulse * 0.22))

            // Pulsing cyber radar target reticle in the upper right quadrant (Image 6).
            let radar_p = p - vec2(aspect * 0.34, -0.27)
            let rd = length(radar_p)
            let r_ring1 = smoothstep(0.115, 0.105, rd) * smoothstep(0.092, 0.100, rd)
            let r_ring2 = smoothstep(0.068, 0.059, rd) * smoothstep(0.048, 0.055, rd)
            let radar_pulse = 0.45 + 0.55 * (0.5 + 0.5 * sin(t * 3.0))
            col = col + self.volt_color.xyz * ((r_ring1 + r_ring2 * 0.8) * 0.35 * radar_pulse)

            // Floating cyber shard glint left & right (Image 4).
            let shard_l = length(p - vec2(-aspect * 0.36, 0.05 + sin(t * 1.8) * 0.035))
            let shard_r = length(p - vec2(aspect * 0.37, 0.14 + cos(t * 1.5) * 0.035))
            col = col + self.volt_color.xyz * ((1.0 - smoothstep(0.01, 0.055, shard_l)) * 0.36)
            col = col + self.mint_color.xyz * ((1.0 - smoothstep(0.01, 0.048, shard_r)) * 0.34)

            // Expanding radial shockwave ring triggered when tapping/booping the mascot.
            if self.pulse > 0.005 {
                let wave_r = (1.0 - self.pulse) * 0.72 + 0.08
                let shock_d = abs(length(p) - wave_r)
                let shock = (1.0 - smoothstep(0.0, 0.06, shock_d)) * self.pulse
                col = col + self.volt_color.xyz * (shock * 0.85)
            }

            // Scrolling diagonal hazard speed-stripes along top/bottom HUD rails (Images 1 & 6).
            let rail_top = 1.0 - smoothstep(0.024, 0.038, uv.y)
            let rail_bot = smoothstep(0.962, 0.976, uv.y)
            let rail_mask = clamp(rail_top + rail_bot, 0.0, 1.0)
            let stripe = fract((uv.x * 16.0 - uv.y * 10.0) - t * 0.55)
            let bar = smoothstep(0.42, 0.52, stripe) * (1.0 - smoothstep(0.88, 0.96, stripe))
            col = mix(col, self.volt_color.xyz * 0.58, bar * rail_mask * 0.75)

            // Frosted Liquid Glass specular dome + volt/magenta corner rim shimmer.
            let rim_mix = clamp(uv.x * 0.6 + uv.y * 0.4, 0.0, 1.0)
            let rim_col = mix(self.volt_color.xyz, self.magenta_color.xyz, rim_mix)
            let dome = (1.0 - smoothstep(0.0, 0.42, uv.y)) * 0.065
            col = col + vec3(dome, dome, dome)

            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.96))
            sdf.stroke(vec4(rim_col, 0.48 + self.pulse * 0.32), 1.15)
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
        base_color: vec4(0.055, 0.075, 0.070, 1.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(14.0, min(w, h) * 0.15)
            sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

            let uv = self.pos
            let t = self.time * self.motion_scale
            let p = uv - vec2(0.5, 0.5)

            // Iridescent Converse/Air-inspired dual gradient aura (Images 3 & 5).
            var col = self.base_color.xyz
                + self.violet_color.xyz * ((1.0 - smoothstep(0.0, 0.72, uv.y)) * 0.24)
                + self.mint_color.xyz * (smoothstep(0.45, 1.0, uv.x) * 0.10)

            // Swirling volt-lime & violet energy halos framing the floating spotlight sneaker (Image 3).
            let orbit = sin(p.x * 4.5 - t * 1.6) * 0.16
            let trail = 1.0 - smoothstep(0.01, 0.085, abs(p.y - orbit))
            let ring_d = length((p - vec2(0.0, -0.02)) / vec2(0.36, 0.28))
            let holo_ring = smoothstep(1.06, 0.98, ring_d) * smoothstep(0.88, 0.95, ring_d)
            col = col + self.volt_color.xyz * (trail * 0.26 + holo_ring * 0.28)
            col = col + self.violet_color.xyz * (holo_ring * 0.22)

            // Twin swinging shoelace suspension cords visible above & beside center frame (Image 5).
            let sway = sin(t * 1.45) * 0.028 * smoothstep(0.0, 0.42, uv.y)
            let cord_l = 1.0 - smoothstep(0.002, 0.010, abs(uv.x - (0.39 + sway)))
            let cord_r = 1.0 - smoothstep(0.002, 0.010, abs(uv.x - (0.61 + sway * 0.85)))
            let cord_mask = 1.0 - smoothstep(0.24, 0.50, uv.y)
            col = col + vec3(0.90, 0.97, 1.0) * ((cord_l + cord_r) * cord_mask * 0.48)

            // Breathing levitation contact shadow right beneath floating shoe lens (Image 3).
            let lift = 0.5 + 0.5 * sin(t * 2.2)
            let sd = (uv - vec2(0.5, 0.72)) / vec2(0.24 + 0.028 * lift, 0.036)
            let shadow = (1.0 - smoothstep(0.18, 1.0, dot(sd, sd))) * 0.58
            col = mix(col, vec3(0.01, 0.02, 0.02), shadow)

            let rim = mix(self.violet_color.xyz, self.volt_color.xyz, clamp(uv.x, 0.0, 1.0))
            let final_col = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
            sdf.fill_keep(vec4(final_col, 0.94))
            sdf.stroke(vec4(rim, 0.46), 1.05)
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
