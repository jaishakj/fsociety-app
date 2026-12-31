//! Virtualized `PortalList` views replacing fixed-slot caps on Bag, Wishlist,
//! Shoes, Reality Topics, and Reality Concepts. All row actions resolve by
//! stable domain IDs/slugs (never slot indices) and all text updates are diff-only.

use crate::app::formatting::{bag_line_total_text, cart_size_label};
use crate::app::screens::catalogue::stock_summary;
use crate::app::screens::shoes::{ShoesFilterMode, SHOES_DROP_PREVIEW_COUNT};
use crate::images::{ImageLoader, ImagePriority};
use fsociety_api::{ConceptSummary, Domain, Product};
use fsociety_store::{CartItem, WishlistItem};
use makepad_widgets::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*
    use mod.widgets.KicksStage
    use mod.widgets.KicksSpotlight
    use mod.widgets.UrgencyBadge
    use mod.widgets.LiveMascot
    use mod.widgets.EditorialStage

    let theme_paper = #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_signal = #(ScriptValue::from_color(fsociety_theme::SIGNAL.to_rgba_u32()))
    let theme_signal_price = #(ScriptValue::from_color(fsociety_theme::SIGNAL_PRICE.to_rgba_u32()))
    let theme_panel_subtle = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
    let theme_glass_well = #(ScriptValue::from_color(fsociety_theme::VOID.with_alpha(0xaa)))
    let theme_glass_border_soft = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x14)))
    let theme_glass_button = #(ScriptValue::from_color(fsociety_theme::PANEL_RAISED.with_alpha(0xd8)))
    let theme_glass_icon = #(ScriptValue::from_color(fsociety_theme::PANEL_RAISED.with_alpha(0xc8)))
    let theme_transparent = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0x00)))
    let theme_press_wash = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x16)))
    let theme_steel = #(ScriptValue::from_color(fsociety_theme::STEEL.to_rgba_u32()))
    let theme_kicks_surface = #(ScriptValue::from_color(fsociety_theme::KICKS_SURFACE.to_rgba_u32()))
    let theme_kicks_raised = #(ScriptValue::from_color(fsociety_theme::KICKS_RAISED.to_rgba_u32()))
    let theme_kicks_studio = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
    let theme_kicks_steel_border = #(ScriptValue::from_color(fsociety_theme::STEEL.with_alpha(0x28)))
    let theme_kicks_volt = #(ScriptValue::from_color(fsociety_theme::KICKS_VOLT.to_rgba_u32()))
    let theme_kicks_mint = #(ScriptValue::from_color(fsociety_theme::KICKS_MINT.to_rgba_u32()))
    let theme_kicks_violet = #(ScriptValue::from_color(fsociety_theme::KICKS_VIOLET.to_rgba_u32()))
    let theme_kicks_violet_border = #(ScriptValue::from_color(fsociety_theme::KICKS_VIOLET.with_alpha(0x52)))

    let ShoesDropPreviewCard = RoundedView{
        width: 158
        height: 248
        show_bg: true
        flow: Overlay
        draw_bg +: {
            color: theme_kicks_surface
            border_color: theme_kicks_steel_border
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
                height: 156
                align: Align{x: 0.5 y: 0.5}
                show_bg: true
                draw_bg.color: theme_kicks_studio
                draw_bg.border_radius: 8.0
                dp_image := Image{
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
                spacing: 4
                padding: Inset{left: 10 right: 10 top: 2 bottom: 8}
                dp_stock := Label{
                    width: Fill
                    height: 16
                    draw_text +: {
                        color: theme_kicks_mint
                        text_style: theme.font_code{font_size: 11.0}
                    }
                }
                dp_name := Label{
                    width: Fill
                    height: 36
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 12.0}
                    }
                }
                dp_price := Label{
                    width: Fill
                    height: 18
                    draw_text +: {
                        color: theme_kicks_volt
                        text_style: theme.font_code{font_size: 14.0}
                    }
                }
            }
        }
        dp_open := Button{
            text: ""
            width: Fill
            height: Fill
            a11y: {role: Button label: "Inspect preview shoe"}
            draw_bg +: {
                color: theme_transparent
                color_hover: theme_press_wash
                color_down: theme_press_wash
                border_color: theme_transparent
                border_color_hover: theme_transparent
                border_color_down: theme_transparent
                border_size: 0.0
                border_radius: 12.0
            }
        }
    }

    mod.widgets.BagPortalBase = #(BagPortalWidget::register_widget(vm))
    mod.widgets.BagPortal = set_type_default() do mod.widgets.BagPortalBase{
        width: Fill
        height: Fill
        flow: Down

        bag_portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            BagRow := View{
                width: Fill
                height: 172
                padding: Inset{bottom: 12}

                RoundedView{
                    width: Fill
                    height: 160
                    show_bg: true
                    flow: Down
                    spacing: 8
                    padding: Inset{left: 10 right: 10 top: 10 bottom: 10}
                    draw_bg +: {
                        color: theme_panel
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 12.0
                    }
                    View{
                        width: Fill
                        height: 86
                        flow: Right
                        spacing: 10
                        align: Align{y: 0.5}
                        RoundedView{
                            width: 64
                            height: 86
                            align: Align{x: 0.5 y: 0.5}
                            show_bg: true
                            draw_bg.color: theme_panel_subtle
                            draw_bg.border_radius: 8.0
                            bag_row_image := Image{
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
                            spacing: 4
                            View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 6
                                align: Align{y: 0.0}
                                bag_row_details := Label{
                                    width: Fill
                                    height: 52
                                    draw_text +: {
                                        color: theme_paper
                                        text_style: theme.font_regular{font_size: 13.0}
                                    }
                                }
                                bag_row_remove := Button{
                                    text: ""
                                    width: 44
                                    height: 44
                                    padding: Inset{left: 0 right: 0}
                                    a11y: {role: Button label: "Remove from bag"}
                                    draw_bg +: {
                                        color: theme_glass_icon
                                        border_color: theme_glass_border_soft
                                        border_size: 0.5
                                        border_radius: 22.0
                                    }
                                    draw_icon +: {
                                        svg: crate_resource("self:resources/icon-close.svg")
                                        color: theme_steel
                                    }
                                }
                            }
                            bag_row_line_total := Label{
                                width: Fill
                                height: 20
                                draw_text +: {
                                    color: theme_signal_price
                                    text_style: theme.font_code{font_size: 14.0}
                                }
                            }
                        }
                    }
                    View{
                        width: Fill
                        height: 44
                        flow: Right
                        spacing: 6
                        align: Align{y: 0.5}
                        bag_row_minus := Button{
                            text: "-"
                            width: 44
                            height: 44
                            padding: Inset{left: 0 right: 0}
                            a11y: {role: Button label: "Decrease quantity"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 16.0}
                            }
                        }
                        bag_row_qty := Label{
                            text: "1"
                            width: 24
                            align: Align{x: 0.5 y: 0.5}
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_code{font_size: 14.0}
                            }
                        }
                        bag_row_plus := Button{
                            text: "+"
                            width: 44
                            height: 44
                            padding: Inset{left: 0 right: 0}
                            a11y: {role: Button label: "Increase quantity"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 16.0}
                            }
                        }
                        Filler{}
                        bag_row_save := Button{
                            text: "Save"
                            width: 64
                            height: 44
                            padding: Inset{left: 8 right: 8}
                            a11y: {role: Button label: "Save item for later"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 12.0}
                            }
                        }
                        bag_row_open := Button{
                            text: "View"
                            width: 64
                            height: 44
                            padding: Inset{left: 8 right: 8}
                            a11y: {role: Button label: "View product details"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 12.0}
                            }
                        }
                    }
                }
            }
        }
    }

    mod.widgets.WishlistPortalBase = #(WishlistPortalWidget::register_widget(vm))
    mod.widgets.WishlistPortal = set_type_default() do mod.widgets.WishlistPortalBase{
        width: Fill
        height: Fill
        flow: Down

        wishlist_portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            WishlistRow := View{
                width: Fill
                height: 138
                padding: Inset{bottom: 12}

                RoundedView{
                    width: Fill
                    height: 126
                    show_bg: true
                    flow: Right
                    spacing: 10
                    padding: Inset{left: 10 right: 10 top: 10 bottom: 10}
                    align: Align{y: 0.5}
                    draw_bg +: {
                        color: theme_panel
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 12.0
                    }
                    RoundedView{
                        width: 72
                        height: 96
                        align: Align{x: 0.5 y: 0.5}
                        show_bg: true
                        draw_bg.color: theme_panel_subtle
                        draw_bg.border_radius: 8.0
                        wish_row_image := Image{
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
                        spacing: 6
                        wish_row_details := Label{
                            width: Fill
                            height: 54
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_regular{font_size: 13.0}
                            }
                        }
                        View{
                            width: Fill
                            height: 44
                            flow: Right
                            spacing: 8
                            align: Align{y: 0.5}
                            wish_row_open := Button{
                                text: "Open piece"
                                width: Fill
                                height: 44
                                padding: Inset{left: 12 right: 12}
                                a11y: {role: Button label: "Open saved piece"}
                                draw_bg +: {
                                    color: theme_glass_button
                                    border_color: theme_glass_border_soft
                                    border_size: 0.5
                                    border_radius: 10.0
                                }
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 12.0}
                                }
                            }
                            wish_row_remove := Button{
                                text: ""
                                width: 44
                                height: 44
                                padding: Inset{left: 0 right: 0}
                                a11y: {role: Button label: "Remove from saved"}
                                draw_bg +: {
                                    color: theme_glass_icon
                                    border_color: theme_glass_border_soft
                                    border_size: 0.5
                                    border_radius: 10.0
                                }
                                draw_icon +: {
                                    svg: crate_resource("self:resources/icon-close.svg")
                                    color: theme_steel
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    mod.widgets.ShoesGridPortalBase = #(ShoesGridPortalWidget::register_widget(vm))
    mod.widgets.ShoesGridPortal = set_type_default() do mod.widgets.ShoesGridPortalBase{
        width: Fill
        height: Fill
        flow: Down

        shoes_portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            ShoesHeader := View{
                width: Fill
                height: Fit
                flow: Down
                spacing: 12
                padding: Inset{bottom: 12}

                View{
                    width: Fill
                    height: 360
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
                            Label{text: "● FOOTWEAR VAULT" width: Fit draw_text +: {color: theme_kicks_mint text_style: theme.font_code{font_size: 11.0}}}
                            Filler{}
                            Label{text: "SECTOR 08 // 024" width: Fit draw_text +: {color: theme_kicks_volt text_style: theme.font_code{font_size: 11.0}}}
                        }
                        View{
                            width: Fill
                            height: Fit
                            flow: Down
                            padding: Inset{top: 6}
                            spacing: 2
                            Label{text: "STEP LOUD." width: Fill draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 34.0}}}
                            Label{text: "Edition sneakers & studio drops" width: Fill draw_text +: {color: theme_steel text_style: theme.font_regular{font_size: 12.0}}}
                        }
                        Filler{}
                    }
                    kicks_mascot_art := View{
                        width: Fill
                        height: Fill
                        new_batch: true
                        align: Align{x: 0.5 y: 1.0}
                        padding: Inset{bottom: 6}
                        kicks_mascot_image := LiveMascot{
                            width: 280
                            height: 280
                            kicks_mode: true
                            directions_src: crate_resource("self:resources/shoes-directions.webp")
                            reactions_src: crate_resource("self:resources/shoes-reactions.webp")
                            accent: theme_kicks_volt
                        }
                    }
                }

                kicks_mascot_dock := RoundedView{
                    width: Fill
                    height: Fit
                    show_bg: true
                    padding: Inset{top: 10 bottom: 10 left: 16 right: 12}
                    align: Align{y: 0.5}
                    flow: Right
                    spacing: 10
                    draw_bg +: {
                        color: theme_kicks_surface
                        border_color: theme_glass_border_soft
                        border_size: 1.0
                        border_radius: 26.0
                    }
                    View{
                        width: Fill
                        height: Fit
                        flow: Down
                        spacing: 2
                        Label{text: "KAIYO · SNEAKER LAB" width: Fit draw_text +: {color: theme_kicks_volt text_style: theme.font_code{font_size: 11.0}}}
                        kicks_mascot_status := Label{
                            text: "Tap Kaiyo to flex sneakers"
                            width: Fill
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_regular{font_size: 12.0}
                            }
                        }
                    }
                    kicks_boop_button := Button{
                        text: "Flex ↻"
                        width: Fit
                        height: 48
                        padding: Inset{left: 16 right: 16}
                        draw_bg +: {
                            color: theme_kicks_raised
                            border_color: theme_kicks_steel_border
                            border_size: 0.5
                            border_radius: 10.0
                        }
                        draw_text +: {
                            color: theme_paper
                            text_style: theme.font_bold{font_size: 12.0}
                        }
                    }
                }

                shoes_lead_card := View{
                    visible: false
                    width: Fill
                    height: 356
                    new_batch: true
                    flow: Overlay
                    kicks_spotlight_bg := KicksSpotlight{}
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
                            Label{text: "FLAGSHIP SPOTLIGHT" width: Fit draw_text +: {color: theme_kicks_volt text_style: theme.font_code{font_size: 11.0}}}
                            Filler{}
                            View{
                                width: 116
                                height: 22
                                flow: Overlay
                                shoes_lead_badge := UrgencyBadge{width: Fill height: Fill}
                                View{
                                    width: Fill
                                    height: Fill
                                    padding: Inset{left: 15 right: 8}
                                    align: Align{x: 0.5 y: 0.5}
                                    shoes_lead_stock := Label{text: "In Stock" width: Fit draw_text +: {color: theme_kicks_mint text_style: theme.font_code{font_size: 11.0}}}
                                }
                            }
                        }
                        RoundedView{
                            width: Fill
                            height: 196
                            align: Align{x: 0.5 y: 0.5}
                            show_bg: true
                            draw_bg.color: theme_kicks_studio
                            draw_bg.border_radius: 8.0
                            shoes_lead_image := Image{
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
                            spacing: 10
                            align: Align{y: 0.5}
                            View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 2
                                shoes_lead_name := Label{text: "" width: Fill draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 16.0}}}
                                shoes_lead_sub := Label{text: "" width: Fill draw_text +: {color: theme_steel text_style: theme.font_regular{font_size: 12.0}}}
                                shoes_lead_price := Label{text: "" width: Fit draw_text +: {color: theme_kicks_volt text_style: theme.font_code{font_size: 16.0}}}
                            }
                            shoes_lead_open := Button{
                                text: "Inspect →"
                                width: Fit
                                height: 48
                                padding: Inset{left: 16 right: 16}
                                draw_bg +: {
                                    color: theme_kicks_raised
                                    border_color: theme_kicks_steel_border
                                    border_size: 0.5
                                    border_radius: 10.0
                                }
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 12.0}
                                }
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
                        Label{text: "Latest drops" width: Fit draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 16.0}}}
                        Filler{}
                        shoes_carousel_counter := Label{text: "Preview · all below" width: Fit draw_text +: {color: theme_steel text_style: theme.font_code{font_size: 11.0}}}
                    }
                    shoes_carousel_scroll := View{
                        width: Fill
                        height: 256
                        new_batch: true
                        flow: Right
                        spacing: 10
                        padding: Inset{left: 2 right: 12 top: 2 bottom: 4}
                        clip_x: true
                        clip_y: true
                        scroll_bars: ScrollBars{
                            show_scroll_x: true
                            show_scroll_y: false
                            scroll_bar_x.drag_scrolling: true
                        }
                        shoes_drop_preview_0 := ShoesDropPreviewCard{}
                        shoes_drop_preview_1 := ShoesDropPreviewCard{}
                        shoes_drop_preview_2 := ShoesDropPreviewCard{}
                        shoes_drop_preview_3 := ShoesDropPreviewCard{}
                        shoes_drop_preview_4 := ShoesDropPreviewCard{}
                        shoes_drop_preview_5 := ShoesDropPreviewCard{}
                        shoes_drop_preview_6 := ShoesDropPreviewCard{}
                        shoes_drop_preview_7 := ShoesDropPreviewCard{}
                    }
                }

                RoundedView{
                    width: Fill
                    height: Fit
                    show_bg: true
                    padding: Inset{top: 6 bottom: 6 left: 6 right: 6}
                    draw_bg +: {
                        color: theme_kicks_surface
                        border_color: theme_kicks_steel_border
                        border_size: 0.5
                        border_radius: 14.0
                    }
                    View{
                        width: Fill
                        height: 48
                        flow: Right
                        spacing: 6
                        shoes_filter_all := Button{text: "All" width: Fill height: 48 draw_bg +: {color: theme_kicks_raised border_color: theme_kicks_steel_border border_size: 0.5 border_radius: 10.0} draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 12.0}}}
                        shoes_filter_low := Button{text: "Low ↑" width: Fill height: 48 draw_bg +: {color: theme_kicks_raised border_color: theme_kicks_steel_border border_size: 0.5 border_radius: 10.0} draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 12.0}}}
                        shoes_filter_high := Button{text: "High ↓" width: Fill height: 48 draw_bg +: {color: theme_kicks_raised border_color: theme_kicks_steel_border border_size: 0.5 border_radius: 10.0} draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 12.0}}}
                        shoes_filter_stock := Button{text: "In stock" width: Fit height: 48 padding: Inset{left: 12 right: 12} draw_bg +: {color: theme_kicks_raised border_color: theme_kicks_steel_border border_size: 0.5 border_radius: 10.0} draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 12.0}}}
                    }
                }

                shoes_status := Label{
                    text: "Syncing Footwear Vault…"
                    width: Fill
                    draw_text +: {
                        color: theme_steel
                        text_style: theme.font_regular{font_size: 12.0}
                    }
                }

                shoes_retry_button := Button{
                    visible: false
                    text: "Retry Footwear Vault"
                    width: Fill
                    height: 48
                    draw_bg +: {
                        color: theme_kicks_raised
                        border_color: theme_kicks_steel_border
                        border_size: 0.5
                        border_radius: 10.0
                    }
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 12.0}
                    }
                }

                shoes_empty_card := RoundedView{
                    visible: false
                    width: Fill
                    height: Fit
                    show_bg: true
                    flow: Down
                    spacing: 12
                    padding: Inset{top: 16 bottom: 16 left: 16 right: 16}
                    draw_bg +: {
                        color: theme_kicks_surface
                        border_color: theme_kicks_steel_border
                        border_size: 0.5
                        border_radius: 12.0
                    }
                    Label{text: "FOOTWEAR ARCHIVE" width: Fit draw_text +: {color: theme_kicks_mint text_style: theme.font_code{font_size: 11.0}}}
                    shoes_empty_title := Label{text: "Vault awaiting next drop" width: Fill draw_text +: {color: theme_paper text_style: theme.font_bold{font_size: 20.0}}}
                    shoes_empty_body := Label{text: "Footwear releases added to Foot Wears appear here automatically." width: Fill draw_text +: {color: theme_steel text_style: theme.font_regular{font_size: 14.0}}}
                    View{
                        width: Fill
                        height: 48
                        flow: Right
                        spacing: 8
                        shoes_empty_browse_button := Button{
                            text: "Browse shop →"
                            width: Fill
                            height: 48
                            draw_bg +: {
                                color: theme_kicks_raised
                                border_color: theme_kicks_steel_border
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 12.0}
                            }
                        }
                        shoes_empty_refresh_button := Button{
                            text: "Refresh ↻"
                            width: Fit
                            height: 48
                            padding: Inset{left: 16 right: 16}
                            draw_bg +: {
                                color: theme_kicks_raised
                                border_color: theme_kicks_steel_border
                                border_size: 0.5
                                border_radius: 10.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 12.0}
                            }
                        }
                    }
                }
            }

            ShoesRow := View{
                width: Fill
                height: 292
                flow: Right
                spacing: 12
                padding: Inset{bottom: 12}

                shoes_left_card := RoundedView{
                    width: Fill
                    height: 280
                    show_bg: true
                    flow: Overlay
                    draw_bg +: {
                        color: theme_kicks_surface
                        border_color: theme_kicks_steel_border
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
                            height: 184
                            show_bg: true
                            align: Align{x: 0.5 y: 0.5}
                            draw_bg.color: theme_kicks_studio
                            draw_bg.border_radius: 8.0
                            shoes_left_image := Image{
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
                            spacing: 4
                            padding: Inset{left: 10 right: 10 top: 2 bottom: 8}
                            shoes_left_name := Label{
                                width: Fill
                                height: 36
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 14.0}
                                }
                            }
                            shoes_left_price := Label{
                                width: Fill
                                height: 18
                                draw_text +: {
                                    color: theme_kicks_volt
                                    text_style: theme.font_code{font_size: 14.0}
                                }
                            }
                            shoes_left_meta := Label{
                                width: Fill
                                height: 16
                                draw_text +: {
                                    color: theme_kicks_mint
                                    text_style: theme.font_code{font_size: 11.0}
                                }
                            }
                        }
                    }
                    shoes_left_open := Button{
                        text: ""
                        width: Fill
                        height: Fill
                        a11y: {role: Button label: "Inspect shoe"}
                        draw_bg +: {
                            color: theme_transparent
                            color_hover: theme_press_wash
                            color_down: theme_press_wash
                            border_color: theme_transparent
                            border_color_hover: theme_transparent
                            border_color_down: theme_transparent
                            border_size: 0.0
                            border_radius: 12.0
                        }
                    }
                }

                shoes_right_card := RoundedView{
                    width: Fill
                    height: 280
                    show_bg: true
                    flow: Overlay
                    draw_bg +: {
                        color: theme_kicks_surface
                        border_color: theme_kicks_steel_border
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
                            height: 184
                            show_bg: true
                            align: Align{x: 0.5 y: 0.5}
                            draw_bg.color: theme_kicks_studio
                            draw_bg.border_radius: 8.0
                            shoes_right_image := Image{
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
                            spacing: 4
                            padding: Inset{left: 10 right: 10 top: 2 bottom: 8}
                            shoes_right_name := Label{
                                width: Fill
                                height: 36
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 14.0}
                                }
                            }
                            shoes_right_price := Label{
                                width: Fill
                                height: 18
                                draw_text +: {
                                    color: theme_kicks_volt
                                    text_style: theme.font_code{font_size: 14.0}
                                }
                            }
                            shoes_right_meta := Label{
                                width: Fill
                                height: 16
                                draw_text +: {
                                    color: theme_kicks_mint
                                    text_style: theme.font_code{font_size: 11.0}
                                }
                            }
                        }
                    }
                    shoes_right_open := Button{
                        text: ""
                        width: Fill
                        height: Fill
                        a11y: {role: Button label: "Inspect shoe"}
                        draw_bg +: {
                            color: theme_transparent
                            color_hover: theme_press_wash
                            color_down: theme_press_wash
                            border_color: theme_transparent
                            border_color_hover: theme_transparent
                            border_color_down: theme_transparent
                            border_size: 0.0
                            border_radius: 12.0
                        }
                    }
                }
            }
        }
    }

    mod.widgets.RealityTopicsPortalBase = #(RealityTopicsPortalWidget::register_widget(vm))
    mod.widgets.RealityTopicsPortal = set_type_default() do mod.widgets.RealityTopicsPortalBase{
        width: Fill
        height: Fill
        flow: Down

        reality_topics_portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            RealityTopicsHeader := View{
                width: Fill
                height: Fit
                flow: Down
                spacing: 10
                padding: Inset{bottom: 10}

                Label{
                    text: "REALITY / THE CURIOUS SIDE"
                    width: Fill
                    draw_text +: {
                        color: theme_signal
                        text_style: theme.font_code{font_size: 11.0}
                    }
                }
                Label{
                    text: "Explore how people and the world actually work."
                    width: Fill
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 20.0}
                    }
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
                            Label{text: "● REALITY · TELEMETRY" width: Fit draw_text +: {color: theme_signal_price text_style: theme.font_code{font_size: 11.0}}}
                            Filler{}
                            Label{text: "LIVE 2.5D RIG" width: Fit draw_text +: {color: theme_steel text_style: theme.font_code{font_size: 11.0}}}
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
                reality_status := Label{
                    text: "Reality topics will appear here."
                    width: Fill
                    draw_text +: {
                        color: theme_steel
                        text_style: theme.font_regular{font_size: 12.0}
                    }
                }
                reality_mascot_dock := RoundedView{
                    width: Fill
                    height: Fit
                    show_bg: true
                    padding: Inset{top: 10 bottom: 10 left: 16 right: 12}
                    align: Align{y: 0.5}
                    flow: Right
                    spacing: 10
                    draw_bg +: {
                        color: theme_glass_well
                        border_color: theme_glass_border_soft
                        border_size: 1.0
                        border_radius: 26.0
                    }
                    View{
                        width: Fill
                        height: Fit
                        flow: Down
                        spacing: 2
                        Label{text: "REALITY · SYSTEM MONITOR" width: Fit draw_text +: {color: theme_signal_price text_style: theme.font_code{font_size: 11.0}}}
                        reality_mascot_status := Label{
                            text: "The Reality companion is listening."
                            width: Fill
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_regular{font_size: 12.0}
                            }
                        }
                    }
                    reality_boop_button := Button{
                        text: "Ping ↻"
                        width: Fit
                        height: 48
                        padding: Inset{left: 16 right: 16}
                        draw_bg +: {
                            color: theme_glass_button
                            border_color: theme_glass_border_soft
                            border_size: 0.5
                            border_radius: 10.0
                        }
                        draw_text +: {
                            color: theme_paper
                            text_style: theme.font_bold{font_size: 12.0}
                        }
                    }
                }
                Label{
                    text: "ALL TOPICS"
                    width: Fill
                    draw_text +: {
                        color: theme_signal
                        text_style: theme.font_code{font_size: 11.0}
                    }
                }
            }

            RealityTopicRow := View{
                width: Fill
                height: 60
                padding: Inset{bottom: 8}

                reality_topic_row_btn := Button{
                    text: ""
                    width: Fill
                    height: 52
                    a11y: {role: Button label: "Open Reality topic"}
                    draw_bg +: {
                        color: theme_glass_button
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 12.0
                    }
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 14.0}
                    }
                }
            }

            RealityTopicsFooter := View{
                width: Fill
                height: 60
                padding: Inset{top: 4 bottom: 8}

                all_concepts_button := Button{
                    text: "Explore all concepts"
                    width: Fill
                    height: 48
                    draw_bg +: {
                        color: theme_panel
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 10.0
                    }
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 14.0}
                    }
                }
            }
        }
    }

    mod.widgets.RealityConceptsPortalBase = #(RealityConceptsPortalWidget::register_widget(vm))
    mod.widgets.RealityConceptsPortal = set_type_default() do mod.widgets.RealityConceptsPortalBase{
        width: Fill
        height: Fill
        flow: Down

        reality_concepts_portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            RealityConceptRow := View{
                width: Fill
                height: 76
                padding: Inset{bottom: 8}

                reality_concept_row_btn := Button{
                    text: ""
                    width: Fill
                    height: 68
                    a11y: {role: Button label: "Open Reality concept"}
                    draw_bg +: {
                        color: theme_glass_button
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 12.0
                    }
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 14.0}
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn load_row_image(
    cx: &mut Cx,
    row_item: &WidgetRef,
    img_id: &[LiveId],
    loader: Option<&ImageLoader>,
    url_cache: &mut HashMap<(usize, u8), String>,
    requested_urls: &mut HashSet<String>,
    cache_key: (usize, u8),
    url: Option<&str>,
    priority: ImagePriority,
) {
    let Some(url) = url else {
        return;
    };
    let same_url = url_cache.get(&cache_key).map(String::as_str) == Some(url);
    if same_url {
        return;
    }
    if let Some(loader) = loader {
        if let Some(bytes) = loader.cached_bytes(url) {
            if !bytes.is_empty()
                && row_item
                    .image(cx, img_id)
                    .load_image_from_data_async(cx, Path::new(url), bytes)
                    .is_ok()
            {
                crate::perf::record_decode();
                requested_urls.remove(url);
                url_cache.insert(cache_key, url.to_owned());
            }
        } else if requested_urls.insert(url.to_owned()) {
            let _ = loader.load_with_priority(url.to_owned(), priority);
        }
    }
}

// ---------------------------------------------------------------------------
// BagPortal
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BagPortalAction {
    Remove(String),
    StepQuantity(String, i32),
    SaveForLater(String),
    OpenProduct(String),
    None,
}

#[derive(Clone, PartialEq, Eq)]
struct BagRowCache {
    details: String,
    line_total: String,
    qty: String,
    minus_disabled: bool,
    plus_disabled: bool,
}

#[derive(Script, ScriptHook, Widget)]
pub struct BagPortalWidget {
    #[deref]
    view: View,
    #[rust]
    items: Vec<CartItem>,
    #[rust]
    max_quantities: HashMap<String, u32>,
    #[rust]
    image_loader: Option<ImageLoader>,
    #[rust]
    url_cache: HashMap<(usize, u8), String>,
    #[rust]
    requested_urls: HashSet<String>,
    #[rust]
    text_cache: HashMap<usize, BagRowCache>,
}

impl BagPortalWidget {
    pub fn set_data(
        &mut self,
        cx: &mut Cx,
        items: Vec<CartItem>,
        max_quantities: HashMap<String, u32>,
    ) {
        self.items = items;
        self.max_quantities = max_quantities;
        self.view.redraw(cx);
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> BagPortalAction {
        let list = self.view.portal_list(cx, ids!(bag_portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            let Some(item) = self.items.get(row_idx) else {
                continue;
            };
            if row_item.button(cx, ids!(bag_row_remove)).clicked(actions) {
                return BagPortalAction::Remove(item.id.clone());
            }
            if row_item.button(cx, ids!(bag_row_minus)).clicked(actions) {
                return BagPortalAction::StepQuantity(item.id.clone(), -1);
            }
            if row_item.button(cx, ids!(bag_row_plus)).clicked(actions) {
                return BagPortalAction::StepQuantity(item.id.clone(), 1);
            }
            if row_item.button(cx, ids!(bag_row_save)).clicked(actions) {
                return BagPortalAction::SaveForLater(item.id.clone());
            }
            if row_item.button(cx, ids!(bag_row_open)).clicked(actions) {
                return BagPortalAction::OpenProduct(item.id.clone());
            }
        }
        BagPortalAction::None
    }
}

impl Widget for BagPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let count = self.items.len();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, count);
                let first_visible = list.first_id();
                while let Some(row_idx) = list.next_visible_item(cx) {
                    let Some(entry) = self.items.get(row_idx) else {
                        continue;
                    };
                    let priority = if row_idx <= first_visible.saturating_add(3) {
                        ImagePriority::Visible
                    } else {
                        ImagePriority::Prefetch
                    };
                    let row_item = list.item(cx, row_idx, id!(BagRow));
                    let size = entry
                        .size
                        .as_ref()
                        .map(|s| format!(" · {}", cart_size_label(s)))
                        .unwrap_or_default();
                    let details =
                        format!("{}\n{} {}{}", entry.name, entry.currency, entry.price, size);
                    let line_total = format!("LINE · {}", bag_line_total_text(entry));
                    let qty = entry.quantity.to_string();
                    let max_qty = self.max_quantities.get(&entry.id).copied().unwrap_or(99);
                    let minus_disabled = entry.quantity <= 1;
                    let plus_disabled = entry.quantity >= max_qty;
                    let prev = self.text_cache.get(&row_idx);
                    if prev.is_none_or(|c| c.details != details) {
                        row_item
                            .label(cx, ids!(bag_row_details))
                            .set_text(cx, &details);
                    }
                    if prev.is_none_or(|c| c.line_total != line_total) {
                        row_item
                            .label(cx, ids!(bag_row_line_total))
                            .set_text(cx, &line_total);
                    }
                    if prev.is_none_or(|c| c.qty != qty) {
                        row_item.label(cx, ids!(bag_row_qty)).set_text(cx, &qty);
                    }
                    if prev.is_none_or(|c| c.minus_disabled != minus_disabled) {
                        row_item
                            .widget(cx, ids!(bag_row_minus))
                            .set_disabled(cx, minus_disabled);
                    }
                    if prev.is_none_or(|c| c.plus_disabled != plus_disabled) {
                        row_item
                            .widget(cx, ids!(bag_row_plus))
                            .set_disabled(cx, plus_disabled);
                    }
                    self.text_cache.insert(
                        row_idx,
                        BagRowCache {
                            details,
                            line_total,
                            qty,
                            minus_disabled,
                            plus_disabled,
                        },
                    );
                    load_row_image(
                        cx,
                        &row_item,
                        ids!(bag_row_image),
                        self.image_loader.as_ref(),
                        &mut self.url_cache,
                        &mut self.requested_urls,
                        (row_idx, 0),
                        entry.image.as_deref(),
                        priority,
                    );
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Shopping bag items");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

// ---------------------------------------------------------------------------
// WishlistPortal
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WishlistPortalAction {
    OpenProduct(String),
    Remove(String),
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct WishlistPortalWidget {
    #[deref]
    view: View,
    #[rust]
    items: Vec<WishlistItem>,
    #[rust]
    stock_notes: HashMap<String, String>,
    #[rust]
    image_loader: Option<ImageLoader>,
    #[rust]
    url_cache: HashMap<(usize, u8), String>,
    #[rust]
    requested_urls: HashSet<String>,
    #[rust]
    text_cache: HashMap<usize, String>,
}

impl WishlistPortalWidget {
    pub fn set_data(
        &mut self,
        cx: &mut Cx,
        items: Vec<WishlistItem>,
        stock_notes: HashMap<String, String>,
    ) {
        self.items = items;
        self.stock_notes = stock_notes;
        self.view.redraw(cx);
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> WishlistPortalAction {
        let list = self.view.portal_list(cx, ids!(wishlist_portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            let Some(item) = self.items.get(row_idx) else {
                continue;
            };
            if row_item.button(cx, ids!(wish_row_open)).clicked(actions) {
                return WishlistPortalAction::OpenProduct(item.id.clone());
            }
            if row_item.button(cx, ids!(wish_row_remove)).clicked(actions) {
                return WishlistPortalAction::Remove(item.id.clone());
            }
        }
        WishlistPortalAction::None
    }
}

impl Widget for WishlistPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let count = self.items.len();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, count);
                let first_visible = list.first_id();
                while let Some(row_idx) = list.next_visible_item(cx) {
                    let Some(entry) = self.items.get(row_idx) else {
                        continue;
                    };
                    let priority = if row_idx <= first_visible.saturating_add(4) {
                        ImagePriority::Visible
                    } else {
                        ImagePriority::Prefetch
                    };
                    let row_item = list.item(cx, row_idx, id!(WishlistRow));
                    let stock_note = self
                        .stock_notes
                        .get(&entry.id)
                        .map(String::as_str)
                        .unwrap_or("");
                    let details = format!(
                        "{}\n{} {} · {}{}",
                        entry.name, entry.currency, entry.price, entry.category_name, stock_note
                    );
                    if self.text_cache.get(&row_idx).map(String::as_str) != Some(details.as_str()) {
                        row_item
                            .label(cx, ids!(wish_row_details))
                            .set_text(cx, &details);
                        self.text_cache.insert(row_idx, details);
                    }
                    load_row_image(
                        cx,
                        &row_item,
                        ids!(wish_row_image),
                        self.image_loader.as_ref(),
                        &mut self.url_cache,
                        &mut self.requested_urls,
                        (row_idx, 0),
                        entry.image.as_deref(),
                        priority,
                    );
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Saved wishlist items");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

// ---------------------------------------------------------------------------
// ShoesGridPortal (Header with 3D stage, spotlight, preview rail + unbounded grid)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShoesPortalAction {
    OpenProduct(String),
    FilterMode(ShoesFilterMode),
    Retry,
    BrowseShop,
    Refresh,
    BoopMascot,
    MascotBooped(u32, bool),
    None,
}

#[derive(Clone, PartialEq, Eq)]
struct ShoesSlotCache {
    name: String,
    price: String,
    meta: String,
}

pub struct ShoesPortalState {
    pub items: Vec<Product>,
    pub filter_mode: ShoesFilterMode,
    pub show_badges: bool,
    pub mascots_enabled: bool,
    pub reduced_motion: bool,
    pub route_active: bool,
    pub loading: bool,
    pub has_error: bool,
    pub has_raw_items: bool,
    pub status_text: String,
    pub mascot_status_text: String,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ShoesGridPortalWidget {
    #[deref]
    view: View,
    #[rust]
    items: Vec<Product>,
    #[rust]
    filter_mode: ShoesFilterMode,
    #[rust]
    show_badges: bool,
    #[rust]
    mascots_enabled: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    route_active: bool,
    #[rust]
    loading: bool,
    #[rust]
    has_error: bool,
    #[rust]
    has_raw_items: bool,
    #[rust]
    status_text: String,
    #[rust]
    mascot_status_text: String,
    #[rust]
    image_loader: Option<ImageLoader>,
    #[rust]
    url_cache: HashMap<(usize, u8), String>,
    #[rust]
    requested_urls: HashSet<String>,
    #[rust]
    last_filter_mode: Option<ShoesFilterMode>,
    #[rust]
    text_cache: HashMap<(usize, bool), ShoesSlotCache>,
    #[rust]
    header_text_cache: HashMap<u8, String>,
}

impl ShoesGridPortalWidget {
    pub fn set_state(&mut self, cx: &mut Cx, state: ShoesPortalState) {
        let was_active = self.route_active;
        self.items = state.items;
        self.filter_mode = state.filter_mode;
        self.show_badges = state.show_badges;
        self.mascots_enabled = state.mascots_enabled;
        self.reduced_motion = state.reduced_motion;
        self.route_active = state.route_active;
        self.loading = state.loading;
        self.has_error = state.has_error;
        self.has_raw_items = state.has_raw_items;
        self.status_text = state.status_text;
        self.mascot_status_text = state.mascot_status_text;
        if was_active || self.route_active {
            self.view.redraw(cx);
        }
    }

    pub fn set_mascot_status(&mut self, cx: &mut Cx, text: String) {
        if self.mascot_status_text != text {
            self.mascot_status_text = text;
            if self.route_active {
                self.view.redraw(cx);
            }
        }
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn first_visible_row(&self, cx: &mut Cx) -> usize {
        self.view
            .portal_list(cx, ids!(shoes_portal))
            .borrow()
            .map(|l| l.first_id())
            .unwrap_or(0)
    }

    pub fn grid_row_count(&self) -> usize {
        self.items.len().div_ceil(2)
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> ShoesPortalAction {
        let drop_ids = [
            ids!(shoes_drop_preview_0),
            ids!(shoes_drop_preview_1),
            ids!(shoes_drop_preview_2),
            ids!(shoes_drop_preview_3),
            ids!(shoes_drop_preview_4),
            ids!(shoes_drop_preview_5),
            ids!(shoes_drop_preview_6),
            ids!(shoes_drop_preview_7),
        ];
        let list = self.view.portal_list(cx, ids!(shoes_portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            if row_idx == 0 {
                if row_item
                    .button(cx, ids!(kicks_boop_button))
                    .clicked(actions)
                {
                    let mascot = row_item.widget(cx, ids!(kicks_mascot_image));
                    let _ = crate::mascot::trigger_boop(cx, &mascot);
                    let stage = row_item.widget(cx, ids!(kicks_stage_bg));
                    crate::kicks_fx::trigger_kicks_stage_pulse(cx, &stage);
                    return ShoesPortalAction::BoopMascot;
                }
                if let Some((count, dizzy)) = crate::mascot::booped_action(
                    &row_item.widget(cx, ids!(kicks_mascot_image)),
                    actions,
                ) {
                    let stage = row_item.widget(cx, ids!(kicks_stage_bg));
                    crate::kicks_fx::trigger_kicks_stage_pulse(cx, &stage);
                    return ShoesPortalAction::MascotBooped(count, dizzy);
                }
                if row_item.button(cx, ids!(shoes_lead_open)).clicked(actions) {
                    if let Some(lead) = self.items.first() {
                        return ShoesPortalAction::OpenProduct(lead.slug.clone());
                    }
                }
                for (i, drop_id) in drop_ids.iter().enumerate() {
                    if row_item
                        .view(cx, *drop_id)
                        .button(cx, ids!(dp_open))
                        .clicked(actions)
                    {
                        if let Some(product) = self.items.get(i + 1) {
                            return ShoesPortalAction::OpenProduct(product.slug.clone());
                        }
                    }
                }
                for (btn_id, mode) in [
                    (ids!(shoes_filter_all), ShoesFilterMode::All),
                    (ids!(shoes_filter_low), ShoesFilterMode::PriceAsc),
                    (ids!(shoes_filter_high), ShoesFilterMode::PriceDesc),
                    (ids!(shoes_filter_stock), ShoesFilterMode::InStockOnly),
                ] {
                    if row_item.button(cx, btn_id).clicked(actions) {
                        return ShoesPortalAction::FilterMode(mode);
                    }
                }
                if row_item
                    .button(cx, ids!(shoes_retry_button))
                    .clicked(actions)
                {
                    return ShoesPortalAction::Retry;
                }
                if row_item
                    .button(cx, ids!(shoes_empty_browse_button))
                    .clicked(actions)
                {
                    return ShoesPortalAction::BrowseShop;
                }
                if row_item
                    .button(cx, ids!(shoes_empty_refresh_button))
                    .clicked(actions)
                {
                    return ShoesPortalAction::Refresh;
                }
                continue;
            }
            let grid_row = row_idx - 1;
            let left_idx = grid_row * 2;
            let right_idx = left_idx + 1;
            if let Some(p) = self.items.get(left_idx) {
                if row_item.button(cx, ids!(shoes_left_open)).clicked(actions) {
                    return ShoesPortalAction::OpenProduct(p.slug.clone());
                }
            }
            if let Some(p) = self.items.get(right_idx) {
                if row_item.button(cx, ids!(shoes_right_open)).clicked(actions) {
                    return ShoesPortalAction::OpenProduct(p.slug.clone());
                }
            }
        }
        ShoesPortalAction::None
    }

    fn set_header_label(
        header_cache: &mut HashMap<u8, String>,
        cx: &mut Cx,
        header: &WidgetRef,
        key: u8,
        id: &[LiveId],
        text: &str,
    ) {
        if header_cache.get(&key).map(String::as_str) != Some(text) {
            header.label(cx, id).set_text(cx, text);
            header_cache.insert(key, text.to_owned());
        }
    }

    fn bind_header(&mut self, cx: &mut Cx, header: &WidgetRef) {
        let active = self.route_active;
        let mascots = active && self.mascots_enabled;
        let rm = self.reduced_motion;

        let stage = header.widget(cx, ids!(kicks_stage_bg));
        crate::kicks_fx::set_kicks_stage_active(cx, &stage, active, rm);
        let mascot = header.widget(cx, ids!(kicks_mascot_image));
        crate::mascot::set_active_with_motion(cx, &mascot, mascots, rm);
        header
            .view(cx, ids!(kicks_mascot_art))
            .set_visible(cx, mascots);
        header
            .view(cx, ids!(kicks_mascot_dock))
            .set_visible(cx, mascots);
        header
            .widget(cx, ids!(kicks_mascot_status))
            .set_visible(cx, mascots);
        header
            .widget(cx, ids!(kicks_boop_button))
            .set_visible(cx, mascots);
        Self::set_header_label(
            &mut self.header_text_cache,
            cx,
            header,
            0,
            ids!(kicks_mascot_status),
            &self.mascot_status_text,
        );

        let spotlight = header.widget(cx, ids!(kicks_spotlight_bg));
        crate::kicks_fx::set_kicks_spotlight_active(cx, &spotlight, active, rm);
        let lead_badge = header.widget(cx, ids!(shoes_lead_badge));
        if let Some(lead) = self.items.first() {
            header
                .view(cx, ids!(shoes_lead_card))
                .set_visible(cx, active);
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                1,
                ids!(shoes_lead_name),
                &lead.name,
            );
            let sub = format!("{} · Edition Spotlight", lead.category.name);
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                2,
                ids!(shoes_lead_sub),
                &sub,
            );
            let price = format!("{} {}", lead.currency, lead.price);
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                3,
                ids!(shoes_lead_price),
                &price,
            );
            let stock = if self.show_badges {
                stock_summary(lead.stock)
            } else {
                "FEATURED".to_owned()
            };
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                4,
                ids!(shoes_lead_stock),
                &stock,
            );
            let tone = crate::kicks_fx::urgency_tone_for_stock(lead.stock, true, self.show_badges);
            crate::kicks_fx::set_urgency_badge(cx, &lead_badge, tone, active, rm);
            let lead_url = lead
                .images
                .iter()
                .min_by_key(|img| img.position)
                .map(|img| img.url.as_str());
            load_row_image(
                cx,
                header,
                ids!(shoes_lead_image),
                self.image_loader.as_ref(),
                &mut self.url_cache,
                &mut self.requested_urls,
                (0, 0),
                lead_url,
                ImagePriority::Visible,
            );
        } else {
            header
                .view(cx, ids!(shoes_lead_card))
                .set_visible(cx, false);
            crate::kicks_fx::set_urgency_badge(cx, &lead_badge, 0.0, false, rm);
        }

        // Horizontal preview rail (SHOES_DROP_PREVIEW_COUNT): full list renders below in ShoesRow.
        let total = self.items.len();
        let drop_count = total.saturating_sub(1).min(SHOES_DROP_PREVIEW_COUNT);
        header
            .view(cx, ids!(shoes_drop_section))
            .set_visible(cx, active && drop_count > 0);
        let counter = format!("PREVIEW {drop_count:02} / {total:02} · ALL BELOW");
        Self::set_header_label(
            &mut self.header_text_cache,
            cx,
            header,
            5,
            ids!(shoes_carousel_counter),
            &counter,
        );
        let drop_ids = [
            ids!(shoes_drop_preview_0),
            ids!(shoes_drop_preview_1),
            ids!(shoes_drop_preview_2),
            ids!(shoes_drop_preview_3),
            ids!(shoes_drop_preview_4),
            ids!(shoes_drop_preview_5),
            ids!(shoes_drop_preview_6),
            ids!(shoes_drop_preview_7),
        ];
        for (i, drop_id) in drop_ids.iter().enumerate() {
            let card = header.widget(cx, *drop_id);
            let product = self.items.get(i + 1);
            card.set_visible(cx, product.is_some());
            let Some(product) = product else {
                continue;
            };
            let stock = if self.show_badges {
                stock_summary(product.stock)
            } else {
                "READY".to_owned()
            };
            let price = format!("{} {}", product.currency, product.price);
            let base = 20u8 + (i as u8) * 3;
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                &card,
                base,
                ids!(dp_stock),
                &stock,
            );
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                &card,
                base + 1,
                ids!(dp_name),
                &product.name,
            );
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                &card,
                base + 2,
                ids!(dp_price),
                &price,
            );
            let url = product
                .images
                .iter()
                .min_by_key(|img| img.position)
                .map(|img| img.url.as_str());
            load_row_image(
                cx,
                &card,
                ids!(dp_image),
                self.image_loader.as_ref(),
                &mut self.url_cache,
                &mut self.requested_urls,
                (0, 1 + i as u8),
                url,
                ImagePriority::Prefetch,
            );
        }

        if self.last_filter_mode != Some(self.filter_mode) {
            self.last_filter_mode = Some(self.filter_mode);
            for (btn_id, mode) in [
                (ids!(shoes_filter_all), ShoesFilterMode::All),
                (ids!(shoes_filter_low), ShoesFilterMode::PriceAsc),
                (ids!(shoes_filter_high), ShoesFilterMode::PriceDesc),
                (ids!(shoes_filter_stock), ShoesFilterMode::InStockOnly),
            ] {
                header
                    .button(cx, btn_id)
                    .set_open(cx, self.filter_mode == mode);
            }
        }

        Self::set_header_label(
            &mut self.header_text_cache,
            cx,
            header,
            6,
            ids!(shoes_status),
            &self.status_text,
        );
        header
            .widget(cx, ids!(shoes_retry_button))
            .set_visible(cx, active && self.has_error && !self.has_raw_items);
        let show_empty = active && !self.loading && !self.has_error && self.items.is_empty();
        header
            .view(cx, ids!(shoes_empty_card))
            .set_visible(cx, show_empty);
        if show_empty {
            let (title, body) = if !self.has_raw_items {
                (
                    "VAULT AWAITING NEXT DROP",
                    "Pairs published to Foot Wears on the live store appear here automatically.",
                )
            } else {
                (
                    "NO IN-STOCK PAIRS MATCH FILTER",
                    "Switch to ALL above to browse archived and sold-out footwear silhouettes.",
                )
            };
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                7,
                ids!(shoes_empty_title),
                title,
            );
            Self::set_header_label(
                &mut self.header_text_cache,
                cx,
                header,
                8,
                ids!(shoes_empty_body),
                body,
            );
        }
    }

    fn bind_grid_slot(
        &mut self,
        cx: &mut Cx,
        row_item: &WidgetRef,
        grid_row: usize,
        is_right: bool,
        product: Option<&Product>,
        priority: ImagePriority,
    ) {
        let (card_id, img_id, name_id, price_id, meta_id) = if is_right {
            (
                ids!(shoes_right_card),
                ids!(shoes_right_image),
                ids!(shoes_right_name),
                ids!(shoes_right_price),
                ids!(shoes_right_meta),
            )
        } else {
            (
                ids!(shoes_left_card),
                ids!(shoes_left_image),
                ids!(shoes_left_name),
                ids!(shoes_left_price),
                ids!(shoes_left_meta),
            )
        };
        let card = row_item.view(cx, card_id);
        let Some(product) = product else {
            card.set_visible(cx, false);
            return;
        };
        card.set_visible(cx, true);
        let price = format!("{} {}", product.currency, product.price);
        let meta = if self.show_badges {
            stock_summary(product.stock)
        } else {
            "READY".to_owned()
        };
        let key = (grid_row, is_right);
        let prev = self.text_cache.get(&key);
        if prev.is_none_or(|c| c.name != product.name) {
            row_item.label(cx, name_id).set_text(cx, &product.name);
        }
        if prev.is_none_or(|c| c.price != price) {
            row_item.label(cx, price_id).set_text(cx, &price);
        }
        if prev.is_none_or(|c| c.meta != meta) {
            row_item.label(cx, meta_id).set_text(cx, &meta);
        }
        self.text_cache.insert(
            key,
            ShoesSlotCache {
                name: product.name.clone(),
                price,
                meta,
            },
        );
        let url = product
            .images
            .iter()
            .min_by_key(|img| img.position)
            .map(|img| img.url.as_str());
        load_row_image(
            cx,
            row_item,
            img_id,
            self.image_loader.as_ref(),
            &mut self.url_cache,
            &mut self.requested_urls,
            (grid_row + 1, u8::from(is_right)),
            url,
            priority,
        );
    }
}

impl Widget for ShoesGridPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let total_items = 1 + self.grid_row_count();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, total_items);
                let first_visible = list.first_id();
                while let Some(row_idx) = list.next_visible_item(cx) {
                    if row_idx >= total_items {
                        continue;
                    }
                    if row_idx == 0 {
                        let header = list.item(cx, 0, id!(ShoesHeader));
                        self.bind_header(cx, &header);
                        header.draw_all(cx, &mut Scope::empty());
                        continue;
                    }
                    let grid_row = row_idx - 1;
                    let priority = if row_idx <= first_visible.saturating_add(2) {
                        ImagePriority::Visible
                    } else {
                        ImagePriority::Prefetch
                    };
                    let row_item = list.item(cx, row_idx, id!(ShoesRow));
                    let left = self.items.get(grid_row * 2).cloned();
                    let right = self.items.get(grid_row * 2 + 1).cloned();
                    self.bind_grid_slot(cx, &row_item, grid_row, false, left.as_ref(), priority);
                    self.bind_grid_slot(cx, &row_item, grid_row, true, right.as_ref(), priority);
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Footwear vault grid");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

// ---------------------------------------------------------------------------
// RealityTopicsPortal (continuous scroll of ALL topics — zero pagination!)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealityTopicsAction {
    OpenTopic(String),
    ExploreAllConcepts,
    BoopMascot,
    MascotBooped(u32, bool),
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct RealityTopicsPortalWidget {
    #[deref]
    view: View,
    #[rust]
    topics: Vec<Domain>,
    #[rust]
    status_text: String,
    #[rust]
    mascot_status_text: String,
    #[rust]
    mascots_enabled: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    route_active: bool,
    #[rust]
    text_cache: HashMap<usize, String>,
    #[rust]
    header_cache: HashMap<u8, String>,
}

impl RealityTopicsPortalWidget {
    #[allow(clippy::too_many_arguments)]
    pub fn set_state(
        &mut self,
        cx: &mut Cx,
        topics: Vec<Domain>,
        status_text: String,
        mascot_status_text: String,
        mascots_enabled: bool,
        reduced_motion: bool,
        route_active: bool,
    ) {
        let was_active = self.route_active;
        self.topics = topics;
        self.status_text = status_text;
        self.mascot_status_text = mascot_status_text;
        self.mascots_enabled = mascots_enabled;
        self.reduced_motion = reduced_motion;
        self.route_active = route_active;
        if was_active || self.route_active {
            self.view.redraw(cx);
        }
    }

    pub fn set_mascot_status(&mut self, cx: &mut Cx, text: String) {
        if self.mascot_status_text != text {
            self.mascot_status_text = text;
            if self.route_active {
                self.view.redraw(cx);
            }
        }
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> RealityTopicsAction {
        let footer_idx = 1 + self.topics.len();
        let list = self.view.portal_list(cx, ids!(reality_topics_portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            if row_idx == 0 {
                if row_item
                    .button(cx, ids!(reality_boop_button))
                    .clicked(actions)
                {
                    let mascot = row_item.widget(cx, ids!(reality_mascot_image));
                    let _ = crate::mascot::trigger_boop(cx, &mascot);
                    let stage = row_item.widget(cx, ids!(reality_editorial_stage));
                    crate::kicks_fx::trigger_editorial_stage_pulse(cx, &stage);
                    return RealityTopicsAction::BoopMascot;
                }
                if let Some((count, dizzy)) = crate::mascot::booped_action(
                    &row_item.widget(cx, ids!(reality_mascot_image)),
                    actions,
                ) {
                    let stage = row_item.widget(cx, ids!(reality_editorial_stage));
                    crate::kicks_fx::trigger_editorial_stage_pulse(cx, &stage);
                    return RealityTopicsAction::MascotBooped(count, dizzy);
                }
                continue;
            }
            if row_idx == footer_idx {
                if row_item
                    .button(cx, ids!(all_concepts_button))
                    .clicked(actions)
                {
                    return RealityTopicsAction::ExploreAllConcepts;
                }
                continue;
            }
            if let Some(topic) = self.topics.get(row_idx - 1) {
                if row_item
                    .button(cx, ids!(reality_topic_row_btn))
                    .clicked(actions)
                {
                    return RealityTopicsAction::OpenTopic(topic.slug.clone());
                }
            }
        }
        RealityTopicsAction::None
    }
}

impl Widget for RealityTopicsPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let total_items = 2 + self.topics.len();
        let footer_idx = 1 + self.topics.len();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, total_items);
                while let Some(row_idx) = list.next_visible_item(cx) {
                    if row_idx >= total_items {
                        continue;
                    }
                    if row_idx == 0 {
                        let header = list.item(cx, 0, id!(RealityTopicsHeader));
                        let active = self.route_active;
                        let mascots = active && self.mascots_enabled;
                        header
                            .view(cx, ids!(reality_mascot_art))
                            .set_visible(cx, mascots);
                        header
                            .view(cx, ids!(reality_mascot_dock))
                            .set_visible(cx, mascots);
                        header
                            .widget(cx, ids!(reality_mascot_status))
                            .set_visible(cx, mascots);
                        header
                            .widget(cx, ids!(reality_boop_button))
                            .set_visible(cx, mascots);
                        let mascot = header.widget(cx, ids!(reality_mascot_image));
                        crate::mascot::set_active_with_motion(
                            cx,
                            &mascot,
                            mascots,
                            self.reduced_motion,
                        );
                        let stage = header.widget(cx, ids!(reality_editorial_stage));
                        crate::kicks_fx::set_editorial_stage_active(
                            cx,
                            &stage,
                            mascots,
                            self.reduced_motion,
                        );
                        if self.header_cache.get(&0).map(String::as_str)
                            != Some(self.status_text.as_str())
                        {
                            header
                                .label(cx, ids!(reality_status))
                                .set_text(cx, &self.status_text);
                            self.header_cache.insert(0, self.status_text.clone());
                        }
                        if self.header_cache.get(&1).map(String::as_str)
                            != Some(self.mascot_status_text.as_str())
                        {
                            header
                                .label(cx, ids!(reality_mascot_status))
                                .set_text(cx, &self.mascot_status_text);
                            self.header_cache.insert(1, self.mascot_status_text.clone());
                        }
                        header.draw_all(cx, &mut Scope::empty());
                        continue;
                    }
                    if row_idx == footer_idx {
                        let footer = list.item(cx, footer_idx, id!(RealityTopicsFooter));
                        footer.draw_all(cx, &mut Scope::empty());
                        continue;
                    }
                    let Some(topic) = self.topics.get(row_idx - 1) else {
                        continue;
                    };
                    let row_item = list.item(cx, row_idx, id!(RealityTopicRow));
                    if self.text_cache.get(&row_idx).map(String::as_str)
                        != Some(topic.name.as_str())
                    {
                        row_item
                            .button(cx, ids!(reality_topic_row_btn))
                            .set_text(cx, &topic.name);
                        self.text_cache.insert(row_idx, topic.name.clone());
                    }
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Reality topics");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

// ---------------------------------------------------------------------------
// RealityConceptsPortal (continuous scroll with paging append until API total)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RealityConceptsAction {
    OpenConcept(String),
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct RealityConceptsPortalWidget {
    #[deref]
    view: View,
    #[rust]
    concepts: Vec<ConceptSummary>,
    #[rust]
    text_cache: HashMap<usize, String>,
}

impl RealityConceptsPortalWidget {
    pub fn set_data(&mut self, cx: &mut Cx, concepts: Vec<ConceptSummary>) {
        self.concepts = concepts;
        self.view.redraw(cx);
    }

    pub fn first_visible_row(&self, cx: &mut Cx) -> usize {
        self.view
            .portal_list(cx, ids!(reality_concepts_portal))
            .borrow()
            .map(|l| l.first_id())
            .unwrap_or(0)
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> RealityConceptsAction {
        let list = self.view.portal_list(cx, ids!(reality_concepts_portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            if let Some(concept) = self.concepts.get(row_idx) {
                if row_item
                    .button(cx, ids!(reality_concept_row_btn))
                    .clicked(actions)
                {
                    return RealityConceptsAction::OpenConcept(concept.slug.clone());
                }
            }
        }
        RealityConceptsAction::None
    }
}

impl Widget for RealityConceptsPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let count = self.concepts.len();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, count);
                while let Some(row_idx) = list.next_visible_item(cx) {
                    let Some(concept) = self.concepts.get(row_idx) else {
                        continue;
                    };
                    let row_item = list.item(cx, row_idx, id!(RealityConceptRow));
                    let label = format!("{}\n{}", concept.title, concept.summary);
                    if self.text_cache.get(&row_idx).map(String::as_str) != Some(label.as_str()) {
                        row_item
                            .button(cx, ids!(reality_concept_row_btn))
                            .set_text(cx, &label);
                        self.text_cache.insert(row_idx, label);
                    }
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Reality concepts");
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

// ---------------------------------------------------------------------------
// Helpers called from App
// ---------------------------------------------------------------------------

pub(crate) fn set_bag_portal_loader(widget: &WidgetRef, loader: ImageLoader) {
    if let Some(mut p) = widget.borrow_mut::<BagPortalWidget>() {
        p.set_image_loader(loader);
    }
}

pub(crate) fn set_bag_portal_data(
    cx: &mut Cx,
    widget: &WidgetRef,
    items: Vec<CartItem>,
    max_quantities: HashMap<String, u32>,
) {
    if let Some(mut p) = widget.borrow_mut::<BagPortalWidget>() {
        p.set_data(cx, items, max_quantities);
    }
}

pub(crate) fn handle_bag_portal_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> BagPortalAction {
    widget
        .borrow_mut::<BagPortalWidget>()
        .map(|mut p| p.handle_actions(cx, actions))
        .unwrap_or(BagPortalAction::None)
}

pub(crate) fn set_wishlist_portal_loader(widget: &WidgetRef, loader: ImageLoader) {
    if let Some(mut p) = widget.borrow_mut::<WishlistPortalWidget>() {
        p.set_image_loader(loader);
    }
}

pub(crate) fn set_wishlist_portal_data(
    cx: &mut Cx,
    widget: &WidgetRef,
    items: Vec<WishlistItem>,
    stock_notes: HashMap<String, String>,
) {
    if let Some(mut p) = widget.borrow_mut::<WishlistPortalWidget>() {
        p.set_data(cx, items, stock_notes);
    }
}

pub(crate) fn handle_wishlist_portal_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> WishlistPortalAction {
    widget
        .borrow_mut::<WishlistPortalWidget>()
        .map(|mut p| p.handle_actions(cx, actions))
        .unwrap_or(WishlistPortalAction::None)
}

pub(crate) fn set_shoes_portal_loader(widget: &WidgetRef, loader: ImageLoader) {
    if let Some(mut p) = widget.borrow_mut::<ShoesGridPortalWidget>() {
        p.set_image_loader(loader);
    }
}

pub(crate) fn set_shoes_portal_state(cx: &mut Cx, widget: &WidgetRef, state: ShoesPortalState) {
    if let Some(mut p) = widget.borrow_mut::<ShoesGridPortalWidget>() {
        p.set_state(cx, state);
    }
}

pub(crate) fn set_shoes_portal_mascot_status(cx: &mut Cx, widget: &WidgetRef, text: String) {
    if let Some(mut p) = widget.borrow_mut::<ShoesGridPortalWidget>() {
        p.set_mascot_status(cx, text);
    }
}

pub(crate) fn shoes_portal_first_row(cx: &mut Cx, widget: &WidgetRef) -> usize {
    widget
        .borrow::<ShoesGridPortalWidget>()
        .map(|p| p.first_visible_row(cx))
        .unwrap_or(0)
}

pub(crate) fn handle_shoes_portal_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> ShoesPortalAction {
    widget
        .borrow_mut::<ShoesGridPortalWidget>()
        .map(|mut p| p.handle_actions(cx, actions))
        .unwrap_or(ShoesPortalAction::None)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn set_reality_topics_state(
    cx: &mut Cx,
    widget: &WidgetRef,
    topics: Vec<Domain>,
    status_text: String,
    mascot_status_text: String,
    mascots_enabled: bool,
    reduced_motion: bool,
    route_active: bool,
) {
    if let Some(mut p) = widget.borrow_mut::<RealityTopicsPortalWidget>() {
        p.set_state(
            cx,
            topics,
            status_text,
            mascot_status_text,
            mascots_enabled,
            reduced_motion,
            route_active,
        );
    }
}

pub(crate) fn set_reality_topics_mascot_status(cx: &mut Cx, widget: &WidgetRef, text: String) {
    if let Some(mut p) = widget.borrow_mut::<RealityTopicsPortalWidget>() {
        p.set_mascot_status(cx, text);
    }
}

pub(crate) fn handle_reality_topics_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> RealityTopicsAction {
    widget
        .borrow_mut::<RealityTopicsPortalWidget>()
        .map(|mut p| p.handle_actions(cx, actions))
        .unwrap_or(RealityTopicsAction::None)
}

pub(crate) fn set_reality_concepts_data(
    cx: &mut Cx,
    widget: &WidgetRef,
    concepts: Vec<ConceptSummary>,
) {
    if let Some(mut p) = widget.borrow_mut::<RealityConceptsPortalWidget>() {
        p.set_data(cx, concepts);
    }
}

pub(crate) fn reality_concepts_first_row(cx: &mut Cx, widget: &WidgetRef) -> usize {
    widget
        .borrow::<RealityConceptsPortalWidget>()
        .map(|p| p.first_visible_row(cx))
        .unwrap_or(0)
}

pub(crate) fn resume_shoes_animations(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(p) = widget.borrow::<ShoesGridPortalWidget>() {
        if !p.route_active {
            return;
        }
        let header = p
            .view
            .portal_list(cx, ids!(shoes_portal))
            .item(cx, 0, id!(ShoesHeader));
        let stage = header.widget(cx, ids!(kicks_stage_bg));
        crate::kicks_fx::resume_kicks_stage_if_active(cx, &stage);
        let mascot = header.widget(cx, ids!(kicks_mascot_image));
        crate::mascot::resume_if_active(cx, &mascot);
    }
}

pub(crate) fn resume_reality_animations(cx: &mut Cx, widget: &WidgetRef) {
    if let Some(p) = widget.borrow::<RealityTopicsPortalWidget>() {
        if !p.route_active {
            return;
        }
        let header = p.view.portal_list(cx, ids!(reality_topics_portal)).item(
            cx,
            0,
            id!(RealityTopicsHeader),
        );
        let mascot = header.widget(cx, ids!(reality_mascot_image));
        crate::mascot::resume_if_active(cx, &mascot);
        let stage = header.widget(cx, ids!(reality_editorial_stage));
        crate::kicks_fx::resume_editorial_stage_if_active(cx, &stage);
    }
}

pub(crate) fn notify_bag_portal_image_result(widget: &WidgetRef, url: &str) {
    if let Some(mut p) = widget.borrow_mut::<BagPortalWidget>() {
        p.requested_urls.remove(url);
    }
}

pub(crate) fn notify_wishlist_portal_image_result(widget: &WidgetRef, url: &str) {
    if let Some(mut p) = widget.borrow_mut::<WishlistPortalWidget>() {
        p.requested_urls.remove(url);
    }
}

pub(crate) fn notify_shoes_portal_image_result(widget: &WidgetRef, url: &str) {
    if let Some(mut p) = widget.borrow_mut::<ShoesGridPortalWidget>() {
        p.requested_urls.remove(url);
    }
}

pub(crate) fn handle_reality_concepts_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> RealityConceptsAction {
    widget
        .borrow_mut::<RealityConceptsPortalWidget>()
        .map(|mut p| p.handle_actions(cx, actions))
        .unwrap_or(RealityConceptsAction::None)
}
