use crate::app::App;
use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.KicksStage
    use mod.widgets.KicksSpotlight
    use mod.widgets.ProductStage
    use mod.widgets.ProductThumbRing
    use mod.widgets.EditorialStage
    use mod.widgets.VaultProgressBar
    use mod.widgets.UrgencyBadge
    use mod.widgets.LiveMascot
    use mod.widgets.KicksMascot3d
    use mod.widgets.FloatingDock
    use mod.widgets.ScrimQuad
    use mod.widgets.SheetSurface
    use mod.widgets.ShopGridPortal

    let theme_void = #(ScriptValue::from_color(fsociety_theme::VOID.to_rgba_u32()))
    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_paper = #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
    let theme_steel = #(ScriptValue::from_color(fsociety_theme::STEEL.to_rgba_u32()))
    let theme_signal = #(ScriptValue::from_color(fsociety_theme::SIGNAL.to_rgba_u32()))
    let theme_signal_dim = #(ScriptValue::from_color(fsociety_theme::SIGNAL_DIM.to_rgba_u32()))
    let theme_panel_subtle = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
    let theme_panel_raised = #(ScriptValue::from_color(fsociety_theme::PANEL_RAISED.to_rgba_u32()))
    let theme_panel_hover = #(ScriptValue::from_color(fsociety_theme::PANEL_HOVER.to_rgba_u32()))
    let theme_panel_border_soft = #(ScriptValue::from_color(fsociety_theme::PANEL_BORDER_SOFT.to_rgba_u32()))
    let theme_panel_border = #(ScriptValue::from_color(fsociety_theme::PANEL_BORDER.to_rgba_u32()))
    let theme_signal_pressed = #(ScriptValue::from_color(fsociety_theme::SIGNAL_PRESSED.to_rgba_u32()))
    let theme_signal_hover = #(ScriptValue::from_color(fsociety_theme::SIGNAL_HOVER.to_rgba_u32()))
    let theme_signal_price = #(ScriptValue::from_color(fsociety_theme::SIGNAL_PRICE.to_rgba_u32()))
    let theme_image_surface = #(ScriptValue::from_color(fsociety_theme::IMAGE_SURFACE.to_rgba_u32()))
    let theme_glass_tint = #(ScriptValue::from_color(fsociety_theme::GLASS_TINT.with_alpha(0xb4)))
    let theme_glass_rim = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.to_rgba_u32()))
    let theme_glass_rim_border = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x52)))
    let theme_glass_border_none = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x00)))
    let theme_glass_border_soft = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x18)))
    let theme_glass_border = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x28)))
    let theme_glass_border_hover = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x48)))
    let theme_glass_button = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0xb8)))
    let theme_glass_button_hover = #(ScriptValue::from_color(fsociety_theme::PANEL_HOVER.with_alpha(0xd8)))
    let theme_glass_tab_idle = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0x00)))
    let theme_glass_tab_active = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x4a)))
    let theme_glass_tab_border = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x74)))
    let theme_glass_tab_icon_active = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.to_rgba_u32()))
    let theme_glass_tab_icon_idle = #(ScriptValue::from_color(fsociety_theme::GLASS_TAB_INACTIVE.to_rgba_u32()))
    let theme_glass_chip_active = #(ScriptValue::from_color(fsociety_theme::SIGNAL_DIM.with_alpha(0xdc)))
    let theme_glass_primary = #(ScriptValue::from_color(fsociety_theme::SIGNAL_APPLE_CTA.with_alpha(0xf4)))
    let theme_glass_primary_hover = #(ScriptValue::from_color(fsociety_theme::SIGNAL_APPLE_CTA_HOVER.with_alpha(0xf8)))
    let theme_glass_primary_down = #(ScriptValue::from_color(fsociety_theme::SIGNAL_APPLE_CTA_DOWN.with_alpha(0xee)))
    let theme_glass_well = #(ScriptValue::from_color(fsociety_theme::VOID.with_alpha(0xaa)))
    let theme_glass_surface = #(ScriptValue::from_color(fsociety_theme::GLASS_SURFACE.with_alpha(0xf0)))
    let theme_card_surface = #(ScriptValue::from_color(fsociety_theme::PANEL.with_alpha(0xf0)))
    let theme_glass_icon = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0xa8)))
    let theme_kicks_surface = #(ScriptValue::from_color(fsociety_theme::KICKS_SURFACE.with_alpha(0xee)))
    let theme_kicks_raised = #(ScriptValue::from_color(fsociety_theme::KICKS_RAISED.with_alpha(0xe4)))
    let theme_kicks_well = #(ScriptValue::from_color(fsociety_theme::KICKS_VOID.with_alpha(0xc8)))
    let theme_kicks_studio = #(ScriptValue::from_color(fsociety_theme::KICKS_STUDIO.to_rgba_u32()))
    let theme_kicks_steel_border = #(ScriptValue::from_color(fsociety_theme::STEEL.with_alpha(0x36)))
    let theme_kicks_volt = #(ScriptValue::from_color(fsociety_theme::KICKS_VOLT.to_rgba_u32()))
    let theme_kicks_volt_dim = #(ScriptValue::from_color(fsociety_theme::KICKS_VOLT_DIM.with_alpha(0xe6)))
    let theme_kicks_volt_border = #(ScriptValue::from_color(fsociety_theme::KICKS_VOLT.with_alpha(0x78)))
    let theme_kicks_mint = #(ScriptValue::from_color(fsociety_theme::KICKS_MINT.to_rgba_u32()))
    let theme_kicks_violet = #(ScriptValue::from_color(fsociety_theme::KICKS_VIOLET.to_rgba_u32()))
    let theme_kicks_violet_border = #(ScriptValue::from_color(fsociety_theme::KICKS_VIOLET.with_alpha(0x62)))

    // These are per-instance component templates. Applying set_type_default()
    // here mutates Makepad's global Button/View defaults and replaces unrelated
    // controls at runtime, which can leave the app almost entirely blank.
    let BodyLabel = Label{width: Fill}
    let FitLabel = Label{width: Fit}
    let DisplayLabel = Label{width: Fill draw_text +: {text_style: theme.font_bold{font_size: 24.0}}}
    let DisplayFitLabel = Label{width: Fit draw_text +: {text_style: theme.font_bold{font_size: 16.0}}}
    let MonoLabel = Label{width: Fill draw_text +: {text_style: theme.font_code{font_size: 10.5}}}
    let MonoFitLabel = Label{width: Fit draw_text +: {text_style: theme.font_code{font_size: 10.0}}}

    // Single-pass Apple Dark Liquid Glass dock/bar capsule (zero offscreen FBO passes
    // so scroll remains locked at full native 60/120fps display refresh rate).
    let FloatingGlassBar = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            color: theme_glass_tint
            border_color: theme_glass_rim_border
            border_size: 1.0
            border_radius: 30.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let depth = max(-sdf.shape, 0.0)
                let uv = self.pos
                let top_dome = (1.0 - smoothstep(0.0, 0.52, uv.y)) * 0.075
                let wall_glow = smoothstep(7.0, 0.0, depth) * 0.055
                let top_arc = clamp(1.15 - uv.y * 2.35, 0.0, 1.0)
                let bot_arc = smoothstep(0.66, 1.0, uv.y)
                let top_edge = smoothstep(1.8, 0.0, depth) * top_arc * 0.36
                let bot_edge = smoothstep(1.5, 0.0, depth) * bot_arc * 0.16
                var col = self.color.rgb + vec3(top_dome + wall_glow, top_dome + wall_glow, top_dome + wall_glow + 0.008)
                col = mix(col, vec3(0.97, 0.98, 1.0), clamp(top_edge + bot_edge, 0.0, 0.72))
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let rim_factor = clamp(0.32 + top_arc * 0.68 + bot_arc * 0.36, 0.0, 1.0)
                sdf.stroke(vec4(self.border_color.rgb, self.border_color.a * rim_factor), self.border_size)
                return sdf.result
            }
        }
    }

    let GlassCardView = RoundedView{
        show_bg: true
        draw_bg +: {
            color: theme_glass_surface
            border_color: theme_glass_border_soft
            border_size: 0.75
            border_radius: 10.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let depth = max(-sdf.shape, 0.0)
                let top_dome = (1.0 - smoothstep(0.0, 0.34, uv.y)) * 0.038
                let top_arc = clamp(1.1 - uv.y * 2.4, 0.0, 1.0)
                let top_edge = smoothstep(1.5, 0.0, depth) * top_arc * 0.12
                var col = self.color.rgb + vec3(top_dome, top_dome, top_dome + 0.005)
                col = mix(col, vec3(0.96, 0.97, 1.0), clamp(top_edge, 0.0, 0.28))
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let rim_alpha = self.border_color.a * clamp(0.65 + top_arc * 0.55, 0.0, 1.2)
                sdf.stroke(vec4(self.border_color.rgb, rim_alpha), self.border_size)
                return sdf.result
            }
        }
    }

    let GlassTextInput = TextInputFlat{
        height: 48
        margin: 0
        padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
        label_align: Align{y: 0.5}
        draw_bg +: {
            color: theme_glass_well
            color_hover: theme_panel_raised
            color_focus: theme_panel
            color_down: theme_panel
            color_empty: theme_glass_well
            border_color: theme_glass_border_soft
            border_color_hover: theme_glass_border_hover
            border_color_focus: theme_signal
            border_color_empty: theme_glass_border_soft
            border_radius: 7.0
            border_size: 1.0
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_focus: theme_paper
            color_down: theme_paper
            color_empty: theme_steel
            color_empty_hover: theme_steel
            color_empty_focus: theme_steel
            text_style +: {font_size: 13.0}
        }
    }

    let LiquidGlassButton = Button{
        height: 48
        draw_bg +: {
            color: theme_glass_button
            color_hover: theme_glass_button_hover
            color_down: theme_panel_subtle
            color_focus: theme_glass_button_hover
            color_disabled: theme_glass_well
            border_color: theme_glass_border_soft
            border_color_hover: theme_glass_border_hover
            border_color_down: theme_glass_border_soft
            border_color_focus: theme_signal
            border_color_disabled: theme_glass_border_none
            border_size: 0.75
            border_radius: 24.0
            glass_rim_strength: uniform(0.22)
            glass_dome_strength: uniform(0.06)

            vertex: fn() {
                let center = self.rect_pos + self.rect_size * 0.5
                let press_s = 1.0 - 0.03 * self.down
                let scaled_pos = center + (self.rect_pos - center) * press_s
                let scaled_size = self.rect_size * press_s
                self.vertex_pos = self.clip_and_transform_vertex(scaled_pos, scaled_size)
            }

            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )

                let depth = max(-sdf.shape, 0.0)
                let uv = self.pos

                let fill = self.color
                    .mix(self.color_focus, self.focus)
                    .mix(self.color_hover, self.hover)
                    .mix(self.color_down, self.down)
                    .mix(self.color_disabled, self.disabled)
                let stroke = self.border_color
                    .mix(self.border_color_focus, self.focus)
                    .mix(self.border_color_hover, self.hover)
                    .mix(self.border_color_down, self.down)
                    .mix(self.border_color_disabled, self.disabled)

                let vis = clamp(fill.a * 2.5, 0.0, 1.0)
                let top_arc = clamp(1.15 - uv.y * 2.35, 0.0, 1.0)
                let bot_arc = smoothstep(0.66, 1.0, uv.y)
                let top_lift = (1.0 - smoothstep(0.0, 0.56, uv.y)) * self.glass_dome_strength * (1.0 + 0.22 * self.hover) * (1.0 - self.disabled) * vis
                let wall_glow = smoothstep(6.0, 0.0, depth) * (self.glass_dome_strength * 0.55) * vis * (1.0 - self.disabled)
                let top_rim = smoothstep(1.8, 0.0, depth) * top_arc * self.glass_rim_strength * (1.0 + 0.18 * self.hover) * (1.0 - 0.35 * self.down) * (1.0 - self.disabled)
                let bot_rim = smoothstep(1.5, 0.0, depth) * bot_arc * (self.glass_rim_strength * 0.44) * (1.0 - self.disabled)
                let press_dim = 1.0 - self.down * 0.14

                var col = fill.rgb * press_dim + vec3(top_lift + wall_glow, top_lift + wall_glow, top_lift + wall_glow + 0.006)
                col = mix(col, vec3(0.97, 0.98, 1.0), clamp((top_rim + bot_rim) * vis, 0.0, 0.78))
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                let alpha = clamp(fill.a * (1.0 - 0.08 * self.down), 0.0, 1.0)

                sdf.fill_keep(vec4(clamped, alpha))
                if self.border_size > 0.0 && stroke.a > 0.001 {
                    let rim_factor = clamp(0.32 + top_arc * 0.68 + bot_arc * 0.36, 0.0, 1.0)
                    sdf.stroke(vec4(stroke.rgb, stroke.a * rim_factor), self.border_size)
                }

                if self.loading > 0.0 {
                    let c = self.rect_size * 0.5
                    let lr = max(min(self.rect_size.x, self.rect_size.y) * 0.5 - inset - self.loading_inset, 1.0)
                    let a0 = self.anim_time * 2.0 * PI
                    sdf.arc_round_caps(c.x, c.y, lr, a0, a0 + 1.5 * PI, self.loading_stroke)
                    sdf.fill(vec4(self.loading_color.rgb, self.loading_color.a * self.loading))
                }
                return sdf.result
            }
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_down: theme_paper
            color_disabled: theme_steel
            text_style +: {font_size: 13.0}
        }
    }

    let PrimaryButton = LiquidGlassButton{
        height: 48
        draw_bg +: {
            color: theme_glass_primary
            color_hover: theme_glass_primary_hover
            color_down: theme_glass_primary_down
            border_color: theme_glass_border
            border_color_hover: theme_glass_border_hover
            border_color_down: theme_glass_border_soft
            border_radius: 24.0
            glass_rim_strength: 0.28
            glass_dome_strength: 0.08
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_down: theme_paper
            text_style: theme.font_bold{font_size: 13.0}
        }
    }

    let GhostButton = LiquidGlassButton{
        height: 48
        draw_bg +: {
            color: theme_glass_button
            color_hover: theme_glass_button_hover
            color_down: theme_panel_subtle
            border_color: theme_glass_border_soft
            border_color_hover: theme_glass_border_hover
            border_color_down: theme_glass_border_soft
            border_radius: 24.0
            glass_rim_strength: 0.18
            glass_dome_strength: 0.05
        }
        draw_text +: {
            color: theme_paper
            text_style +: {font_size: 13.0}
        }
    }

    let GlassActionButton = GhostButton{
        height: 44
        draw_bg +: {
            border_radius: 8.0
        }
        draw_text +: {
            text_style +: {font_size: 12.0}
        }
    }

    let CatalogueCard = GlassCardView{
        width: Fill
        height: 406
        new_batch: true
        flow: Down
        spacing: 5
        padding: Inset{left: 7 right: 7 top: 7 bottom: 8}
        draw_bg +: {
            color: theme_card_surface
            border_color: theme_glass_border_soft
            border_size: 0.75
            border_radius: 10.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let top_dome = (1.0 - smoothstep(0.0, 0.36, uv.y)) * 0.045
                var col = self.color.rgb + vec3(top_dome, top_dome, top_dome + 0.006)
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let rim = mix(vec3(1.0, 0.24, 0.34), self.border_color.rgb, clamp(uv.y * 1.4, 0.0, 1.0))
                sdf.stroke(vec4(rim, self.border_color.a * 1.15), self.border_size)
                return sdf.result
            }
        }
        RoundedView{
            width: Fill
            height: 246
            align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 4 right: 4 top: 4 bottom: 4}
            show_bg: true
            draw_bg.color: theme_image_surface
            draw_bg.border_radius: 6.0
            catalogue_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.Smallest
                downscale_to_drawn_size: true
            }
        }
        catalogue_name := DisplayLabel{text: "" height: 40 draw_text.color: theme_paper draw_text.text_style.font_size: 12}
        catalogue_price := DisplayLabel{text: "" height: 20 draw_text.color: theme_signal_price draw_text.text_style.font_size: 14}
        View{
            width: Fill
            height: 24
            flow: Overlay
            catalogue_badge := UrgencyBadge{width: Fill height: Fill}
            View{
                width: Fill
                height: Fill
                padding: Inset{left: 15 right: 7}
                align: Align{y: 0.5}
                catalogue_meta := MonoLabel{text: "" draw_text.color: theme_paper draw_text.text_style.font_size: 8.8}
            }
        }
        View{
            width: Fill
            height: 36
            flow: Right
            spacing: 6
            catalogue_open := GlassActionButton{text: "VIEW" width: Fill height: 36 draw_bg.border_radius: 9.0}
            catalogue_save := ChipButton{text: "SAVE" width: 58 height: 36 draw_bg.border_radius: 9.0 draw_text.text_style.font_size: 10.5}
        }
    }

    let KicksGlassPanel = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_kicks_steel_border
            border_size: 1.0
            border_radius: 14.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let depth = max(-sdf.shape, 0.0)
                let uv = self.pos
                let top_dome = (1.0 - smoothstep(0.0, 0.45, uv.y)) * 0.055
                let edge_glow = smoothstep(5.0, 0.0, depth) * 0.035
                var col = self.color.rgb + vec3(top_dome + edge_glow, top_dome + edge_glow, top_dome + edge_glow + 0.008)
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let stroke_col = mix(self.border_color.rgb, vec3(0.72, 1.0, 0.14), clamp((1.0 - uv.y) * 0.35, 0.0, 0.35))
                sdf.stroke(vec4(stroke_col, self.border_color.a), self.border_size)
                return sdf.result
            }
        }
    }

    let KicksNameplate = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        padding: Inset{top: 10 bottom: 10 left: 16 right: 12}
        align: Align{x: 0.5 y: 0.5}
        flow: Right
        spacing: 10
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_glass_border_soft
            border_size: 1.0
            border_radius: 26.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let depth = max(-sdf.shape, 0.0)
                let top_sheen = (1.0 - smoothstep(0.0, 0.45, uv.y)) * 0.065
                let rim_sheen = smoothstep(2.0, 0.0, depth) * (1.0 - smoothstep(0.0, 0.55, uv.y)) * 0.16
                var col = self.color.rgb + vec3(top_sheen, top_sheen, top_sheen + 0.008)
                col = mix(col, vec3(0.95, 0.98, 1.0), clamp(rim_sheen, 0.0, 0.36))
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, 0.94))
                sdf.stroke(vec4(self.border_color.rgb, 0.20), self.border_size)
                return sdf.result
            }
        }
    }

    let KicksGlassButton = LiquidGlassButton{
        height: 44
        draw_bg +: {
            color: theme_kicks_raised
            color_hover: theme_kicks_volt_dim
            color_down: theme_kicks_well
            border_color: theme_kicks_volt_border
            border_color_hover: theme_kicks_volt
            border_radius: 22.0
            glass_rim_strength: 0.36
            glass_dome_strength: 0.10
        }
        draw_text +: {
            color: theme_kicks_volt
            color_hover: theme_paper
            text_style +: {font_size: 12.0}
        }
    }

    let KicksGlassChip = GhostButton{
        height: 40
        padding: Inset{left: 10 right: 10}
        draw_bg +: {
            color: theme_kicks_well
            border_color: theme_glass_border_soft
            border_radius: 20.0
            glass_rim_strength: 0.26
            glass_dome_strength: 0.07
        }
        draw_text +: {
            color: theme_paper
            text_style +: {font_size: 11.5}
        }
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_kicks_well border_color: theme_glass_border_soft}
                        draw_text: {color: theme_paper}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_kicks_volt_dim border_color: theme_kicks_volt}
                        draw_text: {color: theme_kicks_volt}
                    }
                }
            }
        }
    }

    let KicksDropCard = RoundedView{
        width: 204
        height: 264
        new_batch: true
        show_bg: true
        flow: Down
        spacing: 8
        padding: Inset{left: 10 right: 10 top: 10 bottom: 12}
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_kicks_steel_border
            border_size: 0.9
            border_radius: 16.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let top_dome = (1.0 - smoothstep(0.0, 0.42, uv.y)) * 0.055
                let corner_glow = (1.0 - smoothstep(0.0, 0.75, length(uv - vec2(0.86, 0.14)))) * 0.08
                var col = self.color.rgb
                    + vec3(top_dome, top_dome, top_dome + 0.008)
                    + vec3(0.72, 1.0, 0.10) * corner_glow
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let rim = mix(vec3(0.72, 1.0, 0.14), vec3(0.55, 0.36, 0.96), clamp(uv.y * 1.15, 0.0, 1.0))
                let stroke_col = mix(self.border_color.rgb, rim, 0.42)
                sdf.stroke(vec4(stroke_col, max(self.border_color.a, 0.28)), self.border_size)
                return sdf.result
            }
        }
        RoundedView{
            width: Fill
            height: 158
            align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
            show_bg: true
            draw_bg +: {
                color: theme_kicks_studio
                border_radius: 12.0
            }
            drop_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.Smallest
                downscale_to_drawn_size: true
            }
        }
        drop_name := DisplayLabel{text: "" height: 36 draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
        View{
            width: Fill
            height: 22
            flow: Right
            align: Align{y: 0.5}
            drop_price := DisplayFitLabel{text: "" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 14}
            Filler{}
            View{
                width: 96
                height: 20
                flow: Overlay
                drop_badge := UrgencyBadge{width: Fill height: Fill}
                View{
                    width: Fill
                    height: Fill
                    padding: Inset{left: 14 right: 6}
                    align: Align{x: 0.5 y: 0.5}
                    drop_stock := MonoFitLabel{text: "" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 9.0}
                }
            }
        }
    }

    let KicksCard = RoundedView{
        width: Fill
        height: 288
        new_batch: true
        show_bg: true
        flow: Down
        spacing: 8
        padding: Inset{left: 9 right: 9 top: 9 bottom: 11}
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_kicks_steel_border
            border_size: 0.9
            border_radius: 16.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let top_dome = (1.0 - smoothstep(0.0, 0.40, uv.y)) * 0.05
                let corner_glow = (1.0 - smoothstep(0.0, 0.75, length(uv - vec2(0.84, 0.16)))) * 0.07
                var col = self.color.rgb
                    + vec3(top_dome, top_dome, top_dome + 0.008)
                    + vec3(0.55, 0.36, 0.96) * corner_glow
                let clamped = clamp(col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(clamped, self.color.a))
                let rim = mix(vec3(0.72, 1.0, 0.14), vec3(0.55, 0.36, 0.96), clamp(uv.x * 0.5 + uv.y * 0.7, 0.0, 1.0))
                let stroke_col = mix(self.border_color.rgb, rim, 0.38)
                sdf.stroke(vec4(stroke_col, max(self.border_color.a, 0.26)), self.border_size)
                return sdf.result
            }
        }
        RoundedView{
            width: Fill
            height: 186
            align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
            show_bg: true
            draw_bg +: {
                color: theme_kicks_studio
                border_radius: 12.0
            }
            kicks_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.Smallest
                downscale_to_drawn_size: true
            }
        }
        kicks_name := DisplayLabel{text: "" height: 36 draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
        View{
            width: Fill
            height: 22
            flow: Right
            align: Align{y: 0.5}
            kicks_price := DisplayFitLabel{text: "" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 14}
            Filler{}
            View{
                width: 88
                height: 20
                flow: Overlay
                kicks_badge := UrgencyBadge{width: Fill height: Fill}
                View{
                    width: Fill
                    height: Fill
                    padding: Inset{left: 14 right: 5}
                    align: Align{x: 0.5 y: 0.5}
                    kicks_meta := MonoFitLabel{text: "" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 8.6}
                }
            }
        }
    }

    let HomeStripPosterCard = RoundedView{
        width: 152
        height: 228
        align: Align{x: 0.5 y: 0.5}
        padding: Inset{left: 5 right: 5 top: 5 bottom: 5}
        show_bg: true
        draw_bg +: {
            color: theme_image_surface
            border_color: theme_glass_border_soft
            border_size: 1.0
            border_radius: 12.0
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let inset = self.border_size
                let max_r = min(self.rect_size.x - inset * 2.0, self.rect_size.y - inset * 2.0) * 0.5
                let r = min(self.border_radius, max(max_r, 1.0))
                sdf.box_all(
                    inset
                    inset
                    max(self.rect_size.x - inset * 2.0, 1.0)
                    max(self.rect_size.y - inset * 2.0, 1.0)
                    r
                    r
                    r
                    r
                )
                let uv = self.pos
                let top_sheen = (1.0 - smoothstep(0.0, 0.25, uv.y)) * 0.03
                let col = clamp(self.color.rgb + vec3(top_sheen, top_sheen, top_sheen), vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(col, self.color.a))
                let rim = mix(vec3(1.0, 0.24, 0.34), vec3(0.95, 0.96, 0.98), clamp(uv.y * 1.2, 0.0, 1.0))
                sdf.stroke(vec4(rim, 0.28), self.border_size)
                return sdf.result
            }
        }
        strip_image := Image{
            width: Fill
            height: Fill
            fit: ImageFit.Smallest
            downscale_to_drawn_size: true
        }
    }

    let ChipButton = GhostButton{
        height: 46
        draw_bg +: {border_radius: 9.0}
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_glass_button border_color: theme_glass_border_soft}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_glass_chip_active border_color: theme_signal}
                    }
                }
            }
        }
    }

    let SettingChip = ChipButton{
        height: 42
        padding: Inset{left: 10 right: 10}
        draw_text +: {
            text_style +: {font_size: 11.5}
        }
    }

    let SettingGroupCard = GlassCardView{
        width: Fill
        height: Fit
        flow: Down
        spacing: 8
        padding: Inset{top: 14 bottom: 14 left: 14 right: 14}
        draw_bg.color: theme_glass_well
        draw_bg.border_color: theme_glass_border_soft
        draw_bg.border_radius: 10.0
    }

    let HeaderIconButton = GhostButton{
        height: 48
        spacing: 0.
        text: ""
        padding: Inset{left: 0 right: 0}
        icon_walk: Walk{width: 19.0 height: Fit}
        draw_bg +: {
            color: theme_glass_icon
            border_color: theme_glass_border_soft
            border_radius: 24.0
            glass_rim_strength: 0.22
        }
        draw_icon +: {color: theme_paper}
    }

    let CloseIconButton = GhostButton{
        width: 36
        height: 36
        spacing: 0.
        text: ""
        padding: Inset{left: 0 right: 0}
        icon_walk: Walk{width: 14.0 height: Fit}
        draw_bg +: {
            color: theme_glass_icon
            border_color: theme_glass_border_soft
            border_radius: 18.0
        }
        draw_icon +: {
            svg: crate_resource("self:resources/icon-close.svg")
            color: theme_steel
        }
    }

    let BottomTabButton = GhostButton{
        height: 50
        spacing: 0.
        text: ""
        padding: Inset{left: 0 right: 0}
        icon_walk: Walk{width: 22.0 height: Fit}
        draw_bg +: {
            color: theme_glass_tab_idle
            color_hover: theme_glass_tab_active
            color_down: theme_glass_tab_active
            border_color: theme_glass_border_none
            border_color_hover: theme_glass_tab_border
            border_color_down: theme_glass_tab_border
            border_size: 1.0
            border_radius: 25.0
            glass_rim_strength: 0.52
            glass_dome_strength: 0.16
        }
        draw_icon +: {color: theme_glass_tab_icon_idle}
        draw_text +: {
            color: theme_glass_tab_icon_idle
            text_style +: {font_size: 11.0}
        }
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_glass_tab_idle border_color: theme_glass_border_none}
                        draw_text: {color: theme_glass_tab_icon_idle}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_glass_tab_active border_color: theme_glass_tab_border}
                        draw_text: {color: theme_glass_tab_icon_active}
                    }
                }
            }
        }
    }

    let SearchGlassBubble = GhostButton{
        width: 60
        height: 60
        spacing: 0.
        text: ""
        padding: Inset{left: 0 right: 0}
        icon_walk: Walk{width: 22.0 height: Fit}
        draw_bg +: {
            color: theme_glass_tint
            color_hover: theme_glass_button_hover
            color_down: theme_glass_tab_active
            border_color: theme_glass_rim_border
            border_color_hover: theme_glass_tab_border
            border_color_down: theme_glass_tab_border
            border_size: 1.0
            border_radius: 30.0
            glass_rim_strength: 0.42
            glass_dome_strength: 0.11
        }
        draw_icon +: {color: theme_glass_tab_icon_active}
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_glass_tint border_color: theme_glass_rim_border}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_glass_tab_active border_color: theme_glass_tab_border}
                    }
                }
            }
        }
    }

    set_type_default() do #(DrawFireflies::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        shimmer: 0.0
        pixel: fn() {
            let uv = self.pos
            if self.shimmer > 0.5 {
                let sdf = Sdf2d.viewport(uv * self.rect_size)
                let w = max(self.rect_size.x, 1.0)
                let h = max(self.rect_size.y, 1.0)
                let r = min(10.0, min(w, h) * 0.12)
                sdf.box_all(1.0, 1.0, max(w - 2.0, 1.0), max(h - 2.0, 1.0), r, r, r, r)

                let bone_img = smoothstep(0.05, 0.07, uv.x)
                    * (1.0 - smoothstep(0.93, 0.95, uv.x))
                    * smoothstep(0.04, 0.06, uv.y)
                    * (1.0 - smoothstep(0.59, 0.61, uv.y))
                let bone_title = smoothstep(0.06, 0.08, uv.x)
                    * (1.0 - smoothstep(0.84, 0.87, uv.x))
                    * smoothstep(0.66, 0.68, uv.y)
                    * (1.0 - smoothstep(0.73, 0.75, uv.y))
                let bone_price = smoothstep(0.06, 0.08, uv.x)
                    * (1.0 - smoothstep(0.48, 0.51, uv.x))
                    * smoothstep(0.78, 0.80, uv.y)
                    * (1.0 - smoothstep(0.84, 0.86, uv.y))
                let bone_pill = smoothstep(0.06, 0.08, uv.x)
                    * (1.0 - smoothstep(0.92, 0.94, uv.x))
                    * smoothstep(0.88, 0.90, uv.y)
                    * (1.0 - smoothstep(0.95, 0.96, uv.y))
                let bones = clamp(bone_img + bone_title + bone_price + bone_pill, 0.0, 1.0)

                let diag = uv.x * 0.72 + uv.y * 0.28
                let sweep = fract(self.time * 0.48) * 1.6 - 0.3
                let sheen = (1.0 - smoothstep(0.0, 0.20, abs(diag - sweep))) * 0.11
                let card_bg = vec3(0.082, 0.086, 0.105)
                    + vec3(sheen * 0.25, sheen * 0.25, sheen * 0.32)
                let bone_col = vec3(0.135, 0.142, 0.172)
                    + vec3(sheen, sheen, sheen * 1.15)
                let top_dome = (1.0 - smoothstep(0.0, 0.35, uv.y)) * 0.035
                let skel_col = mix(card_bg, bone_col, bones) + vec3(top_dome, top_dome, top_dome)
                let skel_clamped = clamp(skel_col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(skel_clamped, 1.0))
                sdf.stroke(vec4(0.32, 0.34, 0.40, 0.42), 0.9)
                return sdf.result
            }

            // Eighteen irregular, softly drifting lights keep the ambience
            // organic instead of reading as a regular dotted grid.
            let grid = vec2(6.0, 3.0)
            let cell = floor(uv * grid)
            let local = fract(uv * grid)
            let seed = fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453)
            let seed_y = fract(sin(dot(cell + vec2(19.0, 7.0), vec2(269.5, 183.3))) * 24634.6345)
            let phase = self.time * (0.28 + seed * 0.24) + seed_y * 6.2831853
            let center = vec2(
                0.18 + seed * 0.64 + sin(phase) * 0.10,
                0.18 + seed_y * 0.64 + cos(phase * 0.83) * 0.12
            )
            let twinkle = 0.38 + 0.62 * (0.5 + 0.5 * sin(self.time * (0.5 + seed_y) + seed * 9.0))
            let aspect = self.rect_size.x / max(self.rect_size.y, 0.001)
            let d = length((local - center) * vec2(aspect * grid.y / grid.x, 1.0))
            let halo = 1.0 - smoothstep(0.004, 0.13, d)
            let core = 1.0 - smoothstep(0.0, 0.018, d)
            let glow = clamp((halo * 0.34 + core * 0.72) * twinkle, 0.0, 0.88)
            // DrawQuad is opaque here, so blend the lights into the page color
            // instead of returning amber RGB with a transparent alpha. The
            // latter paints the whole field as a flat gold rectangle on Android.
            let fireflies = vec3(
                0.043 + glow * 1.20,
                0.043 + glow * 0.62,
                0.055 + glow * 0.30
            )
            return vec4(fireflies.x, fireflies.y, fireflies.z, 1.0)
        }
    }

    let FireflyFieldBase = #(FireflyFieldWidget::register_widget(vm))
    let FireflyField = set_type_default() do FireflyFieldBase{
        width: Fill
        height: 104
        shimmer: 0.0
    }


    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(430, 932)
                pass.clear_color: theme_void
                body +: {
                    flow: Overlay
                    spacing: 0
                    padding: Inset{
                        top: mod.widgets.SAFE_INSET_PAD_TOP
                        right: mod.widgets.SAFE_INSET_PAD_RIGHT
                        bottom: mod.widgets.SAFE_INSET_PAD_BOTTOM
                        left: mod.widgets.SAFE_INSET_PAD_LEFT
                    }

                    catalogue_content := View{
                        width: Fill
                        height: Fill
                        new_batch: true
                        flow: Down
                        scroll_bars: ScrollBars{
                            show_scroll_x: false
                            show_scroll_y: true
                            scroll_bar_y.drag_scrolling: true
                            scroll_bar_y.bounce_at_start: true
                            scroll_bar_y.bounce_at_end: true
                            scroll_bar_y.fling_decel: 0.997
                            scroll_bar_y.flick_scroll_minimum: 0.2
                            scroll_bar_y.flick_scroll_maximum: 240.0
                        }
                        clip_x: true
                        clip_y: true
                        spacing: 16
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}

                        home_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 16
                            page_title := MonoLabel{
                                text: "HOME / NEW COLLECTION"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10.5
                            }
                            hero_title := DisplayLabel{
                                text: "HIT HARD."
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 38
                            }
                            hero_description := BodyLabel{
                                text: "Dresses built for the person who refuses to blend in."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 15
                            }
                        home_mascot_screen := View{
                            width: Fill
                            height: Fit
                            new_batch: true
                            flow: Down
                            spacing: 10
                            View{
                                width: Fill
                                height: 306
                                new_batch: true
                                flow: Overlay
                                home_editorial_stage := EditorialStage{}
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    padding: Inset{top: 12 left: 16 right: 16 bottom: 6}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        MonoFitLabel{text: "● HOPE · COMPANION" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                        Filler{}
                                        MonoFitLabel{text: "LIVE 2.5D RIG" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                    }
                                    Filler{}
                                }
                                View{
                                    width: Fill
                                    height: Fill
                                    align: Align{x: 0.5 y: 1.0}
                                    padding: Inset{bottom: 6}
                                    hero_mascot_image := LiveMascot{
                                        width: 276
                                        height: 276
                                        directions_src: crate_resource("self:resources/hope-directions.webp")
                                        reactions_src: crate_resource("self:resources/hope-reactions.webp")
                                        accent: vec4(1.0, 0.25, 0.36, 1.0)
                                    }
                                }
                            }
                            KicksNameplate{
                                draw_bg.color: theme_glass_surface
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 2
                                    MonoFitLabel{text: "HOPE · STUDIO MASCOT" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 9.5}
                                    mascot_status := BodyLabel{
                                        text: "A little love goes a long way."
                                        width: Fill
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 12
                                    }
                                }
                                boop_button := GhostButton{
                                    text: "BOOP ♥"
                                    width: Fit
                                    height: 38
                                    padding: Inset{left: 16 right: 16}
                                    draw_bg.border_radius: 19.0
                                }
                            }
                        }

                            shop_cta := PrimaryButton{
                                text: "SHOP THE COLLECTION"
                                width: Fill
                                height: 54
                            }

                            home_firefly_container := View{
                                width: Fill
                                height: 104
                                new_batch: true
                                firefly_field := FireflyField{}
                            }

                            home_category_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    align: Align{y: 0.5}
                                    RoundedView{
                                        width: 3
                                        height: 18
                                        show_bg: true
                                        draw_bg.color: theme_signal
                                        draw_bg.border_radius: 1.5
                                    }
                                    home_category_title := DisplayLabel{
                                        text: "Featured Category"
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 20
                                    }
                                }
                                home_category_subtitle := BodyLabel{
                                    text: "Swipe through today's category edit"
                                    draw_text.color: theme_steel
                                    draw_text.text_style.font_size: 12
                                }
                                home_category_strip_scroll := View{
                                    width: Fill
                                    height: 236
                                    new_batch: true
                                    flow: Right
                                    spacing: 10
                                    clip_x: true
                                    clip_y: true
                                    scroll_bars: ScrollBars{
                                        show_scroll_x: true
                                        show_scroll_y: false
                                        scroll_bar_x.drag_scrolling: true
                                    }
                                    home_strip_card_0 := HomeStripPosterCard{}
                                    home_strip_card_1 := HomeStripPosterCard{}
                                    home_strip_card_2 := HomeStripPosterCard{}
                                    home_strip_card_3 := HomeStripPosterCard{}
                                    home_strip_card_4 := HomeStripPosterCard{}
                                    home_strip_card_5 := HomeStripPosterCard{}
                                    home_strip_card_6 := HomeStripPosterCard{}
                                    home_strip_card_7 := HomeStripPosterCard{}
                                    home_strip_card_8 := HomeStripPosterCard{}
                                    home_strip_card_9 := HomeStripPosterCard{}
                                }
                            }

                            home_recent_section := View{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    align: Align{y: 0.5}
                                    RoundedView{
                                        width: 3
                                        height: 18
                                        show_bg: true
                                        draw_bg.color: theme_signal
                                        draw_bg.border_radius: 1.5
                                    }
                                    home_recent_title := DisplayLabel{
                                        text: "Recently Viewed"
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 20
                                    }
                                }
                                BodyLabel{
                                    text: "Pick up where you left off · swipe to revisit"
                                    draw_text.color: theme_steel
                                    draw_text.text_style.font_size: 12
                                }
                                home_recent_strip_scroll := View{
                                    width: Fill
                                    height: 236
                                    new_batch: true
                                    flow: Right
                                    spacing: 10
                                    clip_x: true
                                    clip_y: true
                                    scroll_bars: ScrollBars{
                                        show_scroll_x: true
                                        show_scroll_y: false
                                        scroll_bar_x.drag_scrolling: true
                                    }
                                    home_recent_card_0 := HomeStripPosterCard{}
                                    home_recent_card_1 := HomeStripPosterCard{}
                                    home_recent_card_2 := HomeStripPosterCard{}
                                    home_recent_card_3 := HomeStripPosterCard{}
                                    home_recent_card_4 := HomeStripPosterCard{}
                                    home_recent_card_5 := HomeStripPosterCard{}
                                    home_recent_card_6 := HomeStripPosterCard{}
                                    home_recent_card_7 := HomeStripPosterCard{}
                                    home_recent_card_8 := HomeStripPosterCard{}
                                    home_recent_card_9 := HomeStripPosterCard{}
                                }
                            }

                        View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            MonoLabel{
                                text: "FRESH FROM THE COLLECTION"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10
                            }
                            DisplayLabel{
                                text: "New arrivals"
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 25
                            }
                            featured_product_showcase := View{
                                width: Fill
                                height: 416
                                new_batch: true
                                flow: Overlay
                                featured_spotlight_bg := EditorialStage{
                                    accent_color: vec4(1.0, 0.18, 0.26, 1.0)
                                    secondary_color: vec4(0.40, 0.14, 0.26, 1.0)
                                }
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    spacing: 10
                                    padding: Inset{left: 14 right: 14 top: 14 bottom: 14}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        MonoFitLabel{text: "FLAGSHIP DROP" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                        Filler{}
                                        View{
                                            width: 112
                                            height: 22
                                            flow: Overlay
                                            featured_stock_badge := UrgencyBadge{width: Fill height: Fill}
                                            View{
                                                width: Fill
                                                height: Fill
                                                padding: Inset{left: 15 right: 8}
                                                align: Align{x: 0.5 y: 0.5}
                                                featured_product_stock := MonoFitLabel{text: "IN STOCK" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 9.5}
                                            }
                                        }
                                    }
                                    RoundedView{
                                        width: Fill
                                        height: 256
                                        align: Align{x: 0.5 y: 0.5}
                                        padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
                                        show_bg: true
                                        draw_bg +: {
                                            color: theme_image_surface
                                            border_radius: 12.0
                                        }
                                        featured_product_image := Image{
                                            width: Fill
                                            height: Fill
                                            fit: ImageFit.Smallest
                                            downscale_to_drawn_size: true
                                        }
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 12
                                        align: Align{y: 0.5}
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Down
                                            spacing: 2
                                            featured_product_name := DisplayLabel{text: "Featured Piece" draw_text.color: theme_paper draw_text.text_style.font_size: 15.5}
                                            featured_product_sub := BodyLabel{text: "FSOCIETY EDITION" draw_text.color: theme_steel draw_text.text_style.font_size: 10.5}
                                        }
                                        View{
                                            width: Fit
                                            height: Fit
                                            flow: Down
                                            align: Align{x: 1.0}
                                            spacing: 2
                                            featured_product_price := DisplayFitLabel{text: "" width: Fit draw_text.color: theme_signal_price draw_text.text_style.font_size: 16}
                                            MonoFitLabel{text: "INSPECT →" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 9.5}
                                        }
                                    }
                                    featured_open_button := GlassActionButton{text: "VIEW THIS PIECE" width: Fill height: 42 draw_bg.border_radius: 21.0}
                                }
                            }
                            home_dress_edit := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                MonoLabel{text: "FRESH PICKS" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                DisplayLabel{text: "Pieces worth a second look" draw_text.color: theme_paper draw_text.text_style.font_size: 24}
                                home_dress_status := BodyLabel{text: "Finding your next favorite…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            home_dress_loading_skeleton := View{
                                width: Fill
                                height: 174
                                new_batch: true
                                flow: Right
                                spacing: 10
                                home_dress_skeleton_0 := FireflyField{width: Fill height: 174 shimmer: 1.0}
                                home_dress_skeleton_1 := FireflyField{width: Fill height: 174 shimmer: 1.0}
                            }
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 10
                                    home_dress_card_0 := CatalogueCard{}
                                    home_dress_card_1 := CatalogueCard{}
                                }
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 10
                                    home_dress_card_2 := CatalogueCard{}
                                    home_dress_card_3 := CatalogueCard{}
                                }
                            }
                            product_status := BodyLabel{
                                text: "Connecting to the FSOCIETY collection…"
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 13
                            }
                            shop_loading_skeleton := View{
                                width: Fill
                                height: 174
                                new_batch: true
                                flow: Right
                                spacing: 10
                                shop_skeleton_0 := FireflyField{width: Fill height: 174 shimmer: 1.0}
                                shop_skeleton_1 := FireflyField{width: Fill height: 174 shimmer: 1.0}
                            }
                            catalogue_retry_button := GlassActionButton{
                                text: "RETRY LOADING PIECES"
                                width: Fill
                                height: 44
                            }
                            category_filter_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 7
                                MonoLabel{text: "FILTER BY CATEGORY" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 6
                                    category_all_button := ChipButton{text: "ALL" width: Fill height: 48}
                                    category_button_0 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_1 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_2 := ChipButton{text: "" width: Fill height: 48}
                                }
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 6
                                    category_button_3 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_4 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_5 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_6 := ChipButton{text: "" width: Fill height: 48}
                                }
                                MonoLabel{text: "SORT & AVAILABILITY" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 6
                                    shop_sort_newest := SettingChip{text: "NEWEST" width: Fill}
                                    shop_sort_price_asc := SettingChip{text: "LOW → HIGH" width: Fill}
                                    shop_sort_price_desc := SettingChip{text: "HIGH → LOW" width: Fill}
                                    shop_stock_chip := SettingChip{text: "IN STOCK" width: Fit padding: Inset{left: 10 right: 10}}
                                }
                                shop_clear_search_button := GlassActionButton{visible: false text: "CLEAR ACTIVE SEARCH" width: Fill height: 38 draw_bg.border_radius: 19.0 draw_text.text_style.font_size: 11.5}
                            }
                            catalogue_row_1 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_0 := CatalogueCard{}
                                catalogue_card_1 := CatalogueCard{}
                            }
                            catalogue_row_2 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_2 := CatalogueCard{}
                                catalogue_card_3 := CatalogueCard{}
                            }
                            catalogue_row_3 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_4 := CatalogueCard{}
                                catalogue_card_5 := CatalogueCard{}
                            }
                            catalogue_row_4 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_6 := CatalogueCard{}
                                catalogue_card_7 := CatalogueCard{}
                            }
                            catalogue_row_5 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_8 := CatalogueCard{}
                                catalogue_card_9 := CatalogueCard{}
                            }
                            catalogue_row_6 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_10 := CatalogueCard{}
                                catalogue_card_11 := CatalogueCard{}
                            }
                            catalogue_row_7 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_12 := CatalogueCard{}
                                catalogue_card_13 := CatalogueCard{}
                            }
                            catalogue_row_8 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_14 := CatalogueCard{}
                                catalogue_card_15 := CatalogueCard{}
                            }
                            catalogue_row_9 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_16 := CatalogueCard{}
                                catalogue_card_17 := CatalogueCard{}
                            }
                            catalogue_row_10 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_18 := CatalogueCard{}
                                catalogue_card_19 := CatalogueCard{}
                            }
                            catalogue_row_11 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_20 := CatalogueCard{}
                                catalogue_card_21 := CatalogueCard{}
                            }
                            catalogue_row_12 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_22 := CatalogueCard{}
                                catalogue_card_23 := CatalogueCard{}
                            }
                            catalogue_row_13 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_24 := CatalogueCard{}
                                catalogue_card_25 := CatalogueCard{}
                            }
                            catalogue_row_14 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_26 := CatalogueCard{}
                                catalogue_card_27 := CatalogueCard{}
                            }
                            catalogue_row_15 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_28 := CatalogueCard{}
                                catalogue_card_29 := CatalogueCard{}
                            }
                            catalogue_row_16 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_30 := CatalogueCard{}
                                catalogue_card_31 := CatalogueCard{}
                            }
                            catalogue_row_17 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_32 := CatalogueCard{}
                                catalogue_card_33 := CatalogueCard{}
                            }
                            catalogue_row_18 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_34 := CatalogueCard{}
                                catalogue_card_35 := CatalogueCard{}
                            }
                            catalogue_row_19 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_36 := CatalogueCard{}
                                catalogue_card_37 := CatalogueCard{}
                            }
                            catalogue_row_20 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_38 := CatalogueCard{}
                                catalogue_card_39 := CatalogueCard{}
                            }
                            catalogue_row_21 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_40 := CatalogueCard{}
                                catalogue_card_41 := CatalogueCard{}
                            }
                            catalogue_row_22 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_42 := CatalogueCard{}
                                catalogue_card_43 := CatalogueCard{}
                            }
                            catalogue_row_23 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_44 := CatalogueCard{}
                                catalogue_card_45 := CatalogueCard{}
                            }
                            catalogue_row_24 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_46 := CatalogueCard{}
                                catalogue_card_47 := CatalogueCard{}
                            }
                            catalogue_row_25 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_48 := CatalogueCard{}
                                catalogue_card_49 := CatalogueCard{}
                            }
                            catalogue_row_26 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_50 := CatalogueCard{}
                                catalogue_card_51 := CatalogueCard{}
                            }
                            catalogue_row_27 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_52 := CatalogueCard{}
                                catalogue_card_53 := CatalogueCard{}
                            }
                            catalogue_row_28 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_54 := CatalogueCard{}
                                catalogue_card_55 := CatalogueCard{}
                            }
                            catalogue_row_29 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_56 := CatalogueCard{}
                                catalogue_card_57 := CatalogueCard{}
                            }
                            catalogue_row_30 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_58 := CatalogueCard{}
                                catalogue_card_59 := CatalogueCard{}
                            }
                            catalogue_row_31 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_60 := CatalogueCard{}
                                catalogue_card_61 := CatalogueCard{}
                            }
                            catalogue_row_32 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_62 := CatalogueCard{}
                                catalogue_card_63 := CatalogueCard{}
                            }
                            catalogue_page_label := BodyLabel{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                        }
                        }

                        shoes_screen := View{
                            visible: false
                            width: Fill
                            height: Fit
                            new_batch: true
                            flow: Down
                            spacing: 12

                            View{
                                width: Fill
                                height: 374
                                new_batch: true
                                flow: Overlay
                                kicks_stage_bg := KicksStage{}
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    padding: Inset{top: 16 bottom: 8 left: 18 right: 18}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        MonoFitLabel{text: "● FOOTWEAR VAULT" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 10}
                                        Filler{}
                                        MonoFitLabel{text: "SECTOR 08 // 024" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 10}
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        padding: Inset{top: 6}
                                        spacing: 2
                                        DisplayLabel{
                                            text: "STEP LOUD."
                                            draw_text.color: theme_paper
                                            draw_text.text_style.font_size: 38
                                        }
                                        BodyLabel{
                                            text: "3D sneaker editions & studio drops"
                                            draw_text.color: theme_steel
                                            draw_text.text_style.font_size: 12
                                        }
                                    }
                                    Filler{}
                                }
                                kicks_mascot_art := View{
                                    width: Fill
                                    height: Fill
                                    new_batch: true
                                    align: Align{x: 0.5 y: 1.0}
                                    padding: Inset{bottom: 6}
                                    kicks_mascot_image := KicksMascot3d{
                                        width: Fill
                                        height: 294
                                        accent: theme_kicks_volt
                                    }
                                }
                            }

                            kicks_mascot_dock := KicksNameplate{
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 2
                                    MonoFitLabel{text: "KAIYO · SNEAKER LAB" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 9.5}
                                    kicks_mascot_status := BodyLabel{
                                        text: "Swipe 360° to orbit Kaiyo · Tap to flex sneakers"
                                        width: Fill
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 12
                                    }
                                }
                                kicks_boop_button := KicksGlassChip{
                                    text: "FLEX ↻"
                                    width: Fit
                                    height: 36
                                    padding: Inset{left: 16 right: 16}
                                    draw_bg.border_radius: 18.0
                                }
                            }

                            shoes_lead_card := View{
                                visible: false
                                width: Fill
                                height: 344
                                new_batch: true
                                flow: Overlay
                                kicks_spotlight_bg := KicksSpotlight{}
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    spacing: 12
                                    padding: Inset{left: 14 right: 14 top: 14 bottom: 16}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        MonoFitLabel{text: "FLAGSHIP SPOTLIGHT" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 10}
                                        Filler{}
                                        View{
                                            width: 112
                                            height: 22
                                            flow: Overlay
                                            shoes_lead_badge := UrgencyBadge{width: Fill height: Fill}
                                            View{
                                                width: Fill
                                                height: Fill
                                                padding: Inset{left: 15 right: 8}
                                                align: Align{x: 0.5 y: 0.5}
                                                shoes_lead_stock := MonoFitLabel{text: "IN STOCK" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 9.5}
                                            }
                                        }
                                    }
                                    RoundedView{
                                        width: Fill
                                        height: 204
                                        align: Align{x: 0.5 y: 0.5}
                                        padding: Inset{left: 10 right: 10 top: 10 bottom: 10}
                                        show_bg: true
                                        draw_bg +: {
                                            color: theme_kicks_studio
                                            border_radius: 14.0
                                        }
                                        shoes_lead_image := Image{
                                            width: Fill
                                            height: Fill
                                            fit: ImageFit.Smallest
                                            downscale_to_drawn_size: true
                                        }
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        spacing: 12
                                        align: Align{y: 0.5}
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Down
                                            spacing: 3
                                            shoes_lead_name := DisplayLabel{text: "" draw_text.color: theme_paper draw_text.text_style.font_size: 16}
                                            shoes_lead_sub := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                                        }
                                        View{
                                            width: Fit
                                            height: Fit
                                            flow: Down
                                            align: Align{x: 1.0}
                                            spacing: 2
                                            shoes_lead_price := DisplayFitLabel{text: "" width: Fit draw_text.color: theme_kicks_volt draw_text.text_style.font_size: 16.5}
                                            MonoFitLabel{text: "INSPECT →" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 9.5}
                                        }
                                    }
                                }
                            }

                            shoes_drop_section := View{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    align: Align{y: 0.5}
                                    padding: Inset{left: 2 right: 2}
                                    DisplayFitLabel{text: "LIVE ROTATION" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 16}
                                    Filler{}
                                    shoes_carousel_counter := MonoFitLabel{text: "00 PAIRS" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                }
                                shoes_carousel_scroll := View{
                                    width: Fill
                                    height: 272
                                    new_batch: true
                                    flow: Right
                                    spacing: 12
                                    padding: Inset{left: 2 right: 12 top: 2 bottom: 4}
                                    clip_x: true
                                    clip_y: true
                                    scroll_bars: ScrollBars{
                                        show_scroll_x: true
                                        show_scroll_y: false
                                        scroll_bar_x.drag_scrolling: true
                                    }
                                    shoes_drop_0 := KicksDropCard{}
                                    shoes_drop_1 := KicksDropCard{}
                                    shoes_drop_2 := KicksDropCard{}
                                    shoes_drop_3 := KicksDropCard{}
                                    shoes_drop_4 := KicksDropCard{}
                                    shoes_drop_5 := KicksDropCard{}
                                    shoes_drop_6 := KicksDropCard{}
                                    shoes_drop_7 := KicksDropCard{}
                                }
                            }

                            KicksGlassPanel{
                                padding: Inset{top: 6 bottom: 6 left: 8 right: 8}
                                draw_bg.border_radius: 26.0
                                View{
                                    width: Fill
                                    height: 38
                                    flow: Right
                                    spacing: 6
                                    shoes_filter_all := KicksGlassChip{text: "ALL" width: Fill height: 38}
                                    shoes_filter_low := KicksGlassChip{text: "LOW ↑" width: Fill height: 38}
                                    shoes_filter_high := KicksGlassChip{text: "HIGH ↓" width: Fill height: 38}
                                    shoes_filter_stock := KicksGlassChip{text: "READY" width: Fit height: 38 padding: Inset{left: 14 right: 14}}
                                }
                            }
                            shoes_status := BodyLabel{text: "Syncing Footwear Vault…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            shoes_retry_button := KicksGlassButton{
                                visible: false
                                text: "RETRY FOOTWEAR VAULT"
                                width: Fill
                                height: 42
                            }
                            shoes_empty_card := KicksGlassPanel{
                                visible: false
                                flow: Down
                                spacing: 10
                                padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                                draw_bg.border_radius: 18.0
                                MonoLabel{text: "FOOTWEAR ARCHIVE" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 10}
                                shoes_empty_title := DisplayLabel{text: "VAULT AWAITING NEXT DROP" draw_text.color: theme_paper draw_text.text_style.font_size: 18}
                                shoes_empty_body := BodyLabel{text: "Footwear releases added to Foot Wears appear here automatically." draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    shoes_empty_browse_button := KicksGlassButton{
                                        text: "BROWSE ALL COLLECTIONS →"
                                        width: Fill
                                        height: 40
                                    }
                                    shoes_empty_refresh_button := KicksGlassChip{
                                        text: "REFRESH ↻"
                                        width: Fit
                                        height: 40
                                        padding: Inset{left: 14 right: 14}
                                    }
                                }
                            }

                            shoes_loading_skeleton := View{
                                visible: false
                                width: Fill
                                height: 220
                                new_batch: true
                                flow: Right
                                spacing: 10
                                shoes_skeleton_0 := FireflyField{width: Fill height: 220 shimmer: 1.0}
                                shoes_skeleton_1 := FireflyField{width: Fill height: 220 shimmer: 1.0}
                            }

                            shoes_row_1 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_0 := KicksCard{} shoes_card_1 := KicksCard{}}
                            shoes_row_2 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_2 := KicksCard{} shoes_card_3 := KicksCard{}}
                            shoes_row_3 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_4 := KicksCard{} shoes_card_5 := KicksCard{}}
                            shoes_row_4 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_6 := KicksCard{} shoes_card_7 := KicksCard{}}
                            shoes_row_5 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_8 := KicksCard{} shoes_card_9 := KicksCard{}}
                            shoes_row_6 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_10 := KicksCard{} shoes_card_11 := KicksCard{}}
                            shoes_row_7 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_12 := KicksCard{} shoes_card_13 := KicksCard{}}
                            shoes_row_8 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_14 := KicksCard{} shoes_card_15 := KicksCard{}}
                            shoes_row_9 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_16 := KicksCard{} shoes_card_17 := KicksCard{}}
                            shoes_row_10 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_18 := KicksCard{} shoes_card_19 := KicksCard{}}
                            shoes_row_11 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_20 := KicksCard{} shoes_card_21 := KicksCard{}}
                            shoes_row_12 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_22 := KicksCard{} shoes_card_23 := KicksCard{}}
                            shoes_row_13 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_24 := KicksCard{} shoes_card_25 := KicksCard{}}
                            shoes_row_14 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_26 := KicksCard{} shoes_card_27 := KicksCard{}}
                            shoes_row_15 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_28 := KicksCard{} shoes_card_29 := KicksCard{}}
                            shoes_row_16 := View{width: Fill height: Fit flow: Right spacing: 10 shoes_card_30 := KicksCard{} shoes_card_31 := KicksCard{}}
                        }

                        product_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            View{
                                width: Fill
                                height: 42
                                flow: Right
                                spacing: 10
                                align: Align{y: 0.5}
                                product_back_button := GlassActionButton{text: "BACK" width: 72 height: 40 draw_bg.border_radius: 20.0}
                                MonoLabel{text: "PRODUCT / LIVE CATALOGUE" width: Fill draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            }
                            product_image_frame := View{
                                width: Fill
                                height: 472
                                new_batch: true
                                flow: Overlay
                                product_stage_bg := ProductStage{}
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    padding: Inset{left: 10 right: 10 top: 10 bottom: 16}
                                    spacing: 8
                                    View{
                                        width: Fill
                                        height: 22
                                        flow: Right
                                        align: Align{y: 0.5}
                                        padding: Inset{left: 4 right: 4}
                                        product_gallery_badge := MonoFitLabel{text: "01 / 01 · STUDIO" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 10}
                                        Filler{}
                                        product_edition_badge := MonoFitLabel{text: "CURATED PIECE" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                    }
                                    RoundedView{
                                        width: Fill
                                        height: Fill
                                        align: Align{x: 0.5 y: 0.5}
                                        padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
                                        show_bg: true
                                        draw_bg +: {
                                            color: theme_kicks_studio
                                            border_radius: 12.0
                                        }
                                        product_page_image := Image{
                                            width: Fill
                                            height: Fill
                                            fit: ImageFit.Smallest
                                            downscale_to_drawn_size: true
                                        }
                                    }
                                }
                            }
                            View{
                                width: Fill
                                height: 82
                                flow: Right
                                spacing: 8
                                product_thumb_frame_0 := View{width: 66 height: 82 flow: Overlay product_thumb_ring_0 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 3 right: 3 top: 3 bottom: 3} align: Align{x: 0.5 y: 0.5} padding: Inset{left: 2 right: 2 top: 2 bottom: 2} show_bg: true draw_bg.color: theme_kicks_studio draw_bg.border_radius: 5.5 product_thumb_0 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}}
                                product_thumb_frame_1 := View{width: 66 height: 82 flow: Overlay product_thumb_ring_1 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 3 right: 3 top: 3 bottom: 3} align: Align{x: 0.5 y: 0.5} padding: Inset{left: 2 right: 2 top: 2 bottom: 2} show_bg: true draw_bg.color: theme_kicks_studio draw_bg.border_radius: 5.5 product_thumb_1 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}}
                                product_thumb_frame_2 := View{width: 66 height: 82 flow: Overlay product_thumb_ring_2 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 3 right: 3 top: 3 bottom: 3} align: Align{x: 0.5 y: 0.5} padding: Inset{left: 2 right: 2 top: 2 bottom: 2} show_bg: true draw_bg.color: theme_kicks_studio draw_bg.border_radius: 5.5 product_thumb_2 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}}
                                product_thumb_frame_3 := View{width: 66 height: 82 flow: Overlay product_thumb_ring_3 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 3 right: 3 top: 3 bottom: 3} align: Align{x: 0.5 y: 0.5} padding: Inset{left: 2 right: 2 top: 2 bottom: 2} show_bg: true draw_bg.color: theme_kicks_studio draw_bg.border_radius: 5.5 product_thumb_3 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}}
                            }
                            product_image_indicator := MonoLabel{
                                text: "IMAGE 1 / 1 · SWIPE TO EXPLORE"
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 10
                            }
                            product_category_label := MonoLabel{text: "FSOCIETY COLLECTION" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                            product_name_label := DisplayLabel{
                                text: "Select a piece from the catalogue"
                                width: Fill
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 24
                            }
                            GlassCardView{
                                width: Fill
                                height: 72
                                flow: Right
                                spacing: 12
                                padding: Inset{left: 16 right: 16 top: 10 bottom: 10}
                                align: Align{y: 0.5}
                                draw_bg.color: theme_glass_well
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 8.0
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 3
                                    MonoLabel{text: "LIVE PRICE" draw_text.color: theme_steel draw_text.text_style.font_size: 9}
                                    product_price_label := DisplayLabel{text: "—" draw_text.color: theme_signal_price draw_text.text_style.font_size: 23}
                                }
                                product_save_button := GlassActionButton{text: "SAVE" width: 76 height: 42 draw_bg.border_radius: 21.0}
                                product_share_button := GlassActionButton{text: "SHARE" width: 76 height: 42 draw_bg.border_radius: 21.0}
                            }
                            product_spec_strip := View{
                                width: Fill
                                height: 54
                                flow: Right
                                spacing: 8
                                GlassCardView{
                                    width: Fill
                                    height: 54
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    MonoLabel{text: "EDITION" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                    product_spec_edition := MonoLabel{text: "STUDIO RUN" draw_text.color: theme_paper draw_text.text_style.font_size: 10}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: 54
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    MonoLabel{text: "STATUS" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                    product_spec_dispatch := MonoLabel{text: "LIVE STOCK" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 10}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: 54
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    MonoLabel{text: "VERIFY" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                    product_spec_verify := MonoLabel{text: "FSOCIETY AUTH" draw_text.color: theme_paper draw_text.text_style.font_size: 10}
                                }
                            }
                            product_description_label := BodyLabel{
                                text: ""
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                            View{
                                width: Fill
                                height: 38
                                flow: Right
                                spacing: 8
                                align: Align{y: 0.5}
                                View{
                                    width: Fill
                                    height: 26
                                    flow: Overlay
                                    product_stock_badge := UrgencyBadge{width: Fill height: Fill}
                                    View{
                                        width: Fill
                                        height: Fill
                                        padding: Inset{left: 16 right: 8}
                                        align: Align{y: 0.5}
                                        product_stock_label := MonoLabel{text: "CHECKING AVAILABILITY…" draw_text.color: theme_paper draw_text.text_style.font_size: 9.5}
                                    }
                                }
                                product_quantity_label := MonoFitLabel{text: "QTY" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                product_quantity_minus := GlassActionButton{text: "-" width: 40 height: 38 draw_bg.border_radius: 19.0}
                                product_quantity_value := DisplayFitLabel{text: "1" width: 22 draw_text.color: theme_paper draw_text.text_style.font_size: 14}
                                product_quantity_plus := GlassActionButton{text: "+" width: 40 height: 38 draw_bg.border_radius: 19.0}
                            }
                            product_size_heading := MonoLabel{text: "CHOOSE A SIZE" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                            product_size_row := View{
                                width: Fill
                                height: 44
                                flow: Right
                                spacing: 6
                                product_size_xs := ChipButton{text: "XS" width: Fill height: 42}
                                product_size_s := ChipButton{text: "S" width: Fill height: 42}
                                product_size_m := ChipButton{text: "M" width: Fill height: 42}
                                product_size_l := ChipButton{text: "L" width: Fill height: 42}
                                product_size_xl := ChipButton{text: "XL" width: Fill height: 42}
                                product_size_xxl := ChipButton{text: "XXL" width: Fill height: 42}
                            }
                            product_size_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                            product_fit_toggle := GlassActionButton{text: "SIZING & FIT GUIDE  +" width: Fill height: 42 draw_bg.border_radius: 10.0}
                            product_fit_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 6
                                padding: Inset{left: 12 right: 12 top: 10 bottom: 12}
                                draw_bg.color: theme_glass_well
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                product_fit_matrix := MonoLabel{text: "" draw_text.color: theme_paper draw_text.text_style.font_size: 10}
                                product_fit_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            }
                            product_auth_toggle := GlassActionButton{text: "AUTHENTICITY & DISPATCH  +" width: Fill height: 42 draw_bg.border_radius: 10.0}
                            product_auth_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 6
                                padding: Inset{left: 12 right: 12 top: 10 bottom: 12}
                                draw_bg.color: theme_glass_well
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                product_auth_code := MonoLabel{text: "" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 10}
                                product_auth_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            }
                            product_action_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                            View{
                                width: Fill
                                height: 52
                                flow: Right
                                spacing: 10
                                product_add_to_bag_button := PrimaryButton{
                                    text: "ADD TO BAG"
                                    width: Fill
                                    height: 52
                                }
                                product_view_bag_button := GhostButton{
                                    text: "VIEW BAG"
                                    width: Fill
                                    height: 52
                                }
                            }
                            related_products_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                MonoLabel{text: "YOU MAY ALSO LOVE" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                DisplayLabel{text: "More pieces to explore" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 10
                                    related_product_card_0 := CatalogueCard{}
                                    related_product_card_1 := CatalogueCard{}
                                }
                            }
                            View{
                                width: Fill
                                height: 64
                            }
                        }

                        checkout_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            MonoLabel{text: "BAG / CHECKOUT" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            bag_heading := DisplayLabel{text: "Your bag is ready when you are." draw_text.color: theme_paper draw_text.text_style.font_size: 24}
                            bag_intro := BodyLabel{
                                text: "Your bag uses current catalogue prices. Checkout and payment are not available in the app yet."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                            bag_empty_state := BodyLabel{text: "Your bag is empty. Add a piece from the collection to get started." draw_text.color: theme_steel draw_text.text_style.font_size: 14}
                            bag_undo_bar := GlassCardView{
                                visible: false
                                width: Fill
                                height: 52
                                flow: Right
                                spacing: 10
                                align: Align{y: 0.5}
                                padding: Inset{left: 14 right: 8}
                                draw_bg.color: theme_panel_raised
                                draw_bg.border_radius: 14.0
                                bag_undo_label := BodyLabel{
                                    text: "Removed item"
                                    width: Fill
                                    draw_text.color: theme_paper
                                    draw_text.text_style.font_size: 12.5
                                }
                                bag_undo_button := PrimaryButton{
                                    text: "UNDO"
                                    width: 78
                                    height: 36
                                    draw_bg.border_radius: 18.0
                                }
                            }
                            bag_items_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                bag_item_row_0 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_0 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_0 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_0 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_0 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_0 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_0 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_0 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_0 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_1 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_1 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_1 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_1 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_1 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_1 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_1 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_1 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_1 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_2 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_2 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_2 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_2 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_2 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_2 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_2 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_2 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_2 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_3 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_3 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_3 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_3 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_3 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_3 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_3 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_3 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_3 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_4 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_4 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_4 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_4 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_4 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_4 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_4 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_4 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_4 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_5 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_5 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_5 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_5 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_5 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_5 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_5 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_5 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_5 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_6 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_6 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_6 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_6 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_6 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_6 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_6 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_6 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_6 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                                bag_item_row_7 := GlassCardView{
                                    width: Fill
                                    height: 112
                                    flow: Right
                                    spacing: 10
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    RoundedView{width: 66 height: 86 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 bag_item_image_7 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 6
                                        View{
                                            width: Fill
                                            height: Fit
                                            flow: Right
                                            spacing: 6
                                            bag_item_details_7 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_remove_7 := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                                        }
                                        View{
                                            width: Fill
                                            height: 32
                                            flow: Right
                                            spacing: 6
                                            align: Align{y: 0.5}
                                            bag_item_minus_7 := GlassActionButton{text: "-" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            bag_item_qty_7 := FitLabel{text: "1" draw_text.color: theme_paper draw_text.text_style.font_size: 12.5}
                                            bag_item_plus_7 := GlassActionButton{text: "+" width: 30 height: 30 padding: Inset{left: 0 right: 0} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 14.0}
                                            Filler{}
                                            bag_item_save_7 := GlassActionButton{text: "SAVE" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                            bag_item_open_7 := GlassActionButton{text: "VIEW" width: 52 height: 30 padding: Inset{left: 6 right: 6} draw_bg.border_radius: 15.0 draw_text.text_style.font_size: 10.5}
                                        }
                                    }
                                }
                            }
                            bag_readiness_bar := VaultProgressBar{height: 8}
                            bag_shipping_hint := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            bag_subtotal_label := DisplayLabel{text: "" draw_text.color: theme_signal_price draw_text.text_style.font_size: 20}
                            bag_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 10
                                bag_checkout_button := PrimaryButton{text: "CONTINUE TO PAYMENT" width: Fill height: 48}
                            }
                            checkout_back_button := GlassActionButton{text: "CONTINUE SHOPPING" width: Fill height: 48 draw_bg.border_radius: 24.0}
                        }

                        wishlist_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 28 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            MonoLabel{text: "SAVED / WISHLIST" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            wishlist_heading := DisplayLabel{text: "Your saved pieces." draw_text.color: theme_paper draw_text.text_style.font_size: 24}
                            wishlist_intro := BodyLabel{
                                text: "Tap Open on any saved piece to view sizes and details, or tap X to remove it."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                            wishlist_empty_state := BodyLabel{text: "No saved pieces yet. Tap Save on any product to keep it here." draw_text.color: theme_steel draw_text.text_style.font_size: 14}
                            wishlist_items_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                wishlist_item_row_0 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_0 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_0 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_0 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_0 := CloseIconButton{}
                                }
                                wishlist_item_row_1 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_1 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_1 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_1 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_1 := CloseIconButton{}
                                }
                                wishlist_item_row_2 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_2 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_2 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_2 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_2 := CloseIconButton{}
                                }
                                wishlist_item_row_3 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_3 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_3 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_3 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_3 := CloseIconButton{}
                                }
                                wishlist_item_row_4 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_4 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_4 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_4 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_4 := CloseIconButton{}
                                }
                                wishlist_item_row_5 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_5 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_5 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_5 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_5 := CloseIconButton{}
                                }
                                wishlist_item_row_6 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_6 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_6 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_6 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_6 := CloseIconButton{}
                                }
                                wishlist_item_row_7 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_7 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_7 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_7 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_7 := CloseIconButton{}
                                }
                                wishlist_item_row_8 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_8 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_8 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_8 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_8 := CloseIconButton{}
                                }
                                wishlist_item_row_9 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_9 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_9 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_9 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_9 := CloseIconButton{}
                                }
                                wishlist_item_row_10 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_10 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_10 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_10 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_10 := CloseIconButton{}
                                }
                                wishlist_item_row_11 := GlassCardView{
                                    width: Fill
                                    height: 102
                                    flow: Right
                                    spacing: 8
                                    padding: Inset{left: 10 right: 10 top: 8 bottom: 8}
                                    align: Align{y: 0.5}
                                    draw_bg.color: theme_glass_well
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 8.0
                                    RoundedView{width: 62 height: 80 align: Align{x: 0.5 y: 0.5} padding: Inset{left: 3 right: 3 top: 3 bottom: 3} show_bg: true draw_bg.color: theme_image_surface draw_bg.border_radius: 7.0 wishlist_item_image_11 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                    wishlist_item_details_11 := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    wishlist_item_open_11 := GlassActionButton{text: "OPEN" width: 58 height: 34 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 17.0 draw_text.text_style.font_size: 11.0}
                                    wishlist_item_remove_11 := CloseIconButton{}
                                }
                            }
                            wishlist_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            wishlist_shop_button := PrimaryButton{text: "EXPLORE SHOP" width: Fill height: 48}
                            wishlist_back_button := GlassActionButton{text: "CONTINUE BROWSING" width: Fill height: 48 draw_bg.border_radius: 24.0}
                        }

                        payment_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            MonoLabel{text: "PAYMENT / SECURE CHECKOUT" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            payment_heading := DisplayLabel{
                                text: "Payment isn't ready yet."
                                width: Fill
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 26
                            }
                            BodyLabel{
                                text: "The live service does not yet create orders or verify payments. No order has been placed and no money has been taken."
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                            GlassCardView{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{top: 16 bottom: 16 left: 16 right: 16}
                                draw_bg.color: theme_glass_well
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 8.0
                                MonoLabel{text: "SAVED BAG SUBTOTAL · NOT A PAYMENT TOTAL" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 9.5}
                                payment_subtotal := DisplayLabel{text: "" width: Fill draw_text.color: theme_signal_price draw_text.text_style.font_size: 24}
                                payment_item_count := BodyLabel{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            }
                            BodyLabel{
                                text: "Shipping, tax, stock, and the final payable amount still need server-side confirmation. Your saved bag is unchanged."
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 12
                            }
                            payment_start_button := PrimaryButton{text: "PAYMENT NOT AVAILABLE" width: Fill height: 52}
                            payment_back_button := GhostButton{text: "BACK TO BAG" width: Fill height: 48}
                        }

                        account_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                align: Align{y: 0.5}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 4
                                    MonoLabel{text: "ACCOUNT / YOUR SPACE" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                                    DisplayLabel{text: "Your FSOCIETY." draw_text.color: theme_paper draw_text.text_style.font_size: 28}
                                }
                                account_settings_button := GlassActionButton{
                                    width: Fit
                                    height: 40
                                    spacing: 6
                                    text: "SETTINGS"
                                    padding: Inset{left: 12 right: 14}
                                    icon_walk: Walk{width: 17.0 height: Fit}
                                    draw_bg.border_radius: 20.0
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-settings.svg")
                                        color: theme_paper
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        text_style +: {font_size: 11.5}
                                    }
                                }
                            }
                            account_greeting := BodyLabel{text: "A little space that's yours." draw_text.color: theme_steel draw_text.text_style.font_size: 14}
                            View{
                                width: Fill
                                height: 42
                                flow: Right
                                spacing: 8
                                account_saved_chip := GlassActionButton{text: "SAVED (0)" width: Fill height: 40 draw_bg.border_radius: 20.0 draw_text.text_style.font_size: 11.5}
                                account_bag_chip := GlassActionButton{text: "BAG (0)" width: Fill height: 40 draw_bg.border_radius: 20.0 draw_text.text_style.font_size: 11.5}
                            }
                            account_milestone_card := GlassCardView{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{top: 12 bottom: 14 left: 14 right: 14}
                                draw_bg.color: theme_glass_well
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    align: Align{y: 0.5}
                                    MonoFitLabel{text: "COLLECTOR PASS // ACCESS" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 9.5}
                                    Filler{}
                                    View{
                                        width: 124
                                        height: 22
                                        flow: Overlay
                                        account_tier_badge := UrgencyBadge{width: Fill height: Fill}
                                        View{
                                            width: Fill
                                            height: Fill
                                            padding: Inset{left: 15 right: 8}
                                            align: Align{x: 0.5 y: 0.5}
                                            account_tier_pill := MonoFitLabel{text: "TIER 01 // LOOK" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 8.8}
                                        }
                                    }
                                }
                                account_milestone_title := DisplayLabel{text: "First Look Tier · 0 pts" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 16}
                                View{
                                    width: Fill
                                    height: 46
                                    flow: Right
                                    spacing: 6
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 7.0
                                        MonoLabel{text: "EXPLORED" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                        account_stat_explored := DisplayLabel{text: "0" draw_text.color: theme_paper draw_text.text_style.font_size: 14}
                                    }
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 7.0
                                        MonoLabel{text: "SAVED" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                        account_stat_saved := DisplayLabel{text: "0" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 14}
                                    }
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 7.0
                                        MonoLabel{text: "IN BAG" draw_text.color: theme_steel draw_text.text_style.font_size: 8.5}
                                        account_stat_bag := DisplayLabel{text: "0" draw_text.color: theme_signal_price draw_text.text_style.font_size: 14}
                                    }
                                }
                                account_milestone_detail := BodyLabel{text: "0 explored · 0 saved · 0 in bag" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11.5}
                                account_milestone_progress := VaultProgressBar{height: 8 volt_mode: 1.0}
                            }
                            BodyLabel{text: "Sign in to keep your profile close on every device." draw_text.color: theme_steel draw_text.text_style.font_size: 14}
                            account_auth_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                account_auth_title := DisplayLabel{text: "Welcome back" draw_text.color: theme_paper draw_text.text_style.font_size: 20}
                                account_display_name_input := GlassTextInput{width: Fill height: 48 empty_text: "Your name"}
                                account_email_input := GlassTextInput{width: Fill height: 48 empty_text: "Email address"}
                                account_password_input := GlassTextInput{width: Fill height: 48 empty_text: "Password" is_password: true}
                                account_auth_status := BodyLabel{text: "Your FSOCIETY website login works here too." draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                View{
                                    width: Fill
                                    height: 50
                                    flow: Right
                                    spacing: 8
                                    account_submit_button := PrimaryButton{text: "SIGN IN" width: Fill height: 48}
                                    account_mode_button := GhostButton{text: "CREATE ACCOUNT" width: Fill height: 48}
                                }
                            }
                            account_signed_in_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                account_signed_in_label := DisplayLabel{text: "Signed in" draw_text.color: theme_paper draw_text.text_style.font_size: 18}
                                MonoLabel{text: "SHIPPING DETAILS" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                                account_phone_input := GlassTextInput{width: Fill height: 48 empty_text: "Phone number"}
                                account_address_1_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 1"}
                                account_address_2_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 2 (optional)"}
                                account_city_input := GlassTextInput{width: Fill height: 48 empty_text: "City"}
                                account_region_input := GlassTextInput{width: Fill height: 48 empty_text: "State or region"}
                                account_postal_input := GlassTextInput{width: Fill height: 48 empty_text: "Postal code"}
                                account_country_input := GlassTextInput{width: Fill height: 48 empty_text: "Country"}
                                account_profile_status := BodyLabel{text: "Save your shipping details to your account." draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                View{
                                    width: Fill
                                    height: 50
                                    flow: Right
                                    spacing: 8
                                    account_save_profile_button := PrimaryButton{text: "SAVE ADDRESS" width: Fill height: 48}
                                    account_sign_out_button := GhostButton{text: "SIGN OUT" width: Fill height: 48}
                                }
                            }
                            account_open_settings_button := GlassActionButton{
                                width: Fill
                                height: 46
                                spacing: 8
                                text: "APP PREFERENCES, CACHE & PRIVACY"
                                icon_walk: Walk{width: 16.0 height: Fit}
                                draw_bg.border_radius: 23.0
                                draw_icon +: {
                                    svg: crate_resource("self:resources/icon-settings.svg")
                                    color: theme_paper
                                }
                            }
                        }

                        settings_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 28 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            MonoLabel{text: "SYSTEM / PREFERENCES" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            DisplayLabel{text: "Settings" draw_text.color: theme_paper draw_text.text_style.font_size: 28}
                            BodyLabel{
                                text: "Customize shopping defaults, motion, mascots, glass style, storage cache, and legal details."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 13
                            }

                            SettingGroupCard{
                                MonoLabel{text: "STOREFRONT & SHOPPING" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                BodyLabel{text: "Default catalogue sort" draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 6
                                    settings_sort_newest := SettingChip{text: "NEWEST" width: Fill}
                                    settings_sort_price_asc := SettingChip{text: "LOW → HIGH" width: Fill}
                                    settings_sort_price_desc := SettingChip{text: "HIGH → LOW" width: Fill}
                                }
                                BodyLabel{text: "Preferred apparel size (auto-selected on product open)" draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 6
                                    settings_size_none := SettingChip{text: "ASK" width: Fill}
                                    settings_size_xs := SettingChip{text: "XS" width: Fill}
                                    settings_size_s := SettingChip{text: "S" width: Fill}
                                    settings_size_m := SettingChip{text: "M" width: Fill}
                                }
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 6
                                    settings_size_l := SettingChip{text: "L" width: Fill}
                                    settings_size_xl := SettingChip{text: "XL" width: Fill}
                                    settings_size_xxl := SettingChip{text: "XXL" width: Fill}
                                }
                                settings_stock_toggle := SettingChip{text: "Hide Sold-Out Pieces: OFF" width: Fill height: 44}
                                settings_badges_toggle := SettingChip{text: "Show Stock Badges: ON" width: Fill height: 44}
                                settings_restock_toggle := SettingChip{text: "Saved Stock & Restock Notes: ON" width: Fill height: 44}
                                settings_auto_bag_toggle := SettingChip{text: "Jump to Bag on Add: OFF" width: Fill height: 44}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "HOME, MASCOTS & MOTION" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                settings_rotation_toggle := SettingChip{text: "Home Category Rotation: EACH LAUNCH" width: Fill height: 44}
                                settings_recent_toggle := SettingChip{text: "Show Recently Viewed Shelf: ON" width: Fill height: 44}
                                settings_mascots_toggle := SettingChip{text: "Interactive Live Mascots (HOPE, Kaiyo & Reality): ON" width: Fill height: 44}
                                settings_fireflies_toggle := SettingChip{text: "Ambient Fireflies & Glow: ON" width: Fill height: 44}
                                settings_motion_toggle := SettingChip{text: "Reduced Motion & Scramble: OFF" width: Fill height: 44}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "ACCOUNT & SHARING" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                settings_greeting_toggle := SettingChip{text: "Time-of-Day Greeting: ON" width: Fill height: 44}
                                settings_milestones_toggle := SettingChip{text: "Collector Milestones on Account: ON" width: Fill height: 44}
                                settings_share_price_toggle := SettingChip{text: "Include Price in Share Links: ON" width: Fill height: 44}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "STORAGE, CACHE & DATA" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                settings_cache_info := BodyLabel{text: "Image cache: calculating…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                settings_clear_cache_button := GlassActionButton{text: "CLEAR IMAGE CACHE" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                settings_clear_history_button := GlassActionButton{text: "CLEAR VIEWED & SEARCH HISTORY" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                View{
                                    width: Fill
                                    height: 46
                                    flow: Right
                                    spacing: 8
                                    settings_clear_bag_button := GlassActionButton{text: "CLEAR BAG" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                    settings_clear_wishlist_button := GlassActionButton{text: "CLEAR SAVED" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                }
                                settings_reset_button := GlassActionButton{text: "RESET ALL SETTINGS TO DEFAULTS" width: Fill height: 44 draw_bg.border_radius: 22.0}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "SYSTEM & LEGAL" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                settings_system_info := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                View{
                                    width: Fill
                                    height: 46
                                    flow: Right
                                    spacing: 8
                                    settings_privacy_button := GlassActionButton{text: "PRIVACY POLICY" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                    settings_terms_button := GlassActionButton{text: "TERMS OF SERVICE" width: Fill height: 44 draw_bg.border_radius: 22.0}
                                }
                            }

                            settings_status := BodyLabel{text: "" draw_text.color: theme_signal_price draw_text.text_style.font_size: 12}
                            settings_back_button := PrimaryButton{text: "BACK TO ACCOUNT" width: Fill height: 48}
                        }

                        legal_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            legal_eyebrow := MonoLabel{text: "LEGAL / POLICY" draw_text.color: theme_signal draw_text.text_style.font_size: 10.5}
                            legal_heading := DisplayLabel{text: "Privacy Policy" draw_text.color: theme_paper draw_text.text_style.font_size: 26}
                            legal_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 13}
                            legal_back_button := GlassActionButton{text: "BACK TO SETTINGS" width: Fill height: 48 draw_bg.border_radius: 24.0}
                        }

                        reality_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 11.0
                            MonoLabel{
                                text: "REALITY / THE CURIOUS SIDE"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10.5
                            }

                            DisplayLabel{
                                text: "Explore how people and the world actually work."
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 18
                            }
                            reality_mascot_art := View{
                                width: Fill
                                height: 296
                                new_batch: true
                                flow: Overlay
                                reality_editorial_stage := EditorialStage{
                                    accent_color: vec4(0.95, 0.42, 0.62, 1.0)
                                    secondary_color: vec4(0.28, 0.72, 0.98, 1.0)
                                }
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    padding: Inset{top: 12 left: 14 right: 14 bottom: 6}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        MonoFitLabel{text: "● REALITY · TELEMETRY" width: Fit draw_text.color: theme_signal_price draw_text.text_style.font_size: 10}
                                        Filler{}
                                        MonoFitLabel{text: "LIVE 2.5D RIG" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                    }
                                    Filler{}
                                }
                                View{
                                    width: Fill
                                    height: Fill
                                    align: Align{x: 0.5 y: 0.5}
                                    reality_mascot_image := LiveMascot{
                                        width: 280
                                        height: 280
                                        directions_src: crate_resource("self:resources/reality-directions.webp")
                                        reactions_src: crate_resource("self:resources/reality-reactions.webp")
                                        accent: vec4(0.95, 0.42, 0.62, 1.0)
                                    }
                                }
                            }

                            reality_status := BodyLabel{text: "Reality topics will appear here." draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            KicksNameplate{
                                draw_bg.color: theme_glass_well
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 2
                                    MonoFitLabel{text: "REALITY · SYSTEM MONITOR" width: Fit draw_text.color: theme_signal_price draw_text.text_style.font_size: 9.5}
                                    reality_mascot_status := BodyLabel{
                                        text: "The Reality companion is listening."
                                        width: Fill
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 12
                                    }
                                }
                                reality_boop_button := GhostButton{
                                    text: "PING ↻"
                                    width: Fit
                                    height: 38
                                    padding: Inset{left: 16 right: 16}
                                    draw_bg.border_radius: 19.0
                                }
                            }
                            reality_landing := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                MonoLabel{text: "PICK A TOPIC" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                reality_topic_button_0 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_1 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_2 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_3 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_4 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_5 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_6 := GlassActionButton{text: "" width: Fill height: 52}
                                reality_topic_button_7 := GlassActionButton{text: "" width: Fill height: 52}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    topics_previous_button := GlassActionButton{text: "PREVIOUS" width: Fill height: 42}
                                    topics_page_label := MonoLabel{text: "PAGE 1" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 11}
                                    topics_next_button := GlassActionButton{text: "NEXT" width: Fill height: 42}
                                }
                                all_concepts_button := GlassActionButton{text: "EXPLORE ALL CONCEPTS" width: Fill height: 46}
                            }
                            reality_concept_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                reality_topic_heading := DisplayLabel{text: "TOPIC" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                View{
                                    width: Fill
                                    height: 40
                                    flow: Right
                                    spacing: 6
                                    reality_diff_all := SettingChip{text: "ALL" width: Fill height: 38}
                                    reality_diff_beginner := SettingChip{text: "BEGINNER" width: Fill height: 38}
                                    reality_diff_intermediate := SettingChip{text: "MID" width: Fill height: 38}
                                    reality_diff_advanced := SettingChip{text: "DEEP" width: Fill height: 38}
                                }
                                concept_status := BodyLabel{text: "Loading concepts…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                concept_button_0 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_1 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_2 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_3 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_4 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_5 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_6 := GlassActionButton{text: "" width: Fill height: 68}
                                concept_button_7 := GlassActionButton{text: "" width: Fill height: 68}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    concepts_previous_button := GlassActionButton{text: "PREVIOUS" width: Fill height: 42}
                                    concepts_page_label := MonoLabel{text: "PAGE 1" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 11}
                                    concepts_next_button := GlassActionButton{text: "NEXT" width: Fill height: 42}
                                }
                                reality_back_button := GlassActionButton{text: "BACK TO REALITY" width: Fill height: 46}
                            }
                            reality_concept_detail := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                concept_detail_heading := DisplayLabel{text: "CONCEPT" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                concept_detail_text := BodyLabel{text: "Select a concept to read more." draw_text.color: theme_steel draw_text.text_style.font_size: 13}
                                concept_detail_back_button := GlassActionButton{text: "BACK TO TOPICS" width: Fill height: 46}
                            }
                        }
                    }

                    shop_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 8
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        shop_portal_status := MonoLabel{
                            text: "SHOP // LIVE CATALOGUE"
                            draw_text.color: theme_signal
                            draw_text.text_style.font_size: 11
                        }
                        View{
                            width: Fill
                            height: 44
                            flow: Right
                            spacing: 6
                            portal_sort_newest := SettingChip{text: "NEWEST" width: Fill height: 42}
                            portal_sort_low := SettingChip{text: "LOW → HIGH" width: Fill height: 42}
                            portal_sort_high := SettingChip{text: "HIGH → LOW" width: Fill height: 42}
                            portal_stock_chip := SettingChip{text: "IN STOCK" width: Fit height: 42 padding: Inset{left: 10 right: 10}}
                        }
                        shop_grid_portal := ShopGridPortal{
                            width: Fill
                            height: Fill
                        }
                    }

                    page_transition_veil := ScrimQuad{
                        visible: false
                        width: Fill
                        height: Fill
                    }

                    search_scrim := ScrimQuad{
                        visible: false
                        width: Fill
                        height: Fill
                    }

                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        padding: Inset{left: 12 right: 12 top: 6}
                        spacing: 8
                        floating_header_bar := FloatingGlassBar{
                            width: Fill
                            height: 52
                            flow: Right
                            spacing: 8
                            padding: Inset{left: 14 right: 8}
                            align: Align{y: 0.5}
                            draw_bg.border_radius: 26.0
                            Image{
                                width: 24
                                height: 24
                                src: crate_resource("self:resources/icon_64.png")
                            }
                            app_wordmark := DisplayFitLabel{
                                text: "FSOCIETY"
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 17
                            }
                            Filler{}
                            saved_button_wrap := View{
                                width: Fit
                                height: Fit
                                new_batch: true
                                saved_button := HeaderIconButton{
                                    width: Fit
                                    height: 48
                                    spacing: 5
                                    padding: Inset{left: 14 right: 14}
                                    a11y: {role: Button label: "Saved pieces"}
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-saved.svg")
                                        color: theme_paper
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        text_style +: {font_size: 12.0}
                                    }
                                }
                            }
                            bag_button_wrap := View{
                                width: Fit
                                height: Fit
                                new_batch: true
                                bag_button := HeaderIconButton{
                                    width: Fit
                                    height: 48
                                    spacing: 5
                                    padding: Inset{left: 14 right: 14}
                                    a11y: {role: Button label: "Shopping bag"}
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-bag.svg")
                                        color: theme_paper
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        text_style +: {font_size: 12.0}
                                    }
                                }
                            }
                        }

                        search_panel := View{
                            visible: false
                            width: Fill
                            height: Fit
                            new_batch: true
                            flow: Down
                            spacing: 6
                            FloatingGlassBar{
                                width: Fill
                                height: 54
                                flow: Right
                                spacing: 8
                                align: Align{y: 0.5}
                                padding: Inset{left: 6 right: 6 top: 5 bottom: 5}
                                draw_bg.border_radius: 27.0
                                search_input := TextInputFlat{
                                    width: Fill
                                    height: 42
                                    margin: 0
                                    padding: Inset{left: 14 right: 14 top: 0 bottom: 0}
                                    label_align: Align{y: 0.5}
                                    empty_text: "Search FSOCIETY pieces…"
                                    return_key_type: Search
                                    draw_bg +: {
                                        color: theme_glass_well
                                        color_hover: theme_panel_raised
                                        color_focus: theme_panel
                                        color_down: theme_panel
                                        color_empty: theme_glass_well
                                        border_color: theme_glass_border_soft
                                        border_color_focus: theme_signal
                                        border_radius: 10.5
                                        border_size: 1.0
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        color_hover: theme_paper
                                        color_focus: theme_paper
                                        color_down: theme_paper
                                        color_empty: theme_steel
                                        color_empty_hover: theme_steel
                                        color_empty_focus: theme_steel
                                        text_style +: {font_size: 13.0}
                                    }
                                }
                                search_submit_button := PrimaryButton{
                                    width: 42
                                    height: 42
                                    spacing: 0.
                                    text: ""
                                    padding: Inset{left: 0 right: 0}
                                    icon_walk: Walk{width: 17.0 height: Fit}
                                    draw_bg.border_radius: 21.0
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-search.svg")
                                        color: theme_paper
                                    }
                                }
                                search_close_button := CloseIconButton{
                                    width: 42
                                    height: 42
                                    draw_bg.border_radius: 21.0
                                    draw_icon.color: theme_paper
                                }
                            }
                            search_recent_bar := FloatingGlassBar{
                                visible: false
                                width: Fill
                                height: 42
                                flow: Right
                                spacing: 6
                                align: Align{y: 0.5}
                                padding: Inset{left: 8 right: 6 top: 4 bottom: 4}
                                draw_bg.border_radius: 21.0
                                search_recent_wrap_0 := View{width: Fit height: Fit new_batch: true search_recent_0 := SettingChip{text: "" width: Fit height: 32 padding: Inset{left: 10 right: 10} draw_bg.border_radius: 16.0}}
                                search_recent_wrap_1 := View{width: Fit height: Fit new_batch: true search_recent_1 := SettingChip{text: "" width: Fit height: 32 padding: Inset{left: 10 right: 10} draw_bg.border_radius: 16.0}}
                                search_recent_wrap_2 := View{width: Fit height: Fit new_batch: true search_recent_2 := SettingChip{text: "" width: Fit height: 32 padding: Inset{left: 10 right: 10} draw_bg.border_radius: 16.0}}
                                search_recent_wrap_3 := View{width: Fit height: Fit new_batch: true search_recent_3 := SettingChip{text: "" width: Fit height: 32 padding: Inset{left: 10 right: 10} draw_bg.border_radius: 16.0}}
                                search_recent_wrap_4 := View{width: Fit height: Fit new_batch: true search_recent_4 := SettingChip{text: "" width: Fit height: 32 padding: Inset{left: 10 right: 10} draw_bg.border_radius: 16.0}}
                                Filler{}
                                search_recent_clear := CloseIconButton{width: 30 height: 30 draw_bg.border_radius: 15.0}
                            }
                            search_trending_bar := FloatingGlassBar{
                                width: Fill
                                height: 42
                                flow: Right
                                spacing: 6
                                align: Align{y: 0.5}
                                padding: Inset{left: 10 right: 8 top: 4 bottom: 4}
                                draw_bg.border_radius: 21.0
                                MonoFitLabel{text: "DISCOVER" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 9}
                                search_trending_0 := SettingChip{text: "DRESS" width: Fill height: 32 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 16.0 draw_text.text_style.font_size: 10.5}
                                search_trending_1 := SettingChip{text: "FOOTWEAR" width: Fill height: 32 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 16.0 draw_text.text_style.font_size: 10.5}
                                search_trending_2 := SettingChip{text: "OUTERWEAR" width: Fill height: 32 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 16.0 draw_text.text_style.font_size: 10.5}
                                search_trending_3 := SettingChip{text: "NEW" width: Fill height: 32 padding: Inset{left: 8 right: 8} draw_bg.border_radius: 16.0 draw_text.text_style.font_size: 10.5}
                            }
                        }
                    }

                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        align: Align{y: 1.0}
                        padding: Inset{left: 16 right: 16 bottom: 12}
                        spacing: 10

                        product_sticky_buy_bar := View{
                            visible: false
                            width: Fill
                            height: Fit
                            new_batch: true
                            FloatingGlassBar{
                                width: Fill
                                height: 58
                                flow: Right
                                spacing: 12
                                align: Align{y: 0.5}
                                padding: Inset{left: 18 right: 8 top: 6 bottom: 6}
                                draw_bg.border_radius: 29.0
                                product_sticky_price := DisplayLabel{text: "LIVE PRICE · —" draw_text.color: theme_signal_price draw_text.text_style.font_size: 15}
                                product_sticky_add_button := PrimaryButton{text: "ADD TO BAG" width: 156 height: 46}
                            }
                        }

                        floating_navbar_dock := View{
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 10
                            align: Align{y: 0.5}

                            floating_navbar_bar := FloatingDock{
                                width: Fill
                                height: 62
                                icon_home +: {
                                    svg: crate_resource("self:resources/icon-home.svg")
                                }
                                icon_shop +: {
                                    svg: crate_resource("self:resources/icon-shop.svg")
                                }
                                icon_shoes +: {
                                    svg: crate_resource("self:resources/icon-shoes.svg")
                                }
                                icon_reality +: {
                                    svg: crate_resource("self:resources/icon-reality.svg")
                                }
                                icon_account +: {
                                    svg: crate_resource("self:resources/icon-account.svg")
                                }
                            }

                            search_button_wrap := View{
                                width: 62
                                height: 62
                                new_batch: true
                                search_button := SearchGlassBubble{
                                    width: 62
                                    height: 62
                                    draw_bg.border_radius: 31.0
                                    a11y: {role: Button label: "Search catalogue"}
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-search.svg")
                                        color: theme_glass_tab_icon_active
                                    }
                                }
                            }
                        }
                    }

                    product_flight_overlay := View{
                        visible: false
                        width: Fill
                        height: Fill
                        new_batch: true
                        flow: Overlay
                        RoundedView{
                            width: 180
                            height: 240
                            align: Align{x: 0.5 y: 0.5}
                            padding: Inset{left: 6 right: 6 top: 6 bottom: 6}
                            show_bg: true
                            draw_bg.color: theme_kicks_studio
                            draw_bg.border_radius: 14.0
                            product_flight_image := Image{
                                width: Fill
                                height: Fill
                                fit: ImageFit.Smallest
                                downscale_to_drawn_size: true
                            }
                        }
                    }

                    bottom_sheet_overlay := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Overlay
                        sheet_scrim := ScrimQuad{
                            width: Fill
                            height: Fill
                        }
                        View{
                            width: Fill
                            height: Fill
                            flow: Down
                            align: Align{y: 1.0}
                            sheet_container := View{
                                width: Fill
                                height: 340
                                new_batch: true
                                flow: Overlay
                                SheetSurface{
                                    width: Fill
                                    height: Fill
                                }
                                View{
                                    width: Fill
                                    height: Fill
                                    flow: Down
                                    spacing: 10
                                    padding: Inset{left: 20 right: 20 top: 26 bottom: 24}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        align: Align{y: 0.5}
                                        sheet_title := DisplayLabel{
                                            text: "DETAILS"
                                            width: Fill
                                            draw_text.color: theme_paper
                                            draw_text.text_style.font_size: 18
                                        }
                                        sheet_close_button := CloseIconButton{
                                            width: 48
                                            height: 48
                                            draw_bg.border_radius: 24.0
                                            a11y: {role: Button label: "Close sheet"}
                                            draw_icon.color: theme_paper
                                        }
                                    }
                                    sheet_meta := MonoLabel{
                                        text: ""
                                        draw_text.color: theme_signal
                                        draw_text.text_style.font_size: 11
                                    }
                                    sheet_body := BodyLabel{
                                        text: ""
                                        draw_text.color: theme_steel
                                        draw_text.text_style.font_size: 14
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawFireflies {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
    #[live]
    shimmer: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct FireflyFieldWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[live]
    shimmer: f32,
    #[redraw]
    #[live]
    draw_bg: DrawFireflies,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
    #[rust]
    active: bool,
}

impl FireflyFieldWidget {
    fn set_active(&mut self, cx: &mut Cx, active: bool) {
        if self.active == active {
            return;
        }
        self.active = active;
        self.next_frame = if active {
            cx.new_next_frame()
        } else {
            NextFrame::default()
        };
    }
}

impl Widget for FireflyFieldWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 0.0 && rect.size.y > 0.0
            };
            if self.active && visible {
                self.draw_bg.time = next.time as f32;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            } else {
                self.next_frame = NextFrame::default();
            }
        }
        if self.active && matches!(event, Event::Scroll(_)) && self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.shimmer = self.shimmer;
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

pub(crate) fn set_fireflies_active(cx: &mut Cx, widget: &WidgetRef, active: bool) {
    if let Some(mut field) = widget.borrow_mut::<FireflyFieldWidget>() {
        field.set_active(cx, active);
    }
}

pub(crate) fn register_script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    crate::mascot::script_mod(vm);
    crate::kicks_fx::script_mod(vm);
    crate::kicks_3d::script_mod(vm);
    crate::dock::script_mod(vm);
    crate::transitions::script_mod(vm);
    crate::shop_portal::script_mod(vm);
    script_mod(vm)
}
