//! The reports page: totals, charts, personal bests and recent sessions.
use super::charts::{Bars, Heatmap};
use super::kit::{ActivePalette as _, IconName, icon, panel, separator};
use super::shell::Shell;
use super::widgets::{dim, page, page_header};
use chrono::Local;
use doro::engine::Phase;
use doro::format_minutes;
use doro::history::HEATMAP_WEEKS;
use gpui_kit::{App, Context, Div, FontWeight, IntoElement, div, prelude::*, rems};

fn pct_change(now: i64, before: i64) -> String {
    if before == 0 {
        if now == 0 { "No focus yet this week".into() } else { "First active week, great start".into() }
    } else {
        let p = (now - before) as f64 / before as f64 * 100.0;
        format!("{}{:.0}% vs previous 7 days", if p >= 0.0 { "+" } else { "" }, p)
    }
}

fn days(n: u32) -> String {
    format!("{n} {}", if n == 1 { "day" } else { "days" })
}

fn stat(label: &'static str, value: String, detail: String, name: IconName, cx: &App) -> Div {
    let t = cx.palette();
    panel("", cx)
        .flex_1()
        .p(rems(1.25))
        .gap(rems(0.375))
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.5))
                .child(icon(name).size(rems(1.)).text_color(if t.bold_borders() { t.foreground } else { t.accent }))
                .child(dim(label, cx).font_weight(FontWeight::MEDIUM)),
        )
        .child(
            div()
                .whitespace_nowrap()
                .text_size(rems(1.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.bright)
                .child(value),
        )
        .child(dim(detail, cx).text_size(rems(0.75)))
}

fn chart_card(title: &'static str, subtitle: String, body: impl IntoElement, cx: &App) -> Div {
    panel("", cx)
        .child(
            div()
                .child(
                    div()
                        .text_size(rems(1.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.palette().bright)
                        .child(title),
                )
                .child(dim(subtitle, cx).text_size(rems(0.8125))),
        )
        .child(body)
}

/// Two cards side by side, or stacked when the page is narrow.
fn pair(a: Div, b: Div, stacked: bool) -> Div {
    if stacked {
        div().flex().flex_col().flex_shrink_0().gap(rems(1.)).child(a).child(b)
    } else {
        div().flex().flex_shrink_0().gap(rems(1.)).child(a.flex_1()).child(b.flex_1())
    }
}

fn kv(key: &'static str, value: String, cx: &App) -> Div {
    div()
        .flex()
        .flex_wrap()
        .justify_between()
        .gap_x(rems(1.))
        .child(dim(key, cx))
        .child(div().child(value))
}

/// `width` is the room for the page in rems.
pub fn reports_page(shell: &Shell, width: f32, cx: &mut Context<Shell>) -> impl IntoElement + use<> {
    let t = cx.palette().clone();
    let doro = shell.doro.read(cx);
    let (s, r) = (&doro.settings, &doro.report);
    let goal = r.goal.max(1);
    let today = Local::now().date_naive();
    let stacked = width < 46.;
    // Page padding, the gap between a pair, and each card's own padding.
    let card_width = if stacked { width - 4. } else { (width - 5.) / 2. } - 3.;

    let stats = [
        stat(
            "Today",
            format!("{} / {goal}", r.today_sessions),
            format!("{} focus · {} break", format_minutes(r.today_minutes), format_minutes(r.today_break_minutes)),
            IconName::Clock,
            cx,
        ),
        stat("Streak", days(r.streak), format!("Best: {}", days(r.best_streak)), IconName::Flame, cx),
        stat(
            "This week",
            format_minutes(r.week_minutes),
            pct_change(r.week_minutes, r.prev_week_minutes),
            IconName::CalendarDays,
            cx,
        ),
        stat(
            "All time",
            format!("{} sessions", r.total_sessions),
            format!("{} over {}", format_minutes(r.total_minutes), days(r.active_days)),
            IconName::Trophy,
            cx,
        ),
    ];
    let per_row = if width >= 62. { 4 } else if width >= 30. { 2 } else { 1 };
    let mut rows: Vec<Div> = (0..4 / per_row).map(|_| div().flex().gap(rems(1.))).collect();
    for (i, stat) in stats.into_iter().enumerate() {
        let row = std::mem::replace(&mut rows[i / per_row], div());
        rows[i / per_row] = row.child(stat);
    }
    let stats = div().flex().flex_col().flex_shrink_0().gap(rems(1.)).children(rows);

    let week = Bars {
        id: "week",
        values: r.week.iter().map(|d| d.minutes).collect(),
        labels: r
            .week
            .iter()
            .map(|d| if d.date == today { "Today".into() } else { d.date.format("%a").to_string() })
            .collect(),
        names: r.week.iter().map(|d| d.date.format("%a %d %b").to_string()).collect(),
        highlight: Some(6),
        reference: Some(i64::from(s.daily_goal * s.focus_minutes)),
        show_values: true,
        label_every: 1,
        height: 9.5,
    };
    let week_card = chart_card(
        "Last 7 days",
        format!(
            "{} focused · dashed line is your daily goal ({} sessions)",
            format_minutes(r.week_minutes),
            s.daily_goal
        ),
        week.render(cx),
        cx,
    )
    .flex_shrink_0();

    let active = r.heatmap.iter().filter(|d| d.minutes > 0).count();
    let heatmap = Heatmap {
        days: r.heatmap.iter().map(|d| (d.date, d.minutes)).collect(),
        cell: Heatmap::cell_for(card_width, HEATMAP_WEEKS as usize),
    };
    let heat_card = chart_card(
        "Activity",
        format!("{active} active days in the last {HEATMAP_WEEKS} weeks"),
        heatmap.render(cx),
        cx,
    );

    let hours = Bars {
        id: "hours",
        values: r.hours.to_vec(),
        labels: (0..24).map(|h| format!("{h:02}")).collect(),
        names: (0..24).map(|h| format!("{h:02}:00")).collect(),
        highlight: r.peak_hour(),
        reference: None,
        show_values: false,
        label_every: 3,
        height: 6.,
    };
    let hours_card = chart_card(
        "Focus by hour",
        match r.peak_hour() {
            Some(h) => format!("You focus best around {h:02}:00"),
            None => "Complete a session to find your rhythm".into(),
        },
        hours.render(cx),
        cx,
    );

    let highlights = chart_card(
        "Highlights",
        "Personal bests".into(),
        div()
            .flex()
            .flex_col()
            .gap(rems(0.625))
            .child(kv(
                "Best day",
                r.best_day
                    .as_ref()
                    .map(|d| format!("{} · {}", d.date.format("%a %d %b %Y"), format_minutes(d.minutes)))
                    .unwrap_or_else(|| "—".into()),
                cx,
            ))
            .child(separator(cx))
            .child(kv("Average per active day", format_minutes(r.avg_daily_minutes()), cx))
            .child(separator(cx))
            .child(kv("Longest streak", days(r.best_streak), cx))
            .child(separator(cx))
            .child(kv("Total focus", format_minutes(r.total_minutes), cx)),
        cx,
    );

    let mut recent = div().flex().flex_col().gap(rems(0.5));
    if r.recent.is_empty() {
        recent = recent.child(dim("No sessions yet. Start your first focus round!", cx));
    }
    for (i, session) in r.recent.iter().enumerate() {
        let start = session.local_start();
        let day = if start.date_naive() == today { "Today".into() } else { start.format("%a %d %b").to_string() };
        let focus = session.phase == Phase::Focus;
        let name = if focus && !session.label.is_empty() { session.label.clone() } else { session.phase.title().into() };
        if i > 0 {
            recent = recent.child(separator(cx));
        }
        recent = recent.child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.625))
                .child(
                    icon(if focus { IconName::Timer } else { IconName::Coffee })
                        .size(rems(1.))
                        .text_color(t.phase(session.phase)),
                )
                .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().child(name))
                .child(dim(format!("{day} · {}", start.format("%H:%M")), cx).flex_shrink_0().text_size(rems(0.8125)))
                .child(
                    div().w(rems(3.5)).flex_shrink_0().flex().justify_end().child(format_minutes(session.minutes())),
                ),
        );
    }
    let recent_card = chart_card("Recent sessions", "Your latest completed rounds".into(), recent, cx);

    page("reports")
        .child(page_header("Reports", cx))
        .child(stats)
        .child(week_card)
        .child(pair(heat_card, hours_card, stacked))
        .child(pair(highlights, recent_card, stacked))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn week_change_reads_naturally() {
        assert_eq!(pct_change(0, 0), "No focus yet this week");
        assert_eq!(pct_change(150, 100), "+50% vs previous 7 days");
        assert_eq!(pct_change(50, 100), "-50% vs previous 7 days");
    }
}
