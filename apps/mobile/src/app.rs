use self::formatting::format_concept_detail;
use crate::{data, images, routes};
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};

mod formatting;
mod nav;
mod screens;

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    route: Option<routes::Route>,
    #[rust]
    navigation: routes::NavigationState,
    #[rust]
    scroll_positions: HashMap<routes::Route, Vec2d>,
    #[rust]
    data: Option<data::DataWorker>,
    #[rust]
    image_loader: Option<images::ImageLoader>,
    #[rust]
    image_events: Option<mpsc::Receiver<images::ImageResult>>,
    #[rust]
    image_targets: HashMap<Vec<LiveId>, String>,
    #[rust]
    persistent_state: fsociety_store::PersistentState,
    #[rust]
    persistent_state_path: Option<PathBuf>,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    boop_count: u32,
    #[rust]
    reality_boop_count: u32,
    #[rust]
    hero_boop_started: Option<f64>,
    #[rust]
    hero_boop_pending: bool,
    #[rust]
    hero_title_target: String,
    #[rust]
    hero_decrypt_started: Option<f64>,
    #[rust]
    hero_decrypt_pending: bool,
    #[rust]
    reality_boop_started: Option<f64>,
    #[rust]
    reality_boop_pending: bool,
    #[rust]
    featured_slug: Option<String>,
    #[rust]
    home_dress_items: Vec<fsociety_api::Product>,
    #[rust]
    home_dress_loaded: bool,
    #[rust]
    catalogue_page: u32,
    #[rust]
    catalogue_loading_page: Option<u32>,
    #[rust]
    catalogue_retry_page: Option<u32>,
    #[rust]
    catalogue_total: u64,
    #[rust]
    catalogue_products: Vec<String>,
    #[rust]
    catalogue_items: Vec<fsociety_api::Product>,
    #[rust]
    catalogue_categories: Vec<fsociety_api::Category>,
    #[rust]
    selected_category: Option<String>,
    #[rust]
    reality_topics: Vec<fsociety_api::Domain>,
    #[rust]
    reality_topic_page: u32,
    #[rust]
    reality_concepts: Vec<fsociety_api::ConceptSummary>,
    #[rust]
    reality_concept_page: u32,
    #[rust]
    reality_concept_total: u64,
    #[rust]
    active_concept_domain: Option<String>,
    #[rust]
    current_product: Option<fsociety_api::Product>,
    #[rust]
    related_products: Vec<fsociety_api::Product>,
    #[rust]
    selected_product_size: Option<fsociety_api::ProductSize>,
    #[rust]
    product_image_index: usize,
    #[rust]
    product_quantity: u32,
    #[rust]
    account_user: Option<fsociety_api::User>,
    #[rust]
    account_mode_signup: bool,
    #[rust]
    wordmark_taps: u8,
    #[rust]
    wordmark_egg_active: bool,
}

impl App {
    fn persist_state(&self) {
        if let Some(path) = self.persistent_state_path.as_ref() {
            if let Err(error) = fsociety_store::save_json(path, &self.persistent_state) {
                eprintln!("Could not save local storefront state: {error}");
            }
        }
    }

    fn queue_image(&mut self, cx: &mut Cx, image_id: &[LiveId], url: &str) {
        self.image_targets.insert(image_id.to_vec(), url.to_owned());
        if self
            .image_loader
            .as_ref()
            .is_some_and(|loader| loader.load(url.to_owned()).is_err())
        {
            self.ui
                .label(cx, ids!(product_status))
                .set_text(cx, "Product images are temporarily unavailable.");
        }
    }

    fn drain_image_events(&mut self, cx: &mut Cx) {
        let mut results = Vec::new();
        if let Some(receiver) = self.image_events.as_ref() {
            while let Ok(result) = receiver.try_recv() {
                results.push(result);
            }
        }
        for result in results {
            match result.bytes {
                Ok(bytes) => {
                    let targets: Vec<_> = self
                        .image_targets
                        .iter()
                        .filter_map(|(image_id, url)| {
                            (url == &result.url).then_some(image_id.clone())
                        })
                        .collect();
                    for image_id in targets {
                        let _ = self.ui.image(cx, &image_id).load_image_from_data_async(
                            cx,
                            Path::new(&result.url),
                            Arc::clone(&bytes),
                        );
                    }
                }
                Err(_) => {
                    self.ui.label(cx, ids!(product_status)).set_text(
                        cx,
                        "A product image could not load. Check your connection and retry.",
                    );
                    self.ui.label(cx, ids!(product_action_status)).set_text(
                        cx,
                        "This image could not load. Check your connection and try again.",
                    );
                }
            }
        }
    }

    fn drain_api_events(&mut self, cx: &mut Cx) {
        let mut events = Vec::new();
        if let Some(worker) = self.data.as_ref() {
            while let Ok(event) = worker.events.try_recv() {
                events.push(event);
            }
        }
        for event in events {
            match event {
                data::DataEvent::Products {
                    filters,
                    result: Ok(response),
                } if self.is_home_dress_request(&filters) => {
                    self.home_dress_items = response.items;
                    self.home_dress_loaded = true;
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
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_home_dress_request(&filters) => {
                    self.home_dress_loaded = true;
                    self.ui
                        .label(cx, ids!(home_dress_status))
                        .set_text(cx, &format!("Dress edit unavailable: {error}"));
                    self.ui
                        .view(cx, ids!(home_dress_loading_skeleton))
                        .set_visible(cx, false);
                    for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
                        let skeleton = self.ui.widget(cx, skeleton_id);
                        crate::ui::set_fireflies_active(cx, &skeleton, false);
                    }
                }
                data::DataEvent::Products {
                    filters,
                    result: Ok(response),
                } if self.is_current_catalogue_request(&filters) => {
                    self.catalogue_loading_page = None;
                    self.catalogue_retry_page = None;
                    self.ui
                        .widget(cx, ids!(catalogue_retry_button))
                        .set_visible(cx, false);
                    self.catalogue_page = response.page.max(1);
                    self.catalogue_total = response.total;
                    for product in response.items {
                        if self.catalogue_items.len()
                            >= crate::app::screens::catalogue::CATALOGUE_CAPACITY
                        {
                            break;
                        }
                        if self
                            .catalogue_items
                            .iter()
                            .any(|loaded| loaded.id == product.id)
                        {
                            continue;
                        }
                        self.catalogue_products.push(product.slug.clone());
                        self.catalogue_items.push(product);
                    }
                    self.render_catalogue_products(cx);
                    let loaded = self.catalogue_items.len();
                    let total = self.catalogue_total as usize;
                    let status = if loaded == 0 {
                        if self.selected_category.is_some() {
                            "No products match this category. Choose ALL or another category."
                                .to_owned()
                        } else {
                            "No products are available in the live catalogue right now.".to_owned()
                        }
                    } else if loaded >= total {
                        format!("Showing all {loaded} pieces from the live catalogue.")
                    } else if loaded >= crate::app::screens::catalogue::CATALOGUE_CAPACITY {
                        format!(
                            "Showing {loaded} of {total} pieces. The catalogue limit has been reached."
                        )
                    } else {
                        format!("Showing {loaded} of {total} pieces · scroll to keep exploring")
                    };
                    self.ui
                        .label(cx, ids!(product_status))
                        .set_text(cx, &status);
                    self.ui.label(cx, ids!(catalogue_page_label)).set_text(
                        cx,
                        if loaded >= total {
                            "YOU'RE ALL CAUGHT UP"
                        } else {
                            "MORE PIECES LOAD AS YOU SCROLL"
                        },
                    );
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_current_catalogue_request(&filters) => {
                    self.catalogue_loading_page = None;
                    self.ui
                        .view(cx, ids!(shop_loading_skeleton))
                        .set_visible(cx, false);
                    for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
                        let skeleton = self.ui.widget(cx, skeleton_id);
                        crate::ui::set_fireflies_active(cx, &skeleton, false);
                    }
                    self.catalogue_retry_page = Some(filters.page.unwrap_or(1));
                    self.ui
                        .widget(cx, ids!(catalogue_retry_button))
                        .set_visible(cx, matches!(&self.route, Some(routes::Route::Shop)));
                    let status = if self.catalogue_items.is_empty() {
                        format!("Catalogue unavailable: {error}")
                    } else {
                        format!("Could not load more products: {error}. Scroll to retry.")
                    };
                    self.ui
                        .label(cx, ids!(product_status))
                        .set_text(cx, &status);
                }
                data::DataEvent::Product {
                    slug,
                    result: Ok(mut product),
                } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) =>
                {
                    product.images.sort_by_key(|image| image.position);
                    self.selected_product_size = None;
                    self.current_product = Some(product);
                    self.product_image_index = 0;
                    self.product_quantity = 1;
                    self.ui
                        .label(cx, ids!(product_action_status))
                        .set_text(cx, "");
                    self.render_product(cx);
                    self.load_product_gallery(cx);
                    self.render_related_products(cx);
                }
                data::DataEvent::Product {
                    slug,
                    result: Err(error),
                } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) =>
                {
                    self.current_product = None;
                    self.related_products.clear();
                    self.ui
                        .view(cx, ids!(related_products_section))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(product_image_frame))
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
                        .label(cx, ids!(product_name_label))
                        .set_text(cx, "Product unavailable");
                    self.ui
                        .label(cx, ids!(product_action_status))
                        .set_text(cx, &format!("This piece could not be loaded: {error}"));
                    self.ui
                        .widget(cx, ids!(product_add_to_bag_button))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_save_button))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(product_share_button))
                        .set_disabled(cx, true);
                }
                data::DataEvent::Categories(Ok(categories)) => {
                    self.catalogue_categories = categories;
                    self.render_category_buttons(cx);
                }
                data::DataEvent::Categories(Err(error)) => {
                    self.ui
                        .label(cx, ids!(product_status))
                        .set_text(cx, &format!("Category filters unavailable: {error}"));
                }
                data::DataEvent::Topics(Ok(topics)) => {
                    self.reality_topics = topics;
                    self.reality_topic_page = 1;
                    self.ui.label(cx, ids!(reality_status)).set_text(
                        cx,
                        if self.reality_topics.is_empty() {
                            "No Reality topics are available right now."
                        } else {
                            "Choose a topic to explore its concepts."
                        },
                    );
                    self.render_topic_page(cx);
                }
                data::DataEvent::Topics(Err(error)) => self
                    .ui
                    .label(cx, ids!(reality_status))
                    .set_text(cx, &format!("Reality topics unavailable: {error}")),
                data::DataEvent::Concepts {
                    filters,
                    result: Ok(response),
                } if self.is_current_concepts_request(&filters) => {
                    self.reality_concepts = response.items;
                    self.reality_concept_page = response.page.max(1);
                    self.reality_concept_total = response.total;
                    self.render_concept_buttons(cx);
                }
                data::DataEvent::Concepts {
                    filters,
                    result: Err(error),
                } if self.is_current_concepts_request(&filters) => {
                    self.ui
                        .label(cx, ids!(concept_status))
                        .set_text(cx, &format!("Concepts unavailable: {error}"));
                }
                data::DataEvent::Concept {
                    slug,
                    result: Ok(concept),
                } if matches!(&self.route, Some(routes::Route::ConceptDetail(current)) if current == &slug) =>
                {
                    self.ui
                        .label(cx, ids!(concept_detail_heading))
                        .set_text(cx, &concept.title);
                    self.ui
                        .label(cx, ids!(concept_detail_text))
                        .set_text(cx, &format_concept_detail(&concept));
                }
                data::DataEvent::Concept {
                    slug,
                    result: Err(error),
                } if matches!(&self.route, Some(routes::Route::ConceptDetail(current)) if current == &slug) =>
                {
                    self.ui
                        .label(cx, ids!(concept_detail_text))
                        .set_text(cx, &format!("Concept unavailable: {error}"));
                }
                data::DataEvent::SignedIn(Ok(user)) | data::DataEvent::SignedUp(Ok(user)) => {
                    self.account_user = Some(user.clone());
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(account_signed_in_panel))
                        .set_visible(cx, true);
                    self.ui.label(cx, ids!(account_signed_in_label)).set_text(
                        cx,
                        &format!(
                            "Signed in as {}",
                            user.display_name.as_deref().unwrap_or(&user.email)
                        ),
                    );
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, "Signed in. Loading your saved shipping details…");
                    if let Some(worker) = self.data.as_ref() {
                        let _ = worker.profile();
                    }
                }
                data::DataEvent::SignedIn(Err(error)) | data::DataEvent::SignedUp(Err(error)) => {
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, true);
                    self.ui
                        .label(cx, ids!(account_auth_status))
                        .set_text(cx, &error);
                }
                data::DataEvent::Account(Ok(user)) => {
                    self.account_user = Some(user.clone());
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(account_signed_in_panel))
                        .set_visible(cx, true);
                    self.ui.label(cx, ids!(account_signed_in_label)).set_text(
                        cx,
                        &format!(
                            "Signed in as {}",
                            user.display_name.as_deref().unwrap_or(&user.email)
                        ),
                    );
                    if let Some(worker) = self.data.as_ref() {
                        let _ = worker.profile();
                    }
                }
                data::DataEvent::Account(Err(error)) => {
                    self.account_user = None;
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, true);
                    self.ui
                        .view(cx, ids!(account_signed_in_panel))
                        .set_visible(cx, false);
                    self.ui.label(cx, ids!(account_auth_status)).set_text(
                        cx,
                        if error.to_lowercase().contains("session")
                            || error.to_lowercase().contains("token")
                        {
                            "Sign in with your FSOCIETY website account to load your profile."
                        } else {
                            &error
                        },
                    );
                }
                data::DataEvent::Profile(Ok(profile)) => {
                    self.ui
                        .text_input(cx, ids!(account_phone_input))
                        .set_text(cx, &profile.phone_number);
                    self.ui
                        .text_input(cx, ids!(account_address_1_input))
                        .set_text(cx, &profile.address_line_1);
                    self.ui
                        .text_input(cx, ids!(account_address_2_input))
                        .set_text(cx, profile.address_line_2.as_deref().unwrap_or(""));
                    self.ui
                        .text_input(cx, ids!(account_city_input))
                        .set_text(cx, &profile.city);
                    self.ui
                        .text_input(cx, ids!(account_region_input))
                        .set_text(cx, &profile.state_or_region);
                    self.ui
                        .text_input(cx, ids!(account_postal_input))
                        .set_text(cx, &profile.postal_code);
                    self.ui
                        .text_input(cx, ids!(account_country_input))
                        .set_text(cx, &profile.country);
                    self.ui.label(cx, ids!(account_profile_status)).set_text(
                        cx,
                        "Your shipping details are synced to your FSOCIETY account.",
                    );
                }
                data::DataEvent::Profile(Err(error)) => self
                    .ui
                    .label(cx, ids!(account_profile_status))
                    .set_text(cx, &format!("Address not loaded: {error}")),
                data::DataEvent::ProfileSaved(Ok(_)) => self
                    .ui
                    .label(cx, ids!(account_profile_status))
                    .set_text(cx, "Address saved to your FSOCIETY account."),
                data::DataEvent::ProfileSaved(Err(error)) => self
                    .ui
                    .label(cx, ids!(account_profile_status))
                    .set_text(cx, &format!("Address could not be saved: {error}")),
                data::DataEvent::SignedOut(Ok(())) => {
                    self.account_user = None;
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, true);
                    self.ui
                        .view(cx, ids!(account_signed_in_panel))
                        .set_visible(cx, false);
                    self.ui
                        .label(cx, ids!(account_auth_status))
                        .set_text(cx, "You are signed out.");
                }
                data::DataEvent::SignedOut(Err(error)) => self
                    .ui
                    .label(cx, ids!(account_profile_status))
                    .set_text(cx, &format!("Could not sign out: {error}")),
                data::DataEvent::WorkerError(error) => match self.route.as_ref() {
                    Some(routes::Route::Home | routes::Route::Shop) => {
                        self.ui.label(cx, ids!(product_status)).set_text(cx, &error)
                    }
                    Some(routes::Route::Reality | routes::Route::Topics) => {
                        self.ui.label(cx, ids!(reality_status)).set_text(cx, &error)
                    }
                    Some(routes::Route::TopicDetail(_) | routes::Route::Concepts) => {
                        self.ui.label(cx, ids!(concept_status)).set_text(cx, &error)
                    }
                    Some(routes::Route::Product(_)) => self
                        .ui
                        .label(cx, ids!(product_action_status))
                        .set_text(cx, &error),
                    Some(routes::Route::ConceptDetail(_)) => self
                        .ui
                        .label(cx, ids!(concept_detail_text))
                        .set_text(cx, &error),
                    _ => {}
                },
                data::DataEvent::Products { .. }
                | data::DataEvent::Product { .. }
                | data::DataEvent::Concepts { .. }
                | data::DataEvent::Concept { .. } => {}
                _ => {}
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::ui::register_script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if let Event::BackPressed { handled } = event {
            if !handled.get() && self.navigate_back(cx) {
                handled.set(true);
            }
        }
        if let Some(route) = self.catalogue_image_tap(cx, event) {
            self.navigate_to(cx, route);
        }
        if let Some(index) = self.product_thumbnail_tap(cx, event) {
            self.product_image_index = index;
            self.load_product_gallery(cx);
        }
        if let Some(index) = self.product_gallery_swipe(cx, event) {
            self.product_image_index = index;
            self.load_product_gallery(cx);
        }
        if let Hit::FingerUp(up) = event.hits(cx, self.ui.widget(cx, ids!(app_wordmark)).area()) {
            let dx = up.abs.x - up.abs_start.x;
            let dy = up.abs.y - up.abs_start.y;
            if up.is_over && !up.cancelled && dx * dx + dy * dy < 144.0 {
                if self.wordmark_egg_active {
                    self.wordmark_egg_active = false;
                    self.wordmark_taps = 0;
                    self.ui
                        .label(cx, ids!(app_wordmark))
                        .set_text(cx, "FSOCIETY");
                } else {
                    self.wordmark_taps = self.wordmark_taps.saturating_add(1);
                    if self.wordmark_taps >= 5 {
                        self.wordmark_egg_active = true;
                        self.wordmark_taps = 0;
                        self.ui
                            .label(cx, ids!(app_wordmark))
                            .set_text(cx, "WE ARE MANY");
                    }
                }
            }
        }
        if let Some(next) = self.next_frame.is_event(event) {
            let home_visible =
                matches!(&self.route, Some(routes::Route::Home | routes::Route::Shop));
            let reality_visible = matches!(
                &self.route,
                Some(routes::Route::Reality | routes::Route::Topics)
            );
            let mut animation_active = false;

            if home_visible {
                if self.hero_decrypt_pending {
                    self.hero_decrypt_started = Some(next.time);
                    self.hero_decrypt_pending = false;
                }
                if let Some(started) = self.hero_decrypt_started {
                    let elapsed = (next.time - started).max(0.0);
                    let progress = (elapsed / 0.72).clamp(0.0, 1.0) as f32;
                    let frame = (elapsed * 24.0).floor() as u32;
                    self.ui.label(cx, ids!(hero_title)).set_text(
                        cx,
                        &decrypt_hero_text(&self.hero_title_target, progress, frame),
                    );
                    if elapsed < 0.72 {
                        animation_active = true;
                    } else {
                        self.hero_decrypt_started = None;
                        self.ui
                            .label(cx, ids!(hero_title))
                            .set_text(cx, &self.hero_title_target);
                    }
                }
                if self.hero_boop_pending {
                    self.ui
                        .label(cx, ids!(hero_boop_hearts))
                        .set_text(cx, "♥   ✦   ♥");
                    self.ui
                        .widget(cx, ids!(hero_boop_hearts))
                        .set_visible(cx, true);
                    self.hero_boop_started = Some(next.time);
                    self.hero_boop_pending = false;
                }
                if let Some(started) = self.hero_boop_started {
                    let angle = mascot_angle(next.time, Some(started));
                    self.ui.image(cx, ids!(hero_mascot_image)).set_uniform(
                        cx,
                        live_id!(rotation),
                        &[angle],
                    );
                    if next.time - started < 0.48 {
                        animation_active = true;
                    } else {
                        self.hero_boop_started = None;
                        self.ui
                            .widget(cx, ids!(hero_boop_hearts))
                            .set_visible(cx, false);
                    }
                }
            } else {
                self.hero_boop_pending = false;
                self.hero_boop_started = None;
                self.hero_decrypt_pending = false;
                self.hero_decrypt_started = None;
            }

            if reality_visible {
                if self.reality_boop_pending {
                    self.ui
                        .label(cx, ids!(reality_boop_hearts))
                        .set_text(cx, "♥   ✦   ♥");
                    self.ui
                        .widget(cx, ids!(reality_boop_hearts))
                        .set_visible(cx, true);
                    self.reality_boop_started = Some(next.time);
                    self.reality_boop_pending = false;
                }
                if let Some(started) = self.reality_boop_started {
                    let angle = mascot_angle(next.time, Some(started));
                    self.ui.image(cx, ids!(reality_mascot_image)).set_uniform(
                        cx,
                        live_id!(rotation),
                        &[angle],
                    );
                    if next.time - started < 0.48 {
                        animation_active = true;
                    } else {
                        self.reality_boop_started = None;
                        self.ui
                            .widget(cx, ids!(reality_boop_hearts))
                            .set_visible(cx, false);
                    }
                }
            } else {
                self.reality_boop_pending = false;
                self.reality_boop_started = None;
            }

            self.next_frame = if animation_active {
                cx.new_next_frame()
            } else {
                NextFrame::default()
            };
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.maybe_load_more_products(cx);
    }
}

fn decrypt_hero_text(target: &str, progress: f32, frame: u32) -> String {
    const GLYPHS: &[u8] = b"FSOCIETY0123456789";
    let characters: Vec<char> = target.chars().collect();
    let reveal_count = ((characters.len() as f32) * progress.clamp(0.0, 1.0)).floor() as usize;
    characters
        .iter()
        .enumerate()
        .map(|(index, character)| {
            if index < reveal_count || !character.is_ascii_alphanumeric() {
                *character
            } else {
                GLYPHS[(index + frame as usize) % GLYPHS.len()] as char
            }
        })
        .collect()
}

fn mascot_angle(now: f64, boop_started: Option<f64>) -> f32 {
    if let Some(started) = boop_started {
        let elapsed = now - started;
        if (0.0..0.48).contains(&elapsed) {
            let progress = elapsed as f32 / 0.48;
            let envelope = fsociety_fx::ease_out_soft(1.0 - progress);
            return (elapsed as f32 * 22.0).sin() * 13.0 * envelope;
        }
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::formatting::{
        format_bag_subtotal, format_concept_detail, format_product_card, product_sizes_for_category,
    };
    use super::{decrypt_hero_text, mascot_angle};

    #[test]
    fn mascot_is_still_without_an_active_boop() {
        assert_eq!(mascot_angle(42.0, None), 0.0);
    }

    #[test]
    fn mascot_boop_returns_to_rest_after_480_milliseconds() {
        assert_ne!(mascot_angle(4.24, Some(4.0)), 0.0);
        assert_eq!(mascot_angle(4.48, Some(4.0)), 0.0);
    }

    #[test]
    fn hero_decrypt_reveals_the_final_title_and_preserves_spacing() {
        assert_eq!(decrypt_hero_text("HIT HARD.", 1.0, 12), "HIT HARD.");
        assert!(decrypt_hero_text("HIT HARD.", 0.0, 0).contains(' '));
    }

    #[test]
    fn catalogue_card_keeps_backend_name_price_category_and_description() {
        let card = format_product_card(
            "Midnight Dress",
            "INR",
            "12990.00",
            "Dresses",
            Some("A sharp evening silhouette."),
        );
        assert_eq!(
            card,
            "Midnight Dress\nINR 12990.00  ·  Dresses\nA sharp evening silhouette."
        );
    }

    #[test]
    fn catalogue_card_has_a_readable_fallback_for_missing_description() {
        assert!(
            format_product_card("Midnight Dress", "INR", "12990.00", "Dresses", None)
                .contains("Discover this piece")
        );
    }

    #[test]
    fn website_sizing_rule_uses_dress_apparel_and_footwear_categories() {
        use fsociety_api::ProductSize::{Xl, Xs, Xxl, L, M, S};

        assert_eq!(
            product_sizes_for_category("dress", "Dress"),
            &[Xs, S, M, L, Xl, Xxl]
        );
        assert_eq!(
            product_sizes_for_category("tops", "Shirt"),
            &[S, M, L, Xl, Xxl]
        );
        assert!(product_sizes_for_category("footwear", "Shoes").is_empty());
        assert!(product_sizes_for_category("sandals", "Sandals").is_empty());
    }

    #[test]
    fn bag_subtotal_uses_decimal_arithmetic_and_product_currency() {
        let item = fsociety_store::CartItem {
            id: "product-id:M".into(),
            product_id: "product-id".into(),
            name: "Dress".into(),
            price: "779.00".into(),
            currency: "INR".into(),
            image: None,
            quantity: 3,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: Some(fsociety_store::ProductSize::M),
        };
        assert_eq!(format_bag_subtotal(&[item]), "INR 2337.00");
    }

    #[test]
    fn reality_concept_detail_includes_sections_tags_and_evidence_context() {
        let concept = fsociety_api::Concept {
            id: "concept-id".into(),
            slug: "sleep-and-memory".into(),
            title: "Sleep and memory".into(),
            summary: "Sleep supports memory consolidation.".into(),
            domain: fsociety_api::Domain {
                id: "mind".into(),
                name: "Mind".into(),
                slug: "mind".into(),
                description: None,
            },
            difficulty: "beginner".into(),
            evidence_level: "strong".into(),
            estimated_reading_minutes: 5,
            status: "published".into(),
            sections: vec![fsociety_api::ContentSection {
                r#type: "explanation".into(),
                title: "What happens".into(),
                content: "Memories are stabilized during sleep.".into(),
            }],
            tags: vec!["memory".into()],
            sources: Vec::new(),
        };

        let detail = format_concept_detail(&concept);
        assert!(detail.contains("Mind · strong · about 5 min"));
        assert!(detail.contains("What happens\nMemories are stabilized during sleep."));
        assert!(detail.contains("Topics: memory"));
    }
}
