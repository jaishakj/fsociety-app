use super::catalogue::shuffle_with_seed;
use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;

/// API page size for fetching footwear products (appends further pages until API `total`).
pub(in crate::app) const SHOES_PAGE_SIZE: u32 = 32;

/// Horizontal preview rail count for the "LIVE ROTATION PREVIEW" carousel on Shoes.
/// This is a design preview, NOT a data cap: every fetched footwear item renders
/// directly below in the virtualized `ShoesGridPortal`.
pub(crate) const SHOES_DROP_PREVIEW_COUNT: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ShoesFilterMode {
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

impl App {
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
            && filters.page == self.shoes_loading_page
            && filters.page_size == Some(SHOES_PAGE_SIZE)
            && filters.q.is_none()
    }

    pub(in crate::app) fn request_shoes_products(&mut self, cx: &mut Cx) {
        if self.shoes_loading || self.shoes_loaded {
            return;
        }
        self.request_shoes_page(cx, 1);
    }

    pub(in crate::app) fn request_shoes_page(&mut self, cx: &mut Cx, page: u32) {
        if page <= 1 {
            self.shoes_page = 0;
            self.shoes_total = 0;
            self.shoes_items.clear();
            self.shoes_loading_page = None;
            self.shoes_loaded = false;
        }
        if self.shoes_loading {
            return;
        }
        let Some(category_slug) = resolve_footwear_category_slug(&self.catalogue_categories) else {
            if self.catalogue_categories.is_empty() {
                if let Some(worker) = self.data.as_ref() {
                    if let Err(error) = worker.categories() {
                        self.shoes_error = Some(error);
                        self.render_shoes(cx);
                        return;
                    }
                }
                self.shoes_error = None;
                self.render_shoes_with_status(cx, "Connecting to Footwear Vault…");
            } else {
                self.shoes_loaded = true;
                self.shoes_error = None;
                self.render_shoes(cx);
            }
            return;
        };

        let target_page = page.max(1);
        self.shoes_loading = true;
        self.shoes_loading_page = Some(target_page);
        self.shoes_error = None;
        let status = if self.shoes_items.is_empty() {
            "Loading live footwear drops…"
        } else {
            "Loading more pairs…"
        };
        self.render_shoes_with_status(cx, status);

        if let Some(worker) = self.data.as_ref() {
            self.load_watchdog.shoes = Some(Cx::monotonic_now());
            self.arm_load_watchdog();
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(target_page),
                page_size: Some(SHOES_PAGE_SIZE),
                category: Some(category_slug),
                sort: Some("newest".to_owned()),
                ..Default::default()
            }) {
                self.load_watchdog.shoes = None;
                self.shoes_loading = false;
                self.shoes_loading_page = None;
                self.shoes_loaded = false;
                self.shoes_error = Some(error);
                self.render_shoes(cx);
            }
        }
    }

    pub(in crate::app) fn maybe_load_more_shoes(&mut self, cx: &mut Cx) {
        let fetched_up_to = (self.shoes_page as u64).saturating_mul(SHOES_PAGE_SIZE as u64);
        if !matches!(&self.route, Some(routes::Route::Shoes))
            || self.shoes_loading
            || self.shoes_error.is_some()
            || self.shoes_page == 0
            || self.shoes_items.is_empty()
            || fetched_up_to >= self.shoes_total
        {
            return;
        }
        let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        let first_row = crate::list_portals::shoes_portal_first_row(cx, &portal);
        let total_rows = 1 + self.visible_shoes_items().len().div_ceil(2);
        if total_rows.saturating_sub(first_row) <= 5 {
            self.request_shoes_page(cx, self.shoes_page.saturating_add(1));
        }
    }

    fn render_shoes_with_status(&mut self, cx: &mut Cx, status: &str) {
        let visible_items = self.visible_shoes_items();
        let is_shoes_route = matches!(&self.route, Some(routes::Route::Shoes));
        let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        crate::list_portals::set_shoes_portal_state(
            cx,
            &portal,
            crate::list_portals::ShoesPortalState {
                items: visible_items,
                filter_mode: self.shoes_filter_mode,
                show_badges: self.persistent_state.settings.show_stock_badges,
                mascots_enabled: self.persistent_state.settings.mascots_enabled,
                reduced_motion: self.persistent_state.settings.reduced_motion,
                route_active: is_shoes_route,
                loading: self.shoes_loading,
                has_error: self.shoes_error.is_some(),
                has_raw_items: !self.shoes_items.is_empty(),
                status_text: status.to_owned(),
                mascot_status_text: self.kicks_mascot_status_text.clone(),
            },
        );
    }

    pub(in crate::app) fn render_shoes(&mut self, cx: &mut Cx) {
        let visible_items = self.visible_shoes_items();
        let total_visible = visible_items.len();
        let fetched_up_to = (self.shoes_page as u64).saturating_mul(SHOES_PAGE_SIZE as u64);
        let api_total = self.shoes_total;
        let status = if let Some(error) = self.shoes_error.as_deref() {
            format!("Footwear drops unavailable: {error}")
        } else if self.shoes_loading && self.shoes_items.is_empty() {
            "Syncing Footwear Vault…".to_owned()
        } else if total_visible == 0 {
            if self.shoes_items.is_empty() {
                "No pairs found in Footwears right now.".to_owned()
            } else {
                "All pairs match Sold Out filter. Tap ALL to view archived editions.".to_owned()
            }
        } else if api_total > 0 && fetched_up_to < api_total {
            format!("Showing {total_visible} of {api_total} live pairs · scroll to load more")
        } else {
            format!(
                "{total_visible} live pair{} in vault · tap any sneaker to inspect",
                if total_visible == 1 { "" } else { "s" }
            )
        };
        let is_shoes_route = matches!(&self.route, Some(routes::Route::Shoes));
        let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        crate::list_portals::set_shoes_portal_state(
            cx,
            &portal,
            crate::list_portals::ShoesPortalState {
                items: visible_items,
                filter_mode: self.shoes_filter_mode,
                show_badges: self.persistent_state.settings.show_stock_badges,
                mascots_enabled: self.persistent_state.settings.mascots_enabled,
                reduced_motion: self.persistent_state.settings.reduced_motion,
                route_active: is_shoes_route,
                loading: self.shoes_loading,
                has_error: self.shoes_error.is_some(),
                has_raw_items: !self.shoes_items.is_empty(),
                status_text: status,
                mascot_status_text: self.kicks_mascot_status_text.clone(),
            },
        );
    }
}
