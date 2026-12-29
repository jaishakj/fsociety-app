//! Virtualized 2-column Shop grid powered by Makepad `PortalList`.
//! Removes the old fixed 64-card cap so every product in the catalogue scrolls
//! with only visible rows (plus Makepad's viewport buffer) instantiated.

use crate::images::ImageLoader;
use fsociety_api::Product;
use makepad_widgets::*;
use std::path::Path;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    let theme_paper = #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_signal_price = #(ScriptValue::from_color(fsociety_theme::SIGNAL_PRICE.to_rgba_u32()))
    let theme_image_surface = #(ScriptValue::from_color(fsociety_theme::IMAGE_SURFACE.to_rgba_u32()))
    let theme_glass_border_soft = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x1a)))
    let theme_glass_button = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0xc8)))
    let theme_steel = #(ScriptValue::from_color(fsociety_theme::STEEL.to_rgba_u32()))

    mod.widgets.ShopGridPortalBase = #(ShopGridPortalWidget::register_widget(vm))
    mod.widgets.ShopGridPortal = set_type_default() do mod.widgets.ShopGridPortalBase{
        width: Fill
        height: Fill
        flow: Down

        portal := PortalList{
            width: Fill
            height: Fill
            flow: Down
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.997
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 240.0

            ShopRow := View{
                width: Fill
                height: 404
                flow: Right
                spacing: 10
                padding: Inset{bottom: 10}

                portal_left_card := RoundedView{
                    width: Fill
                    height: 394
                    new_batch: true
                    show_bg: true
                    flow: Down
                    spacing: 6
                    padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
                    draw_bg +: {
                        color: theme_panel
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 16.0
                    }
                    RoundedView{
                        width: Fill
                        height: 238
                        show_bg: true
                        align: Align{x: 0.5 y: 0.5}
                        padding: Inset{left: 4 right: 4 top: 4 bottom: 4}
                        draw_bg.color: theme_image_surface
                        draw_bg.border_radius: 12.0
                        portal_left_image := Image{
                            width: Fill
                            height: Fill
                            fit: ImageFit.Smallest
                            downscale_to_drawn_size: true
                        }
                    }
                    portal_left_name := Label{
                        width: Fill
                        height: 38
                        draw_text +: {
                            color: theme_paper
                            text_style: theme.font_bold{font_size: 12.5}
                        }
                    }
                    portal_left_price := Label{
                        width: Fill
                        height: 20
                        draw_text +: {
                            color: theme_signal_price
                            text_style: theme.font_bold{font_size: 14.0}
                        }
                    }
                    portal_left_meta := Label{
                        width: Fill
                        height: 18
                        draw_text +: {
                            color: theme_steel
                            text_style: theme.font_code{font_size: 11.0}
                        }
                    }
                    View{
                        width: Fill
                        height: 48
                        flow: Right
                        spacing: 6
                        portal_left_open := Button{
                            text: "VIEW"
                            width: Fill
                            height: 48
                            a11y: {role: Button label: "View product details"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 24.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 11.5}
                            }
                        }
                        portal_left_save := Button{
                            text: "SAVE"
                            width: 64
                            height: 48
                            a11y: {role: Button label: "Save or remove from wishlist"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 24.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 11.0}
                            }
                        }
                    }
                }

                portal_right_card := RoundedView{
                    width: Fill
                    height: 394
                    new_batch: true
                    show_bg: true
                    flow: Down
                    spacing: 6
                    padding: Inset{left: 8 right: 8 top: 8 bottom: 8}
                    draw_bg +: {
                        color: theme_panel
                        border_color: theme_glass_border_soft
                        border_size: 0.5
                        border_radius: 16.0
                    }
                    RoundedView{
                        width: Fill
                        height: 238
                        show_bg: true
                        align: Align{x: 0.5 y: 0.5}
                        padding: Inset{left: 4 right: 4 top: 4 bottom: 4}
                        draw_bg.color: theme_image_surface
                        draw_bg.border_radius: 12.0
                        portal_right_image := Image{
                            width: Fill
                            height: Fill
                            fit: ImageFit.Smallest
                            downscale_to_drawn_size: true
                        }
                    }
                    portal_right_name := Label{
                        width: Fill
                        height: 38
                        draw_text +: {
                            color: theme_paper
                            text_style: theme.font_bold{font_size: 12.5}
                        }
                    }
                    portal_right_price := Label{
                        width: Fill
                        height: 20
                        draw_text +: {
                            color: theme_signal_price
                            text_style: theme.font_bold{font_size: 14.0}
                        }
                    }
                    portal_right_meta := Label{
                        width: Fill
                        height: 18
                        draw_text +: {
                            color: theme_steel
                            text_style: theme.font_code{font_size: 11.0}
                        }
                    }
                    View{
                        width: Fill
                        height: 48
                        flow: Right
                        spacing: 6
                        portal_right_open := Button{
                            text: "VIEW"
                            width: Fill
                            height: 48
                            a11y: {role: Button label: "View product details"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 24.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 11.5}
                            }
                        }
                        portal_right_save := Button{
                            text: "SAVE"
                            width: 64
                            height: 48
                            a11y: {role: Button label: "Save or remove from wishlist"}
                            draw_bg +: {
                                color: theme_glass_button
                                border_color: theme_glass_border_soft
                                border_size: 0.5
                                border_radius: 24.0
                            }
                            draw_text +: {
                                color: theme_paper
                                text_style: theme.font_bold{font_size: 11.0}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShopPortalAction {
    OpenProduct(String),
    ToggleWishlist(String),
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ShopGridPortalWidget {
    #[deref]
    view: View,
    #[rust]
    items: Vec<Product>,
    #[rust]
    saved_ids: Vec<String>,
    #[rust]
    image_loader: Option<ImageLoader>,
    #[rust]
    row_urls: std::collections::HashMap<(usize, bool), String>,
}

impl ShopGridPortalWidget {
    pub fn set_data(&mut self, cx: &mut Cx, items: Vec<Product>, saved_ids: Vec<String>) {
        self.items = items;
        self.saved_ids = saved_ids;
        self.view.redraw(cx);
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn row_count(&self) -> usize {
        self.items.len().div_ceil(2)
    }

    pub fn first_visible_row(&self, cx: &mut Cx) -> usize {
        self.view
            .portal_list(cx, ids!(portal))
            .borrow()
            .map(|l| l.first_id())
            .unwrap_or(0)
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> ShopPortalAction {
        let list = self.view.portal_list(cx, ids!(portal));
        for (row_idx, row_item) in list.items_with_actions(actions) {
            let left_idx = row_idx * 2;
            let right_idx = left_idx + 1;
            if let Some(p) = self.items.get(left_idx) {
                if row_item.button(cx, ids!(portal_left_open)).clicked(actions) {
                    return ShopPortalAction::OpenProduct(p.slug.clone());
                }
                if row_item.button(cx, ids!(portal_left_save)).clicked(actions) {
                    return ShopPortalAction::ToggleWishlist(p.id.clone());
                }
            }
            if let Some(p) = self.items.get(right_idx) {
                if row_item
                    .button(cx, ids!(portal_right_open))
                    .clicked(actions)
                {
                    return ShopPortalAction::OpenProduct(p.slug.clone());
                }
                if row_item
                    .button(cx, ids!(portal_right_save))
                    .clicked(actions)
                {
                    return ShopPortalAction::ToggleWishlist(p.id.clone());
                }
            }
        }
        ShopPortalAction::None
    }

    fn bind_slot(
        &mut self,
        cx: &mut Cx,
        row_item: &WidgetRef,
        row_idx: usize,
        is_right: bool,
        product: Option<&Product>,
        priority: crate::images::ImagePriority,
    ) {
        let (card_id, img_id, name_id, price_id, meta_id, save_id) = if is_right {
            (
                ids!(portal_right_card),
                ids!(portal_right_image),
                ids!(portal_right_name),
                ids!(portal_right_price),
                ids!(portal_right_meta),
                ids!(portal_right_save),
            )
        } else {
            (
                ids!(portal_left_card),
                ids!(portal_left_image),
                ids!(portal_left_name),
                ids!(portal_left_price),
                ids!(portal_left_meta),
                ids!(portal_left_save),
            )
        };
        let card = row_item.view(cx, card_id);
        let Some(product) = product else {
            card.set_visible(cx, false);
            return;
        };
        card.set_visible(cx, true);
        row_item.label(cx, name_id).set_text(cx, &product.name);
        row_item
            .label(cx, price_id)
            .set_text(cx, &format!("{} {}", product.currency, product.price));
        let stock_text = match product.stock {
            0 => "SOLD OUT".to_owned(),
            1..=3 => format!("ONLY {} LEFT", product.stock),
            _ => product.category.name.to_uppercase(),
        };
        row_item.label(cx, meta_id).set_text(cx, &stock_text);
        let saved = self.saved_ids.iter().any(|id| id == &product.id);
        row_item
            .button(cx, save_id)
            .set_text(cx, if saved { "SAVED" } else { "SAVE" });
        if let Some(url) = product
            .images
            .iter()
            .min_by_key(|img| img.position)
            .map(|img| img.url.as_str())
        {
            let key = (row_idx, is_right);
            let same_url = self.row_urls.get(&key).map(String::as_str) == Some(url);
            if !same_url {
                if let Some(loader) = self.image_loader.as_ref() {
                    if let Some(bytes) = loader.cached_bytes(url) {
                        if row_item
                            .image(cx, img_id)
                            .load_image_from_data_async(cx, Path::new(url), bytes)
                            .is_ok()
                        {
                            self.row_urls.insert(key, url.to_owned());
                        }
                    } else {
                        let _ = loader.load_with_priority(url.to_owned(), priority);
                    }
                }
            }
        }
    }
}

impl Widget for ShopGridPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let rows = self.row_count();
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, rows);
                let first_visible = list.first_id();
                while let Some(row_idx) = list.next_visible_item(cx) {
                    if row_idx >= rows {
                        continue;
                    }
                    let priority = if row_idx <= first_visible.saturating_add(2) {
                        crate::images::ImagePriority::Visible
                    } else {
                        crate::images::ImagePriority::Prefetch
                    };
                    let row_item = list.item(cx, row_idx, id!(ShopRow));
                    let left = self.items.get(row_idx * 2).cloned();
                    let right = self.items.get(row_idx * 2 + 1).cloned();
                    self.bind_slot(cx, &row_item, row_idx, false, left.as_ref(), priority);
                    self.bind_slot(cx, &row_item, row_idx, true, right.as_ref(), priority);
                    row_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(
            &mut node.name,
            "Shop product catalogue",
        );
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }
}

pub(crate) fn set_shop_portal_data(
    cx: &mut Cx,
    widget: &WidgetRef,
    items: Vec<Product>,
    saved_ids: Vec<String>,
) {
    if let Some(mut portal) = widget.borrow_mut::<ShopGridPortalWidget>() {
        portal.set_data(cx, items, saved_ids);
    }
}

pub(crate) fn set_shop_portal_loader(widget: &WidgetRef, loader: ImageLoader) {
    if let Some(mut portal) = widget.borrow_mut::<ShopGridPortalWidget>() {
        portal.set_image_loader(loader);
    }
}

pub(crate) fn handle_shop_portal_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> ShopPortalAction {
    widget
        .borrow_mut::<ShopGridPortalWidget>()
        .map(|mut portal| portal.handle_actions(cx, actions))
        .unwrap_or(ShopPortalAction::None)
}

pub(crate) fn shop_portal_first_row(cx: &mut Cx, widget: &WidgetRef) -> usize {
    widget
        .borrow::<ShopGridPortalWidget>()
        .map(|portal| portal.first_visible_row(cx))
        .unwrap_or(0)
}
