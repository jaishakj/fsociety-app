use crate::app::{
    formatting::{cart_size_label, format_bag_subtotal},
    App,
};
use crate::ids;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::LabelWidgetRefExt;
use makepad_widgets::*;

impl App {
    pub(in crate::app) fn render_bag(&mut self, cx: &mut Cx) {
        let count = self.persistent_state.cart.total_count();
        self.ui
            .widget(cx, ids!(bag_button))
            .set_text(cx, &format!("Bag {count}"));
        if self.persistent_state.cart.items.is_empty() {
            self.ui
                .label(cx, ids!(bag_heading))
                .set_text(cx, "Your bag is ready when you are.");
            self.ui.label(cx, ids!(bag_intro)).set_text(cx, "Add a piece from the live collection to start a merchandise quote. Payment is not taken in the app.");
            self.ui.label(cx, ids!(bag_contents)).set_text(
                cx,
                "Your bag is empty. Add a piece from the collection to get started.",
            );
            self.ui
                .label(cx, ids!(bag_subtotal_label))
                .set_text(cx, "BAG SUBTOTAL");
            self.ui.label(cx, ids!(bag_status)).set_text(cx, "");
            self.ui
                .widget(cx, ids!(bag_clear_button))
                .set_disabled(cx, true);
            return;
        }
        self.ui
            .label(cx, ids!(bag_heading))
            .set_text(cx, "Your FSOCIETY pieces.");
        self.ui.label(cx, ids!(bag_intro)).set_text(cx, "Review your pieces and current catalogue subtotal. Checkout and payment are not available in the app yet.");
        let lines = self
            .persistent_state
            .cart
            .items
            .iter()
            .map(|item| {
                let size = item
                    .size
                    .as_ref()
                    .map(|size| format!(" · {}", cart_size_label(size)))
                    .unwrap_or_default();
                format!(
                    "{}\n{} × {} {}{}",
                    item.name, item.quantity, item.currency, item.price, size
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        self.ui.label(cx, ids!(bag_contents)).set_text(cx, &lines);
        self.ui.label(cx, ids!(bag_subtotal_label)).set_text(
            cx,
            &format!(
                "BAG SUBTOTAL · {}",
                format_bag_subtotal(&self.persistent_state.cart.items)
            ),
        );
        self.ui.label(cx, ids!(bag_status)).set_text(
            cx,
            "Based on the live catalogue prices loaded for these items.",
        );
        self.ui
            .widget(cx, ids!(bag_clear_button))
            .set_disabled(cx, false);
    }
}
