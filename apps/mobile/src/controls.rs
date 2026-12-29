//! iOS-exact interactive design-system controls:
//! - `MotionSwitch`: 51x31 capsule track, 27dp white thumb (2dp inset, soft
//!   shadow, zero hard outline) inside a 48dp touch row; 17sp label left;
//!   `TOGGLE_ON` / `TOGGLE_OFF` track interpolated directly with thumb position;
//!   press-hold stretch 1.18 anchored at edge being left; 1:1 drag + flick
//!   release velocity into `SPRING_SWITCH` (0.78 / 700); `VirtualKey` haptic
//!   strictly on value change; TalkBack `Role::Switch` semantics.
//! - `SegmentedControl`: sliding pill on `SPRING_SEGMENT` (0.8 / 400),
//!   draw-phase position read, label tint crossfade, press stretch, `Tick`.

use fsociety_fx::motion::tokens::{SPRING_SEGMENT, SPRING_SWITCH};
use fsociety_fx::MotionValue;
use makepad_widgets::makepad_platform::a11y_tree::{
    ActionRequest, ActionResult, Actions as A11yActions, Node as A11yNode, Role as A11yRole,
    Toggle as A11yToggle,
};
use makepad_widgets::makepad_platform::event::TouchState;
use makepad_widgets::*;

pub const SWITCH_TRACK_W: f64 = 51.0;
pub const SWITCH_TRACK_H: f64 = 31.0;
pub const SWITCH_THUMB_PAD: f64 = 2.0;
pub const SWITCH_THUMB_PRESS_STRETCH: f32 = 1.18;
pub const SWITCH_ROW_MIN_H: f64 = 48.0;
pub const SWITCH_DRAG_SLOP_PX: f64 = 4.0;
pub const SWITCH_FLICK_VEL: f32 = 1.8;
pub const SEGMENT_HEIGHT: f64 = 48.0;

#[derive(Clone, Debug, Default)]
pub enum MotionSwitchAction {
    #[default]
    None,
    Changed(bool),
}

#[derive(Clone, Debug, Default)]
pub enum SegmentedControlAction {
    #[default]
    None,
    Changed(usize),
}

fn theme_vec4(rgb: fsociety_theme::Rgb, alpha: f32) -> Vec4f {
    vec4(
        f32::from(rgb.0) / 255.0,
        f32::from(rgb.1) / 255.0,
        f32::from(rgb.2) / 255.0,
        alpha,
    )
}

fn lerp_vec4(a: Vec4f, b: Vec4f, t: f32) -> Vec4f {
    vec4(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
        a.w + (b.w - a.w) * t,
    )
}

/// Compute the thumb rect for progress `0.0..=1.0` inside the 51x31 `track`.
/// While pressed (and not reduced motion), stretches horizontally by `1.18`
/// anchored at the edge being left.
pub fn compute_switch_thumb_rect(
    track: Rect,
    progress: f32,
    pressed: bool,
    target_on: bool,
) -> Rect {
    let p = progress.clamp(-0.08, 1.08) as f64;
    let base_d = (track.size.y - SWITCH_THUMB_PAD * 2.0).max(1.0);
    let stretch = if pressed {
        f64::from(SWITCH_THUMB_PRESS_STRETCH)
    } else {
        1.0
    };
    let w = base_d * stretch;
    let travel = (track.size.x - SWITCH_THUMB_PAD * 2.0 - base_d).max(0.0);
    let base_x = track.pos.x + SWITCH_THUMB_PAD + travel * p;
    let x = if pressed && target_on {
        base_x
    } else if pressed && !target_on {
        base_x + base_d - w
    } else {
        base_x
    };
    Rect {
        pos: dvec2(x, track.pos.y + SWITCH_THUMB_PAD),
        size: dvec2(w, base_d),
    }
}

/// Decide the final boolean state on drag release using flick velocity or half travel.
pub fn switch_release_target(progress: f32, velocity_units_per_sec: f32) -> bool {
    if velocity_units_per_sec.abs() >= SWITCH_FLICK_VEL {
        velocity_units_per_sec > 0.0
    } else {
        progress >= 0.5
    }
}

/// Compute release velocity in normalized switch units/s from recent `(x, time)` samples.
fn release_velocity_units(samples: &[(f64, f64)], travel_px: f64) -> f32 {
    if samples.len() < 2 || travel_px <= 1.0 {
        return 0.0;
    }
    let Some(&(last_x, last_t)) = samples.last() else {
        return 0.0;
    };
    let start = samples
        .iter()
        .find(|(_, t)| last_t - *t <= 0.1)
        .copied()
        .unwrap_or(samples[0]);
    let dt = last_t - start.1;
    if dt <= 0.008 {
        return 0.0;
    }
    (((last_x - start.0) / dt) / travel_px).clamp(-14.0, 14.0) as f32
}

/// Hit-test a segment index (`0..count`) inside `bar`.
pub fn segment_index_at_x(abs_x: f64, bar: Rect, count: usize) -> usize {
    if count <= 1 || bar.size.x <= 1.0 {
        return 0;
    }
    let inner_x = (abs_x - bar.pos.x - 4.0).max(0.0);
    let step = ((bar.size.x - 8.0) / count as f64).max(1.0);
    (inner_x / step).floor().clamp(0.0, (count - 1) as f64) as usize
}

/// Proximity weight (`0..=1`) for crossfading segmented label tint.
pub fn segment_proximity(animated_pos: f32, index: usize) -> f32 {
    (1.0 - (animated_pos - index as f32).abs()).clamp(0.0, 1.0)
}

script_mod! {
    use mod.prelude.widgets_internal.*

    set_type_default() do #(DrawControlPill::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(0.14, 0.145, 0.165, 1.0))
        border_color: uniform(vec4(0.96, 0.96, 0.97, 0.12))
        border_size: uniform(0.5)
        border_radius: uniform(15.5)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let inset = self.border_size
            let w = max(self.rect_size.x - inset * 2.0, 1.0)
            let h = max(self.rect_size.y - inset * 2.0, 1.0)
            let r = min(self.border_radius, min(w, h) * 0.5)
            sdf.box_all(inset, inset, w, h, r, r, r, r)
            sdf.fill_keep(self.color)
            if self.border_size > 0.0 && self.border_color.a > 0.001 {
                sdf.stroke(self.border_color, self.border_size)
            }
            return sdf.result
        }
    }

    mod.widgets.MotionSwitchBase = #(MotionSwitchWidget::register_widget(vm))
    mod.widgets.MotionSwitch = set_type_default() do mod.widgets.MotionSwitchBase{
        width: Fill
        height: 48
        draw_label +: {
            text_style: theme.font_regular{font_size: 17.0}
            color: #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
        }
    }

    mod.widgets.SegmentedControlBase = #(SegmentedControlWidget::register_widget(vm))
    mod.widgets.SegmentedControl = set_type_default() do mod.widgets.SegmentedControlBase{
        width: Fill
        height: 48
        draw_label +: {
            text_style: theme.font_bold{font_size: 13.0}
            color: #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawControlPill {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    color: Vec4f,
    #[live]
    border_color: Vec4f,
    #[live]
    border_size: f32,
    #[live]
    border_radius: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct MotionSwitchWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    text: ArcStringMut,
    #[redraw]
    #[live]
    draw_track: DrawControlPill,
    #[live]
    draw_thumb_shadow: DrawControlPill,
    #[live]
    draw_thumb: DrawControlPill,
    #[live]
    draw_label: DrawText,
    #[rust]
    area: Area,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    checked: bool,
    #[rust]
    pressed: bool,
    #[rust]
    dragging: bool,
    #[rust]
    drag_start_x: f64,
    #[rust]
    drag_start_progress: f32,
    #[rust]
    drag_samples: Vec<(f64, f64)>,
    #[rust]
    pointer_id: Option<u64>,
    #[rust]
    reduced_motion: bool,
    #[rust]
    thumb: Option<MotionValue>,
}

impl MotionSwitchWidget {
    fn ensure_motion(&mut self) -> &mut MotionValue {
        let checked = self.checked;
        self.thumb.get_or_insert_with(|| {
            MotionValue::unit_spring(if checked { 1.0 } else { 0.0 }, SPRING_SWITCH)
        })
    }

    fn travel_px(&self) -> f64 {
        let base_d = (SWITCH_TRACK_H - SWITCH_THUMB_PAD * 2.0).max(1.0);
        (SWITCH_TRACK_W - SWITCH_THUMB_PAD * 2.0 - base_d).max(1.0)
    }

    pub fn set_state(&mut self, cx: &mut Cx, checked: bool, label: &str, reduced_motion: bool) {
        let text_changed = self.text.as_ref() != label;
        let state_changed = self.checked != checked || self.reduced_motion != reduced_motion;
        if text_changed {
            self.text.as_mut_empty().push_str(label);
        }
        self.reduced_motion = reduced_motion;
        if self.checked != checked || self.thumb.is_none() {
            self.checked = checked;
            let target = if checked { 1.0 } else { 0.0 };
            let mv = self.ensure_motion();
            if reduced_motion {
                mv.set_immediate(target);
                self.next_frame = NextFrame::default();
                self.last_time = None;
            } else {
                mv.set_target(target);
                self.next_frame = cx.new_next_frame();
            }
        }
        if text_changed || state_changed {
            self.area.redraw(cx);
        }
    }

    fn commit_value(&mut self, cx: &mut Cx, next: bool, release_vel: f32) {
        let changed = self.checked != next;
        self.checked = next;
        let target = if next { 1.0 } else { 0.0 };
        let reduced = self.reduced_motion;
        let mv = self.ensure_motion();
        if reduced {
            mv.set_immediate(target);
            self.next_frame = NextFrame::default();
            self.last_time = None;
        } else {
            mv.release(target, release_vel, SPRING_SWITCH);
            self.next_frame = cx.new_next_frame();
        }
        if changed {
            cx.haptic_feedback(HapticFeedback::VirtualKey);
            cx.widget_action(self.widget_uid(), MotionSwitchAction::Changed(self.checked));
        }
        self.area.redraw(cx);
    }

    fn toggle_from_user(&mut self, cx: &mut Cx) {
        self.commit_value(cx, !self.checked, 0.0);
    }

    fn start_pointer(&mut self, cx: &mut Cx, uid: u64, abs: Vec2d) {
        if self.area.is_valid(cx) && self.area.clipped_rect(cx).contains(abs) {
            let now = Cx::monotonic_now();
            self.pointer_id = Some(uid);
            self.pressed = true;
            self.dragging = false;
            self.drag_start_x = abs.x;
            self.drag_start_progress = self
                .thumb
                .as_ref()
                .map_or(if self.checked { 1.0 } else { 0.0 }, MotionValue::value);
            self.drag_samples.clear();
            self.drag_samples.push((abs.x, now));
            self.area.redraw(cx);
        }
    }

    fn move_pointer(&mut self, cx: &mut Cx, abs: Vec2d) {
        if !self.pressed {
            return;
        }
        let now = Cx::monotonic_now();
        let dx = abs.x - self.drag_start_x;
        if !self.dragging && dx.abs() >= SWITCH_DRAG_SLOP_PX {
            self.dragging = true;
        }
        if self.dragging {
            let travel = self.travel_px();
            let p = (self.drag_start_progress + (dx / travel) as f32).clamp(0.0, 1.0);
            self.drag_samples.push((abs.x, now));
            if self.drag_samples.len() > 10 {
                self.drag_samples.remove(0);
            }
            let mv = self.ensure_motion();
            mv.set_immediate(p);
            self.area.redraw(cx);
        }
    }

    fn finish_pointer(&mut self, cx: &mut Cx, abs: Vec2d, canceled: bool) {
        let was_pressed = self.pressed;
        let was_dragging = self.dragging;
        self.pressed = false;
        self.dragging = false;
        self.pointer_id = None;
        if !was_pressed {
            return;
        }
        if canceled {
            let keep = self.checked;
            self.commit_value(cx, keep, 0.0);
            return;
        }
        if was_dragging {
            let progress = self
                .thumb
                .as_ref()
                .map_or(if self.checked { 1.0 } else { 0.0 }, MotionValue::value);
            let vel = release_velocity_units(&self.drag_samples, self.travel_px());
            let next = switch_release_target(progress, vel);
            self.commit_value(cx, next, vel);
        } else if self.area.is_valid(cx) && self.area.clipped_rect(cx).contains(abs) {
            self.toggle_from_user(cx);
        } else {
            self.area.redraw(cx);
        }
    }
}

impl Widget for MotionSwitchWidget {
    fn semantics(&self, _cx: &Cx, node: &mut A11yNode) {
        node.role = A11yRole::Switch;
        node.toggle = if self.checked {
            A11yToggle::On
        } else {
            A11yToggle::Off
        };
        node.actions
            .insert(A11yActions::PRESS | A11yActions::TOGGLE);
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, self.text.as_ref());
    }

    fn handle_action(
        &mut self,
        cx: &mut Cx,
        action: &ActionRequest,
        _scope: &mut Scope,
    ) -> ActionResult {
        if action.action.contains(A11yActions::PRESS) || action.action.contains(A11yActions::TOGGLE)
        {
            self.toggle_from_user(cx);
            ActionResult::Handled
        } else {
            ActionResult::Unhandled
        }
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let dt = self
                .last_time
                .map(|prev| (next.time - prev).clamp(0.0, 1.0 / 30.0) as f32)
                .unwrap_or(1.0 / 60.0);
            self.last_time = Some(next.time);
            let reduced = self.reduced_motion;
            let mv = self.ensure_motion();
            let active = mv.step(dt, reduced);
            self.area.redraw(cx);
            if active {
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
            }
        }

        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => self.start_pointer(cx, touch.uid, touch.abs),
                        TouchState::Move if self.pointer_id == Some(touch.uid) => {
                            self.move_pointer(cx, touch.abs);
                        }
                        TouchState::Stop if self.pointer_id == Some(touch.uid) => {
                            self.finish_pointer(cx, touch.abs, false);
                        }
                        TouchState::Cancel if self.pointer_id == Some(touch.uid) => {
                            self.finish_pointer(cx, touch.abs, true);
                        }
                        _ => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => {
                self.start_pointer(cx, 0, e.abs);
            }
            Event::MouseMove(e) if self.pressed => {
                self.move_pointer(cx, e.abs);
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                self.finish_pointer(cx, e.abs, false);
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let mut draw_walk = walk;
        if matches!(draw_walk.height, Size::Fit { .. }) {
            draw_walk.height = Size::Fixed(SWITCH_ROW_MIN_H);
        }
        cx.begin_turtle(draw_walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x > 40.0 && rect.size.y >= SWITCH_TRACK_H {
            let track_rect = Rect {
                pos: dvec2(
                    rect.pos.x + rect.size.x - SWITCH_TRACK_W,
                    rect.pos.y + (rect.size.y - SWITCH_TRACK_H) * 0.5,
                ),
                size: dvec2(SWITCH_TRACK_W, SWITCH_TRACK_H),
            };
            let label_w = (rect.size.x - SWITCH_TRACK_W - 12.0).max(0.0);
            self.draw_label.color = theme_vec4(fsociety_theme::PAPER, 1.0);
            let label_walk = Walk {
                abs_pos: Some(rect.pos),
                width: Size::Fixed(label_w),
                height: Size::Fixed(rect.size.y),
                ..Walk::default()
            };
            self.draw_label
                .draw_walk(cx, label_walk, Align { x: 0.0, y: 0.5 }, self.text.as_ref());

            let progress = self
                .thumb
                .as_ref()
                .map_or(if self.checked { 1.0 } else { 0.0 }, MotionValue::value);
            let p_clamped = progress.clamp(0.0, 1.0);
            let off_track = theme_vec4(fsociety_theme::TOGGLE_OFF, 1.0);
            let on_track = theme_vec4(fsociety_theme::TOGGLE_ON, 1.0);
            self.draw_track.color = lerp_vec4(off_track, on_track, p_clamped);
            self.draw_track.border_size = 0.0;
            self.draw_track.border_radius = (SWITCH_TRACK_H * 0.5) as f32;
            self.draw_track.draw_abs(cx, track_rect);

            let stretch = self.pressed && !self.reduced_motion;
            let thumb_rect =
                compute_switch_thumb_rect(track_rect, progress, stretch, !self.checked);
            // Soft iOS thumb drop shadow, zero hard outline.
            let shadow_rect = Rect {
                pos: dvec2(thumb_rect.pos.x, thumb_rect.pos.y + 1.5),
                size: thumb_rect.size,
            };
            self.draw_thumb_shadow.color = vec4(0.0, 0.0, 0.0, 0.24);
            self.draw_thumb_shadow.border_size = 0.0;
            self.draw_thumb_shadow.border_radius = (thumb_rect.size.y * 0.5) as f32;
            self.draw_thumb_shadow.draw_abs(cx, shadow_rect);

            self.draw_thumb.color = vec4(1.0, 1.0, 1.0, 1.0);
            self.draw_thumb.border_size = 0.0;
            self.draw_thumb.border_radius = (thumb_rect.size.y * 0.5) as f32;
            self.draw_thumb.draw_abs(cx, thumb_rect);
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct SegmentedControlWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_shell: DrawControlPill,
    #[live]
    draw_pill: DrawControlPill,
    #[live]
    draw_label: DrawText,
    #[rust]
    area: Area,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    last_time: Option<f64>,
    #[rust]
    labels: Vec<String>,
    #[rust]
    selected: usize,
    #[rust]
    pressed: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    pill_pos: Option<MotionValue>,
}

impl SegmentedControlWidget {
    fn ensure_motion(&mut self) -> &mut MotionValue {
        let initial = self.selected as f32;
        self.pill_pos
            .get_or_insert_with(|| MotionValue::unit_spring(initial, SPRING_SEGMENT))
    }

    pub fn set_items(
        &mut self,
        cx: &mut Cx,
        labels: &[&str],
        selected: usize,
        reduced_motion: bool,
    ) {
        let labels_changed = self.labels.len() != labels.len()
            || self
                .labels
                .iter()
                .zip(labels.iter())
                .any(|(a, b)| a.as_str() != *b);
        if labels_changed {
            self.labels = labels.iter().map(|s| (*s).to_owned()).collect();
        }
        let clamped = selected.min(self.labels.len().saturating_sub(1));
        let sel_changed = self.selected != clamped || self.reduced_motion != reduced_motion;
        self.reduced_motion = reduced_motion;
        if sel_changed || self.pill_pos.is_none() {
            self.selected = clamped;
            let mv = self.ensure_motion();
            if reduced_motion {
                mv.set_immediate(clamped as f32);
                self.next_frame = NextFrame::default();
                self.last_time = None;
            } else {
                mv.set_target(clamped as f32);
                self.next_frame = cx.new_next_frame();
            }
        }
        if labels_changed || sel_changed {
            self.area.redraw(cx);
        }
    }

    fn select_index(&mut self, cx: &mut Cx, index: usize) {
        let clamped = index.min(self.labels.len().saturating_sub(1));
        if clamped == self.selected {
            return;
        }
        self.selected = clamped;
        let reduced = self.reduced_motion;
        let mv = self.ensure_motion();
        if reduced {
            mv.set_immediate(clamped as f32);
            self.next_frame = NextFrame::default();
            self.last_time = None;
        } else {
            mv.set_target(clamped as f32);
            self.next_frame = cx.new_next_frame();
        }
        cx.haptic_feedback(HapticFeedback::Tick);
        cx.widget_action(
            self.widget_uid(),
            SegmentedControlAction::Changed(self.selected),
        );
        self.area.redraw(cx);
    }
}

impl Widget for SegmentedControlWidget {
    fn semantics(&self, _cx: &Cx, node: &mut A11yNode) {
        node.role = A11yRole::TabList;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Segmented control");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let dt = self
                .last_time
                .map(|prev| (next.time - prev).clamp(0.0, 1.0 / 30.0) as f32)
                .unwrap_or(1.0 / 60.0);
            self.last_time = Some(next.time);
            let reduced = self.reduced_motion;
            let mv = self.ensure_motion();
            let active = mv.step(dt, reduced);
            self.area.redraw(cx);
            if active {
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
            }
        }

        if self.labels.is_empty() || !self.area.is_valid(cx) {
            return;
        }
        let rect = self.area.clipped_rect(cx);
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start if rect.contains(touch.abs) => {
                            self.pressed = true;
                            self.area.redraw(cx);
                        }
                        TouchState::Stop => {
                            let was_pressed = self.pressed;
                            self.pressed = false;
                            if was_pressed && rect.contains(touch.abs) {
                                let idx = segment_index_at_x(touch.abs.x, rect, self.labels.len());
                                self.select_index(cx, idx);
                            } else if was_pressed {
                                self.area.redraw(cx);
                            }
                        }
                        TouchState::Cancel if self.pressed => {
                            self.pressed = false;
                            self.area.redraw(cx);
                        }
                        _ => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() && rect.contains(e.abs) => {
                self.pressed = true;
                self.area.redraw(cx);
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                let was_pressed = self.pressed;
                self.pressed = false;
                if was_pressed && rect.contains(e.abs) {
                    let idx = segment_index_at_x(e.abs.x, rect, self.labels.len());
                    self.select_index(cx, idx);
                } else if was_pressed {
                    self.area.redraw(cx);
                }
            }
            _ => {}
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let mut draw_walk = walk;
        if matches!(draw_walk.height, Size::Fit { .. }) {
            draw_walk.height = Size::Fixed(SEGMENT_HEIGHT);
        }
        cx.begin_turtle(draw_walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x > 20.0 && rect.size.y > 16.0 && !self.labels.is_empty() {
            self.draw_shell.color = theme_vec4(fsociety_theme::PANEL_SUBTLE, 1.0);
            self.draw_shell.border_color = theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 0.10);
            self.draw_shell.border_size = 0.5;
            self.draw_shell.border_radius = (rect.size.y * 0.5) as f32;
            self.draw_shell.draw_abs(cx, rect);

            let count = self.labels.len();
            let pad = 4.0;
            let step = ((rect.size.x - pad * 2.0) / count as f64).max(1.0);
            let animated = self
                .pill_pos
                .as_ref()
                .map_or(self.selected as f32, MotionValue::value)
                .clamp(0.0, (count - 1) as f32);
            let sx = if self.pressed && !self.reduced_motion {
                1.05
            } else {
                1.0
            };
            let sy = if self.pressed && !self.reduced_motion {
                0.95
            } else {
                1.0
            };
            let pill_h_base = (rect.size.y - pad * 2.0).max(1.0);
            let pill_w = step * sx;
            let pill_h = pill_h_base * sy;
            let cx_mid = rect.pos.x + pad + step * (f64::from(animated) + 0.5);
            let cy_mid = rect.pos.y + rect.size.y * 0.5;
            let pill_rect = Rect {
                pos: dvec2(cx_mid - pill_w * 0.5, cy_mid - pill_h * 0.5),
                size: dvec2(pill_w, pill_h),
            };
            self.draw_pill.color = theme_vec4(fsociety_theme::PANEL_RAISED, 1.0);
            self.draw_pill.border_color = theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 0.18);
            self.draw_pill.border_size = 0.5;
            self.draw_pill.border_radius = (pill_rect.size.y * 0.5) as f32;
            self.draw_pill.draw_abs(cx, pill_rect);

            let idle_col = theme_vec4(fsociety_theme::STEEL, 0.88);
            let active_col = theme_vec4(fsociety_theme::PAPER, 1.0);
            for (index, label) in self.labels.iter().enumerate() {
                let prox = segment_proximity(animated, index);
                self.draw_label.color = lerp_vec4(idle_col, active_col, prox);
                let walk = Walk {
                    abs_pos: Some(dvec2(rect.pos.x + pad + step * index as f64, rect.pos.y)),
                    width: Size::Fixed(step),
                    height: Size::Fixed(rect.size.y),
                    ..Walk::default()
                };
                self.draw_label
                    .draw_walk(cx, walk, Align { x: 0.5, y: 0.5 }, label);
            }
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn set_switch_state(
    cx: &mut Cx,
    widget: &WidgetRef,
    checked: bool,
    label: &str,
    reduced_motion: bool,
) {
    if let Some(mut sw) = widget.borrow_mut::<MotionSwitchWidget>() {
        sw.set_state(cx, checked, label, reduced_motion);
    }
}

pub(crate) fn switch_changed(widget: &WidgetRef, actions: &Actions) -> Option<bool> {
    if let Some(item) = actions.find_widget_action(widget.widget_uid()) {
        if let MotionSwitchAction::Changed(value) = item.cast() {
            return Some(value);
        }
    }
    None
}

pub(crate) fn set_segmented_items(
    cx: &mut Cx,
    widget: &WidgetRef,
    labels: &[&str],
    selected: usize,
    reduced_motion: bool,
) {
    if let Some(mut seg) = widget.borrow_mut::<SegmentedControlWidget>() {
        seg.set_items(cx, labels, selected, reduced_motion);
    }
}

pub(crate) fn segmented_changed(widget: &WidgetRef, actions: &Actions) -> Option<usize> {
    if let Some(item) = actions.find_widget_action(widget.widget_uid()) {
        if let SegmentedControlAction::Changed(index) = item.cast() {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{
        compute_switch_thumb_rect, segment_index_at_x, segment_proximity, switch_release_target,
        SWITCH_THUMB_PRESS_STRETCH, SWITCH_TRACK_H, SWITCH_TRACK_W,
    };
    use makepad_widgets::{dvec2, Rect};

    #[test]
    fn switch_thumb_is_27dp_inside_51x31_and_stretches_from_left_edge() {
        let track = Rect {
            pos: dvec2(0.0, 0.0),
            size: dvec2(SWITCH_TRACK_W, SWITCH_TRACK_H),
        };
        let rest_off = compute_switch_thumb_rect(track, 0.0, false, true);
        assert!((rest_off.size.x - 27.0).abs() < 1e-6);
        assert!((rest_off.size.y - 27.0).abs() < 1e-6);
        let press_off = compute_switch_thumb_rect(track, 0.0, true, true);
        assert!((press_off.pos.x - rest_off.pos.x).abs() < 1e-6);
        assert!(
            (press_off.size.x / rest_off.size.x - f64::from(SWITCH_THUMB_PRESS_STRETCH)).abs()
                < 1e-5
        );

        let rest_on = compute_switch_thumb_rect(track, 1.0, false, false);
        let press_on = compute_switch_thumb_rect(track, 1.0, true, false);
        let rest_right = rest_on.pos.x + rest_on.size.x;
        let press_right = press_on.pos.x + press_on.size.x;
        assert!((press_right - rest_right).abs() < 1e-6);
    }

    #[test]
    fn switch_release_uses_flick_velocity_or_half_position() {
        assert!(switch_release_target(0.2, 3.0));
        assert!(!switch_release_target(0.8, -3.0));
        assert!(switch_release_target(0.55, 0.0));
        assert!(!switch_release_target(0.45, 0.0));
    }

    #[test]
    fn segment_hit_test_and_proximity_stay_bounded() {
        let bar = Rect {
            pos: dvec2(16.0, 0.0),
            size: dvec2(308.0, 48.0),
        };
        assert_eq!(segment_index_at_x(25.0, bar, 3), 0);
        assert_eq!(segment_index_at_x(170.0, bar, 3), 1);
        assert_eq!(segment_index_at_x(320.0, bar, 3), 2);
        assert_eq!(segment_index_at_x(999.0, bar, 3), 2);
        assert!((segment_proximity(1.0, 1) - 1.0).abs() < 1e-5);
        assert!((segment_proximity(1.0, 0)).abs() < 1e-5);
    }
}
