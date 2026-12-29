use crate::app::App;
use crate::ids;
use crate::routes;
use makepad_widgets::makepad_platform::makepad_live_id::LiveId;
use makepad_widgets::LabelWidgetRefExt;
use makepad_widgets::*;

impl App {
    pub(in crate::app) fn render_topic_page(&mut self, cx: &mut Cx) {
        const PAGE_SIZE: usize = 8;
        let pages = self.reality_topics.len().max(1).div_ceil(PAGE_SIZE) as u32;
        self.reality_topic_page = self.reality_topic_page.clamp(1, pages);
        let first = (self.reality_topic_page as usize - 1) * PAGE_SIZE;
        let buttons = [
            self.ui.widget(cx, ids!(reality_topic_button_0)),
            self.ui.widget(cx, ids!(reality_topic_button_1)),
            self.ui.widget(cx, ids!(reality_topic_button_2)),
            self.ui.widget(cx, ids!(reality_topic_button_3)),
            self.ui.widget(cx, ids!(reality_topic_button_4)),
            self.ui.widget(cx, ids!(reality_topic_button_5)),
            self.ui.widget(cx, ids!(reality_topic_button_6)),
            self.ui.widget(cx, ids!(reality_topic_button_7)),
        ];
        for (slot, button) in buttons.iter().enumerate() {
            if let Some(topic) = self.reality_topics.get(first + slot) {
                button.set_text(cx, &topic.name);
                button.set_visible(cx, true);
            } else {
                button.set_visible(cx, false);
            }
        }
        self.ui
            .label(cx, ids!(topics_page_label))
            .set_text(cx, &format!("PAGE {} / {}", self.reality_topic_page, pages));
        self.ui
            .widget(cx, ids!(topics_previous_button))
            .set_disabled(cx, self.reality_topic_page <= 1);
        self.ui
            .widget(cx, ids!(topics_next_button))
            .set_disabled(cx, self.reality_topic_page >= pages);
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
        const PAGE_SIZE: u32 = 8;
        self.reality_concept_page = page.max(1);
        self.reality_concepts.clear();
        self.ui
            .label(cx, ids!(concept_status))
            .set_text(cx, "Loading concepts…");
        self.ui
            .label(cx, ids!(concepts_page_label))
            .set_text(cx, &format!("PAGE {}", self.reality_concept_page));
        self.ui
            .widget(cx, ids!(concepts_previous_button))
            .set_disabled(cx, true);
        self.ui
            .widget(cx, ids!(concepts_next_button))
            .set_disabled(cx, true);
        self.ui
            .widget(cx, ids!(catalogue_content))
            .set_scroll_pos(cx, Default::default());
        let buttons = [
            self.ui.widget(cx, ids!(concept_button_0)),
            self.ui.widget(cx, ids!(concept_button_1)),
            self.ui.widget(cx, ids!(concept_button_2)),
            self.ui.widget(cx, ids!(concept_button_3)),
            self.ui.widget(cx, ids!(concept_button_4)),
            self.ui.widget(cx, ids!(concept_button_5)),
            self.ui.widget(cx, ids!(concept_button_6)),
            self.ui.widget(cx, ids!(concept_button_7)),
        ];
        for button in buttons {
            button.set_visible(cx, false);
        }
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.concepts(fsociety_api::ConceptFilters {
                page: Some(self.reality_concept_page),
                page_size: Some(PAGE_SIZE),
                domain: self.active_concept_domain.clone(),
                difficulty: self.active_concept_difficulty.clone(),
                ..Default::default()
            }) {
                self.ui
                    .label(cx, ids!(concept_status))
                    .set_text(cx, &format!("Concepts unavailable: {error}"));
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
        ) && filters.page.unwrap_or(1) == self.reality_concept_page
            && filters.domain.as_deref() == self.active_concept_domain.as_deref()
            && filters.difficulty.as_deref() == self.active_concept_difficulty.as_deref()
    }

    pub(in crate::app) fn render_concept_buttons(&mut self, cx: &mut Cx) {
        const PAGE_SIZE: usize = 8;
        let pages = self.reality_concept_total.max(1).div_ceil(PAGE_SIZE as u64) as u32;
        self.reality_concept_page = self.reality_concept_page.clamp(1, pages);
        let buttons = [
            self.ui.widget(cx, ids!(concept_button_0)),
            self.ui.widget(cx, ids!(concept_button_1)),
            self.ui.widget(cx, ids!(concept_button_2)),
            self.ui.widget(cx, ids!(concept_button_3)),
            self.ui.widget(cx, ids!(concept_button_4)),
            self.ui.widget(cx, ids!(concept_button_5)),
            self.ui.widget(cx, ids!(concept_button_6)),
            self.ui.widget(cx, ids!(concept_button_7)),
        ];
        for (index, button) in buttons.iter().enumerate() {
            if let Some(concept) = self.reality_concepts.get(index) {
                button.set_text(cx, &format!("{}\n{}", concept.title, concept.summary));
                button.set_visible(cx, true);
            } else {
                button.set_visible(cx, false);
            }
        }
        let shown = self.reality_concepts.len();
        let status = if shown == 0 {
            "No concepts are available for this selection.".to_owned()
        } else {
            format!(
                "Showing {}–{} of {} concepts",
                (self.reality_concept_page - 1) as usize * PAGE_SIZE + 1,
                (self.reality_concept_page - 1) as usize * PAGE_SIZE + shown,
                self.reality_concept_total,
            )
        };
        self.ui
            .label(cx, ids!(concept_status))
            .set_text(cx, &status);
        self.ui.label(cx, ids!(concepts_page_label)).set_text(
            cx,
            &format!("PAGE {} / {}", self.reality_concept_page, pages),
        );
        self.ui
            .widget(cx, ids!(concepts_previous_button))
            .set_disabled(cx, self.reality_concept_page <= 1);
        self.ui
            .widget(cx, ids!(concepts_next_button))
            .set_disabled(cx, self.reality_concept_page >= pages);
    }
}
