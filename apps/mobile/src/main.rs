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

                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        scroll_bars: ScrollBars{}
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
                                        src: crate_resource("self:resources/hero-model.png")
                                    }
                                }
                                featured_open_button := Button{text: "VIEW THE LATEST PIECE" width: Fill height: 46}
                            }
                            product_status := Label{
                                text: "Connecting to the FSOCIETY collection…"
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 13
                            }
                            category_list := Label{
                                text: ""
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 12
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
                                    catalogue_image_0 := Image{width: Fill height: 184 src: crate_resource("self:resources/hero-model.png")}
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
                                    catalogue_image_1 := Image{width: Fill height: 184 src: crate_resource("self:resources/hero-model.png")}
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
                                    catalogue_image_2 := Image{width: Fill height: 184 src: crate_resource("self:resources/hero-model.png")}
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
                                    catalogue_image_3 := Image{width: Fill height: 184 src: crate_resource("self:resources/hero-model.png")}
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
                                src: crate_resource("self:resources/hero-model.png")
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
                            View{
                                width: Fill
                                height: 360
                                align: Align{x: 0.5}
                                reality_mascot_image := Image{
                                    width: 208
                                    height: 360
                                    src: crate_resource("self:resources/reality-mascot-idle.png")
                                }
                            }

                            reality_status := Label{
                                text: "Reality topics will appear here."
                                draw_text.color: #x9da3b4
                                draw_text.text_style.font_size: 12
                            }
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
}

impl App {
    fn request_catalogue_page(&mut self, cx: &mut Cx, page: u32) {
        const PAGE_SIZE: u32 = 4;
        self.catalogue_page = page.max(1);
        self.catalogue_products.clear();
        self.ui.view(cx, ids!(catalogue_row_1)).set_visible(cx, false);
        self.ui.view(cx, ids!(catalogue_row_2)).set_visible(cx, false);
        self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Loading products · page {}…", self.catalogue_page));
        self.ui.label(cx, ids!(catalogue_page_label)).set_text(cx, &format!("PAGE {}", self.catalogue_page));
        if let Some(worker) = self.data.as_ref() {
            if let Err(error) = worker.products(fsociety_api::ProductFilters {
                page: Some(self.catalogue_page), page_size: Some(PAGE_SIZE), sort: Some("newest".to_owned()), ..Default::default()
            }) {
                self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Catalogue unavailable: {error}"));
            }
        }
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
        self.ui.view(cx, ids!(featured_product_showcase)).set_visible(cx, matches!(&route, routes::Route::Home));
        self.ui.view(cx, ids!(product_screen)).set_visible(cx, matches!(&route, routes::Route::Product(_)));
        self.ui.view(cx, ids!(checkout_screen)).set_visible(cx, matches!(&route, routes::Route::Checkout));
        self.ui.view(cx, ids!(account_screen)).set_visible(cx, matches!(&route, routes::Route::Account | routes::Route::SignIn | routes::Route::SignUp | routes::Route::AccountSetup));
        self.ui.view(cx, ids!(reality_screen)).set_visible(cx, matches!(&route, routes::Route::Reality | routes::Route::Topics | routes::Route::Concepts | routes::Route::TopicDetail(_) | routes::Route::ConceptDetail(_)));
        self.route = Some(route.clone());

        match route {
            routes::Route::Home | routes::Route::Shop => {
                let page = self.catalogue_page.max(1);
                self.request_catalogue_page(cx, page);
            }
            routes::Route::Reality => {
                if let Some(worker) = self.data.as_ref() {
                    self.ui.label(cx, ids!(reality_status)).set_text(cx, "Loading Reality topics…");
                    if let Err(error) = worker.topics() {
                        self.ui.label(cx, ids!(reality_status)).set_text(cx, &error);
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
                data::DataEvent::Products(Ok(response)) => {
                    const PAGE_SIZE: usize = 4;
                    let count = response.items.len();
                    self.catalogue_page = response.page.max(1);
                    self.catalogue_total = response.total;
                    self.catalogue_products.clear();
                    self.ui.label(cx, ids!(catalogue_page_label)).set_text(cx, &format!("PAGE {} / {}", response.page, response.total.div_ceil(PAGE_SIZE as u64)));
                    let first_number = if count == 0 { 0 } else { ((response.page.saturating_sub(1)) as usize * PAGE_SIZE) + 1 };
                    let last_number = first_number + count.saturating_sub(1);
                    let status = if count == 0 {
                        "No products match this catalogue page.".to_owned()
                    } else {
                        format!("Showing {first_number}–{last_number} of {} products · live catalogue", response.total)
                    };
                    self.ui.label(cx, ids!(product_status)).set_text(cx, &status);
                    self.featured_slug = response.items.first().map(|product| product.slug.clone());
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
                data::DataEvent::Products(Err(error)) => {
                    self.catalogue_products.clear();
                    self.ui.view(cx, ids!(catalogue_row_1)).set_visible(cx, false);
                    self.ui.view(cx, ids!(catalogue_row_2)).set_visible(cx, false);
                    self.ui.label(cx, ids!(product_status)).set_text(cx, &format!("Catalogue unavailable: {error}"));
                }
                data::DataEvent::Product(Ok(product)) => {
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
                data::DataEvent::Product(Err(error)) => {
                    let message = format!("Product unavailable: {error}");
                    self.ui.label(cx, ids!(product_page_detail)).set_text(cx, &message);
                }
                data::DataEvent::Categories(Ok(categories)) => {
                    let names = categories.iter().map(|category| category.name.as_str()).collect::<Vec<_>>().join("  ·  ");
                    self.ui.label(cx, ids!(category_list)).set_text(cx, &names);
                }
                data::DataEvent::Categories(Err(error)) => self.ui.label(cx, ids!(category_list)).set_text(cx, &format!("Categories unavailable: {error}")),
                data::DataEvent::Topics(Ok(topics)) => {
                    let names = topics.iter().map(|topic| format!("{}\n{}", topic.name, topic.description.as_deref().unwrap_or("Explore this topic."))).collect::<Vec<_>>().join("\n\n");
                    self.ui.label(cx, ids!(reality_status)).set_text(cx, &names);
                }
                data::DataEvent::Topics(Err(error)) => self.ui.label(cx, ids!(reality_status)).set_text(cx, &format!("Reality topics unavailable: {error}")),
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
        if let Some(worker) = self.data.as_ref() {
            let _ = worker.categories();
        }
        self.set_route(cx, routes::Route::Home);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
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
        } else if self.ui.button(cx, ids!(product_back_button)).clicked(actions) {
            Some(routes::Route::Shop)
        } else if self.ui.button(cx, ids!(checkout_back_button)).clicked(actions) {
            Some(routes::Route::Shop)
        } else if self.ui.button(cx, ids!(reality_button)).clicked(actions) {
            Some(routes::Route::Reality)
        } else if self.ui.button(cx, ids!(account_button)).clicked(actions) {
            Some(routes::Route::Account)
        } else if self.ui.button(cx, ids!(bag_button)).clicked(actions) {
            Some(routes::Route::Checkout)
        } else {
            None
        };
        if let Some(route) = next_route { self.set_route(cx, route); }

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
    use super::format_product_card;

    #[test]
    fn catalogue_card_keeps_backend_name_price_category_and_description() {
        let card = format_product_card("Midnight Dress", "INR", "12990.00", "Dresses", Some("A sharp evening silhouette."));
        assert_eq!(card, "Midnight Dress\nINR 12990.00  ·  Dresses\nA sharp evening silhouette.");
    }

    #[test]
    fn catalogue_card_has_a_readable_fallback_for_missing_description() {
        assert!(format_product_card("Midnight Dress", "INR", "12990.00", "Dresses", None).contains("Discover this piece"));
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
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
