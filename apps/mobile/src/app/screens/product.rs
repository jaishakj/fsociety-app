use crate::app::{
    formatting::{product_sizes_for_category, size_label},
    App, PointerRelease,
};
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{LabelWidgetRefExt, ViewWidgetRefExt};

impl App {
    pub(in crate::app) fn is_footwear_product(product: &fsociety_api::Product) -> bool {
        let slug = product.category.slug.to_ascii_lowercase();
        let name = product.category.name.to_ascii_lowercase();
        slug.contains("foot")
            || slug.contains("shoe")
            || slug.contains("kick")
            || slug.contains("sneaker")
            || name.contains("foot")
            || name.contains("shoe")
            || name.contains("kick")
            || name.contains("sneaker")
    }

    pub(in crate::app) fn product_gallery_swipe(
        &self,
        cx: &mut Cx,
        release: &PointerRelease,
    ) -> Option<usize> {
        if !matches!(&self.route, Some(routes::Route::Product(_))) {
            return None;
        }
        let image_count = self.current_product.as_ref()?.images.len();
        if image_count < 2 {
            return None;
        }
        let frame_rect = self
            .ui
            .widget(cx, ids!(product_image_frame))
            .area()
            .rect(cx);
        if !frame_rect.contains(release.abs_start) || !frame_rect.contains(release.abs_end) {
            return None;
        }
        let delta = release.delta();
        if delta.x.abs() < 42.0 || delta.x.abs() < delta.y.abs() * 1.2 {
            return None;
        }
        Some(if delta.x < 0.0 {
            (self.product_image_index + 1) % image_count
        } else {
            (self.product_image_index + image_count - 1) % image_count
        })
    }

    pub(in crate::app) fn product_thumbnail_tap(
        &self,
        cx: &mut Cx,
        release: &PointerRelease,
    ) -> Option<usize> {
        if !matches!(&self.route, Some(routes::Route::Product(_))) {
            return None;
        }
        let product = self.current_product.as_ref()?;
        for (index, image_id) in [
            ids!(product_thumb_0),
            ids!(product_thumb_1),
            ids!(product_thumb_2),
            ids!(product_thumb_3),
        ]
        .iter()
        .take(product.images.len())
        .enumerate()
        {
            if release.is_tap_in(self.ui.widget(cx, *image_id).area().rect(cx)) {
                return Some(index);
            }
        }
        None
    }

    pub(in crate::app) fn render_product(&mut self, cx: &mut Cx) {
        let Some(product) = self.current_product.clone() else {
            return;
        };
        let available_sizes =
            product_sizes_for_category(&product.category.slug, &product.category.name);
        let needs_size = !available_sizes.is_empty();
        let is_footwear = Self::is_footwear_product(&product);
        if self
            .selected_product_size
            .as_ref()
            .is_some_and(|size| !available_sizes.contains(size))
        {
            self.selected_product_size = None;
        }
        let available_stock = product.stock;
        self.product_quantity = self.product_quantity.clamp(1, available_stock.clamp(1, 99));

        self.ui
            .label(cx, ids!(product_category_label))
            .set_text(cx, &product.category.name.to_uppercase());
        let edition_badge = if is_footwear {
            "KICKS VAULT"
        } else {
            "CURATED PIECE"
        };
        let spec_edition = if is_footwear {
            "KICKS VAULT"
        } else {
            "STUDIO RUN"
        };
        let spec_dispatch = match available_stock {
            0 => "ARCHIVED",
            1..=3 => "LOW STOCK",
            _ => "READY TO SHIP",
        };
        let spec_verify = if is_footwear {
            "VAULT VERIFIED"
        } else {
            "FSOCIETY AUTH"
        };
        self.ui
            .label(cx, ids!(product_edition_badge))
            .set_text(cx, edition_badge);
        self.ui
            .label(cx, ids!(product_spec_edition))
            .set_text(cx, spec_edition);
        self.ui
            .label(cx, ids!(product_spec_dispatch))
            .set_text(cx, spec_dispatch);
        self.ui
            .label(cx, ids!(product_spec_verify))
            .set_text(cx, spec_verify);
        self.ui
            .label(cx, ids!(product_name_label))
            .set_text(cx, &product.name);
        self.ui
            .label(cx, ids!(product_price_label))
            .set_text(cx, &format!("{} {}", product.currency, product.price));
        self.ui
            .label(cx, ids!(product_sticky_price))
            .set_text(cx, &format!("{} {}", product.currency, product.price));
        self.ui.label(cx, ids!(product_description_label)).set_text(
            cx,
            product
                .description
                .as_deref()
                .filter(|text| !text.trim().is_empty())
                .unwrap_or("A considered piece from the FSOCIETY collection."),
        );
        let show_badges = self.persistent_state.settings.show_stock_badges;
        let stock_text = match available_stock {
            0 => "Sold out".to_owned(),
            1..=3 if show_badges => format!("Only {available_stock} left"),
            _ if show_badges => format!("In stock · {available_stock} ready"),
            _ => "In stock".to_owned(),
        };
        let dot_rgb = match available_stock {
            0 => fsociety_theme::STEEL,
            1..=3 => fsociety_theme::SIGNAL,
            _ if is_footwear => fsociety_theme::KICKS_VOLT,
            _ => fsociety_theme::KICKS_MINT,
        };
        let dot = self.ui.widget(cx, ids!(product_stock_dot));
        crate::transitions::set_scrim_rgba(cx, &dot, dot_rgb, 1.0);
        self.ui
            .label(cx, ids!(product_stock_label))
            .set_text(cx, &stock_text);
        self.ui
            .label(cx, ids!(product_quantity_value))
            .set_text(cx, &self.product_quantity.to_string());
        self.ui
            .widget(cx, ids!(product_quantity_minus))
            .set_disabled(cx, self.product_quantity <= 1);
        self.ui
            .widget(cx, ids!(product_quantity_plus))
            .set_disabled(cx, self.product_quantity >= available_stock);
        self.ui
            .widget(cx, ids!(product_add_to_bag_button))
            .set_disabled(cx, available_stock == 0);
        self.ui
            .widget(cx, ids!(product_sticky_add_button))
            .set_disabled(cx, available_stock == 0);
        let cop_active = self
            .product_cop_until
            .is_some_and(|until| Cx::monotonic_now() < until);
        let add_label = if cop_active {
            "ADDED ✓"
        } else if needs_size && self.selected_product_size.is_none() {
            "CHOOSE SIZE"
        } else {
            "Add to Bag"
        };
        let cop_label = if cop_active {
            "ADDED ✓"
        } else {
            "Add to Bag"
        };
        self.ui
            .widget(cx, ids!(product_add_to_bag_button))
            .set_text(cx, cop_label);
        self.ui
            .widget(cx, ids!(product_sticky_add_button))
            .set_text(cx, add_label);
        let product_stage = self.ui.widget(cx, ids!(product_stage_bg));
        crate::kicks_fx::set_product_stage_state(
            cx,
            &product_stage,
            matches!(&self.route, Some(routes::Route::Product(_))),
            is_footwear,
            self.product_image_index,
            product.images.len().clamp(1, 4),
            self.persistent_state.settings.reduced_motion,
        );
        self.ui
            .widget(cx, ids!(product_view_bag_button))
            .set_disabled(cx, false);

        let saved = self.persistent_state.wishlist.has(&product.id);
        self.ui
            .widget(cx, ids!(product_save_button))
            .set_text(cx, if saved { "Saved" } else { "Save" });
        self.ui
            .widget(cx, ids!(product_save_button))
            .set_disabled(cx, false);
        self.ui
            .widget(cx, ids!(product_share_button))
            .set_disabled(cx, false);
        self.ui
            .widget(cx, ids!(product_size_heading))
            .set_visible(cx, needs_size);
        self.ui
            .view(cx, ids!(product_size_row))
            .set_visible(cx, needs_size);
        let sizes = [
            (fsociety_api::ProductSize::Xs, ids!(product_size_xs)),
            (fsociety_api::ProductSize::S, ids!(product_size_s)),
            (fsociety_api::ProductSize::M, ids!(product_size_m)),
            (fsociety_api::ProductSize::L, ids!(product_size_l)),
            (fsociety_api::ProductSize::Xl, ids!(product_size_xl)),
            (fsociety_api::ProductSize::Xxl, ids!(product_size_xxl)),
        ];
        for (size, id) in sizes {
            let available = available_sizes.contains(&size);
            let selected = self.selected_product_size.as_ref() == Some(&size);
            let button = self.ui.widget(cx, id);
            button.set_visible(cx, available);
            button.set_disabled(cx, !available);
            button.set_text(cx, size_label(&size));
            self.ui.button(cx, id).set_open(cx, selected);
        }
        let size_status = if !needs_size {
            if is_footwear {
                "Archive edition · single-run vault pair.".to_owned()
            } else {
                "No size selection is needed for this item.".to_owned()
            }
        } else if let Some(size) = self.selected_product_size.as_ref() {
            format!(
                "{} selected · availability tracked by the store.",
                size_label(size)
            )
        } else {
            "Choose your size to add this piece to the bag.".to_owned()
        };
        self.ui
            .label(cx, ids!(product_size_status))
            .set_text(cx, &size_status);

        let fit_label = if self.product_fit_open {
            "SIZING & FIT GUIDE  −"
        } else {
            "SIZING & FIT GUIDE  +"
        };
        let auth_label = if self.product_auth_open {
            "AUTHENTICITY & DISPATCH  −"
        } else {
            "AUTHENTICITY & DISPATCH  +"
        };
        self.ui
            .widget(cx, ids!(product_fit_toggle))
            .set_text(cx, fit_label);
        self.ui
            .view(cx, ids!(product_fit_panel))
            .set_visible(cx, self.product_fit_open);
        let (fit_matrix, fit_body) = if is_footwear {
            (
                "US 7 / EU 40 · US 8 / EU 41 · US 9 / EU 42.5 · US 10 / EU 44 · US 11 / EU 45",
                "True-to-size vault silhouette. Half sizes size up for wider forefoot comfort.",
            )
        } else {
            (
                "XS 32\" · S 34\" · M 36\" · L 38\" · XL 40\" · XXL 42\"",
                "Tailored FSOCIETY editorial drape. Choose your usual size or size up to layer.",
            )
        };
        self.ui
            .label(cx, ids!(product_fit_matrix))
            .set_text(cx, fit_matrix);
        self.ui
            .label(cx, ids!(product_fit_body))
            .set_text(cx, fit_body);

        self.ui
            .widget(cx, ids!(product_auth_toggle))
            .set_text(cx, auth_label);
        self.ui
            .view(cx, ids!(product_auth_panel))
            .set_visible(cx, self.product_auth_open);
        let auth_code = format!(
            "SKU // {} · {}",
            product.slug.to_ascii_uppercase(),
            if is_footwear {
                "VAULT VERIFIED"
            } else {
                "STUDIO AUTH"
            }
        );
        self.ui
            .label(cx, ids!(product_auth_code))
            .set_text(cx, &auth_code);
        self.ui.label(cx, ids!(product_auth_body)).set_text(
            cx,
            "Multi-point studio inspection · Verified FSOCIETY release · Tracked live inventory.",
        );

        let detail_rows = [
            (
                ids!(product_fabric_row),
                ids!(product_fabric_value),
                product.fabric.as_deref(),
            ),
            (
                ids!(product_care_row),
                ids!(product_care_value),
                product.care.as_deref(),
            ),
            (
                ids!(product_length_row),
                ids!(product_length_value),
                product.length.as_deref(),
            ),
            (
                ids!(product_blouse_row),
                ids!(product_blouse_value),
                product.blouse.as_deref(),
            ),
        ];
        let mut any_detail = false;
        for (row_id, val_id, opt_text) in detail_rows {
            let trimmed = opt_text.map(str::trim).filter(|s| !s.is_empty());
            let show = trimmed.is_some();
            if show {
                any_detail = true;
            }
            self.ui.view(cx, row_id).set_visible(cx, show);
            if let Some(text) = trimmed {
                self.set_label_if_changed(cx, val_id, text);
            }
        }
        self.ui
            .view(cx, ids!(product_details_panel))
            .set_visible(cx, any_detail);

        if self
            .ui
            .text_input(cx, ids!(product_pincode_input))
            .text()
            .trim()
            .is_empty()
        {
            if let Some(profile) = self.saved_profile.as_ref() {
                if !profile.postal_code.trim().is_empty() {
                    self.ui
                        .text_input(cx, ids!(product_pincode_input))
                        .set_text(cx, profile.postal_code.trim());
                }
            }
        }

        let out_of_stock = available_stock == 0;
        self.ui
            .view(cx, ids!(product_notify_panel))
            .set_visible(cx, out_of_stock);
        if out_of_stock
            && self
                .ui
                .text_input(cx, ids!(product_notify_email_input))
                .text()
                .trim()
                .is_empty()
        {
            if let Some(user) = self.account_user.as_ref() {
                self.ui
                    .text_input(cx, ids!(product_notify_email_input))
                    .set_text(cx, &user.email);
            }
        }
    }

    pub(in crate::app) fn load_product_gallery(&mut self, cx: &mut Cx) {
        let Some(product) = self.current_product.clone() else {
            return;
        };
        let is_footwear = Self::is_footwear_product(&product);
        let image_urls: Vec<_> = product
            .images
            .iter()
            .map(|image| image.url.clone())
            .collect();
        let has_images = !image_urls.is_empty();
        let total_angles = image_urls.len().clamp(1, 4);
        let current_angle = self
            .product_image_index
            .saturating_add(1)
            .min(image_urls.len().max(1));
        let selected_image = image_urls.get(self.product_image_index).cloned();
        let gallery_badge = format!("{current_angle} / {}", image_urls.len().max(1));
        self.ui
            .label(cx, ids!(product_gallery_badge))
            .set_text(cx, &gallery_badge);
        self.ui.label(cx, ids!(product_image_indicator)).set_text(
            cx,
            &format!("Image {current_angle} / {}", image_urls.len().max(1)),
        );
        let product_stage = self.ui.widget(cx, ids!(product_stage_bg));
        crate::kicks_fx::set_product_stage_state(
            cx,
            &product_stage,
            matches!(&self.route, Some(routes::Route::Product(_))),
            is_footwear,
            self.product_image_index.min(total_angles.saturating_sub(1)),
            total_angles,
            self.persistent_state.settings.reduced_motion,
        );
        self.ui
            .view(cx, ids!(product_image_frame))
            .set_visible(cx, has_images);
        if !has_images {
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, "Product images are not available yet.");
        }
        let frame_ids = [
            ids!(product_thumb_frame_0),
            ids!(product_thumb_frame_1),
            ids!(product_thumb_frame_2),
            ids!(product_thumb_frame_3),
        ];
        let ring_ids = [
            ids!(product_thumb_ring_0),
            ids!(product_thumb_ring_1),
            ids!(product_thumb_ring_2),
            ids!(product_thumb_ring_3),
        ];
        let thumb_ids = [
            ids!(product_thumb_0),
            ids!(product_thumb_1),
            ids!(product_thumb_2),
            ids!(product_thumb_3),
        ];
        for index in 0..4 {
            let Some(url) = image_urls.get(index) else {
                self.ui.view(cx, frame_ids[index]).set_visible(cx, false);
                continue;
            };
            self.ui.view(cx, frame_ids[index]).set_visible(cx, true);
            let ring = self.ui.widget(cx, ring_ids[index]);
            crate::kicks_fx::set_product_thumb_active(
                cx,
                &ring,
                index == self.product_image_index,
                is_footwear,
            );
            self.queue_image(cx, thumb_ids[index], url);
        }
        if let Some(url) = selected_image {
            self.queue_image(cx, ids!(product_page_image), &url);
        }
    }

    pub(in crate::app) fn render_related_products(&mut self, cx: &mut Cx) {
        let Some(current) = self.current_product.as_ref() else {
            self.related_products.clear();
            self.ui
                .view(cx, ids!(related_products_section))
                .set_visible(cx, false);
            return;
        };

        let hide_sold_out = self.persistent_state.settings.hide_out_of_stock;
        let mut candidates = self
            .catalogue_items
            .iter()
            .chain(self.home_category_items.iter())
            .chain(self.home_dress_items.iter())
            .filter(|product| {
                product.id != current.id
                    && product.status == "published"
                    && (!hide_sold_out || product.stock > 0)
            })
            .cloned()
            .collect::<Vec<_>>();
        candidates.sort_by_key(|product| product.category.slug != current.category.slug);
        let mut unique_candidates = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            if !unique_candidates
                .iter()
                .any(|loaded: &fsociety_api::Product| loaded.id == candidate.id)
            {
                unique_candidates.push(candidate);
            }
        }
        self.related_products = unique_candidates.into_iter().take(2).collect();

        let is_product = matches!(&self.route, Some(routes::Route::Product(_)));
        let related = self.related_products.clone();
        let cards = crate::app::screens::catalogue::related_product_card_paths();
        for (index, card) in cards.iter().enumerate() {
            self.render_catalogue_card_slot(cx, card, related.get(index), is_product);
        }
        self.ui
            .view(cx, ids!(related_products_section))
            .set_visible(cx, !self.related_products.is_empty());
    }

    pub(in crate::app) fn add_current_product_to_bag(&mut self, cx: &mut Cx) -> bool {
        let Some(product) = self.current_product.clone() else {
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, "Product details are still loading.");
            return false;
        };
        if product.stock == 0 {
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, "This piece is currently sold out.");
            return false;
        }
        let available_sizes =
            product_sizes_for_category(&product.category.slug, &product.category.name);
        if !available_sizes.is_empty()
            && !self
                .selected_product_size
                .as_ref()
                .is_some_and(|size| available_sizes.contains(size))
        {
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, "Choose a size first.");
            return false;
        }
        let already_in_bag = self
            .persistent_state
            .cart
            .items
            .iter()
            .filter(|item| item.product_id == product.id)
            .map(|item| item.quantity)
            .fold(0, u32::saturating_add);
        if already_in_bag.saturating_add(self.product_quantity) > product.stock {
            self.ui.label(cx, ids!(product_action_status)).set_text(
                cx,
                "Your bag already contains all remaining stock for this item.",
            );
            return false;
        }
        let price = product.price.to_string();
        let image = product
            .images
            .iter()
            .min_by_key(|image| image.position)
            .map(|image| image.url.as_str());
        let add_product = fsociety_store::AddProduct {
            id: &product.id,
            slug: Some(&product.slug),
            name: &product.name,
            price: &price,
            currency: &product.currency,
            image,
            category_slug: &product.category.slug,
            category_name: &product.category.name,
            apparel: !available_sizes.is_empty(),
            variants: &[],
        };
        let mut cart = self.persistent_state.cart.clone();
        if let Err(error) = cart.add(
            add_product,
            self.product_quantity,
            self.selected_product_size.as_ref().map(to_store_size),
        ) {
            let message = match error {
                fsociety_store::CartError::InvalidQuantity => "Choose a quantity between 1 and 99.",
                fsociety_store::CartError::SizeRequired => "Choose a size first.",
                fsociety_store::CartError::VariantUnavailable => "That size is unavailable.",
                fsociety_store::CartError::InsufficientStock => "There is not enough stock.",
            };
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, message);
            return false;
        }
        self.persistent_state.cart = cart;
        self.checkout_promo = None;
        self.checkout_promo_applied_code = None;
        self.persist_state();
        self.product_cop_until = Some(Cx::monotonic_now() + 1.35);
        self.next_frame = cx.new_next_frame();
        let product_stage = self.ui.widget(cx, ids!(product_stage_bg));
        crate::kicks_fx::trigger_product_stage_cop(cx, &product_stage);
        self.ui
            .label(cx, ids!(product_action_status))
            .set_text(cx, "Added to your bag.");
        self.render_product(cx);
        self.render_bag(cx);
        true
    }
}

fn to_store_size(size: &fsociety_api::ProductSize) -> fsociety_store::ProductSize {
    match size {
        fsociety_api::ProductSize::Xs => fsociety_store::ProductSize::Xs,
        fsociety_api::ProductSize::S => fsociety_store::ProductSize::S,
        fsociety_api::ProductSize::M => fsociety_store::ProductSize::M,
        fsociety_api::ProductSize::L => fsociety_store::ProductSize::L,
        fsociety_api::ProductSize::Xl => fsociety_store::ProductSize::Xl,
        fsociety_api::ProductSize::Xxl => fsociety_store::ProductSize::Xxl,
    }
}
