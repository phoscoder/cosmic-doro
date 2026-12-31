use super::kit::{ActivePalette as _, ButtonVariant, IconName, button, icon, keycap};
use super::shell::Shell;
use super::widgets::logo;
use super::{ToggleSidebar, View};
use gpui_kit::{Context, Div, FontWeight, SharedString, div, prelude::*, rems};

/// Sidebar widths in rems.
pub const WIDE: f32 = 14.5;
pub const NARROW: f32 = 3.5;

fn item(
    id: impl Into<SharedString>,
    icon_name: IconName,
    label: &'static str,
    shortcut: &'static str,
    active: bool,
    collapsed: bool,
    cx: &mut Context<Shell>,
) -> gpui_kit::component::button::Button {
    let variant = if active { ButtonVariant::Secondary } else { ButtonVariant::Ghost };
    button(id.into(), "", variant, cx)
        .accessibility_label(label)
        .w_full()
        .justify_start()
        .child(icon(icon_name).size(rems(1.)))
        .when(collapsed, |b| b.tooltip(label))
        .when(!collapsed, |b| {
            // Wide fonts truncate the label; the shortcut always fits.
            b.child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().child(label))
                .child(keycap(shortcut, cx))
        })
}

pub fn sidebar(current: View, collapsed: bool, cx: &mut Context<Shell>) -> Div {
    let t = cx.palette().clone();
    let nav = View::ALL.map(|view| {
        item(view.key(), view.icon(), view.label(), view.shortcut(), current == view, collapsed, cx)
            .on_click(cx.listener(move |shell, _, _, cx| shell.navigate(view, cx)))
    });
    let toggle_icon = if collapsed { IconName::PanelLeftOpen } else { IconName::PanelLeftClose };
    let collapse = item("nav-collapse", toggle_icon, "Collapse", "Ctrl+B", false, collapsed, cx)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleSidebar), cx));

    div()
        .debug_selector(|| "sidebar".into())
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(rems(if collapsed { NARROW } else { WIDE }))
        .h_full()
        .gap(rems(0.125))
        .p(rems(0.5))
        .border_r_1()
        .border_color(t.divider())
        .bg(t.surface)
        .child(
            div()
                .flex()
                .items_center()
                .gap(rems(0.625))
                .py(rems(0.5))
                .when(collapsed, |row| row.justify_center())
                .child(logo(if collapsed { 2.25 } else { 2.75 }))
                .when(!collapsed, |row| {
                    row.child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(rems(0.9375))
                                    .font_weight(FontWeight::BOLD)
                                    .whitespace_nowrap()
                                    .child(doro::APP_NAME),
                            )
                            .child(div().text_color(t.secondary).whitespace_nowrap().child("Pomodoro timer")),
                    )
                }),
        )
        .children(nav)
        .child(div().flex_1())
        .child(collapse)
}
