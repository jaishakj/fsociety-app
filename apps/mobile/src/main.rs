use makepad_widgets::*;

mod app;
#[expect(dead_code, reason = "worker API operations are wired by WS6")]
mod data;
mod dock;
mod images;
mod kicks_3d;
mod kicks_fx;
mod mascot;
#[allow(dead_code, reason = "route stack helpers are wired by WS4")]
mod routes;
mod transitions;
mod ui;

pub use app::App;

app_main!(App, font_set: System);
