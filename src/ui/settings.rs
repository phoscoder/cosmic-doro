use super::Doro;
use super::kit::{
    ActivePalette as _, Appearance, ButtonVariant, ChoiceState, ChoiceStateExt as _, Corners, Disableable as _,
    FontChoiceState, IconName, ThemeStyle, button, font_choice, fonts, icon_button, panel, searchable_select, select,
    separator,
};
use super::widgets::{choice, choice_value, dim, logo, page, page_header};
use crate::prefs::TEXT_SCALES;
use doro::config::Settings;
use doro::notify::Tone;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, rems,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsEvent {
    TextScale(u16),
    Corners(Corners),
    Style(ThemeStyle),
    /// None goes back to the style's font.
    Font(Option<SharedString>),
    MonoFont(Option<SharedString>),
    ClearHistory,
}

pub struct SettingsScreen {
    doro: Entity<Doro>,
    scale: Entity<ChoiceState>,
    /// The size the dropdown currently shows, so showing a size chosen
    /// elsewhere (the keyboard) is not mistaken for a new choice.
    shown: u16,
    corners: Entity<ChoiceState>,
    style: Entity<ChoiceState>,
    font: Entity<FontChoiceState>,
    mono_font: Entity<FontChoiceState>,
    volume: Entity<SliderState>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<SettingsEvent> for SettingsScreen {}

/// The value standing for "the style's own font" in the font pickers.
const STYLE_FONT: &str = "";

fn font_items(families: &[String]) -> Vec<(String, String)> {
    std::iter::once((STYLE_FONT.to_string(), "Style default".to_string()))
        .chain(families.iter().map(|f| (f.clone(), f.clone())))
        .collect()
}

fn font_from_value(value: &str) -> Option<SharedString> {
    (value != STYLE_FONT).then(|| SharedString::from(value.to_string()))
}

impl SettingsScreen {
    pub fn new(
        doro: Entity<Doro>,
        text_scale: u16,
        corners: Corners,
        appearance: &Appearance,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let style_items = ThemeStyle::ALL.iter().map(|s| (s.key().to_string(), s.label().to_string())).collect();
        let style = choice(style_items, appearance.style.key(), window, cx);
        let mut shown_style = appearance.style;
        let mut subs = vec![cx.observe(&style, move |_, state, cx| {
            if let Some(chosen) = choice_value(&state, cx).map(|v| ThemeStyle::from_key(&v))
                && chosen != shown_style
            {
                shown_style = chosen;
                cx.emit(SettingsEvent::Style(chosen));
            }
        })];

        let families = fonts::families(cx);
        let mut font_picker = |current: &Option<SharedString>,
                               event: fn(Option<SharedString>) -> SettingsEvent,
                               window: &mut Window,
                               cx: &mut Context<Self>| {
            let state = font_choice(font_items(&families), current.as_deref().unwrap_or(STYLE_FONT), window, cx);
            let mut shown = current.clone();
            subs.push(cx.observe(&state, move |_, state, cx| {
                if let Some(chosen) = state.read(cx).selected_value().map(|v| font_from_value(v))
                    && chosen != shown
                {
                    shown = chosen.clone();
                    cx.emit(event(chosen));
                }
            }));
            state
        };
        let font = font_picker(&appearance.font, SettingsEvent::Font, window, cx);
        let mono_font = font_picker(&appearance.mono_font, SettingsEvent::MonoFont, window, cx);

        let scale_items = TEXT_SCALES.iter().map(|s| (s.to_string(), format!("{s}%"))).collect();
        let scale = choice(scale_items, &text_scale.to_string(), window, cx);
        subs.push(cx.observe(&scale, |this, state, cx| {
            if let Some(percent) = choice_value(&state, cx).and_then(|v| v.parse::<u16>().ok())
                && percent != this.shown
            {
                this.shown = percent;
                cx.emit(SettingsEvent::TextScale(percent));
            }
        }));

        let corner_items = Corners::ALL.iter().map(|c| (c.key().to_string(), c.label().to_string())).collect();
        let corners_choice = choice(corner_items, corners.key(), window, cx);
        let mut shown_corners = corners;
        subs.push(cx.observe(&corners_choice, move |_, state, cx| {
            if let Some(chosen) = choice_value(&state, cx).map(|v| Corners::from_key(&v))
                && chosen != shown_corners
            {
                shown_corners = chosen;
                cx.emit(SettingsEvent::Corners(chosen));
            }
        }));

        let initial = doro.read(cx).settings.sound_volume.min(100) as f32;
        let volume = cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(initial));
        subs.push(cx.subscribe(&volume, |this, _, event: &SliderEvent, cx| match event {
            SliderEvent::Change(value) => {
                let volume = value.end().round() as u32;
                this.set(move |s| s.sound_volume = volume, cx);
            }
            SliderEvent::Release(_) => {
                doro::notify::play(Tone::FocusEnd);
            }
        }));
        // Follow changes made elsewhere, such as hiding the tray from its menu.
        subs.push(cx.observe_in(&doro, window, |this, doro, window, cx| {
            let volume = doro.read(cx).settings.sound_volume.min(100) as f32;
            if this.volume.read(cx).value().end().round() != volume {
                this.volume.update(cx, |state, cx| state.set_value(volume, window, cx));
            }
            cx.notify();
        }));

        Self { doro, scale, shown: text_scale, corners: corners_choice, style, font, mono_font, volume, _subs: subs }
    }

    /// Reflect a size that was changed elsewhere (a keyboard shortcut).
    pub fn show_scale(&mut self, percent: u16, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown == percent {
            return;
        }
        self.shown = percent;
        let index = TEXT_SCALES.iter().position(|s| *s == percent);
        self.scale.update(cx, |state, cx| state.set_selected(index, window, cx));
        cx.notify();
    }

    fn set(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        self.doro.update(cx, |doro, cx| doro.set(change, cx));
    }

    #[cfg(test)]
    pub fn shown(&self) -> u16 {
        self.shown
    }

    #[cfg(test)]
    pub fn choose_style(&mut self, style: ThemeStyle, window: &mut Window, cx: &mut Context<Self>) {
        let index = ThemeStyle::ALL.iter().position(|s| *s == style);
        self.style.update(cx, |state, cx| state.set_selected(index, window, cx));
    }

    /// A number with buttons to step it, kept within `min..=max`.
    fn stepper(&self, row: Stepper, cx: &mut Context<Self>) -> Div {
        let Stepper { label, value, range: (min, max), unit, field } = row;
        let step = |id: &'static str, name, tip, to: u32, cx: &mut Context<Self>| {
            icon_button(SharedString::from(format!("{id}-{label}")), name, tip, ButtonVariant::Outline, cx)
                .disabled(!(min..=max).contains(&to) || to == value)
                .on_click(cx.listener(move |this, _, _, cx| this.set(|s| *field(s) = to, cx)))
        };
        let fewer = step("less", IconName::Minus, "Less", value.saturating_sub(1).clamp(min, max), cx);
        let more = step("more", IconName::Plus, "More", (value + 1).clamp(min, max), cx);
        let t = cx.palette();
        let control = div()
            .flex()
            .items_center()
            .gap(rems(0.5))
            .child(fewer)
            .child(
                div()
                    .min_w(rems(6.))
                    .flex()
                    .justify_center()
                    .whitespace_nowrap()
                    .text_color(t.foreground)
                    .child(format!("{value} {unit}")),
            )
            .child(more);
        setting(label, None, control, cx)
    }

    fn toggle(
        &self,
        label: &'static str,
        description: &'static str,
        on: bool,
        change: fn(&mut Self, bool, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Div {
        let switch = Switch::new(label)
            .checked(on)
            .accessibility_label(label)
            .on_change(cx.listener(move |this, on: &bool, _, cx| change(this, *on, cx)));
        setting(label, Some(description), switch, cx)
    }
}

struct Stepper {
    label: &'static str,
    value: u32,
    range: (u32, u32),
    unit: &'static str,
    field: fn(&mut Settings) -> &mut u32,
}

/// One setting: its name and description, with the control on the right or,
/// when there is no room, below.
fn setting(label: &'static str, description: Option<&str>, control: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(rems(1.))
        .gap_y(rems(0.5))
        .child(
            div()
                .flex_1()
                .min_w(rems(9.))
                .child(label)
                .children(description.map(|d| dim(d.to_string(), cx).text_size(rems(0.8125)))),
        )
        .child(div().flex_shrink_0().child(control))
}

/// A titled card with a hairline between its rows.
fn section(title: &'static str, rows: Vec<AnyElement>, cx: &App) -> Div {
    let mut card = panel(title, cx).flex_shrink_0();
    for (i, row) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(separator(cx));
        }
        card = card.child(row);
    }
    card
}

/// `path` with the home folder written as `~`.
fn home_relative(path: &std::path::Path) -> String {
    match std::env::var_os("HOME").and_then(|home| path.strip_prefix(home).ok().map(|p| p.display().to_string())) {
        Some(rest) => format!("~/{rest}"),
        None => path.display().to_string(),
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.doro.read(cx).settings.clone();
        let tray_autostart = self.doro.read(cx).tray_autostart;

        let font_hint = format!("Add .ttf or .otf files to {}", home_relative(&fonts::user_font_dir()));
        let style = div().w(rems(12.)).child(select("theme-style", &self.style, window, cx));
        let font = div().w(rems(12.)).child(searchable_select("font", &self.font, window, cx));
        let mono_font = div().w(rems(12.)).child(searchable_select("mono-font", &self.mono_font, window, cx));
        let scale = div().w(rems(7.)).child(select("text-scale", &self.scale, window, cx));
        let corners = div().w(rems(9.)).child(select("corners", &self.corners, window, cx));
        let appearance = section(
            "Appearance",
            vec![
                setting("Style", Some(Appearance::current(cx).style.description()), style, cx).into_any_element(),
                setting("Font", Some(&font_hint), font, cx).into_any_element(),
                setting("Monospace font", Some("Used for keyboard shortcuts"), mono_font, cx).into_any_element(),
                setting("Text size", Some("Ctrl + larger, Ctrl - smaller, Ctrl 0 reset"), scale, cx).into_any_element(),
                setting("Corners", Some("Style default keeps the style's own corners"), corners, cx).into_any_element(),
            ],
            cx,
        );

        let steppers = [
            Stepper { label: "Focus", value: s.focus_minutes, range: (1, 180), unit: "min", field: |s| &mut s.focus_minutes },
            Stepper {
                label: "Short break",
                value: s.short_break_minutes,
                range: (1, 60),
                unit: "min",
                field: |s| &mut s.short_break_minutes,
            },
            Stepper {
                label: "Long break",
                value: s.long_break_minutes,
                range: (1, 90),
                unit: "min",
                field: |s| &mut s.long_break_minutes,
            },
            Stepper {
                label: "Rounds before long break",
                value: s.rounds,
                range: (1, 12),
                unit: "rounds",
                field: |s| &mut s.rounds,
            },
            Stepper { label: "Daily goal", value: s.daily_goal, range: (1, 24), unit: "sessions", field: |s| &mut s.daily_goal },
        ];
        let timer_rows = steppers.into_iter().map(|row| self.stepper(row, cx).into_any_element()).collect();
        let timer = section("Timer", timer_rows, cx);

        let behavior_rows = vec![
            self.toggle(
                "Auto-start breaks",
                "Begin the break as soon as a focus round ends",
                s.auto_start_breaks,
                |this, on, cx| this.set(|s| s.auto_start_breaks = on, cx),
                cx,
            )
            .into_any_element(),
            self.toggle(
                "Auto-start focus",
                "Begin the next focus round as soon as a break ends",
                s.auto_start_focus,
                |this, on, cx| this.set(|s| s.auto_start_focus = on, cx),
                cx,
            )
            .into_any_element(),
        ];
        let behavior = section("Behavior", behavior_rows, cx);

        let volume = div()
            .flex()
            .items_center()
            .gap(rems(0.75))
            .child(div().w(rems(10.)).child(Slider::new(&self.volume)))
            .child(div().w(rems(2.75)).flex().justify_end().child(format!("{}%", s.sound_volume.min(100))));
        let tones = [
            ("Start", Tone::Start),
            ("Pause", Tone::Pause),
            ("Focus end", Tone::FocusEnd),
            ("Break end", Tone::BreakEnd),
        ]
        .map(|(label, tone)| {
            button(SharedString::from(format!("tone-{label}")), label, ButtonVariant::Outline, cx).on_click(move |_, _, _| {
                doro::notify::play(tone);
            })
        });
        let notification_rows = vec![
            self.toggle(
                "Desktop notifications",
                "Shown when a phase ends, and when you start or pause",
                s.notifications,
                |this, on, cx| this.set(|s| s.notifications = on, cx),
                cx,
            )
            .into_any_element(),
            self.toggle(
                "Sound",
                "A short cue when the timer starts, and a chime when a session or break ends",
                s.notification_sound,
                |this, on, cx| this.set(|s| s.notification_sound = on, cx),
                cx,
            )
            .into_any_element(),
            setting("Sound volume", None, volume, cx).into_any_element(),
            div()
                .flex()
                .flex_col()
                .gap(rems(0.5))
                .child("Preview tones")
                .child(div().flex().flex_wrap().gap(rems(0.5)).children(tones))
                .into_any_element(),
        ];
        let notifications = section("Notifications", notification_rows, cx);

        let panel_rows = vec![
            self.toggle(
                "Show remaining time in panel",
                "Otherwise only the progress ring is shown",
                s.applet_show_time,
                |this, on, cx| this.set(|s| s.applet_show_time = on, cx),
                cx,
            )
            .into_any_element(),
        ];
        let applet = section("Panel applet", panel_rows, cx);

        let tray_rows = vec![
            self.toggle(
                "Show tray icon",
                "Live progress ring in the status area; keeps the timer running after you close this window",
                s.tray_icon,
                |this, on, cx| this.set(|s| s.tray_icon = on, cx),
                cx,
            )
            .into_any_element(),
            self.toggle(
                "Start tray at login",
                "Have Cosmic Doro ready in the tray every time you log in",
                tray_autostart,
                |this, on, cx| this.doro.update(cx, |doro, cx| doro.set_tray_autostart(on, cx)),
                cx,
            )
            .into_any_element(),
        ];
        let tray = section("Tray icon", tray_rows, cx);

        let clear = button("clear-history", "Clear history", ButtonVariant::Danger, cx)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::ClearHistory)));
        let data = section("Data", vec![setting("Session history", None, clear, cx).into_any_element()], cx);

        let about = panel("About", cx)
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(rems(1.))
                    .child(logo(4.5))
                    .child(
                        div()
                            .child(div().text_size(rems(1.)).font_weight(FontWeight::BOLD).child(doro::APP_NAME))
                            .child(dim(format!("Version {}", env!("CARGO_PKG_VERSION")), cx)),
                    ),
            )
            .child(dim(
                "A cosmic pomodoro timer for the COSMIC desktop. Add the Cosmic Doro applet from \
                 Settings → Desktop → Panel → Applets to keep the timer in your panel.",
                cx,
            ));

        page("settings").child(page_header("Settings", cx)).child(
            div()
                .max_w(rems(40.))
                .flex()
                .flex_col()
                .gap(rems(1.))
                .child(appearance)
                .child(timer)
                .child(behavior)
                .child(notifications)
                .child(applet)
                .child(tray)
                .child(data)
                .child(about),
        )
    }
}
