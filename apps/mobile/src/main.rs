use makepad_widgets::*;

mod data;
mod images;
mod routes;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*

    set_type_default() do #(DrawFireflies::script_shader(vm)){
        ..mod.draw.DrawQuad
        time: 0.0
        pixel: fn() {
            // An inexpensive 6 x 3 field keeps the web scene's eighteen
            // drifting lights while avoiding a per-particle CPU draw loop.
            let uv = self.pos
            let grid = vec2(6.0, 3.0)
            let cell = floor(uv * grid)
            let local = fract(uv * grid)
            let seed = fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453)
            let phase = self.time * (0.34 + seed * 0.18) + seed * 6.2831853
            let center = vec2(0.5 + sin(phase) * 0.22, 0.5 + cos(phase * 0.83) * 0.28)
            let aspect = self.rect_size.x / max(self.rect_size.y, 0.001)
            let d = length((local - center) * vec2(aspect * grid.y / grid.x, 1.0))
            let halo = 1.0 - smoothstep(0.008, 0.09, d)
            let core = 1.0 - smoothstep(0.0, 0.012, d)
            let glow = clamp(halo * 0.20 + core * 0.65, 0.0, 0.72)
            // DrawQuad is opaque here, so blend the lights into the page color
            // instead of returning amber RGB with a transparent alpha. The
            // latter paints the whole field as a flat gold rectangle on Android.
            return vec4(
                0.043 + glow * 1.30,
                0.043 + glow * 0.75,
                0.055 + glow * 0.40,
                1.0
            )
        }
    }

    let FireflyFieldBase = #(FireflyFieldWidget::register_widget(vm))
    let FireflyField = set_type_default() do FireflyFieldBase{
        width: Fill
        height: 104
    }

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(430, 932)
                pass.clear_color: #x0b0b0e
                body +: {
                    flow: Down
                    spacing: 0
                    padding: Inset{
                        top: mod.widgets.SAFE_INSET_PAD_TOP
                        right: mod.widgets.SAFE_INSET_PAD_RIGHT
                        bottom: mod.widgets.SAFE_INSET_PAD_BOTTOM
                        left: mod.widgets.SAFE_INSET_PAD_LEFT
                    }

                    View{
                        width: Fill
                        height: 58
                        flow: Right
                        spacing: 10
                        padding: Inset{left: 16 right: 16}
                        align: Align{y: 0.5}
                        Image{
                            width: 26
                            height: 26
                            src: crate_resource("self:resources/favicon.svg")
                        }
                        Label{
                            text: "FSOCIETY"
                            draw_text.color: #xedede8
                            draw_text.text_style.font_size: 17
                        }
                        Filler{}
                        search_button := Button{text: "Search" width: 72 height: 40}
                        bag_button := Button{text: "Bag" width: 58 height: 40}
                    }

                    catalogue_content := View{
                        width: Fill
                        height: Fill
                        flow: Down
                        scroll_bars: ScrollBars{
                            show_scroll_x: false
                            show_scroll_y: true
                            scroll_bar_y.drag_scrolling: true
                        }
                        clip_x: true
                        clip_y: true
                        spacing: 16
                        padding: Inset{left: 16 right: 16 top: 8 bottom: 20}

                        home_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 16
                            page_title := Label{
                                text: "HOME / NEW COLLECTION"
                                draw_text.color: #xff2e43
                                draw_text.text_style.font_size: 11
                            }
                            hero_title := Label{
                                text: "HIT HARD."
                                draw_text.color: #xedede8
                                draw_text.text_style.font_size: 38
                            }
                            hero_description := Label{
                                text: "Dresses built for the person who refuses to blend in."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 15
                            }
                        home_mascot_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                            draw_bg.color: #x17181c
                            draw_bg.border_radius: 20.0
                            Label{
                                text: "MEET THE FSOCIETY MASCOT"
                                draw_text.color: #xff2e43
                                draw_text.text_style.font_size: 10
                            }
                            View{
                                width: Fill
                                height: 320
                                align: Align{x: 0.5}
                                hero_mascot_image := Image{
                                    width: 240
                                    height: 320
                                    src: crate_resource("self:resources/mascot-idle.png")
                                }
                            }
                            Label{
                                text: "HOPE / Tap to say hello"
                                draw_text.color: #xedede8
                                draw_text.text_style.font_size: 16
                            }
                            mascot_status := Label{
                                text: "A little love goes a long way."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 12
                            }
                            boop_button := Button{
                                text: "BOOP HOPE"
                                width: Fill
                                height: 46
                                draw_bg +: {
                                    color: #x24252a
                                    color_hover: #x303137
                                    color_down: #x7a1420
                                    border_color: #x414249
                                    border_color_hover: #xff2e43
                                    border_color_down: #xff2e43
                                    border_radius: 23.0
                                }
                            }
                        }

                            shop_cta := Button{
                                text: "SHOP THE COLLECTION"
                                width: Fill
                                height: 54
                                draw_bg +: {
                                    color: #xff2e43
                                    color_hover: #xff2e43
                                    color_down: #x7a1420
                                    border_color: #xff2e43
                                    border_color_hover: #xff2e43
                                    border_color_down: #x7a1420
                                    border_radius: 27.0
                                }
                                draw_text +: {
                                    color: #x0b0b0e
                                    color_hover: #x0b0b0e
                                    color_down: #xedede8
                                    text_style +: {font_size: 12.0}
                                }
                            }

                            FireflyField{}

                        View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            Label{
                                text: "FRESH FROM THE COLLECTION"
                                draw_text.color: #xff2e43
                                draw_text.text_style.font_size: 10
                            }
                            Label{
                                text: "New arrivals"
                                draw_text.color: #xedede8
                                draw_text.text_style.font_size: 25
                            }
                            featured_product_showcase := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                View{
                                    width: Fill
                                    height: 250
                                    draw_bg.color: #x17181c
                                    draw_bg.border_radius: 18.0
                                    featured_product_image := Image{
                                        width: Fill
                                        height: Fill
                                        fit: ImageFit.CropToFill
                                    }
                                }
                                featured_open_button := Button{text: "VIEW THE LATEST PIECE" width: Fill height: 46}
                            }
                            product_status := Label{
                                text: "Connecting to the FSOCIETY collection…"
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 13
                            }
                            category_filter_section := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 7
                                Label{text: "FILTER BY CATEGORY" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 10}
                                View{
                                    width: Fill
                                    height: 42
                                    flow: Right
                                    spacing: 6
                                    category_all_button := Button{text: "ALL" width: Fill height: 40}
                                    category_button_0 := Button{text: "" width: Fill height: 40}
                                    category_button_1 := Button{text: "" width: Fill height: 40}
                                    category_button_2 := Button{text: "" width: Fill height: 40}
                                }
                                View{
                                    width: Fill
                                    height: 42
                                    flow: Right
                                    spacing: 6
                                    category_button_3 := Button{text: "" width: Fill height: 40}
                                    category_button_4 := Button{text: "" width: Fill height: 40}
                                    category_button_5 := Button{text: "" width: Fill height: 40}
                                    category_button_6 := Button{text: "" width: Fill height: 40}
                                }
                            }
                            catalogue_row_1 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_0 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    padding: Inset{left: 8 right: 8 top: 8 bottom: 10}
                                    draw_bg.color: #x17181c
                                    draw_bg.border_radius: 14.0
                                    catalogue_image_0 := Image{width: Fill height: 184 fit: ImageFit.Smallest}
                                    catalogue_name_0 := Label{text: "Loading piece…" draw_text.color: #xedede8 draw_text.text_style.font_size: 13}
                                    catalogue_meta_0 := Label{text: "" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 11}
                                    catalogue_open_0 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                                catalogue_card_1 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    padding: Inset{left: 8 right: 8 top: 8 bottom: 10}
                                    draw_bg.color: #x17181c
                                    draw_bg.border_radius: 14.0
                                    catalogue_image_1 := Image{width: Fill height: 184 fit: ImageFit.Smallest}
                                    catalogue_name_1 := Label{text: "Loading piece…" draw_text.color: #xedede8 draw_text.text_style.font_size: 13}
                                    catalogue_meta_1 := Label{text: "" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 11}
                                    catalogue_open_1 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                            }
                            catalogue_row_2 := View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 10
                                catalogue_card_2 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    padding: Inset{left: 8 right: 8 top: 8 bottom: 10}
                                    draw_bg.color: #x17181c
                                    draw_bg.border_radius: 14.0
                                    catalogue_image_2 := Image{width: Fill height: 184 fit: ImageFit.Smallest}
                                    catalogue_name_2 := Label{text: "Loading piece…" draw_text.color: #xedede8 draw_text.text_style.font_size: 13}
                                    catalogue_meta_2 := Label{text: "" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 11}
                                    catalogue_open_2 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                                catalogue_card_3 := View{
                                    width: Fill
                                    height: Fit
                                    flow: Down
                                    spacing: 7
                                    padding: Inset{left: 8 right: 8 top: 8 bottom: 10}
                                    draw_bg.color: #x17181c
                                    draw_bg.border_radius: 14.0
                                    catalogue_image_3 := Image{width: Fill height: 184 fit: ImageFit.Smallest}
                                    catalogue_name_3 := Label{text: "Loading piece…" draw_text.color: #xedede8 draw_text.text_style.font_size: 13}
                                    catalogue_meta_3 := Label{text: "" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 11}
                                    catalogue_open_3 := Button{text: "VIEW DETAILS" width: Fill height: 40}
                                }
                            }
                            View{
                                width: Fill
                                height: 48
                                flow: Right
                                spacing: 10
                                catalogue_previous := Button{text: "PREVIOUS" width: Fill height: 44}
                                catalogue_page_label := Label{text: "Page 1" width: Fill draw_text.color: #xedede8 draw_text.text_style.font_size: 12}
                                catalogue_next := Button{text: "NEXT" width: Fill height: 44}
                            }
                        }
                        }

                        product_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            Label{text: "PRODUCT / LIVE CATALOGUE" draw_text.color: #xff2e43 draw_text.text_style.font_size: 11}
                            product_page_image := Image{
                                width: Fill
                                height: 420
                                fit: ImageFit.Smallest
                            }
                            product_page_detail := Label{
                                text: "Select a piece from the catalogue to see its current details."
                                draw_text.color: #xedede8
                                draw_text.text_style.font_size: 16
                            }
                            product_back_button := Button{text: "BACK TO THE COLLECTION" width: Fill height: 48}
                        }

                        checkout_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 12
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: #x17181c
                            draw_bg.border_radius: 20.0
                            Label{text: "BAG / CHECKOUT" draw_text.color: #xff2e43 draw_text.text_style.font_size: 11}
                            Label{text: "Your bag is ready when you are." draw_text.color: #xedede8 draw_text.text_style.font_size: 24}
                            Label{
                                text: "Choose a piece from the live collection to start a merchandise quote. Payment is not taken in the app."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 14
                            }
                            checkout_back_button := Button{text: "CONTINUE SHOPPING" width: Fill height: 48}
                        }

                        account_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 14
                            padding: Inset{top: 24 bottom: 28 left: 18 right: 18}
                            draw_bg.color: #x17181c
                            draw_bg.border_radius: 20.0
                            Label{text: "ACCOUNT / YOUR SPACE" draw_text.color: #xff2e43 draw_text.text_style.font_size: 11}
                            Label{text: "Your FSOCIETY." draw_text.color: #xedede8 draw_text.text_style.font_size: 28}
                            Label{
                                text: "Sign-in and profile screens are being connected to the existing customer API."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 14
                            }
                        }

                        reality_screen := View{
                            width: Fill
                            height: Fit
                            flow: Down
                            spacing: 10
                            padding: Inset{top: 18 bottom: 18 left: 16 right: 16}
                            draw_bg.color: #x17181c
                            draw_bg.border_radius: 20.0
                            Label{
                                text: "REALITY / THE CURIOUS SIDE"
                                draw_text.color: #xff2e43
                                draw_text.text_style.font_size: 10
                            }

                            Label{
                                text: "Explore how people and the world actually work."
                                draw_text.color: #xedede8
                                draw_text.text_style.font_size: 16
                            }
                            reality_mascot_art := View{
                                width: Fill
                                height: 360
                                align: Align{x: 0.5}
                                reality_mascot_image := Image{
                                    width: 208
                                    height: 360
                                    src: crate_resource("self:resources/reality-mascot-idle.png")
                                }
                            }

                            reality_status := Label{text: "Reality topics will appear here." draw_text.color: #x9da3b4 draw_text.text_style.font_size: 12}
                            reality_mascot_status := Label{
                                text: "The Reality companion is listening."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 12
                            }
                            reality_boop_button := Button{
                                text: "BOOP THE REALITY MASCOT"
                                width: Fill
                                height: 46
                                draw_bg +: {
                                    color: #x24252a
                                    color_hover: #x303137
                                    color_down: #x7a1420
                                    border_color: #x414249
                                    border_color_hover: #xff2e43
                                    border_color_down: #xff2e43
                                    border_radius: 23.0
                                }
                            }
                            reality_landing := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                Label{text: "PICK A TOPIC" draw_text.color: #xff2e43 draw_text.text_style.font_size: 10}
                                reality_topic_button_0 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_1 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_2 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_3 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_4 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_5 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_6 := Button{text: "" width: Fill height: 52}
                                reality_topic_button_7 := Button{text: "" width: Fill height: 52}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    topics_previous_button := Button{text: "PREVIOUS" width: Fill height: 42}
                                    topics_page_label := Label{text: "PAGE 1" width: Fill draw_text.color: #xedede8 draw_text.text_style.font_size: 12}
                                    topics_next_button := Button{text: "NEXT" width: Fill height: 42}
                                }
                                all_concepts_button := Button{text: "EXPLORE ALL CONCEPTS" width: Fill height: 46}
                            }
                            reality_concept_list := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 8
                                reality_topic_heading := Label{text: "TOPIC" draw_text.color: #xedede8 draw_text.text_style.font_size: 22}
                                concept_status := Label{text: "Loading concepts…" draw_text.color: #x9da3b4 draw_text.text_style.font_size: 12}
                                concept_button_0 := Button{text: "" width: Fill height: 68}
                                concept_button_1 := Button{text: "" width: Fill height: 68}
                                concept_button_2 := Button{text: "" width: Fill height: 68}
                                concept_button_3 := Button{text: "" width: Fill height: 68}
                                concept_button_4 := Button{text: "" width: Fill height: 68}
                                concept_button_5 := Button{text: "" width: Fill height: 68}
                                concept_button_6 := Button{text: "" width: Fill height: 68}
                                concept_button_7 := Button{text: "" width: Fill height: 68}
                                View{
                                    width: Fill
                                    height: 44
                                    flow: Right
                                    spacing: 8
                                    concepts_previous_button := Button{text: "PREVIOUS" width: Fill height: 42}
                                    concepts_page_label := Label{text: "PAGE 1" width: Fill draw_text.color: #xedede8 draw_text.text_style.font_size: 12}
                                    concepts_next_button := Button{text: "NEXT" width: Fill height: 42}
                                }
                                reality_back_button := Button{text: "BACK TO REALITY" width: Fill height: 46}
                            }
                            reality_concept_detail := View{
                                width: Fill
                                height: Fit
                                flow: Down
                                spacing: 10
                                concept_detail_heading := Label{text: "CONCEPT" draw_text.color: #xedede8 draw_text.text_style.font_size: 22}
                                concept_detail_text := Label{text: "Select a concept to read more." draw_text.color: #x9da3b4 draw_text.text_style.font_size: 13}
                                concept_detail_back_button := Button{text: "BACK TO TOPICS" width: Fill height: 46}
                            }
                        }
                    }

                    View{
                        width: Fill
                        height: 62
                        flow: Right
                        align: Center
                        spacing: 6
                        padding: Inset{left: 5 right: 5 top: 5 bottom: 5}
                        home_button := Button{text: "Home" width: Fill height: 48}
                        shop_button := Button{text: "Shop" width: Fill height: 48}
                        reality_button := Button{text: "Reality" width: Fill height: 48}
                        account_button := Button{text: "Account" width: Fill height: 48}
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawFireflies {
    #[deref]
    draw_super: DrawQuad,
    #[live]
    time: f32,
}

#[derive(Script, ScriptHook, Widget)]
pub struct FireflyFieldWidget {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[layout]
    layout: Layout,
    #[redraw]
    #[live]
    draw_bg: DrawFireflies,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    area: Area,
}

impl Widget for FireflyFieldWidget {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if let Event::NextFrame(next) = event {
            if next.set.contains(&self.next_frame) {
                self.draw_bg.time = next.time as f32;
                self.area.redraw(cx);
                self.next_frame = cx.new_next_frame();
            }
        }
        if matches!(event, Event::Startup) {
            self.next_frame = cx.new_next_frame();
        }
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        cx.begin_turtle(walk, self.layout);
        let rect = cx.turtle().rect();
        self.draw_bg.draw_abs(cx, rect);
        cx.end_turtle_with_area(&mut self.area);
        DrawStep::done()
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    route: Option<routes::Route>,
    #[rust]
    route_history: Vec<routes::Route>,
    #[rust]
    data: Option<data::DataWorker>,
    #[rust]
    poll_timer: Timer,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    boop_count: u32,
    #[rust]
    reality_boop_count: u32,
    #[rust]
    frame_time: f64,
    #[rust]
    hero_boop_started: Option<f64>,
    #[rust]
    reality_boop_started: Option<f64>,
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
}

impl App {
    fn navigate_to(&mut self, cx: &mut Cx, route: routes::Route) {
        if self.route.as_ref() != Some(&route) {
            if let Some(current) = self.route.clone() {
                self.route_history.push(current);
            }
        }
        self.set_route(cx, route);
    }

    fn navigate_back(&mut self, cx: &mut Cx) -> bool {
        if let Some(route) = self.route_history.pop() {
            self.set_route(cx, route);
            true
        } else {
            false
        }
    }

    fn back_to_collection(&mut self, cx: &mut Cx) {
        if !self.navigate_back(cx) {
            self.set_route(cx, routes::Route::Shop);
        }
    }

    fn catalogue_image_tap(&self, cx: &mut Cx, event: &Event) -> Option<routes::Route> {
        for (index, image_id) in [
            ids!(catalogue_image_0), ids!(catalogue_image_1),
            ids!(catalogue_image_2), ids!(catalogue_image_3),
        ].iter().enumerate() {
            let Some(slug) = self.catalogue_products.get(index) else { continue; };
            let area = self.ui.widget(cx, *image_id).area();
            if let Hit::FingerUp(up) = event.hits(cx, area) {
                let dx = up.abs.x - up.abs_start.x;
                let dy = up.abs.y - up.abs_start.y;
                if up.is_over && !up.is_sweep && !up.cancelled && dx * dx + dy * dy < 144.0 {
                    return Some(routes::Route::Product(slug.clone()));
                }
            }
        }
        None
    }

    fn render_category_buttons(&mut self, cx: &mut Cx) {
        let buttons = [
            self.ui.widget(cx, ids!(category_button_0)),
            self.ui.widget(cx, ids!(category_button_1)),
            self.ui.widget(cx, ids!(category_button_2)),
            self.ui.widget(cx, ids!(category_button_3)),
            self.ui.widget(cx, ids!(category_button_4)),
            self.ui.widget(cx, ids!(category_button_5)),
            self.ui.widget(cx, ids!(category_button_6)),
        ];
        for (index, button) in buttons.iter().enumerate() {
            if let Some(category) = self.catalogue_categories.get(index) {
                let selected = self.selected_category.as_deref() == Some(category.slug.as_str());
                let label = if selected { format!("✓ {}", category.name) } else { category.name.clone() };
                button.set_text(cx, &label);
                button.set_visible(cx, true);
            } else {
                button.set_visible(cx, false);
            }
        }
        let all_label = if self.selected_category.is_none() { "✓ ALL" } else { "ALL" };
        self.ui.widget(cx, ids!(category_all_button)).set_text(cx, all_label);
    }

    fn render_topic_page(&mut self, cx: &mut Cx) {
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
        self.ui.label(cx, ids!(topics_page_label)).set_text(cx, &format!("PAGE {} / {}", self.reality_topic_page, pages));
        self.ui.widget(cx, ids!(topics_previous_button)).set_disabled(cx, self.reality_topic_page <= 1);
        self.ui.widget(cx, ids!(topics_next_button)).set_disabled(cx, self.reality_topic_page >= pages);
    }

    fn request_concept_page(&mut self, cx: &mut Cx, page: u32) {
        const PAGE_SIZE: u32 = 8;
        self.reality_concept_page = page.max(1);
        self.reality_concepts.clear();
        self.ui.label(cx, ids!(concept_status)).set_text(cx, "Loading concepts…");
        self.ui.label(cx, ids!(concepts_page_label)).set_text(cx, &format!("PAGE {}", self.reality_concept_page));
        self.ui.widget(cx, ids!(concepts_previous_button)).set_disabled(cx, true);
        self.ui.widget(cx, ids!(concepts_next_button)).set_disabled(cx, true);
        self.ui.widget(cx, ids!(catalogue_content)).set_scroll_pos(cx, Default::default());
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
        for button in buttons { button.set_visible(cx, false); }
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.concepts(fsociety_api::ConceptFilters {
                page: Some(self.reality_concept_page), page_size: Some(PAGE_SIZE), domain: self.active_concept_domain.clone(), ..Default::default()
            }) {
                self.ui.label(cx, ids!(concept_status)).set_text(cx, &format!("Concepts unavailable: {error}"));
            }
        }
    }

    fn request_catalogue_page(&mut self, cx: &mut Cx, page: u32) {
        const PAGE_SIZE: u32 = 4;
        self.catalogue_page = page.max(1);
        self.catalogue_products.clear();
        self.featured_slug = None;
        self.ui.view(cx, ids!(featured_product_showcase)).set_visible(cx, false);
        self.ui.view(cx, ids!(catalogue_row_1)).set_visible(cx, false);
        self.ui.view(cx, ids!(catalogue_row_2)).set_visible(cx, false);
        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Loading products · page {}…", self.catalogue_page));
        self.ui.label(cx, ids!(catalogue_page_label)).set_text(cx, &format!("PAGE {}", self.catalogue_page));
        self.ui.widget(cx, ids!(catalogue_content)).set_scroll_pos(cx, Default::default());
        self.ui.widget(cx, ids!(catalogue_previous)).set_disabled(cx, self.catalogue_page <= 1);
        self.ui.widget(cx, ids!(catalogue_next)).set_disabled(cx, false);
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(self.catalogue_page), page_size: Some(PAGE_SIZE), category: self.selected_category.clone(), sort: Some("newest".to_owned()), ..Default::default()
            }) {
                self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Catalogue unavailable: {error}"));
            }
        }
    }

    fn is_current_catalogue_request(&self, filters: &fsociety_api::ProductFilters) -> bool {
        matches!(&self.route, Some(routes::Route::Home | routes::Route::Shop))
            && filters.page.unwrap_or(1) == self.catalogue_page
            && filters.category.as_deref() == self.selected_category.as_deref()
    }

    fn is_current_concepts_request(&self, filters: &fsociety_api::ConceptFilters) -> bool {
        matches!(&self.route, Some(routes::Route::Concepts | routes::Route::TopicDetail(_)))
            && filters.page.unwrap_or(1) == self.reality_concept_page
            && filters.domain.as_deref() == self.active_concept_domain.as_deref()
    }

    fn set_route(&mut self, cx: &mut Cx, route: routes::Route) {
        let (title, eyebrow, description) = match &route {
            routes::Route::Home => ("HIT HARD.", "HOME / NEW COLLECTION", "Dresses built for the person who refuses to blend in."),
            routes::Route::Shop => ("FIND YOUR FIT.", "SHOP / THE COLLECTION", "Explore the latest pieces from the live FSOCIETY catalogue."),
            routes::Route::Reality => ("KNOW WHAT'S REAL.", "REALITY / QUESTION EVERYTHING", "Explore the topics and ideas behind how people and the world work."),
            routes::Route::Account => ("YOUR FSOCIETY.", "ACCOUNT / YOUR SPACE", "Sign in to manage your profile and saved bag."),
            routes::Route::Checkout => ("YOUR BAG.", "CHECKOUT / MERCHANDISE QUOTE", "Review your items and request a current merchandise quote."),
            routes::Route::Product(_) => ("THE DETAILS.", "PRODUCT / LIVE CATALOGUE", "Product details, availability, sizes, and images come from the FSOCIETY API."),
            _ => (route.title(), "FSOCIETY / COLLECTION", "Discover the FSOCIETY collection."),
        };
        self.ui.label(cx, ids!(page_title)).set_text(cx, eyebrow);
        self.ui.label(cx, ids!(hero_title)).set_text(cx, title);
        self.ui.label(cx, ids!(hero_description)).set_text(cx, description);
        self.ui.view(cx, ids!(home_screen)).set_visible(cx, matches!(&route, routes::Route::Home | routes::Route::Shop));
        self.ui.view(cx, ids!(home_mascot_screen)).set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui.view(cx, ids!(featured_product_showcase)).set_visible(cx, false);
        self.ui.view(cx, ids!(category_filter_section)).set_visible(cx, matches!(&route, routes::Route::Shop));
        self.ui.view(cx, ids!(product_screen)).set_visible(cx, matches!(&route, routes::Route::Product(_)));
        self.ui.view(cx, ids!(checkout_screen)).set_visible(cx, matches!(&route, routes::Route::Checkout));
        self.ui.view(cx, ids!(account_screen)).set_visible(cx, matches!(&route, routes::Route::Account | routes::Route::SignIn | routes::Route::SignUp | routes::Route::AccountSetup));
        let show_reality_landing = matches!(&route, routes::Route::Reality | routes::Route::Topics);
        let show_reality_concepts = matches!(&route, routes::Route::Concepts | routes::Route::TopicDetail(_));
        let show_reality_concept_detail = matches!(&route, routes::Route::ConceptDetail(_));
        self.ui.view(cx, ids!(reality_screen)).set_visible(cx, show_reality_landing || show_reality_concepts || show_reality_concept_detail);
        self.ui.view(cx, ids!(reality_landing)).set_visible(cx, show_reality_landing);
        self.ui.view(cx, ids!(reality_concept_list)).set_visible(cx, show_reality_concepts);
        self.ui.view(cx, ids!(reality_concept_detail)).set_visible(cx, show_reality_concept_detail);
        self.ui.view(cx, ids!(reality_mascot_art)).set_visible(cx, show_reality_landing);
        self.ui.widget(cx, ids!(reality_status)).set_visible(cx, show_reality_landing);
        self.ui.widget(cx, ids!(reality_mascot_status)).set_visible(cx, show_reality_landing);
        self.ui.widget(cx, ids!(reality_boop_button)).set_visible(cx, show_reality_landing);
        self.ui.widget(cx, ids!(catalogue_content)).set_scroll_pos(cx, Default::default());
        self.route = Some(route.clone());

        match route {
            routes::Route::Home => {
                self.selected_category = None;
                self.render_category_buttons(cx);
                self.request_catalogue_page(cx, 1);
            }
            routes::Route::Shop => {
                self.render_category_buttons(cx);
                let page = self.catalogue_page.max(1);
                self.request_catalogue_page(cx, page);
            }
            routes::Route::Reality | routes::Route::Topics => {
                self.active_concept_domain = None;
                if self.reality_topics.is_empty() {
                    self.ui.label(cx, ids!(reality_status)).set_text(cx, "Loading Reality topics…");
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
                let heading = self.reality_topics.iter().find(|topic| topic.slug == slug).map(|topic| topic.name.as_str()).unwrap_or("TOPIC");
                self.ui.label(cx, ids!(reality_topic_heading)).set_text(cx, heading);
                self.request_concept_page(cx, 1);
            }
            routes::Route::Concepts => {
                self.active_concept_domain = None;
                self.ui.label(cx, ids!(reality_topic_heading)).set_text(cx, "ALL CONCEPTS");
                self.request_concept_page(cx, 1);
            }
            routes::Route::ConceptDetail(slug) => {
                self.ui.label(cx, ids!(concept_detail_heading)).set_text(cx, "LOADING CONCEPT…");
                self.ui.label(cx, ids!(concept_detail_text)).set_text(cx, "Loading the full explanation and sources…");
                if let Some(worker) = self.data.as_ref() {
                    if let Err(error) = worker.concept(slug) {
                        self.ui.label(cx, ids!(concept_detail_text)).set_text(cx, &format!("Concept unavailable: {error}"));
                    }
                }
            }
            routes::Route::Product(slug) => {
                if let Some(worker) = self.data.as_ref() {
                    self.ui.label(cx, ids!(product_page_detail)).set_text(cx, "Loading product details…");
                    if let Err(error) = worker.product(slug) {
                        self.ui.label(cx, ids!(product_page_detail)).set_text(cx, &error);
                    }
                }
            }
            _ => {}
        }
    }

    fn render_concept_buttons(&mut self, cx: &mut Cx) {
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
        self.ui.label(cx, ids!(concept_status)).set_text(cx, &status);
        self.ui.label(cx, ids!(concepts_page_label)).set_text(cx, &format!("PAGE {} / {}", self.reality_concept_page, pages));
        self.ui.widget(cx, ids!(concepts_previous_button)).set_disabled(cx, self.reality_concept_page <= 1);
        self.ui.widget(cx, ids!(concepts_next_button)).set_disabled(cx, self.reality_concept_page >= pages);
    }

    fn drain_api_events(&mut self, cx: &mut Cx) {
        let mut events = Vec::new();
        if let Some(worker) = self.data.as_ref() {
            loop {
                match worker.events.try_recv() {
                    Ok(event) => events.push(event),
                    Err(std::sync::mpsc::TryRecvError::Empty | std::sync::mpsc::TryRecvError::Disconnected) => break,
                }
            }
        }
        for event in events {
            match event {
                data::DataEvent::Products { filters, result: Ok(response) } if self.is_current_catalogue_request(&filters) => {
                    const PAGE_SIZE: usize = 4;
                    let count = response.items.len();
                    self.catalogue_page = response.page.max(1);
                    self.catalogue_total = response.total;
                    self.catalogue_products.clear();
                    self.ui.label(cx, ids!(catalogue_page_label)).set_text(cx, &format!("PAGE {} / {}", response.page, response.total.div_ceil(PAGE_SIZE as u64)));
                    let first_number = if count == 0 { 0 } else { ((response.page.saturating_sub(1)) as usize * PAGE_SIZE) + 1 };
                    let last_number = first_number + count.saturating_sub(1);
                    let status = if count == 0 {
                        if self.selected_category.is_some() {
                            "No products match this category. Choose ALL or another category.".to_owned()
                        } else {
                            "No products are available in the live catalogue right now.".to_owned()
                        }
                    } else {
                        format!("Showing {first_number}–{last_number} of {} products · live catalogue", response.total)
                    };
                    self.ui.label(cx, ids!(product_status)).set_text(cx, &status);
                    let pages = response.total.div_ceil(PAGE_SIZE as u64) as u32;
                    self.ui.widget(cx, ids!(catalogue_previous)).set_disabled(cx, response.page <= 1);
                    self.ui.widget(cx, ids!(catalogue_next)).set_disabled(cx, response.page >= pages);
                    self.ui.label(cx, ids!(catalogue_page_label)).set_text(cx, &format!("PAGE {} / {}", response.page, pages.max(1)));
                    self.featured_slug = response.items.first().map(|product| product.slug.clone());
                    self.ui.view(cx, ids!(featured_product_showcase)).set_visible(cx, count > 0 && matches!(&self.route, Some(routes::Route::Home)));
                    if let Some(image) = response.items.first().and_then(|product| product.images.iter().min_by_key(|image| image.position)) {
                        if let Err(error) = self.ui.image(cx, ids!(featured_product_image)).load_image_http_by_url_async(cx, &image.url) {
                            self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Products loaded; image could not start: {error}"));
                        }
                    }
                    self.ui.view(cx, ids!(catalogue_row_1)).set_visible(cx, count > 0);
                    self.ui.view(cx, ids!(catalogue_row_2)).set_visible(cx, count > 2);
                    self.ui.view(cx, ids!(catalogue_card_0)).set_visible(cx, count > 0);
                    self.ui.view(cx, ids!(catalogue_card_1)).set_visible(cx, count > 1);
                    self.ui.view(cx, ids!(catalogue_card_2)).set_visible(cx, count > 2);
                    self.ui.view(cx, ids!(catalogue_card_3)).set_visible(cx, count > 3);
                    for (index, product) in response.items.iter().take(PAGE_SIZE).enumerate() {
                        self.catalogue_products.push(product.slug.clone());
                        let name = product.name.as_str();
                        let meta = format!("{} {}  ·  {}\n{}", product.currency, product.price, product.category.name, if product.stock == 0 { "SOLD OUT".to_owned() } else { format!("{} IN STOCK", product.stock) });
                        match index {
                            0 => {
                                self.ui.label(cx, ids!(catalogue_name_0)).set_text(cx, name);
                                self.ui.label(cx, ids!(catalogue_meta_0)).set_text(cx, &meta);
                                if let Some(image) = product.images.iter().min_by_key(|image| image.position) {
                                    if let Err(error) = self.ui.image(cx, ids!(catalogue_image_0)).load_image_http_by_url_async(cx, &image.url) {
                                        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Products loaded; image unavailable: {error}"));
                                    }
                                }
                            }
                            1 => {
                                self.ui.label(cx, ids!(catalogue_name_1)).set_text(cx, name);
                                self.ui.label(cx, ids!(catalogue_meta_1)).set_text(cx, &meta);
                                if let Some(image) = product.images.iter().min_by_key(|image| image.position) {
                                    if let Err(error) = self.ui.image(cx, ids!(catalogue_image_1)).load_image_http_by_url_async(cx, &image.url) {
                                        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Products loaded; image unavailable: {error}"));
                                    }
                                }
                            }
                            2 => {
                                self.ui.label(cx, ids!(catalogue_name_2)).set_text(cx, name);
                                self.ui.label(cx, ids!(catalogue_meta_2)).set_text(cx, &meta);
                                if let Some(image) = product.images.iter().min_by_key(|image| image.position) {
                                    if let Err(error) = self.ui.image(cx, ids!(catalogue_image_2)).load_image_http_by_url_async(cx, &image.url) {
                                        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Products loaded; image unavailable: {error}"));
                                    }
                                }
                            }
                            3 => {
                                self.ui.label(cx, ids!(catalogue_name_3)).set_text(cx, name);
                                self.ui.label(cx, ids!(catalogue_meta_3)).set_text(cx, &meta);
                                if let Some(image) = product.images.iter().min_by_key(|image| image.position) {
                                    if let Err(error) = self.ui.image(cx, ids!(catalogue_image_3)).load_image_http_by_url_async(cx, &image.url) {
                                        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Products loaded; image unavailable: {error}"));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
                data::DataEvent::Products { filters, result: Err(error) } if self.is_current_catalogue_request(&filters) => {
                    self.catalogue_products.clear();
                    self.ui.view(cx, ids!(catalogue_row_1)).set_visible(cx, false);
                    self.ui.view(cx, ids!(catalogue_row_2)).set_visible(cx, false);
                    self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Catalogue unavailable: {error}"));
                    self.ui.view(cx, ids!(featured_product_showcase)).set_visible(cx, false);
                    self.ui.widget(cx, ids!(catalogue_previous)).set_disabled(cx, true);
                    self.ui.widget(cx, ids!(catalogue_next)).set_disabled(cx, true);
                }
                data::DataEvent::Product { slug, result: Ok(product) } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) => {
                    let sizes = product.variants.iter().filter(|variant| variant.active && variant.stock > 0)
                        .map(|variant| format!("{} ({})", size_label(&variant.size), variant.stock)).collect::<Vec<_>>().join("  ·  ");
                    let description = product.description.as_deref().unwrap_or("No description is available for this piece yet.");
                    let availability = if product.stock == 0 { "Sold out" } else { "Available" };
                    let sizes = if sizes.is_empty() { "See store for current sizes" } else { &sizes };
                    let details = format!("{}\n{} {}  ·  {}\n{}\n{} · {} in stock\nSizes: {}", product.name, product.currency, product.price, product.category.name, description, availability, product.stock, sizes);
                    self.ui.label(cx, ids!(product_page_detail)).set_text(cx, &details);
                    if let Some(image) = product.images.iter().min_by_key(|image| image.position) {
                        let _ = self.ui.image(cx, ids!(product_page_image)).load_image_http_by_url_async(cx, &image.url);
                    }
                }
                data::DataEvent::Product { slug, result: Err(error) } if matches!(&self.route, Some(routes::Route::Product(current)) if current == &slug) => {
                    let message = format!("Product unavailable: {error}");
                    self.ui.label(cx, ids!(product_page_detail)).set_text(cx, &message);
                }
                data::DataEvent::Categories(Ok(categories)) => {
                    self.catalogue_categories = categories;
                    self.render_category_buttons(cx);
                }
                data::DataEvent::Categories(Err(error)) => {
                    self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Category filters unavailable: {error}"));
                }
                data::DataEvent::Topics(Ok(topics)) => {
                    self.reality_topics = topics;
                    self.reality_topic_page = 1;
                    self.ui.label(cx, ids!(reality_status)).set_text(cx, if self.reality_topics.is_empty() { "No Reality topics are available right now." } else { "Choose a topic to explore its concepts." });
                    self.render_topic_page(cx);
                }
                data::DataEvent::Topics(Err(error)) => self.ui.label(cx, ids!(reality_status)).set_text(cx, &format!("Reality topics unavailable: {error}")),
                data::DataEvent::Concepts { filters, result: Ok(response) } if self.is_current_concepts_request(&filters) => {
                    self.reality_concepts = response.items;
                    self.reality_concept_page = response.page.max(1);
                    self.reality_concept_total = response.total;
                    self.render_concept_buttons(cx);
                }
                data::DataEvent::Concepts { filters, result: Err(error) } if self.is_current_concepts_request(&filters) => {
                    self.ui.label(cx, ids!(concept_status)).set_text(cx, &format!("Concepts unavailable: {error}"));
                }
                data::DataEvent::Concept { slug, result: Ok(concept) } if matches!(&self.route, Some(routes::Route::ConceptDetail(current)) if current == &slug) => {
                    self.ui.label(cx, ids!(concept_detail_heading)).set_text(cx, &concept.title);
                    self.ui.label(cx, ids!(concept_detail_text)).set_text(cx, &format_concept_detail(&concept));
                }
                data::DataEvent::Concept { slug, result: Err(error) } if matches!(&self.route, Some(routes::Route::ConceptDetail(current)) if current == &slug) => {
                    self.ui.label(cx, ids!(concept_detail_text)).set_text(cx, &format!("Concept unavailable: {error}"));
                }
                data::DataEvent::WorkerError(error) => match self.route.as_ref() {
                    Some(routes::Route::Home | routes::Route::Shop) => self.ui.label(cx, ids!(product_status)).set_text(cx, &error),
                    Some(routes::Route::Reality | routes::Route::Topics) => self.ui.label(cx, ids!(reality_status)).set_text(cx, &error),
                    Some(routes::Route::TopicDetail(_) | routes::Route::Concepts) => self.ui.label(cx, ids!(concept_status)).set_text(cx, &error),
                    Some(routes::Route::Product(_)) => self.ui.label(cx, ids!(product_page_detail)).set_text(cx, &error),
                    Some(routes::Route::ConceptDetail(_)) => self.ui.label(cx, ids!(concept_detail_text)).set_text(cx, &error),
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

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.data = Some(data::DataWorker::new());
        self.poll_timer = cx.start_interval(0.2);
        self.next_frame = cx.new_next_frame();
        self.render_category_buttons(cx);
        if let Some(worker) = self.data.as_ref() {
            let _ = worker.categories();
        }
        self.set_route(cx, routes::Route::Home);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let category_index = if self.ui.button(cx, ids!(category_all_button)).clicked(actions) {
            Some(None)
        } else {
            let buttons = [
                self.ui.button(cx, ids!(category_button_0)),
                self.ui.button(cx, ids!(category_button_1)),
                self.ui.button(cx, ids!(category_button_2)),
                self.ui.button(cx, ids!(category_button_3)),
                self.ui.button(cx, ids!(category_button_4)),
                self.ui.button(cx, ids!(category_button_5)),
                self.ui.button(cx, ids!(category_button_6)),
            ];
            buttons.iter().position(|button| button.clicked(actions)).map(|index| Some(index))
        };
        if let Some(category_index) = category_index {
            self.selected_category = category_index.and_then(|index| self.catalogue_categories.get(index).map(|category| category.slug.clone()));
            self.render_category_buttons(cx);
            self.request_catalogue_page(cx, 1);
        }

        if self.ui.button(cx, ids!(topics_previous_button)).clicked(actions) && self.reality_topic_page > 1 {
            self.reality_topic_page -= 1;
            self.render_topic_page(cx);
        } else if self.ui.button(cx, ids!(topics_next_button)).clicked(actions) {
            let pages = self.reality_topics.len().max(1).div_ceil(8) as u32;
            if self.reality_topic_page < pages {
                self.reality_topic_page += 1;
                self.render_topic_page(cx);
            }
        }

        if self.ui.button(cx, ids!(concepts_previous_button)).clicked(actions) && self.reality_concept_page > 1 {
            self.request_concept_page(cx, self.reality_concept_page - 1);
        } else if self.ui.button(cx, ids!(concepts_next_button)).clicked(actions) {
            let pages = self.reality_concept_total.div_ceil(8) as u32;
            if self.reality_concept_page < pages {
                self.request_concept_page(cx, self.reality_concept_page + 1);
            }
        }

        let topic_buttons = [
            self.ui.button(cx, ids!(reality_topic_button_0)),
            self.ui.button(cx, ids!(reality_topic_button_1)),
            self.ui.button(cx, ids!(reality_topic_button_2)),
            self.ui.button(cx, ids!(reality_topic_button_3)),
            self.ui.button(cx, ids!(reality_topic_button_4)),
            self.ui.button(cx, ids!(reality_topic_button_5)),
            self.ui.button(cx, ids!(reality_topic_button_6)),
            self.ui.button(cx, ids!(reality_topic_button_7)),
        ];
        let selected_topic = topic_buttons.iter().position(|button| button.clicked(actions))
            .and_then(|slot| self.reality_topics.get((self.reality_topic_page as usize - 1) * 8 + slot))
            .map(|topic| routes::Route::TopicDetail(topic.slug.clone()));

        let concept_buttons = [
            self.ui.button(cx, ids!(concept_button_0)),
            self.ui.button(cx, ids!(concept_button_1)),
            self.ui.button(cx, ids!(concept_button_2)),
            self.ui.button(cx, ids!(concept_button_3)),
            self.ui.button(cx, ids!(concept_button_4)),
            self.ui.button(cx, ids!(concept_button_5)),
            self.ui.button(cx, ids!(concept_button_6)),
            self.ui.button(cx, ids!(concept_button_7)),
        ];
        let selected_concept = concept_buttons.iter().position(|button| button.clicked(actions))
            .and_then(|index| self.reality_concepts.get(index))
            .map(|concept| routes::Route::ConceptDetail(concept.slug.clone()));

        let next_route = if self.ui.button(cx, ids!(home_button)).clicked(actions) {
            Some(routes::Route::Home)
        } else if self.ui.button(cx, ids!(shop_button)).clicked(actions)
            || self.ui.button(cx, ids!(shop_cta)).clicked(actions)
            || self.ui.button(cx, ids!(search_button)).clicked(actions) {
            Some(routes::Route::Shop)
        } else if self.ui.button(cx, ids!(featured_open_button)).clicked(actions) {
            self.featured_slug.clone().map(routes::Route::Product)
        } else if self.ui.button(cx, ids!(catalogue_open_0)).clicked(actions) {
            self.catalogue_products.get(0).cloned().map(routes::Route::Product)
        } else if self.ui.button(cx, ids!(catalogue_open_1)).clicked(actions) {
            self.catalogue_products.get(1).cloned().map(routes::Route::Product)
        } else if self.ui.button(cx, ids!(catalogue_open_2)).clicked(actions) {
            self.catalogue_products.get(2).cloned().map(routes::Route::Product)
        } else if self.ui.button(cx, ids!(catalogue_open_3)).clicked(actions) {
            self.catalogue_products.get(3).cloned().map(routes::Route::Product)
        } else if self.ui.button(cx, ids!(catalogue_previous)).clicked(actions) {
            if self.catalogue_page > 1 {
                self.request_catalogue_page(cx, self.catalogue_page - 1);
            }
            None
        } else if self.ui.button(cx, ids!(catalogue_next)).clicked(actions) {
            let pages = self.catalogue_total.div_ceil(4) as u32;
            if self.catalogue_page < pages {
                self.request_catalogue_page(cx, self.catalogue_page + 1);
            }
            None
        } else if self.ui.button(cx, ids!(reality_button)).clicked(actions) {
            Some(routes::Route::Reality)
        } else if self.ui.button(cx, ids!(account_button)).clicked(actions) {
            Some(routes::Route::Account)
        } else if self.ui.button(cx, ids!(bag_button)).clicked(actions) {
            Some(routes::Route::Checkout)
        } else if self.ui.button(cx, ids!(all_concepts_button)).clicked(actions) {
            Some(routes::Route::Concepts)
        } else {
            None
        };
        if let Some(route) = selected_topic.or(selected_concept).or(next_route) { self.navigate_to(cx, route); }

        if self.ui.button(cx, ids!(product_back_button)).clicked(actions)
            || self.ui.button(cx, ids!(checkout_back_button)).clicked(actions) {
            self.back_to_collection(cx);
        }
        if self.ui.button(cx, ids!(reality_back_button)).clicked(actions) {
            if !self.navigate_back(cx) { self.set_route(cx, routes::Route::Reality); }
        }
        if self.ui.button(cx, ids!(concept_detail_back_button)).clicked(actions) {
            if !self.navigate_back(cx) { self.set_route(cx, routes::Route::Concepts); }
        }

        if self.ui.button(cx, ids!(boop_button)).clicked(actions) {
            self.boop_count += 1;
            let message = match self.boop_count % 3 {
                1 => "Hope sends you a little love. ♥",
                2 => "Hope heard you. Tap again for a surprise.",
                _ => "Okay, okay — Hope is dizzy! ✦",
            };
            self.ui.label(cx, ids!(mascot_status)).set_text(cx, message);
            self.hero_boop_started = Some(self.frame_time);
        }

        if self.ui.button(cx, ids!(reality_boop_button)).clicked(actions) {
            self.reality_boop_count += 1;
            let message = if self.reality_boop_count % 3 == 0 {
                "System overheat! ✦"
            } else {
                "A little more reality, a little less autopilot."
            };
            self.ui.label(cx, ids!(reality_mascot_status)).set_text(cx, message);
            self.reality_boop_started = Some(self.frame_time);
        }
    }
}

fn format_product_card(name: &str, currency: &str, price: &str, category: &str, description: Option<&str>) -> String {
    let description = description.unwrap_or("Discover this piece from the collection.").trim();
    format!("{name}\n{currency} {price}  ·  {category}\n{description}")
}

fn format_concept_detail(concept: &fsociety_api::Concept) -> String {
    let mut parts = vec![
        concept.summary.clone(),
        format!("{} · {} · about {} min", concept.domain.name, concept.evidence_level, concept.estimated_reading_minutes),
    ];
    for section in &concept.sections {
        parts.push(format!("{}\n{}", section.title, section.content));
    }
    if !concept.tags.is_empty() {
        parts.push(format!("Topics: {}", concept.tags.join(" · ")));
    }
    let sources = concept.sources.iter().map(|source| {
        source.source.citation.as_deref().filter(|citation| !citation.trim().is_empty())
            .or(source.source.url.as_deref()).unwrap_or(source.source.title.as_str()).to_owned()
    }).collect::<Vec<_>>();
    if !sources.is_empty() {
        parts.push(format!("Sources\n{}", sources.join("\n")));
    }
    parts.join("\n\n")
}

fn size_label(size: &fsociety_api::ProductSize) -> &'static str {
    match size {
        fsociety_api::ProductSize::Xs => "XS",
        fsociety_api::ProductSize::S => "S",
        fsociety_api::ProductSize::M => "M",
        fsociety_api::ProductSize::L => "L",
        fsociety_api::ProductSize::Xl => "XL",
        fsociety_api::ProductSize::Xxl => "XXL",
    }
}

#[cfg(test)]
mod tests {
    use super::{format_concept_detail, format_product_card};

    #[test]
    fn catalogue_card_keeps_backend_name_price_category_and_description() {
        let card = format_product_card("Midnight Dress", "INR", "12990.00", "Dresses", Some("A sharp evening silhouette."));
        assert_eq!(card, "Midnight Dress\nINR 12990.00  ·  Dresses\nA sharp evening silhouette.");
    }

    #[test]
    fn catalogue_card_has_a_readable_fallback_for_missing_description() {
        assert!(format_product_card("Midnight Dress", "INR", "12990.00", "Dresses", None).contains("Discover this piece"));
    }

    #[test]
    fn reality_concept_detail_includes_sections_tags_and_evidence_context() {
        let concept = fsociety_api::Concept {
            id: "concept-id".into(),
            slug: "sleep-and-memory".into(),
            title: "Sleep and memory".into(),
            summary: "Sleep supports memory consolidation.".into(),
            domain: fsociety_api::Domain { id: "mind".into(), name: "Mind".into(), slug: "mind".into(), description: None },
            difficulty: "beginner".into(),
            evidence_level: "strong".into(),
            estimated_reading_minutes: 5,
            status: "published".into(),
            sections: vec![fsociety_api::ContentSection { r#type: "explanation".into(), title: "What happens".into(), content: "Memories are stabilized during sleep.".into() }],
            tags: vec!["memory".into()],
            sources: Vec::new(),
        };

        let detail = format_concept_detail(&concept);
        assert!(detail.contains("Mind · strong · about 5 min"));
        assert!(detail.contains("What happens\nMemories are stabilized during sleep."));
        assert!(detail.contains("Topics: memory"));
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        makepad_widgets::script_mod(vm);
        self::script_mod(vm)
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
        if let Event::NextFrame(next) = event {
            if next.set.contains(&self.next_frame) {
                self.frame_time = next.time;
                let hero_angle = mascot_angle(next.time, self.hero_boop_started, 1.1);
                let reality_angle = mascot_angle(next.time, self.reality_boop_started, 0.8);
                self.ui.image(cx, ids!(hero_mascot_image)).set_uniform(cx, live_id!(rotation), &[hero_angle]);
                self.ui.image(cx, ids!(reality_mascot_image)).set_uniform(cx, live_id!(rotation), &[reality_angle]);
                self.next_frame = cx.new_next_frame();
            }
        }
        if let Event::Timer(timer) = event {
            if timer.timer_id == self.poll_timer.0 {
                self.drain_api_events(cx);
            }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

fn mascot_angle(now: f64, boop_started: Option<f64>, idle_rate: f64) -> f32 {
    if let Some(started) = boop_started {
        let elapsed = now - started;
        if (0.0..0.48).contains(&elapsed) {
            return ((elapsed * 22.0).sin() * 13.0 * (1.0 - elapsed / 0.48)) as f32;
        }
    }
    (now.mul_add(idle_rate, 0.0).sin() * 0.7) as f32
}
