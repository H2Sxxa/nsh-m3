use crate::interaction::state_layer;
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, geometry::Axis, prelude::*};

/// Properties for [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Layout direction and arrow-key axis (`vertical` by default).
    pub axis: Prop<Option<Axis>>,
    /// Accessible name for the radio group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`RadioButton`] items in this group.
    pub children: Prop<Children>,
}

/// A Material 3 radio group providing roving focus and screen-reader grouping.
#[component]
pub fn RadioGroup(props: RadioGroupProps) -> impl IntoElement {
    nsh_base::radio_group()
        .axis(props.axis)
        .accessibility_label(props.accessibility_label)
        .style_with(move |s| match props.axis.get() {
            Some(Axis::Horizontal) => s.flex_row().flex_wrap().items_center().gap(px(16.0)),
            _ => s.flex_col().gap(px(4.0)),
        })
        .child(props.children)
}

/// Properties for [`RadioButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioButtonProps {
    /// Whether this radio option is selected.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing label text.
    pub label: Prop<Option<SharedString>>,
    /// Accessible name when no label is provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioButtonEvent {
    /// Emitted when an unchecked radio button is selected.
    #[args(checked)]
    Change(bool),
}

/// A Material 3 radio button with spring-animated inner selection dot and 40dp state-layer halo.
#[component]
pub fn RadioButton(props: RadioButtonProps, cx: Scope<RadioButtonEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let dot_scale = animated_value(if props.checked.get_untracked() {
        1.0
    } else {
        0.0
    });

    effect(move || {
        let target = if props.checked.get() { 1.0 } else { 0.0 };
        if motion.reduced() {
            dot_scale.set(target);
        } else {
            dot_scale.spring(target, motion.spring(MotionToken::FastSpatial));
        }
    });

    let halo_ink = move || {
        if props.checked.get() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface)
        }
    };

    let ring = view()
        .relative()
        .size(px(40.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .inset_0()
                .rounded_full()
                .pointer_events(PointerEvents::None)
                .bg(AdaptiveColor::TRANSPARENT)
                .transition_colors()
                .style_with(MotionToken::FastEffects.transition())
                .group_hover(|s| {
                    s.bg(move || {
                        if props.disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            state_layer(AdaptiveColor::TRANSPARENT, halo_ink(), 0.08)
                        }
                    })
                })
                .group_active(|s| {
                    s.bg(move || {
                        if props.disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            state_layer(AdaptiveColor::TRANSPARENT, halo_ink(), 0.10)
                        }
                    })
                }),
        )
        .child(
            view()
                .size(px(20.0))
                .rounded_full()
                .border_2()
                .items_center()
                .justify_center()
                .transition_colors()
                .style_with(MotionToken::FastEffects.transition())
                .border_color(move || {
                    if props.disabled.get() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else if props.checked.get() {
                        theme().adaptive(|c| c.primary)
                    } else {
                        theme().adaptive(|c| c.on_surface_variant)
                    }
                })
                .child(
                    view()
                        .size(px(10.0))
                        .rounded_full()
                        .bg(move || {
                            if props.disabled.get() {
                                theme().adaptive(|c| c.on_surface).opacity(0.38)
                            } else {
                                theme().adaptive(|c| c.primary)
                            }
                        })
                        .bind_transform(TransformKind::Scale, &dot_scale),
                ),
        );

    let label_el = dynamic(move || {
        let label = props.label.get()?;
        Some(
            text(label)
                .text_color(move || {
                    if props.disabled.get() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else {
                        theme().adaptive(|c| c.on_surface)
                    }
                })
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::BodyLarge).style())
                }),
        )
    });

    nsh_base::radio()
        .group()
        .checked(props.checked)
        .disabled(props.disabled)
        .accessibility_label(move || props.accessibility_label.get().or_else(|| props.label.get()))
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .min_h(px(48.0))
        .focus_visible(|s| {
            s.rounded(px(8.0))
                .outline(px(3.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.secondary))
        })
        .on_change(move |next: &bool| cx.emit(RadioButtonEvent::Change(*next)))
        .child(ring)
        .child(label_el)
        .child(props.children)
}
