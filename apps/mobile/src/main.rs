pub use makepad_widgets;

use makepad_widgets::*;

mod routes;
mod images;
mod data;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*

    let app = startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(390, 844)
                pass.clear_color: #x0b0b0e
                body +: {
                    padding: Inset{
                        top: mod.widgets.SAFE_INSET_PAD_TOP
                        right: mod.widgets.SAFE_INSET_PAD_RIGHT
                        bottom: mod.widgets.SAFE_INSET_PAD_BOTTOM
                        left: mod.widgets.SAFE_INSET_PAD_LEFT
                    }
                    flow: Down
                    spacing: 20

                    View{
                        width: Fill
                        height: Fit
                        flow: Right
                        align: Align{y: 0.5}
                        Label{
                            text: "FSOCIETY"
                            draw_text.color: #xedede8
                            draw_text.text_style.font_size: 18
                        }
                        Filler{}
                        search_button := Button{text: "Search" width: 72 height: 42}
                        bag_button := Button{text: "Bag" width: 62 height: 42}
                    }

                    View{
                        width: Fill
                        height: Fill
                        flow: Down
                        spacing: 16
                        padding: 24
                        align: Align{x: 0.0 y: 0.5}
                        draw_bg.color: #x17181c
                        draw_bg.border_radius: 24.0

                        page_title := Label{
                            text: "Home"
                            draw_text.color: #xedede8
                            draw_text.text_style.font_size: 20
                        }
                        Label{
                            text: "A COLLECTION FILM"
                            draw_text.color: #xff2e43
                            draw_text.text_style.font_size: 11
                        }
                        Label{
                            text: "HIT HARD."
                            draw_text.color: #xedede8
                            draw_text.text_style.font_size: 38
                        }
                        Label{
                            text: "Dresses built for the person who refuses to blend in."
                            draw_text.color: #x9da3b4
                            draw_text.text_style.font_size: 15
                        }
                        Button{
                            text: "SHOP THE COLLECTION"
                            width: Fill
                            height: 52
                            draw_bg +: {
                                color: #xff2e43
                                color_hover: #xff2e43
                                color_down: #x7a1420
                                border_color: #xff2e43
                                border_color_hover: #xff2e43
                                border_color_down: #x7a1420
                                border_radius: 26.0
                            }
                            draw_text +: {
                                color: #x0b0b0e
                                color_hover: #x0b0b0e
                                color_down: #xedede8
                                text_style +: {font_size: 12.0}
                            }
                        }
                    }

                    View{
                        width: Fill
                        height: Fit
                        flow: Right
                        align: Center
                        spacing: 8
                        home_button := Button{text: "Home" width: Fill height: 48}
                        shop_button := Button{text: "Shop" width: Fill height: 48}
                        reality_button := Button{text: "Reality" width: Fill height: 48}
                        account_button := Button{text: "Account" width: Fill height: 48}
                    }
                }
            }
        }
    }
    app
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    route: Option<routes::Route>,
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.route = Some(routes::Route::Home);
        self.ui.label(cx, ids!(page_title)).set_text(cx, "Home");
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let next_route = if self.ui.button(cx, ids!(home_button)).clicked(actions) {
            Some(routes::Route::Home)
        } else if self.ui.button(cx, ids!(shop_button)).clicked(actions) {
            Some(routes::Route::Shop)
        } else if self.ui.button(cx, ids!(reality_button)).clicked(actions) {
            Some(routes::Route::Reality)
        } else if self.ui.button(cx, ids!(account_button)).clicked(actions) {
            Some(routes::Route::Account)
        } else if self.ui.button(cx, ids!(bag_button)).clicked(actions) {
            Some(routes::Route::Checkout)
        } else if self.ui.button(cx, ids!(search_button)).clicked(actions) {
            Some(routes::Route::Shop)
        } else {
            None
        };
        if let Some(route) = next_route {
            self.ui.label(cx, ids!(page_title)).set_text(cx, route.title());
            self.route = Some(route);
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}
