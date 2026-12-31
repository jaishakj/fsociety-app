//! Navigation state transitions for the native storefront.

use super::App;
use crate::ids;
use crate::routes;
use chrono::Timelike;
use makepad_widgets::*;

impl App {
    pub(in crate::app) fn navigate_to(&mut self, cx: &mut Cx, route: routes::Route) {
        // Never drop taps during an in-flight transition; commit immediately.
        if self.is_page_transitioning() {
            self.cancel_page_transition(cx);
        }
        let prev = self.route.clone();
        let route = self.navigation.push(route);
        if self.route.as_ref() != Some(&route) {
            let needs_fade = prev
                .as_ref()
                .is_some_and(crate::transitions::is_pushed_route)
                || crate::transitions::is_pushed_route(&route);
            if needs_fade && self.product_flight.is_none() {
                self.begin_page_fade(cx, route);
            } else {
                self.set_route(cx, route);
            }
        }
    }

    pub(in crate::app) fn navigate_back(&mut self, cx: &mut Cx) -> bool {
        if self.is_page_transitioning() {
            self.cancel_page_transition(cx);
        }
        if self.sheet_open {
            self.close_info_sheet(cx);
            return true;
        }
        if self.search_open {
            self.set_search_panel_open(cx, false);
            return true;
        }
        let prev = self.route.clone();
        if let Some(route) = self.navigation.back() {
            if matches!(prev, Some(routes::Route::Product(_)))
                && self
                    .product_flight
                    .as_ref()
                    .is_some_and(|f| f.return_route == route)
                && self.maybe_reverse_product_flight(cx)
            {
                return true;
            }
            let needs_fade = prev
                .as_ref()
                .is_some_and(crate::transitions::is_pushed_route)
                || crate::transitions::is_pushed_route(&route);
            if needs_fade {
                self.begin_page_fade(cx, route);
            } else {
                self.set_route(cx, route);
            }
            true
        } else {
            false
        }
    }

    pub(in crate::app) fn back_to_collection(&mut self, cx: &mut Cx) {
        if !self.navigate_back(cx) {
            self.navigate_to(cx, routes::Route::Shop);
        }
    }

    pub(in crate::app) fn select_tab(&mut self, cx: &mut Cx, tab: routes::Tab) {
        self.ensure_motion_values();
        let reselected = self.navigation.active_tab() == tab;
        let route = self.navigation.select_tab(tab);
        let tab_idx = crate::dock::tab_to_index(tab) as f32;
        if self.motion.retarget(super::MOTION_DOCK_PILL, tab_idx) {
            self.request_motion_frame(cx);
        }
        let dock_widget = self.ui.widget(cx, ids!(floating_navbar_bar));
        let anim_pos = self
            .motion
            .value(super::MOTION_DOCK_PILL)
            .unwrap_or(tab_idx);
        crate::dock::sync_dock_state(cx, &dock_widget, anim_pos, tab_idx, 0, 1.0);
        if reselected {
            self.scroll_positions
                .insert(route.clone(), Vec2d::default());
        }
        if self.route.as_ref() != Some(&route) {
            self.cancel_scroll_to_top();
            self.set_route(cx, route);
        } else if let Some(extent) = self.ui.view(cx, ids!(catalogue_content)).scroll_extent() {
            if extent.pos.y > 0.5 {
                self.start_scroll_to_top(cx, extent.pos.x, extent.pos.y);
            }
        }
    }

    pub(in crate::app) fn set_route(&mut self, cx: &mut Cx, route: routes::Route) {
        #[cfg(debug_assertions)]
        if let Some(prev) = self.route.as_ref() {
            if prev != &route {
                let img_stats = self
                    .image_loader
                    .as_ref()
                    .map(crate::images::ImageLoader::stats)
                    .unwrap_or_default();
                let line = crate::perf::format_summary_line(
                    &prev.path(),
                    self.perf_frames.summary(),
                    img_stats,
                    crate::perf::backdrop_label(),
                    crate::perf::active_loops(),
                );
                eprintln!("{line}");
                self.perf_frames.reset_window();
            }
        }
        if let Some(loader) = self.image_loader.as_ref() {
            if self.low_memory_mode {
                loader.trim_to_half();
            } else {
                loader.clear_prefetch();
            }
        }
        let route_path = route.path();
        if super::restorable_route(&route_path).is_some()
            && self.persistent_state.last_route.as_deref() != Some(route_path.as_str())
        {
            self.persistent_state.last_route = Some(route_path);
            self.persist_state();
        }
        let is_shop_portal = matches!(&route, routes::Route::Shop);
        let is_bag_portal = matches!(&route, routes::Route::Checkout);
        let is_wishlist_portal = matches!(&route, routes::Route::Wishlist);
        let is_shoes_portal = matches!(&route, routes::Route::Shoes);
        let is_reality_topics_portal =
            matches!(&route, routes::Route::Reality | routes::Route::Topics);
        let is_reality_concepts_portal = matches!(
            &route,
            routes::Route::Concepts | routes::Route::TopicDetail(_)
        );
        let is_full_height_portal = is_shop_portal
            || is_bag_portal
            || is_wishlist_portal
            || is_shoes_portal
            || is_reality_topics_portal
            || is_reality_concepts_portal;
        self.ui
            .view(cx, ids!(catalogue_content))
            .set_visible(cx, !is_full_height_portal);
        self.ui
            .view(cx, ids!(shop_portal_screen))
            .set_visible(cx, is_shop_portal);
        self.ui
            .view(cx, ids!(bag_portal_screen))
            .set_visible(cx, is_bag_portal);
        self.ui
            .view(cx, ids!(wishlist_portal_screen))
            .set_visible(cx, is_wishlist_portal);
        self.ui
            .view(cx, ids!(shoes_portal_screen))
            .set_visible(cx, is_shoes_portal);
        self.ui
            .view(cx, ids!(reality_topics_portal_screen))
            .set_visible(cx, is_reality_topics_portal);
        self.ui
            .view(cx, ids!(reality_concepts_portal_screen))
            .set_visible(cx, is_reality_concepts_portal);
        self.account_mode_signup = matches!(&route, routes::Route::SignUp);
        if let (Some(current), Some(extent)) = (
            self.route.as_ref(),
            self.ui.view(cx, ids!(catalogue_content)).scroll_extent(),
        ) {
            self.scroll_positions.insert(current.clone(), extent.pos);
        }
        let (title, eyebrow, description) = match &route {
            routes::Route::Home => (
                "HIT HARD.",
                "HOME / NEW COLLECTION",
                "Dresses built for the person who refuses to blend in.",
            ),
            routes::Route::Shop => (
                "FIND YOUR FIT.",
                "SHOP / THE COLLECTION",
                "Explore the latest pieces from the live FSOCIETY catalogue.",
            ),
            routes::Route::Shoes => (
                "STEP LOUD.",
                "KICKS // SECTOR 08",
                "Cyber streetwear footwear archive — acid-tuned drops & full-ratio silhouettes.",
            ),
            routes::Route::Reality => (
                "KNOW WHAT'S REAL.",
                "REALITY / QUESTION EVERYTHING",
                "Explore the topics and ideas behind how people and the world work.",
            ),
            routes::Route::Account => (
                "YOUR FSOCIETY.",
                "ACCOUNT / YOUR SPACE",
                "Sign in to manage your profile, saved pieces, and preferences.",
            ),
            routes::Route::Settings => (
                "APP SETTINGS.",
                "SYSTEM / PREFERENCES",
                "Configure shopping defaults, motion, mascots, storage cache, and privacy.",
            ),
            routes::Route::Privacy => (
                "PRIVACY POLICY.",
                "LEGAL / PRIVACY",
                "How FSOCIETY handles device storage, credentials, and media cache.",
            ),
            routes::Route::Terms => (
                "TERMS OF SERVICE.",
                "LEGAL / TERMS",
                "Storefront usage guidelines and live catalogue disclosures.",
            ),
            routes::Route::Checkout => (
                "YOUR BAG.",
                "BAG / ORDER REVIEW",
                "Review your saved pieces before continuing.",
            ),
            routes::Route::Wishlist => (
                "SAVED PIECES.",
                "SAVED / YOUR WISHLIST",
                "Keep your favorite pieces close and jump back into any fit.",
            ),
            routes::Route::Payment => (
                "CASH ON DELIVERY.",
                "CHECKOUT / CASH ON DELIVERY",
                "Place a COD order in the app or complete prepaid checkout on the website.",
            ),
            routes::Route::OrderTrack => (
                "TRACK ORDER.",
                "ORDERS / TRACKING",
                "Look up status, items, and server totals by order number and email.",
            ),
            routes::Route::Product(_) => (
                "THE DETAILS.",
                "PRODUCT / LIVE CATALOGUE",
                "Product details, availability, sizes, and images come from the FSOCIETY API.",
            ),
            _ => (
                route.title(),
                "FSOCIETY / COLLECTION",
                "Discover the FSOCIETY collection.",
            ),
        };
        let is_pushed = crate::transitions::is_pushed_route(&route);
        self.ui
            .view(cx, ids!(header_brand_group))
            .set_visible(cx, !is_pushed);
        self.ui
            .widget(cx, ids!(header_back_button))
            .set_visible(cx, is_pushed);
        self.ui
            .widget(cx, ids!(header_title))
            .set_visible(cx, is_pushed);
        if is_pushed {
            let short_title = match &route {
                routes::Route::Product(_) => "Product",
                routes::Route::Checkout => "Bag",
                routes::Route::Wishlist => "Saved",
                routes::Route::Payment => "Checkout",
                routes::Route::OrderTrack => "Track order",
                routes::Route::Settings => "Settings",
                routes::Route::Privacy => "Privacy",
                routes::Route::Terms => "Terms",
                routes::Route::Concepts => "Concepts",
                routes::Route::TopicDetail(_) => "Topic",
                routes::Route::ConceptDetail(_) => "Concept",
                _ => route.title(),
            };
            self.set_label_if_changed(cx, ids!(header_title), short_title);
        }
        self.set_label_if_changed(cx, ids!(page_title), eyebrow);
        self.set_label_if_changed(cx, ids!(hero_title), title);
        self.hero_title_target = title.to_owned();
        self.set_label_if_changed(cx, ids!(account_greeting), time_of_day_greeting());
        self.ui
            .widget(cx, ids!(account_greeting))
            .set_visible(cx, self.persistent_state.settings.show_greeting);
        self.render_account_milestones(cx);
        self.set_label_if_changed(cx, ids!(hero_description), description);
        self.ui.view(cx, ids!(home_screen)).set_visible(
            cx,
            matches!(&route, routes::Route::Home | routes::Route::Shop),
        );
        let mascots_enabled = self.persistent_state.settings.mascots_enabled;
        self.ui
            .view(cx, ids!(home_mascot_screen))
            .set_visible(cx, matches!(&route, routes::Route::Home) && mascots_enabled);
        self.ui
            .view(cx, ids!(home_category_section))
            .set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui.view(cx, ids!(home_recent_section)).set_visible(
            cx,
            matches!(&route, routes::Route::Home)
                && self.persistent_state.settings.show_recently_viewed
                && !self.persistent_state.recently_viewed.is_empty(),
        );
        self.ui
            .view(cx, ids!(home_dress_edit))
            .set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui
            .view(cx, ids!(featured_product_showcase))
            .set_visible(cx, false);
        let featured_stage = self.ui.widget(cx, ids!(featured_spotlight_bg));
        crate::kicks_fx::set_editorial_stage_active(
            cx,
            &featured_stage,
            false,
            self.persistent_state.settings.reduced_motion,
        );
        let featured_badge = self.ui.widget(cx, ids!(featured_stock_badge));
        crate::kicks_fx::set_urgency_badge(
            cx,
            &featured_badge,
            0.0,
            false,
            self.persistent_state.settings.reduced_motion,
        );
        if !matches!(&route, routes::Route::Home) {
            self.deactivate_card_badges(cx, super::screens::catalogue::home_dress_card_paths());
        }
        if !matches!(&route, routes::Route::Product(_)) {
            self.deactivate_card_badges(
                cx,
                super::screens::catalogue::related_product_card_paths(),
            );
        }
        self.ui
            .widget(cx, ids!(shop_portal_retry_button))
            .set_visible(cx, is_shop_portal && self.catalogue_retry_page.is_some());
        if !is_shoes_portal {
            let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
            crate::list_portals::set_shoes_portal_state(
                cx,
                &portal,
                crate::list_portals::ShoesPortalState {
                    items: self.visible_shoes_items(),
                    filter_mode: self.shoes_filter_mode,
                    show_badges: self.persistent_state.settings.show_stock_badges,
                    mascots_enabled: self.persistent_state.settings.mascots_enabled,
                    reduced_motion: self.persistent_state.settings.reduced_motion,
                    route_active: false,
                    loading: self.shoes_loading,
                    has_error: self.shoes_error.is_some(),
                    has_raw_items: !self.shoes_items.is_empty(),
                    status_text: String::new(),
                    mascot_status_text: self.kicks_mascot_status_text.clone(),
                },
            );
        }
        let is_product = matches!(&route, routes::Route::Product(_));
        self.ui
            .view(cx, ids!(product_screen))
            .set_visible(cx, is_product);
        self.ensure_motion_values();
        if is_product {
            self.ui
                .view(cx, ids!(product_sticky_buy_bar))
                .set_visible(cx, true);
            self.apply_buy_bar_visual(cx, 1.0);
            if self.motion.retarget(super::MOTION_BUY_BAR_PROGRESS, 1.0) {
                self.request_motion_frame(cx);
            }
        } else {
            self.ui
                .view(cx, ids!(product_sticky_buy_bar))
                .set_visible(cx, false);
            self.motion
                .set_immediate(super::MOTION_BUY_BAR_PROGRESS, 0.0);
            self.apply_buy_bar_visual(cx, 0.0);
        }
        self.ui
            .view(cx, ids!(payment_screen))
            .set_visible(cx, matches!(&route, routes::Route::Payment));
        self.ui
            .view(cx, ids!(order_track_screen))
            .set_visible(cx, matches!(&route, routes::Route::OrderTrack));
        self.ui.view(cx, ids!(account_screen)).set_visible(
            cx,
            matches!(
                &route,
                routes::Route::Account
                    | routes::Route::SignIn
                    | routes::Route::SignUp
                    | routes::Route::AccountSetup
            ),
        );
        self.ui
            .view(cx, ids!(settings_screen))
            .set_visible(cx, matches!(&route, routes::Route::Settings));
        self.ui.view(cx, ids!(legal_screen)).set_visible(
            cx,
            matches!(&route, routes::Route::Privacy | routes::Route::Terms),
        );
        self.ui
            .view(cx, ids!(account_auth_panel))
            .set_visible(cx, self.account_user.is_none());
        self.ui
            .view(cx, ids!(account_signed_in_panel))
            .set_visible(cx, self.account_user.is_some());
        self.ui
            .widget(cx, ids!(account_display_name_input))
            .set_visible(cx, self.account_mode_signup && self.account_user.is_none());
        self.ui
            .widget(cx, ids!(account_forgot_password_button))
            .set_visible(cx, !self.account_mode_signup && self.account_user.is_none());
        self.ui.label(cx, ids!(account_auth_title)).set_text(
            cx,
            if self.account_mode_signup {
                "Join FSOCIETY"
            } else {
                "Welcome back"
            },
        );
        self.ui.button(cx, ids!(account_submit_button)).set_text(
            cx,
            if self.account_mode_signup {
                "CREATE ACCOUNT"
            } else {
                "SIGN IN"
            },
        );
        self.ui.button(cx, ids!(account_mode_button)).set_text(
            cx,
            if self.account_mode_signup {
                "I HAVE AN ACCOUNT"
            } else {
                "CREATE ACCOUNT"
            },
        );
        let show_reality_concept_detail = matches!(&route, routes::Route::ConceptDetail(_));
        self.ui
            .view(cx, ids!(reality_screen))
            .set_visible(cx, show_reality_concept_detail);
        self.ui
            .view(cx, ids!(reality_concept_detail))
            .set_visible(cx, show_reality_concept_detail);
        if !is_reality_topics_portal {
            let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
            crate::list_portals::set_reality_topics_state(
                cx,
                &portal,
                self.reality_topics.clone(),
                String::new(),
                self.reality_mascot_status_text.clone(),
                self.persistent_state.settings.mascots_enabled,
                self.persistent_state.settings.reduced_motion,
                false,
            );
        }
        let scroll_position = self
            .scroll_positions
            .get(&route)
            .copied()
            .unwrap_or_default();
        self.ui
            .widget(cx, ids!(catalogue_content))
            .set_scroll_pos(cx, scroll_position);
        self.product_cop_until = None;
        self.hero_decrypt_started = None;
        let should_decrypt = !self.hero_decrypt_played
            && !self.persistent_state.settings.reduced_motion
            && matches!(&route, routes::Route::Home);
        self.hero_decrypt_pending = should_decrypt;
        if should_decrypt {
            self.hero_decrypt_played = true;
            self.ui.label(cx, ids!(hero_title)).set_text(
                cx,
                &super::decrypt_hero_text(&self.hero_title_target, 0.0, 0),
            );
            self.next_frame = cx.new_next_frame();
        } else if !self.motion.is_idle() {
            self.next_frame = cx.new_next_frame();
        } else {
            self.next_frame = NextFrame::default();
        }
        let reduced_motion = self.persistent_state.settings.reduced_motion;
        let hero_mascot = self.ui.widget(cx, ids!(hero_mascot_image));
        crate::mascot::set_active_with_motion(
            cx,
            &hero_mascot,
            mascots_enabled && matches!(&route, routes::Route::Home),
            reduced_motion,
        );
        let home_stage = self.ui.widget(cx, ids!(home_editorial_stage));
        crate::kicks_fx::set_editorial_stage_active(
            cx,
            &home_stage,
            mascots_enabled && matches!(&route, routes::Route::Home),
            reduced_motion,
        );
        if !matches!(&route, routes::Route::Checkout) {
            let bag_bar = self.ui.widget(cx, ids!(bag_readiness_bar));
            crate::kicks_fx::set_vault_progress(cx, &bag_bar, 0.0, false, reduced_motion);
        }
        if !matches!(
            &route,
            routes::Route::Account
                | routes::Route::SignIn
                | routes::Route::SignUp
                | routes::Route::AccountSetup
        ) {
            let milestone_bar = self.ui.widget(cx, ids!(account_milestone_progress));
            crate::kicks_fx::set_vault_progress(cx, &milestone_bar, 0.0, false, reduced_motion);
        }
        if !matches!(&route, routes::Route::Product(_)) {
            let product_stage = self.ui.widget(cx, ids!(product_stage_bg));
            crate::kicks_fx::set_product_stage_state(
                cx,
                &product_stage,
                false,
                false,
                0,
                1,
                reduced_motion,
            );
        }
        self.route = Some(route.clone());
        self.render_account_milestones(cx);
        let active_tab = self.navigation.active_tab();
        let tab_idx = crate::dock::tab_to_index(active_tab) as f32;
        self.ensure_motion_values();
        if self.motion.retarget(super::MOTION_DOCK_PILL, tab_idx) {
            self.request_motion_frame(cx);
        }
        let dock_widget = self.ui.widget(cx, ids!(floating_navbar_bar));
        let anim_pos = self
            .motion
            .value(super::MOTION_DOCK_PILL)
            .unwrap_or(tab_idx);
        crate::dock::sync_dock_state(cx, &dock_widget, anim_pos, tab_idx, 0, 1.0);
        let fireflies_enabled = self.persistent_state.settings.ambient_fireflies
            && !self.persistent_state.settings.reduced_motion
            && matches!(&route, routes::Route::Home | routes::Route::Shop);
        self.ui
            .view(cx, ids!(home_firefly_container))
            .set_visible(cx, fireflies_enabled);
        let fireflies = self.ui.widget(cx, ids!(firefly_field));
        crate::ui::set_fireflies_active(cx, &fireflies, fireflies_enabled);
        let home_skeleton_visible =
            matches!(&route, routes::Route::Home) && !self.home_dress_loaded;
        self.ui
            .view(cx, ids!(home_dress_loading_skeleton))
            .set_visible(cx, home_skeleton_visible);
        for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, home_skeleton_visible);
        }
        let shop_skeleton_visible = matches!(&route, routes::Route::Shop)
            && self.catalogue_items.is_empty()
            && self.catalogue_loading_page.is_some();
        self.ui
            .view(cx, ids!(shop_portal_loading_skeleton))
            .set_visible(cx, shop_skeleton_visible);
        self.ui
            .widget(cx, ids!(shop_grid_portal))
            .set_visible(cx, !shop_skeleton_visible);
        for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
            let skeleton = self.ui.widget(cx, skeleton_id);
            crate::ui::set_fireflies_active(cx, &skeleton, shop_skeleton_visible);
        }

        match route {
            routes::Route::Home => {
                if let Some(worker) = self
                    .data
                    .as_ref()
                    .filter(|_| self.catalogue_categories.is_empty())
                {
                    let _ = worker.categories();
                }
                self.render_category_buttons(cx);
                if self.recently_viewed_dirty {
                    self.recently_viewed_dirty = false;
                }
                self.render_recently_viewed(cx);
                if self.home_category_loaded {
                    self.render_home_category_products(cx);
                } else {
                    self.render_home_category_products(cx);
                    self.request_home_category_products(cx);
                }
                if self.home_dress_loaded {
                    let featured_product = self
                        .featured_product
                        .clone()
                        .or_else(|| self.home_dress_items.first().cloned());
                    self.featured_slug = featured_product
                        .as_ref()
                        .map(|product| product.slug.clone());
                    self.render_featured_product(cx, featured_product.as_ref());
                    self.render_home_dress_products(cx);
                } else {
                    self.render_home_dress_products(cx);
                    self.request_home_dress_products(cx);
                }
            }
            routes::Route::Shop => {
                if let Some(worker) = self
                    .data
                    .as_ref()
                    .filter(|_| self.catalogue_categories.is_empty())
                {
                    let _ = worker.categories();
                }
                self.render_category_buttons(cx);
                if self.catalogue_items.is_empty() && self.catalogue_loading_page.is_none() {
                    self.request_catalogue_page(cx, 1);
                } else {
                    self.render_catalogue_products(cx);
                }
            }
            routes::Route::Shoes => {
                if self.shoes_items.is_empty() && !self.shoes_loading {
                    self.request_shoes_products(cx);
                }
                self.render_shoes(cx);
            }
            routes::Route::Reality | routes::Route::Topics => {
                self.active_concept_domain = None;
                if self.reality_topics.is_empty() {
                    let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
                    crate::list_portals::set_reality_topics_state(
                        cx,
                        &portal,
                        Vec::new(),
                        "Loading Reality topics…".to_owned(),
                        self.reality_mascot_status_text.clone(),
                        self.persistent_state.settings.mascots_enabled,
                        self.persistent_state.settings.reduced_motion,
                        true,
                    );
                    if let Some(worker) = self.data.as_ref() {
                        self.load_watchdog.reality_topics = Some(Cx::monotonic_now());
                        self.arm_load_watchdog();
                        if let Err(error) = worker.topics() {
                            self.load_watchdog.reality_topics = None;
                            crate::list_portals::set_reality_topics_state(
                                cx,
                                &portal,
                                Vec::new(),
                                error,
                                self.reality_mascot_status_text.clone(),
                                self.persistent_state.settings.mascots_enabled,
                                self.persistent_state.settings.reduced_motion,
                                true,
                            );
                        }
                    }
                } else {
                    self.sync_reality_topics_portal(cx);
                }
            }
            routes::Route::TopicDetail(slug) => {
                self.active_concept_domain = Some(slug.clone());
                self.render_concept_difficulty_chips(cx);
                let heading = self
                    .reality_topics
                    .iter()
                    .find(|topic| topic.slug == slug)
                    .map(|topic| topic.name.as_str())
                    .unwrap_or("TOPIC");
                self.ui
                    .label(cx, ids!(reality_topic_heading))
                    .set_text(cx, heading);
                self.request_concept_page(cx, 1);
            }
            routes::Route::Concepts => {
                self.active_concept_domain = None;
                self.render_concept_difficulty_chips(cx);
                self.ui
                    .label(cx, ids!(reality_topic_heading))
                    .set_text(cx, "ALL CONCEPTS");
                self.request_concept_page(cx, 1);
            }
            routes::Route::ConceptDetail(slug) => {
                self.ui
                    .label(cx, ids!(concept_detail_heading))
                    .set_text(cx, "LOADING CONCEPT…");
                self.ui
                    .label(cx, ids!(concept_detail_text))
                    .set_text(cx, "Loading the full explanation and sources…");
                if let Some(worker) = self.data.as_ref() {
                    if let Err(error) = worker.concept(slug) {
                        self.ui
                            .label(cx, ids!(concept_detail_text))
                            .set_text(cx, &format!("Concept unavailable: {error}"));
                    }
                }
            }
            routes::Route::Product(slug) => {
                if !self
                    .current_product
                    .as_ref()
                    .is_some_and(|product| product.slug == slug)
                {
                    self.pdp_last_pincode.clear();
                    self.notify_me_seq.invalidate();
                }
                if let Some(mut cached) = self.find_cached_product(&slug) {
                    cached.images.sort_by_key(|image| image.position);
                    self.selected_product_size = self.default_size_for_product(&cached);
                    self.record_recently_viewed(cx, &cached);
                    self.current_product = Some(cached);
                    self.product_image_index = 0;
                    self.product_quantity = 1;
                    self.product_fit_open = false;
                    self.product_auth_open = false;
                    self.ui
                        .label(cx, ids!(product_action_status))
                        .set_text(cx, "");
                    self.render_product(cx);
                    self.load_product_gallery(cx);
                    self.render_related_products(cx);
                } else {
                    self.current_product = None;
                    self.related_products.clear();
                    self.ui
                        .view(cx, ids!(related_products_section))
                        .set_visible(cx, false);
                    self.ui
                        .label(cx, ids!(product_image_indicator))
                        .set_text(cx, "");
                    self.selected_product_size = None;
                    self.product_image_index = 0;
                    self.product_quantity = 1;
                    self.product_fit_open = false;
                    self.product_auth_open = false;
                    self.ui
                        .label(cx, ids!(product_name_label))
                        .set_text(cx, "Loading piece…");
                    self.ui
                        .label(cx, ids!(product_action_status))
                        .set_text(cx, "Loading live product details…");
                    self.ui
                        .view(cx, ids!(product_image_frame))
                        .set_visible(cx, false);
                    self.ui
                        .widget(cx, ids!(product_add_to_bag_button))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_save_button))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_share_button))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_quantity_minus))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_quantity_plus))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_size_heading))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_size_row))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_thumb_frame_0))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_thumb_frame_1))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_thumb_frame_2))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_thumb_frame_3))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_fit_panel))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_auth_panel))
                        .set_visible(cx, false);
                }
                if let Some(worker) = self.data.as_ref() {
                    if self.current_product.is_none() {
                        self.load_watchdog.product = Some(Cx::monotonic_now());
                        self.arm_load_watchdog();
                    }
                    if let Err(error) = worker.product(slug) {
                        self.load_watchdog.product = None;
                        if self.current_product.is_none() {
                            self.ui
                                .label(cx, ids!(product_action_status))
                                .set_text(cx, &error);
                        }
                    }
                }
            }
            routes::Route::Checkout => self.render_bag(cx),
            routes::Route::Wishlist => self.render_wishlist(cx),
            routes::Route::Settings => {
                self.ui.label(cx, ids!(settings_status)).set_text(cx, "");
                self.render_settings(cx);
            }
            routes::Route::Privacy | routes::Route::Terms => self.render_legal(cx, &route),
            routes::Route::Payment => {
                self.prefill_checkout_form(cx);
                self.maybe_check_checkout_pincode(cx);
                self.render_payment(cx);
            }
            routes::Route::OrderTrack => self.render_order_track(cx),
            _ => {}
        }
    }

    pub(in crate::app) fn render_account_milestones(&mut self, cx: &mut Cx) {
        let show = self.persistent_state.settings.show_style_milestones;
        let reduced_motion = self.persistent_state.settings.reduced_motion;
        self.ui
            .view(cx, ids!(account_milestone_card))
            .set_visible(cx, show);
        let tier_badge = self.ui.widget(cx, ids!(account_tier_badge));
        let bar = self.ui.widget(cx, ids!(account_milestone_progress));
        if !show {
            crate::kicks_fx::set_urgency_badge(cx, &tier_badge, 0.0, false, reduced_motion);
            crate::kicks_fx::set_vault_progress(cx, &bar, 0.0, false, reduced_motion);
            return;
        }
        let (tier, explored, score, next_target) = self.persistent_state.style_milestone_tier();
        let saved = self.persistent_state.wishlist.items.len();
        let bag = self.persistent_state.cart.total_count() as usize;
        let (pill_label, tier_tone) = account_tier_badge_meta(tier);
        let title = format!("{tier} Tier · {score} pts");
        let detail = if tier == "Archivist" {
            "Top FSOCIETY collector status unlocked across devices.".to_owned()
        } else {
            let remaining = next_target.saturating_sub(score);
            format!("{remaining} pts to unlock next collector access tier")
        };
        self.ui
            .label(cx, ids!(account_tier_pill))
            .set_text(cx, pill_label);
        self.ui
            .label(cx, ids!(account_milestone_title))
            .set_text(cx, &title);
        self.ui
            .label(cx, ids!(account_stat_explored))
            .set_text(cx, &explored.to_string());
        self.ui
            .label(cx, ids!(account_stat_saved))
            .set_text(cx, &saved.to_string());
        self.ui
            .label(cx, ids!(account_stat_bag))
            .set_text(cx, &bag.to_string());
        self.ui
            .label(cx, ids!(account_milestone_detail))
            .set_text(cx, &detail);
        let progress = if tier == "Archivist" {
            1.0
        } else if next_target > 0 {
            (score as f32 / next_target as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let on_account = matches!(
            &self.route,
            Some(
                routes::Route::Account
                    | routes::Route::SignIn
                    | routes::Route::SignUp
                    | routes::Route::AccountSetup
            )
        );
        crate::kicks_fx::set_urgency_badge(cx, &tier_badge, tier_tone, on_account, reduced_motion);
        crate::kicks_fx::set_vault_progress(cx, &bar, progress, on_account, reduced_motion);
    }

    pub(in crate::app) fn find_cached_product(
        &self,
        slug_or_id: &str,
    ) -> Option<fsociety_api::Product> {
        self.current_product
            .iter()
            .chain(self.featured_product.iter())
            .chain(self.home_category_items.iter())
            .chain(self.home_dress_items.iter())
            .chain(self.shoes_items.iter())
            .chain(self.catalogue_items.iter())
            .chain(self.related_products.iter())
            .find(|product| product.slug == slug_or_id || product.id == slug_or_id)
            .cloned()
    }
}

fn account_tier_badge_meta(tier: &str) -> (&'static str, f32) {
    match tier {
        "Archivist" => ("TIER 04 // ARCHIVE", 3.0),
        "Insider" => ("TIER 03 // INSIDER", 3.0),
        "Curator" => ("TIER 02 // CURATOR", 1.0),
        _ => ("TIER 01 // LOOK", 0.0),
    }
}

fn time_of_day_greeting() -> &'static str {
    match chrono::Local::now().hour() {
        5..=11 => "Good morning. The day is yours.",
        12..=16 => "Good afternoon. Take your time.",
        17..=21 => "Good evening. Make it count.",
        _ => "Still up? Find something worth the night.",
    }
}

#[cfg(test)]
mod tests {
    use super::account_tier_badge_meta;

    #[test]
    fn collector_tier_badge_meta_maps_all_tiers() {
        assert_eq!(
            account_tier_badge_meta("First Look"),
            ("TIER 01 // LOOK", 0.0)
        );
        assert_eq!(
            account_tier_badge_meta("Curator"),
            ("TIER 02 // CURATOR", 1.0)
        );
        assert_eq!(
            account_tier_badge_meta("Insider"),
            ("TIER 03 // INSIDER", 3.0)
        );
        assert_eq!(
            account_tier_badge_meta("Archivist"),
            ("TIER 04 // ARCHIVE", 3.0)
        );
    }
}
