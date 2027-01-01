use crate::theme::{ColorRole, MotionToken};
use nsh_core::prelude::*;

/// Orientation of a Material divider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DividerOrientation {
    /// A 1dp horizontal line spanning available width.
    #[default]
    Horizontal,
    /// A 1dp vertical line spanning available height.
    Vertical,
}

/// Edge inset style of a Material divider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DividerInset {
    /// Extends across the full container edge to edge.
    #[default]
    FullWidth,
    /// Indented 16dp from the leading edge.
    Inset,
    /// Indented 16dp from both edges.
    MiddleInset,
}

/// Properties for [`Divider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DividerProps {
    /// Horizontal or vertical line direction.
    #[prop(default)]
    pub orientation: Prop<DividerOrientation>,
    /// Edge inset style.
    #[prop(default)]
    pub inset: Prop<DividerInset>,
    /// Line color role, `outlineVariant` by default.
    pub color: Prop<Option<ColorRole>>,
    /// Line thickness in logical pixels, `1` by default.
    pub thickness: Prop<Option<f32>>,
}

/// A thin Material 3 divider line separating content sections.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .accessibility_elements_hidden(true)
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(move || {
            props
                .color
                .get()
                .unwrap_or(ColorRole::OutlineVariant)
                .resolve()
        })
        .style_with(move |style| {
            let t = props.thickness.get().unwrap_or(1.0).max(0.5);
            match props.orientation.get() {
                DividerOrientation::Horizontal => {
                    let s = style.h(px(t)).self_stretch();
                    match props.inset.get() {
                        DividerInset::FullWidth => s,
                        DividerInset::Inset => s.ml(px(16.0)),
                        DividerInset::MiddleInset => s.mx(px(16.0)),
                    }
                }
                DividerOrientation::Vertical => {
                    let s = style.w(px(t)).self_stretch();
                    match props.inset.get() {
                        DividerInset::FullWidth => s,
                        DividerInset::Inset => s.mt(px(16.0)),
                        DividerInset::MiddleInset => s.my(px(16.0)),
                    }
                }
            }
        })
}
