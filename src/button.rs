use crate::theme::palette;
use nsh_core::{Color, prelude::*};

/// Visual emphasis of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// Primary action.
    #[default]
    Filled,
    /// Secondary action on a tinted surface.
    Tonal,
    /// Action with a visible boundary.
    Outlined,
    /// Low-emphasis action.
    Text,
}

/// Properties shared by the Rust and TSX button.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ButtonProps {
    /// Visible text and accessible name.
    pub label: Prop<SharedString>,
    /// Defaults to filled.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Prevent activation while the action is unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by a button.
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ButtonEvent {
    /// The user activated the button.
    Press,
}

/// A Material-style action with native keyboard and pointer behavior.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    use ButtonVariant::*;
    const CLEAR: Color = Color(0);

    nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || props.label.get())
        .on_press(move || cx.emit(ButtonEvent::Press))
        .app_class("focus-visible:outline-2 focus-visible:outline-offset-2 disabled:opacity-40")
        .outline_color(|| palette().primary)
        .min_h(px(40.0))
        .px(px(20.0))
        .py(px(8.0))
        .items_center()
        .justify_center()
        .rounded(px(20.0))
        .border_1()
        .border_color(move || match props.variant.get() {
            Outlined => palette().outline,
            _ => CLEAR,
        })
        .bg(move || match props.variant.get() {
            Filled => palette().primary,
            Tonal => palette().secondary_container,
            Outlined | Text => CLEAR,
        })
        .hover(|style| style.opacity(0.88))
        .active(|style| style.rounded(px(12.0)).opacity(0.76))
        .child(
            text(props.label)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(move || match props.variant.get() {
                    Filled => palette().on_primary,
                    Tonal => palette().on_secondary_container,
                    Outlined | Text => palette().primary,
                }),
        )
}
