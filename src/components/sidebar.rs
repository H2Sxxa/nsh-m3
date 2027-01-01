use nsh_core::{TransformKind, TransformOrigin};

use crate::ButtonEvent;
use crate::icon;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{ColorRole, MotionToken, SidebarDefaults, TypographyToken, design, theme};
use nsh_core::prelude::*;

const INDICATOR_COLLAPSED_SCALE: f32 = 0.16;

fn defaults() -> SidebarDefaults {
    design(|d| d.components.sidebar.unwrap_or_default())
}

/// Content of a navigation sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct SidebarProps {
    /// Background role, surfaceContainerLow by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Fixed content above the scrollable destinations.
    pub header: Prop<Option<Slot>>,
    /// Groups and individual destinations.
    pub children: Prop<Children>,
}

/// A navigation surface with a fixed header and independently scrolling items.
///
/// Designed for desktop and hierarchical multi-group navigation trees (via [`SidebarGroup`]).
/// For standard Material 3 Expressive primary app navigation across breakpoints, prefer [`crate::NavigationRail`].
#[component]
pub fn Sidebar(props: SidebarProps) -> impl IntoElement {
    view()
        .flex_col()
        .w(px(256.0))
        .flex_shrink_0()
        .px(px(10.0))
        .py(px(8.0))
        .gap(px(12.0))
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(move || {
            props
                .container_color
                .get()
                .or(defaults().container_color)
                .unwrap_or(ColorRole::SurfaceContainerLow)
                .resolve()
        })
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .child(props.header.place(|header| header))
        .child(
            scroll()
                .min_h(px(0.0))
                .flex_1()
                .child(view().flex_col().gap(px(4.0)).child(props.children)),
        )
}

/// Properties of a collapsible navigation section.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct SidebarGroupProps {
    /// Visible heading and accessible name.
    pub label: Prop<SharedString>,
    /// Optional leading icon for the section.
    pub icon: Prop<Option<Slot>>,
    /// Opacity of the expanded heading's state layer, from zero to one.
    pub expanded_opacity: Prop<Option<f32>>,
    /// Whether a destination inside this group is currently selected.
    /// Highlights the heading (`primary` ink when expanded; soft `secondaryContainer` pill when collapsed).
    #[prop(default)]
    pub active: Prop<bool>,
    /// Whether the destinations are visible on first mount.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Destinations indented below the heading.
    pub children: Prop<Children>,
}

/// A section that keeps its expansion state across destination changes.
#[component]
pub fn SidebarGroup(props: SidebarGroupProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let expanded = signal(untracked(|| props.default_expanded.get()));
    let ink = move || {
        if props.active.get() {
            if expanded.get() {
                theme().adaptive(|c| c.primary)
            } else {
                theme().adaptive(|c| c.on_secondary_container)
            }
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };
    let rotation = animated_value(if expanded.get_untracked() {
        0.0
    } else {
        -90.0
    });
    effect(move || {
        let angle = if expanded.get() { 0.0 } else { -90.0 };
        if motion.reduced() {
            rotation.set(angle);
        } else {
            rotation.spring(angle, motion.spring(MotionToken::FastSpatial));
        }
    });
    let container = move || {
        if expanded.get() {
            let opacity = props
                .expanded_opacity
                .get()
                .or(defaults().expanded_opacity)
                .unwrap_or(0.0);
            if opacity > 0.0 {
                ink().opacity(opacity.clamp(0.0, 1.0))
            } else {
                AdaptiveColor::TRANSPARENT
            }
        } else if props.active.get() {
            theme().adaptive(|c| c.secondary_container).opacity(0.65)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let trigger = navigation_button(
        props.label,
        None,
        props.active,
        ink,
        container,
        Ripple::new(|| true),
    )
        .expanded(move || Some(expanded.get()))
        .on_press(move || expanded.set(!expanded.get_untracked()))
        .child(navigation_label(props.label, props.icon))
        .child(
            view()
                .items_center()
                .justify_center()
                .bind_rotate(&rotation)
                .child(icon::draw(icon::outlined::KEYBOARD_ARROW_DOWN).size(px(20.0))),
        );
    nsh_base::collapsible()
        .flex_shrink_0()
        .open(expanded)
        .reveal(move || !motion.reduced())
        // Use critically damped FastEffects spring so open/close feel symmetric and never overshoot
        // or shift the enclosing Sidebar scroll offset.
        .reveal_spring(move || Some(motion.spring(MotionToken::FastEffects)))
        .child(trigger)
        .content(
            view()
                .flex_col()
                .pl(px(18.0))
                .gap(px(4.0))
                .child(props.children),
        )
}

/// Properties of a sidebar destination.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct SidebarItemProps {
    /// Visible destination and accessible name.
    pub label: Prop<SharedString>,
    /// Optional leading icon.
    pub icon: Prop<Option<Slot>>,
    /// Selected destination background role.
    pub active_indicator_color: Prop<Option<ColorRole>>,
    /// Selected destination icon and label role.
    pub active_content_color: Prop<Option<ColorRole>>,
    /// Whether this destination is current.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Prevent activation.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A destination whose selection and routing belong to the application.
#[component]
pub fn SidebarItem(props: SidebarItemProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let selected = props.selected.get_untracked();
    let stretch = animated_value(if selected {
        1.0
    } else {
        INDICATOR_COLLAPSED_SCALE
    });
    let opacity = animated_value(if selected { 1.0 } else { 0.0 });
    let ripple = Ripple::new(|| true);
    let press_origin = ripple.press_origin();
    effect(move || {
        let selected = props.selected.get();
        let width = if selected {
            1.0
        } else {
            INDICATOR_COLLAPSED_SCALE
        };
        let alpha = if selected { 1.0 } else { 0.0 };
        if motion.reduced() {
            stretch.set(width);
            opacity.set(alpha);
        } else {
            stretch.spring(width, motion.spring(MotionToken::DefaultSpatial));
            opacity.spring(alpha, motion.spring(MotionToken::FastEffects));
        }
    });
    // Animate only the pill. The text, icon and hit target keep their size.
    let fill = move || {
        props
            .active_indicator_color
            .get()
            .or(defaults().active_indicator_color)
            .unwrap_or(ColorRole::SecondaryContainer)
            .resolve()
    };
    let selected_ink = move || {
        props
            .active_content_color
            .get()
            .or(defaults().active_content_color)
            .unwrap_or(ColorRole::OnSecondaryContainer)
            .resolve()
    };
    let indicator = view()
        .absolute()
        .inset_0()
        .rounded_full()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(fill)
        .group_hover(|s| s.bg(move || state_layer(fill(), selected_ink(), 0.08)))
        .group_focus_visible(|s| s.bg(move || state_layer(fill(), selected_ink(), 0.10)))
        .group_active(|s| {
            s.bg(move || {
                if motion.reduced() {
                    state_layer(fill(), selected_ink(), 0.10)
                } else {
                    fill()
                }
            })
        })
        .bind_transform(TransformKind::ScaleX, &stretch)
        .bind_opacity(&opacity)
        .style_with(move |style| {
            let x = press_origin
                .get()
                .map_or(DefiniteLength::Fraction(Percentage(0.5)), |origin| {
                    DefiniteLength::Absolute(AbsoluteLength::Points(origin.x))
                });
            style.transform_origin(TransformOrigin {
                x,
                y: DefiniteLength::Fraction(Percentage(0.5)),
                z: Points::ZERO,
            })
        });
    let ink = move || {
        if props.selected.get() {
            selected_ink()
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };
    navigation_button(
        props.label,
        Some(indicator.into_element()),
        props.selected,
        ink,
        || AdaptiveColor::TRANSPARENT,
        ripple,
    )
    .selected(props.selected)
    .disabled(props.disabled)
    .on_press(move || cx.emit(ButtonEvent::Press))
    .child(navigation_label(props.label, props.icon))
}

fn navigation_label(label: Prop<SharedString>, icon: Prop<Option<Slot>>) -> impl IntoElement {
    // Keep the slot on a plain view so NSH does not forward it to the base button.
    view()
        .flex_1()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(icon.place(|slot| {
            slot.size(px(22.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
        }))
        .child(text(label).flex_1())
}

fn navigation_button(
    label: Prop<SharedString>,
    indicator: Option<AnyElement>,
    selected: Prop<bool>,
    ink: impl Fn() -> AdaptiveColor + Copy + 'static,
    container: impl Fn() -> AdaptiveColor + Copy + 'static,
    ripple: Ripple,
) -> nsh_base::ButtonElement {
    let button = nsh_base::button()
        .group()
        .accessibility_label(move || label.get())
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .px(px(16.0))
        .min_h(px(52.0))
        .rounded_full()
        .bg(container)
        .text_color(ink)
        .state_inline_style(move || {
            let is_selected = selected.get();
            design(|d| {
                if is_selected {
                    d.selected_text_style(TypographyToken::LabelLarge)
                } else {
                    d.text_style(TypographyToken::LabelLarge)
                }
                .style()
            })
        })
        .app_class("focus-visible:outline-2 disabled:opacity-40 transition-colors")
        .outline_color(|| theme().adaptive(|c| c.primary))
        .style_with(MotionToken::DefaultEffects.transition())
        .hover(|s| s.bg(move || state_layer(container(), ink(), 0.08)))
        .focus_visible(|s| s.bg(move || state_layer(container(), ink(), 0.10)))
        .active(|s| {
            s.bg(move || {
                if ripple.enabled() {
                    container()
                } else {
                    state_layer(container(), ink(), 0.10)
                }
            })
        })
        .disabled_style(|s| s.bg(container))
        .child(indicator)
        .child(ripple.layer(ink));
    ripple.attach(button)
}
