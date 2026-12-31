//! Custom floating bottom dock with sliding selection pill, liquid stretch,
//! synchronized icon scaling, labels, badge pop, and drag/tap math helpers.

use crate::routes::Tab;
use makepad_widgets::makepad_draw::DrawSvg;
use makepad_widgets::*;

pub const TAB_COUNT: usize = 5;
pub const DOCK_PAD_X: f64 = 5.0;
pub const DOCK_PAD_Y: f64 = 5.0;
pub const DOCK_TOUCH_SLOP_PX: f64 = 8.0;

pub const DOCK_LABELS: [&str; TAB_COUNT] = ["Home", "Shop", "Kicks", "Reality", "Account"];

pub const DOCK_TABS: [Tab; TAB_COUNT] =
    [Tab::Home, Tab::Shop, Tab::Shoes, Tab::Reality, Tab::Account];

pub fn tab_to_index(tab: Tab) -> usize {
    match tab {
        Tab::Home => 0,
        Tab::Shop => 1,
        Tab::Shoes => 2,
        Tab::Reality => 3,
        Tab::Account => 4,
    }
}

pub fn index_to_tab(index: usize) -> Tab {
    DOCK_TABS[index.min(TAB_COUNT - 1)]
}

/// Pure liquid stretch derived from motion lag: strictly `(1.0, 1.0)` at rest.
pub fn liquid_stretch(animated_pos: f32, target_pos: f32) -> (f32, f32) {
    let lag = (target_pos - animated_pos).abs().clamp(0.0, 1.0);
    let sx = 1.0 + lag * 0.16;
    let sy = 1.0 - lag * 0.16 * 0.5;
    (sx, sy)
}

/// Droplet lift derived purely from lag: adds up to +5dp width/height while
/// travelling or dragged, strictly `0.0` at rest.
pub fn droplet_lift_px(animated_pos: f32, target_pos: f32) -> f64 {
    let lag = (target_pos - animated_pos).abs().clamp(0.0, 1.0) as f64;
    lag * 5.0
}

/// Icon scale synchronized to the exact same spring as the sliding pill.
pub fn icon_scale_for_tab(animated_pos: f32, tab_index: usize) -> f32 {
    let proximity = (1.0 - (animated_pos - tab_index as f32).abs()).clamp(0.0, 1.0);
    1.0 + 0.08 * proximity
}

/// Linear proximity tint weight in `0..=1` matching the pill position.
pub fn tab_proximity(animated_pos: f32, tab_index: usize) -> f32 {
    (1.0 - (animated_pos - tab_index as f32).abs()).clamp(0.0, 1.0)
}

/// Width of one tab slot inside the dock capsule.
pub fn tab_step_px(bar_rect: Rect) -> f64 {
    ((bar_rect.size.x - DOCK_PAD_X * 2.0) / TAB_COUNT as f64).max(1.0)
}

/// Continuous tab index (`0.0..=4.0`) for an absolute pointer X coordinate.
pub fn pos_from_x(abs_x: f64, bar_rect: Rect) -> f32 {
    let step = tab_step_px(bar_rect);
    let raw = (abs_x - (bar_rect.pos.x + DOCK_PAD_X)) / step - 0.5;
    raw.clamp(0.0, (TAB_COUNT - 1) as f64) as f32
}

/// Rounded tab slot index (`0..=4`).
pub fn tab_index_from_pos(pos: f32) -> usize {
    pos.round().clamp(0.0, (TAB_COUNT - 1) as f32) as usize
}

/// Estimate release velocity in tab-index units/s from recent `(abs_x, time)` samples.
pub fn release_velocity_tabs_per_sec(samples: &[(f64, f64)], bar_rect: Rect) -> f32 {
    if samples.len() < 2 {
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
    let v_px = (last_x - start.0) / dt;
    let step = tab_step_px(bar_rect);
    (v_px / step).clamp(-18.0, 18.0) as f32
}

/// Column-major 2D scale matrix centered on `rect`'s midpoint.
pub fn scale_about_center(rect: Rect, sx: f32, sy: f32) -> Mat4f {
    let cx = (rect.pos.x + rect.size.x * 0.5) as f32;
    let cy = (rect.pos.y + rect.size.y * 0.5) as f32;
    Mat4f {
        v: [
            sx,
            0.0,
            0.0,
            0.0,
            0.0,
            sy,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            cx - cx * sx,
            cy - cy * sy,
            0.0,
            1.0,
        ],
    }
}

/// Apply a view transform to a `DrawListId` and its recorded child lists.
pub fn set_draw_list_transform(cx: &mut Cx, draw_list_id: DrawListId, mat: &Mat4f) {
    fn apply_recur(id: DrawListId, cx: &mut Cx, mat: &Mat4f) {
        if cx.draw_lists.is_id_freed(id) {
            return;
        }
        let gen = cx.next_uniform_gen();
        cx.draw_lists[id].set_uniform_view_transform(mat, gen);
        let child_ids: Vec<DrawListId> = {
            let list = &cx.draw_lists[id];
            if let Some(inv) = list.draw_items.child_inventory() {
                if list.draw_item_reorder.is_none() {
                    inv.to_vec()
                } else {
                    let mut out = Vec::new();
                    for i in 0..list.draw_item_order_len() {
                        if let Some(item_id) = list.draw_item_id_at_order_index(i) {
                            if let Some(sub) = list.draw_items[item_id].sub_list() {
                                out.push(sub);
                            }
                        }
                    }
                    out
                }
            } else {
                let mut out = Vec::new();
                for i in 0..list.draw_item_order_len() {
                    if let Some(item_id) = list.draw_item_id_at_order_index(i) {
                        if let Some(sub) = list.draw_items[item_id].sub_list() {
                            out.push(sub);
                        }
                    }
                }
                out
            }
        };
        for child in child_ids {
            apply_recur(child, cx, mat);
        }
    }
    apply_recur(draw_list_id, cx, mat);
}

fn lerp_vec4(a: Vec4f, b: Vec4f, t: f32) -> Vec4f {
    vec4(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
        a.w + (b.w - a.w) * t,
    )
}

script_mod! {
    use mod.prelude.widgets_internal.*

    set_type_default() do #(DrawDockShell::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(0.086, 0.090, 0.106, 0.90))
        border_color: uniform(vec4(0.96, 0.96, 0.97, 0.10))
        border_size: uniform(0.5)
        border_radius: uniform(31.0)

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let inset = self.border_size
            let w = max(self.rect_size.x - inset * 2.0, 1.0)
            let h = max(self.rect_size.y - inset * 2.0, 1.0)
            let r = min(self.border_radius, min(w, h) * 0.5)
            sdf.box_all(inset, inset, w, h, r, r, r, r)
            sdf.fill_keep(self.color)
            sdf.stroke(self.border_color, self.border_size)
            return sdf.result
        }
    }

    set_type_default() do #(DrawDockPill::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(0.96, 0.96, 0.97, 0.18))
        border_color: uniform(vec4(0.96, 0.96, 0.97, 0.34))
        border_size: uniform(0.75)
        border_radius: uniform(26.0)
        quality_tier: uniform(0.0)
        press_lift: uniform(0.0)

        pixel: fn() {
            let size = max(self.rect_size, vec2(1.0, 1.0))
            let p_px = self.pos * size
            let sdf = Sdf2d.viewport(p_px)
            let inset = self.border_size
            let w = max(size.x - inset * 2.0, 1.0)
            let h = max(size.y - inset * 2.0, 1.0)
            let r = min(self.border_radius, min(w, h) * 0.5)
            sdf.box_all(inset, inset, w, h, r, r, r, r)

            let half = size * 0.5
            let q = abs(p_px - half) - (half - vec2(r + inset, r + inset))
            let sd = length(max(q, vec2(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r
            let depth = max(-sd, 0.0)
            let is_opaque = step(1.5, self.quality_tier)
            let lift = clamp(self.press_lift, 0.0, 1.0)

            var fill = self.color
            if is_opaque < 0.5 {
                let edge_t = clamp(depth / 18.0, 0.0, 1.0)
                let top_rim = (1.0 - smoothstep(0.0, 0.42, edge_t)) * (1.0 - smoothstep(0.0, 0.55, self.pos.y))
                let boost = 0.16 * (1.0 + 0.65 * lift)
                fill = vec4(
                    clamp(fill.xyz + self.border_color.xyz * (top_rim * boost), vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0)),
                    clamp(fill.a + top_rim * 0.08 * (1.0 + 0.5 * lift), 0.0, 1.0),
                )
            }
            sdf.fill_keep(fill)
            sdf.stroke(self.border_color, self.border_size)
            return sdf.result
        }
    }

    set_type_default() do #(DrawDockBadge::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(1.0, 0.18, 0.26, 1.0))

        pixel: fn() {
            let sdf = Sdf2d.viewport(self.pos * self.rect_size)
            let w = max(self.rect_size.x, 1.0)
            let h = max(self.rect_size.y, 1.0)
            let r = min(w, h) * 0.5
            sdf.box_all(0.0, 0.0, w, h, r, r, r, r)
            sdf.fill(self.color)
            return sdf.result
        }
    }

    mod.widgets.FloatingDockBase = #(FloatingDockWidget::register_widget(vm))
    mod.widgets.FloatingDock = set_type_default() do mod.widgets.FloatingDockBase{
        width: Fill
        height: 62
        draw_label +: {
            text_style +: {font_size: 11.0}
        }
        draw_badge_text +: {
            text_style +: {font_size: 11.0}
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawDockShell {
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

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawDockPill {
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
    #[live]
    quality_tier: f32,
    #[live]
    press_lift: f32,
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawDockBadge {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct FloatingDockWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawDockShell,
    #[live]
    draw_pill: DrawDockPill,
    #[live]
    draw_badge: DrawDockBadge,
    #[live]
    draw_label: DrawText,
    #[live]
    draw_badge_text: DrawText,
    #[live]
    icon_home: DrawSvg,
    #[live]
    icon_shop: DrawSvg,
    #[live]
    icon_shoes: DrawSvg,
    #[live]
    icon_reality: DrawSvg,
    #[live]
    icon_account: DrawSvg,
    #[rust]
    area: Area,
    #[rust]
    animated_pos: f32,
    #[rust]
    target_pos: f32,
    #[rust]
    account_badge_count: u32,
    #[rust(1.0)]
    account_badge_scale: f32,
    #[rust]
    glass_quality_tier: crate::glass::GlassQualityTier,
}

impl FloatingDockWidget {
    fn set_quality_tier(&mut self, cx: &mut Cx, tier: crate::glass::GlassQualityTier) {
        if self.glass_quality_tier != tier {
            self.glass_quality_tier = tier;
            self.area.redraw(cx);
        }
    }

    fn sync_state(
        &mut self,
        cx: &mut Cx,
        animated_pos: f32,
        target_pos: f32,
        account_badge_count: u32,
        account_badge_scale: f32,
    ) {
        let changed = (self.animated_pos - animated_pos).abs() > 0.0005
            || (self.target_pos - target_pos).abs() > 0.0005
            || self.account_badge_count != account_badge_count
            || (self.account_badge_scale - account_badge_scale).abs() > 0.001;
        self.animated_pos = animated_pos.clamp(0.0, (TAB_COUNT - 1) as f32);
        self.target_pos = target_pos.clamp(0.0, (TAB_COUNT - 1) as f32);
        self.account_badge_count = account_badge_count;
        self.account_badge_scale = account_badge_scale.max(0.0);
        if changed {
            self.area.redraw(cx);
        }
    }
}

fn theme_vec4(rgb: fsociety_theme::Rgb, alpha: f32) -> Vec4f {
    vec4(
        f32::from(rgb.0) / 255.0,
        f32::from(rgb.1) / 255.0,
        f32::from(rgb.2) / 255.0,
        alpha,
    )
}

impl Widget for FloatingDockWidget {
    fn semantics(&self, _cx: &Cx, node: &mut makepad_platform::a11y_tree::Node) {
        node.role = makepad_platform::a11y_tree::Role::TabList;
        makepad_platform::a11y::set_string(&mut node.name, "Bottom navigation");
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x > 10.0 && rect.size.y > 10.0 {
            // Subtle inner shell layered over the analytic `WaterDropGlass` quad
            // (no backdrop capture; alpha-blended chrome only).
            let tier_u = self.glass_quality_tier.as_uniform();
            let shell_a = if self.glass_quality_tier == crate::glass::GlassQualityTier::Opaque {
                0.0
            } else {
                0.04
            };
            self.draw_bg.color = theme_vec4(fsociety_theme::GLASS_TINT, shell_a);
            self.draw_bg.border_color = theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 0.14);
            self.draw_bg.border_size = 0.5;
            self.draw_bg.border_radius = (rect.size.y * 0.5) as f32;
            self.draw_bg.draw_abs(cx, rect);

            let step = tab_step_px(rect);
            let pill_h_base = (rect.size.y - DOCK_PAD_Y * 2.0).max(1.0);
            let (sx, sy) = liquid_stretch(self.animated_pos, self.target_pos);
            let lift = droplet_lift_px(self.animated_pos, self.target_pos);
            let pill_w = step * sx as f64 + lift;
            let pill_h = (pill_h_base * sy as f64 + lift * 0.8).min(rect.size.y + 4.0);
            let pill_cx = rect.pos.x + DOCK_PAD_X + step * (self.animated_pos as f64 + 0.5);
            let pill_cy = rect.pos.y + rect.size.y * 0.5;
            let pill_rect = Rect {
                pos: dvec2(pill_cx - pill_w * 0.5, pill_cy - pill_h * 0.5),
                size: dvec2(pill_w, pill_h),
            };
            let kicks_mix = tab_proximity(self.animated_pos, 2);
            // Analytic droplet highlight; specular rim and border rise with lift.
            let lift_norm = (lift / 5.0) as f32;
            let pill_fill_default =
                theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 0.08 + 0.05 * lift_norm);
            let pill_fill_kicks = theme_vec4(fsociety_theme::KICKS_VOLT, 0.10 + 0.06 * lift_norm);
            let pill_edge_default =
                theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 0.30 + 0.20 * lift_norm);
            let pill_edge_kicks = theme_vec4(fsociety_theme::KICKS_VOLT, 0.46 + 0.22 * lift_norm);
            self.draw_pill.color = lerp_vec4(pill_fill_default, pill_fill_kicks, kicks_mix);
            self.draw_pill.border_color = lerp_vec4(pill_edge_default, pill_edge_kicks, kicks_mix);
            self.draw_pill.border_size = 0.5 + 0.25 * lift_norm;
            self.draw_pill.border_radius = (pill_h * 0.5) as f32;
            self.draw_pill.quality_tier = tier_u;
            self.draw_pill.press_lift = lift_norm;
            self.draw_pill.draw_abs(cx, pill_rect);

            let idle_tint = theme_vec4(fsociety_theme::GLASS_TAB_INACTIVE, 0.72);
            let active_tint = theme_vec4(fsociety_theme::GLASS_EDGE_LIGHT, 1.0);
            let kicks_tint = theme_vec4(fsociety_theme::KICKS_VOLT, 1.0);

            for (index, label) in DOCK_LABELS.iter().enumerate() {
                let prox = tab_proximity(self.animated_pos, index);
                let target_active = if index == 2 { kicks_tint } else { active_tint };
                let tint = lerp_vec4(idle_tint, target_active, prox);
                let icon_size = 20.0 * icon_scale_for_tab(self.animated_pos, index) as f64;
                let cell_x = rect.pos.x + DOCK_PAD_X + step * index as f64;
                let cell_cx = cell_x + step * 0.5;
                let icon_rect = Rect {
                    pos: dvec2(cell_cx - icon_size * 0.5, rect.pos.y + 11.0),
                    size: dvec2(icon_size, icon_size),
                };
                let icon = match index {
                    0 => &mut self.icon_home,
                    1 => &mut self.icon_shop,
                    2 => &mut self.icon_shoes,
                    3 => &mut self.icon_reality,
                    _ => &mut self.icon_account,
                };
                icon.color = tint;
                icon.draw_abs(cx, icon_rect);

                self.draw_label.color = tint;
                let label_walk = Walk {
                    abs_pos: Some(dvec2(cell_x, rect.pos.y + 36.0)),
                    width: Size::Fixed(step),
                    height: Size::Fixed(18.0),
                    ..Walk::default()
                };
                self.draw_label
                    .draw_walk(cx, label_walk, Align { x: 0.5, y: 0.5 }, label);

                if index == 4 && self.account_badge_count > 0 && self.account_badge_scale > 0.05 {
                    let s = self.account_badge_scale as f64;
                    let text = if self.account_badge_count > 99 {
                        "99+".to_owned()
                    } else {
                        self.account_badge_count.to_string()
                    };
                    let bw = (if text.len() > 1 { 22.0 } else { 16.0 }) * s;
                    let bh = 16.0 * s;
                    let bx = cell_cx + 12.0;
                    let by = rect.pos.y + 10.0;
                    let badge_rect = Rect {
                        pos: dvec2(bx - bw * 0.5, by - bh * 0.5),
                        size: dvec2(bw, bh),
                    };
                    self.draw_badge.color = theme_vec4(fsociety_theme::SIGNAL, 1.0);
                    self.draw_badge.draw_abs(cx, badge_rect);
                    self.draw_badge_text.color = theme_vec4(fsociety_theme::PAPER, 1.0);
                    let badge_walk = Walk {
                        abs_pos: Some(badge_rect.pos),
                        width: Size::Fixed(bw),
                        height: Size::Fixed(bh),
                        ..Walk::default()
                    };
                    self.draw_badge_text
                        .draw_walk(cx, badge_walk, Align { x: 0.5, y: 0.5 }, &text);
                }
            }
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn set_dock_quality_tier(
    cx: &mut Cx,
    widget: &WidgetRef,
    tier: crate::glass::GlassQualityTier,
) {
    if let Some(mut dock) = widget.borrow_mut::<FloatingDockWidget>() {
        dock.set_quality_tier(cx, tier);
    }
}

pub(crate) fn sync_dock_state(
    cx: &mut Cx,
    widget: &WidgetRef,
    animated_pos: f32,
    target_pos: f32,
    account_badge_count: u32,
    account_badge_scale: f32,
) {
    if let Some(mut dock) = widget.borrow_mut::<FloatingDockWidget>() {
        dock.sync_state(
            cx,
            animated_pos,
            target_pos,
            account_badge_count,
            account_badge_scale,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liquid_stretch_is_exact_identity_at_rest() {
        assert_eq!(liquid_stretch(2.0, 2.0), (1.0, 1.0));
        let (sx, sy) = liquid_stretch(1.0, 2.0);
        assert!((sx - 1.16).abs() < 1e-6);
        assert!((sy - 0.92).abs() < 1e-6);
        let (sx_big, sy_big) = liquid_stretch(0.0, 4.0);
        assert!((sx_big - sx).abs() < 1e-6);
        assert_eq!((sx_big, sy_big), (sx, sy));
        assert_eq!(droplet_lift_px(2.0, 2.0), 0.0);
        assert!((droplet_lift_px(1.0, 2.0) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn icon_scale_peaks_at_1_08_on_same_position() {
        assert!((icon_scale_for_tab(2.0, 2) - 1.08).abs() < 1e-6);
        assert!((icon_scale_for_tab(2.0, 1) - 1.0).abs() < 1e-6);
        assert!((icon_scale_for_tab(1.5, 1) - 1.04).abs() < 1e-6);
        assert!((icon_scale_for_tab(1.5, 2) - 1.04).abs() < 1e-6);
    }

    #[test]
    fn pos_from_x_clamps_to_first_and_last_tab() {
        let rect = Rect {
            pos: dvec2(16.0, 700.0),
            size: dvec2(310.0, 62.0),
        };
        assert_eq!(pos_from_x(-20.0, rect), 0.0);
        assert_eq!(pos_from_x(999.0, rect), 4.0);
        let mid = rect.pos.x + rect.size.x * 0.5;
        assert!((pos_from_x(mid, rect) - 2.0).abs() < 1e-4);
        assert_eq!(tab_index_from_pos(2.4), 2);
        assert_eq!(tab_index_from_pos(2.6), 3);
    }

    #[test]
    fn scale_about_center_keeps_pivot_fixed() {
        let rect = Rect {
            pos: dvec2(100.0, 200.0),
            size: dvec2(80.0, 40.0),
        };
        let mat = scale_about_center(rect, 0.985, 0.985);
        let cx = 140.0f32;
        let cy = 220.0f32;
        let out_x = mat.v[0] * cx + mat.v[12];
        let out_y = mat.v[5] * cy + mat.v[13];
        assert!((out_x - cx).abs() < 1e-4);
        assert!((out_y - cy).abs() < 1e-4);
    }
}
