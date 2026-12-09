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
            "kicks_open",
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
        let open_rect = self
            .ui
            .widget(cx, ids!(shoes_spotlight_open))
            .area()
            .rect(cx);
        if !open_rect.contains(release.abs_start)
            && !open_rect.contains(release.abs_end)
            && release.is_tap_in(
                self.ui
                    .widget(cx, ids!(shoes_spotlight_card))
                    .area()
                    .rect(cx),
            )
        {
            if let Some(product) = self.shoes_spotlight_product() {
                return Some(routes::Route::Product(product.slug));
            }
        }
        let visible_items = self.visible_shoes_items();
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

    pub(in crate::app) fn shoes_spotlight_product(&self) -> Option<fsociety_api::Product> {
        let visible = self.visible_shoes_items();
        if visible.is_empty() {
            return None;
        }
        let idx = self.shoes_showcase_index % visible.len();
        Some(visible[idx].clone())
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

        let spotlight = self.shoes_spotlight_product();
        self.ui
            .view(cx, ids!(shoes_spotlight_card))
            .set_visible(cx, spotlight.is_some());
        if let Some(product) = spotlight.as_ref() {
            let idx = (self.shoes_showcase_index % total.max(1)) + 1;
            self.ui
                .label(cx, ids!(shoes_spotlight_index))
                .set_text(cx, &format!("[ DROP {idx:02} / {total:02} ] · SECTOR 08"));
            self.ui
                .label(cx, ids!(shoes_spotlight_name))
                .set_text(cx, &product.name);
            self.ui
                .label(cx, ids!(shoes_spotlight_price))
                .set_text(cx, &format!("{} {}", product.currency, product.price));
            let stock_text = if self.persistent_state.settings.show_stock_badges {
                let badge = stock_summary(product.stock);
                format!("{} · {badge}", product.category.name)
            } else {
                product.category.name.clone()
            };
            self.ui
                .label(cx, ids!(shoes_spotlight_meta))
                .set_text(cx, &stock_text);
            if let Some(image_url) = product
                .images
                .iter()
                .min_by_key(|img| img.position)
                .map(|img| img.url.as_str())
            {
                self.queue_image(cx, ids!(shoes_spotlight_image), image_url);
            }
        }

        let is_shoes_route = matches!(&self.route, Some(routes::Route::Shoes));
        for (row_index, row) in shoes_row_paths().iter().enumerate() {
            self.ui
                .view(cx, row)
                .set_visible(cx, is_shoes_route && row_index * 2 < total);
        }
        let cards = shoes_card_paths();
        let show_badges = self.persistent_state.settings.show_stock_badges;
        for (index, card) in cards.iter().enumerate() {
            let product = visible_items.get(index);
            self.ui
                .widget(cx, &card.card)
                .set_visible(cx, product.is_some());
            let Some(product) = product else {
                continue;
            };
            self.ui.label(cx, &card.name).set_text(cx, &product.name);
            self.ui
                .label(cx, &card.price)
                .set_text(cx, &format!("{} {}", product.currency, product.price));
            let meta_text = if show_badges {
                let badge = stock_summary(product.stock);
                format!("{}  ·  {badge}", product.category.name)
            } else {
                product.category.name.clone()
            };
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

        let status = if let Some(error) = self.shoes_error.as_deref() {
            format!("Footwear drops unavailable: {error}")
        } else if self.shoes_loading && self.shoes_items.is_empty() {
            "Syncing Footwear Vault…".to_owned()
        } else if total == 0 {
            if self.shoes_items.is_empty() {
                "No pairs found in Footwears right now.".to_owned()
            } else {
                "All pairs match Sold Out filter. Tap ALL KICKS to inspect archived releases."
                    .to_owned()
            }
        } else {
            format!(
                "{total} live footwear edition{} · full aspect · tap any pair",
                if total == 1 { "" } else { "s" }
            )
        };
        self.ui.label(cx, ids!(shoes_status)).set_text(cx, &status);
    }

    pub(in crate::app) fn step_shoes_spotlight(&mut self, cx: &mut Cx) {
        let count = self.visible_shoes_items().len();
        if count > 1 {
            self.shoes_showcase_index = (self.shoes_showcase_index + 1) % count;
            self.render_shoes(cx);
        }
    }
}
