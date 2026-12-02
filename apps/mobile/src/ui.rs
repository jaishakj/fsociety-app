use crate::app::App;
use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets.*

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

    let PrimaryButton = set_type_default() do Button{
        height: 48
        draw_bg +: {
            color: theme_signal
            color_hover: theme_signal_hover
            color_down: theme_signal_dim
            border_color: theme_signal
            border_color_hover: theme_signal
            border_color_down: theme_signal_dim
            border_radius: 24.0
        }
        draw_text +: {
            color: theme_void
            color_hover: theme_void
            color_down: theme_paper
            text_style +: {font_size: 12.0}
        }
    }

    let GhostButton = set_type_default() do Button{
        height: 48
        draw_bg +: {
            color: theme_panel_raised
            color_hover: theme_panel_hover
            color_down: theme_signal_dim
            border_color: theme_panel_border
            border_color_hover: theme_signal
            border_color_down: theme_signal
            border_radius: 24.0
        }
        draw_text +: {
            color: theme_paper
            text_style +: {font_size: 12.0}
        }
    }

    let CatalogueCard = set_type_default() do View{
        width: Fill
        height: Fit
        flow: Down
        spacing: 7
        View{
            width: Fill
            height: 210
            draw_bg.color: theme_image_surface
            draw_bg.border_radius: 12.0
            catalogue_image := Image{
                width: Fill
                height: Fill
                fit: ImageFit.Smallest
                downscale_to_drawn_size: true
            }
        }
        catalogue_name := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
        catalogue_meta := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
        catalogue_open := Button{text: "VIEW DETAILS" width: Fill height: 40}
    }

    let ChipButton = set_type_default() do GhostButton{
        height: 48
        draw_bg +: {border_radius: 18.0}
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.12}}
                    apply: {
                        draw_bg: {color: theme_panel_raised border_color: theme_panel_border}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.12}}
                    apply: {
                        draw_bg: {color: theme_signal_dim border_color: theme_signal}
                    }
                }
            }
        }
    }

    let BottomTabButton = set_type_default() do GhostButton{
        height: 48
        draw_bg +: {border_radius: 16.0}
        draw_text +: {
            color: theme_steel
            text_style +: {font_size: 11.0}
        }
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_panel_raised border_color: theme_panel_border}
                        draw_text: {color: theme_steel}
                    }
                }
                on: AnimatorState{
                    ease: OutQuad
                    from: {all: Forward {duration: 0.16}}
                    apply: {
                        draw_bg: {color: theme_signal_dim border_color: theme_signal}
                        draw_text: {color: theme_paper}
                    }
                }
            }
        }
    }

    set_type_default() do #(DrawFireflies::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        pixel: fn() {
            // An inexpensive 6 x 3 field keeps the web scene's eighteen
            // drifting lights while avoiding a per-particle CPU draw loop.
            let uv = self.pos
            let grid = vec2(6.0, 3.0)
            let cell = floor(uv * grid)
            let local = fract(uv * grid)
            let seed = fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453)
            let phase = self.time * (0.34 + seed * 0.18) + seed * 6.2831853
            let center = vec2(0.5 + sin(phase) * 0.22, 0.5 + cos(phase * 0.83) * 0.28)
            let aspect = self.rect_size.x / max(self.rect_size.y, 0.001)
            let d = length((local - center) * vec2(aspect * grid.y / grid.x, 1.0))
            let halo = 1.0 - smoothstep(0.008, 0.09, d)
            let core = 1.0 - smoothstep(0.0, 0.012, d)
            let glow = clamp(halo * 0.20 + core * 0.65, 0.0, 0.72)
            // DrawQuad is opaque here, so blend the lights into the page color
            // instead of returning amber RGB with a transparent alpha. The
            // latter paints the whole field as a flat gold rectangle on Android.
            return vec4(
                0.043 + glow * 1.30,
                0.043 + glow * 0.75,
                0.055 + glow * 0.40,
                1.0
            )
        }
    }

    let FireflyFieldBase = #(FireflyFieldWidget::register_widget(vm))
    let FireflyField = set_type_default() do FireflyFieldBase{
        width: Fill
        height: 104
    }

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(430, 932)
                pass.clear_color: theme_void
                body +: {
                    flow: Down
                    spacing: 0
                    padding: Inset{
                        top: mod.widgets.SAFE_INSET_PAD_TOP
                        right: mod.widgets.SAFE_INSET_PAD_RIGHT
                        bottom: mod.widgets.SAFE_INSET_PAD_BOTTOM
                        left: mod.widgets.SAFE_INSET_PAD_LEFT
                    }

                    View{
                        width: Fill
                        height: 58
                        flow: Right
                        spacing: 10
                        padding: Inset{left: 16 right: 16}
                        align: Align{y: 0.5}
                        Image{
                            width: 26
                            height: 26
                            src: crate_resource("self:resources/favicon.svg")
                        }
                        Label{
                            text: "FSOCIETY"
                            draw_text.color: theme_paper
                            draw_text.text_style.font_size: 17
                        }
                        Filler{}
                        search_button := Button{text: "Search" width: 72 height: 40}
                        bag_button := Button{text: "Bag" width: 58 height: 40}
                    }

                    catalogue_content := View{
                        width: Fill
                        height: Fill
                        flow: Down
                        scroll_bars: ScrollBars{
                            show_scroll_x: false
                            show_scroll_y: true
                            scroll_bar_y.drag_scrolling: true
                        }
                        clip_x: true
                        clip_y: true
                        spacing: 16
                        padding: Inset{left: 16 right: 16 top: 8 bottom: 20}

                        home_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 16
                            page_title := Label{
                                text: "HOME / NEW COLLECTION"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 11
                            }
                            hero_title := Label{
                                text: "HIT HARD."
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 38
                            }
                            hero_description := Label{
                                text: "Dresses built for the person who refuses to blend in."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 15
                            }
                        home_mascot_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                            draw_bg.color: theme_panel
                            draw_bg.border_radius: 20.0
                            Label{
                                text: "MEET THE FSOCIETY MASCOT"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10
                            }
                            View{
                                width: Fill
                                height: 320
                                align: Align{x: 0.5}
                                hero_mascot_image := Image{
                                    width: 240
                                    height: 320
                                    src: crate_resource("self:resources/mascot-idle.png")
                                }
                            }
                            Label{
                                text: "HOPE / Tap to say hello"
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 16
                            }
                            mascot_status := Label{
                                text: "A little love goes a long way."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 12
                            }
                            boop_button := GhostButton{
                                text: "BOOP HOPE"
                                width: Fill
                                height: 48
                            }
                        }

                            shop_cta := PrimaryButton{
                                text: "SHOP THE COLLECTION"
                                width: Fill
                                height: 54
                            }

                            firefly_field := FireflyField{}

                        View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            Label{
                                text: "FRESH FROM THE COLLECTION"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10
                            }
                            Label{
                                text: "New arrivals"
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 25
                            }
                            featured_product_showcase := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                View{
                                    width: Fill
                                    height: Fit
                                    featured_product_image := Image{
                                        width: Fill
                                        height: Fit
                                        fit: ImageFit.Horizontal
                                        downscale_to_drawn_size: true
                                    }
                                }
                                featured_open_button := Button{text: "VIEW THE LATEST PIECE" width: Fill height: 46}
                            }
                            home_dress_edit := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                Label{text: "THE DRESS EDIT" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                Label{text: "Dresses worth a second look" draw_text.color: theme_paper draw_text.text_style.font_size: 24}
                                home_dress_status := Label{text: "Finding your next favorite…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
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
                            product_status := Label{
                                text: "Connecting to the FSOCIETY collection…"
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 13
                            }
                            catalogue_retry_button := Button{
                                text: "RETRY LOADING PIECES"
                                width: Fill
                                height: 42
                            }
                            category_filter_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 7
                                Label{text: "FILTER BY CATEGORY" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                View{
                                    width: Fill
                                    height: 42
                                    flow: Right
                                    spacing: 6
                                    category_all_button := ChipButton{text: "ALL" width: Fill height: 48}
                                    category_button_0 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_1 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_2 := ChipButton{text: "" width: Fill height: 48}
                                }
                                View{
                                    width: Fill
                                    height: 42
                                    flow: Right
                                    spacing: 6
                                    category_button_3 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_4 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_5 := ChipButton{text: "" width: Fill height: 48}
                                    category_button_6 := ChipButton{text: "" width: Fill height: 48}
                                }
                            }
                            catalogue_row_1 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_0 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    catalogue_image_0 := Image{width: Fill height: Fit fit: ImageFit.Horizontal downscale_to_drawn_size: true}
                                    catalogue_name_0 := Label{text: "Loading piece…" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                    catalogue_meta_0 := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                                    catalogue_open_0 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                                catalogue_card_1 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    catalogue_image_1 := Image{width: Fill height: Fit fit: ImageFit.Horizontal downscale_to_drawn_size: true}
                                    catalogue_name_1 := Label{text: "Loading piece…" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                    catalogue_meta_1 := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                                    catalogue_open_1 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                            }
                            catalogue_row_2 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_2 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    catalogue_image_2 := Image{width: Fill height: Fit fit: ImageFit.Horizontal downscale_to_drawn_size: true}
                                    catalogue_name_2 := Label{text: "Loading piece…" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                    catalogue_meta_2 := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                                    catalogue_open_2 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                                catalogue_card_3 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    catalogue_image_3 := Image{width: Fill height: Fit fit: ImageFit.Horizontal downscale_to_drawn_size: true}
                                    catalogue_name_3 := Label{text: "Loading piece…" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                    catalogue_meta_3 := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                                    catalogue_open_3 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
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
                            catalogue_page_label := Label{text: "" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                        }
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
                                product_back_button := Button{text: "BACK" width: 64 height: 42}
                                Label{text: "PRODUCT / LIVE CATALOGUE" width: Fill draw_text.color: theme_signal draw_text.text_style.font_size: 11}
                            }
                            product_image_frame := View{
                                width: Fill
                                height: Fit
                                draw_bg.color: theme_image_surface
                                product_page_image := Image{
                                    width: Fill
                                    height: Fit
                                    fit: ImageFit.Horizontal
                                    downscale_to_drawn_size: true
                                }
                            }
                            View{
                                width: Fill
                                height: 78
                                flow: Right
                                spacing: 8
                                product_thumb_frame_0 := View{width: 62 height: 78 draw_bg.color: theme_image_surface draw_bg.border_radius: 4.0 product_thumb_0 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                product_thumb_frame_1 := View{width: 62 height: 78 draw_bg.color: theme_image_surface draw_bg.border_radius: 4.0 product_thumb_1 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                product_thumb_frame_2 := View{width: 62 height: 78 draw_bg.color: theme_image_surface draw_bg.border_radius: 4.0 product_thumb_2 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                                product_thumb_frame_3 := View{width: 62 height: 78 draw_bg.color: theme_image_surface draw_bg.border_radius: 4.0 product_thumb_3 := Image{width: Fill height: Fill fit: ImageFit.Smallest downscale_to_drawn_size: true}}
                            }
                            product_image_indicator := Label{
                                text: "IMAGE 1 / 1 · SWIPE TO EXPLORE"
                                width: Fill
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 10
                            }
                            product_category_label := Label{text: "FSOCIETY COLLECTION" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                            product_name_label := Label{
                                text: "Select a piece from the catalogue"
                                width: Fill
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 24
                            }
                            View{
                                width: Fill
                                height: 72
                                flow: Right
                                spacing: 12
                                padding: Inset{left: 16 right: 16 top: 10 bottom: 10}
                                align: Align{y: 0.5}
                                draw_bg.color: theme_panel_subtle
                                draw_bg.border_color: theme_panel_border_soft
                                draw_bg.border_radius: 14.0
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 3
                                    Label{text: "LIVE PRICE" draw_text.color: theme_steel draw_text.text_style.font_size: 9}
                                    product_price_label := Label{text: "—" draw_text.color: theme_signal_price draw_text.text_style.font_size: 23}
                                }
                                product_save_button := Button{text: "SAVE" width: 76 height: 42}
                                product_share_button := Button{text: "SHARE" width: 76 height: 42}
                            }
                            product_description_label := Label{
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
                                product_stock_label := Label{text: "Checking availability…" width: Fill draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                product_quantity_label := Label{text: "QTY" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
                                product_quantity_minus := Button{text: "-" width: 40 height: 38}
                                product_quantity_value := Label{text: "1" width: 22 draw_text.color: theme_paper draw_text.text_style.font_size: 14}
                                product_quantity_plus := Button{text: "+" width: 40 height: 38}
                            }
                            product_size_heading := Label{text: "CHOOSE A SIZE" draw_text.color: theme_steel draw_text.text_style.font_size: 10}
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
                            product_size_status := Label{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11}
                            product_action_status := Label{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 11}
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
                                Label{text: "YOU MAY ALSO LOVE" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                Label{text: "More pieces to explore" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                View{
                                    width: Fill
                                    height: Fit
                                    flow: Right
                                    spacing: 10
                                    related_product_card_0 := CatalogueCard{}
                                    related_product_card_1 := CatalogueCard{}
                                }
                            }
                        }

                        checkout_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_panel
                            draw_bg.border_radius: 20.0
                            Label{text: "BAG / CHECKOUT" draw_text.color: theme_signal draw_text.text_style.font_size: 11}
                            bag_heading := Label{text: "Your bag is ready when you are." draw_text.color: theme_paper draw_text.text_style.font_size: 24}
                            bag_intro := Label{
                                text: "Your bag uses current catalogue prices. Checkout and payment are not available in the app yet."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                            bag_empty_state := Label{text: "Your bag is empty. Add a piece from the collection to get started." draw_text.color: theme_steel draw_text.text_style.font_size: 14}
                            bag_items_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                bag_item_row_0 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_0 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_0 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_1 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_1 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_1 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_2 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_2 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_2 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_3 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_3 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_3 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_4 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_4 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_4 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_5 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_5 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_5 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_6 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_6 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_6 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                                bag_item_row_7 := View{
                                    width: Fill
                                    height: 82
                                    flow: Right
                                    spacing: 12
                                    bag_item_image_7 := Image{width: 64 height: 78 fit: ImageFit.Smallest downscale_to_drawn_size: true}
                                    bag_item_details_7 := Label{text: "" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 13}
                                }
                            }
                            bag_subtotal_label := Label{text: "" draw_text.color: theme_signal_price draw_text.text_style.font_size: 20}
                            bag_status := Label{text: "" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 10
                                bag_clear_button := Button{text: "CLEAR BAG" width: Fill height: 46}
                            }
                            checkout_back_button := Button{text: "CONTINUE SHOPPING" width: Fill height: 48}
                        }

                        account_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: theme_panel
                            draw_bg.border_radius: 20.0
                            Label{text: "ACCOUNT / YOUR SPACE" draw_text.color: theme_signal draw_text.text_style.font_size: 11}
                            Label{text: "Your FSOCIETY." draw_text.color: theme_paper draw_text.text_style.font_size: 28}
                            Label{
                                text: "Sign-in and profile screens are being connected to the existing customer API."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 14
                            }
                        }

                        reality_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                            draw_bg.color: theme_panel
                            draw_bg.border_radius: 20.0
                            Label{
                                text: "REALITY / THE CURIOUS SIDE"
                                draw_text.color: theme_signal
                                draw_text.text_style.font_size: 10
                            }

                            Label{
                                text: "Explore how people and the world actually work."
                                draw_text.color: theme_paper
                                draw_text.text_style.font_size: 16
                            }
                            reality_mascot_art := View{
                                width: Fill
                                height: 360
                                align: Align{x: 0.5}
                                reality_mascot_image := Image{
                                    width: 208
                                    height: 360
                                    src: crate_resource("self:resources/reality-mascot-idle.png")
                                }
                            }

                            reality_status := Label{text: "Reality topics will appear here." draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                            reality_mascot_status := Label{
                                text: "The Reality companion is listening."
                                draw_text.color: theme_steel
                                draw_text.text_style.font_size: 12
                            }
                            reality_boop_button := GhostButton{
                                text: "BOOP THE REALITY MASCOT"
                                width: Fill
                                height: 48
                            }
                            reality_landing := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                Label{text: "PICK A TOPIC" draw_text.color: theme_signal draw_text.text_style.font_size: 10}
                                reality_topic_button_0 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_1 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_2 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_3 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_4 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_5 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_6 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_7 := Button{text: "" width: Fill height: 52}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    topics_previous_button := Button{text: "PREVIOUS" width: Fill height: 42}
                                    topics_page_label := Label{text: "PAGE 1" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    topics_next_button := Button{text: "NEXT" width: Fill height: 42}
                                }
                                all_concepts_button := Button{text: "EXPLORE ALL CONCEPTS" width: Fill height: 46}
                            }
                            reality_concept_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                reality_topic_heading := Label{text: "TOPIC" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                concept_status := Label{text: "Loading concepts…" draw_text.color: theme_steel draw_text.text_style.font_size: 12}
                                concept_button_0 := Button{text: "" width: Fill height: 68}
                                concept_button_1 := Button{text: "" width: Fill height: 68}
                                concept_button_2 := Button{text: "" width: Fill height: 68}
                                concept_button_3 := Button{text: "" width: Fill height: 68}
                                concept_button_4 := Button{text: "" width: Fill height: 68}
                                concept_button_5 := Button{text: "" width: Fill height: 68}
                                concept_button_6 := Button{text: "" width: Fill height: 68}
                                concept_button_7 := Button{text: "" width: Fill height: 68}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    concepts_previous_button := Button{text: "PREVIOUS" width: Fill height: 42}
                                    concepts_page_label := Label{text: "PAGE 1" width: Fill draw_text.color: theme_paper draw_text.text_style.font_size: 12}
                                    concepts_next_button := Button{text: "NEXT" width: Fill height: 42}
                                }
                                reality_back_button := Button{text: "BACK TO REALITY" width: Fill height: 46}
                            }
                            reality_concept_detail := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                concept_detail_heading := Label{text: "CONCEPT" draw_text.color: theme_paper draw_text.text_style.font_size: 22}
                                concept_detail_text := Label{text: "Select a concept to read more." draw_text.color: theme_steel draw_text.text_style.font_size: 13}
                                concept_detail_back_button := Button{text: "BACK TO TOPICS" width: Fill height: 46}
                            }
                        }
                    }

                    View{
                        width: Fill
                        height: 62
                        flow: Right
                        align: Center
                        spacing: 6
                        padding: Inset{left: 5 right: 5 top: 5 bottom: 5}
                        home_button := BottomTabButton{text: "Home" width: Fill height: 48}
                        shop_button := BottomTabButton{text: "Shop" width: Fill height: 48}
                        reality_button := BottomTabButton{text: "Reality" width: Fill height: 48}
                        account_button := BottomTabButton{text: "Account" width: Fill height: 48}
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
}

#[derive(Script, ScriptHook, Widget)]
pub struct FireflyFieldWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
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
    script_mod(vm)
}
