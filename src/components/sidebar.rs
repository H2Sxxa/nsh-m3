use std::f32::consts::FRAC_PI_4;

use crate::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

/// Content of a navigation sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct SidebarProps {
    /// Fixed content above the scrollable destinations.
    pub header: Prop<Option<Slot>>,
    /// Groups and individual destinations.
    pub children: Prop<Children>,
}

/// A navigation surface with a fixed header and independently scrolling items.
#[component]
pub fn Sidebar(props: SidebarProps) -> impl IntoElement {
    view()
        .flex_col()
        .w(px(256.0))
        .flex_shrink_0()
        .p(px(12.0))
        .gap(px(12.0))
        .bg(|| theme().adaptive(|c| c.surface_container_low))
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
    /// Whether the destinations are visible on first mount.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Destinations indented below the heading.
    pub children: Prop<Children>,
}

/// A section that keeps its expansion state across destination changes.
#[component]
pub fn SidebarGroup(props: SidebarGroupProps) -> impl IntoElement {
    let expanded = signal(untracked(|| props.default_expanded.get()));
    let ink = || theme().adaptive(|c| c.on_surface_variant);
    let trigger = navigation_button(props.label, || AdaptiveColor::TRANSPARENT, ink)
        .expanded(move || Some(expanded.get()))
        .on_press(move || expanded.set(!expanded.get_untracked()))
        .child(text(props.label).flex_1())
        .child(
            view()
                .size(px(8.0))
                .border_r(px(2.0))
                .border_b(px(2.0))
                .border_color(ink)
                .rotate(move || {
                    radians(if expanded.get() {
                        FRAC_PI_4
                    } else {
                        -FRAC_PI_4
                    })
                }),
        );
    nsh_base::collapsible()
        .open(expanded)
        .reveal(true)
        .reveal_spring(MotionToken::DefaultEffects.spring())
        .child(trigger)
        .content(
            view()
                .flex_col()
                .pl(px(12.0))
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
    let container = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.secondary_container)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let ink = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };
    // Keep the slot on a plain view so NSH does not forward it to the base button.
    let content = view()
        .flex_1()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(props.icon.place(|slot| {
            slot.size(px(20.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
        }))
        .child(text(props.label).flex_1());
    navigation_button(props.label, container, ink)
        .selected(props.selected)
        .disabled(props.disabled)
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(content)
}

fn navigation_button(
    label: Prop<SharedString>,
    container: impl Fn() -> AdaptiveColor + Copy + 'static,
    ink: impl Fn() -> AdaptiveColor + Copy + 'static,
) -> nsh_base::ButtonElement {
    let ripple = Ripple::new(|| true);
    let button = nsh_base::button()
        .accessibility_label(move || label.get())
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .px(px(16.0))
        .min_h(px(44.0))
        .rounded_full()
        .bg(container)
        .text_color(ink)
        .state_inline_style(|| {
            design(|d| d.typography.resolve(TypographyToken::LabelLarge).style())
        })
        .app_class("focus-visible:outline-2 disabled:opacity-40 transition-colors")
        .outline_color(|| theme().adaptive(|c| c.primary))
        .ease_spring(MotionToken::DefaultEffects.spring())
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
        .child(ripple.layer(ink));
    ripple.attach(button)
}
