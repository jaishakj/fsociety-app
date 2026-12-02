use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};

impl App {
    pub(in crate::app) fn catalogue_image_tap(
        &self,
        cx: &mut Cx,
        event: &Event,
    ) -> Option<routes::Route> {
        for (index, image_id) in [
            ids!(catalogue_image_0),
            ids!(catalogue_image_1),
            ids!(catalogue_image_2),
            ids!(catalogue_image_3),
        ]
        .iter()
        .enumerate()
        {
            let Some(slug) = self.catalogue_products.get(index) else {
                continue;
            };
            let area = self.ui.widget(cx, *image_id).area();
            if let Hit::FingerUp(up) = event.hits(cx, area) {
                let dx = up.abs.x - up.abs_start.x;
                let dy = up.abs.y - up.abs_start.y;
                if up.is_over && !up.is_sweep && !up.cancelled && dx * dx + dy * dy < 144.0 {
                    return Some(routes::Route::Product(slug.clone()));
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

    pub(in crate::app) fn request_catalogue_page(&mut self, cx: &mut Cx, page: u32) {
        const PAGE_SIZE: u32 = 4;
        self.catalogue_page = page.max(1);
        self.catalogue_products.clear();
        self.featured_slug = None;
        self.ui
            .view(cx, ids!(featured_product_showcase))
            .set_visible(cx, false);
        self.ui
            .view(cx, ids!(catalogue_row_1))
            .set_visible(cx, false);
        self.ui
            .view(cx, ids!(catalogue_row_2))
            .set_visible(cx, false);
        self.ui.label(cx, ids!(product_status)).set_text(
            cx,
            &format!("Loading products · page {}…", self.catalogue_page),
        );
        self.ui
            .label(cx, ids!(catalogue_page_label))
            .set_text(cx, &format!("PAGE {}", self.catalogue_page));
        self.ui
            .widget(cx, ids!(catalogue_content))
            .set_scroll_pos(cx, Default::default());
        self.ui
            .widget(cx, ids!(catalogue_previous))
            .set_disabled(cx, self.catalogue_page <= 1);
        self.ui
            .widget(cx, ids!(catalogue_next))
            .set_disabled(cx, false);
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(self.catalogue_page),
                page_size: Some(PAGE_SIZE),
                category: self.selected_category.clone(),
                sort: Some("newest".to_owned()),
                ..Default::default()
            }) {
                self.ui
                    .label(cx, ids!(product_status))
                    .set_text(cx, &format!("Catalogue unavailable: {error}"));
            }
        }
    }

    pub(in crate::app) fn is_current_catalogue_request(
        &self,
        filters: &fsociety_api::ProductFilters,
    ) -> bool {
        matches!(&self.route, Some(routes::Route::Home | routes::Route::Shop))
            && filters.page.unwrap_or(1) == self.catalogue_page
            && filters.category.as_deref() == self.selected_category.as_deref()
    }
}
