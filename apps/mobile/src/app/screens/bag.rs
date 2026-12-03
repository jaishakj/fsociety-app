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

impl App {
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

        for index in 0..BAG_IMAGE_SLOTS {
            let row = [LiveId::from_str(&format!("bag_item_row_{index}"))];
            self.ui.view(cx, &row).set_visible(cx, false);
        }

        let is_empty = self.persistent_state.cart.items.is_empty();
        self.ui
            .widget(cx, ids!(bag_empty_state))
            .set_visible(cx, is_empty);
        self.ui
            .view(cx, ids!(bag_items_list))
            .set_visible(cx, !is_empty);

        if is_empty {
            self.ui
                .label(cx, ids!(bag_heading))
                .set_text(cx, "Your bag is ready when you are.");
            self.ui
                .label(cx, ids!(bag_intro))
                .set_text(cx, "Add a piece from the live collection to review your order subtotal. Payment is not taken in the app yet.");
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
            "Tap X beside any piece to remove it, or review your order summary with Checkout.",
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
            let row = [LiveId::from_str(&format!("bag_item_row_{index}"))];
            let image = [LiveId::from_str(&format!("bag_item_image_{index}"))];
            let details = [LiveId::from_str(&format!("bag_item_details_{index}"))];
            self.ui.view(cx, &row).set_visible(cx, true);
            let size = item
                .size
                .as_ref()
                .map(|size| format!(" · {}", cart_size_label(size)))
                .unwrap_or_default();
            self.ui.label(cx, &details).set_text(
                cx,
                &format!(
                    "{}\n{} × {} {}{}",
                    item.name, item.quantity, item.currency, item.price, size
                ),
            );
            if let Some(url) = item.image.as_deref() {
                self.queue_image(cx, &image, url);
            }
        }

        self.ui.label(cx, ids!(bag_subtotal_label)).set_text(
            cx,
            &format!(
                "BAG SUBTOTAL · {}",
                format_bag_subtotal(&self.persistent_state.cart.items)
            ),
        );
        self.ui.label(cx, ids!(bag_status)).set_text(
            cx,
            if self.persistent_state.cart.items.len() > BAG_IMAGE_SLOTS {
                "Showing the first 8 items. Your subtotal includes every item in the bag."
            } else {
                "Based on the live catalogue prices loaded for these items."
            },
        );
        self.ui
            .widget(cx, ids!(bag_checkout_button))
            .set_disabled(cx, false);
    }

    pub(in crate::app) fn remove_bag_item(&mut self, cx: &mut Cx, slot_index: usize) {
        let Some(item_id) = self
            .persistent_state
            .cart
            .items
            .get(slot_index)
            .map(|item| item.id.clone())
        else {
            return;
        };
        self.persistent_state.cart.remove(&item_id);
        self.persist_state();
        self.render_bag(cx);
    }

    pub(in crate::app) fn checkout_bag(&mut self, cx: &mut Cx) {
        if self.persistent_state.cart.items.is_empty() {
            return;
        }
        let count = self.persistent_state.cart.total_count();
        let subtotal = format_bag_subtotal(&self.persistent_state.cart.items);
        let account_note = match self.account_user.as_ref() {
            Some(user) => {
                let recipient = user
                    .display_name
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(&user.email);
                format!("Order quote prepared for {recipient}.")
            }
            None => "Sign in on Account to link a shipping profile.".to_owned(),
        };
        self.ui.label(cx, ids!(bag_heading)).set_text(
            cx,
            &format!(
                "Checkout summary · {count} piece{}",
                if count == 1 { "" } else { "s" }
            ),
        );
        self.ui.label(cx, ids!(bag_status)).set_text(
            cx,
            &format!(
                "Total {subtotal}. {account_note} Payment completion opens once checkout API support is enabled."
            ),
        );
    }
}
