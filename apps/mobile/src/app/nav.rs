//! Navigation state transitions for the native storefront.

use super::App;
use crate::ids;
use crate::routes;
use makepad_widgets::*;

impl App {
    pub(in crate::app) fn navigate_to(&mut self, cx: &mut Cx, route: routes::Route) {
        let route = self.navigation.push(route);
        if self.route.as_ref() != Some(&route) {
            self.set_route(cx, route);
        }
    }

    pub(in crate::app) fn navigate_back(&mut self, cx: &mut Cx) -> bool {
        if let Some(route) = self.navigation.back() {
            self.set_route(cx, route);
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
        let reselected = self.navigation.active_tab() == tab;
        let route = self.navigation.select_tab(tab);
        if reselected {
            self.scroll_positions
                .insert(route.clone(), Vec2d::default());
        }
        if self.route.as_ref() != Some(&route) {
            self.set_route(cx, route);
        } else {
            self.ui
                .widget(cx, ids!(catalogue_content))
                .set_scroll_pos(cx, Default::default());
        }
    }

    pub(in crate::app) fn set_route(&mut self, cx: &mut Cx, route: routes::Route) {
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
            routes::Route::Reality => (
                "KNOW WHAT'S REAL.",
                "REALITY / QUESTION EVERYTHING",
                "Explore the topics and ideas behind how people and the world work.",
            ),
            routes::Route::Account => (
                "YOUR FSOCIETY.",
                "ACCOUNT / YOUR SPACE",
                "Sign in to manage your profile and saved bag.",
            ),
            routes::Route::Checkout => (
                "YOUR BAG.",
                "CHECKOUT / MERCHANDISE QUOTE",
                "Review your items and request a current merchandise quote.",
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
        self.ui.label(cx, ids!(page_title)).set_text(cx, eyebrow);
        self.ui.label(cx, ids!(hero_title)).set_text(cx, title);
        self.ui
            .label(cx, ids!(hero_description))
            .set_text(cx, description);
        self.ui.view(cx, ids!(home_screen)).set_visible(
            cx,
            matches!(&route, routes::Route::Home | routes::Route::Shop),
        );
        self.ui
            .view(cx, ids!(home_mascot_screen))
            .set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui
            .view(cx, ids!(home_dress_edit))
            .set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui
            .view(cx, ids!(featured_product_showcase))
            .set_visible(cx, false);
        self.ui
            .widget(cx, ids!(product_status))
            .set_visible(cx, matches!(&route, routes::Route::Shop));
        self.ui
            .widget(cx, ids!(catalogue_retry_button))
            .set_visible(
                cx,
                matches!(&route, routes::Route::Shop) && self.catalogue_retry_page.is_some(),
            );
        self.ui
            .widget(cx, ids!(catalogue_page_label))
            .set_visible(cx, matches!(&route, routes::Route::Shop));
        for (row_index, row) in super::screens::catalogue::catalogue_row_paths()
            .iter()
            .enumerate()
        {
            self.ui.view(cx, row).set_visible(
                cx,
                matches!(&route, routes::Route::Shop) && row_index * 2 < self.catalogue_items.len(),
            );
        }
        self.ui
            .view(cx, ids!(category_filter_section))
            .set_visible(cx, matches!(&route, routes::Route::Shop));
        self.ui
            .view(cx, ids!(product_screen))
            .set_visible(cx, matches!(&route, routes::Route::Product(_)));
        self.ui
            .view(cx, ids!(checkout_screen))
            .set_visible(cx, matches!(&route, routes::Route::Checkout));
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
        let show_reality_landing = matches!(&route, routes::Route::Reality | routes::Route::Topics);
        let show_reality_concepts = matches!(
            &route,
            routes::Route::Concepts | routes::Route::TopicDetail(_)
        );
        let show_reality_concept_detail = matches!(&route, routes::Route::ConceptDetail(_));
        self.ui.view(cx, ids!(reality_screen)).set_visible(
            cx,
            show_reality_landing || show_reality_concepts || show_reality_concept_detail,
        );
        self.ui
            .view(cx, ids!(reality_landing))
            .set_visible(cx, show_reality_landing);
        self.ui
            .view(cx, ids!(reality_concept_list))
            .set_visible(cx, show_reality_concepts);
        self.ui
            .view(cx, ids!(reality_concept_detail))
            .set_visible(cx, show_reality_concept_detail);
        self.ui
            .view(cx, ids!(reality_mascot_art))
            .set_visible(cx, show_reality_landing);
        self.ui
            .widget(cx, ids!(reality_status))
            .set_visible(cx, show_reality_landing);
        self.ui
            .widget(cx, ids!(reality_mascot_status))
            .set_visible(cx, show_reality_landing);
        self.ui
            .widget(cx, ids!(reality_boop_button))
            .set_visible(cx, show_reality_landing);
        let scroll_position = self
            .scroll_positions
            .get(&route)
            .copied()
            .unwrap_or_default();
        self.ui
            .widget(cx, ids!(catalogue_content))
            .set_scroll_pos(cx, scroll_position);
        self.next_frame = NextFrame::default();
        self.hero_boop_pending = false;
        self.hero_boop_started = None;
        self.reality_boop_pending = false;
        self.reality_boop_started = None;
        self.ui
            .image(cx, ids!(hero_mascot_image))
            .set_uniform(cx, live_id!(rotation), &[0.0]);
        self.ui
            .image(cx, ids!(reality_mascot_image))
            .set_uniform(cx, live_id!(rotation), &[0.0]);
        self.route = Some(route.clone());
        let active_tab = self.navigation.active_tab();
        self.ui
            .button(cx, ids!(home_button))
            .set_open(cx, active_tab == routes::Tab::Home);
        self.ui
            .button(cx, ids!(shop_button))
            .set_open(cx, active_tab == routes::Tab::Shop);
        self.ui
            .button(cx, ids!(reality_button))
            .set_open(cx, active_tab == routes::Tab::Reality);
        self.ui
            .button(cx, ids!(account_button))
            .set_open(cx, active_tab == routes::Tab::Account);
        let fireflies = self.ui.widget(cx, ids!(firefly_field));
        crate::ui::set_fireflies_active(
            cx,
            &fireflies,
            matches!(&route, routes::Route::Home | routes::Route::Shop),
        );

        match route {
            routes::Route::Home => {
                self.render_category_buttons(cx);
                if self.home_dress_loaded {
                    self.featured_slug = self
                        .home_dress_items
                        .first()
                        .map(|product| product.slug.clone());
                    self.ui
                        .view(cx, ids!(featured_product_showcase))
                        .set_visible(cx, !self.home_dress_items.is_empty());
                    let featured_image = self.home_dress_items.first().and_then(|product| {
                        product
                            .images
                            .iter()
                            .min_by_key(|image| image.position)
                            .map(|image| image.url.clone())
                    });
                    if let Some(image_url) = featured_image {
                        self.queue_image(cx, ids!(featured_product_image), &image_url);
                    }
                    self.render_home_dress_products(cx);
                } else {
                    self.render_home_dress_products(cx);
                    self.request_home_dress_products(cx);
                }
            }
            routes::Route::Shop => {
                self.render_category_buttons(cx);
                if self.catalogue_items.is_empty() && self.catalogue_loading_page.is_none() {
                    self.request_catalogue_page(cx, 1);
                } else {
                    self.render_catalogue_products(cx);
                }
            }
            routes::Route::Reality | routes::Route::Topics => {
                self.active_concept_domain = None;
                if self.reality_topics.is_empty() {
                    self.ui
                        .label(cx, ids!(reality_status))
                        .set_text(cx, "Loading Reality topics…");
                    self.render_topic_page(cx);
                    if let Some(worker) = self.data.as_ref() {
                        if let Err(error) = worker.topics() {
                            self.ui.label(cx, ids!(reality_status)).set_text(cx, &error);
                        }
                    }
                } else {
                    self.render_topic_page(cx);
                }
            }
            routes::Route::TopicDetail(slug) => {
                self.active_concept_domain = Some(slug.clone());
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
                if let Some(worker) = self.data.as_ref() {
                    if let Err(error) = worker.product(slug) {
                        self.ui
                            .label(cx, ids!(product_action_status))
                            .set_text(cx, &error);
                    }
                }
            }
            routes::Route::Checkout => self.render_bag(cx),
            _ => {}
        }
    }
}
