use crate::app::{
    formatting::{cart_size_label, format_bag_subtotal},
    App,
};
use crate::ids;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};

pub(in crate::app) const BAG_IMAGE_SLOTS: usize = 8;

pub(in crate::app) fn bag_remove_button_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_remove_0),
        ids!(bag_item_remove_1),
        ids!(bag_item_remove_2),
        ids!(bag_item_remove_3),
        ids!(bag_item_remove_4),
        ids!(bag_item_remove_5),
        ids!(bag_item_remove_6),
        ids!(bag_item_remove_7),
    ]
}

pub(in crate::app) fn bag_minus_button_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_minus_0),
        ids!(bag_item_minus_1),
        ids!(bag_item_minus_2),
        ids!(bag_item_minus_3),
        ids!(bag_item_minus_4),
        ids!(bag_item_minus_5),
        ids!(bag_item_minus_6),
        ids!(bag_item_minus_7),
    ]
}

pub(in crate::app) fn bag_plus_button_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_plus_0),
        ids!(bag_item_plus_1),
        ids!(bag_item_plus_2),
        ids!(bag_item_plus_3),
        ids!(bag_item_plus_4),
        ids!(bag_item_plus_5),
        ids!(bag_item_plus_6),
        ids!(bag_item_plus_7),
    ]
}

pub(in crate::app) fn bag_save_button_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_save_0),
        ids!(bag_item_save_1),
        ids!(bag_item_save_2),
        ids!(bag_item_save_3),
        ids!(bag_item_save_4),
        ids!(bag_item_save_5),
        ids!(bag_item_save_6),
        ids!(bag_item_save_7),
    ]
}

pub(in crate::app) fn bag_open_button_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_open_0),
        ids!(bag_item_open_1),
        ids!(bag_item_open_2),
        ids!(bag_item_open_3),
        ids!(bag_item_open_4),
        ids!(bag_item_open_5),
        ids!(bag_item_open_6),
        ids!(bag_item_open_7),
    ]
}

fn bag_qty_label_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_qty_0),
        ids!(bag_item_qty_1),
        ids!(bag_item_qty_2),
        ids!(bag_item_qty_3),
        ids!(bag_item_qty_4),
        ids!(bag_item_qty_5),
        ids!(bag_item_qty_6),
        ids!(bag_item_qty_7),
    ]
}

fn bag_row_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_row_0),
        ids!(bag_item_row_1),
        ids!(bag_item_row_2),
        ids!(bag_item_row_3),
        ids!(bag_item_row_4),
        ids!(bag_item_row_5),
        ids!(bag_item_row_6),
        ids!(bag_item_row_7),
    ]
}

fn bag_image_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_image_0),
        ids!(bag_item_image_1),
        ids!(bag_item_image_2),
        ids!(bag_item_image_3),
        ids!(bag_item_image_4),
        ids!(bag_item_image_5),
        ids!(bag_item_image_6),
        ids!(bag_item_image_7),
    ]
}

fn bag_detail_ids() -> [&'static [LiveId]; BAG_IMAGE_SLOTS] {
    [
        ids!(bag_item_details_0),
        ids!(bag_item_details_1),
        ids!(bag_item_details_2),
        ids!(bag_item_details_3),
        ids!(bag_item_details_4),
        ids!(bag_item_details_5),
        ids!(bag_item_details_6),
        ids!(bag_item_details_7),
    ]
}

pub(in crate::app) fn max_quantity_for_bag_line(
    item_product_id: &str,
    item_quantity: u32,
    cart_items: &[fsociety_store::CartItem],
    product_stock: Option<u32>,
) -> u32 {
    let Some(stock) = product_stock else {
        return 99;
    };
    let total_in_bag = cart_items
        .iter()
        .filter(|entry| entry.product_id == item_product_id)
        .map(|entry| entry.quantity)
        .fold(0, u32::saturating_add);
    let remaining = stock.saturating_sub(total_in_bag);
    item_quantity.saturating_add(remaining).min(99)
}

impl App {
    fn max_quantity_for_bag_item(&self, item: &fsociety_store::CartItem) -> u32 {
        let stock = self
            .find_cached_product(&item.product_id)
            .map(|product| product.stock);
        max_quantity_for_bag_line(
            &item.product_id,
            item.quantity,
            &self.persistent_state.cart.items,
            stock,
        )
    }

    pub(in crate::app) fn render_bag(&mut self, cx: &mut Cx) {
        let count = self.persistent_state.cart.total_count();
        let count_label = if count == 0 {
            String::new()
        } else {
            count.to_string()
        };
        self.ui
            .widget(cx, ids!(bag_button))
            .set_text(cx, &count_label);
        if count != self.last_bag_count {
            self.last_bag_count = count;
            if count > 0 {
                self.pop_bag_badge(cx);
            }
        }
        self.ui
            .widget(cx, ids!(account_bag_chip))
            .set_text(cx, &format!("BAG ({count})"));

        let row_ids = bag_row_ids();
        let image_ids = bag_image_ids();
        let detail_ids = bag_detail_ids();
        let qty_ids = bag_qty_label_ids();
        let minus_ids = bag_minus_button_ids();
        let plus_ids = bag_plus_button_ids();

        for row in row_ids {
            self.ui.view(cx, row).set_visible(cx, false);
        }

        let is_empty = self.persistent_state.cart.items.is_empty();
        self.ui
            .widget(cx, ids!(bag_empty_state))
            .set_visible(cx, is_empty);
        self.ui
            .view(cx, ids!(bag_items_list))
            .set_visible(cx, !is_empty);
        let is_checkout = matches!(&self.route, Some(crate::routes::Route::Checkout));
        let reduced_motion = self.persistent_state.settings.reduced_motion;
        let readiness = if is_empty {
            0.0
        } else if self.account_profile_ready {
            1.0
        } else if self.account_user.is_some() {
            0.67
        } else {
            0.34
        };
        let readiness_bar = self.ui.widget(cx, ids!(bag_readiness_bar));
        crate::kicks_fx::set_vault_progress(
            cx,
            &readiness_bar,
            readiness,
            is_checkout,
            reduced_motion,
        );

        if is_empty {
            self.ui
                .label(cx, ids!(bag_heading))
                .set_text(cx, "Your bag is ready when you are.");
            self.ui
                .label(cx, ids!(bag_intro))
                .set_text(cx, "Add a piece from the collection to review your saved bag. No payment is taken in the app yet.");
            self.ui.label(cx, ids!(bag_shipping_hint)).set_text(cx, "");
            self.ui
                .label(cx, ids!(bag_subtotal_label))
                .set_text(cx, "BAG SUBTOTAL");
            self.ui.label(cx, ids!(bag_status)).set_text(cx, "");
            self.ui
                .widget(cx, ids!(bag_checkout_button))
                .set_disabled(cx, true);
            return;
        }

        self.ui
            .label(cx, ids!(bag_heading))
            .set_text(cx, "Your FSOCIETY pieces.");
        self.ui.label(cx, ids!(bag_intro)).set_text(
            cx,
            "Adjust quantity, save pieces for later, or view details before continuing.",
        );

        let items = self
            .persistent_state
            .cart
            .items
            .iter()
            .take(BAG_IMAGE_SLOTS)
            .cloned()
            .collect::<Vec<_>>();
        for (index, item) in items.iter().enumerate() {
            let row = row_ids[index];
            let image = image_ids[index];
            let details = detail_ids[index];
            self.ui.view(cx, row).set_visible(cx, true);
            let size = item
                .size
                .as_ref()
                .map(|size| format!(" · {}", cart_size_label(size)))
                .unwrap_or_default();
            self.ui.label(cx, details).set_text(
                cx,
                &format!("{}\n{} {}{}", item.name, item.currency, item.price, size),
            );
            self.ui
                .label(cx, qty_ids[index])
                .set_text(cx, &item.quantity.to_string());
            self.ui
                .widget(cx, minus_ids[index])
                .set_disabled(cx, item.quantity <= 1);
            let max_qty = self.max_quantity_for_bag_item(item);
            self.ui
                .widget(cx, plus_ids[index])
                .set_disabled(cx, item.quantity >= max_qty);
            if let Some(url) = item.image.as_deref() {
                self.queue_image(cx, image, url);
            }
        }

        let shipping_hint = if self.account_profile_ready {
            "Shipping address is saved on your FSOCIETY account."
        } else if self.account_user.is_some() {
            "Tip: Complete your shipping address in Account to stay ready."
        } else {
            "Tip: Sign in on Account to keep your shipping address synced."
        };
        self.ui
            .label(cx, ids!(bag_shipping_hint))
            .set_text(cx, shipping_hint);

        let total_pieces = self.persistent_state.cart.total_count();
        let piece_word = if total_pieces == 1 { "PIECE" } else { "PIECES" };
        self.ui.label(cx, ids!(bag_subtotal_label)).set_text(
            cx,
            &format!(
                "BAG SUBTOTAL ({total_pieces} {piece_word}) · {}",
                format_bag_subtotal(&self.persistent_state.cart.items)
            ),
        );
        self.ui.label(cx, ids!(bag_status)).set_text(
            cx,
            if self.persistent_state.cart.items.len() > BAG_IMAGE_SLOTS {
                "Showing the first 8 items. Your subtotal includes every item in the bag."
            } else {
                "Saved catalogue prices only. Final pricing and availability are not confirmed."
            },
        );
        self.ui
            .widget(cx, ids!(bag_checkout_button))
            .set_disabled(cx, false);
    }

    pub(in crate::app) fn remove_bag_item(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some(removed) = self.persistent_state.cart.items.get(slot_index).cloned() else {
            return;
        };
        self.last_removed_bag = Some((slot_index, removed.clone()));
        self.persistent_state.cart.remove(&removed.id);
        self.persist_state();
        self.render_bag(cx);
        self.ui
            .label(cx, ids!(bag_undo_label))
            .set_text(cx, &format!("Removed {}", removed.name));
        self.ui.view(cx, ids!(bag_undo_bar)).set_visible(cx, true);
    }

    pub(in crate::app) fn undo_remove_bag_item(&mut self, cx: &mut Cx) {
        let Some((index, item)) = self.last_removed_bag.take() else {
            return;
        };
        let insert_at = index.min(self.persistent_state.cart.items.len());
        self.persistent_state.cart.items.insert(insert_at, item);
        self.persist_state();
        self.ui.view(cx, ids!(bag_undo_bar)).set_visible(cx, false);
        self.render_bag(cx);
    }

    pub(in crate::app) fn step_bag_item_quantity(
        &mut self,
        cx: &mut Cx,
        slot_index: usize,
        delta: i32,
    ) {
        let Some(item) = self.persistent_state.cart.items.get(slot_index).cloned() else {
            return;
        };
        let max_qty = self.max_quantity_for_bag_item(&item);
        if (delta > 0 && item.quantity >= max_qty) || (delta < 0 && item.quantity <= 1) {
            cx.haptic_feedback(makepad_widgets::makepad_platform::HapticFeedback::Tick);
            if delta > 0 {
                self.ui.label(cx, ids!(bag_status)).set_text(
                    cx,
                    "Your bag already contains all remaining stock for this item.",
                );
            }
            return;
        }
        let next_qty = (item.quantity as i32 + delta).clamp(1, max_qty as i32) as u32;
        self.persistent_state.cart.set_quantity(&item.id, next_qty);
        self.persist_state();
        self.render_bag(cx);
    }

    pub(in crate::app) fn save_bag_item_for_later(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some(item) = self.persistent_state.cart.items.get(slot_index).cloned() else {
            return;
        };
        if !self.persistent_state.wishlist.has(&item.product_id) {
            let slug = item
                .slug
                .clone()
                .or_else(|| {
                    self.find_cached_product(&item.product_id)
                        .map(|product| product.slug)
                })
                .unwrap_or_else(|| item.name.clone());
            self.persistent_state
                .wishlist
                .toggle(fsociety_store::WishlistItem {
                    id: item.product_id.clone(),
                    slug,
                    name: item.name.clone(),
                    price: item.price.clone(),
                    currency: item.currency.clone(),
                    image: item.image.clone(),
                    category_slug: item.category_slug.clone(),
                    category_name: item.category_name.clone(),
                });
        }
        self.persistent_state.cart.remove(&item.id);
        self.persist_state();
        self.render_wishlist(cx);
        self.render_bag(cx);
        self.ui
            .label(cx, ids!(bag_status))
            .set_text(cx, "Moved item to your Saved list.");
    }

    pub(in crate::app) fn open_bag_item(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some((product_id, saved_slug)) = self
            .persistent_state
            .cart
            .items
            .get(slot_index)
            .map(|item| (item.product_id.clone(), item.slug.clone()))
        else {
            return;
        };
        let target = saved_slug
            .or_else(|| {
                self.find_cached_product(&product_id)
                    .map(|product| product.slug)
            })
            .unwrap_or(product_id);
        self.navigate_to(cx, crate::routes::Route::Product(target));
    }

    pub(in crate::app) fn render_payment(&mut self, cx: &mut Cx) {
        let count = self.persistent_state.cart.total_count();
        let subtotal = if count == 0 {
            "—".to_owned()
        } else {
            format_bag_subtotal(&self.persistent_state.cart.items)
        };
        let count_text = if count == 0 {
            "Your bag is empty.".to_owned()
        } else {
            format!("{count} saved piece{}", if count == 1 { "" } else { "s" })
        };
        self.ui.label(cx, ids!(payment_heading)).set_text(
            cx,
            if count == 0 {
                "Your bag is empty."
            } else {
                "Payment isn't ready yet."
            },
        );
        self.ui
            .label(cx, ids!(payment_subtotal))
            .set_text(cx, &subtotal);
        self.ui
            .label(cx, ids!(payment_item_count))
            .set_text(cx, &count_text);
        self.ui
            .widget(cx, ids!(payment_start_button))
            .set_disabled(cx, true);
    }
}
