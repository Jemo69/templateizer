//! Shared library for Templateizer: model, disk store, templates, rendering, and views.
//! The desktop app, MCP server, and Android host all use these modules.

pub mod app;
pub mod draw;
pub mod export;
pub mod model;
pub mod store;
pub mod templates;
pub mod view;

/// The spec the Kotlin Android host runs. Kept separate so the headless tests can exercise
/// the same setup, scene, and poll closures a device sees without opening a window.
fn android_app_spec() -> rune::AppSpec<app::State> {
    fn android_view(s: &app::State, cx: &mut rune::Cx<app::State>) -> rune::El {
        view::view(s, cx)
    }
    rune::AppSpec::<app::State> {
        scenes: &[("poster", |s| s.load_starter("poster"))],
        setup: Some(|s, waker| s.setup(waker)),
        poll: Some(|s, now, _| {
            if now - s.last_poll < 1.0 {
                return false;
            }
            s.last_poll = now;
            s.sync_from_disk()
        }),
        ..rune::AppSpec::new("Templateizer", (360.0, 800.0), app::State::new, android_view)
    }
}

/// Entry point used by Rune's Kotlin Android host. The macro is a no-op on desktop.
pub fn android_start() {
    rune::run(android_app_spec());
}

rune::android_main!(android_start);

#[cfg(test)]
mod android_tests;
