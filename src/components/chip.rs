use crate::icon;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Material 3 chip variants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChipVariant {
    /// Smart or automated action chip (deprecated in M3 Expressive; prefer an `extraSmall` [`Button`](crate::Button)).
    #[default]
    Assist,
    /// M3 Expressive selectable filter chip with pill shape morph and automatic checkmark when selected.
    Filter,
    /// M3 Expressive user-entered entity chip supporting Default and Avatar configurations and optional dismissal.
    Input,
    /// Dynamic suggestion chip (deprecated in M3 Expressive; prefer an `extraSmall` [`Button`](crate::Button)).
    Suggestion,
}

/// Properties for [`Chip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipProps {
    /// Chip style variant.
    #[prop(default)]
    pub variant: Prop<ChipVariant>,
    /// Chip label text.
    pub label: Prop<SharedString>,
    /// Selected state (morphs `Filter` and `Input` chips into a full-pill shape per M3 Expressive).
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Use elevated surface styling instead of outlined.
    #[prop(default)]
    pub elevated: Prop<bool>,
    /// Show a trailing close button (commonly used with `Input` chips).
    #[prop(default)]
    pub closeable: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional 24dp circular avatar slot for M3E Input Chips (activates pill shape and tight leading padding).
    pub avatar: Prop<Option<Slot>>,
    /// Optional leading icon slot (ignored when `avatar` is set or when a `Filter` chip is selected).
    pub leading_icon: Prop<Option<Slot>>,
    /// Optional trailing icon slot (ignored when `closeable` is true).
    pub trailing_icon: Prop<Option<Slot>>,
}

/// Events emitted by [`Chip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChipEvent {
    /// Chip body was pressed.
    Press,
    /// Trailing close button was pressed.
    Close,
}

/// A Material 3 chip (Assist, Filter, Input, or Suggestion).
#[component]
pub fn Chip(props: ChipProps, cx: Scope<ChipEvent>) -> impl IntoElement {
    let ripple = Ripple::new(move || !props.disabled.get());

    let bg = move || {
        if props.disabled.get() {
            if props.selected.get() || props.elevated.get() {
                theme().adaptive(|c| c.on_surface).opacity(0.12)
            } else {
                AdaptiveColor::TRANSPARENT
            }
        } else if props.selected.get() {
            theme().adaptive(|c| c.secondary_container)
        } else if props.elevated.get() {
            theme().adaptive(|c| c.surface_container_low)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };

    let ink = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let label_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            match props.variant.get() {
                ChipVariant::Filter | ChipVariant::Input => {
                    theme().adaptive(|c| c.on_surface_variant)
                }
                ChipVariant::Assist | ChipVariant::Suggestion => theme().adaptive(|c| c.on_surface),
            }
        }
    };

    let border = move || {
        if props.selected.get() || props.elevated.get() {
            AdaptiveColor::TRANSPARENT
        } else if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.12)
        } else {
            theme().adaptive(|c| c.outline_variant)
        }
    };

    let check_scale = animated_value(
        if props.variant.get_untracked() == ChipVariant::Filter && props.selected.get_untracked() {
            1.0
        } else {
            0.0
        },
    );
    effect(move || {
        let show = props.variant.get() == ChipVariant::Filter && props.selected.get();
        let target = if show { 1.0 } else { 0.0 };
        if reduce_motion() {
            check_scale.set(target);
        } else {
            check_scale.spring(target, MotionToken::FastSpatial.spring());
        }
    });

    let leading = dynamic(move || {
        let show_check = props.avatar.get().is_none()
            && props.variant.get() == ChipVariant::Filter
            && props.selected.get();
        if show_check {
            Some(
                view()
                    .size(px(18.0))
                    .items_center()
                    .justify_center()
                    .text_color(ink)
                    .bind_transform(TransformKind::Scale, &check_scale)
                    .child(icon::draw(icon::outlined::CHECK).size(px(18.0)))
                    .into_element(),
            )
        } else {
            None
        }
    });

    let close_btn = dynamic(move || {
        if !props.closeable.get() {
            return None;
        }
        Some(
            nsh_base::button()
                .disabled(props.disabled)
                .accessibility_label("Remove")
                .size(px(20.0))
                .rounded_full()
                .items_center()
                .justify_center()
                .text_color(ink)
                .hover(|s| {
                    s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.08))
                })
                .on_press(move || cx.emit(ChipEvent::Close))
                .child(icon::draw(icon::outlined::CLOSE).size(px(16.0))),
        )
    });

    let is_pill = move || props.selected.get() || props.avatar.get().is_some();
    let radius = move || {
        if is_pill() {
            px(16.0)
        } else {
            px(design(|d| d.shapes.corner(ShapeToken::Small)))
        }
    };
    let pressed_radius = move || {
        if is_pill() {
            px(10.0)
        } else {
            px(6.0)
        }
    };
    let pad_left = move || {
        if props.avatar.get().is_some() {
            px(4.0)
        } else if props.leading_icon.get().is_some()
            || (props.variant.get() == ChipVariant::Filter && props.selected.get())
        {
            px(8.0)
        } else {
            px(12.0)
        }
    };
    let pad_right = move || {
        if props.closeable.get() || props.trailing_icon.get().is_some() {
            px(8.0)
        } else {
            px(12.0)
        }
    };

    let button = nsh_base::button()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .h(px(32.0))
        .pl(pad_left)
        .pr(pad_right)
        .gap(px(8.0))
        .rounded(radius)
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(label_color)
        .state_inline_style(move || {
            if props.elevated.get() && !props.disabled.get() {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .app_class("transition-[colors,border-radius,shadow]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .hover(|s| s.bg(move || state_layer(bg(), ink(), 0.08)))
        .focus_visible(|s| {
            s.bg(move || state_layer(bg(), ink(), 0.10))
                .outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(move |s| s.rounded(pressed_radius))
        .on_press(move || cx.emit(ChipEvent::Press))
        .child(ripple.layer_rounded(ink, move || {
            if ripple.pressed() {
                pressed_radius()
            } else {
                radius()
            }
        }))
        .child(
            // Wrap slots in a plain view so NSH does not forward them to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(props.avatar.place(|slot| {
                    slot.size(px(24.0))
                        .rounded_full()
                        .overflow_hidden()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                }))
                .child(leading)
                .child(props.leading_icon.place(move |slot| {
                    slot.size(px(18.0))
                        .items_center()
                        .justify_center()
                        .text_color(ink)
                        .style_when(
                            move || {
                                props.avatar.get().is_some()
                                    || (props.variant.get() == ChipVariant::Filter
                                        && props.selected.get())
                            },
                            |s| s.hidden(),
                        )
                }))
                .child(text(props.label).state_inline_style(move || {
                    let selected = props.selected.get();
                    design(|d| {
                        if selected {
                            d.selected_text_style(TypographyToken::LabelLarge)
                        } else {
                            d.text_style(TypographyToken::LabelLarge)
                        }
                        .style()
                    })
                }))
                .child(close_btn)
                .child(props.trailing_icon.place(move |slot| {
                    slot.size(px(18.0))
                        .items_center()
                        .justify_center()
                        .text_color(ink)
                        .style_when(move || props.closeable.get(), |s| s.hidden())
                })),
        );

    ripple.attach(button)
}
