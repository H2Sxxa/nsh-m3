use crate::icon;
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{AccessibilityState, Checked, TransformKind, element::linked_signal, prelude::*};

/// Properties for [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Whether the switch is toggled on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Set to false when a parent owns input, focus and accessibility.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Show check/close Material symbols inside the thumb.
    #[prop(default)]
    pub icons: Prop<bool>,
    /// Optional trailing label text.
    pub label: Prop<Option<SharedString>>,
    /// Accessible name when no label is provided.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional custom trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// Emitted when the user toggles the switch.
    #[args(checked)]
    Change(bool),
}

/// A Material 3 Expressive switch with native pointer-captured drag-to-toggle,
/// live midpoint visual preview, GPU spring thumb travel, and 40dp state-layer halo.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let enabled = move || props.interactive.get() && !props.disabled.get();
    // Switching input ownership cancels hover, press and any live drag preview.
    let reset_press = move || {
        enabled();
        false
    };
    let held = linked_signal(reset_press);
    let hovered = linked_signal(reset_press);
    let drag_x = linked_signal(move || {
        enabled();
        None::<f32>
    });
    let drag_origin = stored(None::<f32>);
    let pressed = move || held.get() || drag_x.get().is_some();
    let visual_checked = move || {
        drag_x
            .get()
            .map_or_else(|| props.checked.get(), |x| x >= 10.0)
    };
    let target_x = move || if props.checked.get() { 20.0 } else { 0.0 };
    let target_scale = move || {
        if pressed() {
            1.0_f32
        } else if visual_checked() || props.icons.get() {
            24.0 / 28.0
        } else {
            16.0 / 28.0
        }
    };
    let target_halo = move || {
        if props.disabled.get() {
            0.0_f32
        } else if pressed() {
            0.10_f32
        } else if hovered.get() {
            0.08_f32
        } else {
            0.0_f32
        }
    };

    let thumb_x = animated_value(untracked(target_x));
    let thumb_scale = animated_value(untracked(target_scale));
    let halo_alpha = animated_value(0.0);

    effect(move || {
        let x = target_x();
        let sc = target_scale();
        let ha = target_halo();
        if let Some(drag) = drag_x.get() {
            thumb_x.set(drag);
        } else if motion.reduced() {
            thumb_x.set(x);
        } else {
            thumb_x.spring(x, motion.spring(MotionToken::FastSpatial));
        }
        if motion.reduced() {
            thumb_scale.set(sc);
            halo_alpha.set(ha);
        } else {
            thumb_scale.spring(sc, motion.spring(MotionToken::FastSpatial));
            halo_alpha.spring(ha, motion.spring(MotionToken::FastEffects));
        }
    });

    let track_bg = move || {
        let checked = visual_checked();
        if props.disabled.get() {
            if checked {
                theme().adaptive(|c| c.on_surface).opacity(0.12)
            } else {
                theme()
                    .adaptive(|c| c.surface_container_highest)
                    .opacity(0.12)
            }
        } else if checked {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.surface_container_highest)
        }
    };

    let track_border = move || {
        let checked = visual_checked();
        if props.disabled.get() {
            if checked {
                AdaptiveColor::TRANSPARENT
            } else {
                theme().adaptive(|c| c.on_surface).opacity(0.12)
            }
        } else if checked {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.outline)
        }
    };

    let thumb_bg = move || {
        let checked = visual_checked();
        if props.disabled.get() {
            if checked {
                theme().adaptive(|c| c.surface)
            } else {
                theme().adaptive(|c| c.on_surface).opacity(0.38)
            }
        } else if checked {
            if hovered.get() || pressed() {
                theme().adaptive(|c| c.primary_container)
            } else {
                theme().adaptive(|c| c.on_primary)
            }
        } else if hovered.get() || pressed() {
            theme().adaptive(|c| c.on_surface_variant)
        } else {
            theme().adaptive(|c| c.outline)
        }
    };

    let halo_color = move || {
        if visual_checked() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface)
        }
    };

    let thumb_icon = dynamic(move || {
        if !props.icons.get() {
            return None;
        }
        let checked = visual_checked();
        let sym = if checked {
            icon::outlined::CHECK
        } else {
            icon::outlined::CLOSE
        };
        let color = move || {
            let c = visual_checked();
            if props.disabled.get() {
                if c {
                    theme().adaptive(|s| s.on_surface).opacity(0.38)
                } else {
                    theme()
                        .adaptive(|s| s.surface_container_highest)
                        .opacity(0.38)
                }
            } else if c {
                theme().adaptive(|s| s.on_primary_container)
            } else {
                theme().adaptive(|s| s.surface_container_highest)
            }
        };
        Some(
            view()
                .items_center()
                .justify_center()
                .text_color(color)
                .child(icon::draw(sym).size(px(16.0))),
        )
    });

    // 40x40 M3 state-layer halo rendered in the 40px-tall track wrapper so it is never clipped.
    let track_and_thumb = view()
        .relative()
        .w(px(52.0))
        .h(px(40.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .w(px(52.0))
                .h(px(32.0))
                .rounded_full()
                .border_2()
                .border_color(track_border)
                .bg(track_bg)
                .transition_colors()
                .style_with(MotionToken::FastEffects.transition()),
        )
        .child(
            view()
                .absolute()
                .left(px(2.0))
                .top(px(6.0))
                .size(px(28.0))
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .bind_translate_x(&thumb_x)
                .child(
                    view()
                        .absolute()
                        .size(px(40.0))
                        .rounded_full()
                        .bg(halo_color)
                        .bind_opacity(&halo_alpha),
                )
                .child(
                    view()
                        .size(px(28.0))
                        .rounded_full()
                        .bg(thumb_bg)
                        .transition_colors()
                        .style_with(MotionToken::FastEffects.transition())
                        .bind_transform(TransformKind::Scale, &thumb_scale),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .child(thumb_icon),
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

    view()
        .pointer_events(move || {
            if props.interactive.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .accessibility_elements_hidden(move || !props.interactive.get())
        .focusable(enabled)
        .disabled(props.disabled)
        .role(AccessibilityRole::Switch)
        .optional_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
        })
        .accessibility_state(move || AccessibilityState {
            checked: Some(if props.checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .min_h(px(48.0))
        .focus_visible(|s| {
            s.rounded(px(8.0))
                .outline(px(3.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.secondary))
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(untracked(enabled)))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press_down(move || {
            drag_origin.with(|origin| *origin = None);
            held.set(untracked(enabled));
        })
        .on_press_up(move || held.set(false))
        .on_press(move || {
            // Short drags can finish inside the platform's tap tolerance.
            if drag_origin.get().is_none() && untracked(enabled) {
                cx.emit(SwitchEvent::Change(!props.checked.get_untracked()));
            }
        })
        // A native press handles taps and keyboard activation. Claiming a horizontal
        // drag on move cancels that press and leaves vertical scrolling to the list.
        .claim_touches(
            TouchClaim::on_pan(PanActivation::horizontal(px(2.0), px(8.0))).ask(
                move |request: &ClaimRequest| {
                    if untracked(enabled) {
                        // The responder's delta restarts at grant. Keep the initial travel.
                        let start = untracked(target_x) + request.event.gesture.delta.x.0;
                        drag_origin.with(|origin| *origin = Some(start));
                        request.claim();
                    }
                },
            ),
        )
        .keep_touches(true)
        .on_responder_grant(move |_: &ResponderEvent| {
            drag_x.set(drag_origin.get().map(|x| x.clamp(0.0, 20.0)));
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if let Some(origin) = drag_origin.get()
                && drag_x.get_untracked().is_some()
            {
                let x = origin + e.gesture.delta.x.0;
                drag_x.set(Some(x.clamp(0.0, 20.0)));
            }
        })
        .on_responder_release(move |_: &ResponderEvent| {
            if let Some(x) = drag_x.get_untracked() {
                drag_x.set(None);
                let next = x >= 10.0;
                if next != props.checked.get_untracked() {
                    cx.emit(SwitchEvent::Change(next));
                }
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| drag_x.set(None))
        .child(track_and_thumb)
        .child(label_el)
        .child(props.children)
}
