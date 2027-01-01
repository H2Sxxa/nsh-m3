use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{AccessibilityState, Checked, TransformKind, prelude::*};

/// Properties for [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Whether the checkbox is checked.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Indeterminate (mixed) state, takes visual precedence over `checked`.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Error visual and accessibility state.
    #[prop(default)]
    pub error: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Set to false when a parent owns input, focus and accessibility.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Optional trailing label text.
    pub label: Prop<Option<SharedString>>,
    /// Accessible name when no label is provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Emitted when the user activates the checkbox.
    #[args(checked)]
    Change(bool),
}

/// A Material 3 checkbox with spring-animated check/indeterminate mark and 40dp hit target + state-layer halo.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let inactive = move || !props.interactive.get() || props.disabled.get();
    let active = move || props.checked.get() || props.indeterminate.get();
    let initial = untracked(active);
    let fill_scale = animated_value(if initial { 1.0 } else { 0.45 });
    let fill_alpha = animated_value(if initial { 1.0 } else { 0.0 });
    let mark_scale = animated_value(if initial { 1.0 } else { 0.0 });
    let mark_alpha = animated_value(if initial { 1.0 } else { 0.0 });

    effect(move || {
        let on = active();
        let target_fill_s = if on { 1.0 } else { 0.45 };
        let target_alpha = if on { 1.0 } else { 0.0 };
        let target_mark_s = if on { 1.0 } else { 0.0 };
        if motion.reduced() {
            fill_scale.set(target_fill_s);
            fill_alpha.set(target_alpha);
            mark_scale.set(target_mark_s);
            mark_alpha.set(target_alpha);
        } else {
            fill_scale.spring(target_fill_s, motion.spring(MotionToken::FastSpatial));
            fill_alpha.spring(target_alpha, motion.spring(MotionToken::FastEffects));
            mark_scale.spring(target_mark_s, motion.spring(MotionToken::FastSpatial));
            mark_alpha.spring(target_alpha, motion.spring(MotionToken::FastEffects));
        }
    });

    let halo_ink = move || {
        if props.error.get() {
            theme().adaptive(|c| c.error)
        } else if active() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface)
        }
    };

    let fill_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.error.get() {
            theme().adaptive(|c| c.error)
        } else {
            theme().adaptive(|c| c.primary)
        }
    };

    let box_border = move || {
        if props.disabled.get() {
            if active() {
                AdaptiveColor::TRANSPARENT
            } else {
                theme().adaptive(|c| c.on_surface).opacity(0.38)
            }
        } else if props.error.get() {
            theme().adaptive(|c| c.error)
        } else if active() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let indicator = view()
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
                        if inactive() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            state_layer(AdaptiveColor::TRANSPARENT, halo_ink(), 0.08)
                        }
                    })
                })
                .group_active(|s| {
                    s.bg(move || {
                        if inactive() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            state_layer(AdaptiveColor::TRANSPARENT, halo_ink(), 0.10)
                        }
                    })
                }),
        )
        .child(
            view()
                .relative()
                .size(px(18.0))
                .rounded(px(2.0))
                .border_2()
                .border_color(box_border)
                .bg(AdaptiveColor::TRANSPARENT)
                .items_center()
                .justify_center()
                .transition_colors()
                .style_with(MotionToken::FastEffects.transition())
                .child(
                    view()
                        .absolute()
                        .inset(px(-2.0))
                        .rounded(px(2.0))
                        .pointer_events(PointerEvents::None)
                        .bg(fill_color)
                        .bind_transform(TransformKind::Scale, &fill_scale)
                        .bind_opacity(&fill_alpha),
                )
                .child(
                    view()
                        .items_center()
                        .justify_center()
                        .bind_transform(TransformKind::Scale, &mark_scale)
                        .bind_opacity(&mark_alpha)
                        .text_color(move || {
                            if props.disabled.get() {
                                theme().adaptive(|c| c.surface)
                            } else if props.error.get() {
                                theme().adaptive(|c| c.on_error)
                            } else {
                                theme().adaptive(|c| c.on_primary)
                            }
                        })
                        .child(dynamic(move || {
                            let sym = if props.indeterminate.get() {
                                icon::outlined::REMOVE
                            } else {
                                icon::outlined::CHECK
                            };
                            Some(icon::draw(sym).size(px(14.0)))
                        })),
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

    let button = nsh_base::button()
        .group()
        .role(AccessibilityRole::Checkbox)
        .disabled(inactive)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
        })
        .accessibility_state(move || AccessibilityState {
            checked: Some(if props.indeterminate.get() {
                Checked::Mixed
            } else if props.checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            invalid: props.error.get(),
            ..AccessibilityState::default()
        })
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
        .on_press(move || {
            let next = props.indeterminate.get_untracked() || !props.checked.get_untracked();
            cx.emit(CheckboxEvent::Change(next));
        })
        .child(indicator)
        .child(label_el)
        .child(props.children);

    // Keep the button and its children mounted when the parent takes over.
    view()
        .accessibility_elements_hidden(move || !props.interactive.get())
        .pointer_events(move || {
            if props.interactive.get() {
                PointerEvents::BoxNone
            } else {
                PointerEvents::None
            }
        })
        .child(button)
}
