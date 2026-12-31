// Cosmic Doro — main window.

mod instance;
mod prefs;
mod ui;

use gpui_kit::{AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use instance::Handoff;
use prefs::Prefs;
use std::time::Duration;

fn main() {
    // An optional page to open on: `--timer`, `--reports` or `--settings`.
    let page = std::env::args().nth(1).and_then(|a| ui::View::from_key(a.strip_prefix("--")?));
    let handoff = Handoff::claim();
    if let Some(page) = page {
        handoff.set_view(page);
    }
    let prefs = Prefs::load();

    gpui_kit::application().with_assets(gpui_kit::assets::AllAssets).run(move |cx| {
        gpui_kit::init(cx);
        ui::init_theme(&prefs, cx);
        ui::bind_keys(cx);
        cx.on_action(|_: &ui::Quit, cx| cx.quit());
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let successor = handoff.clone();
        cx.spawn(async move |cx| {
            while !successor.replaced() {
                cx.background_executor().timer(Duration::from_millis(100)).await;
            }
            cx.update(|cx| cx.quit());
        })
        .detach();

        let (width, height) = handoff.size();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(width), px(height)), cx))),
            titlebar: Some(TitlebarOptions { title: Some(doro::APP_NAME.into()), ..Default::default() }),
            // Matches the desktop entry, so the dock shows the right icon.
            app_id: Some(doro::APP_ID.into()),
            window_min_size: Some(size(px(420.), px(560.))),
            // See-through and blurred for the glass style.
            window_background: ui::window_background(cx),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            let doro = cx.new(ui::Doro::new);
            cx.new(|cx| ui::Shell::new(doro, prefs, true, handoff, window, cx))
        })
        .expect("open window");
        cx.activate(true);
    });
}
