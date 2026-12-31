//! The big stopwatch ring on the timer page, drawn in the theme style.
use super::kit::Palette;
use doro::engine::Phase;
use gpui_kit::{
    BorderStyle, Bounds, FillOptions, FontWeight, Hsla, IntoElement, PathBuilder, PathStyle, Pixels, Point, Window, canvas, div, point,
    prelude::*, px, quad, relative, size, transparent_black, white,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub struct Ring {
    pub phase: Phase,
    /// Elapsed fraction of the phase.
    pub progress: f32,
    pub time: String,
    pub caption: String,
    pub round: u32,
    pub rounds: u32,
}

/// Faint stars inside the dial: x, y (fractions of the dial) and size.
const STARS: [(f32, f32, f32); 12] = [
    (0.12, 0.30, 1.0), (0.78, 0.22, 1.4), (0.66, 0.74, 1.0), (0.25, 0.70, 1.6),
    (0.45, 0.15, 0.9), (0.86, 0.55, 1.1), (0.15, 0.52, 0.8), (0.55, 0.86, 1.2),
    (0.70, 0.40, 0.8), (0.30, 0.85, 0.9), (0.82, 0.78, 0.7), (0.20, 0.18, 1.1),
];

fn on_circle(center: Point<Pixels>, radius: f32, angle: f32) -> Point<Pixels> {
    point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
}

fn disc(window: &mut Window, center: Point<Pixels>, radius: f32, color: Hsla) {
    ring_band(window, center, radius, color, 0., transparent_black());
}

/// A circle of outer `radius` with an inset border `width` thick.
fn ring_band(window: &mut Window, center: Point<Pixels>, radius: f32, fill: Hsla, width: f32, color: Hsla) {
    let bounds = Bounds::new(
        point(center.x - px(radius), center.y - px(radius)),
        size(px(radius * 2.), px(radius * 2.)),
    );
    window.paint_quad(quad(bounds, px(radius), fill, px(width), color, BorderStyle::Solid));
}

fn stroke_arc(window: &mut Window, center: Point<Pixels>, radius: f32, from: f32, to: f32, width: f32, color: Hsla) {
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(on_circle(center, radius, from));
    // Quarter turns at most, so every piece is a well-defined minor arc.
    let pieces = ((to - from) / FRAC_PI_2).ceil().max(1.) as usize;
    for i in 1..=pieces {
        let angle = from + (to - from) * i as f32 / pieces as f32;
        path.arc_to(point(px(radius), px(radius)), px(0.), false, true, on_circle(center, radius, angle));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// A see-through band with round ends, as one shape so nothing overlaps.
fn glow_arc(window: &mut Window, center: Point<Pixels>, radius: f32, from: f32, to: f32, width: f32, color: Hsla) {
    let (outer, inner, cap) = (radius + width / 2., radius - width / 2., width / 2.);
    let pieces = ((to - from) / FRAC_PI_2).ceil().max(1.) as usize;
    let angle = |i: usize| from + (to - from) * i as f32 / pieces as f32;
    let mut path = PathBuilder::fill().with_style(PathStyle::Fill(FillOptions::non_zero()));
    path.move_to(on_circle(center, outer, from));
    let mut arc = |r: f32, sweep: bool, end: Point<Pixels>| path.arc_to(point(px(r), px(r)), px(0.), false, sweep, end);
    for i in 1..=pieces {
        arc(outer, true, on_circle(center, outer, angle(i)));
    }
    arc(cap, true, on_circle(center, inner, to));
    for i in (0..pieces).rev() {
        arc(inner, false, on_circle(center, inner, angle(i)));
    }
    arc(cap, true, on_circle(center, outer, from));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn paint(bounds: Bounds<Pixels>, phase: Phase, progress: f32, t: &Palette, window: &mut Window) {
    let side = f32::from(bounds.size.width.min(bounds.size.height));
    let c = bounds.center();
    let accent = t.ring(phase, progress);
    let width = side * 0.055;
    let r = side / 2. - width * 1.7;
    // Bold-bordered styles ink the band's edges and skip the glow.
    let ink = if t.bold_borders() { f32::from(t.border_width) } else { 0. };

    for (x, y, s) in STARS {
        let p = point(c.x + px((x * 2. - 1.) * r), c.y + px((y * 2. - 1.) * r));
        let (dx, dy) = (f32::from(p.x - c.x), f32::from(p.y - c.y));
        if dx.hypot(dy) < r * 0.85 {
            disc(window, p, s * side / 300., t.foreground.opacity(0.18));
        }
    }

    // Minute ticks like a stopwatch bezel.
    for (major, tick_width, reach, alpha) in [(false, 1., 1.35, 0.2), (true, 2., 1.6, 0.4)] {
        let mut path = PathBuilder::stroke(px(tick_width));
        for i in (0..60).filter(|i| (i % 5 == 0) == major) {
            let angle = i as f32 / 60. * TAU - FRAC_PI_2;
            path.move_to(on_circle(c, r + width * 0.95, angle));
            path.line_to(on_circle(c, r + width * reach, angle));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, t.foreground.opacity(alpha));
        }
    }

    let outer = r + width / 2.;
    ring_band(window, c, outer, transparent_black(), width, t.foreground.opacity(0.08));

    // The remaining arc counts down clockwise to 12 o'clock.
    let start = -FRAC_PI_2 + TAU * progress;
    let end = -FRAC_PI_2 + TAU;
    let lit = progress < 0.9995;
    if lit {
        if ink == 0. {
            glow_arc(window, c, r, start, end, width * 2.2, accent.opacity(0.12));
        }
        stroke_arc(window, c, r, start, end, width, accent);
        if ink == 0. {
            disc(window, on_circle(c, r, end), width / 2., accent);
        }
    }
    if ink > 0. {
        ring_band(window, c, outer + ink, transparent_black(), ink, t.card_border);
        ring_band(window, c, outer - width, transparent_black(), ink, t.card_border);
    }
    if lit {
        // The "planet" orbiting at the leading edge.
        let planet = on_circle(c, r, start);
        ring_band(window, planet, width * 0.95 + ink, accent, ink, t.card_border);
        disc(window, planet, width * 0.42, if ink > 0. { t.card_border } else { white().opacity(0.9) });
    }
}

/// The countdown with every digit in a cell of the same width, so it does
/// not jitter in fonts whose digits differ in width.
fn clock(time: &str, em: f32) -> impl IntoElement {
    div().flex().text_size(px(em)).line_height(relative(1.1)).font_weight(FontWeight::SEMIBOLD).children(
        time.chars().map(|ch| {
            let cell = if ch.is_ascii_digit() { 0.66 } else { 0.34 };
            div().w(px(em * cell)).flex().justify_center().child(ch.to_string())
        }),
    )
}

impl Ring {
    /// The ring in a square `side` pixels wide.
    pub fn render(self, side: f32, t: &Palette) -> impl IntoElement + use<> {
        let Ring { phase, progress, time, caption, round, rounds } = self;
        let em = side * if time.len() > 5 { 0.145 } else { 0.19 };
        let dots = (1..=rounds.clamp(1, 12)).map(|i| {
            let current = i == round && phase == Phase::Focus;
            let done = i < round || (i == round && phase.is_break());
            let d = side * if current { 0.032 } else { 0.024 };
            div().size(px(d)).rounded_full().bg(if done || current {
                t.phase(Phase::Focus)
            } else {
                t.foreground.opacity(0.2)
            })
        });
        let palette = t.clone();
        div()
            .debug_selector(|| "ring".into())
            .relative()
            .flex_shrink_0()
            .size(px(side))
            .child(
                canvas(|_, _, _| (), move |bounds, _, window, _| paint(bounds, phase, progress, &palette, window))
                    .absolute()
                    .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(side * 0.03))
                    .child(clock(&time, em))
                    .child(
                        div()
                            .text_size(px(side * 0.045))
                            .line_height(relative(1.2))
                            .text_color(t.secondary)
                            .child(caption.to_uppercase()),
                    )
                    .child(
                        div().h(px(side * 0.04)).flex().items_center().gap(px(side * 0.026)).children(dots),
                    ),
            )
    }
}
