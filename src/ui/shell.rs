use super::kit::{ActivePalette as _, Appearance, Corners, ThemeStyle};
use super::reports::reports_page;
use super::settings::{SettingsEvent, SettingsScreen};
use super::sidebar::{self, sidebar};
use super::timer::timer_page;
use super::widgets::{ConfirmDialog, ConfirmEvent};
use super::*;
use crate::instance::Handoff;
use crate::prefs::{DEFAULT_TEXT_SCALE, Prefs, clamp_text_scale, step_text_scale};
use doro::engine::Status;
use gpui_kit::{
    Context, Entity, FocusHandle, Focusable, IntoElement, Render, Subscription, Window, div, prelude::*, rems,
};

/// Below this window width, in rems, the sidebar collapses by itself.
const AUTO_COLLAPSE: f32 = 40.;

pub struct Shell {
    view: View,
    prefs: Prefs,
    /// Off in tests, which must not touch the user's preferences.
    persist: bool,
    pub(super) doro: Entity<Doro>,
    settings: Entity<SettingsScreen>,
    confirm_clear: Option<(Entity<ConfirmDialog>, Subscription)>,
    title: String,
    handoff: Handoff,
    focus: FocusHandle,
}

impl Shell {
    pub fn new(
        doro: Entity<Doro>,
        prefs: Prefs,
        persist: bool,
        handoff: Handoff,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let text_scale = clamp_text_scale(prefs.text_scale);
        super::text_scale::set_text_scale(text_scale, window, cx);
        let corners = Corners::from_key(&prefs.corners);
        let appearance = super::appearance_from(&prefs);
        cx.set_global(corners);
        appearance.clone().apply(cx);
        window.set_background_appearance(super::window_background(cx));

        let settings = cx.new(|cx| SettingsScreen::new(doro.clone(), text_scale, corners, &appearance, window, cx));
        cx.subscribe_in(&settings, window, |this, _, event: &SettingsEvent, window, cx| match event {
            SettingsEvent::TextScale(percent) => this.set_text_scale(*percent, window, cx),
            SettingsEvent::Corners(corners) => {
                this.prefs.corners = corners.key().to_string();
                this.restyle(window, cx);
            }
            SettingsEvent::Style(style) => {
                this.prefs.style = style.key().to_string();
                this.restyle(window, cx);
            }
            SettingsEvent::Font(font) => {
                this.prefs.font = font.as_ref().map(|f| f.to_string());
                this.restyle(window, cx);
            }
            SettingsEvent::MonoFont(font) => {
                this.prefs.mono_font = font.as_ref().map(|f| f.to_string());
                this.restyle(window, cx);
            }
            SettingsEvent::ClearHistory => this.ask_to_clear(window, cx),
        })
        .detach();
        // The System style follows the system's light or dark setting live.
        cx.observe_window_appearance(window, |_, window, cx| {
            if Appearance::current(cx).style == ThemeStyle::System {
                Appearance::refresh(cx);
                window.refresh();
            }
        })
        .detach();
        cx.observe_in(&doro, window, |this, _, window, cx| {
            this.sync_title(window, cx);
            cx.notify();
        })
        .detach();

        let mut shell = Self {
            view: handoff.view(),
            prefs,
            persist,
            doro,
            settings,
            confirm_clear: None,
            title: String::new(),
            handoff,
            focus,
        };
        shell.sync_title(window, cx);
        shell
    }

    pub fn navigate(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        self.handoff.set_view(view);
        cx.notify();
    }

    /// Show the countdown in the window title.
    fn sync_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let doro = self.doro.read(cx);
        let left = doro::format_clock(doro.timer.remaining_ms(&doro.settings, doro.now));
        let title = match doro.timer.status {
            Status::Running { .. } => format!("{left} · {} — {}", doro.timer.phase.title(), doro::APP_NAME),
            Status::Paused { .. } => format!("{left} (paused) — {}", doro::APP_NAME),
            Status::Idle => doro::APP_NAME.to_string(),
        };
        if title != self.title {
            window.set_window_title(&title);
            self.title = title;
        }
    }

    fn save(&self) {
        if self.persist {
            self.prefs.save();
        }
    }

    /// Re-theme from the preferences and save them.
    fn restyle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.set_global(Corners::from_key(&self.prefs.corners));
        super::appearance_from(&self.prefs).apply(cx);
        // This window is mid-update, so the palette cannot reach it itself.
        window.set_background_appearance(super::window_background(cx));
        self.save();
        cx.notify();
    }

    /// Resize all text by scaling the window's rem, as a browser zoom would.
    fn set_text_scale(&mut self, percent: u16, window: &mut Window, cx: &mut Context<Self>) {
        let percent = clamp_text_scale(percent);
        self.prefs.text_scale = percent;
        super::text_scale::set_text_scale(percent, window, cx);
        self.save();
        self.settings.update(cx, |s, cx| s.show_scale(percent, window, cx));
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.prefs.sidebar_collapsed = !self.prefs.sidebar_collapsed;
        self.save();
        cx.notify();
    }

    fn ask_to_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = cx.new(|cx| {
            ConfirmDialog::new(
                "Clear all history?",
                "This permanently deletes every recorded session. Reports will start from zero.",
                "Clear history",
                window,
                cx,
            )
        });
        let sub = cx.subscribe_in(&dialog, window, |this, _, event: &ConfirmEvent, window, cx| {
            if *event == ConfirmEvent::Confirm {
                this.doro.update(cx, |doro, cx| doro.clear_history(cx));
            }
            this.confirm_clear = None;
            this.focus.focus(window, cx);
            cx.notify();
        });
        self.confirm_clear = Some((dialog, sub));
        cx.notify();
    }
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.palette().clone();
        let size = window.viewport_size();
        self.handoff.set_size(f32::from(size.width), f32::from(size.height));
        let rem = f32::from(window.rem_size());
        let width = f32::from(size.width) / rem;
        let collapsed = self.prefs.sidebar_collapsed || width < AUTO_COLLAPSE;
        let content_width = width - if collapsed { sidebar::NARROW } else { sidebar::WIDE };

        let content = match self.view {
            View::Timer => timer_page(self, content_width * rem, cx).into_any_element(),
            View::Reports => reports_page(self, content_width, cx).into_any_element(),
            View::Settings => self.settings.clone().into_any_element(),
        };
        div()
            .key_context(SHELL_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &GoTimer, _, cx| this.navigate(View::Timer, cx)))
            .on_action(cx.listener(|this, _: &GoReports, _, cx| this.navigate(View::Reports, cx)))
            .on_action(cx.listener(|this, _: &GoSettings, _, cx| this.navigate(View::Settings, cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &ZoomIn, window, cx| {
                this.set_text_scale(step_text_scale(this.prefs.text_scale, 1), window, cx)
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, window, cx| {
                this.set_text_scale(step_text_scale(this.prefs.text_scale, -1), window, cx)
            }))
            .on_action(cx.listener(|this, _: &ZoomReset, window, cx| {
                this.set_text_scale(DEFAULT_TEXT_SCALE, window, cx)
            }))
            .size_full()
            .relative()
            .flex()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(t.font.clone())
            .text_size(rems(0.875))
            .child(sidebar(self.view, collapsed, cx))
            .child(div().flex_1().min_w_0().h_full().child(content))
            .children(self.confirm_clear.as_ref().map(|(dialog, _)| dialog.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::component::Theme as ComponentTheme;
    use gpui_kit::{TestAppContext, VisualTestContext, px, size};

    fn setup(prefs: Prefs, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            // Bundled fonts only: the user's font folder is no business of tests.
            kit::fonts::load_bundled(cx);
            Appearance::default().apply(cx);
            bind_keys(cx);
        });
        let (shell, cx) = cx.add_window_view(|window, cx| {
            let doro = cx.new(|_| Doro::detached());
            Shell::new(doro, prefs, false, Handoff::default(), window, cx)
        });
        cx.simulate_resize(size(px(1100.), px(800.)));
        (shell, cx)
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }

    fn width_of(selector: &'static str, cx: &mut VisualTestContext) -> f32 {
        draw(cx);
        f32::from(cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn")).size.width)
    }

    #[gpui_kit::test]
    fn shortcuts_switch_pages(cx: &mut TestAppContext) {
        let (shell, cx) = setup(Prefs::default(), cx);
        for (keys, expected) in [("ctrl-r", View::Reports), ("ctrl-s", View::Settings), ("ctrl-t", View::Timer)] {
            cx.simulate_keystrokes(keys);
            cx.update(|_, cx| assert_eq!(shell.read(cx).view, expected, "after {keys}"));
        }
    }

    #[gpui_kit::test]
    fn every_page_renders_in_every_style(cx: &mut TestAppContext) {
        let (shell, cx) = setup(Prefs::default(), cx);
        for style in ThemeStyle::ALL {
            cx.update(|window, cx| {
                shell.update(cx, |s, cx| {
                    s.prefs.style = style.key().into();
                    s.restyle(window, cx);
                })
            });
            for view in View::ALL {
                cx.update(|_, cx| shell.update(cx, |s, cx| s.navigate(view, cx)));
                draw(cx);
            }
        }
    }

    #[gpui_kit::test]
    fn choosing_a_style_in_settings_restyles_and_is_remembered(cx: &mut TestAppContext) {
        let (shell, cx) = setup(Prefs::default(), cx);
        let settings = cx.update(|_, cx| shell.read(cx).settings.clone());
        cx.update(|window, cx| settings.update(cx, |s, cx| s.choose_style(ThemeStyle::Neubrutalism, window, cx)));
        cx.update(|_, cx| {
            assert_eq!(shell.read(cx).prefs.style, "neubrutalism");
            assert!(cx.palette().bold_borders());
            assert_eq!(ComponentTheme::global(cx).font_family.as_ref(), "Space Mono");
        });
    }

    #[gpui_kit::test]
    fn saved_looks_are_applied_on_startup(cx: &mut TestAppContext) {
        let prefs = Prefs {
            style: "terminal".into(),
            font: Some("Kalam".into()),
            corners: "rounded".into(),
            text_scale: 150,
            ..Prefs::default()
        };
        let (_shell, cx) = setup(prefs, cx);
        cx.update(|window, cx| {
            assert!(cx.palette().dark);
            assert_eq!(cx.palette().font.as_ref(), "Kalam", "the chosen font wins over the style's");
            assert!(ComponentTheme::global(cx).radius > px(0.), "corners override the style's square ones");
            assert_eq!(f32::from(window.rem_size()), 24.);
        });
    }

    #[gpui_kit::test]
    fn zoom_shortcuts_resize_and_update_the_dropdown(cx: &mut TestAppContext) {
        let (shell, cx) = setup(Prefs::default(), cx);
        let before = width_of("sidebar", cx);
        cx.simulate_keystrokes("ctrl-=");
        assert!(width_of("sidebar", cx) > before * 1.1);
        cx.update(|_, cx| {
            assert_eq!(shell.read(cx).prefs.text_scale, 125);
            assert_eq!(shell.read(cx).settings.read(cx).shown(), 125);
        });
        cx.simulate_keystrokes("ctrl-0");
        assert!((width_of("sidebar", cx) - before).abs() < 0.5);
    }

    #[gpui_kit::test]
    fn the_sidebar_collapses_by_choice_and_in_narrow_windows(cx: &mut TestAppContext) {
        let (_shell, cx) = setup(Prefs::default(), cx);
        let wide = width_of("sidebar", cx);
        cx.simulate_keystrokes("ctrl-b");
        let narrow = width_of("sidebar", cx);
        assert!(narrow < wide / 2.);
        cx.simulate_keystrokes("ctrl-b");
        assert_eq!(width_of("sidebar", cx), wide);
        cx.simulate_resize(size(px(420.), px(560.)));
        assert_eq!(width_of("sidebar", cx), narrow);
        assert!(width_of("ring", cx) <= 420. - narrow, "the ring fits the smallest window");
    }

    #[gpui_kit::test]
    fn clearing_history_asks_first_and_escape_backs_out(cx: &mut TestAppContext) {
        let (shell, cx) = setup(Prefs::default(), cx);
        cx.update(|window, cx| {
            shell.update(cx, |s, cx| {
                s.doro.update(cx, |d, _| d.report.total_sessions = 3);
                s.ask_to_clear(window, cx);
            })
        });
        let total = |cx: &mut VisualTestContext| cx.update(|_, cx| shell.read(cx).doro.read(cx).report.total_sessions);
        draw(cx);
        cx.simulate_keystrokes("escape");
        cx.update(|_, cx| assert!(shell.read(cx).confirm_clear.is_none(), "escape closes the dialog"));
        assert_eq!(total(cx), 3);

        cx.update(|window, cx| shell.update(cx, |s, cx| s.ask_to_clear(window, cx)));
        let dialog = cx.update(|_, cx| shell.read(cx).confirm_clear.as_ref().unwrap().0.clone());
        cx.update(|_, cx| dialog.update(cx, |_, cx| cx.emit(ConfirmEvent::Confirm)));
        assert_eq!(total(cx), 0);
    }
}
