use makepad_widgets::*;

mod app;
mod controls;
mod crash_log;
#[expect(dead_code, reason = "worker API operations are wired by WS6")]
mod data;
mod dock;
mod gallery;
mod glass;
mod images;
mod kicks_3d;
mod kicks_fx;
mod list_portals;
mod mascot;
mod perf;
mod persist;
#[allow(dead_code, reason = "route stack helpers are wired by WS4")]
mod routes;
mod shop_portal;
mod transitions;
mod ui;

pub use app::App;

app_main!(App, font_set: System);
