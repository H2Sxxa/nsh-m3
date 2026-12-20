use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

/// Properties for [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Body text of the tooltip (plain tooltip when `title` and `actions` are omitted).
    pub text: Prop<SharedString>,
    /// Optional subhead title; providing this switches to a Material Rich Tooltip.
    pub title: Prop<Option<SharedString>>,
    /// Optional action buttons slot for a Rich Tooltip.
    pub actions: Prop<Option<Slot>>,
    /// Preferred placement relative to the trigger (`top` by default).
    #[prop(default = Placement::Top)]
    pub placement: Prop<Placement>,
    /// Hover delay in milliseconds (default `400`).
    #[prop(default = 400.0)]
    pub delay: Prop<f64>,
    /// Disable showing the tooltip.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger element that displays the tooltip on hover or keyboard focus.
    pub children: Prop<Children>,
}

/// A Material 3 Plain or Rich Tooltip wrapping its trigger children.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let is_rich = move || props.title.get().is_some() || props.actions.get().is_some();

    let bubble = nsh_base::tooltip()
        .placement(props.placement)
        .delay(props.delay)
        .disabled(props.disabled)
        .offset(px(6.0))
        .starting_style(|s| {
            if reduce_motion() {
                s
            } else {
                s.opacity(0.0).scale(0.92)
            }
        })
        .ending_style(|s| {
            if reduce_motion() {
                s
            } else {
                s.opacity(0.0).scale(0.94)
            }
        })
        .transition_all()
        .ease_spring(MotionToken::FastSpatial.spring())
        .style_with(move |s| {
            if is_rich() {
                s.max_w(px(312.0))
                    .flex_col()
                    .gap(px(6.0))
                    .px(px(16.0))
                    .py(px(12.0))
                    .rounded(px(design(|d| d.shapes.corner(ShapeToken::Medium))))
                    .bg(theme().adaptive(|c| c.surface_container))
                    .text_color(theme().adaptive(|c| c.on_surface_variant))
            } else {
                s.max_w(px(240.0))
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall))))
                    .bg(theme().adaptive(|c| c.inverse_surface))
                    .text_color(theme().adaptive(|c| c.inverse_on_surface))
            }
        })
        .state_inline_style(move || {
            if is_rich() {
                Elevation::Level2.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .child(
            // Keep rich tooltip body & actions in a plain view so actions slot is never forwarded to nsh_base::Tooltip.
            view()
                .flex_col()
                .gap(px(6.0))
                .child(dynamic(move || {
                    let title = props.title.get()?;
                    Some(
                        text(title)
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.typography.resolve(TypographyToken::TitleSmall).style()
                                })
                            }),
                    )
                }))
                .child(text(props.text).state_inline_style(move || {
                    let token = if is_rich() {
                        TypographyToken::BodyMedium
                    } else {
                        TypographyToken::BodySmall
                    };
                    design(|d| d.typography.resolve(token).style())
                }))
                .child(
                    props
                        .actions
                        .place(|slot| slot.flex_row().items_center().gap(px(8.0)).pt(px(4.0))),
                ),
        );

    view().tooltip(bubble).child(props.children)
}
