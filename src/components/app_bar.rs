use crate::theme::{TypographyToken, design, theme};
use nsh_core::prelude::*;

/// Content of a small top app bar.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppBarProps {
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
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .min_h(px(64.0))
        .px(px(12.0))
        .gap(px(12.0))
        .bg(|| theme().adaptive(|c| c.surface))
        .text_color(|| theme().adaptive(|c| c.on_surface))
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
