use crate::app::{formatting::format_bag_subtotal, App};
use crate::ids;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::LabelWidgetRefExt;
use makepad_widgets::*;
use std::collections::HashMap;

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
            .set_text(cx, &format!("Bag ({count})"));

        let is_empty = self.persistent_state.cart.items.is_empty();
        self.ui
            .widget(cx, ids!(bag_empty_state))
            .set_visible(cx, is_empty);
        self.ui
            .widget(cx, ids!(bag_items_portal))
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

        let portal = self.ui.widget(cx, ids!(bag_items_portal));
        if is_empty {
            crate::list_portals::set_bag_portal_data(cx, &portal, Vec::new(), HashMap::new());
            self.set_label_if_changed(cx, ids!(bag_heading), "Your bag is ready when you are.");
            self.set_label_if_changed(
                cx,
                ids!(bag_intro),
                "Add a piece from the collection to place a Cash on Delivery order in the app or pay prepaid on the website.",
            );
            self.set_label_if_changed(cx, ids!(bag_shipping_hint), "");
            self.set_label_if_changed(cx, ids!(bag_subtotal_label), "BAG SUBTOTAL");
            self.set_label_if_changed(cx, ids!(bag_status), "");
            self.ui
                .widget(cx, ids!(bag_checkout_button))
                .set_disabled(cx, true);
            return;
        }

        self.set_label_if_changed(cx, ids!(bag_heading), "Your FSOCIETY pieces.");
        self.set_label_if_changed(
            cx,
            ids!(bag_intro),
            "Adjust quantity, save pieces for later, or view details before continuing.",
        );

        let items = self.persistent_state.cart.items.clone();
        let mut max_quantities = HashMap::with_capacity(items.len());
        for item in &items {
            max_quantities.insert(item.id.clone(), self.max_quantity_for_bag_item(item));
        }
        crate::list_portals::set_bag_portal_data(cx, &portal, items, max_quantities);

        let shipping_hint = if self.account_profile_ready {
            "Shipping address is saved on your FSOCIETY account."
        } else if self.account_user.is_some() {
            "Tip: Complete your shipping address in Account to stay ready."
        } else {
            "Tip: Sign in on Account to keep your shipping address synced."
        };
        self.set_label_if_changed(cx, ids!(bag_shipping_hint), shipping_hint);

        let total_pieces = self.persistent_state.cart.total_count();
        let piece_word = if total_pieces == 1 { "PIECE" } else { "PIECES" };
        let subtotal_text = format!(
            "BAG SUBTOTAL ({total_pieces} {piece_word}) · {}",
            format_bag_subtotal(&self.persistent_state.cart.items)
        );
        self.set_label_if_changed(cx, ids!(bag_subtotal_label), &subtotal_text);
        self.set_label_if_changed(
            cx,
            ids!(bag_status),
            "Cash on delivery in the app · prepaid checkout on the website. Final totals confirmed by server.",
        );
        self.ui
            .widget(cx, ids!(bag_checkout_button))
            .set_disabled(cx, false);
    }

    pub(in crate::app) fn remove_bag_item(&mut self, cx: &mut Cx, line_id: &str) {
        let Some(index) = self
            .persistent_state
            .cart
            .items
            .iter()
            .position(|item| item.id == line_id)
        else {
            return;
        };
        let Some(removed) = self.persistent_state.cart.items.get(index).cloned() else {
            return;
        };
        self.last_removed_bag = Some((index, removed.clone()));
        self.persistent_state.cart.remove(&removed.id);
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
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
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
        self.persist_state();
        self.ui.view(cx, ids!(bag_undo_bar)).set_visible(cx, false);
        self.render_bag(cx);
    }

    pub(in crate::app) fn step_bag_item_quantity(
        &mut self,
        cx: &mut Cx,
        line_id: &str,
        delta: i32,
    ) {
        let Some(item) = self
            .persistent_state
            .cart
            .items
            .iter()
            .find(|entry| entry.id == line_id)
            .cloned()
        else {
            return;
        };
        let max_qty = self.max_quantity_for_bag_item(&item);
        if (delta > 0 && item.quantity >= max_qty) || (delta < 0 && item.quantity <= 1) {
            cx.haptic_feedback(makepad_widgets::makepad_platform::HapticFeedback::Tick);
            if delta > 0 {
                self.set_label_if_changed(
                    cx,
                    ids!(bag_status),
                    "Your bag already contains all remaining stock for this item.",
                );
            }
            return;
        }
        let next_qty = if delta > 0 {
            item.quantity.saturating_add(delta as u32).min(max_qty)
        } else {
            item.quantity.saturating_sub(delta.unsigned_abs()).max(1)
        };
        self.persistent_state.cart.set_quantity(&item.id, next_qty);
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
        self.persist_state();
        self.render_bag(cx);
    }

    pub(in crate::app) fn save_bag_item_for_later(&mut self, cx: &mut Cx, line_id: &str) {
        let Some(item) = self
            .persistent_state
            .cart
            .items
            .iter()
            .find(|entry| entry.id == line_id)
            .cloned()
        else {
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
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
        self.persist_state();
        self.render_wishlist(cx);
        self.render_bag(cx);
        self.set_label_if_changed(cx, ids!(bag_status), "Moved item to your Saved list.");
    }

    pub(in crate::app) fn open_bag_item(&mut self, cx: &mut Cx, line_id: &str) {
        let Some((product_id, saved_slug)) = self
            .persistent_state
            .cart
            .items
            .iter()
            .find(|item| item.id == line_id)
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
        if let Some(order) = self.confirmed_order.clone() {
            self.ui
                .view(cx, ids!(checkout_form_panel))
                .set_visible(cx, false);
            self.ui
                .view(cx, ids!(order_confirm_panel))
                .set_visible(cx, true);
            self.set_label_if_changed(cx, ids!(payment_heading), "Order placed.");
            let (summary, items, totals) =
                crate::app::screens::checkout::format_order_summary(&order);
            self.set_label_if_changed(cx, ids!(order_confirm_summary), &summary);
            self.set_label_if_changed(cx, ids!(order_confirm_items), &items);
            self.set_label_if_changed(cx, ids!(order_confirm_totals), &totals);
            return;
        }

        self.ui
            .view(cx, ids!(checkout_form_panel))
            .set_visible(cx, true);
        self.ui
            .view(cx, ids!(order_confirm_panel))
            .set_visible(cx, false);

        let signed_in = self.account_user.is_some();
        self.ui
            .view(cx, ids!(checkout_auth_prompt))
            .set_visible(cx, !signed_in);

        let count = self.persistent_state.cart.total_count();
        self.set_label_if_changed(
            cx,
            ids!(payment_heading),
            if count == 0 {
                "Your bag is empty."
            } else {
                "Cash on delivery checkout"
            },
        );
        let count_text = if count == 0 {
            "Your bag is empty.".to_owned()
        } else {
            format!("{count} piece{}", if count == 1 { "" } else { "s" })
        };
        self.set_label_if_changed(cx, ids!(payment_item_count), &count_text);

        let subtotal_dec =
            crate::app::screens::checkout::bag_subtotal_decimal(&self.persistent_state.cart.items);
        let currency = self
            .persistent_state
            .cart
            .items
            .first()
            .map(|i| i.currency.clone())
            .unwrap_or_else(|| "INR".to_owned());
        let subtotal_str = if count == 0 {
            "—".to_owned()
        } else {
            format_bag_subtotal(&self.persistent_state.cart.items)
        };
        self.set_label_if_changed(cx, ids!(payment_subtotal), &subtotal_str);

        if let Some(sub) = subtotal_dec {
            let totals = crate::app::screens::checkout::compute_checkout_totals(
                sub,
                self.checkout_serviceability.as_ref(),
                self.checkout_promo.as_ref(),
            );
            let discount_text = if totals.discount.is_zero() {
                format!("{currency} 0.00")
            } else {
                format!("-{currency} {:.2}", totals.discount)
            };
            let shipping_text = match totals.shipping_fee {
                Some(fee) => format!("{currency} {fee:.2}"),
                None => "Enter PIN".to_owned(),
            };
            let cod_text = match totals.cod_fee {
                Some(fee) => format!("{currency} {fee:.2}"),
                None => "Enter PIN".to_owned(),
            };
            let total_text = format!("{currency} {:.2}", totals.total);
            self.set_label_if_changed(cx, ids!(checkout_discount_label), &discount_text);
            self.set_label_if_changed(cx, ids!(checkout_shipping_label), &shipping_text);
            self.set_label_if_changed(cx, ids!(checkout_cod_fee_label), &cod_text);
            self.set_label_if_changed(cx, ids!(checkout_total_label), &total_text);
            if totals.from_promo_server && self.checkout_promo.is_some() {
                let promo_note = self
                    .checkout_promo
                    .as_ref()
                    .and_then(|p| (!p.message.trim().is_empty()).then_some(p.message.as_str()))
                    .unwrap_or("Promo applied.")
                    .to_owned();
                self.set_label_if_changed(cx, ids!(checkout_promo_status), &promo_note);
            }
        } else {
            self.set_label_if_changed(cx, ids!(checkout_discount_label), "—");
            self.set_label_if_changed(cx, ids!(checkout_shipping_label), "—");
            self.set_label_if_changed(cx, ids!(checkout_cod_fee_label), "—");
            self.set_label_if_changed(cx, ids!(checkout_total_label), "—");
        }

        let svc_blocked = self
            .checkout_serviceability
            .as_ref()
            .is_some_and(|s| !s.serviceable || !s.cod_available);
        let disabled = self.checkout_submitting || count == 0 || !signed_in || svc_blocked;
        self.ui
            .widget(cx, ids!(payment_start_button))
            .set_disabled(cx, disabled);
        self.ui.widget(cx, ids!(payment_start_button)).set_text(
            cx,
            if self.checkout_submitting {
                "Placing order…"
            } else if !signed_in {
                "Sign in to order"
            } else if svc_blocked {
                "COD unavailable"
            } else {
                "Place COD order"
            },
        );
    }
}
