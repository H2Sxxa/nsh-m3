use crate::icon;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Material 3 chip variants.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChipVariant {
    /// Smart or automated action chip.
    #[default]
    Assist,
    /// Selectable filter chip with automatic checkmark when selected.
    Filter,
    /// User-entered piece of information, optionally dismissible.
    Input,
    /// Dynamic suggestion chip.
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
    /// Selected state (used by `Filter` and `Input` chips).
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
    /// Optional leading icon slot.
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
            theme().adaptive(|c| c.on_surface)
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
        let show_check = props.variant.get() == ChipVariant::Filter && props.selected.get();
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

    let radius = || px(design(|d| d.shapes.corner(ShapeToken::Small)));

    let button = nsh_base::button()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .h(px(32.0))
        .px(px(12.0))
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
        .focus_visible(|s| s.bg(move || state_layer(bg(), ink(), 0.10)))
        .active(|s| s.rounded(px(12.0)))
        .on_press(move || cx.emit(ChipEvent::Press))
        .child(ripple.layer(ink))
        .child(
            // Wrap slots in a plain view so NSH does not forward them to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(leading)
                .child(props.leading_icon.place(move |slot| {
                    slot.size(px(18.0))
                        .items_center()
                        .justify_center()
                        .text_color(ink)
                        .style_when(
                            move || {
                                props.variant.get() == ChipVariant::Filter && props.selected.get()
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
