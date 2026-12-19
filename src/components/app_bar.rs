use crate::theme::{ColorRole, MotionToken, TypographyToken, design};
use nsh_core::prelude::*;

/// Content of a small top app bar.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppBarProps {
    /// Background role, surfaceContainerLow by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Foreground role for the title and inherited text.
    pub content_color: Prop<Option<ColorRole>>,
    /// Current page title.
    pub title: Prop<SharedString>,
    /// Leading control, such as an icon button that opens a drawer.
    pub navigation: Prop<Option<Slot>>,
    /// Trailing actions.
    pub children: Prop<Children>,
}

/// A Material top app bar with a leading navigation slot and trailing actions.
#[component]
pub fn AppBar(props: AppBarProps) -> impl IntoElement {
    let defaults = || design(|d| d.components.app_bar.unwrap_or_default());
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .min_h(px(64.0))
        .px(px(12.0))
        .gap(px(12.0))
        .transition_colors()
        .ease_spring(MotionToken::DefaultEffects.spring())
        .bg(move || {
            props
                .container_color
                .get()
                .or(defaults().container_color)
                .unwrap_or(ColorRole::SurfaceContainerLow)
                .resolve()
        })
        .text_color(move || {
            props
                .content_color
                .get()
                .or(defaults().content_color)
                .unwrap_or(ColorRole::OnSurface)
                .resolve()
        })
        .child(props.navigation.place(|slot| slot.flex_shrink_0()))
        .child(
            text(props.title)
                .flex_1()
                .min_w(px(0.0))
                .state_inline_style(|| {
                    design(|d| d.typography.resolve(TypographyToken::TitleLarge).style())
                }),
        )
        .child(props.children)
}
