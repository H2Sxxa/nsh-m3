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
///
/// Plain tooltips use `nsh_base::Tooltip` (non-interactive hint with toolbar grace period).
/// Rich tooltips (when `title` or `actions` is provided) use `nsh_base::HoverCard` so the
/// pointer can move into the bubble to hover and click action buttons, with touch fallback.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let is_rich = computed(move || props.title.get().is_some() || props.actions.get().is_some());

    dynamic(move || {
        if is_rich.get() {
            nsh_base::hover_card()
                .open(move || if props.disabled.get() { Some(false) } else { None })
                .open_delay(move || {
                    if props.disabled.get() {
                        f64::INFINITY
                    } else {
                        props.delay.get()
                    }
                })
                .close_delay(300.0)
                .placement(props.placement)
                .offset(px(8.0))
                .margin(px(8.0))
                .popup_starting_style(move |s| {
                    if motion.reduced() {
                        s
                    } else {
                        s.opacity(0.0).scale(0.92)
                    }
                })
                .popup_ending_style(move |s| {
                    if motion.reduced() {
                        s
                    } else {
                        s.opacity(0.0).scale(0.94)
                    }
                })
                .popup_style(move |s| {
                    let palette = theme();
                    let shadow = if dark() {
                        palette.dark.shadow
                    } else {
                        palette.light.shadow
                    };
                    Elevation::Level2.apply_shadow(
                        s.max_w(px(312.0))
                            .flex_col()
                            .gap(px(4.0))
                            .px(px(16.0))
                            .pt(px(12.0))
                            .pb(px(if props.actions.get().is_some() { 8.0 } else { 12.0 }))
                            .rounded(px(design(|d| d.shapes.corner(ShapeToken::Medium))))
                            .border_curve(design(|d| d.shapes.border_curve()))
                            .bg(palette.adaptive(|c| c.surface_container))
                            .text_color(palette.adaptive(|c| c.on_surface_variant))
                            .transition_all()
                            .style_with(MotionToken::FastSpatial.transition()),
                        shadow,
                    )
                })
                .trigger(view().child(props.children))
                .child(
                    view()
                        .flex_col()
                        .gap(px(4.0))
                        .child(dynamic(move || {
                            let title = props.title.get()?;
                            Some(
                                text(title)
                                    .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                                    .state_inline_style(|| {
                                        design(|d| {
                                            d.text_style(TypographyToken::TitleSmall).style()
                                        })
                                    }),
                            )
                        }))
                        .child(text(props.text).state_inline_style(|| {
                            design(|d| {
                                d.text_style(TypographyToken::BodyMedium).style()
                            })
                        }))
                        .child(
                            props.actions.place(|slot| {
                                slot.flex_row().items_center().gap(px(8.0)).pt(px(8.0))
                            }),
                        ),
                )
                .into_element()
        } else {
            let bubble = nsh_base::tooltip()
                .placement(props.placement)
                .delay(props.delay)
                .disabled(props.disabled)
                .offset(px(4.0))
                .starting_style(move |s| {
                    if motion.reduced() {
                        s
                    } else {
                        s.opacity(0.0).scale(0.92)
                    }
                })
                .ending_style(move |s| {
                    if motion.reduced() {
                        s
                    } else {
                        s.opacity(0.0).scale(0.94)
                    }
                })
                .transition_all()
                .style_with(MotionToken::FastSpatial.transition())
                .style_with(move |s| {
                    s.max_w(px(200.0))
                        .min_h(px(24.0))
                        .px(px(8.0))
                        .py(px(4.0))
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall))))
                        .border_curve(design(|d| d.shapes.border_curve()))
                        .bg(theme().adaptive(|c| c.inverse_surface))
                        .text_color(theme().adaptive(|c| c.inverse_on_surface))
                })
                .state_inline_style(|| Elevation::Level0.surface_style())
                .child(text(props.text).state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::BodySmall).style())
                }));

            view().tooltip(bubble).child(props.children).into_element()
        }
    })
}
