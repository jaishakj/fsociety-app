use crate::app::App;
use crate::ids;
use crate::{data, images, routes};
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use makepad_widgets::{ButtonWidgetRefExt, LabelWidgetRefExt, MatchEvent, TextInputWidgetRefExt};
use std::path::PathBuf;

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        let cache_dir = cx
            .get_data_dir()
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("fsociety-mobile-cache"));
        let crash_log_path = cache_dir.join("last-crash.log");
        crate::crash_log::install_panic_hook(crash_log_path.clone());
        self.crash_log_path = Some(crash_log_path);
        self.launch_seed = Self::new_launch_seed();
        let data_worker = data::DataWorker::new();
        let data_degraded = data_worker.is_degraded();
        self.data = Some(data_worker);
        self.persist_worker = Some(crate::persist::PersistWorker::new());
        self.wake_scheduler = Some(crate::perf::WakeScheduler::new());
        self.kicks_mascot_status_text = "Tap Kaiyo to flex sneakers".to_owned();
        self.reality_mascot_status_text = "The Reality companion is listening.".to_owned();
        let (image_loader, image_events) = images::ImageLoader::new(cache_dir.join("images"));
        self.low_memory_mode = data_degraded || image_loader.is_degraded();
        let shop_portal = self.ui.widget(cx, ids!(shop_grid_portal));
        crate::shop_portal::set_shop_portal_loader(&shop_portal, image_loader.clone());
        let bag_portal = self.ui.widget(cx, ids!(bag_items_portal));
        crate::list_portals::set_bag_portal_loader(&bag_portal, image_loader.clone());
        let wishlist_portal = self.ui.widget(cx, ids!(wishlist_items_portal));
        crate::list_portals::set_wishlist_portal_loader(&wishlist_portal, image_loader.clone());
        let shoes_portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        crate::list_portals::set_shoes_portal_loader(&shoes_portal, image_loader.clone());
        self.image_loader = Some(image_loader);
        self.image_events = Some(image_events);
        self.persistent_state_path = Some(cache_dir.join("storefront-state.json"));
        let (loaded_state, quarantined) = self
            .persistent_state_path
            .as_ref()
            .map(|path| fsociety_store::load_json_with_status(path.as_path()))
            .unwrap_or_default();
        if quarantined {
            eprintln!("Corrupted storefront-state.json quarantined; restored defaults.");
        }
        self.persistent_state = loaded_state;
        self.render_category_buttons(cx);
        self.render_bag(cx);
        self.render_wishlist(cx);
        self.render_recently_viewed(cx);
        self.render_recent_searches(cx);
        self.set_search_panel_open(cx, false);
        self.sync_glass_surface_mode(cx);
        #[cfg(debug_assertions)]
        {
            self.ui
                .widget(cx, ids!(debug_perf_graph))
                .set_visible(cx, true);
            self.ui
                .view(cx, ids!(debug_perf_hud_wrap))
                .set_visible(cx, true);
        }
        let auth_seq = self.auth_seq.advance();
        if let Some(worker) = self.data.as_ref() {
            let _ = worker.categories();
            // Load an existing Android Keystore session so the account and
            // shipping address are available again after app restarts.
            let _ = worker.account(auth_seq);
        }
        let previous_crash = self
            .crash_log_path
            .as_deref()
            .and_then(crate::crash_log::read_last_crash);
        let startup_route = previous_crash
            .as_ref()
            .and(self.persistent_state.last_route.as_deref())
            .and_then(crate::app::restorable_route)
            .unwrap_or(routes::Route::Home);
        if startup_route != routes::Route::Home {
            self.navigation.push(startup_route.clone());
        }
        self.set_route(cx, startup_route);
    }

    fn handle_signal(&mut self, cx: &mut Cx) {
        self.drain_api_events(cx);
        self.drain_image_events(cx);
        self.check_load_watchdog(cx);
        self.resume_ambient_loops_if_idle(cx);
        self.maybe_load_more_products(cx);
        self.maybe_load_more_shoes(cx);
        self.maybe_load_more_concepts(cx);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let portal_widget = self.ui.widget(cx, ids!(shop_grid_portal));
        match crate::shop_portal::handle_shop_portal_actions(cx, &portal_widget, actions) {
            crate::shop_portal::ShopPortalAction::OpenProduct(slug) => {
                self.navigate_to(cx, routes::Route::Product(slug));
            }
            crate::shop_portal::ShopPortalAction::ToggleWishlist(product_id) => {
                if let Some(product) = self
                    .catalogue_items
                    .iter()
                    .find(|p| p.id == product_id)
                    .cloned()
                {
                    self.toggle_product_wishlist(cx, &product);
                    self.sync_shop_portal(cx);
                }
            }
            crate::shop_portal::ShopPortalAction::None => {}
        }
        if let Some(idx) = crate::controls::segmented_changed(
            &self.ui.widget(cx, ids!(portal_sort_segment)),
            actions,
        ) {
            let pref = match idx {
                1 => fsociety_store::SortPreference::PriceAsc,
                2 => fsociety_store::SortPreference::PriceDesc,
                _ => fsociety_store::SortPreference::Newest,
            };
            if self.persistent_state.settings.default_sort != pref {
                self.persistent_state.settings.default_sort = pref;
                self.persist_state();
                self.render_shop_sort_controls(cx);
                self.request_catalogue_page(cx, 1);
            }
        }
        if self.ui.button(cx, ids!(portal_stock_chip)).clicked(actions) {
            let next = !self.persistent_state.settings.hide_out_of_stock;
            self.persistent_state.settings.hide_out_of_stock = next;
            self.persist_state();
            self.render_shop_sort_controls(cx);
            self.request_catalogue_page(cx, 1);
        }
        if self.ui.button(cx, ids!(bag_undo_button)).clicked(actions) {
            self.undo_remove_bag_item(cx);
        }
        if self
            .ui
            .button(cx, ids!(wishlist_undo_button))
            .clicked(actions)
        {
            self.undo_remove_wishlist_item(cx);
        }

        let bag_portal_widget = self.ui.widget(cx, ids!(bag_items_portal));
        match crate::list_portals::handle_bag_portal_actions(cx, &bag_portal_widget, actions) {
            crate::list_portals::BagPortalAction::Remove(line_id) => {
                self.remove_bag_item(cx, &line_id);
            }
            crate::list_portals::BagPortalAction::StepQuantity(line_id, delta) => {
                self.step_bag_item_quantity(cx, &line_id, delta);
            }
            crate::list_portals::BagPortalAction::SaveForLater(line_id) => {
                self.save_bag_item_for_later(cx, &line_id);
            }
            crate::list_portals::BagPortalAction::OpenProduct(line_id) => {
                self.open_bag_item(cx, &line_id);
            }
            crate::list_portals::BagPortalAction::None => {}
        }

        let wishlist_portal_widget = self.ui.widget(cx, ids!(wishlist_items_portal));
        match crate::list_portals::handle_wishlist_portal_actions(
            cx,
            &wishlist_portal_widget,
            actions,
        ) {
            crate::list_portals::WishlistPortalAction::OpenProduct(product_id) => {
                self.open_wishlist_item(cx, &product_id);
            }
            crate::list_portals::WishlistPortalAction::Remove(product_id) => {
                self.remove_wishlist_item(cx, &product_id);
            }
            crate::list_portals::WishlistPortalAction::None => {}
        }

        let shoes_portal_widget = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        match crate::list_portals::handle_shoes_portal_actions(cx, &shoes_portal_widget, actions) {
            crate::list_portals::ShoesPortalAction::OpenProduct(slug) => {
                self.navigate_to(cx, routes::Route::Product(slug));
            }
            crate::list_portals::ShoesPortalAction::FilterMode(mode) => {
                if self.shoes_filter_mode != mode {
                    self.shoes_filter_mode = mode;
                    self.render_shoes(cx);
                }
            }
            crate::list_portals::ShoesPortalAction::Retry
            | crate::list_portals::ShoesPortalAction::Refresh => {
                self.shoes_error = None;
                self.shoes_loaded = false;
                self.request_shoes_page(cx, 1);
            }
            crate::list_portals::ShoesPortalAction::BrowseShop => {
                self.select_tab(cx, routes::Tab::Shop);
            }
            crate::list_portals::ShoesPortalAction::BoopMascot => {
                self.update_kicks_mascot_status(cx, 1, false);
            }
            crate::list_portals::ShoesPortalAction::MascotBooped(count, dizzy) => {
                self.update_kicks_mascot_status(cx, count, dizzy);
            }
            crate::list_portals::ShoesPortalAction::None => {}
        }

        let reality_topics_widget = self.ui.widget(cx, ids!(reality_topics_portal_view));
        match crate::list_portals::handle_reality_topics_actions(
            cx,
            &reality_topics_widget,
            actions,
        ) {
            crate::list_portals::RealityTopicsAction::OpenTopic(slug) => {
                self.navigate_to(cx, routes::Route::TopicDetail(slug));
            }
            crate::list_portals::RealityTopicsAction::ExploreAllConcepts => {
                self.navigate_to(cx, routes::Route::Concepts);
            }
            crate::list_portals::RealityTopicsAction::BoopMascot => {
                self.update_reality_mascot_status(cx, 1, false);
            }
            crate::list_portals::RealityTopicsAction::MascotBooped(count, dizzy) => {
                self.update_reality_mascot_status(cx, count, dizzy);
            }
            crate::list_portals::RealityTopicsAction::None => {}
        }

        let reality_concepts_widget = self.ui.widget(cx, ids!(reality_concepts_portal_view));
        if let crate::list_portals::RealityConceptsAction::OpenConcept(slug) =
            crate::list_portals::handle_reality_concepts_actions(
                cx,
                &reality_concepts_widget,
                actions,
            )
        {
            self.navigate_to(cx, routes::Route::ConceptDetail(slug));
        }

        let category_strip = self.ui.widget(cx, ids!(shop_category_portal));
        if let crate::shop_portal::CategoryStripAction::Select(slug) =
            crate::shop_portal::handle_category_strip_actions(cx, &category_strip, actions)
        {
            if self.selected_category != slug {
                self.selected_category = slug;
                self.render_category_buttons(cx);
                self.request_catalogue_page(cx, 1);
            }
        }

        if self
            .ui
            .button(cx, ids!(home_category_see_all_button))
            .clicked(actions)
        {
            self.selected_category = self.home_category_slug.clone();
            self.render_category_buttons(cx);
            self.request_catalogue_page(cx, 1);
            self.select_tab(cx, routes::Tab::Shop);
        }

        if self
            .ui
            .button(cx, ids!(shop_portal_retry_button))
            .clicked(actions)
        {
            if let Some(worker) = self
                .data
                .as_ref()
                .filter(|_| self.catalogue_categories.is_empty())
            {
                let _ = worker.categories();
            }
            if let Some(page) = self.catalogue_retry_page {
                self.request_catalogue_page(cx, page);
            }
        }
        if self
            .ui
            .button(cx, ids!(shop_portal_clear_search_button))
            .clicked(actions)
        {
            self.search_query.clear();
            self.ui.text_input(cx, ids!(search_input)).set_text(cx, "");
            self.render_shop_sort_controls(cx);
            self.request_catalogue_page(cx, 1);
        }

        if let Some(idx) = crate::controls::segmented_changed(
            &self.ui.widget(cx, ids!(reality_diff_segment)),
            actions,
        ) {
            let difficulty = match idx {
                1 => Some("beginner"),
                2 => Some("intermediate"),
                3 => Some("advanced"),
                _ => None,
            };
            if self.active_concept_difficulty.as_deref() != difficulty {
                self.active_concept_difficulty = difficulty.map(str::to_owned);
                self.render_concept_difficulty_chips(cx);
                self.request_concept_page(cx, 1);
            }
        }

        let selected_home_dress = super::catalogue::home_dress_card_paths()
            .iter()
            .enumerate()
            .find(|(_, card)| self.ui.button(cx, &card.open).clicked(actions))
            .and_then(|(index, _)| self.home_dress_items.get(index))
            .map(|product| routes::Route::Product(product.slug.clone()));
        let selected_related_product = super::catalogue::related_product_card_paths()
            .iter()
            .enumerate()
            .find(|(_, card)| self.ui.button(cx, &card.open).clicked(actions))
            .and_then(|(index, _)| self.related_products.get(index))
            .map(|product| routes::Route::Product(product.slug.clone()));

        let toggled_card_wishlist = super::catalogue::home_dress_card_paths()
            .iter()
            .enumerate()
            .find(|(_, card)| {
                !card.save.is_empty() && self.ui.button(cx, &card.save).clicked(actions)
            })
            .and_then(|(index, _)| self.home_dress_items.get(index).cloned())
            .or_else(|| {
                super::catalogue::related_product_card_paths()
                    .iter()
                    .enumerate()
                    .find(|(_, card)| {
                        !card.save.is_empty() && self.ui.button(cx, &card.save).clicked(actions)
                    })
                    .and_then(|(index, _)| self.related_products.get(index).cloned())
            });
        if let Some(product) = toggled_card_wishlist {
            self.toggle_product_wishlist(cx, &product);
        }

        if self.ui.button(cx, ids!(search_button)).clicked(actions) {
            let next_open = !self.search_open;
            self.set_search_panel_open(cx, next_open);
        }
        let search_input = self.ui.text_input(cx, ids!(search_input));
        if let Some((submitted, _)) = search_input.returned(actions) {
            self.submit_catalogue_search(cx, &submitted);
        } else if self
            .ui
            .button(cx, ids!(search_submit_button))
            .clicked(actions)
        {
            let query = search_input.text();
            self.submit_catalogue_search(cx, &query);
        } else if self
            .ui
            .button(cx, ids!(search_close_button))
            .clicked(actions)
            || search_input.escaped(actions)
        {
            self.clear_and_close_search(cx);
        }
        let clicked_recent = [
            ids!(search_recent_0),
            ids!(search_recent_1),
            ids!(search_recent_2),
            ids!(search_recent_3),
            ids!(search_recent_4),
        ]
        .iter()
        .position(|chip_id| self.ui.button(cx, *chip_id).clicked(actions));
        if let Some(query) = clicked_recent
            .and_then(|index| self.persistent_state.recent_searches.get(index).cloned())
        {
            self.submit_catalogue_search(cx, &query);
        }
        let clicked_trending = [
            ids!(search_trending_0),
            ids!(search_trending_1),
            ids!(search_trending_2),
            ids!(search_trending_3),
        ]
        .iter()
        .position(|chip_id| self.ui.button(cx, *chip_id).clicked(actions));
        if let Some(index) = clicked_trending {
            self.activate_trending_search_chip(cx, index);
        }
        if self
            .ui
            .button(cx, ids!(search_recent_clear))
            .clicked(actions)
        {
            self.persistent_state.clear_recent_searches();
            self.persist_state();
            self.render_recent_searches(cx);
        }

        let next_route = if self.ui.button(cx, ids!(shop_cta)).clicked(actions) {
            Some(routes::Route::Shop)
        } else if self
            .ui
            .button(cx, ids!(featured_open_button))
            .clicked(actions)
        {
            self.featured_slug.clone().map(routes::Route::Product)
        } else if let Some(route) = selected_home_dress.or(selected_related_product) {
            Some(route)
        } else if self.ui.button(cx, ids!(saved_button)).clicked(actions) {
            Some(routes::Route::Wishlist)
        } else if self
            .ui
            .button(cx, ids!(wishlist_shop_button))
            .clicked(actions)
        {
            Some(routes::Route::Shop)
        } else if self.ui.button(cx, ids!(bag_button)).clicked(actions)
            || self.ui.button(cx, ids!(account_bag_chip)).clicked(actions)
        {
            Some(routes::Route::Checkout)
        } else if self
            .ui
            .button(cx, ids!(account_saved_chip))
            .clicked(actions)
        {
            Some(routes::Route::Wishlist)
        } else if self
            .ui
            .button(cx, ids!(account_settings_button))
            .clicked(actions)
            || self
                .ui
                .button(cx, ids!(account_open_settings_button))
                .clicked(actions)
        {
            Some(routes::Route::Settings)
        } else {
            None
        };
        if let Some(route) = next_route.or_else(|| self.handle_settings_actions(cx, actions)) {
            self.navigate_to(cx, route);
        }

        if self
            .ui
            .button(cx, ids!(header_back_button))
            .clicked(actions)
            || self
                .ui
                .button(cx, ids!(checkout_back_button))
                .clicked(actions)
            || self
                .ui
                .button(cx, ids!(wishlist_back_button))
                .clicked(actions)
        {
            self.back_to_collection(cx);
        }

        let sizes = [
            (ids!(product_size_xs), fsociety_api::ProductSize::Xs),
            (ids!(product_size_s), fsociety_api::ProductSize::S),
            (ids!(product_size_m), fsociety_api::ProductSize::M),
            (ids!(product_size_l), fsociety_api::ProductSize::L),
            (ids!(product_size_xl), fsociety_api::ProductSize::Xl),
            (ids!(product_size_xxl), fsociety_api::ProductSize::Xxl),
        ];
        if let Some((_, selected)) = sizes
            .iter()
            .find(|(id, _)| self.ui.button(cx, *id).clicked(actions))
        {
            self.selected_product_size = Some(selected.clone());
            self.product_quantity = 1;
            self.ui
                .label(cx, ids!(product_action_status))
                .set_text(cx, "");
            self.render_product(cx);
        }
        if self
            .ui
            .button(cx, ids!(product_quantity_minus))
            .clicked(actions)
        {
            self.product_quantity = self.product_quantity.saturating_sub(1).max(1);
            self.render_product(cx);
        } else if self
            .ui
            .button(cx, ids!(product_quantity_plus))
            .clicked(actions)
        {
            if let Some(product) = self.current_product.as_ref() {
                let stock = product.stock;
                self.product_quantity = self
                    .product_quantity
                    .saturating_add(1)
                    .min(stock.clamp(1, 99));
                self.render_product(cx);
            }
        }
        if self
            .ui
            .button(cx, ids!(sheet_close_button))
            .clicked(actions)
        {
            self.close_info_sheet(cx);
        }
        if self
            .ui
            .button(cx, ids!(product_fit_toggle))
            .clicked(actions)
        {
            let (meta, body) = self
                .current_product
                .as_ref()
                .map(|p| {
                    let is_fw = Self::is_footwear_product(p);
                    if is_fw {
                        (
                            "KICKS VAULT // TRUE TO SIZE".to_owned(),
                            "Archive footwear fits true to standard UK/EU sizing. \
                             Single-run vault drop; inspect angles closely before securing."
                                .to_owned(),
                        )
                    } else {
                        (
                            "XS – XXL // STUDIO FIT GUIDE".to_owned(),
                            "Tailored silhouette across XS, S, M, L, XL, and XXL. \
                             Take your regular size for a clean drape or size up one step."
                                .to_owned(),
                        )
                    }
                })
                .unwrap_or_else(|| {
                    (
                        "FIT GUIDE".to_owned(),
                        "Open a product to inspect sizing guidance.".to_owned(),
                    )
                });
            self.open_info_sheet(cx, "SIZING & FIT GUIDE", &meta, &body);
        }
        if self
            .ui
            .button(cx, ids!(product_auth_toggle))
            .clicked(actions)
        {
            let (meta, body) = self
                .current_product
                .as_ref()
                .map(|p| {
                    (
                        format!("VERIFIED · {}", p.category.name.to_uppercase()),
                        "Sourced directly from the live FSOCIETY catalogue. \
                         Dispatched in protective archival packaging with condition verification."
                            .to_owned(),
                    )
                })
                .unwrap_or_else(|| {
                    (
                        "AUTHENTICITY & DISPATCH".to_owned(),
                        "Every piece ships directly from the FSOCIETY catalogue.".to_owned(),
                    )
                });
            self.open_info_sheet(cx, "AUTHENTICITY & DISPATCH", &meta, &body);
        }
        if self
            .ui
            .button(cx, ids!(product_save_button))
            .clicked(actions)
        {
            if let Some(product) = self.current_product.clone() {
                self.toggle_product_wishlist(cx, &product);
            }
        }
        if self
            .ui
            .button(cx, ids!(product_share_button))
            .clicked(actions)
        {
            if let Some(product) = self.current_product.as_ref() {
                let url = format!("https://fsociety-63.vercel.app/product/{}", product.slug);
                let share_text = if self.persistent_state.settings.include_price_in_share {
                    format!(
                        "{} · {} {}\n{url}",
                        product.name, product.currency, product.price
                    )
                } else {
                    format!("{}\n{url}", product.name)
                };
                cx.share_text(&share_text);
            }
        }
        if (self
            .ui
            .button(cx, ids!(product_add_to_bag_button))
            .clicked(actions)
            || self
                .ui
                .button(cx, ids!(product_sticky_add_button))
                .clicked(actions))
            && self.add_current_product_to_bag(cx)
            && self.persistent_state.settings.auto_open_bag_on_add
        {
            self.navigate_to(cx, routes::Route::Checkout);
        }
        if self
            .ui
            .button(cx, ids!(product_view_bag_button))
            .clicked(actions)
        {
            self.navigate_to(cx, routes::Route::Checkout);
        }
        if self
            .ui
            .button(cx, ids!(bag_checkout_button))
            .clicked(actions)
            && !self.persistent_state.cart.items.is_empty()
        {
            self.confirmed_order = None;
            self.navigate_to(cx, routes::Route::Payment);
        }
        if self
            .ui
            .button(cx, ids!(payment_back_button))
            .clicked(actions)
            && !self.navigate_back(cx)
        {
            self.navigate_to(cx, routes::Route::Checkout);
        }
        if self
            .ui
            .button(cx, ids!(checkout_sign_in_button))
            .clicked(actions)
        {
            self.navigate_to(cx, routes::Route::SignIn);
        }
        if self
            .ui
            .button(cx, ids!(checkout_pincode_check_button))
            .clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(checkout_pincode_input))
                .returned(actions)
                .is_some()
        {
            self.checkout_last_pincode.clear();
            self.maybe_check_checkout_pincode(cx);
        } else if matches!(&self.route, Some(routes::Route::Payment))
            && self.confirmed_order.is_none()
        {
            let pin = self
                .ui
                .text_input(cx, ids!(checkout_pincode_input))
                .text()
                .trim()
                .to_owned();
            if pin != self.checkout_last_pincode && (pin.len() == 6 || pin.is_empty()) {
                self.maybe_check_checkout_pincode(cx);
            }
        }
        if self
            .ui
            .button(cx, ids!(checkout_promo_apply_button))
            .clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(checkout_promo_input))
                .returned(actions)
                .is_some()
        {
            self.apply_checkout_promo(cx);
        }
        if self
            .ui
            .button(cx, ids!(payment_start_button))
            .clicked(actions)
        {
            self.submit_cod_order(cx);
        }
        if self
            .ui
            .button(cx, ids!(confirm_track_order_button))
            .clicked(actions)
        {
            let num = self
                .confirmed_order
                .as_ref()
                .map(|o| o.order_number.clone())
                .or_else(|| self.persistent_state.last_order_number.clone());
            self.open_order_tracking(cx, num);
        }
        if self
            .ui
            .button(cx, ids!(confirm_continue_shopping_button))
            .clicked(actions)
        {
            self.confirmed_order = None;
            self.select_tab(cx, routes::Tab::Shop);
        }
        if self
            .ui
            .button(cx, ids!(account_track_order_button))
            .clicked(actions)
        {
            self.open_order_tracking(cx, None);
        }
        if self
            .ui
            .button(cx, ids!(order_track_sign_in_button))
            .clicked(actions)
        {
            self.navigate_to(cx, routes::Route::SignIn);
        }
        if self
            .ui
            .button(cx, ids!(order_track_submit_button))
            .clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(order_track_number_input))
                .returned(actions)
                .is_some()
            || self
                .ui
                .text_input(cx, ids!(order_track_email_input))
                .returned(actions)
                .is_some()
        {
            self.submit_order_lookup(cx);
        }
        if self
            .ui
            .button(cx, ids!(order_track_back_button))
            .clicked(actions)
            && !self.navigate_back(cx)
        {
            self.navigate_to(cx, routes::Route::Account);
        }
        if self
            .ui
            .button(cx, ids!(account_forgot_password_button))
            .clicked(actions)
        {
            let email = self
                .ui
                .text_input(cx, ids!(account_email_input))
                .text()
                .trim()
                .to_owned();
            if !crate::app::screens::checkout::is_valid_email(&email) {
                self.set_label_if_changed(
                    cx,
                    ids!(account_auth_status),
                    "Enter your email above, then tap Reset password.",
                );
            } else if self.data.is_some() {
                self.set_label_if_changed(
                    cx,
                    ids!(account_auth_status),
                    "Sending password reset request…",
                );
                let seq = self.forgot_password_seq.advance();
                let result = self
                    .data
                    .as_ref()
                    .map(|worker| worker.forgot_password(seq, email));
                if let Some(Err(error)) = result {
                    self.set_label_if_changed(cx, ids!(account_auth_status), &error);
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(product_pincode_check_button))
            .clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(product_pincode_input))
                .returned(actions)
                .is_some()
        {
            let pin = self
                .ui
                .text_input(cx, ids!(product_pincode_input))
                .text()
                .trim()
                .to_owned();
            match fsociety_api::validate_pincode(&pin) {
                Ok(valid_pin) => {
                    self.pdp_last_pincode = valid_pin.clone();
                    self.set_label_if_changed(
                        cx,
                        ids!(product_delivery_status),
                        "Checking delivery & COD availability…",
                    );
                    if let Some(worker) = self.data.as_ref() {
                        if let Err(error) = worker.serviceability(valid_pin) {
                            self.set_label_if_changed(cx, ids!(product_delivery_status), &error);
                        }
                    }
                }
                Err(_) => {
                    self.set_label_if_changed(
                        cx,
                        ids!(product_delivery_status),
                        "Enter a 6-digit PIN code.",
                    );
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(product_notify_button))
            .clicked(actions)
            || self
                .ui
                .text_input(cx, ids!(product_notify_email_input))
                .returned(actions)
                .is_some()
        {
            let email = self
                .ui
                .text_input(cx, ids!(product_notify_email_input))
                .text()
                .trim()
                .to_owned();
            if !crate::app::screens::checkout::is_valid_email(&email) {
                self.set_label_if_changed(
                    cx,
                    ids!(product_notify_status),
                    "Enter a valid email address.",
                );
            } else if let Some(product) = self.current_product.as_ref() {
                let slug = product.slug.clone();
                self.set_label_if_changed(cx, ids!(product_notify_status), "Submitting request…");
                let seq = self.notify_me_seq.advance();
                if let Some(worker) = self.data.as_ref() {
                    if let Err(error) = worker.notify_me(seq, slug, email) {
                        self.set_label_if_changed(cx, ids!(product_notify_status), &error);
                    }
                }
            }
        }

        if self
            .ui
            .button(cx, ids!(account_mode_button))
            .clicked(actions)
        {
            let next = if self.account_mode_signup {
                routes::Route::SignIn
            } else {
                routes::Route::SignUp
            };
            self.navigate_to(cx, next);
        }
        if self
            .ui
            .button(cx, ids!(account_submit_button))
            .clicked(actions)
        {
            let email = self
                .ui
                .text_input(cx, ids!(account_email_input))
                .text()
                .trim()
                .to_owned();
            let password = self.ui.text_input(cx, ids!(account_password_input)).text();
            if email.is_empty() || password.is_empty() {
                self.ui
                    .label(cx, ids!(account_auth_status))
                    .set_text(cx, "Enter your email and password to continue.");
            } else if let Some(worker) = self.data.as_ref() {
                self.ui.label(cx, ids!(account_auth_status)).set_text(
                    cx,
                    if self.account_mode_signup {
                        "Creating your account…"
                    } else {
                        "Signing you in…"
                    },
                );
                let auth_seq = self.auth_seq.advance();
                self.forgot_password_seq.invalidate();
                let result = if self.account_mode_signup {
                    let display_name = self
                        .ui
                        .text_input(cx, ids!(account_display_name_input))
                        .text();
                    worker.sign_up(
                        auth_seq,
                        fsociety_api::RegisterRequest {
                            email,
                            password,
                            display_name: (!display_name.trim().is_empty())
                                .then(|| display_name.trim().to_owned()),
                        },
                    )
                } else {
                    worker.sign_in(auth_seq, email, password)
                };
                if let Err(error) = result {
                    self.ui
                        .label(cx, ids!(account_auth_status))
                        .set_text(cx, &error);
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(account_save_profile_button))
            .clicked(actions)
        {
            let value = |id| self.ui.text_input(cx, id).text().trim().to_owned();
            let profile = fsociety_api::ShippingProfile {
                phone_number: value(ids!(account_phone_input)),
                address_line_1: value(ids!(account_address_1_input)),
                address_line_2: {
                    let value = value(ids!(account_address_2_input));
                    (!value.is_empty()).then_some(value)
                },
                city: value(ids!(account_city_input)),
                state_or_region: value(ids!(account_region_input)),
                postal_code: value(ids!(account_postal_input)),
                country: value(ids!(account_country_input)),
            };
            let seq = self.profile_seq.advance();
            if let Some(worker) = self.data.as_ref() {
                self.ui
                    .label(cx, ids!(account_profile_status))
                    .set_text(cx, "Saving your shipping address…");
                if let Err(error) = worker.save_profile(seq, profile) {
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, &error);
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(account_sign_out_button))
            .clicked(actions)
        {
            let auth_seq = self.auth_seq.advance();
            self.forgot_password_seq.invalidate();
            if let Some(worker) = self.data.as_ref() {
                if let Err(error) = worker.sign_out(auth_seq) {
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, &error);
                }
            }
        }
        if self
            .ui
            .button(cx, ids!(reality_back_button))
            .clicked(actions)
            && !self.navigate_back(cx)
        {
            self.navigate_to(cx, routes::Route::Reality);
        }
        if self
            .ui
            .button(cx, ids!(concept_detail_back_button))
            .clicked(actions)
            && !self.navigate_back(cx)
        {
            self.navigate_to(cx, routes::Route::Concepts);
        }

        if self.ui.button(cx, ids!(boop_button)).clicked(actions) {
            let mascot = self.ui.widget(cx, ids!(hero_mascot_image));
            if let Some((count, dizzy)) = crate::mascot::trigger_boop(cx, &mascot) {
                let stage = self.ui.widget(cx, ids!(home_editorial_stage));
                crate::kicks_fx::trigger_editorial_stage_pulse(cx, &stage);
                self.update_hero_mascot_status(cx, count, dizzy);
            }
        } else if let Some((count, dizzy)) =
            crate::mascot::booped_action(&self.ui.widget(cx, ids!(hero_mascot_image)), actions)
        {
            let stage = self.ui.widget(cx, ids!(home_editorial_stage));
            crate::kicks_fx::trigger_editorial_stage_pulse(cx, &stage);
            self.update_hero_mascot_status(cx, count, dizzy);
        }
    }
}

impl App {
    fn update_kicks_mascot_status(&mut self, cx: &mut Cx, count: u32, dizzy: bool) {
        let message = if dizzy {
            "Whoa — Kaiyo pulled a 720° sneaker spin! Catching breath…"
        } else {
            match count % 4 {
                1 => "360° Sneaker Flex · Sole Air-Pod charged!",
                2 => "Fresh kick showcase · Swipe any angle to inspect.",
                3 => "Headphones cranked · ready to Lace Up.",
                _ => "Air-walk 360° spin unlocked — drag to orbit Kaiyo.",
            }
        };
        self.kicks_mascot_status_text = message.to_owned();
        let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
        crate::list_portals::set_shoes_portal_mascot_status(cx, &portal, message.to_owned());
    }
    fn update_hero_mascot_status(&self, cx: &mut Cx, count: u32, dizzy: bool) {
        let message = if dizzy {
            "Whoa — Hope is dizzy! Give it a second…"
        } else {
            match count % 3 {
                1 => "Hope sends you a little love.",
                2 => "Hope heard you! Tap again for a surprise.",
                _ => "Hope is delighted — keep exploring.",
            }
        };
        self.ui.label(cx, ids!(mascot_status)).set_text(cx, message);
    }

    fn update_reality_mascot_status(&mut self, cx: &mut Cx, count: u32, dizzy: bool) {
        let message = if dizzy {
            "System overheat! Reality is spinning."
        } else if count.is_multiple_of(3) {
            "System overheat. Take a breath."
        } else {
            "A little more reality, a little less autopilot."
        };
        self.reality_mascot_status_text = message.to_owned();
        let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
        crate::list_portals::set_reality_topics_mascot_status(cx, &portal, message.to_owned());
    }
    pub(in crate::app) fn render_recent_searches(&mut self, cx: &mut Cx) {
        let recent = &self.persistent_state.recent_searches;
        self.ui
            .view(cx, ids!(search_recent_bar))
            .set_visible(cx, !recent.is_empty());
        for (index, chip_id) in [
            ids!(search_recent_0),
            ids!(search_recent_1),
            ids!(search_recent_2),
            ids!(search_recent_3),
            ids!(search_recent_4),
        ]
        .iter()
        .enumerate()
        {
            if let Some(query) = recent.get(index) {
                let widget = self.ui.widget(cx, *chip_id);
                widget.set_text(cx, query);
                widget.set_visible(cx, true);
            } else {
                self.ui.widget(cx, *chip_id).set_visible(cx, false);
            }
        }
    }

    pub(in crate::app) fn set_search_panel_open(&mut self, cx: &mut Cx, open: bool) {
        self.ensure_motion_values();
        self.search_open = open;
        let search_button = self.ui.button(cx, ids!(search_button));
        search_button.set_open(cx, open);
        if open {
            self.render_recent_searches(cx);
            self.render_trending_searches(cx);
            self.ui.widget(cx, ids!(search_panel)).set_visible(cx, true);
            self.ui.widget(cx, ids!(search_scrim)).set_visible(cx, true);
            let input = self.ui.text_input(cx, ids!(search_input));
            input.set_text(cx, &self.search_query);
            self.search_focus_pending = true;
            if self
                .motion
                .retarget(crate::app::MOTION_SEARCH_PROGRESS, 1.0)
            {
                self.request_motion_frame(cx);
            } else {
                self.apply_search_visual(cx, 1.0);
                self.search_focus_pending = false;
                input.take_key_focus(cx);
            }
        } else {
            self.search_focus_pending = false;
            cx.revert_key_focus();
            if self
                .motion
                .retarget(crate::app::MOTION_SEARCH_PROGRESS, 0.0)
            {
                self.request_motion_frame(cx);
            } else {
                self.apply_search_visual(cx, 0.0);
                self.ui
                    .widget(cx, ids!(search_panel))
                    .set_visible(cx, false);
                self.ui
                    .widget(cx, ids!(search_scrim))
                    .set_visible(cx, false);
            }
        }
    }

    fn render_trending_searches(&self, cx: &mut Cx) {
        let labels = trending_search_labels(&self.catalogue_categories);
        for (chip_id, label) in [
            ids!(search_trending_0),
            ids!(search_trending_1),
            ids!(search_trending_2),
            ids!(search_trending_3),
        ]
        .into_iter()
        .zip(labels.iter())
        {
            self.ui.widget(cx, chip_id).set_text(cx, label);
        }
    }

    fn activate_trending_search_chip(&mut self, cx: &mut Cx, index: usize) {
        if let Some(category) = self.catalogue_categories.get(index).cloned() {
            self.search_query.clear();
            self.ui.text_input(cx, ids!(search_input)).set_text(cx, "");
            self.selected_category = Some(category.slug);
            self.set_search_panel_open(cx, false);
            self.render_category_buttons(cx);
            self.request_catalogue_page(cx, 1);
            if !matches!(&self.route, Some(routes::Route::Shop)) {
                self.navigate_to(cx, routes::Route::Shop);
            }
            return;
        }
        let labels = trending_search_labels(&self.catalogue_categories);
        if let Some(term) = labels.get(index) {
            self.submit_catalogue_search(cx, term);
        }
    }

    fn submit_catalogue_search(&mut self, cx: &mut Cx, raw_query: &str) {
        let normalized = raw_query.trim().to_owned();
        self.search_query = normalized.clone();
        if !normalized.is_empty() {
            self.persistent_state.push_recent_search(&normalized);
            self.persist_state();
            self.render_recent_searches(cx);
        }
        self.ui
            .text_input(cx, ids!(search_input))
            .set_text(cx, &normalized);
        self.set_search_panel_open(cx, false);
        self.request_catalogue_page(cx, 1);
        if !matches!(&self.route, Some(routes::Route::Shop)) {
            self.navigate_to(cx, routes::Route::Shop);
        }
    }

    fn clear_and_close_search(&mut self, cx: &mut Cx) {
        let had_query = self.active_search_query().is_some();
        self.search_query.clear();
        self.ui.text_input(cx, ids!(search_input)).set_text(cx, "");
        self.set_search_panel_open(cx, false);
        if had_query {
            self.request_catalogue_page(cx, 1);
        }
    }

    fn toggle_product_wishlist(&mut self, cx: &mut Cx, product: &fsociety_api::Product) {
        let item = fsociety_store::WishlistItem {
            id: product.id.clone(),
            slug: product.slug.clone(),
            name: product.name.clone(),
            price: product.price.to_string(),
            currency: product.currency.clone(),
            image: product
                .images
                .iter()
                .min_by_key(|image| image.position)
                .map(|image| image.url.clone()),
            category_slug: product.category.slug.clone(),
            category_name: product.category.name.clone(),
        };
        self.persistent_state.wishlist.toggle(item);
        self.persist_state();
        self.render_wishlist(cx);
        match &self.route {
            Some(routes::Route::Home) => self.render_home_dress_products(cx),
            Some(routes::Route::Shop) => self.render_catalogue_products(cx),
            Some(routes::Route::Product(_)) => self.render_product(cx),
            _ => {}
        }
    }
}

fn trending_search_labels(categories: &[fsociety_api::Category]) -> [String; 4] {
    const FALLBACK: [&str; 4] = ["DRESS", "FOOTWEAR", "JACKET", "LIMITED"];
    let mut labels = FALLBACK.map(str::to_owned);
    for (slot, category) in categories.iter().take(4).enumerate() {
        let trimmed = category.name.trim();
        if !trimmed.is_empty() {
            labels[slot] = trimmed.to_ascii_uppercase();
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::trending_search_labels;

    #[test]
    fn trending_search_labels_prefers_live_categories_with_fallback() {
        let categories = vec![
            fsociety_api::Category {
                id: "1".into(),
                name: "Dresses".into(),
                slug: "dress".into(),
            },
            fsociety_api::Category {
                id: "2".into(),
                name: "Foot Wears".into(),
                slug: "foot-wears".into(),
            },
        ];
        assert_eq!(
            trending_search_labels(&categories),
            ["DRESSES", "FOOT WEARS", "JACKET", "LIMITED"]
        );
        assert_eq!(
            trending_search_labels(&[]),
            ["DRESS", "FOOTWEAR", "JACKET", "LIMITED"]
        );
    }
}
