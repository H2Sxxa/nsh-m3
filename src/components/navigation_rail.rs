use std::{cell::RefCell, rc::Rc};

use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{ColorRole, Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{
    TransformKind,
    element::{LayoutTransition, StyleRefinement},
    prelude::*,
};

/// Vertical alignment of destinations inside a [`NavigationRail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NavigationRailArrangement {
    /// Align destinations to the top below the header (default).
    #[default]
    Top,
    /// Center destinations vertically within the available rail height.
    Center,
    /// Align destinations to the bottom of the rail.
    Bottom,
}

type NavRailItemList = Rc<RefCell<Vec<(ElementRef, Prop<bool>)>>>;

#[derive(Clone)]
struct NavRailContext {
    expanded: Prop<bool>,
    forced_expanded: Option<bool>,
    items: NavRailItemList,
    changed: Signal<u64>,
}

impl NavRailContext {
    fn new(expanded: Prop<bool>, forced_expanded: Option<bool>) -> Self {
        Self {
            expanded,
            forced_expanded,
            items: Rc::new(RefCell::new(Vec::new())),
            changed: signal(0u64),
        }
    }

    fn is_expanded(&self) -> bool {
        self.forced_expanded.unwrap_or_else(|| self.expanded.get())
    }

    fn bump(&self) {
        untracked(|| {
            if let Some(n) = self.changed.try_get() {
                self.changed.try_set(n.wrapping_add(1));
            }
        });
    }
}

/// Events emitted by [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationRailEvent {
    /// Escape, system back, or a press on the backdrop requested dismissal of a modal navigation rail.
    Dismiss,
}

/// Properties for [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailProps {
    /// Expand the rail into an M3 Expressive Expanded Navigation Rail (240dp inline, or modal overlay when `modal` is `true`).
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// Present the expanded state as an M3 Expressive Modal Navigation Rail over content with a dimmed scrim.
    #[prop(default)]
    pub modal: Prop<bool>,
    /// When `modal` is `true`, hide the rail completely while collapsed instead of keeping the 96dp collapsed rail visible.
    #[prop(default)]
    pub hide_on_collapse: Prop<bool>,
    /// Vertical alignment of destinations (`top`, `center`, `bottom`).
    #[prop(default)]
    pub arrangement: Prop<NavigationRailArrangement>,
    /// Background color role, `surfaceContainerLow` (standard) or `surfaceContainer` (modal expanded) by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Optional header slot above destinations (e.g. menu toggle button or FAB).
    pub header: Prop<Option<Slot>>,
    /// Accessible label for the navigation rail.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`NavigationRailItem`] destinations and optional [`NavigationRailSection`] headers.
    pub children: Prop<Children>,
}

/// An M3 Expressive Navigation Rail supporting Standard (inline 96dp collapsed ↔ 240dp expanded)
/// and Modal (leading-edge overlay with scrim, safe-area insets, and optional `hideOnCollapse`) configurations.
#[component]
pub fn NavigationRail(
    props: NavigationRailProps,
    cx: Scope<NavigationRailEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let ctx = NavRailContext::new(props.expanded, None);
    provide_context(ctx.clone());

    let make_sliding_pill = move |rail_ctx: NavRailContext| {
        let active_target = {
            let rail_ctx = rail_ctx.clone();
            move || {
                let _ = rail_ctx.changed.try_get()?;
                let mut found = None;
                for (node, selected) in rail_ctx.items.borrow().iter() {
                    if selected.get() && found.is_none() {
                        found = Some(*node);
                    }
                }
                found
            }
        };
        let is_hidden = {
            let rail_ctx = rail_ctx.clone();
            let active_target = active_target.clone();
            move || !rail_ctx.is_expanded() || active_target().is_none()
        };
        view()
            .absolute()
            .left_0()
            .right_0()
            .h(px(56.0))
            .rounded(px(28.0))
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .follow(active_target)
            .follow_transition(move || {
                (!motion.reduced())
                    .then_some(LayoutTransition::spring(motion.spring(MotionToken::FastSpatial)))
            })
            .style_when(is_hidden, |s| s.hidden())
            .bg(|| theme().adaptive(|c| c.secondary_container))
    };

    let apply_arrangement = move |s: StyleRefinement| match props.arrangement.get() {
        NavigationRailArrangement::Top => s.justify_start(),
        NavigationRailArrangement::Center => s.justify_center(),
        NavigationRailArrangement::Bottom => s.justify_end(),
    };

    if props.modal.get_untracked() {
        let mounted = signal(false);
        let hide_on_collapse = props.hide_on_collapse;

        let inline_collapsed = dynamic(move || {
            if hide_on_collapse.get() {
                return None;
            }
            if props.expanded.get() || mounted.get() {
                // Keep the 96dp slot reserved behind the modal scrim so the layout grid does not shift.
                return Some(
                    view()
                        .w(px(96.0))
                        .flex_shrink_0()
                        .accessibility_elements_hidden(true)
                        .into_element(),
                );
            }
            let collapsed_ctx = NavRailContext::new(props.expanded, Some(false));
            provide_context(collapsed_ctx);
            Some(
                view()
                    .role(AccessibilityRole::Navigation)
                    .optional_label(props.accessibility_label)
                    .flex_col()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .w(px(96.0))
                    .px(px(12.0))
                    .py(px(16.0))
                    .gap(px(16.0))
                    .bg(move || {
                        props
                            .container_color
                            .get()
                            .unwrap_or(ColorRole::SurfaceContainerLow)
                            .resolve()
                    })
                    .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                    .transition_colors()
                    .style_with(MotionToken::DefaultEffects.transition())
                    .child(
                        props
                            .header
                            .place(|slot| slot.flex_col().items_center().gap(px(8.0)).pb(px(8.0))),
                    )
                    .child(
                        view()
                            .relative()
                            .flex_1()
                            .flex_col()
                            .gap(px(4.0))
                            .style_with(apply_arrangement)
                            .child(props.children),
                    )
                    .into_element(),
            )
        });

        let modal_overlay = when(
            move || props.expanded.get() || mounted.get(),
            move || {
                let modal_ctx = NavRailContext::new(props.expanded, Some(true));
                provide_context(modal_ctx.clone());
                let slide = animated_value(0.0);
                let fade = animated_value(0.0);
                let width = || (window().width.0 - 56.0).clamp(220.0, 360.0);
                let distance = animated_value(width());
                effect(move || distance.set(width()));
                let offset = slide.interpolate(&[0.0, 1.0], &[-1.0, 0.0]).mul(&distance);

                effect(move || {
                    let open = props.expanded.get();
                    if motion.reduced() {
                        slide.set(if open { 1.0 } else { 0.0 });
                        fade.set(if open { 1.0 } else { 0.0 });
                        if !open {
                            untracked(|| mounted.set(false));
                        }
                    } else if mounted.get() {
                        if open {
                            slide.spring(1.0, motion.spring(MotionToken::DefaultSpatial));
                            fade.spring(1.0, motion.spring(MotionToken::DefaultEffects));
                        } else {
                            let exit = slide.spring(0.0, motion.spring(MotionToken::FastSpatial));
                            fade.spring(0.0, motion.spring(MotionToken::FastEffects));
                            spawn(async move {
                                if exit.await
                                    && mounted.try_get().is_some()
                                    && !props.expanded.get_untracked()
                                {
                                    mounted.try_set(false);
                                }
                            });
                        }
                    }
                });

                let dismiss = move || {
                    if props.expanded.get_untracked() {
                        cx.emit(NavigationRailEvent::Dismiss);
                    }
                };

                let backdrop = overlay()
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                    .bind_opacity(&fade)
                    .on_press(dismiss);

                let panel = overlay()
                    .role(AccessibilityRole::Navigation)
                    .optional_label(props.accessibility_label)
                    .left_0()
                    .top_0()
                    .bottom(|| (keyboard_height() - safe_area().bottom).max(Points::ZERO))
                    .w(move || px(width()))
                    .pt_safe_area()
                    .pl_safe_area()
                    .pb_safe_area()
                    .flex_col()
                    .rounded_r(px(design(|d| d.shapes.corner(ShapeToken::Large))))
                    .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                    .overflow_hidden()
                    .bg(move || {
                        props
                            .container_color
                            .get()
                            .unwrap_or(ColorRole::SurfaceContainer)
                            .resolve()
                    })
                    .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                    .state_inline_style(|| Elevation::Level2.surface_style())
                    .transition_colors()
                    .style_with(MotionToken::DefaultEffects.transition())
                    .bind_translate_x(&offset)
                    .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                    .child(
                        view()
                            .flex_1()
                            .min_h(px(0.0))
                            .flex_col()
                            .px(px(16.0))
                            .py(px(16.0))
                            .gap(px(16.0))
                            .child(props.header.place(|slot| {
                                slot.flex_col().items_start().gap(px(8.0)).pb(px(8.0))
                            }))
                            .child(
                                scroll().flex_1().min_h(px(0.0)).child(
                                    view()
                                        .relative()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .style_with(apply_arrangement)
                                        .child(make_sliding_pill(modal_ctx))
                                        .child(props.children),
                                ),
                            ),
                    );

                nsh_base::dialog()
                    .label(move || {
                        props
                            .accessibility_label
                            .get()
                            .unwrap_or_else(|| SharedString::from("Navigation"))
                    })
                    .status_bar_translucent(true)
                    .animation(nsh_core::ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_swipe(false)
                    .close_on_backdrop_press(false)
                    .auto_focus(true)
                    .on_cancel(dismiss)
                    .child(backdrop)
                    .child(panel)
            },
        );

        return view()
            .flex_shrink_0()
            .child(inline_collapsed)
            .child(modal_overlay)
            .into_element();
    }

    let rail_ref = element_ref();
    let initialized = std::cell::Cell::new(false);

    effect(move || {
        let _ = props.expanded.get();
        if initialized.get() && !motion.reduced() {
            rail_ref.animate_layout(LayoutTransition::spring(
                motion.spring(MotionToken::DefaultSpatial),
            ));
        } else {
            initialized.set(true);
        }
    });

    view()
        .element_ref(&rail_ref)
        .role(AccessibilityRole::Navigation)
        .optional_label(props.accessibility_label)
        .flex_col()
        .flex_shrink_0()
        .overflow_hidden()
        .w(move || px(if props.expanded.get() { 240.0 } else { 96.0 }))
        .px(px(12.0))
        .py(px(16.0))
        .gap(px(16.0))
        .bg(move || {
            props
                .container_color
                .get()
                .unwrap_or(ColorRole::SurfaceContainerLow)
                .resolve()
        })
        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .child(props.header.place(move |slot| {
            slot.flex_col()
                .gap(px(8.0))
                .pb(px(8.0))
                .style_with(move |s| {
                    if props.expanded.get() {
                        s.items_start()
                    } else {
                        s.items_center()
                    }
                })
        }))
        .child(
            view()
                .relative()
                .flex_1()
                .flex_col()
                .gap(px(4.0))
                .style_with(apply_arrangement)
                .child(make_sliding_pill(ctx))
                .child(props.children),
        )
        .into_element()
}

/// Properties for [`NavigationRailSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailSectionProps {
    /// Section heading displayed when the parent [`NavigationRail`] is expanded.
    pub label: Prop<SharedString>,
}

/// An M3 Expressive section header inside a [`NavigationRail`].
/// Renders a title in expanded mode and collapses to a subtle divider in collapsed mode.
#[component]
pub fn NavigationRailSection(props: NavigationRailSectionProps) -> impl IntoElement {
    let ctx = use_context::<NavRailContext>();
    let rail_expanded = ctx.as_ref().map(|c| (c.expanded, c.forced_expanded));
    let expanded = move || {
        rail_expanded
            .map(|(prop, forced)| forced.unwrap_or_else(|| prop.get()))
            .unwrap_or(false)
    };

    dynamic(move || {
        if expanded() {
            Some(
                view()
                    .w_full()
                    .px(px(16.0))
                    .pt(px(12.0))
                    .pb(px(4.0))
                    .child(
                        text(props.label)
                            .number_of_lines(1)
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| d.text_style(TypographyToken::TitleSmall).style())
                            }),
                    )
                    .into_element(),
            )
        } else {
            Some(
                view()
                    .w_full()
                    .py(px(8.0))
                    .items_center()
                    .accessibility_elements_hidden(true)
                    .child(
                        view()
                            .w(px(32.0))
                            .h(px(1.0))
                            .bg(|| theme().adaptive(|c| c.outline_variant)),
                    )
                    .into_element(),
            )
        }
    })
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
    /// Optional numeric badge count (e.g. unread items).
    pub badge_count: Prop<Option<u32>>,
    /// Show a small dot badge when `badgeCount` is not set.
    #[prop(default)]
    pub badge_dot: Prop<bool>,
}

/// A destination inside a [`NavigationRail`], adapting automatically between collapsed and expanded layouts.
#[component]
pub fn NavigationRailItem(
    props: NavigationRailItemProps,
    cx: Scope<ButtonEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let ctx = use_context::<NavRailContext>();
    let rail_expanded = ctx.as_ref().map(|c| (c.expanded, c.forced_expanded));
    let item_ref = element_ref();
    if let Some(rail) = ctx {
        rail.items.borrow_mut().push((item_ref, props.selected));
        let rail_mount = rail.clone();
        effect(move || {
            untracked(|| rail_mount.bump());
        });
        cleanup(move || {
            rail.items.borrow_mut().retain(|(node, _)| *node != item_ref);
            rail.bump();
        });
    }

    let expanded = move || {
        rail_expanded
            .map(|(prop, forced)| forced.unwrap_or_else(|| prop.get()))
            .unwrap_or(false)
    };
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
        if motion.reduced() {
            scale_x.set(if on { 1.0 } else { 0.2 });
            alpha.set(if on { 1.0 } else { 0.0 });
        } else {
            scale_x.spring(if on { 1.0 } else { 0.2 }, motion.spring(MotionToken::FastSpatial));
            alpha.spring(if on { 1.0 } else { 0.0 }, motion.spring(MotionToken::FastEffects));
        }
    });

    let fg = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let make_icon_badge = move || {
        dynamic(move || {
            if expanded() {
                return None;
            }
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

    let make_trailing_badge = move || {
        dynamic(move || {
            if !expanded() {
                return None;
            }
            if let Some(count) = props.badge_count.get() {
                let text_val = if count > 999 {
                    SharedString::from("999+")
                } else {
                    SharedString::from(count.to_string())
                };
                Some(
                    view()
                        .flex_shrink_0()
                        .h(px(20.0))
                        .min_w(px(20.0))
                        .px(px(6.0))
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
                        .flex_shrink_0()
                        .size(px(8.0))
                        .rounded_full()
                        .bg(|| theme().adaptive(|c| c.error)),
                )
            } else {
                None
            }
        })
    };

    let button = nsh_base::button()
        .group()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .w_full()
        .opacity(move || if props.disabled.get() { 0.38 } else { 1.0_f32 })
        .bg(AdaptiveColor::TRANSPARENT)
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .style_with(move |s| {
            if expanded() {
                s.flex_row()
                    .items_center()
                    .h(px(56.0))
                    .px(px(16.0))
                    .gap(px(12.0))
                    .rounded(px(28.0))
                    .text_color(fg())
            } else {
                s.flex_col()
                    .items_center()
                    .justify_center()
                    .min_h(px(64.0))
                    .pt(px(6.0))
                    .pb(px(4.0))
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
                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10)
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
                        s.size(px(24.0))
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
                        .style_with(MotionToken::FastEffects.transition())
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
                                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                        }),
                )
                .child(
                    view()
                        .relative()
                        .size(px(24.0))
                        .items_center()
                        .justify_center()
                        .child(props.icon.place(|slot| slot.size(px(24.0))))
                        .child(make_icon_badge()),
                ),
        )
        .child(
            text(props.label)
                .number_of_lines(1)
                .style_when(expanded, |s| s.flex_1().min_w(px(0.0)))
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
        )
        .child(make_trailing_badge());

    view().element_ref(&item_ref).w_full().child(ripple.attach(button))
}
