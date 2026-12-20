use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Layout style of an M3 Expressive [`ButtonGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonGroupVariant {
    /// Separate buttons with expressive neighbor-squeeze spring physics.
    #[default]
    Standard,
    /// Connected buttons with tight 2dp seams and pill outer ends (replaces SegmentedButton).
    Connected,
}

#[derive(Clone, Copy)]
struct ButtonGroupContext {
    variant: Prop<ButtonGroupVariant>,
    count: Signal<usize>,
    pressed_index: Signal<Option<usize>>,
}

/// Properties for [`ButtonGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// `standard` (spaced with neighbor squeeze) or `connected` (segmented).
    #[prop(default)]
    pub variant: Prop<ButtonGroupVariant>,
    /// Override gap in logical pixels (`8` for standard, `2` for connected).
    pub spacing: Prop<Option<f32>>,
    /// [`ButtonGroupItem`] or [`Button`] children.
    pub children: Prop<Children>,
}

/// An M3 Expressive button group (Standard with neighbor squeeze, or Connected replacing SegmentedButton).
#[component]
pub fn ButtonGroup(props: ButtonGroupProps) -> impl IntoElement {
    let count = signal(0usize);
    let pressed_index = signal(None::<usize>);
    provide_context(ButtonGroupContext {
        variant: props.variant,
        count,
        pressed_index,
    });

    view()
        .flex_row()
        .items_center()
        .style_with(move |s| {
            let gap = props.spacing.get().unwrap_or(match props.variant.get() {
                ButtonGroupVariant::Standard => 8.0,
                ButtonGroupVariant::Connected => 2.0,
            });
            let s = s.gap(px(gap));
            if props.variant.get() == ButtonGroupVariant::Connected {
                s.rounded(px(20.0)).overflow_hidden()
            } else {
                s
            }
        })
        .child(props.children)
}

/// Properties for [`ButtonGroupItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupItemProps {
    /// Button label text.
    pub label: Prop<SharedString>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Whether this item is currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A selectable item inside a [`ButtonGroup`] with M3E spring shape morphing and neighbor squeeze.
#[component]
pub fn ButtonGroupItem(props: ButtonGroupItemProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let group = use_context::<ButtonGroupContext>();
    let my_index = group
        .map(|g| {
            let idx = g.count.get_untracked();
            g.count.set(idx + 1);
            idx
        })
        .unwrap_or(0);
    let ripple = Ripple::new(move || !props.disabled.get());
    let local_pressed = signal(false);
    let squeeze = animated_value(1.0);

    let is_connected = move || {
        group
            .map(|g| g.variant.get() == ButtonGroupVariant::Connected)
            .unwrap_or(false)
    };

    effect(move || {
        let target = if props.disabled.get() {
            1.0
        } else if local_pressed.get() {
            if is_connected() { 1.04 } else { 1.08 }
        } else if !is_connected()
            && let Some(g) = group
            && let Some(active_idx) = g.pressed_index.get()
            && active_idx.abs_diff(my_index) == 1
        {
            // M3E Standard ButtonGroup: immediate neighbors yield slightly when an item is pressed.
            0.94
        } else {
            1.0
        };
        if reduce_motion() {
            squeeze.set(target);
        } else {
            squeeze.spring(target, MotionToken::FastSpatial.spring());
        }
    });

    let bg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.12)
        } else if props.selected.get() {
            theme().adaptive(|c| c.secondary_container)
        } else {
            theme().adaptive(|c| c.surface_container)
        }
    };

    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    // Exact half-height (20px) avoids border-radius spring overshoot / corner flicker.
    let radius = move || {
        if props.selected.get() || !is_connected() {
            px(20.0)
        } else {
            px(design(|d| d.shapes.corner(ShapeToken::Small)))
        }
    };

    let set_pressed = move |down: bool| {
        local_pressed.set(down);
        if let Some(g) = group {
            if down {
                g.pressed_index.set(Some(my_index));
            } else if g.pressed_index.get_untracked() == Some(my_index) {
                g.pressed_index.set(None);
            }
        }
    };

    let button = nsh_base::button()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(40.0))
        .px(px(16.0))
        .rounded(radius)
        .bg(bg)
        .text_color(fg)
        .app_class("transition-[colors,border-radius]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .bind_transform(TransformKind::ScaleX, &squeeze)
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.bg(move || state_layer(bg(), fg(), 0.10))
                .outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(|s| s.rounded(px(10.0)))
        .on_press_down(move || {
            if !props.disabled.get_untracked() {
                set_pressed(true);
            }
        })
        .on_press_up(move || set_pressed(false))
        .on_press(move || {
            set_pressed(false);
            cx.emit(ButtonEvent::Press);
        })
        .child(ripple.layer(fg))
        .child(
            // Wrap slot in a plain view so NSH does not forward it to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(props.leading_icon.place(|slot| {
                    slot.size(px(18.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(text(props.label).state_inline_style(|| {
                    design(|d| d.typography.resolve(TypographyToken::LabelLarge).style())
                })),
        );

    ripple.attach(button)
}
