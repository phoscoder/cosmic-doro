//! The report charts, built from plain elements so they take the theme
//! style's colours, corners and borders.
use super::kit::ActivePalette as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{App, Div, SharedString, div, prelude::*, px, relative, rems};

/// Vertical bars with labels underneath, for the week and the hours.
pub struct Bars {
    pub id: &'static str,
    pub values: Vec<i64>,
    pub labels: Vec<String>,
    /// What to call each bar in its tooltip.
    pub names: Vec<String>,
    pub highlight: Option<usize>,
    /// A dashed line across the chart, such as the daily goal.
    pub reference: Option<i64>,
    pub show_values: bool,
    /// Draw only every n-th label.
    pub label_every: usize,
    /// Height of the bars' area in rems.
    pub height: f32,
}

impl Bars {
    pub fn render(self, cx: &App) -> Div {
        let t = cx.palette().clone();
        let (radius, _) = t.corner_radius(cx);
        let radius = radius.min(px(6.));
        let max = self.values.iter().copied().chain(self.reference).max().unwrap_or(0).max(1) as f32;
        let height = self.height;
        // Room above the tallest bar for its value.
        let top = if self.show_values { 1.25 } else { 0.25 };
        let outline = if t.bold_borders() { px(1.) } else { px(0.) };

        let columns = self.values.iter().enumerate().map(|(i, &value)| {
            let part = value as f32 / max;
            let color = if self.highlight == Some(i) { t.accent } else { t.accent.opacity(0.45) };
            let tip: SharedString = format!("{}: {}", self.names[i], doro::format_minutes(value)).into();
            div()
                .id((self.id, i))
                .group("bar")
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .justify_center()
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .child(
                    div()
                        .relative()
                        .h_full()
                        .w(relative(0.62))
                        .max_w(px(44.))
                        // An empty slot keeps the rhythm of the chart readable.
                        .child(div().absolute().bottom_0().w_full().h(rems(height)).rounded(radius).bg(t.foreground.opacity(0.04)))
                        .when(value > 0, |bar| {
                            bar.child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .w_full()
                                    .h(rems(height * part))
                                    .min_h(px(3.))
                                    .rounded(radius)
                                    .border(outline)
                                    .border_color(t.card_border)
                                    .bg(color)
                                    .group_hover("bar", |s| s.bg(t.accent)),
                            )
                        })
                        .when(value > 0 && self.show_values, |bar| {
                            bar.child(
                                div()
                                    .absolute()
                                    .bottom(rems(height * part + 0.125))
                                    .left(rems(-1.))
                                    .right(rems(-1.))
                                    .flex()
                                    .justify_center()
                                    .whitespace_nowrap()
                                    .text_size(rems(0.6875))
                                    .line_height(rems(1.))
                                    .text_color(t.secondary)
                                    .child(doro::format_minutes(value)),
                            )
                        }),
                )
        });

        let labels = self.labels.iter().enumerate().map(|(i, label)| {
            let color = if self.highlight == Some(i) { t.foreground } else { t.secondary };
            // Labels may be wider than their bar: centre them over it.
            div().flex_1().min_w_0().relative().h_full().when(i % self.label_every.max(1) == 0, |cell| {
                cell.child(
                    div()
                        .absolute()
                        .left(rems(-1.))
                        .right(rems(-1.))
                        .flex()
                        .justify_center()
                        .whitespace_nowrap()
                        .text_color(color)
                        .child(label.clone()),
                )
            })
        });

        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(rems(0.375))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(rems(height + top))
                    .border_b_1()
                    .border_color(t.divider())
                    .child(div().size_full().flex().children(columns))
                    .children(self.reference.filter(|r| *r > 0).map(|r| {
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom(rems(height * r as f32 / max))
                            .border_t_1()
                            .border_dashed()
                            .border_color(t.success)
                    })),
            )
            .child(div().flex().w_full().h(rems(1.125)).text_size(rems(0.6875)).children(labels))
    }
}

/// GitHub-style activity grid: columns are weeks, rows are weekdays.
pub struct Heatmap {
    /// Consecutive days starting on a Monday, with minutes focused.
    pub days: Vec<(chrono::NaiveDate, i64)>,
    /// Side of a day's square in rems.
    pub cell: f32,
}

/// Space between the heatmap's squares and beside them for weekday names.
const HEAT_GAP: f32 = 0.1875;
const HEAT_NAMES: f32 = 2.;

impl Heatmap {
    /// The largest square that fits `weeks` columns in `width` rems.
    pub fn cell_for(width: f32, weeks: usize) -> f32 {
        ((width - HEAT_NAMES) / weeks.max(1) as f32 - HEAT_GAP).clamp(0.3, 1.)
    }

    pub fn render(self, cx: &App) -> Div {
        use chrono::Datelike as _;
        let t = cx.palette().clone();
        let (radius, _) = t.corner_radius(cx);
        let cell = self.cell;
        let radius = radius.min(px(4.));
        let max = self.days.iter().map(|d| d.1).max().unwrap_or(0).max(1) as f32;

        let names = div().w(rems(HEAT_NAMES)).flex_shrink_0().flex().flex_col().gap(rems(HEAT_GAP)).pt(rems(1.25)).children(
            ["Mon", "", "Wed", "", "Fri", "", ""].map(|name| div().h(rems(cell)).line_height(rems(cell)).child(name)),
        );

        // A month is named over its first week, unless the next name would
        // run into it.
        let months: Vec<u32> = self.days.chunks(7).map(|days| days[0].0.month()).collect();
        let weeks = self.days.chunks(7).enumerate().map(|(week, days)| {
            let starts = week == 0 || months[week - 1] != months[week];
            let room = months[week..].iter().take(3).all(|m| *m == months[week]);
            let label = (starts && room).then(|| days[0].0.format("%b").to_string());
            div()
                .flex()
                .flex_col()
                .gap(rems(HEAT_GAP))
                .w(rems(cell))
                // Month names are wider than a week; let them run over.
                .child(div().h(rems(1.25 - HEAT_GAP)).whitespace_nowrap().children(label))
                .children(days.iter().enumerate().map(|(i, &(date, minutes))| {
                    let focus = if minutes == 0 { "No focus".to_string() } else { doro::format_minutes(minutes) };
                    let tip: SharedString = format!("{}: {focus}", date.format("%a %d %b")).into();
                    let ring = t.foreground;
                    div()
                        .id(("day", week * 7 + i))
                        .size(rems(cell))
                        .rounded(radius)
                        .bg(if minutes == 0 {
                            t.foreground.opacity(0.07)
                        } else {
                            t.accent.opacity(0.3 + 0.7 * (minutes as f32 / max).sqrt())
                        })
                        .hover(move |s| s.border_1().border_color(ring))
                        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                }))
        });

        div()
            .flex()
            .text_size(rems(0.6875))
            .line_height(rems(1.))
            .text_color(t.secondary)
            .child(names)
            .child(div().flex().gap(rems(HEAT_GAP)).children(weeks))
    }
}
