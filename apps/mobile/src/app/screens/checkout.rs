//! COD checkout validation, exact Decimal totals, idempotency key helpers,
//! serviceability formatting, and order confirmation formatting.

use crate::app::formatting::{cart_size_label, size_label};
use crate::app::App;
use crate::ids;
use crate::routes;
use fsociety_api::{
    OrderCreateRequest, OrderItemRequest, OrderOut, PaymentMethod, PromoValidateRequest,
    PromoValidateResponse, ServiceabilityResponse,
};
use fsociety_store::CartItem;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct CheckoutFormInput {
    pub recipient_name: String,
    pub customer_email: String,
    pub phone_number: String,
    pub address_line_1: String,
    pub address_line_2: String,
    pub city: String,
    pub state_or_region: String,
    pub postal_code: String,
    pub country: String,
    pub promo_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct ValidatedCheckout {
    pub recipient_name: String,
    pub customer_email: String,
    pub phone_number: String,
    pub address_line_1: String,
    pub address_line_2: Option<String>,
    pub city: String,
    pub state_or_region: String,
    pub postal_code: String,
    pub country: String,
    pub promo_code: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) struct CheckoutTotals {
    pub discount: Decimal,
    pub shipping_fee: Option<Decimal>,
    pub cod_fee: Option<Decimal>,
    pub total: Decimal,
    pub from_promo_server: bool,
}

pub(in crate::app) fn is_valid_email(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 254 || trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

pub(in crate::app) fn normalize_optional(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

pub(in crate::app) fn validate_checkout_form(
    form: &CheckoutFormInput,
) -> Result<ValidatedCheckout, String> {
    let recipient_name = form.recipient_name.trim();
    let name_len = recipient_name.chars().count();
    if !(2..=120).contains(&name_len) {
        return Err("Enter a recipient name between 2 and 120 characters.".to_owned());
    }
    let customer_email = form.customer_email.trim().to_lowercase();
    if !is_valid_email(&customer_email) {
        return Err("Enter a valid email address.".to_owned());
    }
    let phone_number = form.phone_number.trim();
    let phone_len = phone_number.chars().count();
    let digit_count = phone_number.chars().filter(char::is_ascii_digit).count();
    if !(10..=32).contains(&phone_len) || digit_count < 10 {
        return Err("Enter a valid phone number (at least 10 digits).".to_owned());
    }
    let address_line_1 = form.address_line_1.trim();
    let addr1_len = address_line_1.chars().count();
    if !(5..=200).contains(&addr1_len) {
        return Err("Enter address line 1 (5 to 200 characters).".to_owned());
    }
    let address_line_2 = normalize_optional(&form.address_line_2);
    if address_line_2
        .as_ref()
        .is_some_and(|v| v.chars().count() > 200)
    {
        return Err("Address line 2 must be 200 characters or fewer.".to_owned());
    }
    let city = form.city.trim();
    let city_len = city.chars().count();
    if !(2..=100).contains(&city_len) {
        return Err("Enter a city between 2 and 100 characters.".to_owned());
    }
    let state_or_region = form.state_or_region.trim();
    let state_len = state_or_region.chars().count();
    if !(2..=100).contains(&state_len) {
        return Err("Enter a state or region between 2 and 100 characters.".to_owned());
    }
    let postal_code = fsociety_api::validate_pincode(&form.postal_code)
        .map_err(|_| "Enter a 6-digit PIN code.".to_owned())?;
    let country_trimmed = form.country.trim();
    let country = if country_trimmed.is_empty() {
        "India".to_owned()
    } else {
        country_trimmed.to_owned()
    };
    let promo_code = normalize_optional(&form.promo_code);
    if promo_code
        .as_ref()
        .is_some_and(|code| code.chars().count() > 32)
    {
        return Err("Promo code must be 32 characters or fewer.".to_owned());
    }

    Ok(ValidatedCheckout {
        recipient_name: recipient_name.to_owned(),
        customer_email,
        phone_number: phone_number.to_owned(),
        address_line_1: address_line_1.to_owned(),
        address_line_2,
        city: city.to_owned(),
        state_or_region: state_or_region.to_owned(),
        postal_code,
        country,
        promo_code,
    })
}

pub(in crate::app) fn bag_subtotal_decimal(items: &[CartItem]) -> Option<Decimal> {
    if items.is_empty() {
        return Some(Decimal::ZERO);
    }
    let mut sum = Decimal::ZERO;
    let first_currency = items[0].currency.as_str();
    for item in items {
        if item.currency != first_currency || item.quantity == 0 {
            return None;
        }
        let unit = Decimal::from_str(&item.price).ok()?;
        if unit < Decimal::ZERO {
            return None;
        }
        let line = unit.checked_mul(Decimal::from(item.quantity))?;
        sum = sum.checked_add(line)?;
    }
    Some(sum)
}

pub(in crate::app) fn compute_checkout_totals(
    subtotal: Decimal,
    serviceability: Option<&ServiceabilityResponse>,
    promo: Option<&PromoValidateResponse>,
) -> CheckoutTotals {
    if let Some(promo) = promo.filter(|p| p.valid) {
        return CheckoutTotals {
            discount: promo.discount_inr,
            shipping_fee: Some(promo.shipping_fee_inr),
            cod_fee: Some(promo.cod_fee_inr),
            total: promo.total_inr,
            from_promo_server: true,
        };
    }
    if let Some(svc) = serviceability.filter(|s| s.serviceable) {
        let shipping_fee = if svc
            .free_shipping_threshold_inr
            .is_some_and(|threshold| subtotal >= threshold)
        {
            Decimal::ZERO
        } else {
            svc.standard_shipping_fee_inr.unwrap_or(Decimal::ZERO)
        };
        let cod_fee = svc.cod_fee_inr.unwrap_or(Decimal::ZERO);
        let total = subtotal
            .checked_add(shipping_fee)
            .and_then(|v| v.checked_add(cod_fee))
            .unwrap_or(subtotal);
        return CheckoutTotals {
            discount: Decimal::ZERO,
            shipping_fee: Some(shipping_fee),
            cod_fee: Some(cod_fee),
            total,
            from_promo_server: false,
        };
    }
    CheckoutTotals {
        discount: Decimal::ZERO,
        shipping_fee: None,
        cod_fee: None,
        total: subtotal,
        from_promo_server: false,
    }
}

pub(in crate::app) fn cart_fingerprint(items: &[CartItem]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|item| {
            let size = item.size.as_ref().map(cart_size_label).unwrap_or("-");
            format!("{}:{}:{}", item.product_id, size, item.quantity)
        })
        .collect();
    parts.join("|")
}

pub(in crate::app) fn generate_idempotency_key(seed: u64, seq: u64) -> String {
    format!("fsoc-{seed:016x}-{seq:06x}")
}

pub(in crate::app) fn format_serviceability_summary(info: &ServiceabilityResponse) -> String {
    if !info.serviceable {
        return format!("PIN {} is not serviceable right now.", info.pincode);
    }
    let eta = match (info.estimated_days_min, info.estimated_days_max) {
        (Some(min), Some(max)) if min == max => format!("Est. {min} day(s)"),
        (Some(min), Some(max)) => format!("Est. {min}-{max} days"),
        (Some(min), None) => format!("Est. {min}+ days"),
        (None, Some(max)) => format!("Est. up to {max} days"),
        (None, None) => "Estimated window confirmed at checkout".to_owned(),
    };
    let cod = if info.cod_available {
        "COD available"
    } else {
        "COD unavailable (prepaid on website)"
    };
    let shipping = match (
        info.standard_shipping_fee_inr,
        info.free_shipping_threshold_inr,
    ) {
        (Some(fee), Some(threshold)) => {
            format!(" · Shipping INR {fee:.2} (free at INR {threshold:.2}+)")
        }
        (Some(fee), None) => format!(" · Shipping INR {fee:.2}"),
        _ => String::new(),
    };
    let cod_fee = match (info.cod_available, info.cod_fee_inr) {
        (true, Some(fee)) => format!(" · COD fee INR {fee:.2}"),
        _ => String::new(),
    };
    format!("PIN {}: {eta} · {cod}{shipping}{cod_fee}", info.pincode)
}

pub(in crate::app) fn format_order_summary(order: &OrderOut) -> (String, String, String) {
    let cur = order.currency.as_str();
    let eta = order
        .estimated_delivery_window
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\nEstimated delivery: {s}"))
        .unwrap_or_default();
    let failure = order
        .failure_reason
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| format!("\nNote: {s}"))
        .unwrap_or_default();
    let summary = format!(
        "Order {}\nStatus: {} · Payment: {} ({}){eta}{failure}",
        order.order_number,
        order.order_status,
        order.payment_status,
        order.payment_method.to_uppercase()
    );
    let items = if order.items.is_empty() {
        "No line items returned.".to_owned()
    } else {
        order
            .items
            .iter()
            .map(|item| {
                let sz = item
                    .size
                    .as_ref()
                    .map(|s| format!(" · {}", size_label(s)))
                    .unwrap_or_default();
                format!(
                    "{}{sz} × {} — {cur} {:.2}",
                    item.product_name, item.quantity, item.line_total_inr
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let promo_note = order
        .promo_code
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|code| format!(" ({code})"))
        .unwrap_or_default();
    let totals = format!(
        "Subtotal: {cur} {:.2}\nDiscount{promo_note}: -{cur} {:.2}\nShipping: {cur} {:.2}\nCOD fee: {cur} {:.2}\nTotal: {cur} {:.2}",
        order.subtotal_inr,
        order.discount_inr,
        order.shipping_fee_inr,
        order.cod_fee_inr,
        order.total_inr
    );
    (summary, items, totals)
}

pub(in crate::app) fn to_api_size(size: &fsociety_store::ProductSize) -> fsociety_api::ProductSize {
    match size {
        fsociety_store::ProductSize::Xs => fsociety_api::ProductSize::Xs,
        fsociety_store::ProductSize::S => fsociety_api::ProductSize::S,
        fsociety_store::ProductSize::M => fsociety_api::ProductSize::M,
        fsociety_store::ProductSize::L => fsociety_api::ProductSize::L,
        fsociety_store::ProductSize::Xl => fsociety_api::ProductSize::Xl,
        fsociety_store::ProductSize::Xxl => fsociety_api::ProductSize::Xxl,
    }
}

impl App {
    pub(in crate::app) fn ensure_checkout_idempotency_key(&mut self) -> String {
        let fp = cart_fingerprint(&self.persistent_state.cart.items);
        if self.checkout_idempotency_fp != fp || self.checkout_idempotency_key.is_none() {
            self.checkout_idempotency_seq = self.checkout_idempotency_seq.wrapping_add(1);
            let seed = self.ensure_launch_seed();
            let key = generate_idempotency_key(seed, self.checkout_idempotency_seq);
            self.checkout_idempotency_fp = fp;
            self.checkout_idempotency_key = Some(key);
        }
        self.checkout_idempotency_key.clone().unwrap_or_default()
    }

    pub(in crate::app) fn reset_checkout_attempt(&mut self) {
        self.checkout_idempotency_key = None;
        self.checkout_idempotency_fp.clear();
        self.promo_seq.invalidate();
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
        self.checkout_submitting = false;
    }

    pub(in crate::app) fn prefill_checkout_form(&mut self, cx: &mut Cx) {
        if self.checkout_prefilled {
            return;
        }
        if let Some(user) = self.account_user.as_ref() {
            if self
                .ui
                .text_input(cx, ids!(checkout_email_input))
                .text()
                .trim()
                .is_empty()
            {
                self.ui
                    .text_input(cx, ids!(checkout_email_input))
                    .set_text(cx, &user.email);
            }
            if let Some(name) = user
                .display_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                if self
                    .ui
                    .text_input(cx, ids!(checkout_name_input))
                    .text()
                    .trim()
                    .is_empty()
                {
                    self.ui
                        .text_input(cx, ids!(checkout_name_input))
                        .set_text(cx, name.trim());
                }
            }
        }
        if let Some(profile) = self.saved_profile.as_ref() {
            let set_if_empty = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId], val: &str| {
                let input = ui.text_input(cx, id);
                if input.text().trim().is_empty() && !val.trim().is_empty() {
                    input.set_text(cx, val.trim());
                }
            };
            set_if_empty(
                &self.ui,
                cx,
                ids!(checkout_phone_input),
                &profile.phone_number,
            );
            set_if_empty(
                &self.ui,
                cx,
                ids!(checkout_address_1_input),
                &profile.address_line_1,
            );
            if let Some(line2) = profile.address_line_2.as_deref() {
                set_if_empty(&self.ui, cx, ids!(checkout_address_2_input), line2);
            }
            set_if_empty(&self.ui, cx, ids!(checkout_city_input), &profile.city);
            set_if_empty(
                &self.ui,
                cx,
                ids!(checkout_state_input),
                &profile.state_or_region,
            );
            set_if_empty(
                &self.ui,
                cx,
                ids!(checkout_pincode_input),
                &profile.postal_code,
            );
            set_if_empty(&self.ui, cx, ids!(checkout_country_input), &profile.country);
        } else if self
            .ui
            .text_input(cx, ids!(checkout_country_input))
            .text()
            .trim()
            .is_empty()
        {
            self.ui
                .text_input(cx, ids!(checkout_country_input))
                .set_text(cx, "India");
        }
        self.checkout_prefilled = true;
    }

    pub(in crate::app) fn maybe_check_checkout_pincode(&mut self, cx: &mut Cx) {
        let pin = self
            .ui
            .text_input(cx, ids!(checkout_pincode_input))
            .text()
            .trim()
            .to_owned();
        if pin == self.checkout_last_pincode {
            return;
        }
        self.checkout_last_pincode = pin.clone();
        if pin.len() == 6 && pin.bytes().all(|b| b.is_ascii_digit()) {
            self.checkout_serviceability = None;
            self.set_label_if_changed(
                cx,
                ids!(checkout_serviceability_status),
                "Checking delivery & COD availability…",
            );
            if let Some(worker) = self.data.as_ref() {
                if let Err(error) = worker.serviceability(pin) {
                    self.set_label_if_changed(cx, ids!(checkout_serviceability_status), &error);
                }
            }
            self.render_payment(cx);
        } else {
            self.checkout_serviceability = None;
            let msg = if pin.is_empty() {
                "Enter a 6-digit PIN code to check delivery & COD."
            } else {
                "PIN code must be 6 digits."
            };
            self.set_label_if_changed(cx, ids!(checkout_serviceability_status), msg);
            self.render_payment(cx);
        }
    }

    pub(in crate::app) fn apply_checkout_promo(&mut self, cx: &mut Cx) {
        let code = self
            .ui
            .text_input(cx, ids!(checkout_promo_input))
            .text()
            .trim()
            .to_owned();
        if code.is_empty() {
            self.promo_seq.invalidate();
            self.checkout_promo = None;
            self.checkout_promo_applied_code = None;
            self.set_label_if_changed(cx, ids!(checkout_promo_status), "Enter a promo code first.");
            self.render_payment(cx);
            return;
        }
        if code.chars().count() > 32 {
            self.set_label_if_changed(
                cx,
                ids!(checkout_promo_status),
                "Promo code must be 32 characters or fewer.",
            );
            return;
        }
        let Some(subtotal) = bag_subtotal_decimal(&self.persistent_state.cart.items) else {
            self.set_label_if_changed(
                cx,
                ids!(checkout_promo_status),
                "Could not compute bag subtotal for promo check.",
            );
            return;
        };
        self.set_label_if_changed(cx, ids!(checkout_promo_status), "Checking promo code…");
        let seq = self.promo_seq.advance();
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.validate_promo(
                seq,
                PromoValidateRequest {
                    code,
                    subtotal_inr: subtotal,
                    payment_method: Some(PaymentMethod::Cod),
                },
            ) {
                self.set_label_if_changed(cx, ids!(checkout_promo_status), &error);
            }
        }
    }

    pub(in crate::app) fn submit_cod_order(&mut self, cx: &mut Cx) {
        if self.checkout_submitting {
            return;
        }
        if self.account_user.is_none() {
            self.set_label_if_changed(
                cx,
                ids!(checkout_status),
                "Sign in on Account before placing a COD order.",
            );
            return;
        }
        if self.persistent_state.cart.items.is_empty() {
            self.set_label_if_changed(cx, ids!(checkout_status), "Your bag is empty.");
            return;
        }
        if let Some(svc) = self.checkout_serviceability.as_ref() {
            if !svc.serviceable {
                self.set_label_if_changed(
                    cx,
                    ids!(checkout_status),
                    "This PIN code is not serviceable. Update your address to continue.",
                );
                return;
            }
            if !svc.cod_available {
                self.set_label_if_changed(
                    cx,
                    ids!(checkout_status),
                    "Cash on delivery is unavailable for this PIN. Complete prepaid checkout on the website.",
                );
                return;
            }
        }
        let value = |id: &[LiveId]| self.ui.text_input(cx, id).text();
        let form = CheckoutFormInput {
            recipient_name: value(ids!(checkout_name_input)),
            customer_email: value(ids!(checkout_email_input)),
            phone_number: value(ids!(checkout_phone_input)),
            address_line_1: value(ids!(checkout_address_1_input)),
            address_line_2: value(ids!(checkout_address_2_input)),
            city: value(ids!(checkout_city_input)),
            state_or_region: value(ids!(checkout_state_input)),
            postal_code: value(ids!(checkout_pincode_input)),
            country: value(ids!(checkout_country_input)),
            promo_code: self
                .checkout_promo_applied_code
                .clone()
                .unwrap_or_else(|| value(ids!(checkout_promo_input))),
        };
        let validated = match validate_checkout_form(&form) {
            Ok(v) => v,
            Err(msg) => {
                self.set_label_if_changed(cx, ids!(checkout_status), &msg);
                return;
            }
        };
        let items: Vec<OrderItemRequest> = self
            .persistent_state
            .cart
            .items
            .iter()
            .map(|item| OrderItemRequest {
                product_id: item.product_id.clone(),
                quantity: item.quantity,
                size: item.size.as_ref().map(to_api_size),
            })
            .collect();
        let idempotency_key = self.ensure_checkout_idempotency_key();
        let req = OrderCreateRequest {
            items,
            customer_email: validated.customer_email.clone(),
            recipient_name: validated.recipient_name,
            phone_number: validated.phone_number,
            address_line_1: validated.address_line_1,
            address_line_2: validated.address_line_2,
            city: validated.city,
            state_or_region: validated.state_or_region,
            postal_code: validated.postal_code,
            country: validated.country,
            payment_method: PaymentMethod::Cod,
            promo_code: validated.promo_code,
            idempotency_key: Some(idempotency_key),
        };
        self.checkout_submitting = true;
        self.checkout_last_email = Some(validated.customer_email);
        self.ui
            .widget(cx, ids!(payment_start_button))
            .set_disabled(cx, true);
        self.ui
            .widget(cx, ids!(payment_start_button))
            .set_text(cx, "Placing order…");
        self.set_label_if_changed(cx, ids!(checkout_status), "Submitting your COD order…");
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.create_order(req) {
                self.checkout_submitting = false;
                self.set_label_if_changed(cx, ids!(checkout_status), &error);
                self.render_payment(cx);
            }
        }
    }

    pub(in crate::app) fn render_order_track(&mut self, cx: &mut Cx) {
        let signed_in = self.account_user.is_some();
        self.ui
            .view(cx, ids!(order_track_auth_panel))
            .set_visible(cx, !signed_in);
        self.ui
            .view(cx, ids!(order_track_form_panel))
            .set_visible(cx, signed_in);
        if signed_in {
            if self
                .ui
                .text_input(cx, ids!(order_track_number_input))
                .text()
                .trim()
                .is_empty()
            {
                if let Some(num) = self.persistent_state.last_order_number.as_deref() {
                    self.ui
                        .text_input(cx, ids!(order_track_number_input))
                        .set_text(cx, num);
                }
            }
            if self
                .ui
                .text_input(cx, ids!(order_track_email_input))
                .text()
                .trim()
                .is_empty()
            {
                let email = self
                    .persistent_state
                    .last_order_email
                    .as_deref()
                    .or_else(|| self.account_user.as_ref().map(|u| u.email.as_str()));
                if let Some(email) = email {
                    self.ui
                        .text_input(cx, ids!(order_track_email_input))
                        .set_text(cx, email);
                }
            }
        }
        let has_order = self.tracked_order.is_some();
        self.ui
            .view(cx, ids!(order_track_result_panel))
            .set_visible(cx, signed_in && has_order);
        if let Some(order) = self.tracked_order.as_ref() {
            let (summary, items, totals) = format_order_summary(order);
            self.set_label_if_changed(cx, ids!(order_track_summary), &summary);
            self.set_label_if_changed(cx, ids!(order_track_items), &items);
            self.set_label_if_changed(cx, ids!(order_track_totals), &totals);
        }
    }

    pub(in crate::app) fn submit_order_lookup(&mut self, cx: &mut Cx) {
        if self.account_user.is_none() {
            self.set_label_if_changed(
                cx,
                ids!(order_track_status),
                "Sign in on Account to look up an order.",
            );
            return;
        }
        let order_number = self
            .ui
            .text_input(cx, ids!(order_track_number_input))
            .text()
            .trim()
            .to_owned();
        let email = self
            .ui
            .text_input(cx, ids!(order_track_email_input))
            .text()
            .trim()
            .to_lowercase();
        if fsociety_api::validate_order_number(&order_number).is_err() {
            self.set_label_if_changed(cx, ids!(order_track_status), "Enter a valid order number.");
            return;
        }
        if !is_valid_email(&email) {
            self.set_label_if_changed(
                cx,
                ids!(order_track_status),
                "Enter the email used on this order.",
            );
            return;
        }
        self.tracked_order = None;
        self.ui
            .view(cx, ids!(order_track_result_panel))
            .set_visible(cx, false);
        self.set_label_if_changed(cx, ids!(order_track_status), "Looking up order…");
        let seq = self.order_lookup_seq.advance();
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.get_order(seq, order_number, email) {
                self.set_label_if_changed(cx, ids!(order_track_status), &error);
            }
        }
    }

    pub(in crate::app) fn open_order_tracking(
        &mut self,
        cx: &mut Cx,
        order_number: Option<String>,
    ) {
        if let Some(num) = order_number {
            self.ui
                .text_input(cx, ids!(order_track_number_input))
                .set_text(cx, &num);
        }
        self.navigate_to(cx, routes::Route::OrderTrack);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_form() -> CheckoutFormInput {
        CheckoutFormInput {
            recipient_name: "Asha Rao".into(),
            customer_email: "Asha@Example.com".into(),
            phone_number: "9876543210".into(),
            address_line_1: "12 MG Road".into(),
            address_line_2: "".into(),
            city: "Bengaluru".into(),
            state_or_region: "Karnataka".into(),
            postal_code: "560001".into(),
            country: "".into(),
            promo_code: "".into(),
        }
    }

    #[test]
    fn checkout_validation_accepts_valid_form_and_defaults_country() {
        let out = validate_checkout_form(&valid_form()).unwrap();
        assert_eq!(out.customer_email, "asha@example.com");
        assert_eq!(out.country, "India");
        assert!(out.address_line_2.is_none());
        assert!(out.promo_code.is_none());
    }

    #[test]
    fn checkout_validation_rejects_bad_fields_matching_openapi() {
        let mut bad = valid_form();
        bad.recipient_name = "A".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.customer_email = "not-an-email".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.phone_number = "12345".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.address_line_1 = "Hi".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.city = "X".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.state_or_region = "K".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.postal_code = "56001".into();
        assert!(validate_checkout_form(&bad).is_err());

        let mut bad = valid_form();
        bad.promo_code = "A".repeat(33);
        assert!(validate_checkout_form(&bad).is_err());
    }

    #[test]
    fn checkout_totals_handle_free_shipping_threshold_cod_fee_and_promo() {
        let svc = ServiceabilityResponse {
            pincode: "560001".into(),
            serviceable: true,
            cod_available: true,
            estimated_days_min: Some(3),
            estimated_days_max: Some(5),
            free_shipping_threshold_inr: Some(Decimal::from(1500)),
            standard_shipping_fee_inr: Some(Decimal::from(79)),
            cod_fee_inr: Some(Decimal::from(49)),
        };

        let below = compute_checkout_totals(Decimal::from(1499), Some(&svc), None);
        assert_eq!(below.shipping_fee, Some(Decimal::from(79)));
        assert_eq!(below.cod_fee, Some(Decimal::from(49)));
        assert_eq!(below.total, Decimal::from(1627));

        let at_threshold = compute_checkout_totals(Decimal::from(1500), Some(&svc), None);
        assert_eq!(at_threshold.shipping_fee, Some(Decimal::ZERO));
        assert_eq!(at_threshold.cod_fee, Some(Decimal::from(49)));
        assert_eq!(at_threshold.total, Decimal::from(1549));

        let promo = PromoValidateResponse {
            valid: true,
            code: Some("TEST".into()),
            discount_inr: Decimal::from_str("150.50").unwrap(),
            shipping_fee_inr: Decimal::from_str("0.00").unwrap(),
            cod_fee_inr: Decimal::from_str("49.00").unwrap(),
            total_inr: Decimal::from_str("1398.50").unwrap(),
            message: "Applied.".into(),
        };
        let with_promo = compute_checkout_totals(Decimal::from(1500), Some(&svc), Some(&promo));
        assert!(with_promo.from_promo_server);
        assert_eq!(with_promo.discount, Decimal::from_str("150.50").unwrap());
        assert_eq!(with_promo.total, Decimal::from_str("1398.50").unwrap());
    }

    #[test]
    fn idempotency_key_is_stable_for_same_cart_and_changes_on_seq() {
        let k1 = generate_idempotency_key(0x1234, 1);
        let k2 = generate_idempotency_key(0x1234, 1);
        let k3 = generate_idempotency_key(0x1234, 2);
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
        assert!(k1.len() <= 128);

        let a = vec![CartItem {
            id: "p1:M".into(),
            product_id: "p1".into(),
            slug: None,
            name: "Dress".into(),
            price: "999.00".into(),
            currency: "INR".into(),
            image: None,
            quantity: 1,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: Some(fsociety_store::ProductSize::M),
        }];
        let mut b = a.clone();
        b[0].quantity = 2;
        assert_ne!(cart_fingerprint(&a), cart_fingerprint(&b));
    }

    #[test]
    fn checkout_totals_and_subtotal_guard_overflow_negative_and_zero_qty() {
        let neg_item = vec![CartItem {
            id: "p1".into(),
            product_id: "p1".into(),
            slug: None,
            name: "Bad".into(),
            price: "-50.00".into(),
            currency: "INR".into(),
            image: None,
            quantity: 1,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: None,
        }];
        assert_eq!(bag_subtotal_decimal(&neg_item), None);

        let zero_qty_item = vec![CartItem {
            price: "50.00".into(),
            quantity: 0,
            ..neg_item[0].clone()
        }];
        assert_eq!(bag_subtotal_decimal(&zero_qty_item), None);

        let svc = ServiceabilityResponse {
            pincode: "560001".into(),
            serviceable: true,
            cod_available: true,
            estimated_days_min: Some(2),
            estimated_days_max: Some(4),
            free_shipping_threshold_inr: None,
            standard_shipping_fee_inr: Some(Decimal::from(100)),
            cod_fee_inr: Some(Decimal::from(50)),
        };
        let huge = compute_checkout_totals(Decimal::MAX, Some(&svc), None);
        assert_eq!(huge.total, Decimal::MAX);

        let invalid_promo = PromoValidateResponse {
            valid: false,
            code: Some("EXPIRED".into()),
            discount_inr: Decimal::from(500),
            shipping_fee_inr: Decimal::ZERO,
            cod_fee_inr: Decimal::ZERO,
            total_inr: Decimal::ZERO,
            message: "Expired".into(),
        };
        let ignored =
            compute_checkout_totals(Decimal::from(1000), Some(&svc), Some(&invalid_promo));
        assert!(!ignored.from_promo_server);
        assert_eq!(ignored.discount, Decimal::ZERO);
        assert_eq!(ignored.total, Decimal::from(1150));
    }
}
