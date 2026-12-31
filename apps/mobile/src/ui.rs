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
    use mod.widgets.FloatingDock
    use mod.widgets.ScrimQuad
    use mod.widgets.SheetSurface
    use mod.widgets.ShopGridPortal
    use mod.widgets.CategoryStripPortal
    use mod.widgets.BagPortal
    use mod.widgets.WishlistPortal
    use mod.widgets.ShoesGridPortal
    use mod.widgets.RealityTopicsPortal
    use mod.widgets.RealityConceptsPortal
    use mod.widgets.MotionSwitch
    use mod.widgets.SegmentedControl
    use mod.widgets.PerfGraph
    use mod.widgets.WaterDropGlass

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
    let theme_image_surface = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
    let theme_glass_tint = #(ScriptValue::from_color(fsociety_theme::GLASS_TINT.with_alpha(0xb4)))
    let theme_glass_rim = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.to_rgba_u32()))
    let theme_glass_rim_border = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x52)))
    let theme_glass_border_none = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x00)))
    let theme_glass_border_soft = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x18)))
    let theme_glass_border = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x28)))
    let theme_glass_border_hover = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x48)))
    let theme_press_wash = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x16)))
    let theme_save_pill = #(ScriptValue::from_color(fsociety_theme::VOID.with_alpha(0xa6)))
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
    let theme_glass_surface = #(ScriptValue::from_color(fsociety_theme::GLASS_SURFACE.to_rgba_u32()))
    let theme_card_surface = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_glass_icon = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0xa8)))
    let theme_kicks_surface = #(ScriptValue::from_color(fsociety_theme::KICKS_SURFACE.to_rgba_u32()))
    let theme_kicks_raised = #(ScriptValue::from_color(fsociety_theme::KICKS_RAISED.to_rgba_u32()))
    let theme_kicks_well = #(ScriptValue::from_color(fsociety_theme::KICKS_VOID.with_alpha(0xc8)))
    let theme_kicks_studio = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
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
    // Uses Makepad's built-in theme fonts (matching shop_portal.rs and list_portals.rs)
    // for guaranteed Android baseline, ascender/descender, and weight rendering.
    let BodyLabel = Label{width: Fill draw_text +: {color: theme_steel text_style: theme.font_regular{font_size: 14.0}}}
    let FitLabel = Label{width: Fit draw_text +: {color: theme_steel text_style: theme.font_regular{font_size: 14.0}}}
    let DisplayLabel = Label{width: Fill draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 22.0}}}
    let DisplayFitLabel = Label{width: Fit draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 16.0}}}
    let MonoLabel = Label{width: Fill draw_text +: {color: theme_paper text_style: theme.font_code{font_size: 11.0}}}
    let MonoFitLabel = Label{width: Fit draw_text +: {color: theme_paper text_style: theme.font_code{font_size: 11.0}}}

    // Opaque chrome bar used for header/search surfaces. Analytic SDF Liquid
    // Glass (alpha see-through centre, no backdrop capture) is applied via
    // `WaterDropGlass` on the dock shell, search bubble, and sticky buy bar.
    let OpaqueChromeBar = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            color: theme_panel
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
        }
    }

    let GlassCardView = RoundedView{
        show_bg: true
        draw_bg +: {
            color: theme_panel
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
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
            border_radius: 12.0
            border_size: 0.5
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_focus: theme_paper
            color_down: theme_paper
            color_empty: theme_steel
            color_empty_hover: theme_steel
            color_empty_focus: theme_steel
            text_style +: {font_size: 14.0}
        }
    }

    let LiquidGlassButton = Button{
        height: 48
        draw_bg +: {
            color: theme_panel_raised
            color_hover: theme_panel_hover
            color_down: theme_panel_subtle
            color_focus: theme_panel_hover
            color_disabled: theme_panel_subtle
            border_color: theme_glass_border_soft
            border_color_hover: theme_glass_border_hover
            border_color_down: theme_glass_border_soft
            border_color_focus: theme_signal
            border_color_disabled: theme_glass_border_soft
            border_size: 0.5
            border_radius: 10.0
            glass_rim_strength: uniform(0.08)
            glass_dome_strength: uniform(0.02)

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

                sdf.fill_keep(fill)
                if self.border_size > 0.0 && stroke.a > 0.001 {
                    sdf.stroke(stroke, self.border_size)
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
            text_style +: {font_size: 14.0}
        }
    }

    let PrimaryButton = LiquidGlassButton{
        height: 50
        padding: Inset{left: 16 right: 16}
        draw_bg +: {
            color: theme_glass_primary
            color_hover: theme_glass_primary_hover
            color_down: theme_glass_primary_down
            color_disabled: theme_panel_raised
            border_color: theme_glass_border_none
            border_color_hover: theme_glass_border_none
            border_color_down: theme_glass_border_none
            border_color_disabled: theme_glass_border_soft
            border_radius: 10.0
            glass_rim_strength: 0.10
            glass_dome_strength: 0.02
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_down: theme_paper
            color_disabled: theme_steel
            text_style: theme.font_bold{font_size: 14.0}
        }
    }

    let GhostButton = LiquidGlassButton{
        height: 48
        padding: Inset{left: 14 right: 14}
        draw_bg +: {
            color: theme_panel_raised
            color_hover: theme_panel_hover
            color_down: theme_panel_subtle
            border_color: theme_glass_border_soft
            border_color_hover: theme_glass_border_hover
            border_color_down: theme_glass_border_soft
            border_radius: 10.0
            glass_rim_strength: 0.06
            glass_dome_strength: 0.02
        }
        draw_text +: {
            color: theme_paper
            color_hover: theme_paper
            color_down: theme_paper
            color_disabled: theme_steel
            text_style: theme.font_bold{font_size: 13.0}
        }
    }

    let GlassActionButton = GhostButton{
        height: 48
        padding: Inset{left: 14 right: 14}
        draw_bg +: {
            border_radius: 10.0
        }
        draw_text +: {
            color: theme_paper
            text_style: theme.font_bold{font_size: 13.0}
        }
    }

    let SettingSeparator = View{
        width: Fill
        height: 1
        padding: Inset{left: 16 right: 0}
        View{
            width: Fill
            height: 0.5
            show_bg: true
            draw_bg.color: theme_glass_border_soft
        }
    }

    let CatalogueCard = RoundedView{
        width: Fill
        height: 318
        new_batch: true
        show_bg: true
        flow: Overlay
        draw_bg +: {
            color: theme_card_surface
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
        }
        View{
            width: Fill
            height: Fill
            flow: Down
            spacing: 6
            RoundedView{
                width: Fill
                height: 232
                align: Align{x: 0.5 y: 0.5}
                show_bg: true
                draw_bg.color: theme_image_surface
                draw_bg.border_radius: 8.0
                catalogue_image := Image{
                    width: Fill
                    height: Fill
                    fit: ImageFit.CropToFill
                    downscale_to_drawn_size: true
                }
            }
            View{
                width: Fill
                height: Fill
                flow: Down
                spacing: 2
                padding: Inset{left: 10 right: 10 top: 2 bottom: 8}
                catalogue_name := DisplayLabel{text: "" height: 34 draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                catalogue_price := MonoLabel{text: "" height: 18 draw_text.color: theme_signal_price draw_text.text_style.font_size: 13.0}
                View{
                    width: Fill
                    height: 16
                    flow: Overlay
                    catalogue_badge := UrgencyBadge{visible: false width: Fill height: Fill}
                    View{
                        width: Fill
                        height: Fill
                        align: Align{y: 0.5}
                        catalogue_meta := MonoLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                    }
                }
            }
        }
        catalogue_open := Button{
            text: ""
            width: Fill
            height: Fill
            a11y: {role: Button label: "View product details"}
            draw_bg +: {
                color: theme_glass_tab_idle
                color_hover: theme_press_wash
                color_down: theme_press_wash
                border_color: theme_glass_border_none
                border_color_hover: theme_glass_border_none
                border_color_down: theme_glass_border_none
                border_size: 0.0
                border_radius: 12.0
            }
        }
        View{
            width: Fill
            height: Fill
            align: Align{x: 1.0 y: 0.0}
            padding: Inset{top: 4 right: 4}
            catalogue_save := Button{
                text: ""
                width: 48
                height: 48
                spacing: 0.
                padding: Inset{left: 0 right: 0}
                icon_walk: Walk{width: 17.0 height: Fit}
                a11y: {role: Button label: "Save or remove from wishlist"}
                draw_bg +: {
                    color: theme_save_pill
                    color_hover: theme_save_pill
                    color_down: theme_glass_chip_active
                    border_color: theme_glass_border_soft
                    border_size: 0.5
                    border_radius: 24.0
                }
                draw_icon +: {
                    svg: crate_resource("self:resources/icon-saved.svg")
                    color: theme_paper
                }
                animator +: {
                    open: {
                        default: @off
                        off: AnimatorState{
                            ease: OutQuad
                            from: {all: Forward {duration: 0.14}}
                            apply: {
                                draw_bg: {color: theme_save_pill border_color: theme_glass_border_soft}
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
        }
    }

    let KicksGlassPanel = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_kicks_steel_border
            border_size: 0.5
            border_radius: 14.0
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
            border_size: 0.5
            border_radius: 26.0
        }
    }

    let KicksGlassButton = LiquidGlassButton{
        height: 48
        draw_bg +: {
            color: theme_kicks_raised
            color_hover: theme_kicks_volt_dim
            color_down: theme_kicks_well
            border_color: theme_kicks_steel_border
            border_color_hover: theme_kicks_volt
            border_radius: 10.0
            glass_rim_strength: 0.08
            glass_dome_strength: 0.02
        }
        draw_text +: {
            color: theme_kicks_volt
            color_hover: theme_paper
            text_style: theme.font_bold{font_size: 12.0}
        }
    }

    let KicksGlassChip = GhostButton{
        height: 48
        padding: Inset{left: 12 right: 12}
        draw_bg +: {
            color: theme_kicks_well
            border_color: theme_glass_border_soft
            border_radius: 10.0
            glass_rim_strength: 0.06
            glass_dome_strength: 0.02
        }
        draw_text +: {
            color: theme_paper
            text_style +: {font_size: 12.0}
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
            border_size: 0.75
            border_radius: 16.0
        }
        RoundedView{
            width: Fill
            height: 158
            align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
            show_bg: true
            draw_bg +: {
                color: theme_kicks_studio
                border_radius: 8.0
            }
            drop_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.CropToFill
                downscale_to_drawn_size: true
            }
        }
        drop_name := DisplayLabel{text: "" height: 36 draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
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
                    drop_stock := MonoFitLabel{text: "" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 11.0}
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
            border_size: 0.75
            border_radius: 16.0
        }
        RoundedView{
            width: Fill
            height: 186
            align: Align{x: 0.5 y: 0.5}
            padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
            show_bg: true
            draw_bg +: {
                color: theme_kicks_studio
                border_radius: 8.0
            }
            kicks_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.CropToFill
                downscale_to_drawn_size: true
            }
        }
        kicks_name := DisplayLabel{text: "" height: 36 draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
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
                    kicks_meta := MonoFitLabel{text: "" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 11.0}
                }
            }
        }
    }

    let HomeStripPosterCard = RoundedView{
        width: 152
        height: 204
        align: Align{x: 0.5 y: 0.5}
        show_bg: true
        draw_bg +: {
            color: theme_image_surface
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
        }
        strip_image := Image{
            width: Fill
            height: Fill
            fit: ImageFit.CropToFill
            downscale_to_drawn_size: true
        }
    }

    let ChipButton = GhostButton{
        height: 48
        draw_bg +: {border_radius: 10.0}
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_panel_raised border_color: theme_glass_border_soft}
                        draw_text: {color: theme_paper}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.14}}
                    apply: {
                        draw_bg: {color: theme_glass_chip_active border_color: theme_signal}
                        draw_text: {color: theme_paper}
                    }
                }
            }
        }
    }

    let SettingChip = ChipButton{
        height: 48
        padding: Inset{left: 12 right: 12}
        draw_text +: {
            text_style +: {font_size: 12.0}
        }
    }

    let SettingGroupCard = RoundedView{
        width: Fill
        height: Fit
        show_bg: true
        flow: Down
        spacing: 2
        padding: Inset{top: 10 bottom: 10 left: 16 right: 16}
        draw_bg +: {
            color: theme_panel
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
        }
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
        width: 48
        height: 48
        spacing: 0.
        text: ""
        padding: Inset{left: 0 right: 0}
        a11y: {role: Button label: "Close"}
        icon_walk: Walk{width: 14.0 height: Fit}
        draw_bg +: {
            color: theme_glass_icon
            border_color: theme_glass_border_soft
            border_radius: 24.0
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
                let r = min(12.0, min(w, h) * 0.10)
                sdf.box_all(0.5, 0.5, max(w - 1.0, 1.0), max(h - 1.0, 1.0), r, r, r, r)

                let bone_img = smoothstep(0.0, 0.01, uv.x)
                    * (1.0 - smoothstep(0.99, 1.0, uv.x))
                    * smoothstep(0.0, 0.01, uv.y)
                    * (1.0 - smoothstep(0.73, 0.74, uv.y))
                let bone_title = smoothstep(0.05, 0.06, uv.x)
                    * (1.0 - smoothstep(0.84, 0.86, uv.x))
                    * smoothstep(0.78, 0.79, uv.y)
                    * (1.0 - smoothstep(0.84, 0.85, uv.y))
                let bone_price = smoothstep(0.05, 0.06, uv.x)
                    * (1.0 - smoothstep(0.46, 0.48, uv.x))
                    * smoothstep(0.88, 0.89, uv.y)
                    * (1.0 - smoothstep(0.94, 0.95, uv.y))
                let bones = clamp(bone_img + bone_title + bone_price, 0.0, 1.0)

                let diag = uv.x * 0.72 + uv.y * 0.28
                let sweep = fract(self.time * 0.7143) * 1.6 - 0.3
                let sheen = (1.0 - smoothstep(0.0, 0.20, abs(diag - sweep))) * 0.10
                let card_bg = vec3(0.090, 0.094, 0.110)
                    + vec3(sheen * 0.20, sheen * 0.20, sheen * 0.26)
                let bone_col = vec3(0.145, 0.152, 0.178)
                    + vec3(sheen, sheen, sheen * 1.12)
                let skel_col = mix(card_bg, bone_col, bones)
                let skel_clamped = clamp(skel_col, vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0))
                sdf.fill_keep(vec4(skel_clamped, 1.0))
                sdf.stroke(vec4(0.96, 0.96, 0.97, 0.08), 0.5)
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
                                draw_text.text_style.font_size: 11.0
                            }
                            hero_title := DisplayLabel{
                                text: "HIT HARD."
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 34.0
                            }
                            hero_description := BodyLabel{
                                text: "Dresses built for the person who refuses to blend in."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14.0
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
                                        MonoFitLabel{text: "● HOPE · COMPANION" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                        Filler{}
                                        MonoFitLabel{text: "LIVE 2.5D RIG" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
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
                                    MonoFitLabel{text: "HOPE · STUDIO MASCOT" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                    mascot_status := BodyLabel{
                                        text: "A little love goes a long way."
                                        width: Fill
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 12
                                    }
                                }
                                boop_button := GhostButton{
                                    text: "Boop ♥"
                                    width: Fit
                                    height: 48
                                    padding: Inset{left: 16 right: 16}
                                    draw_bg.border_radius: 10.0
                                }
                            }
                        }

                            shop_cta := PrimaryButton{
                                text: "Shop collection"
                                width: Fill
                                height: 52
                            }

                            home_firefly_container := View{
                                width: Fill
                                height: 28
                                new_batch: true
                                firefly_field := FireflyField{height: 28}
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
                                        width: Fill
                                        draw_text.color: theme_paper
                                        draw_text.text_style.font_size: 20
                                    }
                                    home_category_see_all_button := GhostButton{
                                        text: "See all →"
                                        width: Fit
                                        height: 48
                                        padding: Inset{left: 14 right: 14}
                                        draw_bg.border_radius: 10.0
                                        draw_text.text_style.font_size: 12.0
                                    }
                                }
                                home_category_subtitle := BodyLabel{
                                    text: "Swipe through today's category edit"
                                    draw_text.color: theme_steel
                                    draw_text.text_style.font_size: 12.0
                                }
                                home_category_strip_scroll := View{
                                    width: Fill
                                    height: 212
                                    new_batch: true
                                    flow: Right
                                    spacing: 12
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
                                    height: 212
                                    new_batch: true
                                    flow: Right
                                    spacing: 12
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
                                draw_text.text_style.font_size: 11.0
                            }
                            DisplayLabel{
                                text: "New arrivals"
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 22.0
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
                                        MonoFitLabel{text: "FLAGSHIP DROP" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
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
                                                featured_product_stock := MonoFitLabel{text: "In Stock" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                            }
                                        }
                                    }
                                    RoundedView{
                                        width: Fill
                                        height: 256
                                        align: Align{x: 0.5 y: 0.5}
                                        show_bg: true
                                        draw_bg +: {
                                            color: theme_image_surface
                                            border_radius: 8.0
                                        }
                                        featured_product_image := Image{
                                            width: Fill
                                            height: Fill
                                            fit: ImageFit.CropToFill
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
                                            featured_product_name := DisplayLabel{text: "Featured Piece" draw_text.color: theme_paper draw_text.text_style.font_size: 16.0}
                                            featured_product_sub := BodyLabel{text: "FSOCIETY edition" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        }
                                        View{
                                            width: Fit
                                            height: Fit
                                            flow: Down
                                            align: Align{x: 1.0}
                                            spacing: 2
                                            featured_product_price := MonoFitLabel{text: "" width: Fit draw_text.color: theme_signal_price draw_text.text_style.font_size: 16.0}
                                            MonoFitLabel{text: "Inspect →" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        }
                                    }
                                    featured_open_button := GlassActionButton{text: "View piece" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                }
                            }
                            home_dress_edit := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 12
                                MonoLabel{text: "FRESH PICKS" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                DisplayLabel{text: "Pieces worth a second look" draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                                home_dress_status := BodyLabel{text: "Finding your next favorite…" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            home_dress_loading_skeleton := View{
                                width: Fill
                                height: 318
                                new_batch: true
                                flow: Right
                                spacing: 12
                                home_dress_skeleton_0 := FireflyField{width: Fill height: 318 shimmer: 1.0}
                                home_dress_skeleton_1 := FireflyField{width: Fill height: 318 shimmer: 1.0}
                            }
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 12
                                    home_dress_card_0 := CatalogueCard{}
                                    home_dress_card_1 := CatalogueCard{}
                                }
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 12
                                    home_dress_card_2 := CatalogueCard{}
                                    home_dress_card_3 := CatalogueCard{}
                                }
                            }
                        }
                        }


                        product_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            product_image_frame := View{
                                width: Fill
                                height: 480
                                new_batch: true
                                flow: Overlay
                                product_stage_bg := ProductStage{}
                                product_page_image := Image{
                                    width: Fill
                                    height: Fill
                                    margin: Inset{left: 1 right: 1 top: 1 bottom: 1}
                                    fit: ImageFit.CropToFill
                                    downscale_to_drawn_size: true
                                }
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    align: Align{y: 0.5}
                                    padding: Inset{left: 12 right: 12 top: 12}
                                    RoundedView{
                                        width: Fit
                                        height: 24
                                        padding: Inset{left: 8 right: 8}
                                        align: Align{y: 0.5}
                                        show_bg: true
                                        draw_bg.color: theme_void
                                        draw_bg.border_radius: 6.0
                                        product_edition_badge := MonoFitLabel{text: "CURATED PIECE" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                    }
                                    Filler{}
                                    RoundedView{
                                        width: Fit
                                        height: 24
                                        padding: Inset{left: 8 right: 8}
                                        align: Align{y: 0.5}
                                        show_bg: true
                                        draw_bg.color: theme_void
                                        draw_bg.border_radius: 6.0
                                        product_gallery_badge := MonoFitLabel{text: "1 / 1" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                    }
                                }
                            }
                            View{
                                width: Fill
                                height: 86
                                flow: Right
                                spacing: 8
                                product_thumb_frame_0 := View{width: 64 height: 86 flow: Overlay product_thumb_ring_0 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 2 right: 2 top: 2 bottom: 2} align: Align{x: 0.5 y: 0.5} show_bg: true draw_bg.color: theme_panel_subtle draw_bg.border_radius: 6.0 product_thumb_0 := Image{width: Fill height: Fill fit: ImageFit.CropToFill downscale_to_drawn_size: true}}}
                                product_thumb_frame_1 := View{width: 64 height: 86 flow: Overlay product_thumb_ring_1 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 2 right: 2 top: 2 bottom: 2} align: Align{x: 0.5 y: 0.5} show_bg: true draw_bg.color: theme_panel_subtle draw_bg.border_radius: 6.0 product_thumb_1 := Image{width: Fill height: Fill fit: ImageFit.CropToFill downscale_to_drawn_size: true}}}
                                product_thumb_frame_2 := View{width: 64 height: 86 flow: Overlay product_thumb_ring_2 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 2 right: 2 top: 2 bottom: 2} align: Align{x: 0.5 y: 0.5} show_bg: true draw_bg.color: theme_panel_subtle draw_bg.border_radius: 6.0 product_thumb_2 := Image{width: Fill height: Fill fit: ImageFit.CropToFill downscale_to_drawn_size: true}}}
                                product_thumb_frame_3 := View{width: 64 height: 86 flow: Overlay product_thumb_ring_3 := ProductThumbRing{} RoundedView{width: Fill height: Fill margin: Inset{left: 2 right: 2 top: 2 bottom: 2} align: Align{x: 0.5 y: 0.5} show_bg: true draw_bg.color: theme_panel_subtle draw_bg.border_radius: 6.0 product_thumb_3 := Image{width: Fill height: Fill fit: ImageFit.CropToFill downscale_to_drawn_size: true}}}
                            }
                            product_image_indicator := MonoLabel{
                                text: "Image 1 / 1"
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 11.0
                            }
                            product_category_label := MonoLabel{text: "FSOCIETY COLLECTION" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                            product_name_label := DisplayLabel{
                                text: "Select a piece from the catalogue"
                                width: Fill
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 22.0
                            }
                            GlassCardView{
                                width: Fill
                                height: 72
                                flow: Right
                                spacing: 10
                                padding: Inset{left: 16 right: 10 top: 12 bottom: 12}
                                align: Align{y: 0.5}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 12.0
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 2
                                    MonoLabel{text: "PRICE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_price_label := MonoLabel{text: "—" draw_text.color: theme_paper draw_text.text_style.font_size: 20.0}
                                }
                                product_save_button := GlassActionButton{text: "Save" width: 72 height: 48}
                                product_share_button := GlassActionButton{text: "Share" width: 72 height: 48}
                            }
                            product_spec_strip := View{
                                width: Fill
                                height: 52
                                flow: Right
                                spacing: 8
                                GlassCardView{
                                    width: Fill
                                    height: 52
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 12 right: 12 top: 8 bottom: 8}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "EDITION" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_spec_edition := MonoLabel{text: "STUDIO RUN" draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: 52
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 12 right: 12 top: 8 bottom: 8}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "STATUS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_spec_dispatch := MonoLabel{text: "LIVE STOCK" draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: 52
                                    flow: Down
                                    spacing: 2
                                    padding: Inset{left: 12 right: 12 top: 8 bottom: 8}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "VERIFY" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_spec_verify := MonoLabel{text: "AUTHENTIC" draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                }
                            }
                            product_description_label := BodyLabel{
                                text: ""
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14.0
                            }
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 8
                                align: Align{y: 0.5}
                                product_stock_dot := ScrimQuad{
                                    width: 6
                                    height: 6
                                }
                                product_stock_label := BodyLabel{text: "Checking availability…" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                product_quantity_label := MonoFitLabel{text: "QTY" width: Fit draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                product_quantity_minus := GlassActionButton{text: "-" width: 48 height: 48 padding: Inset{left: 0 right: 0}}
                                product_quantity_value := MonoFitLabel{text: "1" width: 24 draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
                                product_quantity_plus := GlassActionButton{text: "+" width: 48 height: 48 padding: Inset{left: 0 right: 0}}
                            }
                            product_size_heading := MonoLabel{text: "SIZE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                            product_size_row := View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 6
                                product_size_xs := ChipButton{text: "XS" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                                product_size_s := ChipButton{text: "S" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                                product_size_m := ChipButton{text: "M" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                                product_size_l := ChipButton{text: "L" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                                product_size_xl := ChipButton{text: "XL" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                                product_size_xxl := ChipButton{text: "XXL" width: Fill height: 48 padding: Inset{left: 2 right: 2}}
                            }
                            product_size_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            product_fit_toggle := GlassActionButton{text: "Sizing & fit guide +" width: Fill height: 48}
                            product_fit_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                product_fit_matrix := MonoLabel{text: "" draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                product_fit_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            }
                            product_auth_toggle := GlassActionButton{text: "Authenticity & dispatch +" width: Fill height: 48}
                            product_auth_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                product_auth_code := MonoLabel{text: "" draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                product_auth_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            }
                            product_details_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 6
                                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                MonoLabel{text: "GARMENT DETAILS" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                product_fabric_row := View{
                                    visible: false
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    MonoFitLabel{text: "FABRIC" width: 72 draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_fabric_value := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                product_care_row := View{
                                    visible: false
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    MonoFitLabel{text: "CARE" width: 72 draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_care_value := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                product_length_row := View{
                                    visible: false
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    MonoFitLabel{text: "LENGTH" width: 72 draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_length_value := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                product_blouse_row := View{
                                    visible: false
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    MonoFitLabel{text: "BLOUSE" width: 72 draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    product_blouse_value := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                            }
                            product_delivery_card := GlassCardView{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                MonoLabel{text: "DELIVERY CHECK" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    product_pincode_input := GlassTextInput{width: Fill height: 48 empty_text: "6-digit PIN code"}
                                    product_pincode_check_button := GhostButton{text: "Check" width: 88 height: 48}
                                }
                                product_delivery_status := BodyLabel{text: "Enter a 6-digit PIN code to check delivery and COD availability." width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            }
                            product_notify_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                MonoLabel{text: "BACK IN STOCK ALERT" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    product_notify_email_input := GlassTextInput{width: Fill height: 48 empty_text: "Email address"}
                                    product_notify_button := PrimaryButton{text: "Notify me" width: 112 height: 48}
                                }
                                product_notify_status := BodyLabel{text: "Get notified when this piece returns." width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            }
                            product_action_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            View{
                                width: Fill
                                height: 50
                                flow: Right
                                spacing: 12
                                product_add_to_bag_button := PrimaryButton{
                                    text: "Add to bag"
                                    width: Fill
                                    height: 50
                                }
                                product_view_bag_button := GhostButton{
                                    text: "View bag"
                                    width: Fill
                                    height: 50
                                }
                            }
                            related_products_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 12
                                MonoLabel{text: "YOU MAY ALSO LIKE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                DisplayLabel{text: "More pieces" draw_text.color: theme_paper draw_text.text_style.font_size: 20.0}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 12
                                    related_product_card_0 := CatalogueCard{}
                                    related_product_card_1 := CatalogueCard{}
                                }
                            }
                            View{
                                width: Fill
                                height: 104
                            }
                        }



                        payment_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 24 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            MonoLabel{text: "CHECKOUT / CASH ON DELIVERY" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            payment_heading := DisplayLabel{
                                text: "Cash on delivery checkout"
                                width: Fill
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 22.0
                            }
                            checkout_form_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                BodyLabel{
                                    text: "Cash on delivery only in the app. Prepaid checkout (cards/UPI) is on the website."
                                    width: Fill
                                    draw_text.color: theme_steel
                                    draw_text.text_style.font_size: 12.0
                                }
                                checkout_auth_prompt := GlassCardView{
                                    visible: false
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 8
                                    padding: Inset{left: 14 right: 14 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    BodyLabel{text: "Sign in to place a Cash on Delivery order." width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                    checkout_sign_in_button := GhostButton{text: "Go to sign in" width: Fill height: 48}
                                }
                                MonoLabel{text: "DELIVERY DETAILS" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                MonoLabel{text: "RECIPIENT NAME" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_name_input := GlassTextInput{width: Fill height: 48 empty_text: "Recipient name"}
                                MonoLabel{text: "EMAIL ADDRESS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_email_input := GlassTextInput{width: Fill height: 48 empty_text: "Email address"}
                                MonoLabel{text: "PHONE NUMBER" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_phone_input := GlassTextInput{width: Fill height: 48 empty_text: "Phone number (10+ digits)"}
                                MonoLabel{text: "ADDRESS LINE 1" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_address_1_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 1"}
                                MonoLabel{text: "ADDRESS LINE 2 (OPTIONAL)" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_address_2_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 2 (optional)"}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 8
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 4
                                        MonoLabel{text: "CITY" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        checkout_city_input := GlassTextInput{width: Fill height: 48 empty_text: "City"}
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Down
                                        spacing: 4
                                        MonoLabel{text: "STATE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        checkout_state_input := GlassTextInput{width: Fill height: 48 empty_text: "State"}
                                    }
                                }
                                MonoLabel{text: "PIN CODE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    checkout_pincode_input := GlassTextInput{width: Fill height: 48 empty_text: "6-digit PIN code"}
                                    checkout_pincode_check_button := GhostButton{text: "Check PIN" width: 104 height: 48}
                                }
                                MonoLabel{text: "COUNTRY" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                checkout_country_input := GlassTextInput{width: Fill height: 48 empty_text: "Country (default India)"}
                                checkout_serviceability_status := BodyLabel{
                                    text: "Enter a 6-digit PIN code to check delivery and COD."
                                    width: Fill
                                    draw_text.color: theme_steel
                                    draw_text.text_style.font_size: 12.0
                                }
                                MonoLabel{text: "PROMO CODE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    checkout_promo_input := GlassTextInput{width: Fill height: 48 empty_text: "Promo code (optional)"}
                                    checkout_promo_apply_button := GhostButton{text: "Apply" width: 88 height: 48}
                                }
                                checkout_promo_status := BodyLabel{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{top: 14 bottom: 14 left: 16 right: 16}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 12.0
                                    payment_item_count := BodyLabel{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        BodyLabel{text: "Subtotal" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 13.0}
                                        payment_subtotal := MonoFitLabel{text: "—" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        BodyLabel{text: "Discount" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 13.0}
                                        checkout_discount_label := MonoFitLabel{text: "INR 0.00" width: Fit draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 13.0}
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        BodyLabel{text: "Shipping" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 13.0}
                                        checkout_shipping_label := MonoFitLabel{text: "Enter PIN" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        BodyLabel{text: "COD fee" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 13.0}
                                        checkout_cod_fee_label := MonoFitLabel{text: "Enter PIN" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                    }
                                    View{
                                        width: Fill
                                        height: 0.5
                                        show_bg: true
                                        draw_bg.color: theme_glass_border_soft
                                    }
                                    View{
                                        width: Fill
                                        height: Fit
                                        flow: Right
                                        BodyLabel{text: "Estimated total" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 15.0}
                                        checkout_total_label := MonoFitLabel{text: "—" width: Fit draw_text.color: theme_signal_price draw_text.text_style.font_size: 18.0}
                                    }
                                    BodyLabel{
                                        text: "Estimated from live API values; confirmed by server on order placement."
                                        width: Fill
                                        draw_text.color: theme_steel
                                        draw_text.text_style.font_size: 11.0
                                    }
                                }
                                checkout_status := BodyLabel{text: "" width: Fill draw_text.color: theme_signal_price draw_text.text_style.font_size: 12.0}
                                payment_start_button := PrimaryButton{text: "Place COD order" width: Fill height: 52}
                                payment_back_button := GhostButton{text: "Back to bag" width: Fill height: 48}
                            }
                            order_confirm_panel := View{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 12
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 8
                                    padding: Inset{left: 16 right: 16 top: 14 bottom: 14}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "ORDER CONFIRMATION" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 11.0}
                                    order_confirm_summary := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "ITEMS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    order_confirm_items := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{left: 16 right: 16 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "SERVER TOTALS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    order_confirm_totals := MonoLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                confirm_track_order_button := PrimaryButton{text: "Track order" width: Fill height: 50}
                                confirm_continue_shopping_button := GhostButton{text: "Continue shopping" width: Fill height: 48}
                            }
                        }

                        order_track_screen := GlassCardView{
                            visible: false
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 24 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            MonoLabel{text: "ORDERS / TRACKING" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            DisplayLabel{text: "Track an order" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                            order_track_auth_panel := GlassCardView{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                padding: Inset{left: 14 right: 14 top: 12 bottom: 12}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 10.0
                                BodyLabel{text: "Sign in to your FSOCIETY account to look up an order." width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                order_track_sign_in_button := PrimaryButton{text: "Go to sign in" width: Fill height: 48}
                            }
                            order_track_form_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                MonoLabel{text: "ORDER NUMBER" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                order_track_number_input := GlassTextInput{width: Fill height: 48 empty_text: "Order number (e.g. FS-...)"}
                                MonoLabel{text: "ORDER EMAIL" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                order_track_email_input := GlassTextInput{width: Fill height: 48 empty_text: "Order email address"}
                                order_track_submit_button := PrimaryButton{text: "Look up order" width: Fill height: 50}
                            }
                            order_track_status := BodyLabel{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            order_track_result_panel := View{
                                visible: false
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{left: 14 right: 14 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "STATUS" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 11.0}
                                    order_track_summary := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{left: 14 right: 14 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "ITEMS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    order_track_items := BodyLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                                GlassCardView{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 6
                                    padding: Inset{left: 14 right: 14 top: 12 bottom: 12}
                                    draw_bg.color: theme_panel
                                    draw_bg.border_color: theme_glass_border_soft
                                    draw_bg.border_radius: 10.0
                                    MonoLabel{text: "SERVER TOTALS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                    order_track_totals := MonoLabel{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12.0}
                                }
                            }
                            order_track_back_button := GhostButton{text: "Back to account" width: Fill height: 48}
                        }

                        account_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 16
                            padding: Inset{top: 24 bottom: 24 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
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
                                    spacing: 4
                                    MonoLabel{text: "ACCOUNT / YOUR SPACE" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                    DisplayLabel{text: "Your FSOCIETY." draw_text.color: theme_paper draw_text.text_style.font_size: 30.0}
                                }
                                account_settings_button := GlassActionButton{
                                    width: Fit
                                    height: 48
                                    spacing: 6
                                    text: "Settings"
                                    padding: Inset{left: 14 right: 16}
                                    icon_walk: Walk{width: 17.0 height: Fit}
                                    draw_bg.border_radius: 10.0
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-settings.svg")
                                        color: theme_paper
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        text_style +: {font_size: 12.0}
                                    }
                                }
                            }
                            account_greeting := BodyLabel{text: "A little space that's yours." draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 8
                                account_saved_chip := GlassActionButton{text: "Saved (0)" width: Fill height: 48 draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 12.0}
                                account_bag_chip := GlassActionButton{text: "Bag (0)" width: Fill height: 48 draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 12.0}
                            }
                            account_milestone_card := GlassCardView{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                padding: Inset{top: 12 bottom: 16 left: 16 right: 16}
                                draw_bg.color: theme_panel
                                draw_bg.border_color: theme_glass_border_soft
                                draw_bg.border_radius: 12.0
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    align: Align{y: 0.5}
                                    MonoFitLabel{text: "COLLECTOR PASS // ACCESS" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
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
                                            account_tier_pill := MonoFitLabel{text: "TIER 01 // LOOK" width: Fit draw_text.color: theme_paper draw_text.text_style.font_size: 11.0}
                                        }
                                    }
                                }
                                account_milestone_title := DisplayLabel{text: "First Look Tier · 0 pts" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 16.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 12.0
                                        MonoLabel{text: "EXPLORED" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        account_stat_explored := MonoLabel{text: "0" draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
                                    }
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 12.0
                                        MonoLabel{text: "SAVED" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        account_stat_saved := MonoLabel{text: "0" draw_text.color: theme_kicks_mint draw_text.text_style.font_size: 14.0}
                                    }
                                    GlassCardView{
                                        width: Fill
                                        height: Fill
                                        flow: Down
                                        spacing: 2
                                        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
                                        draw_bg.color: theme_glass_surface
                                        draw_bg.border_color: theme_glass_border_soft
                                        draw_bg.border_radius: 12.0
                                        MonoLabel{text: "IN BAG" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                        account_stat_bag := MonoLabel{text: "0" draw_text.color: theme_signal_price draw_text.text_style.font_size: 14.0}
                                    }
                                }
                                account_milestone_detail := BodyLabel{text: "0 explored · 0 saved · 0 in bag" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                account_milestone_progress := VaultProgressBar{height: 8 volt_mode: 1.0}
                            }
                            BodyLabel{text: "Sign in to keep your profile close on every device." draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                            account_auth_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                account_auth_title := DisplayLabel{text: "Welcome back" draw_text.color: theme_paper draw_text.text_style.font_size: 20.0}
                                MonoLabel{text: "NAME" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_display_name_input := GlassTextInput{width: Fill height: 48 empty_text: "Your name"}
                                MonoLabel{text: "EMAIL ADDRESS" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_email_input := GlassTextInput{width: Fill height: 48 empty_text: "Email address"}
                                MonoLabel{text: "PASSWORD" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_password_input := GlassTextInput{width: Fill height: 48 empty_text: "Password" is_password: true}
                                account_auth_status := BodyLabel{text: "Your FSOCIETY website login works here too." draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    account_submit_button := PrimaryButton{text: "Sign in" width: Fill height: 48}
                                    account_mode_button := GhostButton{text: "Create account" width: Fill height: 48}
                                }
                                account_forgot_password_button := GhostButton{text: "Reset password" width: Fill height: 48}
                            }
                            account_signed_in_panel := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 12
                                account_signed_in_label := DisplayLabel{text: "Signed in" draw_text.color: theme_paper draw_text.text_style.font_size: 20.0}
                                MonoLabel{text: "SHIPPING DETAILS" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                MonoLabel{text: "PHONE NUMBER" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_phone_input := GlassTextInput{width: Fill height: 48 empty_text: "Phone number"}
                                MonoLabel{text: "ADDRESS LINE 1" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_address_1_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 1"}
                                MonoLabel{text: "ADDRESS LINE 2 (OPTIONAL)" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_address_2_input := GlassTextInput{width: Fill height: 48 empty_text: "Address line 2 (optional)"}
                                MonoLabel{text: "CITY" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_city_input := GlassTextInput{width: Fill height: 48 empty_text: "City"}
                                MonoLabel{text: "STATE OR REGION" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_region_input := GlassTextInput{width: Fill height: 48 empty_text: "State or region"}
                                MonoLabel{text: "POSTAL CODE" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_postal_input := GlassTextInput{width: Fill height: 48 empty_text: "Postal code"}
                                MonoLabel{text: "COUNTRY" draw_text.color: theme_steel draw_text.text_style.font_size: 11.0}
                                account_country_input := GlassTextInput{width: Fill height: 48 empty_text: "Country"}
                                account_profile_status := BodyLabel{text: "Save your shipping details to your account." draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    account_save_profile_button := PrimaryButton{text: "Save address" width: Fill height: 48}
                                    account_sign_out_button := GhostButton{text: "Sign out" width: Fill height: 48}
                                }
                            }
                            account_track_order_button := GlassActionButton{
                                width: Fill
                                height: 48
                                text: "Track an order"
                                draw_bg.border_radius: 10.0
                            }
                            account_open_settings_button := GlassActionButton{
                                width: Fill
                                height: 48
                                spacing: 8
                                text: "Preferences, cache & privacy"
                                icon_walk: Walk{width: 16.0 height: Fit}
                                draw_bg.border_radius: 10.0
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
                            spacing: 16
                            padding: Inset{top: 24 bottom: 24 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            MonoLabel{text: "SYSTEM / PREFERENCES" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            DisplayLabel{text: "Settings" draw_text.color: theme_paper draw_text.text_style.font_size: 30.0}
                            BodyLabel{
                                text: "Customize shopping defaults, motion, mascots, glass style, storage cache, and legal details."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14.0
                            }

                            SettingGroupCard{
                                MonoLabel{text: "STOREFRONT & SHOPPING" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                BodyLabel{text: "Default catalogue sort" draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_sort_newest := SettingChip{text: "Newest" width: Fill}
                                    settings_sort_price_asc := SettingChip{text: "Low → High" width: Fill}
                                    settings_sort_price_desc := SettingChip{text: "High → Low" width: Fill}
                                }
                                BodyLabel{text: "Preferred apparel size (auto-selected on product open)" draw_text.color: theme_paper draw_text.text_style.font_size: 14.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_size_none := SettingChip{text: "Ask" width: Fill}
                                    settings_size_xs := SettingChip{text: "XS" width: Fill}
                                    settings_size_s := SettingChip{text: "S" width: Fill}
                                    settings_size_m := SettingChip{text: "M" width: Fill}
                                }
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_size_l := SettingChip{text: "L" width: Fill}
                                    settings_size_xl := SettingChip{text: "XL" width: Fill}
                                    settings_size_xxl := SettingChip{text: "XXL" width: Fill}
                                }
                                settings_stock_toggle := MotionSwitch{text: "Hide Sold-Out Pieces"}
                                SettingSeparator{}
                                settings_badges_toggle := MotionSwitch{text: "Show Stock Badges"}
                                SettingSeparator{}
                                settings_restock_toggle := MotionSwitch{text: "Saved Stock & Restock Notes"}
                                SettingSeparator{}
                                settings_auto_bag_toggle := MotionSwitch{text: "Jump to Bag on Add"}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "HOME, MASCOTS & MOTION" draw_text.color: theme_signal draw_text.text_style.font_size: 11}
                                settings_rotation_toggle := MotionSwitch{text: "Rotate Home Category"}
                                SettingSeparator{}
                                settings_recent_toggle := MotionSwitch{text: "Show Recently Viewed"}
                                SettingSeparator{}
                                settings_mascots_toggle := MotionSwitch{text: "Interactive Live Mascots"}
                                SettingSeparator{}
                                settings_fireflies_toggle := MotionSwitch{text: "Ambient Fireflies & Glow"}
                                SettingSeparator{}
                                settings_motion_toggle := MotionSwitch{text: "Reduced Motion & Solid Glass"}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "ACCOUNT & SHARING" draw_text.color: theme_signal draw_text.text_style.font_size: 11}
                                settings_greeting_toggle := MotionSwitch{text: "Time-of-Day Greeting"}
                                SettingSeparator{}
                                settings_milestones_toggle := MotionSwitch{text: "Collector Milestones"}
                                SettingSeparator{}
                                settings_share_price_toggle := MotionSwitch{text: "Include Price in Shares"}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "STORAGE, CACHE & DATA" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                settings_cache_info := BodyLabel{text: "Image cache: calculating…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                settings_clear_cache_button := GlassActionButton{text: "Clear Image Cache" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                settings_clear_history_button := GlassActionButton{text: "Clear Viewed & Search History" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_clear_bag_button := GlassActionButton{text: "Clear Bag" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                    settings_clear_wishlist_button := GlassActionButton{text: "Clear Saved" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                }
                                settings_reset_button := GlassActionButton{text: "Reset All Settings" width: Fill height: 48 draw_bg.border_radius: 10.0}
                            }

                            SettingGroupCard{
                                MonoLabel{text: "SYSTEM & LEGAL" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                settings_system_info := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                settings_crash_log_text := BodyLabel{text: "No crash recorded on this device." draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_copy_crash_button := GlassActionButton{text: "Share / copy crash log" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                    settings_clear_crash_button := GlassActionButton{text: "Clear log" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                }
                                View{
                                    width: Fill
                                    height: 48
                                    flow: Right
                                    spacing: 8
                                    settings_privacy_button := GlassActionButton{text: "Privacy policy" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                    settings_terms_button := GlassActionButton{text: "Terms of service" width: Fill height: 48 draw_bg.border_radius: 10.0}
                                }
                            }

                            settings_status := BodyLabel{text: "" draw_text.color: theme_signal_price draw_text.text_style.font_size: 12.0}
                            settings_back_button := PrimaryButton{text: "Back to account" width: Fill height: 52}
                        }

                        legal_screen := GlassCardView{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 24 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            legal_eyebrow := MonoLabel{text: "LEGAL / POLICY" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            legal_heading := DisplayLabel{text: "Privacy policy" draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                            legal_body := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                            legal_back_button := GlassActionButton{text: "Back to settings" width: Fill height: 48 draw_bg.border_radius: 10.0}
                        }

                        reality_screen := GlassCardView{
                            visible: false
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 16 bottom: 16 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            reality_concept_detail := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 12
                                concept_detail_heading := DisplayLabel{text: "Concept" draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                                concept_detail_text := BodyLabel{text: "Select a concept to read more." draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                                concept_detail_back_button := GlassActionButton{text: "Back to topics" width: Fill height: 48}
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
                            draw_text.text_style.font_size: 11.0
                        }
                        shop_category_portal := CategoryStripPortal{
                            width: Fill
                            height: 48
                        }
                        View{
                            width: Fill
                            height: 48
                            flow: Right
                            spacing: 8
                            portal_sort_segment := SegmentedControl{width: Fill height: 48}
                            portal_stock_chip := SettingChip{text: "In stock" width: Fit height: 48 padding: Inset{left: 14 right: 14} draw_bg.border_radius: 10.0}
                        }
                        shop_portal_clear_search_button := GlassActionButton{
                            visible: false
                            text: "Clear search"
                            width: Fill
                            height: 48
                            draw_bg.border_radius: 10.0
                            draw_text.text_style.font_size: 12.0
                        }
                        shop_portal_retry_button := GlassActionButton{
                            visible: false
                            text: "Retry loading pieces"
                            width: Fill
                            height: 48
                        }
                        shop_portal_loading_skeleton := View{
                            visible: false
                            width: Fill
                            height: 316
                            new_batch: true
                            flow: Right
                            spacing: 12
                            shop_skeleton_0 := FireflyField{width: Fill height: 316 shimmer: 1.0}
                            shop_skeleton_1 := FireflyField{width: Fill height: 316 shimmer: 1.0}
                        }
                        shop_grid_portal := ShopGridPortal{
                            width: Fill
                            height: Fill
                        }
                    }

                    bag_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 12
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        GlassCardView{
                            width: Fill
                            height: Fill
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 16 bottom: 16 left: 12 right: 12}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            MonoLabel{text: "BAG / CHECKOUT" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            bag_heading := DisplayLabel{text: "Your bag is ready when you are." draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                            bag_intro := BodyLabel{
                                text: "Review your pieces, then check out with Cash on Delivery in the app or prepaid on the website."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14.0
                            }
                            bag_empty_state := BodyLabel{text: "Your bag is empty. Add a piece from the collection to get started." draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                            bag_undo_bar := GlassCardView{
                                visible: false
                                width: Fill
                                height: 56
                                flow: Right
                                spacing: 12
                                align: Align{y: 0.5}
                                padding: Inset{left: 16 right: 4}
                                draw_bg.color: theme_panel_raised
                                draw_bg.border_radius: 12.0
                                bag_undo_label := BodyLabel{
                                    text: "Removed item"
                                    width: Fill
                                    draw_text.color: theme_paper
                                    draw_text.text_style.font_size: 12.0
                                }
                                bag_undo_button := PrimaryButton{
                                    text: "Undo"
                                    width: 80
                                    height: 48
                                    draw_bg.border_radius: 10.0
                                }
                            }
                            bag_items_portal := BagPortal{
                                width: Fill
                                height: Fill
                            }
                            bag_readiness_bar := VaultProgressBar{height: 8}
                            bag_shipping_hint := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            bag_subtotal_label := MonoLabel{text: "" draw_text.color: theme_signal_price draw_text.text_style.font_size: 20.0}
                            bag_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 8
                                bag_checkout_button := PrimaryButton{text: "Checkout (COD)" width: Fill height: 48}
                                checkout_back_button := GlassActionButton{text: "Shop" width: 88 height: 48 draw_bg.border_radius: 10.0}
                            }
                        }
                    }

                    wishlist_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 12
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        GlassCardView{
                            width: Fill
                            height: Fill
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 16 bottom: 16 left: 12 right: 12}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            MonoLabel{text: "SAVED / WISHLIST" draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                            wishlist_heading := DisplayLabel{text: "Your saved pieces." draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                            wishlist_intro := BodyLabel{
                                text: "Tap Open on any saved piece to view details, or remove anytime."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14.0
                            }
                            wishlist_empty_state := BodyLabel{text: "No saved pieces yet. Tap Save on any product to keep it here." draw_text.color: theme_steel draw_text.text_style.font_size: 14.0}
                            wishlist_undo_bar := GlassCardView{
                                visible: false
                                width: Fill
                                height: 56
                                flow: Right
                                spacing: 12
                                align: Align{y: 0.5}
                                padding: Inset{left: 16 right: 4}
                                draw_bg.color: theme_panel_raised
                                draw_bg.border_radius: 12.0
                                wishlist_undo_label := BodyLabel{
                                    text: "Removed item"
                                    width: Fill
                                    draw_text.color: theme_paper
                                    draw_text.text_style.font_size: 12.0
                                }
                                wishlist_undo_button := PrimaryButton{
                                    text: "Undo"
                                    width: 80
                                    height: 48
                                    draw_bg.border_radius: 10.0
                                }
                            }
                            wishlist_items_portal := WishlistPortal{
                                width: Fill
                                height: Fill
                            }
                            wishlist_status := BodyLabel{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            wishlist_shop_button := PrimaryButton{text: "Explore shop" width: Fill height: 48}
                            wishlist_back_button := GlassActionButton{text: "Continue browsing" width: Fill height: 48 draw_bg.border_radius: 10.0}
                        }
                    }

                    shoes_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        shoes_grid_portal_view := ShoesGridPortal{
                            width: Fill
                            height: Fill
                        }
                    }

                    reality_topics_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        GlassCardView{
                            width: Fill
                            height: Fill
                            flow: Down
                            padding: Inset{top: 16 bottom: 16 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            reality_topics_portal_view := RealityTopicsPortal{
                                width: Fill
                                height: Fill
                            }
                        }
                    }

                    reality_concepts_portal_screen := View{
                        visible: false
                        width: Fill
                        height: Fill
                        flow: Down
                        padding: Inset{left: 16 right: 16 top: 76 bottom: 102}
                        GlassCardView{
                            width: Fill
                            height: Fill
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 16 bottom: 16 left: 16 right: 16}
                            draw_bg.color: theme_glass_surface
                            draw_bg.border_radius: 12.0
                            reality_topic_heading := DisplayLabel{text: "Topic" draw_text.color: theme_paper draw_text.text_style.font_size: 22.0}
                            reality_diff_segment := SegmentedControl{
                                width: Fill
                                height: 48
                            }
                            concept_status := BodyLabel{text: "Loading concepts…" draw_text.color: theme_steel draw_text.text_style.font_size: 12.0}
                            reality_concepts_portal_view := RealityConceptsPortal{
                                width: Fill
                                height: Fill
                            }
                            reality_back_button := GlassActionButton{text: "Back to Reality" width: Fill height: 48}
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
                        padding: Inset{left: 16 right: 16 top: 6}
                        spacing: 8
                        floating_header_bar := OpaqueChromeBar{
                            width: Fill
                            height: 52
                            flow: Right
                            spacing: 8
                            padding: Inset{left: 10 right: 8}
                            align: Align{y: 0.5}
                            draw_bg.border_radius: 12.0
                            header_brand_group := View{
                                width: Fit
                                height: Fit
                                flow: Right
                                spacing: 8
                                align: Align{y: 0.5}
                                padding: Inset{left: 4}
                                Image{
                                    width: 24
                                    height: 24
                                    src: crate_resource("self:resources/icon_64.png")
                                }
                                app_wordmark := DisplayFitLabel{
                                    text: "FSOCIETY"
                                    draw_text.color: theme_paper
                                    draw_text.text_style.font_size: 16.0
                                }
                            }
                            header_back_button := GlassActionButton{
                                visible: false
                                text: "← Back"
                                width: Fit
                                height: 48
                                padding: Inset{left: 10 right: 12}
                                draw_bg.border_radius: 10.0
                                draw_text.text_style.font_size: 13.0
                                a11y: {role: Button label: "Go back"}
                            }
                            header_title := DisplayFitLabel{
                                visible: false
                                text: ""
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 15.0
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
                            search_input_bar := OpaqueChromeBar{
                                width: Fill
                                height: 60
                                flow: Right
                                spacing: 8
                                align: Align{y: 0.5}
                                padding: Inset{left: 6 right: 6 top: 5 bottom: 5}
                                draw_bg.border_radius: 15.0
                                search_input := TextInputFlat{
                                    width: Fill
                                    height: 48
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
                                        border_radius: 12.0
                                        border_size: 0.5
                                    }
                                    draw_text +: {
                                        color: theme_paper
                                        color_hover: theme_paper
                                        color_focus: theme_paper
                                        color_down: theme_paper
                                        color_empty: theme_steel
                                        color_empty_hover: theme_steel
                                        color_empty_focus: theme_steel
                                        text_style +: {font_size: 14.0}
                                    }
                                }
                                search_submit_button := PrimaryButton{
                                    width: 48
                                    height: 48
                                    spacing: 0.
                                    text: ""
                                    padding: Inset{left: 0 right: 0}
                                    a11y: {role: Button label: "Submit search"}
                                    icon_walk: Walk{width: 17.0 height: Fit}
                                    draw_bg.border_radius: 10.0
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-search.svg")
                                        color: theme_paper
                                    }
                                }
                                search_close_button := CloseIconButton{
                                    width: 48
                                    height: 48
                                    a11y: {role: Button label: "Close search"}
                                    draw_bg.border_radius: 10.0
                                    draw_icon.color: theme_paper
                                }
                            }
                            search_recent_bar := OpaqueChromeBar{
                                visible: false
                                width: Fill
                                height: 56
                                flow: Right
                                spacing: 6
                                align: Align{y: 0.5}
                                padding: Inset{left: 8 right: 6 top: 4 bottom: 4}
                                draw_bg.border_radius: 14.0
                                search_recent_wrap_0 := View{width: Fit height: Fit new_batch: true search_recent_0 := SettingChip{text: "" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg.border_radius: 10.0}}
                                search_recent_wrap_1 := View{width: Fit height: Fit new_batch: true search_recent_1 := SettingChip{text: "" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg.border_radius: 10.0}}
                                search_recent_wrap_2 := View{width: Fit height: Fit new_batch: true search_recent_2 := SettingChip{text: "" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg.border_radius: 10.0}}
                                search_recent_wrap_3 := View{width: Fit height: Fit new_batch: true search_recent_3 := SettingChip{text: "" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg.border_radius: 10.0}}
                                search_recent_wrap_4 := View{width: Fit height: Fit new_batch: true search_recent_4 := SettingChip{text: "" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg.border_radius: 10.0}}
                                Filler{}
                                search_recent_clear := CloseIconButton{width: 48 height: 48 a11y: {role: Button label: "Clear recent searches"} draw_bg.border_radius: 10.0}
                            }
                            search_trending_bar := OpaqueChromeBar{
                                width: Fill
                                height: 56
                                flow: Right
                                spacing: 4
                                align: Align{y: 0.5}
                                padding: Inset{left: 8 right: 8 top: 4 bottom: 4}
                                draw_bg.border_radius: 14.0
                                MonoFitLabel{text: "TOP" width: Fit draw_text.color: theme_signal draw_text.text_style.font_size: 11.0}
                                search_trending_0 := SettingChip{text: "Dress" width: Fill height: 48 padding: Inset{left: 4 right: 4} draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 11.0}
                                search_trending_1 := SettingChip{text: "Footwear" width: Fill height: 48 padding: Inset{left: 4 right: 4} draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 11.0}
                                search_trending_2 := SettingChip{text: "Outerwear" width: Fill height: 48 padding: Inset{left: 4 right: 4} draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 11.0}
                                search_trending_3 := SettingChip{text: "New" width: Fill height: 48 padding: Inset{left: 4 right: 4} draw_bg.border_radius: 10.0 draw_text.text_style.font_size: 11.0}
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
                            height: 60
                            new_batch: true
                            flow: Overlay
                            product_sticky_buy_glass := WaterDropGlass{
                                width: Fill
                                height: 60
                                draw_bg.border_radius: 12.0
                            }
                            View{
                                width: Fill
                                height: 60
                                flow: Right
                                spacing: 12
                                align: Align{y: 0.5}
                                padding: Inset{left: 16 right: 8 top: 6 bottom: 6}
                                product_sticky_price := MonoLabel{text: "—" draw_text.color: theme_paper draw_text.text_style.font_size: 16.0}
                                product_sticky_add_button := PrimaryButton{text: "Add to bag" width: 148 height: 48 draw_bg.border_radius: 10.0}
                            }
                        }

                        floating_navbar_dock := View{
                            width: Fill
                            height: Fit
                            flow: Right
                            spacing: 10
                            align: Align{y: 0.5}

                            dock_glass_wrap := View{
                                width: Fill
                                height: 62
                                flow: Overlay
                                dock_glass_shell := WaterDropGlass{
                                    width: Fill
                                    height: 62
                                    draw_bg.border_radius: 31.0
                                }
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
                            }

                            search_button_wrap := View{
                                width: 62
                                height: 62
                                new_batch: true
                                flow: Overlay
                                search_glass_shell := WaterDropGlass{
                                    width: 62
                                    height: 62
                                    draw_bg.border_radius: 31.0
                                }
                                search_button := SearchGlassBubble{
                                    width: 62
                                    height: 62
                                    draw_bg.color: theme_glass_tab_idle
                                    draw_bg.color_hover: theme_glass_tab_idle
                                    draw_bg.color_down: theme_glass_tab_idle
                                    draw_bg.border_color: theme_glass_border_none
                                    draw_bg.border_color_hover: theme_glass_border_none
                                    draw_bg.border_color_down: theme_glass_border_none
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
                                fit: ImageFit.CropToFill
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
                                sheet_glass_shell := RoundedView{
                                    width: Fill
                                    height: Fill
                                    show_bg: true
                                    draw_bg +: {
                                        color: theme_panel
                                        border_color: theme_glass_border_soft
                                        border_size: 0.5
                                        border_radius: 26.0
                                    }
                                }
                                bottom_sheet_surface := SheetSurface{
                                    width: Fill
                                    height: Fill
                                    draw_bg.color: theme_glass_tab_idle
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
                                            text: "Details"
                                            width: Fill
                                            draw_text.color: theme_paper
                                            draw_text.text_style.font_size: 20.0
                                        }
                                        sheet_close_button := CloseIconButton{
                                            width: 48
                                            height: 48
                                            draw_bg.border_radius: 10.0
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

                    debug_perf_hud_wrap := View{
                        visible: false
                        width: Fill
                        height: Fit
                        padding: Inset{left: 16 right: 16 top: 64}
                        RoundedView{
                            width: Fit
                            height: Fit
                            padding: Inset{left: 8 right: 8 top: 4 bottom: 4}
                            show_bg: true
                            draw_bg +: {
                                color: theme_void
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 6.0
                            }
                            debug_perf_hud := MonoFitLabel{
                                text: "perf"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 11.0
                            }
                        }
                    }

                    debug_perf_graph := PerfGraph{
                        visible: false
                        width: Fill
                        height: Fill
                        panel_width: 260.0
                        panel_height: 120.0
                        panel_margin: 16.0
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
    #[rust]
    last_time: Option<f64>,
}

impl FireflyFieldWidget {
    fn loop_bit(&self) -> u32 {
        if self.shimmer > 0.5 {
            crate::perf::LOOP_SKELETON
        } else {
            crate::perf::LOOP_FIREFLIES
        }
    }

    fn set_active(&mut self, cx: &mut Cx, active: bool) {
        if self.active == active {
            return;
        }
        self.active = active;
        self.last_time = None;
        let running = active && self.shimmer > 0.5;
        let bit = self.loop_bit();
        crate::perf::set_loop_active(bit, running);
        self.next_frame = if running {
            cx.new_next_frame()
        } else {
            NextFrame::default()
        };
    }

    fn resume_if_active(&mut self, cx: &mut Cx) {
        if self.active && self.shimmer > 0.5 && self.next_frame.0 == 0 {
            self.last_time = None;
            self.next_frame = cx.new_next_frame();
        }
    }
}

impl Widget for FireflyFieldWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Some(next) = self.next_frame.is_event(event) {
            let visible = self.area.is_valid(cx) && {
                let rect = self.area.clipped_rect(cx);
                rect.size.x > 0.0 && rect.size.y > 0.0
            };
            if self.active && self.shimmer > 0.5 && visible {
                if crate::kicks_fx::is_ambient_paused(next.time) {
                    // Stop requesting NextFrame while scrolling; App resumes via WakeScheduler.
                    self.last_time = None;
                    self.next_frame = NextFrame::default();
                    crate::perf::set_loop_active(self.loop_bit(), false);
                    return;
                }
                crate::perf::set_loop_active(self.loop_bit(), true);
                let shared_t = crate::perf::shared_ambient_time(
                    next.time,
                    crate::kicks_fx::AMBIENT_MIN_FRAME_SECS,
                );
                if (self.draw_bg.time - shared_t).abs()
                    >= crate::kicks_fx::AMBIENT_MIN_FRAME_SECS as f32 * 0.5
                {
                    self.last_time = Some(next.time);
                    self.draw_bg.time = shared_t;
                    self.area.redraw(cx);
                }
                self.next_frame = cx.new_next_frame();
            } else {
                self.last_time = None;
                self.next_frame = NextFrame::default();
                crate::perf::set_loop_active(self.loop_bit(), false);
            }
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

pub(crate) fn resume_fireflies_if_active(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(mut field) = widget.borrow_mut::<FireflyFieldWidget>() {
        field.resume_if_active(cx);
    }
}

pub(crate) fn register_script_mod(vm: &mut ScriptVm) -> ScriptValue {
    makepad_widgets::script_mod(vm);
    crate::mascot::script_mod(vm);
    crate::kicks_fx::script_mod(vm);
    crate::dock::script_mod(vm);
    crate::transitions::script_mod(vm);
    crate::shop_portal::script_mod(vm);
    crate::list_portals::script_mod(vm);
    crate::controls::script_mod(vm);
    crate::glass::script_mod(vm);
    script_mod(vm)
}
