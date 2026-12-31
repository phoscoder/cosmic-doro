//! Small building blocks shared by the pages.
use super::kit::{ActivePalette as _, ButtonVariant, ChoiceItem, ChoiceState, ChoiceStateExt as _, button};
use gpui_kit::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, FontWeight, Image, ImageFormat, IntoElement, MouseButton,
    Render, SharedString, Window, div, img, prelude::*, px, rems,
};
use std::sync::{Arc, LazyLock};

/// The scrolling column every page sits in.
pub fn page(id: &'static str) -> gpui_kit::Stateful<Div> {
    div().id(id).size_full().overflow_y_scroll().px(rems(2.)).py(rems(1.75)).flex().flex_col().gap(rems(1.))
}

pub fn page_header(title: &'static str, cx: &App) -> Div {
    div()
        .debug_selector(|| "page-title".into())
        .flex_shrink_0()
        .text_size(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(cx.palette().bright)
        .child(title)
}

pub fn dim(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_color(cx.palette().secondary).child(text.into())
}

/// The app logo, `size` rems wide.
pub fn logo(size: f32) -> impl IntoElement {
    static LOGO: LazyLock<Arc<Image>> =
        LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Svg, doro::LOGO_SVG.to_vec())));
    img(LOGO.clone()).size(rems(size)).flex_shrink_0()
}

/// A select over `(value, label)` pairs, starting on `default`.
pub fn choice<V: 'static>(
    items: Vec<(String, String)>,
    default: &str,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<ChoiceState> {
    let selected = items.iter().position(|(v, _)| v == default);
    let items = items.into_iter().map(|(v, l)| ChoiceItem::new(v, l)).collect();
    cx.new(|cx| ChoiceState::choices(items, selected, window, cx))
}

pub fn choice_value(state: &Entity<ChoiceState>, cx: &App) -> Option<String> {
    state.read(cx).selected_value().map(|v| v.to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmEvent {
    Confirm,
    Cancel,
}

/// A yes/no dialog for destructive actions, over a dimmed backdrop. Place it
/// as the last child of a `relative` container.
pub struct ConfirmDialog {
    title: SharedString,
    message: SharedString,
    confirm_label: SharedString,
    focus: FocusHandle,
}

impl EventEmitter<ConfirmEvent> for ConfirmDialog {}

impl ConfirmDialog {
    pub fn new(
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        confirm_label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // Take the keyboard, so Escape reaches the dialog.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self { title: title.into(), message: message.into(), confirm_label: confirm_label.into(), focus }
    }
}

impl Render for ConfirmDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.palette().clone();
        let (_, radius_lg) = t.corner_radius(cx);
        // Dialogs round a little more than cards, and stay square when asked.
        let radius = if radius_lg > px(0.) { radius_lg + px(4.) } else { radius_lg };
        div()
            .id("modal-backdrop")
            .key_context(super::MODAL_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &super::ModalCancel, _, cx| cx.emit(ConfirmEvent::Cancel)))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .p(rems(1.))
            .flex()
            .justify_center()
            .items_center()
            .bg(gpui_kit::black().opacity(0.4))
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Cancel)))
            .child(
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .w(rems(26.))
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .gap(rems(1.))
                    .p(rems(1.5))
                    .border(t.border_width)
                    .border_color(t.card_edge())
                    .rounded(radius)
                    .shadow(t.dialog_shadow())
                    .bg(t.solid)
                    .child(
                        div()
                            .text_size(rems(1.125))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.bright)
                            .child(self.title.clone()),
                    )
                    .child(dim(self.message.clone(), cx))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(rems(0.5))
                            .child(
                                button("confirm-cancel", "Cancel", ButtonVariant::Outline, cx)
                                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Cancel))),
                            )
                            .child(
                                button("confirm-ok", self.confirm_label.clone(), ButtonVariant::Danger, cx)
                                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ConfirmEvent::Confirm))),
                            ),
                    ),
            )
    }
}
