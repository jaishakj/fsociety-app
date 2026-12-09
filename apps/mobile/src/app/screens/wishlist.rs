use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};

pub(in crate::app) const WISHLIST_SLOTS: usize = 12;

pub(in crate::app) fn wishlist_open_button_ids() -> [&'static [LiveId]; WISHLIST_SLOTS] {
    [
        ids!(wishlist_item_open_0),
        ids!(wishlist_item_open_1),
        ids!(wishlist_item_open_2),
        ids!(wishlist_item_open_3),
        ids!(wishlist_item_open_4),
        ids!(wishlist_item_open_5),
        ids!(wishlist_item_open_6),
        ids!(wishlist_item_open_7),
        ids!(wishlist_item_open_8),
        ids!(wishlist_item_open_9),
        ids!(wishlist_item_open_10),
        ids!(wishlist_item_open_11),
    ]
}

pub(in crate::app) fn wishlist_remove_button_ids() -> [&'static [LiveId]; WISHLIST_SLOTS] {
    [
        ids!(wishlist_item_remove_0),
        ids!(wishlist_item_remove_1),
        ids!(wishlist_item_remove_2),
        ids!(wishlist_item_remove_3),
        ids!(wishlist_item_remove_4),
        ids!(wishlist_item_remove_5),
        ids!(wishlist_item_remove_6),
        ids!(wishlist_item_remove_7),
        ids!(wishlist_item_remove_8),
        ids!(wishlist_item_remove_9),
        ids!(wishlist_item_remove_10),
        ids!(wishlist_item_remove_11),
    ]
}

fn wishlist_row_ids() -> [&'static [LiveId]; WISHLIST_SLOTS] {
    [
        ids!(wishlist_item_row_0),
        ids!(wishlist_item_row_1),
        ids!(wishlist_item_row_2),
        ids!(wishlist_item_row_3),
        ids!(wishlist_item_row_4),
        ids!(wishlist_item_row_5),
        ids!(wishlist_item_row_6),
        ids!(wishlist_item_row_7),
        ids!(wishlist_item_row_8),
        ids!(wishlist_item_row_9),
        ids!(wishlist_item_row_10),
        ids!(wishlist_item_row_11),
    ]
}

fn wishlist_image_ids() -> [&'static [LiveId]; WISHLIST_SLOTS] {
    [
        ids!(wishlist_item_image_0),
        ids!(wishlist_item_image_1),
        ids!(wishlist_item_image_2),
        ids!(wishlist_item_image_3),
        ids!(wishlist_item_image_4),
        ids!(wishlist_item_image_5),
        ids!(wishlist_item_image_6),
        ids!(wishlist_item_image_7),
        ids!(wishlist_item_image_8),
        ids!(wishlist_item_image_9),
        ids!(wishlist_item_image_10),
        ids!(wishlist_item_image_11),
    ]
}

fn wishlist_detail_ids() -> [&'static [LiveId]; WISHLIST_SLOTS] {
    [
        ids!(wishlist_item_details_0),
        ids!(wishlist_item_details_1),
        ids!(wishlist_item_details_2),
        ids!(wishlist_item_details_3),
        ids!(wishlist_item_details_4),
        ids!(wishlist_item_details_5),
        ids!(wishlist_item_details_6),
        ids!(wishlist_item_details_7),
        ids!(wishlist_item_details_8),
        ids!(wishlist_item_details_9),
        ids!(wishlist_item_details_10),
        ids!(wishlist_item_details_11),
    ]
}

impl App {
    pub(in crate::app) fn render_wishlist(&mut self, cx: &mut Cx) {
        let count = self.persistent_state.wishlist.items.len();
        let count_label = if count == 0 {
            String::new()
        } else {
            count.to_string()
        };
        self.ui
            .widget(cx, ids!(saved_button))
            .set_text(cx, &count_label);
        self.ui
            .widget(cx, ids!(account_saved_chip))
            .set_text(cx, &format!("SAVED ({count})"));

        let row_ids = wishlist_row_ids();
        let image_ids = wishlist_image_ids();
        let detail_ids = wishlist_detail_ids();

        for row in row_ids {
            self.ui.view(cx, row).set_visible(cx, false);
        }

        let is_empty = self.persistent_state.wishlist.items.is_empty();
        self.ui
            .widget(cx, ids!(wishlist_empty_state))
            .set_visible(cx, is_empty);
        self.ui
            .view(cx, ids!(wishlist_items_list))
            .set_visible(cx, !is_empty);
        self.ui
            .widget(cx, ids!(wishlist_shop_button))
            .set_visible(cx, is_empty);

        if is_empty {
            self.ui
                .label(cx, ids!(wishlist_heading))
                .set_text(cx, "Nothing saved yet.");
            self.ui.label(cx, ids!(wishlist_intro)).set_text(
                cx,
                "Save any piece from its product page to revisit it anytime.",
            );
            self.ui.label(cx, ids!(wishlist_status)).set_text(cx, "");
            return;
        }

        let mut categories = Vec::<&str>::new();
        for item in &self.persistent_state.wishlist.items {
            if !categories.contains(&item.category_name.as_str()) {
                categories.push(item.category_name.as_str());
            }
        }
        let cat_count = categories.len();
        self.ui.label(cx, ids!(wishlist_heading)).set_text(
            cx,
            &format!("{count} saved piece{}", if count == 1 { "" } else { "s" }),
        );
        self.ui.label(cx, ids!(wishlist_intro)).set_text(
            cx,
            &format!(
                "Across {cat_count} categor{} · tap Open for sizes and details, or X to remove.",
                if cat_count == 1 { "y" } else { "ies" }
            ),
        );

        let show_restock_notes = self.persistent_state.settings.restock_watch_alerts;
        let items = self
            .persistent_state
            .wishlist
            .items
            .iter()
            .take(WISHLIST_SLOTS)
            .cloned()
            .collect::<Vec<_>>();
        for (index, item) in items.iter().enumerate() {
            let row = row_ids[index];
            let image = image_ids[index];
            let details = detail_ids[index];
            self.ui.view(cx, row).set_visible(cx, true);
            let stock_note = if show_restock_notes {
                self.find_cached_product(&item.id)
                    .map(|product| match product.stock {
                        0 => " · SOLD OUT".to_owned(),
                        1..=3 => format!(" · ONLY {} LEFT", product.stock),
                        _ => " · IN STOCK".to_owned(),
                    })
                    .unwrap_or_default()
            } else {
                String::new()
            };
            self.ui.label(cx, details).set_text(
                cx,
                &format!(
                    "{}\n{} {} · {}{}",
                    item.name, item.currency, item.price, item.category_name, stock_note
                ),
            );
            if let Some(url) = item.image.as_deref() {
                self.queue_image(cx, image, url);
            }
        }

        let status = if count > WISHLIST_SLOTS {
            format!("Showing the first {WISHLIST_SLOTS} of {count} saved pieces.")
        } else {
            "Saved on this device. Tap Open for live stock and pricing.".to_owned()
        };
        self.ui
            .label(cx, ids!(wishlist_status))
            .set_text(cx, &status);
    }

    pub(in crate::app) fn open_wishlist_item(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some(slug) = self
            .persistent_state
            .wishlist
            .items
            .get(slot_index)
            .map(|item| item.slug.clone())
        else {
            return;
        };
        self.navigate_to(cx, routes::Route::Product(slug));
    }

    pub(in crate::app) fn remove_wishlist_item(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some(item_id) = self
            .persistent_state
            .wishlist
            .items
            .get(slot_index)
            .map(|item| item.id.clone())
        else {
            return;
        };
        self.persistent_state.wishlist.remove(&item_id);
        self.persist_state();
        self.render_wishlist(cx);
    }
}
