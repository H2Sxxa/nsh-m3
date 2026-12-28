use crate::components::button::{ButtonSize, ButtonVariant};
use crate::icon;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{Elevation, MotionToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

/// Properties for [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitButtonProps {
    /// Primary action button label.
    pub label: Prop<SharedString>,
    /// Optional leading icon on the primary action button.
    pub leading_icon: Prop<Option<Slot>>,
    /// Visual emphasis (`filled`, `tonal`, `elevated`, or `outlined`).
    #[prop(default = ButtonVariant::Filled)]
    pub variant: Prop<ButtonVariant>,
    /// M3E button size (`extraSmall`..`extraLarge`).
    #[prop(default = ButtonSize::Small)]
    pub size: Prop<ButtonSize>,
    /// Whether the secondary menu is open (rotates the trailing chevron 180 degrees).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Disable both segments.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for the trailing dropdown toggle button.
    pub toggle_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitButtonEvent {
    /// Primary action segment was pressed.
    Press,
    /// Trailing dropdown toggle segment was pressed.
    Toggle,
}

fn metrics(size: ButtonSize) -> (f32, f32, f32, f32, f32, TypographyToken) {
    // (height, padding_x, trailing_w, icon_size, pressed_radius, typography)
    match size {
        ButtonSize::ExtraSmall => (32.0, 12.0, 32.0, 20.0, 8.0, TypographyToken::LabelLarge),
        ButtonSize::Small => (40.0, 16.0, 40.0, 20.0, 8.0, TypographyToken::LabelLarge),
        ButtonSize::Medium => (56.0, 24.0, 48.0, 24.0, 12.0, TypographyToken::TitleMedium),
        ButtonSize::Large => (96.0, 48.0, 72.0, 32.0, 16.0, TypographyToken::HeadlineSmall),
        ButtonSize::ExtraLarge => (136.0, 64.0, 96.0, 40.0, 16.0, TypographyToken::HeadlineLarge),
        ButtonSize::Custom(h) => {
            let h = h.max(24.0);
            (
                h,
                (h * 0.4).round(),
                h,
                (h * 0.45).round(),
                (h * 0.2).round().clamp(6.0, 16.0),
                TypographyToken::LabelLarge,
            )
        }
    }
}

/// An M3 Expressive SplitButton combining a primary action with a trailing menu toggle button.
#[component]
pub fn SplitButton(props: SplitButtonProps, cx: Scope<SplitButtonEvent>) -> impl IntoElement {
    let chevron_rot = animated_value(if props.open.get_untracked() {
        180.0
    } else {
        0.0
    });

    effect(move || {
        let angle = if props.open.get() { 180.0 } else { 0.0 };
        if reduce_motion() {
            chevron_rot.set(angle);
        } else {
            chevron_rot.spring(angle, MotionToken::FastSpatial.spring());
        }
    });

    let bg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.12)
        } else {
            match props.variant.get() {
                ButtonVariant::Filled => theme().adaptive(|c| c.primary),
                ButtonVariant::Tonal => theme().adaptive(|c| c.secondary_container),
                ButtonVariant::Elevated => theme().adaptive(|c| c.surface_container_low),
                ButtonVariant::Outlined | ButtonVariant::Text => AdaptiveColor::TRANSPARENT,
            }
        }
    };

    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else {
            match props.variant.get() {
                ButtonVariant::Filled => theme().adaptive(|c| c.on_primary),
                ButtonVariant::Tonal => theme().adaptive(|c| c.on_secondary_container),
                ButtonVariant::Elevated | ButtonVariant::Outlined | ButtonVariant::Text => {
                    theme().adaptive(|c| c.primary)
                }
            }
        }
    };

    let leading_ripple = Ripple::new(move || !props.disabled.get());
    let trailing_ripple = Ripple::new(move || !props.disabled.get());

    let leading = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .h(move || px(metrics(props.size.get()).0))
        .pl(move || px(metrics(props.size.get()).1))
        .pr(move || px(metrics(props.size.get()).1 * 0.85))
        .rounded_l(move || px(metrics(props.size.get()).0 * 0.5))
        .rounded_r(px(4.0))
        .bg(bg)
        .text_color(fg)
        .style_with(move |s| {
            if props.variant.get() == ButtonVariant::Outlined {
                s.border_1()
                    .border_color(theme().adaptive(|c| c.outline))
            } else {
                s
            }
        })
        .state_inline_style(move || {
            if props.variant.get() == ButtonVariant::Elevated && !props.disabled.get() {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .app_class("transition-[colors,border-radius]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(|s| {
            s.rounded_l(move || px(metrics(props.size.get()).4))
                .rounded_r(move || px(metrics(props.size.get()).4))
        })
        .on_press(move || cx.emit(SplitButtonEvent::Press))
        .child(leading_ripple.layer_corners(fg, move || {
            if leading_ripple.pressed() {
                Corners::all(px(metrics(props.size.get()).4))
            } else {
                let half = px(metrics(props.size.get()).0 * 0.5);
                Corners {
                    top_left: half,
                    bottom_left: half,
                    top_right: px(4.0),
                    bottom_right: px(4.0),
                }
            }
        }))
        .child(
            // Keep slot inside a plain view so NSH does not forward it to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(props.leading_icon.place(move |slot| {
                    let icon_sz = move || px(metrics(props.size.get()).3);
                    slot.size(icon_sz)
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(text(props.label).state_inline_style(move || {
                    let token = metrics(props.size.get()).5;
                    design(|d| d.text_style(token).style())
                })),
        );

    let trailing = nsh_base::button()
        .disabled(props.disabled)
        .expanded(move || Some(props.open.get()))
        .accessibility_label(move || {
            props
                .toggle_label
                .get()
                .or_else(|| Some(SharedString::from("More options")))
        })
        .items_center()
        .justify_center()
        .h(move || px(metrics(props.size.get()).0))
        .w(move || px(metrics(props.size.get()).2))
        .style_with(move |s| {
            let half = px(metrics(props.size.get()).0 * 0.5);
            let s = if props.open.get() {
                s.rounded(half)
            } else {
                s.rounded_r(half).rounded_l(px(4.0))
            };
            if props.variant.get() == ButtonVariant::Outlined {
                s.border_1()
                    .border_color(theme().adaptive(|c| c.outline))
            } else {
                s
            }
        })
        .bg(bg)
        .text_color(fg)
        .state_inline_style(move || {
            if props.variant.get() == ButtonVariant::Elevated && !props.disabled.get() {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .app_class("transition-[colors,border-radius]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(|s| {
            s.rounded_l(move || px(metrics(props.size.get()).4))
                .rounded_r(move || px(metrics(props.size.get()).4))
        })
        .on_press(move || cx.emit(SplitButtonEvent::Toggle))
        .child(trailing_ripple.layer_corners(fg, move || {
            if trailing_ripple.pressed() {
                Corners::all(px(metrics(props.size.get()).4))
            } else {
                let half = px(metrics(props.size.get()).0 * 0.5);
                if props.open.get() {
                    Corners::all(half)
                } else {
                    Corners {
                        top_left: px(4.0),
                        bottom_left: px(4.0),
                        top_right: half,
                        bottom_right: half,
                    }
                }
            }
        }))
        .child(
            view()
                .items_center()
                .justify_center()
                .bind_rotate(&chevron_rot)
                .child(
                    icon::draw(icon::outlined::KEYBOARD_ARROW_DOWN)
                        .size(move || px(metrics(props.size.get()).3)),
                ),
        );

    view()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .child(leading_ripple.attach(leading))
        .child(trailing_ripple.attach(trailing))
}
