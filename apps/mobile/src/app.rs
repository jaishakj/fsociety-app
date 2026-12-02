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
    image_targets: HashMap<LiveId, String>,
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
    reality_boop_started: Option<f64>,
    #[rust]
    reality_boop_pending: bool,
    #[rust]
    featured_slug: Option<String>,
    #[rust]
    catalogue_page: u32,
    #[rust]
    catalogue_total: u64,
    #[rust]
    catalogue_products: Vec<String>,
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
    selected_product_size: Option<fsociety_api::ProductSize>,
    #[rust]
    product_image_index: usize,
    #[rust]
    product_quantity: u32,
}

impl App {
    fn persist_state(&self) {
        if let Some(path) = self.persistent_state_path.as_ref() {
            if let Err(error) = fsociety_store::save_json(path, &self.persistent_state) {
                eprintln!("Could not save local storefront state: {error}");
            }
        }
    }

    fn queue_image(&mut self, cx: &mut Cx, image_id: &[LiveId; 1], url: &str) {
        self.image_targets.insert(image_id[0], url.to_owned());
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
                        .filter_map(|(image_id, url)| (url == &result.url).then_some(*image_id))
                        .collect();
                    for image_id in targets {
                        let _ = self.ui.image(cx, &[image_id]).load_image_from_data_async(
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
                } if self.is_current_catalogue_request(&filters) => {
                    const PAGE_SIZE: usize = 4;
                    let count = response.items.len();
                    self.catalogue_page = response.page.max(1);
                    self.catalogue_total = response.total;
                    self.catalogue_products.clear();
                    self.ui.label(cx, ids!(catalogue_page_label)).set_text(
                        cx,
                        &format!(
                            "PAGE {} / {}",
                            response.page,
                            response.total.div_ceil(PAGE_SIZE as u64)
                        ),
                    );
                    let first_number = if count == 0 {
                        0
                    } else {
                        ((response.page.saturating_sub(1)) as usize * PAGE_SIZE) + 1
                    };
                    let last_number = first_number + count.saturating_sub(1);
                    let status = if count == 0 {
                        if self.selected_category.is_some() {
                            "No products match this category. Choose ALL or another category."
                                .to_owned()
                        } else {
                            "No products are available in the live catalogue right now.".to_owned()
                        }
                    } else {
                        format!(
                            "Showing {first_number}–{last_number} of {} products · live catalogue",
                            response.total
                        )
                    };
                    self.ui
                        .label(cx, ids!(product_status))
                        .set_text(cx, &status);
                    let pages = response.total.div_ceil(PAGE_SIZE as u64) as u32;
                    self.ui
                        .widget(cx, ids!(catalogue_previous))
                        .set_disabled(cx, response.page <= 1);
                    self.ui
                        .widget(cx, ids!(catalogue_next))
                        .set_disabled(cx, response.page >= pages);
                    self.ui
                        .label(cx, ids!(catalogue_page_label))
                        .set_text(cx, &format!("PAGE {} / {}", response.page, pages.max(1)));
                    self.featured_slug = response.items.first().map(|product| product.slug.clone());
                    self.ui
                        .view(cx, ids!(featured_product_showcase))
                        .set_visible(
                            cx,
                            count > 0 && matches!(&self.route, Some(routes::Route::Home)),
                        );
                    if let Some(image) = response.items.first().and_then(|product| {
                        product.images.iter().min_by_key(|image| image.position)
                    }) {
                        self.queue_image(cx, ids!(featured_product_image), &image.url);
                    }
                    self.ui
                        .view(cx, ids!(catalogue_row_1))
                        .set_visible(cx, count > 0);
                    self.ui
                        .view(cx, ids!(catalogue_row_2))
                        .set_visible(cx, count > 2);
                    self.ui
                        .view(cx, ids!(catalogue_card_0))
                        .set_visible(cx, count > 0);
                    self.ui
                        .view(cx, ids!(catalogue_card_1))
                        .set_visible(cx, count > 1);
                    self.ui
                        .view(cx, ids!(catalogue_card_2))
                        .set_visible(cx, count > 2);
                    self.ui
                        .view(cx, ids!(catalogue_card_3))
                        .set_visible(cx, count > 3);
                    for (index, product) in response.items.iter().take(PAGE_SIZE).enumerate() {
                        self.catalogue_products.push(product.slug.clone());
                        let name = product.name.as_str();
                        let meta = format!(
                            "{} {}  ·  {}\n{}",
                            product.currency,
                            product.price,
                            product.category.name,
                            if product.stock == 0 {
                                "SOLD OUT".to_owned()
                            } else {
                                format!("{} IN STOCK", product.stock)
                            }
                        );
                        match index {
                            0 => {
                                self.ui.label(cx, ids!(catalogue_name_0)).set_text(cx, name);
                                self.ui
                                    .label(cx, ids!(catalogue_meta_0))
                                    .set_text(cx, &meta);
                                if let Some(image) =
                                    product.images.iter().min_by_key(|image| image.position)
                                {
                                    self.queue_image(cx, ids!(catalogue_image_0), &image.url);
                                }
                            }
                            1 => {
                                self.ui.label(cx, ids!(catalogue_name_1)).set_text(cx, name);
                                self.ui
                                    .label(cx, ids!(catalogue_meta_1))
                                    .set_text(cx, &meta);
                                if let Some(image) =
                                    product.images.iter().min_by_key(|image| image.position)
                                {
                                    self.queue_image(cx, ids!(catalogue_image_1), &image.url);
                                }
                            }
                            2 => {
                                self.ui.label(cx, ids!(catalogue_name_2)).set_text(cx, name);
                                self.ui
                                    .label(cx, ids!(catalogue_meta_2))
                                    .set_text(cx, &meta);
                                if let Some(image) =
                                    product.images.iter().min_by_key(|image| image.position)
                                {
                                    self.queue_image(cx, ids!(catalogue_image_2), &image.url);
                                }
                            }
                            3 => {
                                self.ui.label(cx, ids!(catalogue_name_3)).set_text(cx, name);
                                self.ui
                                    .label(cx, ids!(catalogue_meta_3))
                                    .set_text(cx, &meta);
                                if let Some(image) =
                                    product.images.iter().min_by_key(|image| image.position)
                                {
                                    self.queue_image(cx, ids!(catalogue_image_3), &image.url);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_current_catalogue_request(&filters) => {
                    self.catalogue_products.clear();
                    self.ui
                        .view(cx, ids!(catalogue_row_1))
                        .set_visible(cx, false);
                    self.ui
                        .view(cx, ids!(catalogue_row_2))
                        .set_visible(cx, false);
                    self.ui
                        .label(cx, ids!(product_status))
                        .set_text(cx, &format!("Catalogue unavailable: {error}"));
                    self.ui
                        .view(cx, ids!(featured_product_showcase))
                        .set_visible(cx, false);
                    self.ui
                        .widget(cx, ids!(catalogue_previous))
                        .set_disabled(cx, true);
                    self.ui
                        .widget(cx, ids!(catalogue_next))
                        .set_disabled(cx, true);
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
                }
                data::DataEvent::Product {
                    slug,
                    result: Err(error),
                } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) =>
                {
                    self.current_product = None;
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
            if let Some(url) = self
                .current_product
                .as_ref()
                .and_then(|product| product.images.get(index))
                .map(|image| image.url.clone())
            {
                self.queue_image(cx, ids!(product_page_image), &url);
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
                if self.hero_boop_pending {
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
                    }
                }
            } else {
                self.hero_boop_pending = false;
                self.hero_boop_started = None;
            }

            if reality_visible {
                if self.reality_boop_pending {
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
    }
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
    use super::mascot_angle;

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
