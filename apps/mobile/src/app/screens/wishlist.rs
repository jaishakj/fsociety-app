use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use std::collections::HashMap;

pub(in crate::app) fn wishlist_category_count(items: &[fsociety_store::WishlistItem]) -> usize {
    let mut categories = Vec::<&str>::new();
    for item in items {
        if !categories.contains(&item.category_name.as_str()) {
            categories.push(item.category_name.as_str());
        }
    }
    categories.len()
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

        let is_empty = self.persistent_state.wishlist.items.is_empty();
        self.ui
            .widget(cx, ids!(wishlist_empty_state))
            .set_visible(cx, is_empty);
        self.ui
            .widget(cx, ids!(wishlist_items_portal))
            .set_visible(cx, !is_empty);
        self.ui
            .widget(cx, ids!(wishlist_shop_button))
            .set_visible(cx, is_empty);

        let portal = self.ui.widget(cx, ids!(wishlist_items_portal));
        if is_empty {
            crate::list_portals::set_wishlist_portal_data(cx, &portal, Vec::new(), HashMap::new());
            self.set_label_if_changed(cx, ids!(wishlist_heading), "Nothing saved yet.");
            self.set_label_if_changed(
                cx,
                ids!(wishlist_intro),
                "Save any piece from its product page to revisit it anytime.",
            );
            self.set_label_if_changed(cx, ids!(wishlist_status), "");
            return;
        }

        let cat_count = wishlist_category_count(&self.persistent_state.wishlist.items);
        let heading = format!("{count} saved piece{}", if count == 1 { "" } else { "s" });
        let intro = format!(
            "Across {cat_count} categor{} · tap Open for sizes and details, or X to remove.",
            if cat_count == 1 { "y" } else { "ies" }
        );
        self.set_label_if_changed(cx, ids!(wishlist_heading), &heading);
        self.set_label_if_changed(cx, ids!(wishlist_intro), &intro);

        let show_restock_notes = self.persistent_state.settings.restock_watch_alerts;
        let items = self.persistent_state.wishlist.items.clone();
        let mut stock_notes = HashMap::new();
        if show_restock_notes {
            for item in &items {
                if let Some(product) = self.find_cached_product(&item.id) {
                    let note = match product.stock {
                        0 => " · Sold out".to_owned(),
                        1..=3 => format!(" · Only {} left", product.stock),
                        _ => " · In stock".to_owned(),
                    };
                    stock_notes.insert(item.id.clone(), note);
                }
            }
        }
        crate::list_portals::set_wishlist_portal_data(cx, &portal, items, stock_notes);
        self.set_label_if_changed(
            cx,
            ids!(wishlist_status),
            "Saved on this device. Tap Open for live stock and pricing.",
        );
    }

    pub(in crate::app) fn open_wishlist_item(&mut self, cx: &mut Cx, product_id: &str) {
        let Some(slug) = self
            .persistent_state
            .wishlist
            .items
            .iter()
            .find(|item| item.id == product_id)
            .map(|item| item.slug.clone())
        else {
            return;
        };
        self.navigate_to(cx, routes::Route::Product(slug));
    }

    pub(in crate::app) fn remove_wishlist_item(&mut self, cx: &mut Cx, product_id: &str) {
        let Some(index) = self
            .persistent_state
            .wishlist
            .items
            .iter()
            .position(|item| item.id == product_id)
        else {
            return;
        };
        let Some(removed) = self.persistent_state.wishlist.items.get(index).cloned() else {
            return;
        };
        self.last_removed_wishlist = Some((index, removed.clone()));
        self.persistent_state.wishlist.remove(&removed.id);
        self.persist_state();
        self.render_wishlist(cx);
        self.ui
            .label(cx, ids!(wishlist_undo_label))
            .set_text(cx, &format!("Removed {}", removed.name));
        self.ui
            .view(cx, ids!(wishlist_undo_bar))
            .set_visible(cx, true);
    }

    pub(in crate::app) fn undo_remove_wishlist_item(&mut self, cx: &mut Cx) {
        let Some((index, item)) = self.last_removed_wishlist.take() else {
            return;
        };
        let insert_at = index.min(self.persistent_state.wishlist.items.len());
        self.persistent_state.wishlist.items.insert(insert_at, item);
        self.persist_state();
        self.ui
            .view(cx, ids!(wishlist_undo_bar))
            .set_visible(cx, false);
        self.render_wishlist(cx);
    }
}
