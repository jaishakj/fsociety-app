//! Virtualized 2-column Shop grid and category chip strip powered by Makepad `PortalList`.
//! Removes the old fixed 64-card cap and 7-category button cap so every product
//! and category in the catalogue scrolls with only visible items instantiated.

use crate::images::ImageLoader;
use fsociety_api::{Category, Product};
use makepad_widgets::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    let theme_paper = #(ScriptValue::from_color(fsociety_theme::PAPER.to_rgba_u32()))
    let theme_panel = #(ScriptValue::from_color(fsociety_theme::PANEL.to_rgba_u32()))
    let theme_signal = #(ScriptValue::from_color(fsociety_theme::SIGNAL.to_rgba_u32()))
    let theme_signal_price = #(ScriptValue::from_color(fsociety_theme::SIGNAL_PRICE.to_rgba_u32()))
    let theme_signal_dim = #(ScriptValue::from_color(fsociety_theme::SIGNAL_DIM.with_alpha(0xe8)))
    let theme_panel_subtle = #(ScriptValue::from_color(fsociety_theme::PANEL_SUBTLE.to_rgba_u32()))
    let theme_glass_border_soft = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x14)))
    let theme_glass_border_hover = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x40)))
    let theme_glass_button = #(ScriptValue::from_color(fsociety_theme::PANEL_RAISED.with_alpha(0xd8)))
    let theme_transparent = #(ScriptValue::from_color(fsociety_theme::GLASS_RAISED.with_alpha(0x00)))
    let theme_press_wash = #(ScriptValue::from_color(fsociety_theme::GLASS_EDGE_LIGHT.with_alpha(0x16)))
    let theme_save_pill = #(ScriptValue::from_color(fsociety_theme::VOID.with_alpha(0xa6)))
    let theme_steel = #(ScriptValue::from_color(fsociety_theme::STEEL.to_rgba_u32()))

    mod.widgets.CategoryStripPortalBase = #(CategoryStripPortalWidget::register_widget(vm))
    mod.widgets.CategoryStripPortal = set_type_default() do mod.widgets.CategoryStripPortalBase{
        width: Fill
        height: 48
        flow: Right

        cat_chip_portal := PortalList{
            width: Fill
            height: 48
            flow: Right
            bounce_at_start: true
            bounce_at_end: true
            fling_decel: 0.996
            flick_scroll_minimum: 0.2
            flick_scroll_maximum: 200.0

            CategoryChipItem := View{
                width: Fit
                height: 48
                padding: Inset{right: 8}
                align: Align{y: 0.5}

                cat_chip_btn := Button{
                    text: ""
                    width: Fit
                    height: 48
                    padding: Inset{left: 16 right: 16}
                    a11y: {role: Button label: "Filter by category"}
                    draw_bg +: {
                        color: theme_glass_button
                        color_hover: theme_glass_button
                        color_down: theme_signal_dim
                        border_color: theme_glass_border_soft
                        border_color_hover: theme_glass_border_hover
                        border_size: 0.5
                        border_radius: 10.0
                    }
                    draw_text +: {
                        color: theme_paper
                        text_style: theme.font_bold{font_size: 12.0}
                    }
                    animator +: {
                        open: {
                            default: @off
                            off: AnimatorState{
                                ease: OutQuad
                                from: {all: Forward {duration: 0.14}}
                                apply: {
                                    draw_bg: {
                                        color: theme_glass_button
                                        border_color: theme_glass_border_soft
                                    }
                                }
                            }
                            on: AnimatorState{
                                ease: OutQuad
                                from: {all: Forward {duration: 0.14}}
                                apply: {
                                    draw_bg: {
                                        color: theme_signal_dim
                                        border_color: theme_signal
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let ShopCardSlot = RoundedView{
        width: Fill
        height: 316
        show_bg: true
        flow: Overlay
        draw_bg +: {
            color: theme_panel
            border_color: theme_glass_border_soft
            border_size: 0.5
            border_radius: 12.0
        }
    }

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
                height: 328
                flow: Right
                spacing: 12
                padding: Inset{bottom: 12}

                portal_left_card := ShopCardSlot{
                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 6
                        RoundedView{
                            width: Fill
                            height: 236
                            show_bg: true
                            align: Align{x: 0.5 y: 0.5}
                            draw_bg.color: theme_panel_subtle
                            draw_bg.border_radius: 8.0
                            portal_left_image := Image{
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
                            portal_left_name := Label{
                                width: Fill
                                height: 34
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 13.0}
                                }
                            }
                            portal_left_price := Label{
                                width: Fill
                                height: 18
                                draw_text +: {
                                    color: theme_signal_price
                                    text_style: theme.font_code{font_size: 13.0}
                                }
                            }
                            portal_left_meta := Label{
                                width: Fill
                                height: 14
                                draw_text +: {
                                    color: theme_steel
                                    text_style: theme.font_code{font_size: 11.0}
                                }
                            }
                        }
                    }
                    portal_left_open := Button{
                        text: ""
                        width: Fill
                        height: Fill
                        a11y: {role: Button label: "View product details"}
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
                    View{
                        width: Fill
                        height: Fill
                        align: Align{x: 1.0 y: 0.0}
                        padding: Inset{top: 4 right: 4}
                        portal_left_save := Button{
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
                                color_down: theme_signal_dim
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
                                            draw_bg: {
                                                color: theme_save_pill
                                                border_color: theme_glass_border_soft
                                            }
                                        }
                                    }
                                    on: AnimatorState{
                                        ease: OutQuad
                                        from: {all: Forward {duration: 0.14}}
                                        apply: {
                                            draw_bg: {
                                                color: theme_signal_dim
                                                border_color: theme_signal
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                portal_right_card := ShopCardSlot{
                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 6
                        RoundedView{
                            width: Fill
                            height: 236
                            show_bg: true
                            align: Align{x: 0.5 y: 0.5}
                            draw_bg.color: theme_panel_subtle
                            draw_bg.border_radius: 8.0
                            portal_right_image := Image{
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
                            portal_right_name := Label{
                                width: Fill
                                height: 34
                                draw_text +: {
                                    color: theme_paper
                                    text_style: theme.font_bold{font_size: 13.0}
                                }
                            }
                            portal_right_price := Label{
                                width: Fill
                                height: 18
                                draw_text +: {
                                    color: theme_signal_price
                                    text_style: theme.font_code{font_size: 13.0}
                                }
                            }
                            portal_right_meta := Label{
                                width: Fill
                                height: 14
                                draw_text +: {
                                    color: theme_steel
                                    text_style: theme.font_code{font_size: 11.0}
                                }
                            }
                        }
                    }
                    portal_right_open := Button{
                        text: ""
                        width: Fill
                        height: Fill
                        a11y: {role: Button label: "View product details"}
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
                    View{
                        width: Fill
                        height: Fill
                        align: Align{x: 1.0 y: 0.0}
                        padding: Inset{top: 4 right: 4}
                        portal_right_save := Button{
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
                                color_down: theme_signal_dim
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
                                            draw_bg: {
                                                color: theme_save_pill
                                                border_color: theme_glass_border_soft
                                            }
                                        }
                                    }
                                    on: AnimatorState{
                                        ease: OutQuad
                                        from: {all: Forward {duration: 0.14}}
                                        apply: {
                                            draw_bg: {
                                                color: theme_signal_dim
                                                border_color: theme_signal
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
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ShopSlotCache {
    product_id: String,
    name: String,
    price: String,
    meta: String,
    saved: bool,
    visible: bool,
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
    show_badges: bool,
    #[rust]
    reduced_motion: bool,
    #[rust]
    image_loader: Option<ImageLoader>,
    #[rust]
    row_urls: HashMap<(usize, bool), String>,
    #[rust]
    requested_urls: HashSet<String>,
    #[rust]
    failed_urls: HashSet<String>,
    #[rust]
    arrived_urls: HashSet<String>,
    #[rust]
    slot_fades: HashMap<(usize, bool), f64>,
    #[rust]
    row_text_cache: HashMap<(usize, bool), ShopSlotCache>,
    #[rust]
    last_first_visible: Option<usize>,
}

impl ShopGridPortalWidget {
    pub fn set_data(
        &mut self,
        cx: &mut Cx,
        items: Vec<Product>,
        saved_ids: Vec<String>,
        show_badges: bool,
        reduced_motion: bool,
    ) {
        let same_len = self.items.len() == items.len();
        let same_prefix = same_len
            && self
                .items
                .iter()
                .zip(items.iter())
                .all(|(a, b)| a.id == b.id && a.stock == b.stock && a.price == b.price);
        let unchanged = same_prefix
            && self.saved_ids == saved_ids
            && self.show_badges == show_badges
            && self.reduced_motion == reduced_motion;
        if unchanged {
            return;
        }
        // On paging append (prefix matches, len grew), keep cached row text/urls untouched.
        let is_append = items.len() > self.items.len()
            && self
                .items
                .iter()
                .zip(items.iter())
                .all(|(a, b)| a.id == b.id);
        if !is_append && !same_prefix {
            self.row_urls.clear();
            self.row_text_cache.clear();
            self.slot_fades.clear();
            self.last_first_visible = None;
        }
        if items.is_empty() {
            self.failed_urls.clear();
            self.requested_urls.clear();
            self.arrived_urls.clear();
        }
        self.items = items;
        self.saved_ids = saved_ids;
        self.show_badges = show_badges;
        self.reduced_motion = reduced_motion;
        self.view.redraw(cx);
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn on_image_result(&mut self, url: &str, ok: bool) {
        let was_requested = self.requested_urls.remove(url);
        if ok {
            self.failed_urls.remove(url);
            if was_requested {
                self.arrived_urls.insert(url.to_owned());
            }
        } else if was_requested {
            self.failed_urls.insert(url.to_owned());
        }
    }

    pub fn tick_fades(&mut self, cx: &mut Cx, now: f64) -> bool {
        if self.slot_fades.is_empty() {
            return false;
        }
        let dur = fsociety_fx::tokens::IMAGE_CROSSFADE.duration_ms as f64 / 1000.0;
        let reduced = self.reduced_motion;
        self.slot_fades
            .retain(|_, started| !reduced && dur > 0.0 && now - *started < dur);
        self.view.redraw(cx);
        !self.slot_fades.is_empty()
    }

    pub fn has_active_fades(&self) -> bool {
        !self.slot_fades.is_empty()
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
}

#[allow(clippy::too_many_arguments)]
fn bind_shop_slot(
    cx: &mut Cx,
    row_item: &WidgetRef,
    row_idx: usize,
    is_right: bool,
    product: Option<&Product>,
    priority: crate::images::ImagePriority,
    saved_ids: &[String],
    show_badges: bool,
    reduced_motion: bool,
    scroll_idle: bool,
    now: f64,
    image_loader: Option<&ImageLoader>,
    row_urls: &mut HashMap<(usize, bool), String>,
    requested_urls: &mut HashSet<String>,
    failed_urls: &HashSet<String>,
    arrived_urls: &mut HashSet<String>,
    slot_fades: &mut HashMap<(usize, bool), f64>,
    row_text_cache: &mut HashMap<(usize, bool), ShopSlotCache>,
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
    let key = (row_idx, is_right);
    let Some(product) = product else {
        if row_text_cache.get(&key).is_none_or(|c| c.visible) {
            card.set_visible(cx, false);
            if let Some(entry) = row_text_cache.get_mut(&key) {
                entry.visible = false;
            }
        }
        return;
    };
    let prev = row_text_cache.get(&key);
    if prev.is_none_or(|c| !c.visible) {
        card.set_visible(cx, true);
    }
    let price_text = format!("{} {}", product.currency, product.price);
    let meta_text = if show_badges {
        match product.stock {
            0 => "Sold out".to_owned(),
            1..=3 => format!("Only {} left", product.stock),
            _ => product.category.name.clone(),
        }
    } else {
        product.category.name.clone()
    };
    let saved = saved_ids.iter().any(|id| id == &product.id);
    let same_id = prev.is_some_and(|c| c.product_id == product.id);
    if !same_id || prev.is_none_or(|c| c.name != product.name) {
        row_item.label(cx, name_id).set_text(cx, &product.name);
    }
    if !same_id || prev.is_none_or(|c| c.price != price_text) {
        row_item.label(cx, price_id).set_text(cx, &price_text);
    }
    if !same_id || prev.is_none_or(|c| c.meta != meta_text) {
        row_item.label(cx, meta_id).set_text(cx, &meta_text);
    }
    if !same_id || prev.is_none_or(|c| c.saved != saved) {
        row_item.button(cx, save_id).set_open(cx, saved);
    }
    if !same_id
        || prev.is_none_or(|c| {
            !c.visible
                || c.name != product.name
                || c.price != price_text
                || c.meta != meta_text
                || c.saved != saved
        })
    {
        row_text_cache.insert(
            key,
            ShopSlotCache {
                product_id: product.id.clone(),
                name: product.name.clone(),
                price: price_text,
                meta: meta_text,
                saved,
                visible: true,
            },
        );
    }
    if let Some(url) = product
        .images
        .iter()
        .min_by_key(|img| img.position)
        .map(|img| img.url.as_str())
    {
        let image = row_item.image(cx, img_id);
        let same_url = row_urls.get(&key).map(String::as_str) == Some(url);
        if !same_url {
            if let Some(loader) = image_loader {
                if let Some(bytes) = loader.cached_bytes(url) {
                    if !bytes.is_empty()
                        && image
                            .load_image_from_data_async(cx, Path::new(url), bytes)
                            .is_ok()
                    {
                        crate::perf::record_decode();
                        row_urls.insert(key, url.to_owned());
                        requested_urls.remove(url);
                        let freshly_arrived = arrived_urls.remove(url);
                        if freshly_arrived && !reduced_motion {
                            slot_fades.insert(key, now);
                            if let Some(mut inner) = image.borrow_mut() {
                                inner.draw_bg.opacity = 0.0;
                            }
                        } else if let Some(mut inner) = image.borrow_mut() {
                            inner.draw_bg.opacity = 1.0;
                        }
                    }
                } else if !failed_urls.contains(url)
                    && (priority == crate::images::ImagePriority::Visible || scroll_idle)
                    && requested_urls.insert(url.to_owned())
                {
                    let _ = loader.load_with_priority(url.to_owned(), priority);
                }
            }
        } else if let Some(&started) = slot_fades.get(&key) {
            let dur = fsociety_fx::tokens::IMAGE_CROSSFADE.duration_ms as f64 / 1000.0;
            let p = if reduced_motion || dur <= 0.0 {
                1.0
            } else {
                ((now - started) / dur).clamp(0.0, 1.0) as f32
            };
            let eased = fsociety_fx::fast_out_slow_in(p);
            if let Some(mut inner) = image.borrow_mut() {
                inner.draw_bg.opacity = eased;
            }
            if p >= 1.0 {
                slot_fades.remove(&key);
            }
        }
    }
}

impl Widget for ShopGridPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let rows = self.row_count();
        let now = Cx::monotonic_now();
        let scroll_idle = !crate::kicks_fx::is_ambient_paused(now);
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, rows);
                let first_visible = list.first_id();
                if self.last_first_visible != Some(first_visible) {
                    self.last_first_visible = Some(first_visible);
                    if let Some(loader) = self.image_loader.as_ref() {
                        // Cancel queued offscreen fetches far outside the visible window.
                        let mut keep = HashSet::new();
                        let start_row = first_visible.saturating_sub(1);
                        let end_row = first_visible.saturating_add(5).min(rows);
                        for r in start_row..end_row {
                            for idx in [r * 2, r * 2 + 1] {
                                if let Some(url) = self
                                    .items
                                    .get(idx)
                                    .and_then(|p| p.images.iter().min_by_key(|i| i.position))
                                    .map(|i| i.url.clone())
                                {
                                    keep.insert(url);
                                }
                            }
                        }
                        loader.cancel_offscreen_except(&keep);
                        self.requested_urls.retain(|url| keep.contains(url));
                    }
                }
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
                    let left = self.items.get(row_idx * 2);
                    let right = self.items.get(row_idx * 2 + 1);
                    bind_shop_slot(
                        cx,
                        &row_item,
                        row_idx,
                        false,
                        left,
                        priority,
                        &self.saved_ids,
                        self.show_badges,
                        self.reduced_motion,
                        scroll_idle,
                        now,
                        self.image_loader.as_ref(),
                        &mut self.row_urls,
                        &mut self.requested_urls,
                        &self.failed_urls,
                        &mut self.arrived_urls,
                        &mut self.slot_fades,
                        &mut self.row_text_cache,
                    );
                    bind_shop_slot(
                        cx,
                        &row_item,
                        row_idx,
                        true,
                        right,
                        priority,
                        &self.saved_ids,
                        self.show_badges,
                        self.reduced_motion,
                        scroll_idle,
                        now,
                        self.image_loader.as_ref(),
                        &mut self.row_urls,
                        &mut self.requested_urls,
                        &self.failed_urls,
                        &mut self.arrived_urls,
                        &mut self.slot_fades,
                        &mut self.row_text_cache,
                    );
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CategoryStripAction {
    Select(Option<String>),
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct CategoryStripPortalWidget {
    #[deref]
    view: View,
    #[rust]
    categories: Vec<Category>,
    #[rust]
    selected_slug: Option<String>,
    #[rust]
    text_cache: HashMap<usize, (String, bool)>,
}

impl CategoryStripPortalWidget {
    pub fn set_data(
        &mut self,
        cx: &mut Cx,
        categories: Vec<Category>,
        selected_slug: Option<String>,
    ) {
        let unchanged = self.selected_slug == selected_slug
            && self.categories.len() == categories.len()
            && self
                .categories
                .iter()
                .zip(categories.iter())
                .all(|(a, b)| a.slug == b.slug && a.name == b.name);
        if unchanged {
            return;
        }
        self.categories = categories;
        self.selected_slug = selected_slug;
        self.view.redraw(cx);
    }

    pub fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) -> CategoryStripAction {
        let list = self.view.portal_list(cx, ids!(cat_chip_portal));
        for (idx, item) in list.items_with_actions(actions) {
            if item.button(cx, ids!(cat_chip_btn)).clicked(actions) {
                if idx == 0 {
                    return CategoryStripAction::Select(None);
                }
                if let Some(cat) = self.categories.get(idx - 1) {
                    return CategoryStripAction::Select(Some(cat.slug.clone()));
                }
            }
        }
        CategoryStripAction::None
    }
}

impl Widget for CategoryStripPortalWidget {
    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        let count = self.categories.len() + 1;
        while let Some(item) = self.view.draw_walk(cx, scope, walk).step() {
            if let Some(mut list) = item.borrow_mut::<PortalList>() {
                list.set_item_range(cx, 0, count);
                while let Some(idx) = list.next_visible_item(cx) {
                    if idx >= count {
                        continue;
                    }
                    let chip_item = list.item(cx, idx, id!(CategoryChipItem));
                    let (label, selected) = if idx == 0 {
                        ("All".to_owned(), self.selected_slug.is_none())
                    } else {
                        let Some(cat) = self.categories.get(idx - 1) else {
                            continue;
                        };
                        (
                            cat.name.clone(),
                            self.selected_slug.as_deref() == Some(cat.slug.as_str()),
                        )
                    };
                    let prev = self.text_cache.get(&idx);
                    if prev.is_none_or(|(cached_label, _)| cached_label != &label) {
                        chip_item
                            .button(cx, ids!(cat_chip_btn))
                            .set_text(cx, &label);
                    }
                    if prev.is_none_or(|(_, cached_selected)| *cached_selected != selected) {
                        chip_item
                            .button(cx, ids!(cat_chip_btn))
                            .set_open(cx, selected);
                    }
                    if prev.is_none_or(|(cached_label, cached_selected)| {
                        cached_label != &label || *cached_selected != selected
                    }) {
                        self.text_cache.insert(idx, (label, selected));
                    }
                    chip_item.draw_all(cx, &mut Scope::empty());
                }
            }
        }
        DrawStep::done()
    }

    fn semantics(&self, _cx: &Cx, node: &mut makepad_widgets::makepad_platform::a11y_tree::Node) {
        node.role = makepad_widgets::makepad_platform::a11y_tree::Role::List;
        makepad_widgets::makepad_platform::a11y::set_string(&mut node.name, "Shop categories");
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
    show_badges: bool,
    reduced_motion: bool,
) {
    if let Some(mut portal) = widget.borrow_mut::<ShopGridPortalWidget>() {
        portal.set_data(cx, items, saved_ids, show_badges, reduced_motion);
    }
}

pub(crate) fn notify_shop_portal_image_result(widget: &WidgetRef, url: &str, ok: bool) {
    if let Some(mut portal) = widget.borrow_mut::<ShopGridPortalWidget>() {
        portal.on_image_result(url, ok);
    }
}

pub(crate) fn tick_shop_portal_fades(cx: &mut Cx, widget: &WidgetRef, now: f64) -> bool {
    widget
        .borrow_mut::<ShopGridPortalWidget>()
        .map(|mut portal| portal.tick_fades(cx, now))
        .unwrap_or(false)
}

pub(crate) fn shop_portal_has_active_fades(widget: &WidgetRef) -> bool {
    widget
        .borrow::<ShopGridPortalWidget>()
        .is_some_and(|portal| portal.has_active_fades())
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

pub(crate) fn set_category_strip_data(
    cx: &mut Cx,
    widget: &WidgetRef,
    categories: Vec<Category>,
    selected_slug: Option<String>,
) {
    if let Some(mut portal) = widget.borrow_mut::<CategoryStripPortalWidget>() {
        portal.set_data(cx, categories, selected_slug);
    }
}

pub(crate) fn handle_category_strip_actions(
    cx: &mut Cx,
    widget: &WidgetRef,
    actions: &Actions,
) -> CategoryStripAction {
    widget
        .borrow_mut::<CategoryStripPortalWidget>()
        .map(|mut portal| portal.handle_actions(cx, actions))
        .unwrap_or(CategoryStripAction::None)
}
