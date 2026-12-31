//! The timer page.
use super::kit::{ActivePalette as _, ButtonVariant, IconName, button, icon, icon_button, panel, readable_on};
use super::ring::Ring;
use super::shell::Shell;
use super::widgets::{dim, page};
use doro::engine::{Command, Phase, Status};
use doro::{format_clock, format_minutes};
use gpui_kit::component::button::Button;
use gpui_kit::{App, Context, Div, FontWeight, IntoElement, div, prelude::*, px, relative, rems};

fn phase_chip(phase: Phase, current: Phase, cx: &App) -> Div {
    let t = cx.palette();
    let (radius, _) = t.corner_radius(cx);
    let color = t.phase(phase);
    let chip = div().px(rems(0.75)).py(rems(0.25)).rounded(radius).border_1().text_size(rems(0.8125)).child(phase.title());
    if phase == current {
        let edge = if t.bold_borders() { t.card_border } else { color };
        chip.bg(color).border_color(edge).text_color(readable_on(color)).font_weight(FontWeight::MEDIUM)
    } else {
        chip.border_color(gpui_kit::transparent_black()).text_color(t.secondary)
    }
}

/// An accent fill over a muted track.
fn meter(fraction: f32, cx: &App) -> Div {
    let t = cx.palette();
    let (radius, _) = t.corner_radius(cx);
    let radius = radius.min(px(4.));
    div()
        .w_full()
        .h(rems(0.5))
        .rounded(radius)
        .bg(t.foreground.opacity(0.08))
        .child(div().h_full().w(relative(fraction.clamp(0., 1.))).rounded(radius).bg(t.accent))
}

/// `width` is the room for the page in pixels.
pub fn timer_page(shell: &Shell, width: f32, cx: &mut Context<Shell>) -> impl IntoElement + use<> {
    let t = cx.palette().clone();
    let doro = shell.doro.read(cx);
    let (s, timer, r) = (&doro.settings, &doro.timer, &doro.report);
    let remaining = timer.remaining_ms(s, doro.now);
    let ring = Ring {
        phase: timer.phase,
        progress: timer.progress(s, doro.now),
        time: format_clock(remaining),
        caption: match timer.phase {
            Phase::Focus => format!("Focus · round {}/{}", timer.round, s.rounds.max(1)),
            p => format!("{} · {} min", p.title(), p.minutes(s)),
        },
        round: timer.round,
        rounds: s.rounds,
    }
    .render((width - 72.).clamp(220., 380.), &t);

    let (play_icon, play_text) = match timer.status {
        Status::Running { .. } => (IconName::Pause, "Pause"),
        Status::Paused { .. } => (IconName::Play, "Resume"),
        Status::Idle => (IconName::Play, "Start"),
    };
    let goal = s.daily_goal.max(1);
    let today = panel("", cx)
        .w_full()
        .max_w(rems(35.))
        .gap(rems(0.75))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_x(rems(1.))
                .child(div().text_size(rems(1.)).font_weight(FontWeight::SEMIBOLD).text_color(t.bright).child("Today"))
                .child(dim(
                    format!(
                        "{} / {goal} sessions · {} focused · {} day streak",
                        r.today_sessions,
                        format_minutes(r.today_minutes),
                        r.streak
                    ),
                    cx,
                )
                .max_w_full()),
        )
        .child(meter(r.today_sessions as f32 / goal as f32, cx));

    let current = timer.phase;
    let chips = [Phase::Focus, Phase::ShortBreak, Phase::LongBreak].map(|p| phase_chip(p, current, cx));
    let on = |button: Button, command: Command, cx: &mut Context<Shell>| {
        button.on_click(cx.listener(move |shell, _, _, cx| {
            shell.doro.update(cx, |doro, cx| doro.command(command.clone(), cx));
        }))
    };
    let restart = icon_button("restart", IconName::RotateCcw, "Restart this phase", ButtonVariant::Outline, cx);
    let toggle = button("toggle", play_text, ButtonVariant::Primary, cx).icon(icon(play_icon)).w(rems(10.));
    let skip = icon_button("skip", IconName::SkipForward, "Skip to next phase", ButtonVariant::Outline, cx);
    let reset = button("reset", "Reset", ButtonVariant::Secondary, cx)
        .icon(icon(IconName::RefreshCw))
        .tooltip("Stop the timer and go back to focus, round 1");

    page("timer")
        .items_center()
        .gap(rems(1.25))
        .child(div().flex().flex_wrap().justify_center().gap(rems(0.5)).children(chips))
        .child(ring)
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.75))
                .child(on(restart, Command::Reset, cx))
                .child(on(toggle, Command::Toggle, cx))
                .child(on(skip, Command::Skip, cx)),
        )
        .child(on(reset, Command::ResetCycle, cx))
        .child(today)
}
