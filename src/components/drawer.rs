use crate::theme::{ShapeToken, design, theme};
use nsh_core::prelude::*;

/// A controlled navigation drawer.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrawerProps {
    /// Show the drawer over the current screen.
    pub open: Prop<bool>,
    /// Accessible name of the panel.
    pub accessibility_label: Prop<SharedString>,
    /// Panel content, usually a sidebar.
    pub children: Prop<Children>,
}

/// Requests from a modal drawer.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// Escape, system back, or a press on the backdrop requested dismissal.
    Dismiss,
}

/// A left-edge modal panel with native focus handling and a dimmed backdrop.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    nsh_base::sheet()
        .side(Placement::Left)
        .open(move || Some(props.open.get()))
        .accessibility_label(move || props.accessibility_label.get())
        .on_cancel(move || cx.emit(DrawerEvent::Dismiss))
        .backdrop_style(|s| s.bg(|| theme().adaptive(|c| c.scrim).opacity(0.32)))
        .popup_style(|s| {
            s.w(|| px((window().width.0 - 56.0).clamp(0.0, 320.0)))
                .flex_col()
                .rounded_r(|| px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
                .overflow_hidden()
                .bg(|| theme().adaptive(|c| c.surface_container_low))
                .text_color(|| theme().adaptive(|c| c.on_surface))
        })
        .child(props.children)
}
