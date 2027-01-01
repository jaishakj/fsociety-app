use self::formatting::format_concept_detail;
use crate::{data, images, routes};
use makepad_widgets::makepad_platform::{event::TouchState, makepad_live_id::LiveId};
use makepad_widgets::*;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};

pub(crate) mod formatting;
mod nav;
pub(crate) mod screens;

const MOUSE_POINTER_ID: u64 = u64::MAX;
pub(in crate::app) const MOTION_DOCK_PILL: fsociety_fx::MotionId = fsociety_fx::MotionId(1);
pub(in crate::app) const MOTION_BAG_BADGE: fsociety_fx::MotionId = fsociety_fx::MotionId(2);
pub(in crate::app) const MOTION_PRESS_SCALE: fsociety_fx::MotionId = fsociety_fx::MotionId(3);
pub(in crate::app) const MOTION_SCROLL_TOP: fsociety_fx::MotionId = fsociety_fx::MotionId(4);
pub(in crate::app) const MOTION_PAGE_FADE: fsociety_fx::MotionId = fsociety_fx::MotionId(5);
pub(in crate::app) const MOTION_PRODUCT_FLIGHT: fsociety_fx::MotionId = fsociety_fx::MotionId(6);
pub(in crate::app) const MOTION_SEARCH_PROGRESS: fsociety_fx::MotionId = fsociety_fx::MotionId(7);
pub(in crate::app) const MOTION_SHEET_PROGRESS: fsociety_fx::MotionId = fsociety_fx::MotionId(8);
pub(in crate::app) const MOTION_BUY_BAR_PROGRESS: fsociety_fx::MotionId = fsociety_fx::MotionId(9);
pub(in crate::app) const MOTION_GALLERY_OFFSET: fsociety_fx::MotionId = fsociety_fx::MotionId(10);

#[derive(Clone, Debug)]
struct GalleryDragState {
    uid: u64,
    start_x: f64,
    start_y: f64,
    width: f32,
    locked_x: bool,
    samples: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
enum PageFadePhase {
    Idle,
    Exiting { next: routes::Route },
    Entering,
}

#[derive(Clone, Debug)]
struct ProductFlightSource {
    return_route: routes::Route,
    card_rect: Rect,
    reversing: bool,
}

#[derive(Clone, Debug)]
struct SheetDragState {
    uid: u64,
    start_y: f64,
    start_progress: f32,
    height: f32,
    samples: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct DockDragState {
    uid: u64,
    start_x: f64,
    bar_rect: Rect,
    dragging: bool,
    last_rounded: usize,
    samples: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
struct PressTarget {
    uid: u64,
    start: Vec2d,
    draw_list_id: DrawListId,
    rect: Rect,
    canceled: bool,
}

#[derive(Clone, Copy, Debug)]
struct PointerTrack {
    abs_start: Vec2d,
    max_distance_sq: f64,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::app) struct PointerRelease {
    pub abs_start: Vec2d,
    pub abs_end: Vec2d,
    pub max_distance_sq: f64,
}

impl PointerRelease {
    pub(in crate::app) fn delta(&self) -> Vec2d {
        self.abs_end - self.abs_start
    }

    pub(in crate::app) fn is_tap_in(&self, area_rect: Rect) -> bool {
        area_rect.contains(self.abs_start)
            && area_rect.contains(self.abs_end)
            && self.max_distance_sq < 144.0
    }
}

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
    loaded_image_urls: HashMap<Vec<LiveId>, String>,
    #[rust]
    pointer_starts: HashMap<u64, PointerTrack>,
    #[rust]
    search_open: bool,
    #[rust]
    search_query: String,
    #[rust]
    persistent_state: fsociety_store::PersistentState,
    #[rust]
    persistent_state_path: Option<PathBuf>,
    #[rust]
    crash_log_path: Option<PathBuf>,
    #[rust]
    low_memory_mode: bool,
    #[rust]
    recently_viewed_dirty: bool,
    #[rust]
    perf_frames: crate::perf::FrameTracker,
    #[rust]
    perf_last_frame_at: Option<f64>,
    #[rust]
    glass_governor: crate::glass::GlassQualityGovernor,
    #[rust]
    load_watchdog: crate::perf::LoadWatchdog,
    #[rust]
    wake_scheduler: Option<crate::perf::WakeScheduler>,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    motion: fsociety_fx::MotionScheduler,
    #[rust]
    motion_last_time: Option<f64>,
    #[rust]
    motion_initialized: bool,
    #[rust]
    dock_drag: Option<DockDragState>,
    #[rust]
    press_target: Option<PressTarget>,
    #[rust]
    scroll_top_x: Option<f64>,
    #[rust]
    last_bag_count: u32,
    #[rust]
    hero_decrypt_played: bool,
    #[rust]
    page_fade_phase: Option<PageFadePhase>,
    #[rust]
    product_flight: Option<ProductFlightSource>,
    #[rust]
    search_focus_pending: bool,
    #[rust]
    sheet_open: bool,
    #[rust]
    sheet_drag: Option<SheetDragState>,
    #[rust]
    persist_worker: Option<crate::persist::PersistWorker>,
    #[rust]
    gallery_drag: Option<GalleryDragState>,
    #[rust]
    active_image_fades: Vec<(Vec<LiveId>, f64)>,
    #[rust]
    text_diff_cache: HashMap<Vec<LiveId>, String>,
    #[rust]
    last_removed_bag: Option<(usize, fsociety_store::CartItem)>,
    #[rust]
    last_removed_wishlist: Option<(usize, fsociety_store::WishlistItem)>,
    #[rust]
    hero_title_target: String,
    #[rust]
    hero_decrypt_started: Option<f64>,
    #[rust]
    hero_decrypt_pending: bool,
    #[rust]
    featured_slug: Option<String>,
    #[rust]
    featured_product: Option<fsociety_api::Product>,
    #[rust]
    home_category_slug: Option<String>,
    #[rust]
    home_category_name: Option<String>,
    #[rust]
    home_category_items: Vec<fsociety_api::Product>,
    #[rust]
    home_category_loaded: bool,
    #[rust]
    home_category_loading_slug: Option<String>,
    #[rust]
    home_category_tried_slugs: Vec<String>,
    #[rust]
    home_dress_items: Vec<fsociety_api::Product>,
    #[rust]
    home_dress_loaded: bool,
    #[rust]
    home_showcase_page: Option<u32>,
    #[rust]
    shoes_items: Vec<fsociety_api::Product>,
    #[rust]
    shoes_page: u32,
    #[rust]
    shoes_loading_page: Option<u32>,
    #[rust]
    shoes_total: u64,
    #[rust]
    shoes_filter_mode: screens::shoes::ShoesFilterMode,
    #[rust]
    shoes_loading: bool,
    #[rust]
    shoes_loaded: bool,
    #[rust]
    shoes_error: Option<String>,
    #[rust]
    kicks_mascot_status_text: String,
    #[rust]
    launch_seed: u64,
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
    reality_mascot_status_text: String,
    #[rust]
    reality_concepts: Vec<fsociety_api::ConceptSummary>,
    #[rust]
    reality_concept_page: u32,
    #[rust]
    reality_concepts_loading_page: Option<u32>,
    #[rust]
    reality_concept_total: u64,
    #[rust]
    active_concept_domain: Option<String>,
    #[rust]
    active_concept_difficulty: Option<String>,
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
    product_cop_until: Option<f64>,
    #[rust]
    product_fit_open: bool,
    #[rust]
    product_auth_open: bool,
    #[rust]
    account_user: Option<fsociety_api::User>,
    #[rust]
    saved_profile: Option<fsociety_api::ShippingProfile>,
    #[rust]
    account_profile_ready: bool,
    #[rust]
    account_mode_signup: bool,
    #[rust]
    checkout_prefilled: bool,
    #[rust]
    checkout_serviceability: Option<fsociety_api::ServiceabilityResponse>,
    #[rust]
    checkout_last_pincode: String,
    #[rust]
    checkout_promo: Option<fsociety_api::PromoValidateResponse>,
    #[rust]
    checkout_promo_applied_code: Option<String>,
    #[rust]
    checkout_submitting: bool,
    #[rust]
    checkout_idempotency_key: Option<String>,
    #[rust]
    checkout_idempotency_fp: String,
    #[rust]
    checkout_idempotency_seq: u64,
    #[rust]
    checkout_last_email: Option<String>,
    #[rust]
    confirmed_order: Option<fsociety_api::OrderOut>,
    #[rust]
    tracked_order: Option<fsociety_api::OrderOut>,
    #[rust]
    pdp_last_pincode: String,
    #[rust]
    order_lookup_seq: fsociety_store::RequestSeq,
    #[rust]
    promo_seq: fsociety_store::RequestSeq,
    #[rust]
    notify_me_seq: fsociety_store::RequestSeq,
    #[rust]
    forgot_password_seq: fsociety_store::RequestSeq,
    #[rust]
    auth_seq: fsociety_store::RequestSeq,
    #[rust]
    profile_seq: fsociety_store::RequestSeq,
    #[rust]
    wordmark_taps: u8,
    #[rust]
    wordmark_egg_active: bool,
}

impl App {
    pub(in crate::app) fn new_launch_seed() -> u64 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let folded = (nanos as u64)
            ^ ((nanos >> 64) as u64)
            ^ u64::from(std::process::id()).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        if folded == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            folded
        }
    }

    pub(in crate::app) fn ensure_motion_values(&mut self) {
        if self.motion_initialized {
            return;
        }
        self.motion_initialized = true;
        let initial_tab = crate::dock::tab_to_index(self.navigation.active_tab()) as f32;
        self.motion.insert(
            MOTION_DOCK_PILL,
            fsociety_fx::MotionValue::unit_spring(initial_tab, fsociety_fx::tokens::SPRING_SELECT),
        );
        self.motion.insert(
            MOTION_BAG_BADGE,
            fsociety_fx::MotionValue::unit_spring(1.0, fsociety_fx::tokens::SPRING_SELECT),
        );
        self.motion.insert(
            MOTION_PRESS_SCALE,
            fsociety_fx::MotionValue::unit_spring(1.0, fsociety_fx::tokens::SPRING_PRESS),
        );
        self.motion.insert(
            MOTION_SCROLL_TOP,
            fsociety_fx::MotionValue::spring(0.0, fsociety_fx::tokens::SPRING_SETTLE),
        );
        self.motion.insert(
            MOTION_PAGE_FADE,
            fsociety_fx::MotionValue::unit_tween(
                0.0,
                fsociety_fx::TweenSpec::new(
                    fsociety_fx::tokens::PAGE_FADE.duration_ms / 2,
                    fsociety_fx::Ease::FastOutSlowIn,
                ),
            ),
        );
        self.motion.insert(
            MOTION_PRODUCT_FLIGHT,
            fsociety_fx::MotionValue::unit_spring(0.0, fsociety_fx::tokens::SPRING_SHEET),
        );
        self.motion.insert(
            MOTION_SEARCH_PROGRESS,
            fsociety_fx::MotionValue::unit_spring(0.0, fsociety_fx::tokens::SPRING_MENU),
        );
        self.motion.insert(
            MOTION_SHEET_PROGRESS,
            fsociety_fx::MotionValue::unit_spring(0.0, fsociety_fx::tokens::SPRING_SHEET),
        );
        self.motion.insert(
            MOTION_BUY_BAR_PROGRESS,
            fsociety_fx::MotionValue::unit_spring(0.0, fsociety_fx::tokens::SPRING_SHEET),
        );
        self.motion.insert(
            MOTION_GALLERY_OFFSET,
            fsociety_fx::MotionValue::spring(0.0, fsociety_fx::tokens::SPRING_SETTLE),
        );
    }

    pub(in crate::app) fn set_label_if_changed(&mut self, cx: &mut Cx, id: &[LiveId], text: &str) {
        if self
            .text_diff_cache
            .get(id)
            .is_some_and(|cached| cached == text)
        {
            return;
        }
        self.text_diff_cache.insert(id.to_vec(), text.to_owned());
        self.ui.label(cx, id).set_text(cx, text);
    }

    fn apply_gallery_offset(&self, cx: &mut Cx, offset_x: f32) {
        if let Some(dl) = self.view_draw_list_id(cx, ids!(product_image_frame)) {
            let mat = crate::transitions::translate_matrix(offset_x, 0.0);
            crate::dock::set_draw_list_transform(cx, dl, &mat);
        }
    }

    fn set_image_opacity(&self, cx: &mut Cx, image_id: &[LiveId], opacity: f32) {
        let image = self.ui.image(cx, image_id);
        let updated = image
            .borrow_mut()
            .map(|mut inner| {
                inner.draw_bg.opacity = opacity.clamp(0.0, 1.0);
                true
            })
            .unwrap_or(false);
        if updated {
            image.redraw(cx);
        }
    }

    fn begin_image_fade(&mut self, cx: &mut Cx, image_id: Vec<LiveId>) {
        if self.persistent_state.settings.reduced_motion {
            self.set_image_opacity(cx, &image_id, 1.0);
            return;
        }
        let now = Cx::monotonic_now();
        self.set_image_opacity(cx, &image_id, 0.0);
        self.active_image_fades.retain(|(id, _)| id != &image_id);
        self.active_image_fades.push((image_id, now));
        self.request_motion_frame(cx);
    }

    pub(in crate::app) fn sync_shop_portal(&self, cx: &mut Cx) {
        let saved_ids: Vec<String> = self
            .persistent_state
            .wishlist
            .items
            .iter()
            .map(|w| w.id.clone())
            .collect();
        let portal = self.ui.widget(cx, ids!(shop_grid_portal));
        crate::shop_portal::set_shop_portal_data(
            cx,
            &portal,
            self.catalogue_items.clone(),
            saved_ids,
            self.persistent_state.settings.show_stock_badges,
            self.persistent_state.settings.reduced_motion,
        );
    }

    pub(in crate::app) fn schedule_ambient_resume(&self) {
        if let Some(wake) = self.wake_scheduler.as_ref() {
            wake.schedule_after(std::time::Duration::from_secs_f64(
                crate::perf::AMBIENT_RESUME_SECS,
            ));
        }
    }

    pub(in crate::app) fn arm_load_watchdog(&self) {
        if let Some(wake) = self.wake_scheduler.as_ref() {
            wake.schedule_after(std::time::Duration::from_secs_f64(
                crate::perf::LOAD_WATCHDOG_SECS + 0.05,
            ));
        }
    }

    pub(in crate::app) fn check_load_watchdog(&mut self, cx: &mut Cx) {
        let now = Cx::monotonic_now();
        let expired = self
            .load_watchdog
            .take_expired(now, crate::perf::LOAD_WATCHDOG_SECS);
        if !expired.any() {
            return;
        }
        if expired.shop && self.catalogue_loading_page.is_some() {
            let retry_page = self.catalogue_loading_page.take().unwrap_or(1);
            self.catalogue_retry_page = Some(retry_page);
            self.ui
                .view(cx, ids!(shop_portal_loading_skeleton))
                .set_visible(cx, false);
            self.ui
                .widget(cx, ids!(shop_grid_portal))
                .set_visible(cx, true);
            for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
                let skeleton = self.ui.widget(cx, skeleton_id);
                crate::ui::set_fireflies_active(cx, &skeleton, false);
            }
            self.ui
                .widget(cx, ids!(shop_portal_retry_button))
                .set_visible(cx, matches!(&self.route, Some(routes::Route::Shop)));
            self.set_label_if_changed(
                cx,
                ids!(shop_portal_status),
                "Catalogue timed out after 8s. Tap retry to load again.",
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: shop page={retry_page}");
        }
        if expired.home_dress && !self.home_dress_loaded {
            self.home_showcase_page = None;
            self.home_dress_loaded = true;
            self.ui
                .view(cx, ids!(home_dress_loading_skeleton))
                .set_visible(cx, false);
            for skeleton_id in [ids!(home_dress_skeleton_0), ids!(home_dress_skeleton_1)] {
                let skeleton = self.ui.widget(cx, skeleton_id);
                crate::ui::set_fireflies_active(cx, &skeleton, false);
            }
            self.set_label_if_changed(
                cx,
                ids!(home_dress_status),
                "Featured picks timed out after 8s.",
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: home_dress");
        }
        if expired.home_category && !self.home_category_loaded {
            self.home_category_loading_slug = None;
            self.home_category_loaded = true;
            self.set_label_if_changed(
                cx,
                ids!(home_category_subtitle),
                "Category spotlight timed out after 8s.",
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: home_category");
        }
        if expired.shoes && self.shoes_loading {
            self.shoes_loading = false;
            self.shoes_loading_page = None;
            self.shoes_loaded = false;
            self.shoes_error = Some("Timed out after 8s. Tap retry to reload.".to_owned());
            self.render_shoes(cx);
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: shoes");
        }
        if expired.reality_topics && self.reality_topics.is_empty() {
            let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
            crate::list_portals::set_reality_topics_state(
                cx,
                &portal,
                Vec::new(),
                "Reality topics timed out after 8s.".to_owned(),
                self.reality_mascot_status_text.clone(),
                self.persistent_state.settings.mascots_enabled,
                self.persistent_state.settings.reduced_motion,
                matches!(
                    &self.route,
                    Some(routes::Route::Reality | routes::Route::Topics)
                ),
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: reality_topics");
        }
        if expired.reality_concepts && self.reality_concepts_loading_page.is_some() {
            self.reality_concepts_loading_page = None;
            self.set_label_if_changed(
                cx,
                ids!(concept_status),
                "Concepts timed out after 8s. Reopen topic to retry.",
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: reality_concepts");
        }
        if expired.product && self.current_product.is_none() {
            self.set_label_if_changed(cx, ids!(product_name_label), "Product timed out");
            self.set_label_if_changed(
                cx,
                ids!(product_action_status),
                "Could not load this piece within 8s. Go back and retry.",
            );
            #[cfg(debug_assertions)]
            eprintln!("[PERF] watchdog expired: product");
        }
    }

    pub(in crate::app) fn resume_ambient_loops_if_idle(&mut self, cx: &mut Cx) {
        let now = Cx::monotonic_now();
        if crate::kicks_fx::is_ambient_paused(now)
            || self.is_page_transitioning()
            || self.persistent_state.settings.reduced_motion
        {
            return;
        }
        match self.route.as_ref() {
            Some(routes::Route::Home) => {
                if self.persistent_state.settings.mascots_enabled {
                    let hero_mascot = self.ui.widget(cx, ids!(hero_mascot_image));
                    crate::mascot::resume_if_active(cx, &hero_mascot);
                    let home_stage = self.ui.widget(cx, ids!(home_editorial_stage));
                    crate::kicks_fx::resume_editorial_stage_if_active(cx, &home_stage);
                }
                if self.persistent_state.settings.ambient_fireflies {
                    let fireflies = self.ui.widget(cx, ids!(firefly_field));
                    crate::ui::resume_fireflies_if_active(cx, &fireflies);
                }
                let featured_badge = self.ui.widget(cx, ids!(featured_stock_badge));
                crate::kicks_fx::resume_urgency_badge_if_active(cx, &featured_badge);
            }
            Some(routes::Route::Shop) => {
                if self.persistent_state.settings.ambient_fireflies {
                    let fireflies = self.ui.widget(cx, ids!(firefly_field));
                    crate::ui::resume_fireflies_if_active(cx, &fireflies);
                }
                // Scroll settled: redraw shop portal once so next-screenful prefetch queues.
                self.ui.widget(cx, ids!(shop_grid_portal)).redraw(cx);
            }
            Some(routes::Route::Shoes) => {
                let portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
                crate::list_portals::resume_shoes_animations(cx, &portal);
            }
            Some(routes::Route::Reality | routes::Route::Topics) => {
                let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
                crate::list_portals::resume_reality_animations(cx, &portal);
            }
            Some(routes::Route::Product(_)) => {
                let stage = self.ui.widget(cx, ids!(product_stage_bg));
                crate::kicks_fx::resume_product_stage_if_active(cx, &stage);
            }
            _ => {}
        }
    }

    pub(in crate::app) fn cancel_page_transition(&mut self, cx: &mut Cx) {
        if self.is_page_transitioning() {
            self.finish_page_fade(cx);
        }
        if self.product_flight.is_some() {
            self.finish_product_flight(cx);
        }
        self.cancel_scroll_to_top();
    }

    pub(in crate::app) fn is_page_transitioning(&self) -> bool {
        matches!(
            self.page_fade_phase,
            Some(PageFadePhase::Exiting { .. } | PageFadePhase::Entering)
        )
    }

    pub(in crate::app) fn begin_page_fade(&mut self, cx: &mut Cx, next: routes::Route) {
        self.ensure_motion_values();
        if self.persistent_state.settings.reduced_motion {
            self.set_route(cx, next);
            return;
        }
        self.page_fade_phase = Some(PageFadePhase::Exiting { next });
        self.ui
            .widget(cx, ids!(page_transition_veil))
            .set_visible(cx, true);
        self.motion.set_immediate(MOTION_PAGE_FADE, 0.0);
        if self.motion.retarget(MOTION_PAGE_FADE, 1.0) {
            self.request_motion_frame(cx);
        } else {
            self.advance_page_fade_midpoint(cx);
        }
    }

    fn advance_page_fade_midpoint(&mut self, cx: &mut Cx) {
        let next = match self.page_fade_phase.take() {
            Some(PageFadePhase::Exiting { next }) => next,
            other => {
                self.page_fade_phase = other;
                return;
            }
        };
        self.set_route(cx, next);
        self.page_fade_phase = Some(PageFadePhase::Entering);
        self.motion.set_immediate(MOTION_PAGE_FADE, 1.0);
        if self.motion.retarget(MOTION_PAGE_FADE, 0.0) {
            self.request_motion_frame(cx);
        } else {
            self.finish_page_fade(cx);
        }
    }

    fn finish_page_fade(&mut self, cx: &mut Cx) {
        self.page_fade_phase = Some(PageFadePhase::Idle);
        let veil = self.ui.widget(cx, ids!(page_transition_veil));
        crate::transitions::set_scrim_rgba(cx, &veil, fsociety_theme::VOID, 0.0);
        veil.set_visible(cx, false);
        if let Some(dl) = self.view_draw_list_id(cx, ids!(catalogue_content)) {
            crate::dock::set_draw_list_transform(cx, dl, &Mat4f::identity());
        }
    }

    fn view_draw_list_id(&self, cx: &mut Cx, id: &[LiveId]) -> Option<DrawListId> {
        let view = self.ui.view(cx, id);
        let dl = view.borrow().and_then(|inner| inner.draw_list_id());
        drop(view);
        dl
    }

    pub(in crate::app) fn start_product_flight(
        &mut self,
        cx: &mut Cx,
        card_rect: Rect,
        image_url: String,
    ) {
        if self.persistent_state.settings.reduced_motion {
            return;
        }
        let Some(return_route) = self.route.clone() else {
            return;
        };
        let bytes = self
            .image_loader
            .as_ref()
            .and_then(|loader| loader.cached_bytes(&image_url));
        let Some(bytes) = bytes else {
            return;
        };
        if bytes.is_empty() {
            return;
        }
        let image_widget = self.ui.image(cx, ids!(product_flight_image));
        let _ = image_widget.load_image_from_data_async(cx, Path::new(&image_url), bytes);
        crate::perf::record_decode();
        self.ensure_motion_values();
        self.product_flight = Some(ProductFlightSource {
            return_route,
            card_rect,
            reversing: false,
        });
        self.ui
            .view(cx, ids!(product_flight_overlay))
            .set_visible(cx, true);
        self.ui
            .widget(cx, ids!(page_transition_veil))
            .set_visible(cx, true);
        self.motion.set_immediate(MOTION_PRODUCT_FLIGHT, 0.0);
        if self.motion.retarget(MOTION_PRODUCT_FLIGHT, 1.0) {
            self.apply_product_flight(cx, 0.0);
            self.request_motion_frame(cx);
        } else {
            self.finish_product_flight(cx);
        }
    }

    pub(in crate::app) fn sync_glass_surface_mode(&mut self, cx: &mut Cx) {
        // Full-screen backdrop capture is permanently banned; analytic SDF
        // glass renders alpha see-through chrome without sampling the scene.
        crate::perf::set_backdrop_refract_active(false);
        let now = Cx::monotonic_now();
        // `reduced_transparency` has no OS/settings signal yet; pass `false`
        // while wiring existing `reduced_motion` and `low_memory_mode`.
        let _ = self.glass_governor.set_overrides(
            now,
            self.persistent_state.settings.reduced_motion,
            false,
            self.low_memory_mode,
        );
        self.apply_glass_quality_tier(cx, self.glass_governor.effective_tier());
    }

    fn apply_glass_quality_tier(&self, cx: &mut Cx, tier: crate::glass::GlassQualityTier) {
        let dock_shell = self.ui.widget(cx, ids!(dock_glass_shell));
        crate::glass::set_glass_quality_tier(cx, &dock_shell, tier);
        let search_shell = self.ui.widget(cx, ids!(search_glass_shell));
        crate::glass::set_glass_quality_tier(cx, &search_shell, tier);
        let sticky_shell = self.ui.widget(cx, ids!(product_sticky_buy_glass));
        crate::glass::set_glass_quality_tier(cx, &sticky_shell, tier);
        let dock_bar = self.ui.widget(cx, ids!(floating_navbar_bar));
        crate::dock::set_dock_quality_tier(cx, &dock_bar, tier);
        let sheet_surface = self.ui.widget(cx, ids!(bottom_sheet_surface));
        crate::transitions::set_sheet_quality_tier(cx, &sheet_surface, tier);
    }

    pub(in crate::app) fn maybe_reverse_product_flight(&mut self, cx: &mut Cx) -> bool {
        if self.persistent_state.settings.reduced_motion {
            return false;
        }
        let Some(flight) = self.product_flight.as_mut() else {
            return false;
        };
        if flight.reversing {
            return true;
        }
        flight.reversing = true;
        self.ui
            .view(cx, ids!(product_flight_overlay))
            .set_visible(cx, true);
        self.motion.set_immediate(MOTION_PRODUCT_FLIGHT, 1.0);
        if self.motion.retarget(MOTION_PRODUCT_FLIGHT, 0.0) {
            self.request_motion_frame(cx);
            true
        } else {
            self.finish_product_flight(cx);
            false
        }
    }

    fn apply_product_flight(&self, cx: &mut Cx, progress: f32) {
        let Some(flight) = self.product_flight.as_ref() else {
            return;
        };
        let gallery_rect = {
            let r = self
                .ui
                .widget(cx, ids!(product_image_frame))
                .area()
                .rect(cx);
            if r.size.x > 40.0 && r.size.y > 40.0 {
                r
            } else {
                Rect {
                    pos: dvec2(16.0, 96.0),
                    size: dvec2(340.0, 360.0),
                }
            }
        };
        let current =
            crate::transitions::interpolate_rect(flight.card_rect, gallery_rect, progress);
        let overlay = self.ui.view(cx, ids!(product_flight_overlay));
        let info = overlay.borrow().and_then(|inner| {
            let dl = inner.draw_list_id()?;
            let natural = self
                .ui
                .image(cx, ids!(product_flight_image))
                .area()
                .rect(cx);
            Some((dl, natural))
        });
        if let Some((dl, natural)) = info {
            if natural.size.x > 4.0 && natural.size.y > 4.0 {
                let mat = crate::transitions::map_rect_transform(natural, current);
                crate::dock::set_draw_list_transform(cx, dl, &mat);
            }
        }
        let fade = crate::transitions::product_page_fade_progress(progress);
        let veil = self.ui.widget(cx, ids!(page_transition_veil));
        crate::transitions::set_scrim_rgba(cx, &veil, fsociety_theme::VOID, 1.0 - fade);
    }

    fn finish_product_flight(&mut self, cx: &mut Cx) {
        let return_route = self
            .product_flight
            .take()
            .and_then(|f| f.reversing.then_some(f.return_route));
        self.ui
            .view(cx, ids!(product_flight_overlay))
            .set_visible(cx, false);
        let veil = self.ui.widget(cx, ids!(page_transition_veil));
        crate::transitions::set_scrim_rgba(cx, &veil, fsociety_theme::VOID, 0.0);
        veil.set_visible(cx, false);
        if let Some(route) = return_route {
            self.set_route(cx, route);
        }
    }

    pub(in crate::app) fn open_info_sheet(
        &mut self,
        cx: &mut Cx,
        title: &str,
        meta: &str,
        body: &str,
    ) {
        self.ensure_motion_values();
        self.sheet_open = true;
        self.ui.label(cx, ids!(sheet_title)).set_text(cx, title);
        self.ui.label(cx, ids!(sheet_meta)).set_text(cx, meta);
        self.ui.label(cx, ids!(sheet_body)).set_text(cx, body);
        self.ui
            .view(cx, ids!(bottom_sheet_overlay))
            .set_visible(cx, true);
        if self.motion.retarget(MOTION_SHEET_PROGRESS, 1.0) {
            self.request_motion_frame(cx);
        } else {
            self.apply_sheet_visual(cx, 1.0);
        }
    }

    pub(in crate::app) fn close_info_sheet(&mut self, cx: &mut Cx) {
        self.ensure_motion_values();
        self.sheet_open = false;
        if self.motion.retarget(MOTION_SHEET_PROGRESS, 0.0) {
            self.request_motion_frame(cx);
        } else {
            self.apply_sheet_visual(cx, 0.0);
            self.ui
                .view(cx, ids!(bottom_sheet_overlay))
                .set_visible(cx, false);
        }
    }

    fn apply_sheet_visual(&self, cx: &mut Cx, progress: f32) {
        let clamped = progress.clamp(0.0, 1.0);
        let scrim = self.ui.widget(cx, ids!(sheet_scrim));
        crate::transitions::set_scrim_rgba(
            cx,
            &scrim,
            fsociety_theme::GLASS_SHADOW,
            crate::transitions::SHEET_SCRIM_MAX_ALPHA * clamped,
        );
        if let Some(dl) = self.view_draw_list_id(cx, ids!(sheet_container)) {
            let ty = crate::transitions::SHEET_DEFAULT_HEIGHT_DP * (1.0 - clamped);
            let mat = crate::transitions::translate_matrix(0.0, ty);
            crate::dock::set_draw_list_transform(cx, dl, &mat);
        }
    }

    pub(in crate::app) fn apply_search_visual(&self, cx: &mut Cx, progress: f32) {
        let clamped = progress.clamp(0.0, 1.0);
        let scrim = self.ui.widget(cx, ids!(search_scrim));
        crate::transitions::set_scrim_rgba(
            cx,
            &scrim,
            fsociety_theme::GLASS_SHADOW,
            crate::transitions::SEARCH_SCRIM_MAX_ALPHA * clamped,
        );
        if let Some(dl) = self.view_draw_list_id(cx, ids!(search_panel)) {
            let ty = -24.0 * (1.0 - clamped);
            let mat = crate::transitions::translate_matrix(0.0, ty);
            crate::dock::set_draw_list_transform(cx, dl, &mat);
        }
        for (index, wrap_id) in [
            ids!(search_recent_wrap_0),
            ids!(search_recent_wrap_1),
            ids!(search_recent_wrap_2),
            ids!(search_recent_wrap_3),
            ids!(search_recent_wrap_4),
        ]
        .iter()
        .enumerate()
        {
            if let Some(dl) = self.view_draw_list_id(cx, *wrap_id) {
                let rise = crate::transitions::recent_chip_rise_dp(clamped, index);
                let mat = crate::transitions::translate_matrix(0.0, rise);
                crate::dock::set_draw_list_transform(cx, dl, &mat);
            }
        }
    }

    pub(in crate::app) fn apply_buy_bar_visual(&self, cx: &mut Cx, progress: f32) {
        let clamped = progress.clamp(0.0, 1.0);
        if let Some(dl) = self.view_draw_list_id(cx, ids!(product_sticky_buy_bar)) {
            // Keep translate strictly <= 16dp so the buy bar never collides with the dock below.
            let ty = 16.0 * (1.0 - clamped);
            let mat = crate::transitions::translate_matrix(0.0, ty);
            crate::dock::set_draw_list_transform(cx, dl, &mat);
        }
    }

    pub(in crate::app) fn request_motion_frame(&mut self, cx: &mut Cx) {
        if self.next_frame.0 == 0 {
            self.next_frame = cx.new_next_frame();
        }
    }

    pub(in crate::app) fn pop_bag_badge(&mut self, cx: &mut Cx) {
        self.ensure_motion_values();
        self.motion.insert(
            MOTION_BAG_BADGE,
            fsociety_fx::MotionValue::unit_spring(1.24, fsociety_fx::tokens::SPRING_SELECT),
        );
        if self.motion.retarget(MOTION_BAG_BADGE, 1.0) {
            self.request_motion_frame(cx);
        } else {
            self.apply_bag_badge_scale(cx, 1.0);
        }
    }

    pub(in crate::app) fn start_scroll_to_top(&mut self, cx: &mut Cx, x: f64, y: f64) {
        self.ensure_motion_values();
        self.scroll_top_x = Some(x);
        self.motion.set_immediate(MOTION_SCROLL_TOP, y as f32);
        if self.motion.retarget(MOTION_SCROLL_TOP, 0.0) {
            self.request_motion_frame(cx);
        } else {
            self.scroll_top_x = None;
            self.ui
                .widget(cx, ids!(catalogue_content))
                .set_scroll_pos(cx, dvec2(x, 0.0));
        }
    }

    pub(in crate::app) fn cancel_scroll_to_top(&mut self) {
        self.scroll_top_x = None;
    }

    fn apply_bag_badge_scale(&self, cx: &mut Cx, scale: f32) {
        let wrap = self.ui.view(cx, ids!(bag_button_wrap));
        let info = wrap.borrow().and_then(|inner| {
            let dl = inner.draw_list_id()?;
            let rect = inner.area().rect(cx);
            Some((dl, rect))
        });
        if let Some((dl, rect)) = info {
            let mat = crate::dock::scale_about_center(rect, scale, scale);
            crate::dock::set_draw_list_transform(cx, dl, &mat);
        }
    }

    fn apply_press_scale(&self, cx: &mut Cx, target: &PressTarget, scale: f32) {
        let mat = crate::dock::scale_about_center(target.rect, scale, scale);
        crate::dock::set_draw_list_transform(cx, target.draw_list_id, &mat);
    }

    fn find_pressable_target(&self, cx: &mut Cx, abs: Vec2d) -> Option<(DrawListId, Rect, f32)> {
        // Check floating chrome buttons first (glass search droplet grows 1.04).
        for (wrap_id, press_target_scale) in [
            (ids!(saved_button_wrap), 0.96_f32),
            (ids!(bag_button_wrap), 0.96_f32),
            (ids!(search_button_wrap), 1.04_f32),
        ] {
            let wrap = self.ui.view(cx, wrap_id);
            let hit = wrap.borrow().and_then(|inner| {
                let rect = inner.area().rect(cx);
                if rect.size.x > 0.0 && rect.size.y > 0.0 && rect.contains(abs) {
                    inner
                        .draw_list_id()
                        .map(|dl| (dl, rect, press_target_scale))
                } else {
                    None
                }
            });
            if hit.is_some() {
                return hit;
            }
        }
        // Check visible product/kicks cards (0.985 scale on SPRING_PRESS).
        let check_card = |cx: &mut Cx, view_id: &[LiveId]| -> Option<(DrawListId, Rect, f32)> {
            let view = self.ui.view(cx, view_id);
            if let Some(inner) = view.borrow() {
                if !inner.visible {
                    return None;
                }
                let rect = inner.area().rect(cx);
                if rect.size.x > 0.0 && rect.size.y > 0.0 && rect.contains(abs) {
                    return inner.draw_list_id().map(|dl| (dl, rect, 0.985));
                }
            }
            None
        };
        match self.route.as_ref() {
            Some(routes::Route::Home) => {
                for card in screens::catalogue::home_dress_card_paths() {
                    if let Some(hit) = check_card(cx, &card.card) {
                        return Some(hit);
                    }
                }
            }
            Some(routes::Route::Product(_)) => {
                for card in screens::catalogue::related_product_card_paths() {
                    if let Some(hit) = check_card(cx, &card.card) {
                        return Some(hit);
                    }
                }
            }
            _ => {}
        }
        None
    }

    fn handle_dock_and_press_event(&mut self, cx: &mut Cx, event: &Event) {
        let now = Cx::monotonic_now();
        let begin_pointer = |this: &mut Self, cx: &mut Cx, uid: u64, abs: Vec2d| {
            this.ensure_motion_values();
            if this.sheet_open {
                let sheet_rect = this.ui.widget(cx, ids!(sheet_container)).area().rect(cx);
                if sheet_rect.size.y > 10.0 && sheet_rect.contains(abs) {
                    let progress = this.motion.value(MOTION_SHEET_PROGRESS).unwrap_or(1.0);
                    this.sheet_drag = Some(SheetDragState {
                        uid,
                        start_y: abs.y,
                        start_progress: progress,
                        height: sheet_rect.size.y.max(1.0) as f32,
                        samples: vec![(abs.y, now)],
                    });
                    return;
                }
                this.close_info_sheet(cx);
                return;
            }
            if this.search_open {
                let panel_rect = this.ui.widget(cx, ids!(search_panel)).area().rect(cx);
                let bubble_rect = this.ui.widget(cx, ids!(search_button_wrap)).area().rect(cx);
                if !panel_rect.contains(abs) && !bubble_rect.contains(abs) {
                    this.set_search_panel_open(cx, false);
                    return;
                }
            }
            if this.scroll_top_x.is_some() {
                let content_rect = this.ui.widget(cx, ids!(catalogue_content)).area().rect(cx);
                if content_rect.contains(abs) {
                    this.cancel_scroll_to_top();
                }
            }
            if matches!(&this.route, Some(routes::Route::Product(_))) {
                let frame_rect = this
                    .ui
                    .widget(cx, ids!(product_image_frame))
                    .area()
                    .rect(cx);
                let img_count = this.current_product.as_ref().map_or(0, |p| p.images.len());
                if img_count >= 1 && frame_rect.size.x > 10.0 && frame_rect.contains(abs) {
                    this.gallery_drag = Some(GalleryDragState {
                        uid,
                        start_x: abs.x,
                        start_y: abs.y,
                        width: frame_rect.size.x.max(1.0) as f32,
                        locked_x: false,
                        samples: vec![(abs.x, now)],
                    });
                }
            }
            let bar_rect = this
                .ui
                .widget(cx, ids!(floating_navbar_bar))
                .area()
                .rect(cx);
            if bar_rect.size.x > 10.0 && bar_rect.size.y > 10.0 && bar_rect.contains(abs) {
                let pos = crate::dock::pos_from_x(abs.x, bar_rect);
                let rounded = crate::dock::tab_index_from_pos(pos);
                // Start droplet pill travel on finger-down (never wait for release).
                if this.motion.retarget(MOTION_DOCK_PILL, rounded as f32) {
                    this.request_motion_frame(cx);
                }
                this.dock_drag = Some(DockDragState {
                    uid,
                    start_x: abs.x,
                    bar_rect,
                    dragging: false,
                    last_rounded: rounded,
                    samples: vec![(abs.x, now)],
                });
                return;
            }
            if let Some((draw_list_id, rect, scale_down)) = this.find_pressable_target(cx, abs) {
                if let Some(prev) = this.press_target.take() {
                    this.apply_press_scale(cx, &prev, 1.0);
                }
                this.press_target = Some(PressTarget {
                    uid,
                    start: abs,
                    draw_list_id,
                    rect,
                    canceled: false,
                });
                if this.motion.retarget(MOTION_PRESS_SCALE, scale_down) {
                    this.request_motion_frame(cx);
                } else if let Some(target) = this.press_target.as_ref() {
                    this.apply_press_scale(cx, target, scale_down);
                }
            }
        };

        let move_pointer = |this: &mut Self, cx: &mut Cx, uid: u64, abs: Vec2d| {
            if let Some(drag) = this.sheet_drag.as_mut().filter(|d| d.uid == uid) {
                drag.samples.push((abs.y, now));
                while drag.samples.len() > 24
                    || (drag.samples.len() > 1 && now - drag.samples[0].1 > 0.15)
                {
                    drag.samples.remove(0);
                }
                let dy = (abs.y - drag.start_y) as f32;
                let progress = (drag.start_progress - dy / drag.height).clamp(0.0, 1.0);
                this.motion.set_immediate(MOTION_SHEET_PROGRESS, progress);
                this.apply_sheet_visual(cx, progress);
                return;
            }
            if let Some(drag) = this.gallery_drag.as_mut().filter(|d| d.uid == uid) {
                drag.samples.push((abs.x, now));
                while drag.samples.len() > 24
                    || (drag.samples.len() > 1 && now - drag.samples[0].1 > 0.15)
                {
                    drag.samples.remove(0);
                }
                let dx = (abs.x - drag.start_x) as f32;
                let dy = (abs.y - drag.start_y) as f32;
                if !drag.locked_x && dx.abs() >= 10.0 && dx.abs() > dy.abs() * 1.2 {
                    drag.locked_x = true;
                }
                if drag.locked_x {
                    let count = this
                        .current_product
                        .as_ref()
                        .map_or(1, |p| p.images.len().max(1));
                    let constrained = crate::gallery::constrained_drag_offset(
                        dx,
                        this.product_image_index,
                        count,
                        drag.width,
                    );
                    this.motion
                        .set_immediate(MOTION_GALLERY_OFFSET, constrained);
                    this.apply_gallery_offset(cx, constrained);
                }
            }
            if let Some(drag) = this.dock_drag.as_mut().filter(|d| d.uid == uid) {
                drag.samples.push((abs.x, now));
                while drag.samples.len() > 24
                    || (drag.samples.len() > 1 && now - drag.samples[0].1 > 0.15)
                {
                    drag.samples.remove(0);
                }
                if !drag.dragging && (abs.x - drag.start_x).abs() >= crate::dock::DOCK_TOUCH_SLOP_PX
                {
                    drag.dragging = true;
                }
                if drag.dragging {
                    let pos = crate::dock::pos_from_x(abs.x, drag.bar_rect);
                    let rounded = crate::dock::tab_index_from_pos(pos);
                    if rounded != drag.last_rounded {
                        drag.last_rounded = rounded;
                        cx.haptic_feedback(makepad_widgets::makepad_platform::HapticFeedback::Tick);
                    }
                    this.motion.set_immediate(MOTION_DOCK_PILL, pos);
                    let dock_widget = this.ui.widget(cx, ids!(floating_navbar_bar));
                    crate::dock::sync_dock_state(cx, &dock_widget, pos, rounded as f32, 0, 1.0);
                }
            }
            let cancel_press = this
                .press_target
                .as_ref()
                .filter(|p| p.uid == uid && !p.canceled)
                .is_some_and(|p| {
                    let d = abs - p.start;
                    d.x * d.x + d.y * d.y >= 64.0
                });
            if cancel_press {
                if let Some(target) = this.press_target.as_mut() {
                    target.canceled = true;
                }
                if this.motion.retarget(MOTION_PRESS_SCALE, 1.0) {
                    this.request_motion_frame(cx);
                } else if let Some(target) = this.press_target.take() {
                    this.apply_press_scale(cx, &target, 1.0);
                }
            }
        };

        let end_pointer = |this: &mut Self, cx: &mut Cx, uid: u64, abs: Vec2d, canceled: bool| {
            if let Some(drag) = this.sheet_drag.take() {
                if drag.uid == uid {
                    let progress = this.motion.value(MOTION_SHEET_PROGRESS).unwrap_or(1.0);
                    let (rel_v, avg_v) = if drag.samples.len() >= 2 {
                        let first = drag.samples[0];
                        let last = drag.samples[drag.samples.len() - 1];
                        let total_dt = (last.1 - first.1).max(0.008);
                        let avg = ((last.0 - first.0) / total_dt) as f32;
                        let tail = drag
                            .samples
                            .iter()
                            .find(|(_, t)| last.1 - *t <= 0.08)
                            .copied()
                            .unwrap_or(first);
                        let rel_dt = (last.1 - tail.1).max(0.008);
                        let rel = ((last.0 - tail.0) / rel_dt) as f32;
                        (rel, avg)
                    } else {
                        (0.0, 0.0)
                    };
                    let dismiss = !canceled
                        && crate::transitions::sheet_should_dismiss(progress, rel_v, avg_v);
                    let target = if dismiss { 0.0 } else { 1.0 };
                    this.sheet_open = !dismiss;
                    let vel_norm = -rel_v / drag.height.max(1.0);
                    this.motion.release(
                        MOTION_SHEET_PROGRESS,
                        target,
                        vel_norm,
                        fsociety_fx::tokens::SPRING_SHEET,
                    );
                    this.request_motion_frame(cx);
                    return;
                }
                this.sheet_drag = Some(drag);
            }
            if let Some(drag) = this.gallery_drag.take() {
                if drag.uid == uid && drag.locked_x {
                    let count = this
                        .current_product
                        .as_ref()
                        .map_or(1, |p| p.images.len().max(1));
                    let dx = (abs.x - drag.start_x) as f32;
                    let vel = if drag.samples.len() >= 2 {
                        let last = drag.samples[drag.samples.len() - 1];
                        let tail = drag
                            .samples
                            .iter()
                            .find(|(_, t)| last.1 - *t <= 0.1)
                            .copied()
                            .unwrap_or(drag.samples[0]);
                        let dt = (last.1 - tail.1).max(0.008);
                        ((last.0 - tail.0) / dt) as f32
                    } else {
                        0.0
                    };
                    let next_idx = if canceled {
                        this.product_image_index
                    } else {
                        crate::gallery::settle_target_page(
                            this.product_image_index,
                            count,
                            dx,
                            vel,
                            drag.width,
                        )
                    };
                    if next_idx != this.product_image_index {
                        this.product_image_index = next_idx;
                        cx.haptic_feedback(makepad_widgets::makepad_platform::HapticFeedback::Tick);
                        this.load_product_gallery(cx);
                        let stage = this.ui.widget(cx, ids!(product_stage_bg));
                        crate::kicks_fx::trigger_product_stage_flash(cx, &stage);
                    }
                    this.motion.release(
                        MOTION_GALLERY_OFFSET,
                        0.0,
                        vel * 0.25,
                        fsociety_fx::tokens::SPRING_SETTLE,
                    );
                    this.request_motion_frame(cx);
                } else if drag.uid != uid {
                    this.gallery_drag = Some(drag);
                }
            }
            if let Some(drag) = this.dock_drag.take() {
                if drag.uid == uid {
                    if !canceled {
                        let pos = crate::dock::pos_from_x(abs.x, drag.bar_rect);
                        let target_idx = if drag.dragging {
                            drag.last_rounded
                        } else {
                            crate::dock::tab_index_from_pos(pos)
                        };
                        let tab = crate::dock::index_to_tab(target_idx);
                        cx.haptic_feedback(
                            makepad_widgets::makepad_platform::HapticFeedback::Click,
                        );
                        if drag.dragging {
                            let vel = crate::dock::release_velocity_tabs_per_sec(
                                &drag.samples,
                                drag.bar_rect,
                            );
                            this.motion.release(
                                MOTION_DOCK_PILL,
                                target_idx as f32,
                                vel,
                                fsociety_fx::tokens::SPRING_SELECT,
                            );
                            this.request_motion_frame(cx);
                        }
                        this.select_tab(cx, tab);
                    } else {
                        let active_idx =
                            crate::dock::tab_to_index(this.navigation.active_tab()) as f32;
                        if this.motion.retarget(MOTION_DOCK_PILL, active_idx) {
                            this.request_motion_frame(cx);
                        }
                    }
                } else {
                    this.dock_drag = Some(drag);
                }
            }
            if this.press_target.as_ref().is_some_and(|p| p.uid == uid) {
                if this.motion.retarget(MOTION_PRESS_SCALE, 1.0) {
                    this.request_motion_frame(cx);
                } else if let Some(target) = this.press_target.take() {
                    this.apply_press_scale(cx, &target, 1.0);
                }
            }
        };

        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => begin_pointer(self, cx, touch.uid, touch.abs),
                        TouchState::Move => move_pointer(self, cx, touch.uid, touch.abs),
                        TouchState::Stop => end_pointer(self, cx, touch.uid, touch.abs, false),
                        TouchState::Cancel => end_pointer(self, cx, touch.uid, touch.abs, true),
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => {
                begin_pointer(self, cx, MOUSE_POINTER_ID, e.abs);
            }
            Event::MouseMove(e) => {
                move_pointer(self, cx, MOUSE_POINTER_ID, e.abs);
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                end_pointer(self, cx, MOUSE_POINTER_ID, e.abs, false);
            }
            _ => {}
        }
    }

    pub(in crate::app) fn ensure_launch_seed(&mut self) -> u64 {
        if self.launch_seed == 0 {
            self.launch_seed = Self::new_launch_seed();
        }
        self.launch_seed
    }

    pub(in crate::app) fn active_search_query(&self) -> Option<String> {
        let trimmed = self.search_query.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    }

    fn is_over_floating_chrome(&self, cx: &mut Cx, release: &PointerRelease) -> bool {
        let hits = |widget_id| {
            let rect = self.ui.widget(cx, widget_id).area().rect(cx);
            rect.size.x > 0.0
                && rect.size.y > 0.0
                && (rect.contains(release.abs_start) || rect.contains(release.abs_end))
        };
        let search_open = self.ui.view(cx, ids!(search_panel)).visible();
        let sticky_open = self.ui.view(cx, ids!(product_sticky_buy_bar)).visible();
        let sheet_open = self.ui.view(cx, ids!(bottom_sheet_overlay)).visible();
        hits(ids!(floating_header_bar))
            || hits(ids!(floating_navbar_dock))
            || hits(ids!(floating_navbar_bar))
            || hits(ids!(search_button))
            || (search_open && hits(ids!(search_panel)))
            || (sticky_open && hits(ids!(product_sticky_buy_bar)))
            || sheet_open
    }

    fn collect_pointer_releases(&mut self, event: &Event) -> Vec<PointerRelease> {
        let mut releases = Vec::new();
        match event {
            Event::TouchUpdate(e) => {
                for touch in &e.touches {
                    match touch.state {
                        TouchState::Start => {
                            self.pointer_starts.insert(
                                touch.uid,
                                PointerTrack {
                                    abs_start: touch.abs,
                                    max_distance_sq: 0.0,
                                },
                            );
                        }
                        TouchState::Move => {
                            if let Some(track) = self.pointer_starts.get_mut(&touch.uid) {
                                let delta = touch.abs - track.abs_start;
                                track.max_distance_sq = track
                                    .max_distance_sq
                                    .max(delta.x * delta.x + delta.y * delta.y);
                            }
                        }
                        TouchState::Stop => {
                            if let Some(track) = self.pointer_starts.remove(&touch.uid) {
                                releases.push(PointerRelease {
                                    abs_start: track.abs_start,
                                    abs_end: touch.abs,
                                    max_distance_sq: track.max_distance_sq,
                                });
                            }
                        }
                        TouchState::Cancel => {
                            self.pointer_starts.remove(&touch.uid);
                        }
                        TouchState::Stable => {}
                    }
                }
            }
            Event::MouseDown(e) if e.button.is_primary() => {
                self.pointer_starts.insert(
                    MOUSE_POINTER_ID,
                    PointerTrack {
                        abs_start: e.abs,
                        max_distance_sq: 0.0,
                    },
                );
            }
            Event::MouseMove(e) => {
                if let Some(track) = self.pointer_starts.get_mut(&MOUSE_POINTER_ID) {
                    let delta = e.abs - track.abs_start;
                    track.max_distance_sq = track
                        .max_distance_sq
                        .max(delta.x * delta.x + delta.y * delta.y);
                }
            }
            Event::MouseUp(e) if e.button.is_primary() => {
                if let Some(track) = self.pointer_starts.remove(&MOUSE_POINTER_ID) {
                    releases.push(PointerRelease {
                        abs_start: track.abs_start,
                        abs_end: e.abs,
                        max_distance_sq: track.max_distance_sq,
                    });
                }
            }
            _ => {}
        }
        releases
    }

    fn persist_state(&self) {
        if let Some(path) = self.persistent_state_path.as_ref() {
            if let Some(worker) = self.persist_worker.as_ref() {
                worker.schedule(path.clone(), self.persistent_state.clone());
            } else if let Err(error) = fsociety_store::save_json(path, &self.persistent_state) {
                eprintln!("Could not save local storefront state: {error}");
            }
        }
    }

    fn queue_image(&mut self, cx: &mut Cx, image_id: &[LiveId], url: &str) {
        if self.loaded_image_urls.get(image_id).map(String::as_str) == Some(url)
            || self.image_targets.get(image_id).map(String::as_str) == Some(url)
        {
            return;
        }
        self.loaded_image_urls.remove(image_id);
        if let Some(bytes) = self
            .image_loader
            .as_ref()
            .and_then(|loader| loader.cached_bytes(url))
        {
            self.image_targets.remove(image_id);
            if !bytes.is_empty()
                && self
                    .ui
                    .image(cx, image_id)
                    .load_image_from_data_async(cx, Path::new(url), bytes)
                    .is_ok()
            {
                crate::perf::record_decode();
                self.loaded_image_urls
                    .insert(image_id.to_vec(), url.to_owned());
                return;
            }
        }
        self.image_targets.insert(image_id.to_vec(), url.to_owned());
        if self
            .image_loader
            .as_ref()
            .is_some_and(|loader| loader.load(url.to_owned()).is_err())
        {
            self.image_targets.remove(image_id);
            self.set_label_if_changed(
                cx,
                ids!(shop_portal_status),
                "Product images are temporarily unavailable.",
            );
        }
    }

    fn drain_image_events(&mut self, cx: &mut Cx) {
        let mut results = Vec::new();
        if let Some(receiver) = self.image_events.as_ref() {
            while let Ok(result) = receiver.try_recv() {
                results.push(result);
            }
        }
        let mut dirty_shop = false;
        let mut dirty_bag = false;
        let mut dirty_wishlist = false;
        let mut dirty_shoes = false;
        for result in results {
            let targets: Vec<_> = self
                .image_targets
                .iter()
                .filter_map(|(image_id, url)| (url == &result.url).then_some(image_id.clone()))
                .collect();
            let shop_portal = self.ui.widget(cx, ids!(shop_grid_portal));
            let bag_portal = self.ui.widget(cx, ids!(bag_items_portal));
            let wishlist_portal = self.ui.widget(cx, ids!(wishlist_items_portal));
            let shoes_portal = self.ui.widget(cx, ids!(shoes_grid_portal_view));
            match result.bytes {
                Ok(bytes) if !bytes.is_empty() => {
                    for image_id in targets {
                        if self
                            .ui
                            .image(cx, &image_id)
                            .load_image_from_data_async(
                                cx,
                                Path::new(&result.url),
                                Arc::clone(&bytes),
                            )
                            .is_ok()
                        {
                            crate::perf::record_decode();
                            self.image_targets.remove(&image_id);
                            self.loaded_image_urls
                                .insert(image_id.clone(), result.url.clone());
                            self.begin_image_fade(cx, image_id);
                        }
                    }
                    crate::shop_portal::notify_shop_portal_image_result(
                        &shop_portal,
                        &result.url,
                        true,
                    );
                    crate::list_portals::notify_bag_portal_image_result(&bag_portal, &result.url);
                    crate::list_portals::notify_wishlist_portal_image_result(
                        &wishlist_portal,
                        &result.url,
                    );
                    crate::list_portals::notify_shoes_portal_image_result(
                        &shoes_portal,
                        &result.url,
                    );
                    match self.route.as_ref() {
                        Some(routes::Route::Shop) => dirty_shop = true,
                        Some(routes::Route::Checkout) => dirty_bag = true,
                        Some(routes::Route::Wishlist) => dirty_wishlist = true,
                        Some(routes::Route::Shoes) => dirty_shoes = true,
                        _ => {}
                    }
                }
                Ok(_) => {
                    crate::shop_portal::notify_shop_portal_image_result(
                        &shop_portal,
                        &result.url,
                        false,
                    );
                    crate::list_portals::notify_bag_portal_image_result(&bag_portal, &result.url);
                    crate::list_portals::notify_wishlist_portal_image_result(
                        &wishlist_portal,
                        &result.url,
                    );
                    crate::list_portals::notify_shoes_portal_image_result(
                        &shoes_portal,
                        &result.url,
                    );
                    for image_id in targets {
                        self.image_targets.remove(&image_id);
                    }
                }
                Err(_) => {
                    crate::shop_portal::notify_shop_portal_image_result(
                        &shop_portal,
                        &result.url,
                        false,
                    );
                    crate::list_portals::notify_bag_portal_image_result(&bag_portal, &result.url);
                    crate::list_portals::notify_wishlist_portal_image_result(
                        &wishlist_portal,
                        &result.url,
                    );
                    crate::list_portals::notify_shoes_portal_image_result(
                        &shoes_portal,
                        &result.url,
                    );
                    let product_hero_failed =
                        matches!(&self.route, Some(routes::Route::Product(_)))
                            && targets
                                .iter()
                                .any(|image_id| image_id == ids!(product_page_image));
                    let catalogue_failed = matches!(&self.route, Some(routes::Route::Shop));
                    for image_id in targets {
                        self.image_targets.remove(&image_id);
                        self.loaded_image_urls.remove(&image_id);
                    }
                    if catalogue_failed {
                        self.set_label_if_changed(
                            cx,
                            ids!(shop_portal_status),
                            "Some product images could not load. Check your connection and retry.",
                        );
                    }
                    if product_hero_failed {
                        self.ui.label(cx, ids!(product_action_status)).set_text(
                            cx,
                            "This image could not load. Check your connection and try again.",
                        );
                    }
                }
            }
        }
        // Batch redraw once per affected portal instead of once per decoded image.
        if dirty_shop {
            let shop_portal = self.ui.widget(cx, ids!(shop_grid_portal));
            shop_portal.redraw(cx);
            self.request_motion_frame(cx);
        }
        if dirty_bag {
            self.ui.widget(cx, ids!(bag_items_portal)).redraw(cx);
        }
        if dirty_wishlist {
            self.ui.widget(cx, ids!(wishlist_items_portal)).redraw(cx);
        }
        if dirty_shoes {
            self.ui.widget(cx, ids!(shoes_grid_portal_view)).redraw(cx);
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
                } if self.is_shoes_request(&filters) => {
                    self.load_watchdog.shoes = None;
                    self.shoes_loading = false;
                    self.shoes_loading_page = None;
                    self.shoes_loaded = true;
                    self.shoes_error = None;
                    self.shoes_page = response.page.max(1);
                    self.shoes_total = response.total;
                    let incoming_empty = response.items.is_empty();
                    let added = crate::app::screens::catalogue::append_unique_products(
                        &mut self.shoes_items,
                        None,
                        response.items,
                        false,
                    );
                    let fetched_up_to = u64::from(response.page.max(1))
                        .saturating_mul(u64::from(crate::app::screens::shoes::SHOES_PAGE_SIZE));
                    if !incoming_empty && added == 0 && fetched_up_to < self.shoes_total {
                        self.request_shoes_page(cx, self.shoes_page.saturating_add(1));
                        continue;
                    }
                    self.render_shoes(cx);
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_shoes_request(&filters) => {
                    self.load_watchdog.shoes = None;
                    self.shoes_loading = false;
                    self.shoes_loading_page = None;
                    self.shoes_loaded = false;
                    self.shoes_error = Some(error);
                    self.render_shoes(cx);
                }
                data::DataEvent::Products {
                    filters,
                    result: Ok(response),
                } if self.is_home_category_request(&filters) => {
                    self.load_watchdog.home_category = None;
                    self.home_category_loading_slug = None;
                    if response.items.is_empty()
                        && self.home_category_tried_slugs.len() < self.catalogue_categories.len()
                    {
                        self.request_home_category_products(cx);
                        continue;
                    }
                    let hide_sold_out = self.persistent_state.settings.hide_out_of_stock;
                    self.home_category_items = response
                        .items
                        .into_iter()
                        .filter(|product| !hide_sold_out || product.stock > 0)
                        .take(crate::app::screens::catalogue::HOME_CATEGORY_PREVIEW_COUNT)
                        .collect();
                    self.home_category_loaded = true;
                    if !self.home_category_items.is_empty() {
                        self.persistent_state.last_home_category = self.home_category_slug.clone();
                        self.persist_state();
                    }
                    self.render_home_category_products(cx);
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_home_category_request(&filters) => {
                    self.load_watchdog.home_category = None;
                    self.home_category_loading_slug = None;
                    self.home_category_loaded = true;
                    self.ui
                        .label(cx, ids!(home_category_subtitle))
                        .set_text(cx, &format!("Category spotlight unavailable: {error}"));
                    self.render_home_category_products(cx);
                }
                data::DataEvent::Products {
                    filters,
                    result: Ok(response),
                } if self.is_home_dress_request(&filters) => {
                    self.load_watchdog.home_dress = None;
                    if response.items.is_empty() && filters.page.unwrap_or(1) > 1 {
                        self.home_showcase_page = None;
                        self.request_home_showcase_page(cx, 1);
                        continue;
                    }
                    self.home_showcase_page = None;
                    let seed = self.ensure_launch_seed();
                    let hide_sold_out = self.persistent_state.settings.hide_out_of_stock;
                    let mut pool: Vec<_> = response
                        .items
                        .into_iter()
                        .filter(|product| !hide_sold_out || product.stock > 0)
                        .collect();
                    crate::app::screens::catalogue::shuffle_with_seed(&mut pool, seed);
                    let featured = pool.first().cloned();
                    self.home_dress_items = if pool.len() > 4 {
                        pool.into_iter().skip(1).take(4).collect()
                    } else {
                        pool
                    };
                    self.home_dress_loaded = true;
                    self.featured_slug = featured.as_ref().map(|product| product.slug.clone());
                    self.featured_product = featured.clone();
                    self.render_featured_product(cx, featured.as_ref());
                    self.render_home_dress_products(cx);
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_home_dress_request(&filters) => {
                    self.load_watchdog.home_dress = None;
                    self.home_showcase_page = None;
                    self.home_dress_loaded = true;
                    self.ui
                        .label(cx, ids!(home_dress_status))
                        .set_text(cx, &format!("Featured picks unavailable: {error}"));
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
                    self.load_watchdog.shop = None;
                    self.catalogue_loading_page = None;
                    self.catalogue_retry_page = None;
                    self.ui
                        .widget(cx, ids!(shop_portal_retry_button))
                        .set_visible(cx, false);
                    self.catalogue_page = response.page.max(1);
                    self.catalogue_total = response.total;
                    let hide_sold_out = self.persistent_state.settings.hide_out_of_stock;
                    let incoming_empty = response.items.is_empty();
                    let added = crate::app::screens::catalogue::append_unique_products(
                        &mut self.catalogue_items,
                        Some(&mut self.catalogue_products),
                        response.items,
                        hide_sold_out,
                    );
                    let total = self.catalogue_total as usize;
                    let fetched_up_to = u64::from(response.page.max(1)).saturating_mul(u64::from(
                        crate::app::screens::catalogue::CATALOGUE_PAGE_SIZE,
                    ));
                    if !incoming_empty && added == 0 && fetched_up_to < self.catalogue_total {
                        self.request_catalogue_page(cx, self.catalogue_page.saturating_add(1));
                        continue;
                    }
                    self.render_catalogue_products(cx);
                    let loaded = self.catalogue_items.len();
                    let active_search = self.active_search_query();
                    let status = if loaded == 0 {
                        if let Some(query) = active_search.as_deref() {
                            format!(
                                "No products matched \"{query}\". Try another search or clear it."
                            )
                        } else if self.selected_category.is_some() {
                            "No products match this category. Choose ALL or another category."
                                .to_owned()
                        } else {
                            "No products are available in the live catalogue right now.".to_owned()
                        }
                    } else if let Some(query) = active_search.as_deref() {
                        format!("Showing {loaded} of {total} results for \"{query}\".")
                    } else if loaded >= total || fetched_up_to >= self.catalogue_total {
                        if hide_sold_out && loaded < total {
                            format!("Showing {loaded} in-stock pieces (of {total} in catalogue).")
                        } else {
                            format!("Showing all {loaded} pieces from the live catalogue.")
                        }
                    } else {
                        format!("Showing {loaded} of {total} pieces · scroll to keep exploring")
                    };
                    self.set_label_if_changed(cx, ids!(shop_portal_status), &status);
                }
                data::DataEvent::Products {
                    filters,
                    result: Err(error),
                } if self.is_current_catalogue_request(&filters) => {
                    self.load_watchdog.shop = None;
                    self.catalogue_loading_page = None;
                    self.ui
                        .view(cx, ids!(shop_portal_loading_skeleton))
                        .set_visible(cx, false);
                    self.ui
                        .widget(cx, ids!(shop_grid_portal))
                        .set_visible(cx, true);
                    for skeleton_id in [ids!(shop_skeleton_0), ids!(shop_skeleton_1)] {
                        let skeleton = self.ui.widget(cx, skeleton_id);
                        crate::ui::set_fireflies_active(cx, &skeleton, false);
                    }
                    self.catalogue_retry_page = Some(filters.page.unwrap_or(1));
                    self.ui
                        .widget(cx, ids!(shop_portal_retry_button))
                        .set_visible(cx, matches!(&self.route, Some(routes::Route::Shop)));
                    let status = if self.catalogue_items.is_empty() {
                        format!("Catalogue unavailable: {error}")
                    } else {
                        format!("Could not load more products: {error}. Scroll to retry.")
                    };
                    self.set_label_if_changed(cx, ids!(shop_portal_status), &status);
                }
                data::DataEvent::Product {
                    slug,
                    result: Ok(mut product),
                } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) =>
                {
                    self.load_watchdog.product = None;
                    product.images.sort_by_key(|image| image.position);
                    let same_product = self
                        .current_product
                        .as_ref()
                        .is_some_and(|prev| prev.slug == slug || prev.id == product.id);
                    let same_images = same_product
                        && self.current_product.as_ref().is_some_and(|prev| {
                            prev.images.len() == product.images.len()
                                && prev
                                    .images
                                    .iter()
                                    .zip(product.images.iter())
                                    .all(|(a, b)| a.url == b.url)
                        });
                    if same_product {
                        self.product_image_index = self
                            .product_image_index
                            .min(product.images.len().saturating_sub(1));
                    } else {
                        self.selected_product_size = self.default_size_for_product(&product);
                        self.product_image_index = 0;
                        self.product_quantity = 1;
                        self.product_fit_open = false;
                        self.product_auth_open = false;
                        self.pdp_last_pincode.clear();
                        self.notify_me_seq.invalidate();
                        self.ui
                            .label(cx, ids!(product_action_status))
                            .set_text(cx, "");
                        self.set_label_if_changed(
                            cx,
                            ids!(product_delivery_status),
                            "Enter a 6-digit PIN code to check delivery and COD availability.",
                        );
                        self.set_label_if_changed(
                            cx,
                            ids!(product_notify_status),
                            "Get notified when this piece returns.",
                        );
                    }
                    self.record_recently_viewed(cx, &product);
                    self.current_product = Some(product);
                    self.render_product(cx);
                    if !same_images {
                        self.load_product_gallery(cx);
                    }
                    self.render_related_products(cx);
                }
                data::DataEvent::Product {
                    slug,
                    result: Err(error),
                } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) =>
                {
                    self.load_watchdog.product = None;
                    let has_cached = self
                        .current_product
                        .as_ref()
                        .is_some_and(|product| product.slug == slug || product.id == slug);
                    if !has_cached {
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
                }
                data::DataEvent::Categories(Ok(categories)) => {
                    self.catalogue_categories = categories;
                    self.render_category_buttons(cx);
                    self.request_home_category_products(cx);
                    if matches!(&self.route, Some(routes::Route::Shoes)) {
                        self.request_shoes_products(cx);
                    }
                }
                data::DataEvent::Categories(Err(error)) => {
                    self.home_category_loaded = true;
                    self.ui
                        .label(cx, ids!(home_category_subtitle))
                        .set_text(cx, &format!("Category spotlight unavailable: {error}"));
                    self.set_label_if_changed(
                        cx,
                        ids!(shop_portal_status),
                        &format!("Category filters unavailable: {error}"),
                    );
                    if !self.shoes_loaded && self.catalogue_categories.is_empty() {
                        self.shoes_error = Some(error);
                        self.render_shoes(cx);
                    }
                }
                data::DataEvent::Topics(Ok(topics)) => {
                    self.load_watchdog.reality_topics = None;
                    self.reality_topics = topics;
                    self.sync_reality_topics_portal(cx);
                }
                data::DataEvent::Topics(Err(error)) => {
                    self.load_watchdog.reality_topics = None;
                    let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
                    crate::list_portals::set_reality_topics_state(
                        cx,
                        &portal,
                        self.reality_topics.clone(),
                        format!("Reality topics unavailable: {error}"),
                        self.reality_mascot_status_text.clone(),
                        self.persistent_state.settings.mascots_enabled,
                        self.persistent_state.settings.reduced_motion,
                        matches!(
                            &self.route,
                            Some(routes::Route::Reality | routes::Route::Topics)
                        ),
                    );
                }
                data::DataEvent::Concepts {
                    filters,
                    result: Ok(response),
                } if self.is_current_concepts_request(&filters) => {
                    self.load_watchdog.reality_concepts = None;
                    self.reality_concepts_loading_page = None;
                    self.reality_concept_page = response.page.max(1);
                    self.reality_concept_total = response.total;
                    let incoming_empty = response.items.is_empty();
                    let added = crate::app::screens::reality::append_unique_concepts(
                        &mut self.reality_concepts,
                        response.items,
                    );
                    let fetched_up_to = u64::from(response.page.max(1)).saturating_mul(u64::from(
                        crate::app::screens::reality::CONCEPTS_PAGE_SIZE,
                    ));
                    if !incoming_empty && added == 0 && fetched_up_to < self.reality_concept_total {
                        self.request_concept_page(cx, self.reality_concept_page.saturating_add(1));
                        continue;
                    }
                    self.sync_reality_concepts_portal(cx);
                }
                data::DataEvent::Concepts {
                    filters,
                    result: Err(error),
                } if self.is_current_concepts_request(&filters) => {
                    self.load_watchdog.reality_concepts = None;
                    self.reality_concepts_loading_page = None;
                    self.set_label_if_changed(
                        cx,
                        ids!(concept_status),
                        &format!("Concepts unavailable: {error}"),
                    );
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
                data::DataEvent::SignedIn {
                    seq,
                    result: Ok(user),
                }
                | data::DataEvent::SignedUp {
                    seq,
                    result: Ok(user),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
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
                    let profile_seq = self.profile_seq.advance();
                    if let Some(worker) = self.data.as_ref() {
                        let _ = worker.profile(profile_seq);
                    }
                }
                data::DataEvent::SignedIn {
                    seq,
                    result: Err(error),
                }
                | data::DataEvent::SignedUp {
                    seq,
                    result: Err(error),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
                    self.ui
                        .view(cx, ids!(account_auth_panel))
                        .set_visible(cx, true);
                    self.ui
                        .label(cx, ids!(account_auth_status))
                        .set_text(cx, &error);
                }
                data::DataEvent::Account {
                    seq,
                    result: Ok(user),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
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
                    let profile_seq = self.profile_seq.advance();
                    if let Some(worker) = self.data.as_ref() {
                        let _ = worker.profile(profile_seq);
                    }
                }
                data::DataEvent::Account {
                    seq,
                    result: Err(error),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
                    self.account_user = None;
                    self.account_profile_ready = false;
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
                data::DataEvent::Profile {
                    seq,
                    result: Ok(profile),
                } => {
                    if !self.profile_seq.is_current(seq) {
                        continue;
                    }
                    self.account_profile_ready = !profile.address_line_1.trim().is_empty();
                    self.saved_profile = Some(profile.clone());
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
                data::DataEvent::Profile {
                    seq,
                    result: Err(error),
                } => {
                    if !self.profile_seq.is_current(seq) {
                        continue;
                    }
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, &format!("Address not loaded: {error}"));
                }
                data::DataEvent::ProfileSaved {
                    seq,
                    result: Ok(profile),
                } => {
                    if !self.profile_seq.is_current(seq) {
                        continue;
                    }
                    self.account_profile_ready = !profile.address_line_1.trim().is_empty();
                    self.saved_profile = Some(profile);
                    self.checkout_prefilled = false;
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, "Address saved to your FSOCIETY account.");
                }
                data::DataEvent::ProfileSaved {
                    seq,
                    result: Err(error),
                } => {
                    if !self.profile_seq.is_current(seq) {
                        continue;
                    }
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, &format!("Address could not be saved: {error}"));
                }
                data::DataEvent::SignedOut {
                    seq,
                    result: Ok(()),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
                    self.order_lookup_seq.invalidate();
                    self.profile_seq.invalidate();
                    self.forgot_password_seq.invalidate();
                    self.account_user = None;
                    self.saved_profile = None;
                    self.account_profile_ready = false;
                    self.checkout_prefilled = false;
                    self.tracked_order = None;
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
                data::DataEvent::SignedOut {
                    seq,
                    result: Err(error),
                } => {
                    if !self.auth_seq.is_current(seq) {
                        continue;
                    }
                    self.ui
                        .label(cx, ids!(account_profile_status))
                        .set_text(cx, &format!("Could not sign out: {error}"));
                }
                data::DataEvent::Serviceability { pincode, result } => match result {
                    Ok(info) => {
                        let summary =
                            crate::app::screens::checkout::format_serviceability_summary(&info);
                        if pincode == self.checkout_last_pincode {
                            self.checkout_serviceability = Some(info);
                            self.set_label_if_changed(
                                cx,
                                ids!(checkout_serviceability_status),
                                &summary,
                            );
                            if matches!(&self.route, Some(routes::Route::Payment)) {
                                self.render_payment(cx);
                            }
                        }
                        if pincode == self.pdp_last_pincode
                            && matches!(&self.route, Some(routes::Route::Product(_)))
                        {
                            self.set_label_if_changed(cx, ids!(product_delivery_status), &summary);
                        }
                    }
                    Err(error) => {
                        let msg = format!("Could not check PIN {pincode}: {error}");
                        if pincode == self.checkout_last_pincode {
                            self.checkout_serviceability = None;
                            self.set_label_if_changed(
                                cx,
                                ids!(checkout_serviceability_status),
                                &msg,
                            );
                            if matches!(&self.route, Some(routes::Route::Payment)) {
                                self.render_payment(cx);
                            }
                        }
                        if pincode == self.pdp_last_pincode
                            && matches!(&self.route, Some(routes::Route::Product(_)))
                        {
                            self.set_label_if_changed(cx, ids!(product_delivery_status), &msg);
                        }
                    }
                },
                data::DataEvent::PromoValidated { seq, result } => {
                    if !self.promo_seq.is_current(seq)
                        || self.persistent_state.cart.items.is_empty()
                    {
                        continue;
                    }
                    match result {
                        Ok(resp) => {
                            let message = if resp.message.trim().is_empty() {
                                if resp.valid {
                                    "Promo code applied.".to_owned()
                                } else {
                                    "Promo code is not valid for this order.".to_owned()
                                }
                            } else {
                                resp.message.clone()
                            };
                            if resp.valid {
                                self.checkout_promo_applied_code =
                                    resp.code.clone().or_else(|| {
                                        let raw = self
                                            .ui
                                            .text_input(cx, ids!(checkout_promo_input))
                                            .text()
                                            .trim()
                                            .to_owned();
                                        (!raw.is_empty()).then_some(raw)
                                    });
                                self.checkout_promo = Some(resp);
                            } else {
                                self.checkout_promo = None;
                                self.checkout_promo_applied_code = None;
                            }
                            self.set_label_if_changed(cx, ids!(checkout_promo_status), &message);
                            if matches!(&self.route, Some(routes::Route::Payment)) {
                                self.render_payment(cx);
                            }
                        }
                        Err(error) => {
                            self.checkout_promo = None;
                            self.checkout_promo_applied_code = None;
                            self.set_label_if_changed(
                                cx,
                                ids!(checkout_promo_status),
                                &format!("Promo check failed: {error}"),
                            );
                            if matches!(&self.route, Some(routes::Route::Payment)) {
                                self.render_payment(cx);
                            }
                        }
                    }
                }
                data::DataEvent::OrderCreated(result) => {
                    self.checkout_submitting = false;
                    match result {
                        Ok(response) => {
                            let order = response.order;
                            self.persistent_state.last_order_number =
                                Some(order.order_number.clone());
                            if let Some(email) = self.checkout_last_email.take() {
                                self.persistent_state.last_order_email = Some(email);
                            } else if let Some(user) = self.account_user.as_ref() {
                                self.persistent_state.last_order_email = Some(user.email.clone());
                            }
                            self.persistent_state.cart.items.clear();
                            self.last_removed_bag = None;
                            self.reset_checkout_attempt();
                            self.confirmed_order = Some(order);
                            self.persist_state();
                            self.set_label_if_changed(cx, ids!(checkout_status), "");
                            self.render_bag(cx);
                            self.render_payment(cx);
                        }
                        Err(error) => {
                            self.set_label_if_changed(
                                cx,
                                ids!(checkout_status),
                                &format!("Order could not be placed: {error}"),
                            );
                            if matches!(&self.route, Some(routes::Route::Payment)) {
                                self.render_payment(cx);
                            }
                        }
                    }
                }
                data::DataEvent::OrderLoaded {
                    seq,
                    order_number,
                    result,
                } => {
                    if !self.order_lookup_seq.is_current(seq) {
                        continue;
                    }
                    match result {
                        Ok(order) => {
                            self.tracked_order = Some(order);
                            self.set_label_if_changed(cx, ids!(order_track_status), "");
                            self.render_order_track(cx);
                        }
                        Err(error) => {
                            self.tracked_order = None;
                            let msg = if error.contains("404") {
                                format!(
                                    "Order {order_number} was not found for that email address."
                                )
                            } else {
                                format!("Could not load order: {error}")
                            };
                            self.set_label_if_changed(cx, ids!(order_track_status), &msg);
                            self.render_order_track(cx);
                        }
                    }
                }
                data::DataEvent::NotifyMeSubmitted { seq, slug, result } => {
                    if !self.notify_me_seq.is_current(seq) {
                        continue;
                    }
                    let is_current = self
                        .current_product
                        .as_ref()
                        .is_some_and(|p| p.slug == slug);
                    if is_current {
                        let msg = match result {
                            Ok(resp) if !resp.message.trim().is_empty() => resp.message,
                            Ok(_) => {
                                "We'll notify you when this piece is back in stock.".to_owned()
                            }
                            Err(error) => format!("Could not subscribe: {error}"),
                        };
                        self.set_label_if_changed(cx, ids!(product_notify_status), &msg);
                    }
                }
                data::DataEvent::ForgotPasswordSubmitted { seq, result } => {
                    if !self.forgot_password_seq.is_current(seq) {
                        continue;
                    }
                    let msg = match result {
                        Ok(resp) if !resp.message.trim().is_empty() => resp.message,
                        _ => "If an account exists for this email, reset instructions have been sent."
                            .to_owned(),
                    };
                    self.set_label_if_changed(cx, ids!(account_auth_status), &msg);
                }
                data::DataEvent::WorkerError(error) => match self.route.as_ref() {
                    Some(routes::Route::Home | routes::Route::Shop) => {
                        self.set_label_if_changed(cx, ids!(shop_portal_status), &error);
                    }
                    Some(routes::Route::Reality | routes::Route::Topics) => {
                        let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
                        crate::list_portals::set_reality_topics_state(
                            cx,
                            &portal,
                            self.reality_topics.clone(),
                            error,
                            self.reality_mascot_status_text.clone(),
                            self.persistent_state.settings.mascots_enabled,
                            self.persistent_state.settings.reduced_motion,
                            true,
                        );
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
        if matches!(event, Event::Scroll(_)) || self.is_page_transitioning() {
            crate::kicks_fx::notify_scroll_activity(Cx::monotonic_now());
            self.schedule_ambient_resume();
        }
        if let Event::BackPressed { handled } = event {
            if !handled.get() && self.navigate_back(cx) {
                handled.set(true);
            }
        }
        if let Some(next) = self.next_frame.is_event(event) {
            if let Some(prev) = self.perf_last_frame_at {
                let dt_ms = (next.time - prev) * 1000.0;
                if dt_ms > 0.0 && dt_ms < 250.0 {
                    self.perf_frames.record_ms(dt_ms);
                    if let Some(new_tier) = self.glass_governor.record_frame(dt_ms, next.time) {
                        self.apply_glass_quality_tier(cx, new_tier);
                    }
                }
            }
            self.perf_last_frame_at = Some(next.time);
            let home_visible = matches!(
                &self.route,
                Some(routes::Route::Home | routes::Route::Shop | routes::Route::Shoes)
            );
            let mut animation_active = false;

            if matches!(&self.route, Some(routes::Route::Shop)) {
                let shop_portal = self.ui.widget(cx, ids!(shop_grid_portal));
                if crate::shop_portal::shop_portal_has_active_fades(&shop_portal)
                    && crate::shop_portal::tick_shop_portal_fades(cx, &shop_portal, next.time)
                {
                    animation_active = true;
                }
            }

            if !self.active_image_fades.is_empty() {
                let now = Cx::monotonic_now();
                let dur = fsociety_fx::tokens::IMAGE_CROSSFADE.duration_ms as f64 / 1000.0;
                let reduced = self.persistent_state.settings.reduced_motion;
                let mut completed = Vec::new();
                let updates: Vec<(Vec<LiveId>, f32)> = self
                    .active_image_fades
                    .iter()
                    .map(|(id, started)| {
                        let p = if reduced || dur <= 0.0 {
                            1.0
                        } else {
                            ((now - *started) / dur).clamp(0.0, 1.0) as f32
                        };
                        let eased = fsociety_fx::fast_out_slow_in(p);
                        if p >= 1.0 {
                            completed.push(id.clone());
                        }
                        (id.clone(), eased)
                    })
                    .collect();
                for (id, alpha) in updates {
                    self.set_image_opacity(cx, &id, alpha);
                }
                self.active_image_fades
                    .retain(|(id, _)| !completed.contains(id));
                if !self.active_image_fades.is_empty() {
                    animation_active = true;
                }
            }

            self.motion
                .set_reduced_motion(self.persistent_state.settings.reduced_motion);
            if !self.motion.is_idle() {
                let dt = self
                    .motion_last_time
                    .map(|prev| (next.time - prev) as f32)
                    .unwrap_or(1.0 / 60.0)
                    .clamp(0.0, fsociety_fx::MAX_FRAME_DT);
                self.motion_last_time = Some(next.time);
                let still_moving = self.motion.tick(dt);
                if let Some(go) = self.motion.value(MOTION_GALLERY_OFFSET) {
                    if self.gallery_drag.is_some()
                        || self
                            .motion
                            .get(MOTION_GALLERY_OFFSET)
                            .is_some_and(|m| !m.is_settled() || m.value().abs() > 0.01)
                    {
                        self.apply_gallery_offset(cx, go);
                    }
                }
                let active_tab_idx = crate::dock::tab_to_index(self.navigation.active_tab()) as f32;
                if let Some(anim_pos) = self.motion.value(MOTION_DOCK_PILL) {
                    let target_pos = self
                        .motion
                        .get(MOTION_DOCK_PILL)
                        .map(|m| m.target())
                        .unwrap_or(active_tab_idx);
                    let dock_widget = self.ui.widget(cx, ids!(floating_navbar_bar));
                    crate::dock::sync_dock_state(cx, &dock_widget, anim_pos, target_pos, 0, 1.0);
                }
                if let Some(badge_scale) = self.motion.value(MOTION_BAG_BADGE) {
                    self.apply_bag_badge_scale(cx, badge_scale);
                }
                if let Some(press_scale) = self.motion.value(MOTION_PRESS_SCALE) {
                    if let Some(target) = self.press_target.as_ref() {
                        self.apply_press_scale(cx, target, press_scale);
                    }
                    let settled = self
                        .motion
                        .get(MOTION_PRESS_SCALE)
                        .is_some_and(|m| m.is_settled() && (m.value() - 1.0).abs() < 0.002);
                    if settled {
                        if let Some(target) = self.press_target.take() {
                            self.apply_press_scale(cx, &target, 1.0);
                        }
                    }
                }
                if let Some(scroll_x) = self.scroll_top_x {
                    if let Some(scroll_y) = self.motion.value(MOTION_SCROLL_TOP) {
                        self.ui
                            .widget(cx, ids!(catalogue_content))
                            .set_scroll_pos(cx, dvec2(scroll_x, scroll_y as f64));
                    }
                    if self
                        .motion
                        .get(MOTION_SCROLL_TOP)
                        .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        self.scroll_top_x = None;
                    }
                }
                if self.is_page_transitioning() {
                    if let Some(fade_v) = self.motion.value(MOTION_PAGE_FADE) {
                        let veil = self.ui.widget(cx, ids!(page_transition_veil));
                        crate::transitions::set_scrim_rgba(cx, &veil, fsociety_theme::VOID, fade_v);
                    }
                    if let Some(dl) = self.view_draw_list_id(cx, ids!(catalogue_content)) {
                        let p = self.motion.value(MOTION_PAGE_FADE).unwrap_or(0.0);
                        let s = if matches!(self.page_fade_phase, Some(PageFadePhase::Entering)) {
                            0.96 + 0.04 * (1.0 - p)
                        } else {
                            1.0
                        };
                        let rect = self.ui.widget(cx, ids!(catalogue_content)).area().rect(cx);
                        let mat = crate::dock::scale_about_center(rect, s, s);
                        crate::dock::set_draw_list_transform(cx, dl, &mat);
                    }
                    if self
                        .motion
                        .get(MOTION_PAGE_FADE)
                        .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        if matches!(self.page_fade_phase, Some(PageFadePhase::Exiting { .. })) {
                            self.advance_page_fade_midpoint(cx);
                            animation_active = true;
                        } else {
                            self.finish_page_fade(cx);
                        }
                    }
                }
                if self.product_flight.is_some() {
                    if let Some(fp) = self.motion.value(MOTION_PRODUCT_FLIGHT) {
                        self.apply_product_flight(cx, fp);
                    }
                    if self
                        .motion
                        .get(MOTION_PRODUCT_FLIGHT)
                        .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        self.finish_product_flight(cx);
                    }
                }
                if let Some(sp) = self.motion.value(MOTION_SEARCH_PROGRESS) {
                    if self.search_open || sp > 0.002 {
                        self.apply_search_visual(cx, sp);
                    }
                    if self.search_open && self.search_focus_pending {
                        self.search_focus_pending = false;
                        self.ui
                            .text_input(cx, ids!(search_input))
                            .take_key_focus(cx);
                    }
                    if !self.search_open
                        && self
                            .motion
                            .get(MOTION_SEARCH_PROGRESS)
                            .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        self.ui
                            .widget(cx, ids!(search_panel))
                            .set_visible(cx, false);
                        self.ui
                            .widget(cx, ids!(search_scrim))
                            .set_visible(cx, false);
                    }
                }
                if let Some(shp) = self.motion.value(MOTION_SHEET_PROGRESS) {
                    if self.sheet_open || shp > 0.002 {
                        self.apply_sheet_visual(cx, shp);
                    }
                    if !self.sheet_open
                        && self
                            .motion
                            .get(MOTION_SHEET_PROGRESS)
                            .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        self.ui
                            .view(cx, ids!(bottom_sheet_overlay))
                            .set_visible(cx, false);
                    }
                }
                if let Some(bbp) = self.motion.value(MOTION_BUY_BAR_PROGRESS) {
                    self.apply_buy_bar_visual(cx, bbp);
                    if !matches!(&self.route, Some(routes::Route::Product(_)))
                        && self
                            .motion
                            .get(MOTION_BUY_BAR_PROGRESS)
                            .is_some_and(fsociety_fx::MotionValue::is_settled)
                    {
                        self.ui
                            .view(cx, ids!(product_sticky_buy_bar))
                            .set_visible(cx, false);
                    }
                }
                if still_moving {
                    animation_active = true;
                } else {
                    self.motion_last_time = None;
                }
            } else {
                self.motion_last_time = None;
            }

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
            } else {
                self.hero_decrypt_pending = false;
                self.hero_decrypt_started = None;
            }

            if let Some(until) = self.product_cop_until {
                if matches!(&self.route, Some(routes::Route::Product(_))) {
                    if Cx::monotonic_now() < until {
                        animation_active = true;
                    } else {
                        self.product_cop_until = None;
                        self.render_product(cx);
                    }
                } else {
                    self.product_cop_until = None;
                }
            }

            crate::perf::set_loop_active(crate::perf::LOOP_APP_MOTION, animation_active);
            #[cfg(debug_assertions)]
            if self.perf_frames.hud_due(next.time) {
                let summary = self.perf_frames.summary();
                let img_stats = self
                    .image_loader
                    .as_ref()
                    .map(images::ImageLoader::stats)
                    .unwrap_or_default();
                let hud = crate::perf::format_hud_line(
                    summary,
                    img_stats,
                    crate::perf::backdrop_label(),
                    crate::perf::active_loops(),
                );
                self.set_label_if_changed(cx, ids!(debug_perf_hud), &hud);
            }
            if !animation_active {
                self.perf_last_frame_at = None;
            }
            self.next_frame = if animation_active {
                cx.new_next_frame()
            } else {
                NextFrame::default()
            };
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        self.handle_dock_and_press_event(cx, event);
        // Track passive card/gallery/wordmark taps strictly after the UI tree
        // handles pointer events without calling event.hits on passive Views,
        // so Makepad's ScrollBar stays in ScrollDirection::Free on every swipe.
        for release in self.collect_pointer_releases(event) {
            if !self.is_over_floating_chrome(cx, &release) {
                if let Some(route) = self.catalogue_image_tap(cx, &release) {
                    if let routes::Route::Product(ref slug) = route {
                        if let Some(product) = self.find_cached_product(slug) {
                            if let Some(img_url) = product
                                .images
                                .iter()
                                .min_by_key(|i| i.position)
                                .map(|i| i.url.clone())
                            {
                                let card_rect = Rect {
                                    pos: release.abs_start - dvec2(90.0, 120.0),
                                    size: dvec2(180.0, 240.0),
                                };
                                self.start_product_flight(cx, card_rect, img_url);
                            }
                        }
                    }
                    self.navigate_to(cx, route);
                }
                if let Some(index) = self.product_thumbnail_tap(cx, &release) {
                    self.product_image_index = index;
                    self.load_product_gallery(cx);
                    let stage = self.ui.widget(cx, ids!(product_stage_bg));
                    crate::kicks_fx::trigger_product_stage_flash(cx, &stage);
                } else if let Some(index) = self.product_gallery_swipe(cx, &release) {
                    self.product_image_index = index;
                    self.load_product_gallery(cx);
                    let stage = self.ui.widget(cx, ids!(product_stage_bg));
                    crate::kicks_fx::trigger_product_stage_flash(cx, &stage);
                }
            }
            if release.is_tap_in(self.ui.widget(cx, ids!(app_wordmark)).area().rect(cx)) {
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
        if matches!(
            event,
            Event::TouchUpdate(_) | Event::Scroll(_) | Event::MouseUp(_) | Event::Signal
        ) {
            self.maybe_load_more_products(cx);
            self.maybe_load_more_shoes(cx);
            self.maybe_load_more_concepts(cx);
        }
    }
}

pub(in crate::app) fn restorable_route(path: &str) -> Option<routes::Route> {
    let route = routes::Route::parse(path);
    match route {
        routes::Route::Payment
        | routes::Route::NotFound(_)
        | routes::Route::SignIn
        | routes::Route::SignUp
        | routes::Route::AccountSetup => None,
        other => Some(other),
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

#[cfg(test)]
mod tests {
    use super::decrypt_hero_text;
    use super::formatting::{
        format_bag_subtotal, format_concept_detail, format_product_card, product_sizes_for_category,
    };
    use crate::routes;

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
            slug: None,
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
    fn bag_line_max_quantity_respects_combined_stock_across_sizes() {
        let items = vec![
            fsociety_store::CartItem {
                id: "p1:S".into(),
                product_id: "p1".into(),
                slug: Some("dress-p1".into()),
                name: "Dress".into(),
                price: "500.00".into(),
                currency: "INR".into(),
                image: None,
                quantity: 2,
                category_slug: "dress".into(),
                category_name: "Dress".into(),
                size: Some(fsociety_store::ProductSize::S),
            },
            fsociety_store::CartItem {
                id: "p1:M".into(),
                product_id: "p1".into(),
                slug: Some("dress-p1".into()),
                name: "Dress".into(),
                price: "500.00".into(),
                currency: "INR".into(),
                image: None,
                quantity: 3,
                category_slug: "dress".into(),
                category_name: "Dress".into(),
                size: Some(fsociety_store::ProductSize::M),
            },
        ];
        let max_s = crate::app::screens::bag::max_quantity_for_bag_line("p1", 2, &items, Some(6));
        assert_eq!(max_s, 3);
        let uncapped = crate::app::screens::bag::max_quantity_for_bag_line("p1", 2, &items, None);
        assert_eq!(uncapped, 99);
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

    #[test]
    fn launch_shuffle_varies_home_order_for_distinct_seeds() {
        let mut first = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut second = first;
        crate::app::screens::catalogue::shuffle_with_seed(&mut first, 11);
        crate::app::screens::catalogue::shuffle_with_seed(&mut second, 29);
        assert_ne!(first, second);
        first.sort_unstable();
        second.sort_unstable();
        assert_eq!(first, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(second, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn home_category_picker_rotates_away_from_previous_launch() {
        let categories = vec![
            fsociety_api::Category {
                id: "1".into(),
                name: "Dress".into(),
                slug: "dress".into(),
            },
            fsociety_api::Category {
                id: "2".into(),
                name: "Saree".into(),
                slug: "saree".into(),
            },
            fsociety_api::Category {
                id: "3".into(),
                name: "Tops".into(),
                slug: "tops".into(),
            },
        ];
        for seed in 0..20 {
            let index = crate::app::screens::catalogue::choose_home_category_index(
                &categories,
                &[],
                Some("dress"),
                seed,
            )
            .unwrap();
            assert_ne!(categories[index].slug, "dress");
        }
        let excluded = vec!["saree".to_owned(), "tops".to_owned()];
        let fallback = crate::app::screens::catalogue::choose_home_category_index(
            &categories,
            &excluded,
            Some("dress"),
            0,
        );
        assert_eq!(fallback, Some(0));
    }

    #[test]
    fn footwear_category_slug_and_filters_behave_consistently() {
        let categories = vec![
            fsociety_api::Category {
                id: "1".into(),
                name: "Dress".into(),
                slug: "dress".into(),
            },
            fsociety_api::Category {
                id: "2".into(),
                name: "Foot Wears".into(),
                slug: "foot-wears".into(),
            },
        ];
        assert_eq!(
            crate::app::screens::shoes::resolve_footwear_category_slug(&categories).as_deref(),
            Some("foot-wears")
        );

        let shoes = vec![
            fsociety_api::Product {
                id: "s1".into(),
                name: "Neon Runner".into(),
                slug: "neon-runner".into(),
                description: None,
                price: "2499.00".parse().unwrap(),
                currency: "INR".into(),
                stock: 0,
                status: "published".into(),
                category: categories[1].clone(),
                images: Vec::new(),
                fabric: None,
                care: None,
                length: None,
                blouse: None,
            },
            fsociety_api::Product {
                id: "s2".into(),
                name: "Volt High-Top".into(),
                slug: "volt-high-top".into(),
                description: None,
                price: "1299.00".parse().unwrap(),
                currency: "INR".into(),
                stock: 4,
                status: "published".into(),
                category: categories[1].clone(),
                images: Vec::new(),
                fabric: None,
                care: None,
                length: None,
                blouse: None,
            },
        ];
        let asc = crate::app::screens::shoes::apply_shoes_filter_and_sort(
            &shoes,
            crate::app::screens::shoes::ShoesFilterMode::PriceAsc,
            false,
            7,
        );
        assert_eq!(asc[0].slug, "volt-high-top");
        let in_stock = crate::app::screens::shoes::apply_shoes_filter_and_sort(
            &shoes,
            crate::app::screens::shoes::ShoesFilterMode::InStockOnly,
            false,
            7,
        );
        assert_eq!(in_stock.len(), 1);
        assert_eq!(in_stock[0].id, "s2");
    }

    #[test]
    fn ui_script_mod_registers_without_3d_mascot_errors() {
        let mut cx = makepad_widgets::Cx::new(Box::new(|_, _| {}));
        cx.with_vm(|vm| {
            crate::ui::register_script_mod(vm);
            let errors = vm.take_errors();
            assert!(errors.is_empty(), "ui script errors: {errors:?}");
        });
    }

    fn make_test_product(
        index: usize,
        category_slug: &str,
        category_name: &str,
        price: &str,
        stock: u32,
    ) -> fsociety_api::Product {
        fsociety_api::Product {
            id: format!("prod-{index}"),
            name: format!("Piece {index}"),
            slug: format!("piece-{index}"),
            description: None,
            price: price.parse().unwrap(),
            currency: "INR".into(),
            stock,
            status: "published".into(),
            category: fsociety_api::Category {
                id: format!("cat-{category_slug}"),
                name: category_name.into(),
                slug: category_slug.into(),
            },
            images: Vec::new(),
            fabric: None,
            care: None,
            length: None,
            blouse: None,
        }
    }

    #[test]
    fn bag_with_20_line_items_keeps_exact_badge_and_paisa_subtotal() {
        let mut cart = fsociety_store::Cart::default();
        for i in 1..=20 {
            let price = format!("{}.{:02}", 100 + i, (i * 7) % 100);
            cart.items.push(fsociety_store::CartItem {
                id: format!("prod-{i}:M"),
                product_id: format!("prod-{i}"),
                slug: Some(format!("piece-{i}")),
                name: format!("Piece {i}"),
                price,
                currency: "INR".into(),
                image: None,
                quantity: if i % 3 == 0 { 2 } else { 1 },
                category_slug: "dress".into(),
                category_name: "Dress".into(),
                size: Some(fsociety_store::ProductSize::M),
            });
        }
        // 20 lines, 6 of them qty=2 (3,6,9,12,15,18) => 26 pieces total.
        assert_eq!(cart.items.len(), 20);
        assert_eq!(cart.total_count(), 26);

        let expected: rust_decimal::Decimal = cart
            .items
            .iter()
            .map(|item| {
                item.price.parse::<rust_decimal::Decimal>().unwrap()
                    * rust_decimal::Decimal::from(item.quantity)
            })
            .sum();
        assert_eq!(
            format_bag_subtotal(&cart.items),
            format!("INR {expected:.2}")
        );

        // Line total helper stays exact for an offscreen item past the old 8-slot cap.
        let line_19 = &cart.items[18];
        let expected_line_19 = line_19.price.parse::<rust_decimal::Decimal>().unwrap()
            * rust_decimal::Decimal::from(line_19.quantity);
        assert_eq!(
            super::formatting::bag_line_total_text(line_19),
            format!("INR {expected_line_19:.2}")
        );

        // Removal by stable line id removes the exact item past slot 8.
        let removed_id = cart.items[15].id.clone();
        cart.remove(&removed_id);
        assert_eq!(cart.items.len(), 19);
        assert!(!cart.items.iter().any(|item| item.id == removed_id));
    }

    #[test]
    fn wishlist_with_30_items_retains_all_and_removes_by_product_id() {
        let mut wishlist = fsociety_store::Wishlist::default();
        for i in 1..=30 {
            let cat_idx = i % 5;
            wishlist.toggle(fsociety_store::WishlistItem {
                id: format!("wish-{i}"),
                slug: format!("wish-slug-{i}"),
                name: format!("Saved Piece {i}"),
                price: "999.00".into(),
                currency: "INR".into(),
                image: None,
                category_slug: format!("cat-{cat_idx}"),
                category_name: format!("Category {cat_idx}"),
            });
        }
        assert_eq!(wishlist.items.len(), 30);
        assert_eq!(
            crate::app::screens::wishlist::wishlist_category_count(&wishlist.items),
            5
        );
        // Remove an item well past the old 12-slot cap by stable product id.
        assert!(wishlist.has("wish-27"));
        wishlist.remove("wish-27");
        assert_eq!(wishlist.items.len(), 29);
        assert!(!wishlist.has("wish-27"));
    }

    #[test]
    fn shoes_with_40_products_paginates_without_32_slot_truncation() {
        let mut loaded = Vec::new();
        let page_1: Vec<_> = (1..=32)
            .map(|i| {
                make_test_product(
                    i,
                    "foot-wears",
                    "Foot Wears",
                    &(1000 + i * 10).to_string(),
                    5,
                )
            })
            .collect();
        let page_2: Vec<_> = (30..=40)
            .map(|i| {
                make_test_product(
                    i,
                    "foot-wears",
                    "Foot Wears",
                    &(1000 + i * 10).to_string(),
                    5,
                )
            })
            .collect();

        let added_1 = crate::app::screens::catalogue::append_unique_products(
            &mut loaded,
            None,
            page_1,
            false,
        );
        let added_2 = crate::app::screens::catalogue::append_unique_products(
            &mut loaded,
            None,
            page_2,
            false,
        );
        assert_eq!(added_1, 32);
        assert_eq!(added_2, 8);
        assert_eq!(loaded.len(), 40);

        let sorted = crate::app::screens::shoes::apply_shoes_filter_and_sort(
            &loaded,
            crate::app::screens::shoes::ShoesFilterMode::PriceDesc,
            false,
            42,
        );
        assert_eq!(sorted.len(), 40);
        assert_eq!(sorted[0].id, "prod-40");
        assert_eq!(sorted[39].id, "prod-1");
        assert!(
            crate::app::screens::shoes::SHOES_DROP_PREVIEW_COUNT < sorted.len(),
            "preview rail count must stay strictly a preview while full list renders all 40"
        );
    }

    #[test]
    fn catalogue_with_150_products_appends_across_pages_without_64_cap_or_dupes() {
        let page_size = crate::app::screens::catalogue::CATALOGUE_PAGE_SIZE as usize;
        let total = 150usize;
        let mut loaded = Vec::new();
        let mut slugs = Vec::new();

        for page in 0..total.div_ceil(page_size) {
            let start = page * page_size;
            let end = (start + page_size).min(total);
            let mut batch: Vec<_> = (start..end)
                .map(|i| {
                    make_test_product(
                        i,
                        "dress",
                        "Dress",
                        "799.00",
                        if i % 10 == 0 { 0 } else { 4 },
                    )
                })
                .collect();
            // Inject an overlapping item from the previous page to test deduplication.
            if page > 0 {
                batch.push(make_test_product(start - 1, "dress", "Dress", "799.00", 4));
            }
            crate::app::screens::catalogue::append_unique_products(
                &mut loaded,
                Some(&mut slugs),
                batch,
                false,
            );
        }

        assert_eq!(loaded.len(), total);
        assert_eq!(slugs.len(), total);
        assert_eq!(loaded.last().unwrap().id, "prod-149");

        // Verify hide_out_of_stock still reaches end without early ceiling.
        let mut in_stock_only = Vec::new();
        let batch_all: Vec<_> = (0..total)
            .map(|i| {
                make_test_product(
                    i,
                    "dress",
                    "Dress",
                    "799.00",
                    if i % 10 == 0 { 0 } else { 4 },
                )
            })
            .collect();
        let added = crate::app::screens::catalogue::append_unique_products(
            &mut in_stock_only,
            None,
            batch_all,
            true,
        );
        assert_eq!(added, 135);
        assert!(in_stock_only.iter().all(|p| p.stock > 0));
    }

    #[test]
    fn reality_loads_all_topics_and_appends_concepts_continuously() {
        let topics_json = include_str!("../../../crates/api/src/fixtures/topics.json");
        let topic_slugs: Vec<&str> = topics_json
            .lines()
            .filter_map(|line| {
                let rest = line.trim().strip_prefix("\"slug\": \"")?;
                rest.strip_suffix("\",").or_else(|| rest.strip_suffix('"'))
            })
            .collect();
        assert!(
            topic_slugs.len() > 8,
            "fixture must exceed old 8-per-page cap (got {})",
            topic_slugs.len()
        );

        let domain = fsociety_api::Domain {
            id: "topic-0".into(),
            name: "Beliefs & Philosophy".into(),
            slug: topic_slugs[0].into(),
            description: None,
        };
        let make_concept = |i: usize| fsociety_api::ConceptSummary {
            id: format!("concept-{i}"),
            slug: format!("concept-slug-{i}"),
            title: format!("Concept {i}"),
            summary: format!("Summary {i}"),
            difficulty: "beginner".into(),
            evidence_level: "well_established".into(),
            estimated_reading_minutes: 5,
            domain: domain.clone(),
        };

        let mut loaded = Vec::new();
        let page_1: Vec<_> = (0..16).map(make_concept).collect();
        let page_2: Vec<_> = (14..32).map(make_concept).collect();
        let page_3: Vec<_> = (32..40).map(make_concept).collect();

        assert_eq!(
            crate::app::screens::reality::append_unique_concepts(&mut loaded, page_1),
            16
        );
        assert_eq!(
            crate::app::screens::reality::append_unique_concepts(&mut loaded, page_2),
            16
        );
        assert_eq!(
            crate::app::screens::reality::append_unique_concepts(&mut loaded, page_3),
            8
        );
        assert_eq!(loaded.len(), 40);
        assert_eq!(loaded.last().unwrap().slug, "concept-slug-39");
    }

    #[test]
    fn catalogue_handles_500_items_with_zero_stock_and_no_duplicates() {
        let mut loaded = Vec::new();
        for page in 0..10 {
            let start = page * 50;
            let batch: Vec<_> = (start..start + 55)
                .filter(|&idx| idx < 500)
                .map(|idx| {
                    make_test_product(
                        idx,
                        "dress",
                        "Dress",
                        "999.00",
                        if idx % 7 == 0 { 0 } else { 3 },
                    )
                })
                .collect();
            let _ = crate::app::screens::catalogue::append_unique_products(
                &mut loaded,
                None,
                batch,
                false,
            );
        }
        assert_eq!(loaded.len(), 500);
        assert!(loaded.iter().any(|p| p.stock == 0));
    }

    #[test]
    fn bag_with_50_items_and_huge_prices_never_panics() {
        let mut items = Vec::new();
        for idx in 0..50 {
            items.push(fsociety_store::CartItem {
                id: format!("p-{idx}:M"),
                product_id: format!("p-{idx}"),
                slug: Some(format!("slug-{idx}")),
                name: format!("Kāiyō Piece №{idx}"),
                price: "199.99".into(),
                currency: "INR".into(),
                image: None,
                quantity: 1,
                category_slug: "dress".into(),
                category_name: "Dress".into(),
                size: Some(fsociety_store::ProductSize::M),
            });
        }
        assert_eq!(format_bag_subtotal(&items), "INR 9999.50");

        let huge_item = fsociety_store::CartItem {
            id: "huge:M".into(),
            product_id: "huge".into(),
            slug: None,
            name: "Overflow Test".into(),
            price: "9999999999999999999999999999".into(),
            currency: "INR".into(),
            image: None,
            quantity: 99,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: None,
        };
        assert_eq!(super::formatting::bag_line_total_text(&huge_item), "INR —");
        assert_eq!(format_bag_subtotal(&[huge_item]), "INR —");

        let bad_price = fsociety_store::CartItem {
            id: "bad:M".into(),
            product_id: "bad".into(),
            slug: None,
            name: "Malformed Price".into(),
            price: "not-a-price".into(),
            currency: "INR".into(),
            image: None,
            quantity: 1,
            category_slug: "dress".into(),
            category_name: "Dress".into(),
            size: None,
        };
        assert_eq!(super::formatting::bag_line_total_text(&bad_price), "INR —");
        assert_eq!(format_bag_subtotal(&[bad_price]), "INR —");
    }

    #[test]
    fn unicode_names_and_restorable_routes_never_panic() {
        let card = super::formatting::format_product_card(
            "Kāiyō Silk ✨ 東京",
            "INR",
            "1299.00",
            "Dresses",
            Some("  Hand-dyed soirée edition  "),
        );
        assert!(card.contains("Kāiyō Silk ✨ 東京"));
        let mid = decrypt_hero_text("KĀIYŌ ✨ 東京", 0.5, 3);
        assert!(!mid.is_empty());
        let parsed = routes::Route::parse("/product/kāiyō-silk-東京");
        assert!(matches!(parsed, routes::Route::Product(_)));

        assert_eq!(
            super::restorable_route("/wishlist"),
            Some(routes::Route::Wishlist)
        );
        assert_eq!(
            super::restorable_route("/checkout"),
            Some(routes::Route::Checkout)
        );
        assert_eq!(super::restorable_route("/payment"), None);
        assert_eq!(super::restorable_route("/sign-in"), None);
        assert_eq!(super::restorable_route("/sign-up"), None);
        assert_eq!(super::restorable_route("/account/setup"), None);
        assert_eq!(super::restorable_route("/nonexistent-path"), None);
    }
}
