use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};

pub(in crate::app) const CATALOGUE_PAGE_SIZE: u32 = 8;
pub(in crate::app) const CATALOGUE_CAPACITY: usize = 64;
const PREFETCH_DISTANCE: f64 = 960.0;

#[derive(Clone)]
pub(in crate::app) struct ProductCardPaths {
    pub card: Vec<LiveId>,
    pub image: Vec<LiveId>,
    pub name: Vec<LiveId>,
    pub price: Vec<LiveId>,
    pub meta: Vec<LiveId>,
    pub open: Vec<LiveId>,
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

fn stock_summary(stock: u32) -> String {
    match stock {
        0 => "SOLD OUT".to_owned(),
        1..=3 => format!("ONLY {stock} LEFT"),
        _ => "IN STOCK".to_owned(),
    }
}

fn is_details_button_tap(app: &App, cx: &mut Cx, event: &Event, card: &ProductCardPaths) -> bool {
    if let Hit::FingerUp(up) = event.hits(cx, app.ui.widget(cx, &card.open).area()) {
        let dx = up.abs.x - up.abs_start.x;
        let dy = up.abs.y - up.abs_start.y;
        return up.is_over && !up.cancelled && dx * dx + dy * dy < 144.0;
    }
    false
}

pub(in crate::app) fn catalogue_card_paths() -> Vec<ProductCardPaths> {
    (0..CATALOGUE_CAPACITY)
        .map(|index| {
            let parent = format!("catalogue_card_{index}");
            ProductCardPaths {
                card: path(&parent),
                image: child_path(&parent, "catalogue_image"),
                name: child_path(&parent, "catalogue_name"),
                price: child_path(&parent, "catalogue_price"),
                meta: child_path(&parent, "catalogue_meta"),
                open: child_path(&parent, "catalogue_open"),
            }
        })
        .collect()
}

pub(in crate::app) fn home_dress_card_paths() -> Vec<ProductCardPaths> {
    (0..4)
        .map(|index| {
            let parent = format!("home_dress_card_{index}");
            ProductCardPaths {
                card: path(&parent),
                image: child_path(&parent, "catalogue_image"),
                name: child_path(&parent, "catalogue_name"),
                price: child_path(&parent, "catalogue_price"),
                meta: child_path(&parent, "catalogue_meta"),
                open: child_path(&parent, "catalogue_open"),
            }
        })
        .collect()
}

pub(in crate::app) fn related_product_card_paths() -> Vec<ProductCardPaths> {
    (0..2)
        .map(|index| {
            let parent = format!("related_product_card_{index}");
            ProductCardPaths {
                card: path(&parent),
                image: child_path(&parent, "catalogue_image"),
                name: child_path(&parent, "catalogue_name"),
                price: child_path(&parent, "catalogue_price"),
                meta: child_path(&parent, "catalogue_meta"),
                open: child_path(&parent, "catalogue_open"),
            }
        })
        .collect()
}

pub(in crate::app) fn catalogue_row_paths() -> Vec<Vec<LiveId>> {
    (1..=32)
        .map(|row| path(&format!("catalogue_row_{row}")))
        .collect()
}

impl App {
    pub(in crate::app) fn catalogue_image_tap(
        &self,
        cx: &mut Cx,
        event: &Event,
    ) -> Option<routes::Route> {
        if matches!(&self.route, Some(routes::Route::Shop)) {
            for (index, card) in catalogue_card_paths().iter().enumerate() {
                if index >= self.catalogue_products.len() {
                    break;
                }
                // The child button has its own action in handle_actions. Let
                // that route the tap so the whole-card hit cannot push the
                // same product twice onto the navigation stack.
                if is_details_button_tap(self, cx, event, card) {
                    continue;
                }
                if let Hit::FingerUp(up) = event.hits(cx, self.ui.widget(cx, &card.card).area()) {
                    let dx = up.abs.x - up.abs_start.x;
                    let dy = up.abs.y - up.abs_start.y;
                    if up.is_over && !up.cancelled && dx * dx + dy * dy < 144.0 {
                        return Some(routes::Route::Product(
                            self.catalogue_products[index].clone(),
                        ));
                    }
                }
            }
        }

        if matches!(&self.route, Some(routes::Route::Home)) {
            for (index, card) in home_dress_card_paths().iter().enumerate() {
                let Some(product) = self.home_dress_items.get(index) else {
                    continue;
                };
                if is_details_button_tap(self, cx, event, card) {
                    continue;
                }
                if let Hit::FingerUp(up) = event.hits(cx, self.ui.widget(cx, &card.card).area()) {
                    let dx = up.abs.x - up.abs_start.x;
                    let dy = up.abs.y - up.abs_start.y;
                    if up.is_over && !up.cancelled && dx * dx + dy * dy < 144.0 {
                        return Some(routes::Route::Product(product.slug.clone()));
                    }
                }
            }
        }

        for (index, card) in related_product_card_paths().iter().enumerate() {
            let Some(product) = self.related_products.get(index) else {
                continue;
            };
            if is_details_button_tap(self, cx, event, card) {
                continue;
            }
            if let Hit::FingerUp(up) = event.hits(cx, self.ui.widget(cx, &card.card).area()) {
                let dx = up.abs.x - up.abs_start.x;
                let dy = up.abs.y - up.abs_start.y;
                if up.is_over && !up.cancelled && dx * dx + dy * dy < 144.0 {
                    return Some(routes::Route::Product(product.slug.clone()));
                }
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
    }

    pub(in crate::app) fn render_catalogue_products(&mut self, cx: &mut Cx) {
        let cards = catalogue_card_paths();
        for (index, card) in cards.iter().enumerate() {
            let product = self.catalogue_items.get(index);
            self.ui
                .widget(cx, &card.card)
                .set_visible(cx, product.is_some());
            let Some(product) = product else {
                continue;
            };
            self.ui.label(cx, &card.name).set_text(cx, &product.name);
            let stock = stock_summary(product.stock);
            self.ui
                .label(cx, &card.price)
                .set_text(cx, &format!("{} {}", product.currency, product.price));
            self.ui
                .label(cx, &card.meta)
                .set_text(cx, &format!("{}  ·  {stock}", product.category.name));
            let image_url = product
                .images
                .iter()
                .min_by_key(|image| image.position)
                .map(|image| image.url.clone());
            if let Some(image_url) = image_url {
                self.queue_image(cx, &card.image, &image_url);
            }
        }
        for (row_index, row) in catalogue_row_paths().iter().enumerate() {
            let start = row_index * 2;
            self.ui
                .view(cx, row)
                .set_visible(cx, start < self.catalogue_items.len());
        }
        let show_initial_skeleton = self.catalogue_items.is_empty()
            && self.catalogue_loading_page.is_some()
            && matches!(&self.route, Some(routes::Route::Shop));
        self.ui
            .view(cx, ids!(shop_loading_skeleton))
            .set_visible(cx, show_initial_skeleton);
        for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, show_initial_skeleton);
        }
    }

    pub(in crate::app) fn render_home_dress_products(&mut self, cx: &mut Cx) {
        for (index, card) in home_dress_card_paths().iter().enumerate() {
            let product = self.home_dress_items.get(index);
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
            self.ui.label(cx, &card.meta).set_text(
                cx,
                &format!(
                    "{}  ·  {}",
                    product.category.name,
                    stock_summary(product.stock)
                ),
            );
            let image_url = product
                .images
                .iter()
                .min_by_key(|image| image.position)
                .map(|image| image.url.clone());
            if let Some(image_url) = image_url {
                self.queue_image(cx, &card.image, &image_url);
            }
        }
        self.ui.label(cx, ids!(home_dress_status)).set_text(
            cx,
            if self.home_dress_items.is_empty() {
                "Dresses will appear here when the catalogue is available."
            } else {
                "Curated from the live FSOCIETY collection."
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
        if self.home_dress_loaded {
            return;
        }
        self.ui
            .label(cx, ids!(home_dress_status))
            .set_text(cx, "Loading the latest dresses…");
        self.ui
            .view(cx, ids!(home_dress_loading_skeleton))
            .set_visible(cx, true);
        for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, true);
        }
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(1),
                page_size: Some(4),
                category: Some("dress".to_owned()),
                sort: Some("newest".to_owned()),
                ..Default::default()
            }) {
                self.ui
                    .label(cx, ids!(home_dress_status))
                    .set_text(cx, &format!("Dress edit unavailable: {error}"));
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

    pub(in crate::app) fn is_home_dress_request(
        &self,
        filters: &fsociety_api::ProductFilters,
    ) -> bool {
        matches!(&self.route, Some(routes::Route::Home))
            && filters.page.unwrap_or(1) == 1
            && filters.page_size == Some(4)
            && filters.category.as_deref() == Some("dress")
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
                self.ui.view(cx, &row).set_visible(cx, false);
            }
        }
        if self.catalogue_loading_page.is_some()
            || self.catalogue_items.len() >= CATALOGUE_CAPACITY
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
        self.ui.label(cx, ids!(product_status)).set_text(
            cx,
            if self.catalogue_items.is_empty() {
                "Loading the live collection…"
            } else {
                "Loading more pieces…"
            },
        );
        self.ui
            .widget(cx, ids!(catalogue_page_label))
            .set_visible(cx, true);

        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(page.max(1)),
                page_size: Some(CATALOGUE_PAGE_SIZE),
                category: self.selected_category.clone(),
                sort: Some("newest".to_owned()),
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
        filters.page == self.catalogue_loading_page
            && filters.page_size == Some(CATALOGUE_PAGE_SIZE)
            && filters.category.as_deref() == self.selected_category.as_deref()
            && filters.sort.as_deref() == Some("newest")
    }

    pub(in crate::app) fn maybe_load_more_products(&mut self, cx: &mut Cx) {
        if !matches!(&self.route, Some(routes::Route::Shop))
            || self.catalogue_loading_page.is_some()
            || self.catalogue_retry_page.is_some()
            || self.catalogue_page == 0
            || self.catalogue_items.is_empty()
            || self.catalogue_items.len() >= CATALOGUE_CAPACITY
            || self.catalogue_items.len() >= self.catalogue_total as usize
        {
            return;
        }
        let Some(extent) = self.ui.view(cx, ids!(catalogue_content)).scroll_extent() else {
            return;
        };
        let remaining = (extent.total.y - extent.visible.y - extent.pos.y).max(0.0);
        if extent.total.y <= extent.visible.y + 1.0 || remaining <= PREFETCH_DISTANCE {
            self.request_catalogue_page(cx, self.catalogue_page.saturating_add(1));
        }
    }
}
