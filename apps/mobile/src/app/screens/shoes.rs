use super::catalogue::{
    build_named_card_paths, shuffle_with_seed, stock_summary, tapped_card_index, ProductCardPaths,
};
use crate::app::{App, PointerRelease};
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};
use std::sync::OnceLock;

pub(in crate::app) const SHOES_PAGE_SIZE: u32 = 32;
pub(in crate::app) const SHOES_GRID_SLOTS: usize = 32;
pub(in crate::app) const SHOES_DROP_SLOTS: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::app) enum ShoesFilterMode {
    #[default]
    All,
    PriceAsc,
    PriceDesc,
    InStockOnly,
}

pub(in crate::app) fn resolve_footwear_category_slug(
    categories: &[fsociety_api::Category],
) -> Option<String> {
    categories
        .iter()
        .find(|category| {
            let slug = category.slug.to_ascii_lowercase();
            let name = category.name.to_ascii_lowercase();
            slug.contains("foot")
                || slug.contains("shoe")
                || slug.contains("kick")
                || name.contains("foot")
                || name.contains("shoe")
                || name.contains("kick")
        })
        .map(|category| category.slug.clone())
}

pub(in crate::app) fn apply_shoes_filter_and_sort(
    source: &[fsociety_api::Product],
    mode: ShoesFilterMode,
    hide_sold_out_setting: bool,
    seed: u64,
) -> Vec<fsociety_api::Product> {
    let only_in_stock = mode == ShoesFilterMode::InStockOnly || hide_sold_out_setting;
    let mut items: Vec<_> = source
        .iter()
        .filter(|product| !only_in_stock || product.stock > 0)
        .cloned()
        .collect();
    match mode {
        ShoesFilterMode::All | ShoesFilterMode::InStockOnly => {
            shuffle_with_seed(&mut items, seed);
        }
        ShoesFilterMode::PriceAsc => {
            items.sort_by(|a, b| a.price.cmp(&b.price).then_with(|| a.name.cmp(&b.name)));
        }
        ShoesFilterMode::PriceDesc => {
            items.sort_by(|a, b| b.price.cmp(&a.price).then_with(|| a.name.cmp(&b.name)));
        }
    }
    items
}

pub(in crate::app) fn shoes_card_paths() -> &'static [ProductCardPaths] {
    static CARDS: OnceLock<Vec<ProductCardPaths>> = OnceLock::new();
    CARDS.get_or_init(|| {
        build_named_card_paths(
            "shoes_card",
            SHOES_GRID_SLOTS,
            "kicks_image",
            "kicks_name",
            "kicks_price",
            "kicks_meta",
            "kicks_badge",
            "",
            "",
        )
    })
}

pub(in crate::app) fn shoes_drop_card_paths() -> &'static [ProductCardPaths] {
    static DROPS: OnceLock<Vec<ProductCardPaths>> = OnceLock::new();
    DROPS.get_or_init(|| {
        build_named_card_paths(
            "shoes_drop",
            SHOES_DROP_SLOTS,
            "drop_image",
            "drop_name",
            "drop_price",
            "drop_stock",
            "drop_badge",
            "",
            "",
        )
    })
}

pub(in crate::app) fn shoes_row_paths() -> &'static [Vec<LiveId>] {
    static ROWS: OnceLock<Vec<Vec<LiveId>>> = OnceLock::new();
    ROWS.get_or_init(|| {
        (1..=SHOES_GRID_SLOTS / 2)
            .map(|row| vec![LiveId::from_str(&format!("shoes_row_{row}"))])
            .collect()
    })
}

impl App {
    pub(in crate::app) fn shoes_card_tap(
        &self,
        cx: &mut Cx,
        release: &PointerRelease,
    ) -> Option<routes::Route> {
        if !matches!(&self.route, Some(routes::Route::Shoes)) {
            return None;
        }
        let visible_items = self.visible_shoes_items();
        if let Some(lead) = visible_items.first() {
            if release.is_tap_in(self.ui.widget(cx, ids!(shoes_lead_card)).area().rect(cx)) {
                return Some(routes::Route::Product(lead.slug.clone()));
            }
        }
        let drop_paths = shoes_drop_card_paths();
        let drop_count = visible_items.len().saturating_sub(1).min(SHOES_DROP_SLOTS);
        for (index, card) in drop_paths.iter().take(drop_count).enumerate() {
            if release.is_tap_in(self.ui.widget(cx, &card.card).area().rect(cx)) {
                return Some(routes::Route::Product(
                    visible_items[index + 1].slug.clone(),
                ));
            }
        }
        if let Some(index) = tapped_card_index(
            self,
            cx,
            shoes_card_paths(),
            visible_items.len().min(SHOES_GRID_SLOTS),
            release,
        ) {
            return Some(routes::Route::Product(visible_items[index].slug.clone()));
        }
        None
    }

    pub(in crate::app) fn visible_shoes_items(&self) -> Vec<fsociety_api::Product> {
        let seed = if self.launch_seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            self.launch_seed ^ 0x517C_C1B7_2722_0A95
        };
        apply_shoes_filter_and_sort(
            &self.shoes_items,
            self.shoes_filter_mode,
            self.persistent_state.settings.hide_out_of_stock,
            seed,
        )
    }

    pub(in crate::app) fn is_shoes_request(&self, filters: &fsociety_api::ProductFilters) -> bool {
        self.shoes_loading
            && filters.page == Some(1)
            && filters.page_size == Some(SHOES_PAGE_SIZE)
            && filters.q.is_none()
    }

    pub(in crate::app) fn request_shoes_products(&mut self, cx: &mut Cx) {
        if self.shoes_loading || self.shoes_loaded {
            return;
        }
        let Some(category_slug) = resolve_footwear_category_slug(&self.catalogue_categories) else {
            if self.catalogue_categories.is_empty() {
                if let Some(worker) = self.data.as_ref() {
                    let _ = worker.categories();
                }
                self.ui
                    .label(cx, ids!(shoes_status))
                    .set_text(cx, "Connecting to Footwear Vault…");
            } else {
                self.shoes_loaded = true;
                self.ui.label(cx, ids!(shoes_status)).set_text(
                    cx,
                    "No footwear category is currently active on the live store.",
                );
                self.render_shoes(cx);
            }
            return;
        };

        self.shoes_loading = true;
        self.shoes_error = None;
        self.ui
            .label(cx, ids!(shoes_status))
            .set_text(cx, "Loading live footwear drops…");
        self.ui
            .widget(cx, ids!(shoes_retry_button))
            .set_visible(cx, false);
        self.render_shoes_skeleton(cx, true);

        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(1),
                page_size: Some(SHOES_PAGE_SIZE),
                category: Some(category_slug),
                sort: Some("newest".to_owned()),
                ..Default::default()
            }) {
                self.shoes_loading = false;
                self.shoes_loaded = false;
                self.shoes_error = Some(error.clone());
                self.render_shoes_skeleton(cx, false);
                self.ui
                    .widget(cx, ids!(shoes_retry_button))
                    .set_visible(cx, matches!(&self.route, Some(routes::Route::Shoes)));
                self.ui
                    .label(cx, ids!(shoes_status))
                    .set_text(cx, &format!("Footwear drops unavailable: {error}"));
            }
        }
    }

    pub(in crate::app) fn render_shoes_skeleton(&mut self, cx: &mut Cx, visible: bool) {
        self.ui
            .view(cx, ids!(shoes_loading_skeleton))
            .set_visible(cx, visible);
        let motion_ok = visible && !self.persistent_state.settings.reduced_motion;
        for skeleton_id in [ids!(shoes_skeleton_0), ids!(shoes_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, motion_ok);
        }
    }

    pub(in crate::app) fn render_shoes_filter_chips(&mut self, cx: &mut Cx) {
        let mode = self.shoes_filter_mode;
        for (button_id, chip_mode) in [
            (ids!(shoes_filter_all), ShoesFilterMode::All),
            (ids!(shoes_filter_low), ShoesFilterMode::PriceAsc),
            (ids!(shoes_filter_high), ShoesFilterMode::PriceDesc),
            (ids!(shoes_filter_stock), ShoesFilterMode::InStockOnly),
        ] {
            self.ui
                .button(cx, button_id)
                .set_open(cx, mode == chip_mode);
        }
    }

    pub(in crate::app) fn render_shoes(&mut self, cx: &mut Cx) {
        self.render_shoes_filter_chips(cx);
        let visible_items = self.visible_shoes_items();
        let total = visible_items.len();
        let is_shoes_route = matches!(&self.route, Some(routes::Route::Shoes));
        let show_badges = self.persistent_state.settings.show_stock_badges;

        let reduced_motion = self.persistent_state.settings.reduced_motion;
        let lead_badge = self.ui.widget(cx, ids!(shoes_lead_badge));
        if let Some(lead) = visible_items.first() {
            self.ui
                .view(cx, ids!(shoes_lead_card))
                .set_visible(cx, is_shoes_route);
            self.ui
                .label(cx, ids!(shoes_lead_name))
                .set_text(cx, &lead.name);
            self.ui
                .label(cx, ids!(shoes_lead_sub))
                .set_text(cx, &format!("{} · Edition Spotlight", lead.category.name));
            self.ui
                .label(cx, ids!(shoes_lead_price))
                .set_text(cx, &format!("{} {}", lead.currency, lead.price));
            let lead_stock = if show_badges {
                stock_summary(lead.stock).to_ascii_uppercase()
            } else {
                "FEATURED".to_owned()
            };
            self.ui
                .label(cx, ids!(shoes_lead_stock))
                .set_text(cx, &lead_stock);
            let lead_tone = crate::kicks_fx::urgency_tone_for_stock(lead.stock, true, show_badges);
            crate::kicks_fx::set_urgency_badge(
                cx,
                &lead_badge,
                lead_tone,
                is_shoes_route,
                reduced_motion,
            );
            if let Some(image_url) = lead
                .images
                .iter()
                .min_by_key(|img| img.position)
                .map(|img| img.url.as_str())
            {
                self.queue_image(cx, ids!(shoes_lead_image), image_url);
            }
        } else {
            self.ui
                .view(cx, ids!(shoes_lead_card))
                .set_visible(cx, false);
            crate::kicks_fx::set_urgency_badge(cx, &lead_badge, 0.0, false, reduced_motion);
        }

        let drop_count = total.saturating_sub(1).min(SHOES_DROP_SLOTS);
        self.ui
            .view(cx, ids!(shoes_drop_section))
            .set_visible(cx, is_shoes_route && drop_count > 0);
        self.ui
            .label(cx, ids!(shoes_carousel_counter))
            .set_text(cx, &format!("{drop_count:02} ROTATION PAIRS"));
        for (index, card) in shoes_drop_card_paths().iter().enumerate() {
            let product = visible_items.get(index + 1);
            self.ui
                .widget(cx, &card.card)
                .set_visible(cx, product.is_some());
            let badge_widget = self.ui.widget(cx, &card.badge);
            let Some(product) = product else {
                crate::kicks_fx::set_urgency_badge(cx, &badge_widget, 0.0, false, reduced_motion);
                continue;
            };
            let badge = if show_badges {
                stock_summary(product.stock).to_ascii_uppercase()
            } else {
                "READY".to_owned()
            };
            let tone = crate::kicks_fx::urgency_tone_for_stock(product.stock, true, show_badges);
            crate::kicks_fx::set_urgency_badge(
                cx,
                &badge_widget,
                tone,
                is_shoes_route,
                reduced_motion,
            );
            self.ui.label(cx, &card.meta).set_text(cx, &badge);
            self.ui.label(cx, &card.name).set_text(cx, &product.name);
            self.ui
                .label(cx, &card.price)
                .set_text(cx, &format!("{} {}", product.currency, product.price));
            if let Some(image_url) = product
                .images
                .iter()
                .min_by_key(|img| img.position)
                .map(|img| img.url.as_str())
            {
                self.queue_image(cx, &card.image, image_url);
            }
        }

        for (row_index, row) in shoes_row_paths().iter().enumerate() {
            self.ui
                .view(cx, row)
                .set_visible(cx, is_shoes_route && row_index * 2 < total);
        }
        let cards = shoes_card_paths();
        for (index, card) in cards.iter().enumerate() {
            let product = visible_items.get(index);
            self.ui
                .widget(cx, &card.card)
                .set_visible(cx, product.is_some());
            let badge_widget = self.ui.widget(cx, &card.badge);
            let Some(product) = product else {
                crate::kicks_fx::set_urgency_badge(cx, &badge_widget, 0.0, false, reduced_motion);
                continue;
            };
            self.ui.label(cx, &card.name).set_text(cx, &product.name);
            self.ui
                .label(cx, &card.price)
                .set_text(cx, &format!("{} {}", product.currency, product.price));
            let meta_text = if show_badges {
                stock_summary(product.stock).to_ascii_uppercase()
            } else {
                "READY".to_owned()
            };
            let tone = crate::kicks_fx::urgency_tone_for_stock(product.stock, true, show_badges);
            crate::kicks_fx::set_urgency_badge(
                cx,
                &badge_widget,
                tone,
                is_shoes_route,
                reduced_motion,
            );
            self.ui.label(cx, &card.meta).set_text(cx, &meta_text);
            if let Some(image_url) = product
                .images
                .iter()
                .min_by_key(|image| image.position)
                .map(|image| image.url.as_str())
            {
                self.queue_image(cx, &card.image, image_url);
            }
        }

        let show_skeleton = is_shoes_route && self.shoes_loading && self.shoes_items.is_empty();
        self.render_shoes_skeleton(cx, show_skeleton);
        self.ui.widget(cx, ids!(shoes_retry_button)).set_visible(
            cx,
            is_shoes_route && self.shoes_error.is_some() && self.shoes_items.is_empty(),
        );
        let show_empty_card =
            is_shoes_route && !self.shoes_loading && self.shoes_error.is_none() && total == 0;
        self.ui
            .view(cx, ids!(shoes_empty_card))
            .set_visible(cx, show_empty_card);
        if show_empty_card {
            let (empty_title, empty_body) = if self.shoes_items.is_empty() {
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
            self.ui
                .label(cx, ids!(shoes_empty_title))
                .set_text(cx, empty_title);
            self.ui
                .label(cx, ids!(shoes_empty_body))
                .set_text(cx, empty_body);
        }

        let status = if let Some(error) = self.shoes_error.as_deref() {
            format!("Footwear drops unavailable: {error}")
        } else if self.shoes_loading && self.shoes_items.is_empty() {
            "Syncing Footwear Vault…".to_owned()
        } else if total == 0 {
            if self.shoes_items.is_empty() {
                "No pairs found in Footwears right now.".to_owned()
            } else {
                "All pairs match Sold Out filter. Tap ALL to view archived editions.".to_owned()
            }
        } else {
            format!(
                "{total} live pair{} in vault · tap any sneaker to inspect",
                if total == 1 { "" } else { "s" }
            )
        };
        self.ui.label(cx, ids!(shoes_status)).set_text(cx, &status);
    }
}
