use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Item orientation inside an M3 Expressive [`NavigationBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NavigationBarLayout {
    /// Classic vertical stack (icon above label).
    #[default]
    Vertical,
    /// M3 Expressive compact horizontal item (icon beside label in a pill).
    Horizontal,
}

#[derive(Clone, Copy)]
struct NavBarContext(Prop<NavigationBarLayout>);

/// Properties for [`NavigationBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationBarProps {
    /// Item layout (`vertical` or M3E `horizontal`).
    #[prop(default)]
    pub layout: Prop<NavigationBarLayout>,
    /// Accessible label for the navigation bar.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// 3–5 [`NavigationBarItem`] destinations.
    pub children: Prop<Children>,
}

/// An M3 Expressive bottom navigation bar supporting vertical or horizontal items and spring active indicators.
#[component]
pub fn NavigationBar(props: NavigationBarProps) -> impl IntoElement {
    provide_context(NavBarContext(props.layout));

    view()
        .role(AccessibilityRole::Navigation)
        .optional_label(props.accessibility_label)
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .bg(|| theme().adaptive(|c| c.surface_container))
        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
        .transition_colors()
        .ease_spring(MotionToken::DefaultEffects.spring())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_around()
                .w_full()
                .min_h(move || {
                    px(match props.layout.get() {
                        NavigationBarLayout::Vertical => 80.0,
                        NavigationBarLayout::Horizontal => 64.0,
                    })
                })
                .px(px(8.0))
                .py(px(8.0))
                .gap(px(4.0))
                .child(props.children),
        )
}

/// Properties for [`NavigationBarItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationBarItemProps {
    /// Destination label.
    pub label: Prop<SharedString>,
    /// Destination icon slot.
    pub icon: Prop<Option<Slot>>,
    /// Whether this destination is active.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional numeric badge count.
    pub badge_count: Prop<Option<u32>>,
    /// Show a small dot badge when `badgeCount` is not set.
    #[prop(default)]
    pub badge_dot: Prop<bool>,
}

/// A destination inside a [`NavigationBar`] with a spring-expanding M3E active indicator pill.
#[component]
pub fn NavigationBarItem(
    props: NavigationBarItemProps,
    cx: Scope<ButtonEvent>,
) -> impl IntoElement {
    let ctx = use_context::<NavBarContext>();
    let horizontal = move || {
        ctx.map(|c| c.0.get() == NavigationBarLayout::Horizontal)
            .unwrap_or(false)
    };
    let ripple = Ripple::new(move || !props.disabled.get());

    let scale_x = animated_value(if props.selected.get_untracked() {
        1.0
    } else {
        0.2
    });
    let alpha = animated_value(if props.selected.get_untracked() {
        1.0
    } else {
        0.0
    });

    effect(move || {
        let on = props.selected.get();
        if reduce_motion() {
            scale_x.set(if on { 1.0 } else { 0.2 });
            alpha.set(if on { 1.0 } else { 0.0 });
        } else {
            scale_x.spring(if on { 1.0 } else { 0.2 }, MotionToken::FastSpatial.spring());
            alpha.spring(if on { 1.0 } else { 0.0 }, MotionToken::FastEffects.spring());
        }
    });

    let icon_fg = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };
    let label_fg = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.secondary)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let make_badge = move || {
        dynamic(move || {
            if let Some(count) = props.badge_count.get() {
                let text_val = if count > 999 {
                    SharedString::from("999+")
                } else {
                    SharedString::from(count.to_string())
                };
                Some(
                    view()
                        .absolute()
                        .top(px(-4.0))
                        .right(px(-8.0))
                        .h(px(16.0))
                        .min_w(px(16.0))
                        .px(px(4.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .bg(|| theme().adaptive(|c| c.error))
                        .text_color(|| theme().adaptive(|c| c.on_error))
                        .child(text(text_val).state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::LabelSmall).style())
                        })),
                )
            } else if props.badge_dot.get() {
                Some(
                    view()
                        .absolute()
                        .top(px(-1.0))
                        .right(px(-2.0))
                        .size(px(6.0))
                        .rounded_full()
                        .bg(|| theme().adaptive(|c| c.error)),
                )
            } else {
                None
            }
        })
    };

    let make_indicator = move || {
        view()
            .absolute()
            .inset_0()
            .rounded_full()
            .pointer_events(PointerEvents::None)
            .bg(|| theme().adaptive(|c| c.secondary_container))
            .bind_transform(TransformKind::ScaleX, &scale_x)
            .bind_opacity(&alpha)
    };

    let make_state_layer = move || {
        view()
            .absolute()
            .inset_0()
            .rounded_full()
            .pointer_events(PointerEvents::None)
            .bg(AdaptiveColor::TRANSPARENT)
            .transition_colors()
            .ease_spring(MotionToken::FastEffects.spring())
            .group_hover(|s| {
                s.bg(move || {
                    if props.disabled.get() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        state_layer(AdaptiveColor::TRANSPARENT, icon_fg(), 0.08)
                    }
                })
            })
            .group_active(|s| {
                s.bg(move || {
                    if props.disabled.get() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        state_layer(AdaptiveColor::TRANSPARENT, icon_fg(), 0.12)
                    }
                })
            })
    };

    let button = nsh_base::button()
        .group()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .flex_1()
        .items_center()
        .justify_center()
        .py(px(6.0))
        .px(px(4.0))
        .bg(AdaptiveColor::TRANSPARENT)
        .focus_visible(|s| {
            s.rounded_full()
                .outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(dynamic(move || {
            if horizontal() {
                Some(
                    view()
                        .relative()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .h(px(40.0))
                        .px(px(16.0))
                        .gap(px(8.0))
                        .rounded_full()
                        .overflow_hidden()
                        .child(make_indicator())
                        .child(make_state_layer())
                        .child(ripple.layer(icon_fg))
                        .child(
                            view()
                                .relative()
                                .size(px(22.0))
                                .items_center()
                                .justify_center()
                                .text_color(icon_fg)
                                .child(props.icon.place(|slot| slot.size(px(22.0))))
                                .child(make_badge()),
                        )
                        .child(
                            text(props.label)
                                .number_of_lines(1)
                                .text_color(icon_fg)
                                .state_inline_style(move || {
                                    let selected = props.selected.get();
                                    design(|d| {
                                        if selected {
                                            d.selected_text_style(TypographyToken::LabelMedium)
                                        } else {
                                            d.text_style(TypographyToken::LabelMedium)
                                        }
                                        .style()
                                    })
                                }),
                        )
                        .into_element(),
                )
            } else {
                Some(
                    view()
                        .flex_col()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            view()
                                .relative()
                                .w(px(64.0))
                                .h(px(32.0))
                                .rounded_full()
                                .items_center()
                                .justify_center()
                                .child(make_indicator())
                                .child(make_state_layer())
                                .child(
                                    view()
                                        .relative()
                                        .size(px(24.0))
                                        .items_center()
                                        .justify_center()
                                        .text_color(icon_fg)
                                        .child(props.icon.place(|slot| slot.size(px(22.0))))
                                        .child(make_badge()),
                                ),
                        )
                        .child(
                            text(props.label)
                                .number_of_lines(1)
                                .text_color(label_fg)
                                .state_inline_style(move || {
                                    let selected = props.selected.get();
                                    design(|d| {
                                        if selected {
                                            d.selected_text_style(TypographyToken::LabelMedium)
                                        } else {
                                            d.text_style(TypographyToken::LabelMedium)
                                        }
                                        .style()
                                    })
                                }),
                        )
                        .into_element(),
                )
            }
        }));

    ripple.attach(button)
}
