use crate::app::{App, PointerRelease};
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};
use std::sync::OnceLock;

pub(in crate::app) const CATALOGUE_PAGE_SIZE: u32 = 16;
pub(in crate::app) const CATALOGUE_CAPACITY: usize = 64;
pub(in crate::app) const HOME_CATEGORY_STRIP_SLOTS: usize = 10;
const HOME_POOL_PAGE_SIZE: u32 = 20;

pub(in crate::app) fn choose_home_category_index(
    categories: &[fsociety_api::Category],
    excluded_slugs: &[String],
    last_slug: Option<&str>,
    seed: u64,
) -> Option<usize> {
    let mut fresh = Vec::new();
    let mut untried = Vec::new();
    for (index, category) in categories.iter().enumerate() {
        if excluded_slugs.iter().any(|slug| slug == &category.slug) {
            continue;
        }
        untried.push(index);
        if last_slug != Some(category.slug.as_str()) {
            fresh.push(index);
        }
    }
    let pool = if !fresh.is_empty() {
        &fresh
    } else if !untried.is_empty() {
        &untried
    } else {
        return None;
    };
    Some(pool[(seed as usize) % pool.len()])
}

pub(in crate::app) fn shuffle_with_seed<T>(items: &mut [T], mut state: u64) {
    if items.len() <= 1 {
        return;
    }
    if state == 0 {
        state = 0x9E37_79B9_7F4A_7C15;
    }
    for index in (1..items.len()).rev() {
        // SplitMix64 step gives a clean per-launch permutation without extra deps.
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        let swap_index = (mixed as usize) % (index + 1);
        items.swap(index, swap_index);
    }
}

#[derive(Clone)]
pub(in crate::app) struct ProductCardPaths {
    pub card: Vec<LiveId>,
    pub image: Vec<LiveId>,
    pub name: Vec<LiveId>,
    pub price: Vec<LiveId>,
    pub meta: Vec<LiveId>,
    pub badge: Vec<LiveId>,
    pub open: Vec<LiveId>,
    pub save: Vec<LiveId>,
}

fn live_id(name: &str) -> LiveId {
    LiveId::from_str(name)
}

fn path(name: &str) -> Vec<LiveId> {
    vec![live_id(name)]
}

fn child_path(parent: &str, child: &str) -> Vec<LiveId> {
    vec![live_id(parent), live_id(child)]
}

pub(in crate::app) fn build_card_paths(prefix: &str, count: usize) -> Vec<ProductCardPaths> {
    build_named_card_paths(
        prefix,
        count,
        "catalogue_image",
        "catalogue_name",
        "catalogue_price",
        "catalogue_meta",
        "catalogue_badge",
        "catalogue_open",
        "catalogue_save",
    )
}

#[allow(clippy::too_many_arguments)]
pub(in crate::app) fn build_named_card_paths(
    prefix: &str,
    count: usize,
    image: &str,
    name: &str,
    price: &str,
    meta: &str,
    badge: &str,
    open: &str,
    save: &str,
) -> Vec<ProductCardPaths> {
    (0..count)
        .map(|index| {
            let parent = format!("{prefix}_{index}");
            ProductCardPaths {
                card: path(&parent),
                image: child_path(&parent, image),
                name: child_path(&parent, name),
                price: child_path(&parent, price),
                meta: child_path(&parent, meta),
                badge: if badge.is_empty() {
                    Vec::new()
                } else {
                    child_path(&parent, badge)
                },
                open: if open.is_empty() {
                    Vec::new()
                } else {
                    child_path(&parent, open)
                },
                save: if save.is_empty() {
                    Vec::new()
                } else {
                    child_path(&parent, save)
                },
            }
        })
        .collect()
}

pub(in crate::app) fn stock_summary(stock: u32) -> String {
    match stock {
        0 => "SOLD OUT".to_owned(),
        1..=3 => format!("ONLY {stock} LEFT"),
        _ => "IN STOCK".to_owned(),
    }
}

pub(in crate::app) fn tapped_card_index(
    app: &App,
    cx: &mut Cx,
    cards: &[ProductCardPaths],
    count: usize,
    release: &PointerRelease,
) -> Option<usize> {
    'cards: for (index, card) in cards.iter().take(count).enumerate() {
        // The child button has its own action in handle_actions. Let that route
        // the tap so the whole-card hit cannot push the same product twice.
        for button_path in [&card.open, &card.save] {
            if !button_path.is_empty() {
                let button_rect = app.ui.widget(cx, button_path).area().rect(cx);
                if button_rect.contains(release.abs_start) || button_rect.contains(release.abs_end)
                {
                    continue 'cards;
                }
            }
        }
        if release.is_tap_in(app.ui.widget(cx, &card.card).area().rect(cx)) {
            return Some(index);
        }
    }
    None
}

pub(in crate::app) fn catalogue_card_paths() -> &'static [ProductCardPaths] {
    static CARDS: OnceLock<Vec<ProductCardPaths>> = OnceLock::new();
    CARDS.get_or_init(|| build_card_paths("catalogue_card", CATALOGUE_CAPACITY))
}

pub(in crate::app) fn home_dress_card_paths() -> &'static [ProductCardPaths] {
    static CARDS: OnceLock<Vec<ProductCardPaths>> = OnceLock::new();
    CARDS.get_or_init(|| build_card_paths("home_dress_card", 4))
}

pub(in crate::app) fn home_strip_card_paths() -> &'static [(Vec<LiveId>, Vec<LiveId>)] {
    static CARDS: OnceLock<Vec<(Vec<LiveId>, Vec<LiveId>)>> = OnceLock::new();
    CARDS.get_or_init(|| {
        (0..HOME_CATEGORY_STRIP_SLOTS)
            .map(|index| {
                let parent = format!("home_strip_card_{index}");
                (path(&parent), child_path(&parent, "strip_image"))
            })
            .collect()
    })
}

pub(in crate::app) fn home_recent_card_paths() -> &'static [(Vec<LiveId>, Vec<LiveId>)] {
    static CARDS: OnceLock<Vec<(Vec<LiveId>, Vec<LiveId>)>> = OnceLock::new();
    CARDS.get_or_init(|| {
        (0..HOME_CATEGORY_STRIP_SLOTS)
            .map(|index| {
                let parent = format!("home_recent_card_{index}");
                (path(&parent), child_path(&parent, "strip_image"))
            })
            .collect()
    })
}

pub(in crate::app) fn related_product_card_paths() -> &'static [ProductCardPaths] {
    static CARDS: OnceLock<Vec<ProductCardPaths>> = OnceLock::new();
    CARDS.get_or_init(|| build_card_paths("related_product_card", 2))
}

pub(in crate::app) fn catalogue_row_paths() -> &'static [Vec<LiveId>] {
    static ROWS: OnceLock<Vec<Vec<LiveId>>> = OnceLock::new();
    ROWS.get_or_init(|| {
        (1..=32)
            .map(|row| path(&format!("catalogue_row_{row}")))
            .collect()
    })
}

impl App {
    pub(in crate::app) fn catalogue_image_tap(
        &self,
        cx: &mut Cx,
        release: &PointerRelease,
    ) -> Option<routes::Route> {
        if matches!(&self.route, Some(routes::Route::Shop)) {
            if let Some(index) = tapped_card_index(
                self,
                cx,
                catalogue_card_paths(),
                self.catalogue_products.len(),
                release,
            ) {
                return Some(routes::Route::Product(
                    self.catalogue_products[index].clone(),
                ));
            }
        }

        if matches!(&self.route, Some(routes::Route::Home)) {
            let strip_rect = self
                .ui
                .view(cx, ids!(home_category_strip_scroll))
                .area()
                .rect(cx);
            if strip_rect.contains(release.abs_start) && strip_rect.contains(release.abs_end) {
                for (index, (card_id, _)) in home_strip_card_paths()
                    .iter()
                    .take(self.home_category_items.len())
                    .enumerate()
                {
                    if release.is_tap_in(self.ui.widget(cx, card_id).area().rect(cx)) {
                        return Some(routes::Route::Product(
                            self.home_category_items[index].slug.clone(),
                        ));
                    }
                }
            }
            let recent_rect = self
                .ui
                .view(cx, ids!(home_recent_strip_scroll))
                .area()
                .rect(cx);
            if self.persistent_state.settings.show_recently_viewed
                && recent_rect.contains(release.abs_start)
                && recent_rect.contains(release.abs_end)
            {
                for (index, (card_id, _)) in home_recent_card_paths()
                    .iter()
                    .take(self.persistent_state.recently_viewed.len())
                    .enumerate()
                {
                    if release.is_tap_in(self.ui.widget(cx, card_id).area().rect(cx)) {
                        return Some(routes::Route::Product(
                            self.persistent_state.recently_viewed[index].slug.clone(),
                        ));
                    }
                }
            }
            if let Some(slug) = self.featured_slug.as_ref() {
                let open_rect = self
                    .ui
                    .widget(cx, ids!(featured_open_button))
                    .area()
                    .rect(cx);
                let over_button =
                    open_rect.contains(release.abs_start) || open_rect.contains(release.abs_end);
                let showcase_rect = self
                    .ui
                    .view(cx, ids!(featured_product_showcase))
                    .area()
                    .rect(cx);
                if !over_button && release.is_tap_in(showcase_rect) {
                    return Some(routes::Route::Product(slug.clone()));
                }
            }
            if let Some(index) = tapped_card_index(
                self,
                cx,
                home_dress_card_paths(),
                self.home_dress_items.len(),
                release,
            ) {
                return Some(routes::Route::Product(
                    self.home_dress_items[index].slug.clone(),
                ));
            }
        }

        if matches!(&self.route, Some(routes::Route::Product(_))) {
            if let Some(index) = tapped_card_index(
                self,
                cx,
                related_product_card_paths(),
                self.related_products.len(),
                release,
            ) {
                return Some(routes::Route::Product(
                    self.related_products[index].slug.clone(),
                ));
            }
        }
        None
    }

    pub(in crate::app) fn render_category_buttons(&mut self, cx: &mut Cx) {
        let button_ids = [
            ids!(category_button_0),
            ids!(category_button_1),
            ids!(category_button_2),
            ids!(category_button_3),
            ids!(category_button_4),
            ids!(category_button_5),
            ids!(category_button_6),
        ];
        for (index, button_id) in button_ids.iter().enumerate() {
            if let Some(category) = self.catalogue_categories.get(index) {
                let selected = self.selected_category.as_deref() == Some(category.slug.as_str());
                let button = self.ui.widget(cx, *button_id);
                button.set_text(cx, &category.name);
                button.set_visible(cx, true);
                self.ui.button(cx, *button_id).set_open(cx, selected);
            } else {
                self.ui.widget(cx, *button_id).set_visible(cx, false);
            }
        }
        self.ui
            .widget(cx, ids!(category_all_button))
            .set_text(cx, "ALL");
        self.ui
            .button(cx, ids!(category_all_button))
            .set_open(cx, self.selected_category.is_none());
        self.render_shop_sort_controls(cx);
    }

    pub(in crate::app) fn render_shop_sort_controls(&mut self, cx: &mut Cx) {
        let sort = self.persistent_state.settings.default_sort;
        for (button_id, pref) in [
            (
                ids!(shop_sort_newest),
                fsociety_store::SortPreference::Newest,
            ),
            (
                ids!(shop_sort_price_asc),
                fsociety_store::SortPreference::PriceAsc,
            ),
            (
                ids!(shop_sort_price_desc),
                fsociety_store::SortPreference::PriceDesc,
            ),
        ] {
            self.ui.button(cx, button_id).set_open(cx, sort == pref);
        }
        let sort_idx = match sort {
            fsociety_store::SortPreference::Newest => 0,
            fsociety_store::SortPreference::PriceAsc => 1,
            fsociety_store::SortPreference::PriceDesc => 2,
        };
        let seg = self.ui.widget(cx, ids!(portal_sort_segment));
        crate::controls::set_segmented_items(
            cx,
            &seg,
            &["NEWEST", "LOW → HIGH", "HIGH → LOW"],
            sort_idx,
            self.persistent_state.settings.reduced_motion,
        );
        let hide_sold_out = self.persistent_state.settings.hide_out_of_stock;
        self.ui
            .button(cx, ids!(portal_stock_chip))
            .set_open(cx, hide_sold_out);
        self.ui
            .button(cx, ids!(shop_stock_chip))
            .set_open(cx, hide_sold_out);
        let has_search = self.active_search_query().is_some();
        self.ui
            .widget(cx, ids!(shop_clear_search_button))
            .set_visible(cx, has_search);
    }

    pub(in crate::app) fn record_recently_viewed(
        &mut self,
        cx: &mut Cx,
        product: &fsociety_api::Product,
    ) {
        self.persistent_state.push_explored_product(&product.id);
        let image = product
            .images
            .iter()
            .min_by_key(|image| image.position)
            .map(|image| image.url.clone());
        self.persistent_state
            .push_recently_viewed(fsociety_store::WishlistItem {
                id: product.id.clone(),
                slug: product.slug.clone(),
                name: product.name.clone(),
                price: product.price.to_string(),
                currency: product.currency.clone(),
                image,
                category_slug: product.category.slug.clone(),
                category_name: product.category.name.clone(),
            });
        self.persist_state();
        self.render_recently_viewed(cx);
    }

    pub(in crate::app) fn render_recently_viewed(&mut self, cx: &mut Cx) {
        let show = self.persistent_state.settings.show_recently_viewed
            && !self.persistent_state.recently_viewed.is_empty();
        self.ui
            .view(cx, ids!(home_recent_section))
            .set_visible(cx, matches!(&self.route, Some(routes::Route::Home)) && show);
        let items: Vec<_> = self
            .persistent_state
            .recently_viewed
            .iter()
            .take(HOME_CATEGORY_STRIP_SLOTS)
            .cloned()
            .collect();
        for (index, (card_id, image_id)) in home_recent_card_paths().iter().enumerate() {
            let item = items.get(index);
            self.ui.widget(cx, card_id).set_visible(cx, item.is_some());
            let Some(item) = item else {
                continue;
            };
            if let Some(url) = item.image.as_deref() {
                self.queue_image(cx, image_id, url);
            }
        }
    }

    pub(in crate::app) fn render_catalogue_card_slot(
        &mut self,
        cx: &mut Cx,
        card: &ProductCardPaths,
        product: Option<&fsociety_api::Product>,
        route_visible: bool,
    ) {
        self.ui
            .widget(cx, &card.card)
            .set_visible(cx, product.is_some());
        let reduced_motion = self.persistent_state.settings.reduced_motion;
        let show_badges = self.persistent_state.settings.show_stock_badges;
        let Some(product) = product else {
            if !card.badge.is_empty() {
                let badge = self.ui.widget(cx, &card.badge);
                crate::kicks_fx::set_urgency_badge(cx, &badge, 0.0, false, reduced_motion);
            }
            return;
        };
        self.ui.label(cx, &card.name).set_text(cx, &product.name);
        let price_text = format!("{} {}", product.currency, product.price);
        self.ui.label(cx, &card.price).set_text(cx, &price_text);
        let meta_text = if show_badges {
            format!(
                "{} · {}",
                product.category.name,
                stock_summary(product.stock)
            )
        } else {
            product.category.name.clone()
        };
        self.ui.label(cx, &card.meta).set_text(cx, &meta_text);
        if !card.badge.is_empty() {
            let badge = self.ui.widget(cx, &card.badge);
            let tone = crate::kicks_fx::urgency_tone_for_stock(product.stock, false, show_badges);
            crate::kicks_fx::set_urgency_badge(cx, &badge, tone, route_visible, reduced_motion);
        }
        if !card.save.is_empty() {
            let is_saved = self.persistent_state.wishlist.has(&product.id);
            let save_label = if is_saved { "SAVED" } else { "SAVE" };
            self.ui.widget(cx, &card.save).set_text(cx, save_label);
            self.ui.button(cx, &card.save).set_open(cx, is_saved);
        }
        let image_url = product
            .images
            .iter()
            .min_by_key(|image| image.position)
            .map(|image| image.url.clone());
        if let Some(image_url) = image_url {
            self.queue_image(cx, &card.image, &image_url);
        }
    }

    pub(in crate::app) fn deactivate_card_badges(&self, cx: &mut Cx, cards: &[ProductCardPaths]) {
        let reduced_motion = self.persistent_state.settings.reduced_motion;
        for card in cards {
            if !card.badge.is_empty() {
                let badge = self.ui.widget(cx, &card.badge);
                crate::kicks_fx::set_urgency_badge(cx, &badge, 0.0, false, reduced_motion);
            }
        }
    }

    pub(in crate::app) fn render_catalogue_products(&mut self, cx: &mut Cx) {
        let is_shop = matches!(&self.route, Some(routes::Route::Shop));
        let products = self.catalogue_items.clone();
        for (index, card) in catalogue_card_paths().iter().enumerate() {
            self.render_catalogue_card_slot(cx, card, products.get(index), is_shop);
        }
        for (row_index, row) in catalogue_row_paths().iter().enumerate() {
            let start = row_index * 2;
            self.ui
                .view(cx, row)
                .set_visible(cx, start < self.catalogue_items.len());
        }
        let show_initial_skeleton =
            self.catalogue_items.is_empty() && self.catalogue_loading_page.is_some() && is_shop;
        self.ui
            .view(cx, ids!(shop_loading_skeleton))
            .set_visible(cx, show_initial_skeleton);
        for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, show_initial_skeleton);
        }
    }

    pub(in crate::app) fn render_featured_product(
        &mut self,
        cx: &mut Cx,
        product: Option<&fsociety_api::Product>,
    ) {
        let is_home = matches!(&self.route, Some(routes::Route::Home));
        let visible = is_home && product.is_some();
        self.ui
            .view(cx, ids!(featured_product_showcase))
            .set_visible(cx, visible);
        let stage = self.ui.widget(cx, ids!(featured_spotlight_bg));
        crate::kicks_fx::set_editorial_stage_active(
            cx,
            &stage,
            visible,
            self.persistent_state.settings.reduced_motion,
        );
        let stock_badge = self.ui.widget(cx, ids!(featured_stock_badge));
        let Some(product) = product else {
            crate::kicks_fx::set_urgency_badge(
                cx,
                &stock_badge,
                0.0,
                false,
                self.persistent_state.settings.reduced_motion,
            );
            return;
        };
        self.ui
            .label(cx, ids!(featured_product_name))
            .set_text(cx, &product.name);
        let sub = format!("{} · Flagship Edition", product.category.name);
        self.ui
            .label(cx, ids!(featured_product_sub))
            .set_text(cx, &sub);
        let price = format!("{} {}", product.currency, product.price);
        self.ui
            .label(cx, ids!(featured_product_price))
            .set_text(cx, &price);
        let show_badges = self.persistent_state.settings.show_stock_badges;
        let stock_text = if show_badges {
            stock_summary(product.stock)
        } else {
            "FEATURED".to_owned()
        };
        let tone = crate::kicks_fx::urgency_tone_for_stock(product.stock, false, show_badges);
        crate::kicks_fx::set_urgency_badge(
            cx,
            &stock_badge,
            tone,
            visible,
            self.persistent_state.settings.reduced_motion,
        );
        self.ui
            .label(cx, ids!(featured_product_stock))
            .set_text(cx, &stock_text);
        if let Some(image_url) = product
            .images
            .iter()
            .min_by_key(|image| image.position)
            .map(|image| image.url.clone())
        {
            self.queue_image(cx, ids!(featured_product_image), &image_url);
        }
    }

    pub(in crate::app) fn render_home_dress_products(&mut self, cx: &mut Cx) {
        let is_home = matches!(&self.route, Some(routes::Route::Home));
        let items = self.home_dress_items.clone();
        for (index, card) in home_dress_card_paths().iter().enumerate() {
            self.render_catalogue_card_slot(cx, card, items.get(index), is_home);
        }
        self.ui.label(cx, ids!(home_dress_status)).set_text(
            cx,
            if self.home_dress_items.is_empty() {
                "Featured pieces will appear here when the catalogue is available."
            } else {
                "Mixed fresh from the live FSOCIETY catalogue."
            },
        );
        let is_loading = !self.home_dress_loaded;
        self.ui
            .view(cx, ids!(home_dress_loading_skeleton))
            .set_visible(cx, is_loading);
        for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, is_loading);
        }
    }

    pub(in crate::app) fn request_home_dress_products(&mut self, cx: &mut Cx) {
        if self.home_dress_loaded || self.home_showcase_page.is_some() {
            return;
        }
        let seed = self.ensure_launch_seed();
        let initial_page = if seed & 1 == 0 { 1 } else { 2 };
        self.request_home_showcase_page(cx, initial_page);
    }

    pub(in crate::app) fn request_home_showcase_page(&mut self, cx: &mut Cx, page: u32) {
        self.home_showcase_page = Some(page.max(1));
        self.ui
            .label(cx, ids!(home_dress_status))
            .set_text(cx, "Finding fresh pieces for you…");
        self.ui
            .view(cx, ids!(home_dress_loading_skeleton))
            .set_visible(cx, true);
        for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, true);
        }
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: self.home_showcase_page,
                page_size: Some(HOME_POOL_PAGE_SIZE),
                sort: Some("newest".to_owned()),
                ..Default::default()
            }) {
                self.home_showcase_page = None;
                self.ui
                    .label(cx, ids!(home_dress_status))
                    .set_text(cx, &format!("Featured picks unavailable: {error}"));
                self.ui
                    .view(cx, ids!(home_dress_loading_skeleton))
                    .set_visible(cx, false);
                for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
                    let skeleton = self.ui.widget(cx, skeleton_id);
                    crate::ui::set_fireflies_active(cx, &skeleton, false);
                }
            }
        }
    }

    pub(in crate::app) fn render_home_category_products(&mut self, cx: &mut Cx) {
        let title = self
            .home_category_name
            .as_deref()
            .unwrap_or("Featured Category")
            .to_owned();
        let subtitle = if let Some(name) = self.home_category_name.as_deref() {
            if self.home_category_loaded && self.home_category_items.is_empty() {
                format!("No pieces found in {name} right now.")
            } else if self.home_category_items.is_empty() {
                format!("Loading {name} pieces…")
            } else {
                format!("Swipe through {name} · tap any piece to open")
            }
        } else {
            "Swipe through today's category edit".to_owned()
        };
        self.ui
            .label(cx, ids!(home_category_title))
            .set_text(cx, &title);
        self.ui
            .label(cx, ids!(home_category_subtitle))
            .set_text(cx, &subtitle);

        for (index, (card_id, image_id)) in home_strip_card_paths().iter().enumerate() {
            let product = self.home_category_items.get(index);
            self.ui
                .widget(cx, card_id)
                .set_visible(cx, product.is_some());
            let Some(product) = product else {
                continue;
            };
            let image_url = product
                .images
                .iter()
                .min_by_key(|image| image.position)
                .map(|image| image.url.clone());
            if let Some(image_url) = image_url {
                self.queue_image(cx, image_id, &image_url);
            }
        }
    }

    pub(in crate::app) fn request_home_category_products(&mut self, cx: &mut Cx) {
        if self.home_category_loaded
            || self.home_category_loading_slug.is_some()
            || self.catalogue_categories.is_empty()
        {
            return;
        }
        let seed = self.ensure_launch_seed();
        let index = if !self.persistent_state.settings.rotate_home_category {
            self.catalogue_categories
                .iter()
                .position(|category| category.slug.eq_ignore_ascii_case("dress"))
                .filter(|idx| {
                    !self
                        .home_category_tried_slugs
                        .iter()
                        .any(|slug| slug == &self.catalogue_categories[*idx].slug)
                })
                .or_else(|| {
                    choose_home_category_index(
                        &self.catalogue_categories,
                        &self.home_category_tried_slugs,
                        None,
                        seed,
                    )
                })
        } else {
            let last_slug = self.persistent_state.last_home_category.as_deref();
            choose_home_category_index(
                &self.catalogue_categories,
                &self.home_category_tried_slugs,
                last_slug,
                seed,
            )
        };
        let Some(index) = index else {
            self.home_category_loaded = true;
            self.render_home_category_products(cx);
            return;
        };
        let category = self.catalogue_categories[index].clone();
        self.home_category_slug = Some(category.slug.clone());
        self.home_category_name = Some(category.name);
        self.home_category_loading_slug = Some(category.slug.clone());
        self.home_category_tried_slugs.push(category.slug.clone());
        self.home_category_items.clear();
        self.ui
            .widget(cx, ids!(home_category_strip_scroll))
            .set_scroll_pos(cx, Default::default());
        self.render_home_category_products(cx);

        let sort_param = self
            .persistent_state
            .settings
            .default_sort
            .as_api_param()
            .to_owned();
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(1),
                page_size: Some(HOME_CATEGORY_STRIP_SLOTS as u32),
                category: Some(category.slug),
                sort: Some(sort_param),
                ..Default::default()
            }) {
                self.home_category_loading_slug = None;
                self.home_category_loaded = true;
                self.ui
                    .label(cx, ids!(home_category_subtitle))
                    .set_text(cx, &format!("Category spotlight unavailable: {error}"));
            }
        }
    }

    pub(in crate::app) fn is_home_category_request(
        &self,
        filters: &fsociety_api::ProductFilters,
    ) -> bool {
        self.home_category_loading_slug.is_some()
            && filters.page == Some(1)
            && filters.page_size == Some(HOME_CATEGORY_STRIP_SLOTS as u32)
            && filters.category.as_deref() == self.home_category_loading_slug.as_deref()
            && filters.q.is_none()
            && filters.sort.as_deref()
                == Some(self.persistent_state.settings.default_sort.as_api_param())
    }

    pub(in crate::app) fn is_home_dress_request(
        &self,
        filters: &fsociety_api::ProductFilters,
    ) -> bool {
        self.home_showcase_page.is_some()
            && filters.page == self.home_showcase_page
            && filters.page_size == Some(HOME_POOL_PAGE_SIZE)
            && filters.category.is_none()
            && filters.q.is_none()
            && filters.sort.as_deref() == Some("newest")
    }

    pub(in crate::app) fn request_catalogue_page(&mut self, cx: &mut Cx, page: u32) {
        if page <= 1 {
            self.catalogue_page = 0;
            self.catalogue_total = 0;
            self.catalogue_products.clear();
            self.catalogue_items.clear();
            self.catalogue_loading_page = None;
            self.ui
                .widget(cx, ids!(catalogue_content))
                .set_scroll_pos(cx, Default::default());
            for row in catalogue_row_paths() {
                self.ui.view(cx, row).set_visible(cx, false);
            }
        }
        if self.catalogue_loading_page.is_some()
            || (page > 1 && self.catalogue_items.len() >= self.catalogue_total as usize)
        {
            return;
        }

        self.catalogue_retry_page = None;
        self.ui
            .widget(cx, ids!(catalogue_retry_button))
            .set_visible(cx, false);
        self.catalogue_loading_page = Some(page.max(1));
        let show_initial_skeleton =
            self.catalogue_items.is_empty() && matches!(&self.route, Some(routes::Route::Shop));
        self.ui
            .view(cx, ids!(shop_loading_skeleton))
            .set_visible(cx, show_initial_skeleton);
        for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, show_initial_skeleton);
        }
        let search_query = self.active_search_query();
        self.ui.label(cx, ids!(product_status)).set_text(
            cx,
            if self.catalogue_items.is_empty() {
                if search_query.is_some() {
                    "Searching the live catalogue…"
                } else {
                    "Loading the live collection…"
                }
            } else {
                "Loading more pieces…"
            },
        );
        self.ui
            .widget(cx, ids!(catalogue_page_label))
            .set_visible(cx, true);

        let sort_param = self
            .persistent_state
            .settings
            .default_sort
            .as_api_param()
            .to_owned();
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(page.max(1)),
                page_size: Some(CATALOGUE_PAGE_SIZE),
                category: self.selected_category.clone(),
                q: search_query,
                sort: Some(sort_param),
                ..Default::default()
            }) {
                self.catalogue_loading_page = None;
                self.catalogue_retry_page = Some(page.max(1));
                self.ui
                    .widget(cx, ids!(catalogue_retry_button))
                    .set_visible(cx, matches!(&self.route, Some(routes::Route::Shop)));
                self.ui
                    .label(cx, ids!(product_status))
                    .set_text(cx, &format!("Catalogue unavailable: {error}"));
                self.ui
                    .view(cx, ids!(shop_loading_skeleton))
                    .set_visible(cx, false);
                for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
                    let skeleton = self.ui.widget(cx, skeleton_id);
                    crate::ui::set_fireflies_active(cx, &skeleton, false);
                }
            }
        }
    }

    pub(in crate::app) fn is_current_catalogue_request(
        &self,
        filters: &fsociety_api::ProductFilters,
    ) -> bool {
        let active_query = self.active_search_query();
        filters.page == self.catalogue_loading_page
            && filters.page_size == Some(CATALOGUE_PAGE_SIZE)
            && filters.category.as_deref() == self.selected_category.as_deref()
            && filters.q.as_deref() == active_query.as_deref()
            && filters.sort.as_deref()
                == Some(self.persistent_state.settings.default_sort.as_api_param())
    }

    pub(in crate::app) fn maybe_load_more_products(&mut self, cx: &mut Cx) {
        let fetched_up_to = (self.catalogue_page as u64).saturating_mul(CATALOGUE_PAGE_SIZE as u64);
        if !matches!(&self.route, Some(routes::Route::Shop))
            || self.catalogue_loading_page.is_some()
            || self.catalogue_retry_page.is_some()
            || self.catalogue_page == 0
            || self.catalogue_items.is_empty()
            || fetched_up_to >= self.catalogue_total
        {
            return;
        }
        let portal = self.ui.widget(cx, ids!(shop_grid_portal));
        let first_row = crate::shop_portal::shop_portal_first_row(cx, &portal);
        let total_rows = self.catalogue_items.len().div_ceil(2);
        if total_rows.saturating_sub(first_row) <= 5 {
            self.request_catalogue_page(cx, self.catalogue_page.saturating_add(1));
        }
    }
}
