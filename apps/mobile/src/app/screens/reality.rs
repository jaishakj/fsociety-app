use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::*;

/// API batch size for paging Reality concepts (appends pages until API `total`).
pub(in crate::app) const CONCEPTS_PAGE_SIZE: u32 = 16;

/// Appends unseen concepts into `existing` while preserving order and preventing
/// duplicates across page boundaries. Returns the number of newly appended items.
pub(in crate::app) fn append_unique_concepts(
    existing: &mut Vec<fsociety_api::ConceptSummary>,
    incoming: Vec<fsociety_api::ConceptSummary>,
) -> usize {
    let mut added = 0usize;
    for concept in incoming {
        if existing.iter().any(|loaded| loaded.id == concept.id) {
            continue;
        }
        existing.push(concept);
        added += 1;
    }
    added
}

impl App {
    pub(in crate::app) fn sync_reality_topics_portal(&mut self, cx: &mut Cx) {
        let route_active = matches!(
            &self.route,
            Some(routes::Route::Reality | routes::Route::Topics)
        );
        let status_text = if self.reality_topics.is_empty() {
            "No Reality topics are available right now.".to_owned()
        } else {
            format!(
                "{} topics · scroll to explore everything",
                self.reality_topics.len()
            )
        };
        let portal = self.ui.widget(cx, ids!(reality_topics_portal_view));
        crate::list_portals::set_reality_topics_state(
            cx,
            &portal,
            self.reality_topics.clone(),
            status_text,
            self.reality_mascot_status_text.clone(),
            self.persistent_state.settings.mascots_enabled,
            self.persistent_state.settings.reduced_motion,
            route_active,
        );
    }

    pub(in crate::app) fn render_concept_difficulty_chips(&mut self, cx: &mut Cx) {
        let idx = match self.active_concept_difficulty.as_deref() {
            Some("beginner") => 1,
            Some("intermediate") => 2,
            Some("advanced") => 3,
            _ => 0,
        };
        let seg = self.ui.widget(cx, ids!(reality_diff_segment));
        crate::controls::set_segmented_items(
            cx,
            &seg,
            &["All", "Beginner", "Mid", "Deep"],
            idx,
            self.persistent_state.settings.reduced_motion,
        );
    }

    pub(in crate::app) fn request_concept_page(&mut self, cx: &mut Cx, page: u32) {
        if page <= 1 {
            self.reality_concept_page = 0;
            self.reality_concept_total = 0;
            self.reality_concepts.clear();
            self.reality_concepts_loading_page = None;
            let portal = self.ui.widget(cx, ids!(reality_concepts_portal_view));
            crate::list_portals::set_reality_concepts_data(cx, &portal, Vec::new());
        }
        if self.reality_concepts_loading_page.is_some() {
            return;
        }
        let target_page = page.max(1);
        self.reality_concepts_loading_page = Some(target_page);
        let status = if self.reality_concepts.is_empty() {
            "Loading concepts…"
        } else {
            "Loading more concepts…"
        };
        self.set_label_if_changed(cx, ids!(concept_status), status);
        if let Some(worker) = self.data.as_ref() {
            self.load_watchdog.reality_concepts = Some(Cx::monotonic_now());
            self.arm_load_watchdog();
            if let Err(error) = worker.concepts(fsociety_api::ConceptFilters {
                page: Some(target_page),
                page_size: Some(CONCEPTS_PAGE_SIZE),
                domain: self.active_concept_domain.clone(),
                difficulty: self.active_concept_difficulty.clone(),
                ..Default::default()
            }) {
                self.load_watchdog.reality_concepts = None;
                self.reality_concepts_loading_page = None;
                self.set_label_if_changed(
                    cx,
                    ids!(concept_status),
                    &format!("Concepts unavailable: {error}"),
                );
            }
        }
    }

    pub(in crate::app) fn is_current_concepts_request(
        &self,
        filters: &fsociety_api::ConceptFilters,
    ) -> bool {
        matches!(
            &self.route,
            Some(routes::Route::Concepts | routes::Route::TopicDetail(_))
        ) && filters.page == self.reality_concepts_loading_page
            && filters.page_size == Some(CONCEPTS_PAGE_SIZE)
            && filters.domain.as_deref() == self.active_concept_domain.as_deref()
            && filters.difficulty.as_deref() == self.active_concept_difficulty.as_deref()
    }

    pub(in crate::app) fn sync_reality_concepts_portal(&mut self, cx: &mut Cx) {
        let portal = self.ui.widget(cx, ids!(reality_concepts_portal_view));
        crate::list_portals::set_reality_concepts_data(cx, &portal, self.reality_concepts.clone());
        let shown = self.reality_concepts.len();
        let total = self.reality_concept_total as usize;
        let fetched_up_to =
            (self.reality_concept_page as usize).saturating_mul(CONCEPTS_PAGE_SIZE as usize);
        let status = if shown == 0 {
            "No concepts are available for this selection.".to_owned()
        } else if shown >= total || fetched_up_to >= total {
            format!("Showing all {shown} concepts")
        } else {
            format!("Showing {shown} of {total} concepts · scroll for more")
        };
        self.set_label_if_changed(cx, ids!(concept_status), &status);
    }

    pub(in crate::app) fn maybe_load_more_concepts(&mut self, cx: &mut Cx) {
        let fetched_up_to =
            (self.reality_concept_page as u64).saturating_mul(CONCEPTS_PAGE_SIZE as u64);
        if !matches!(
            &self.route,
            Some(routes::Route::Concepts | routes::Route::TopicDetail(_))
        ) || self.reality_concepts_loading_page.is_some()
            || self.reality_concept_page == 0
            || self.reality_concepts.is_empty()
            || fetched_up_to >= self.reality_concept_total
        {
            return;
        }
        let portal = self.ui.widget(cx, ids!(reality_concepts_portal_view));
        let first_row = crate::list_portals::reality_concepts_first_row(cx, &portal);
        if self.reality_concepts.len().saturating_sub(first_row) <= 5 {
            self.request_concept_page(cx, self.reality_concept_page.saturating_add(1));
        }
    }
}
