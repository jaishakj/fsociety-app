//! Phase 3 transition primitives: scrim/veil shaders, bottom-sheet chrome,
//! shared-element flight math, and sheet fling/stagger helpers.

use crate::routes::Route;
use makepad_widgets::*;

pub const SHEET_FLING_THRESHOLD_DP_S: f32 = 400.0;
pub const SHEET_DEFAULT_HEIGHT_DP: f32 = 340.0;
pub const SHEET_SCRIM_MAX_ALPHA: f32 = 0.32;
pub const SEARCH_SCRIM_MAX_ALPHA: f32 = 0.38;
pub const PRODUCT_FADE_START: f32 = 0.15;

/// True for pushed detail/secondary routes that get the 180 ms `PAGE_FADE`.
/// Tab roots (`Home`, `Shop`, `Shoes`, `Reality`, `Account`) swap instantly.
pub fn is_pushed_route(route: &Route) -> bool {
    !matches!(
        route,
        Route::Home | Route::Shop | Route::Shoes | Route::Reality | Route::Account
    )
}

/// Product page content fade starts once the shared-element flight reaches 15%.
pub fn product_page_fade_progress(flight_progress: f32) -> f32 {
    ((flight_progress - PRODUCT_FADE_START) / (1.0 - PRODUCT_FADE_START)).clamp(0.0, 1.0)
}

/// Interpolate a rect linearly from `from` to `to` for shared-element flights.
pub fn interpolate_rect(from: Rect, to: Rect, t: f32) -> Rect {
    let k = f64::from(t.clamp(0.0, 1.0));
    Rect {
        pos: dvec2(
            from.pos.x + (to.pos.x - from.pos.x) * k,
            from.pos.y + (to.pos.y - from.pos.y) * k,
        ),
        size: dvec2(
            (from.size.x + (to.size.x - from.size.x) * k).max(1.0),
            (from.size.y + (to.size.y - from.size.y) * k).max(1.0),
        ),
    }
}

/// Column-major 2D translation matrix for `view_transform`.
pub fn translate_matrix(tx: f32, ty: f32) -> Mat4f {
    Mat4f {
        v: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, tx, ty, 0.0, 1.0,
        ],
    }
}

/// Map a widget laid out at `natural` rect onto `target` rect via scale + translate.
pub fn map_rect_transform(natural: Rect, target: Rect) -> Mat4f {
    let sx = (target.size.x / natural.size.x.max(1.0)) as f32;
    let sy = (target.size.y / natural.size.y.max(1.0)) as f32;
    let tx = (target.pos.x - natural.pos.x * f64::from(sx)) as f32;
    let ty = (target.pos.y - natural.pos.y * f64::from(sy)) as f32;
    Mat4f {
        v: [
            sx, 0.0, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, tx, ty, 0.0, 1.0,
        ],
    }
}

/// Decide whether a released bottom sheet should dismiss (`true`) or snap open (`false`).
/// Positive downward velocities reduce `progress`. Uses `max(|release_vel|, |avg_vel|)`
/// against the 400 dp/s fling threshold, otherwise falls back to half travel.
pub fn sheet_should_dismiss(progress: f32, release_vel_dp_s: f32, avg_drag_vel_dp_s: f32) -> bool {
    let dominant = if release_vel_dp_s.abs() >= avg_drag_vel_dp_s.abs() {
        release_vel_dp_s
    } else {
        avg_drag_vel_dp_s
    };
    if dominant.abs() >= SHEET_FLING_THRESHOLD_DP_S {
        dominant > 0.0
    } else {
        progress < 0.5
    }
}

/// Staggered vertical rise offset (in dp, 8 -> 0) for recent-search chips.
/// Each chip trails the previous one by ~20 ms over the search menu opening.
pub fn recent_chip_rise_dp(search_progress: f32, chip_index: usize) -> f32 {
    let delay = (chip_index as f32) * 0.08;
    let local = ((search_progress - delay) / (1.0 - delay).max(0.2)).clamp(0.0, 1.0);
    8.0 * (1.0 - local)
}

script_mod! {
    use mod.prelude.widgets_internal.*

    set_type_default() do #(DrawScrimQuad::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(0.0, 0.0, 0.0, 0.0))

        pixel: fn() {
            return vec4(self.color.rgb * self.color.a, self.color.a)
        }
    }

    set_type_default() do #(DrawSheetChrome::script_shader(vm)){
        ..mod.draw.DrawQuad
        color: uniform(vec4(0.11, 0.11, 0.13, 0.98))
        border_color: uniform(vec4(0.96, 0.96, 0.97, 0.16))
        handle_color: uniform(vec4(0.96, 0.96, 0.97, 0.25))
        border_radius: uniform(26.0)
        quality_tier: uniform(0.0)

        pixel: fn() {
            let size = max(self.rect_size, vec2(1.0, 1.0))
            let p_px = self.pos * size
            let sdf = Sdf2d.viewport(p_px)
            let w = size.x
            let h = size.y
            let r = min(self.border_radius, min(w, h) * 0.45)
            sdf.box_all(0.5, 0.5, max(w - 1.0, 1.0), h + r, r, r, 0.0, 0.0)

            let is_opaque = step(1.5, self.quality_tier)
            let top_edge = (1.0 - smoothstep(0.0, 26.0, p_px.y)) * (1.0 - is_opaque)
            let fill = vec4(
                clamp(self.color.xyz + self.border_color.xyz * (top_edge * 0.10), vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0)),
                self.color.a,
            )
            sdf.fill_keep(fill)
            sdf.stroke(self.border_color, 0.5)

            // Grab handle: 36x4 dp pill centered near the top edge at 25% alpha.
            let hx = (w - 36.0) * 0.5
            let hy = 10.0
            let handle_sdf = Sdf2d.viewport(p_px)
            handle_sdf.box_all(hx, hy, 36.0, 4.0, 2.0, 2.0, 2.0, 2.0)
            handle_sdf.fill(self.handle_color)
            return handle_sdf.result + sdf.result * (1.0 - handle_sdf.result.a)
        }
    }

    mod.widgets.ScrimQuadBase = #(ScrimQuadWidget::register_widget(vm))
    mod.widgets.ScrimQuad = set_type_default() do mod.widgets.ScrimQuadBase{
        width: Fill
        height: Fill
    }

    mod.widgets.SheetSurfaceBase = #(SheetSurfaceWidget::register_widget(vm))
    mod.widgets.SheetSurface = set_type_default() do mod.widgets.SheetSurfaceBase{
        width: Fill
        height: Fill
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawScrimQuad {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    color: Vec4f,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ScrimQuadWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawScrimQuad,
    #[rust]
    area: Area,
    #[rust]
    color: Vec4f,
}

impl Widget for ScrimQuadWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if self.color.w > 0.002 && rect.size.x > 0.0 && rect.size.y > 0.0 {
            self.draw_bg.color = self.color;
            self.draw_bg.draw_abs(cx, rect);
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

impl ScrimQuadWidget {
    fn set_color(&mut self, cx: &mut Cx, color: Vec4f) {
        let changed = (self.color.w - color.w).abs() > 0.002
            || (self.color.x - color.x).abs() > 0.002
            || (self.color.y - color.y).abs() > 0.002
            || (self.color.z - color.z).abs() > 0.002;
        if changed {
            self.color = color;
            self.area.redraw(cx);
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawSheetChrome {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    color: Vec4f,
    #[live]
    border_color: Vec4f,
    #[live]
    handle_color: Vec4f,
    #[live]
    border_radius: f32,
    #[live]
    quality_tier: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct SheetSurfaceWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawSheetChrome,
    #[rust]
    area: Area,
}

impl Widget for SheetSurfaceWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        if rect.size.x > 0.0 && rect.size.y > 0.0 {
            self.draw_bg.draw_abs(cx, rect);
        }
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn set_sheet_quality_tier(
    cx: &mut Cx,
    widget: &WidgetRef,
    tier: crate::glass::GlassQualityTier,
) {
    if let Some(mut sheet) = widget.borrow_mut::<SheetSurfaceWidget>() {
        let next = tier.as_uniform();
        if (sheet.draw_bg.quality_tier - next).abs() > 0.01 {
            sheet.draw_bg.quality_tier = next;
            sheet.area.redraw(cx);
        }
    }
}

pub(crate) fn set_scrim_rgba(
    cx: &mut Cx,
    widget: &WidgetRef,
    rgb: fsociety_theme::Rgb,
    alpha: f32,
) {
    let color = vec4(
        f32::from(rgb.0) / 255.0,
        f32::from(rgb.1) / 255.0,
        f32::from(rgb.2) / 255.0,
        alpha.clamp(0.0, 1.0),
    );
    if let Some(mut scrim) = widget.borrow_mut::<ScrimQuadWidget>() {
        scrim.set_color(cx, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_non_root_routes_are_pushed_transitions() {
        assert!(!is_pushed_route(&Route::Home));
        assert!(!is_pushed_route(&Route::Shop));
        assert!(!is_pushed_route(&Route::Shoes));
        assert!(!is_pushed_route(&Route::Reality));
        assert!(!is_pushed_route(&Route::Account));
        assert!(is_pushed_route(&Route::Product("test".into())));
        assert!(is_pushed_route(&Route::Checkout));
        assert!(is_pushed_route(&Route::Wishlist));
        assert!(is_pushed_route(&Route::Settings));
        assert!(is_pushed_route(&Route::Payment));
    }

    #[test]
    fn sheet_dismiss_respects_fling_threshold_and_half_travel() {
        assert!(sheet_should_dismiss(0.8, 450.0, 100.0));
        assert!(!sheet_should_dismiss(0.2, -450.0, -50.0));
        assert!(sheet_should_dismiss(0.7, 100.0, 420.0));
        assert!(sheet_should_dismiss(0.45, 50.0, 50.0));
        assert!(!sheet_should_dismiss(0.55, 50.0, 50.0));
    }

    #[test]
    fn product_fade_starts_at_15_percent_of_flight() {
        assert_eq!(product_page_fade_progress(0.0), 0.0);
        assert_eq!(product_page_fade_progress(0.15), 0.0);
        assert!((product_page_fade_progress(0.575) - 0.5).abs() < 1e-4);
        assert_eq!(product_page_fade_progress(1.0), 1.0);
    }

    #[test]
    fn interpolate_rect_blends_position_and_size() {
        let a = Rect {
            pos: dvec2(10.0, 20.0),
            size: dvec2(100.0, 120.0),
        };
        let b = Rect {
            pos: dvec2(50.0, 100.0),
            size: dvec2(200.0, 320.0),
        };
        let mid = interpolate_rect(a, b, 0.5);
        assert_eq!(mid.pos, dvec2(30.0, 60.0));
        assert_eq!(mid.size, dvec2(150.0, 220.0));
    }

    #[test]
    fn recent_chip_rise_staggers_and_settles_to_zero() {
        assert_eq!(recent_chip_rise_dp(1.0, 0), 0.0);
        assert_eq!(recent_chip_rise_dp(1.0, 4), 0.0);
        assert!(recent_chip_rise_dp(0.2, 4) > recent_chip_rise_dp(0.2, 0));
    }
}
