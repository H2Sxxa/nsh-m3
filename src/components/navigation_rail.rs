use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{ColorRole, MotionToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, element::LayoutTransition, prelude::*};

#[derive(Clone, Copy)]
struct NavRailContext {
    expanded: Prop<bool>,
    items: Signal<Vec<(ElementRef, Prop<bool>)>>,
}

/// Properties for [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailProps {
    /// Expand the rail into an M3 Expressive `ExpandedNavigationRail` (240dp wide with horizontal pill items).
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// Background color role, `surfaceContainerLow` by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Optional header slot above destinations (e.g. expand toggle button or FAB).
    pub header: Prop<Option<Slot>>,
    /// Accessible label for the navigation rail.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`NavigationRailItem`] destinations.
    pub children: Prop<Children>,
}

/// An M3 Expressive Navigation Rail that smoothly toggles between collapsed (80dp) and expanded (240dp) modes,
/// with a vertically sliding spring highlight pill in expanded mode.
#[component]
pub fn NavigationRail(props: NavigationRailProps) -> impl IntoElement {
    let items = signal(Vec::<(ElementRef, Prop<bool>)>::new());
    provide_context(NavRailContext {
        expanded: props.expanded,
        items,
    });
    let rail_ref = element_ref();
    let initialized = std::cell::Cell::new(false);

    effect(move || {
        let _ = props.expanded.get();
        if initialized.get() && !reduce_motion() {
            rail_ref.animate_layout(LayoutTransition::spring(MotionToken::DefaultSpatial.spring()));
        } else {
            initialized.set(true);
        }
    });

    let active_target = move || {
        items.with(|list| {
            list.iter()
                .find(|(_, selected)| selected.get())
                .map(|(node, _)| *node)
        })
    };

    let sliding_pill = view()
        .absolute()
        .left_0()
        .right_0()
        .h(px(48.0))
        .rounded(px(24.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(active_target)
        .follow_transition(move || {
            (!reduce_motion()).then_some(LayoutTransition::spring(MotionToken::FastSpatial.spring()))
        })
        .style_when(
            move || !props.expanded.get() || active_target().is_none(),
            |s| s.hidden(),
        )
        .bg(|| theme().adaptive(|c| c.secondary_container));

    view()
        .element_ref(&rail_ref)
        .role(AccessibilityRole::Navigation)
        .optional_label(props.accessibility_label)
        .flex_col()
        .flex_shrink_0()
        .overflow_hidden()
        .w(move || px(if props.expanded.get() { 240.0 } else { 80.0 }))
        .px(px(12.0))
        .py(px(12.0))
        .gap(px(12.0))
        .bg(move || {
            props
                .container_color
                .get()
                .unwrap_or(ColorRole::SurfaceContainerLow)
                .resolve()
        })
        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
        .transition_colors()
        .ease_spring(MotionToken::DefaultEffects.spring())
        .child(
            props
                .header
                .place(|slot| slot.flex_col().items_start().gap(px(8.0)).pb(px(4.0))),
        )
        .child(
            view()
                .relative()
                .flex_col()
                .gap(px(4.0))
                .child(sliding_pill)
                .child(props.children),
        )
}

/// Properties for [`NavigationRailItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailItemProps {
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
}

/// A destination inside a [`NavigationRail`], adapting automatically between collapsed and expanded layouts.
#[component]
pub fn NavigationRailItem(
    props: NavigationRailItemProps,
    cx: Scope<ButtonEvent>,
) -> impl IntoElement {
    let ctx = use_context::<NavRailContext>();
    let item_ref = element_ref();
    if let Some(rail) = ctx {
        let selected = props.selected;
        rail.items.update(|list| list.push((item_ref, selected)));
        cleanup(move || {
            rail.items.update(|list| list.retain(|(node, _)| *node != item_ref));
        });
    }

    let expanded = move || ctx.map(|c| c.expanded.get()).unwrap_or(false);
    let ripple = Ripple::new(move || expanded() && !props.disabled.get());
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

    let fg = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let button = nsh_base::button()
        .group()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .w_full()
        .bg(AdaptiveColor::TRANSPARENT)
        .transition_colors()
        .ease_spring(MotionToken::FastEffects.spring())
        .style_with(move |s| {
            if expanded() {
                s.flex_row()
                    .items_center()
                    .h(px(48.0))
                    .px(px(16.0))
                    .gap(px(12.0))
                    .rounded(px(24.0))
                    .text_color(fg())
            } else {
                s.flex_col()
                    .items_center()
                    .justify_center()
                    .py(px(6.0))
                    .gap(px(4.0))
                    .rounded(px(0.0))
                    .text_color(fg())
            }
        })
        .hover(|s| {
            s.bg(move || {
                if expanded() && !props.disabled.get() {
                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
        })
        .active(|s| {
            s.bg(move || {
                if expanded() && !props.disabled.get() {
                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.12)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
        })
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(dynamic(move || expanded().then(|| ripple.layer(fg))))
        .child(
            view()
                .relative()
                .items_center()
                .justify_center()
                .rounded_full()
                .style_with(move |s| {
                    if expanded() {
                        s.size(px(22.0))
                    } else {
                        s.w(px(56.0)).h(px(32.0))
                    }
                })
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .pointer_events(PointerEvents::None)
                        .bg(move || {
                            if expanded() {
                                AdaptiveColor::TRANSPARENT
                            } else {
                                theme().adaptive(|c| c.secondary_container)
                            }
                        })
                        .bind_transform(TransformKind::ScaleX, &scale_x)
                        .bind_opacity(&alpha),
                )
                .child(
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
                                if !expanded() && !props.disabled.get() {
                                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                        })
                        .group_active(|s| {
                            s.bg(move || {
                                if !expanded() && !props.disabled.get() {
                                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.12)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                        }),
                )
                .child(props.icon.place(|slot| slot.size(px(22.0)))),
        )
        .child(
            text(props.label)
                .number_of_lines(1)
                .state_inline_style(move || {
                    let token = if expanded() {
                        TypographyToken::LabelLarge
                    } else {
                        TypographyToken::LabelMedium
                    };
                    let selected = props.selected.get();
                    design(|d| {
                        if selected {
                            d.selected_text_style(token)
                        } else {
                            d.text_style(token)
                        }
                        .style()
                    })
                }),
        );

    view().element_ref(&item_ref).w_full().child(ripple.attach(button))
}
