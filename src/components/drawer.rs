#![allow(deprecated)]

use crate::theme::{ColorRole, DrawerDefaults, MotionToken, ShapeToken, design, theme};
use nsh_core::prelude::*;

/// A controlled navigation drawer.
///
/// **Deprecated:** Material 3 Expressive recommends [`crate::NavigationRail`]
/// (`expanded` / `modal`) instead of a navigation drawer.
#[deprecated(
    since = "0.3.2",
    note = "Material 3 Expressive recommends NavigationRail (expanded/modal) instead."
)]
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrawerProps {
    /// Background role, surfaceContainerLow by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Corner role for the exposed edge.
    pub shape: Prop<Option<ShapeToken>>,
    /// Exact corner radius in logical pixels.
    pub radius: Prop<Option<f32>>,
    /// Show the drawer over the current screen.
    pub open: Prop<bool>,
    /// Accessible name of the panel.
    pub accessibility_label: Prop<SharedString>,
    /// Panel content, usually a sidebar.
    pub children: Prop<Children>,
}

/// Requests from a modal drawer.
///
/// **Deprecated:** Material 3 Expressive recommends [`crate::NavigationRailEvent`] instead.
#[deprecated(
    since = "0.3.2",
    note = "Material 3 Expressive recommends NavigationRail (expanded/modal) instead."
)]
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// Escape, system back, or a press on the backdrop requested dismissal.
    Dismiss,
}

/// A left-edge modal panel with native focus handling and a dimmed backdrop.
///
/// **Deprecated:** Material 3 Expressive no longer recommends the navigation drawer.
/// Use [`crate::NavigationRail`] with `expanded` / `modal` instead.
#[deprecated(
    since = "0.3.2",
    note = "Material 3 Expressive recommends NavigationRail (expanded/modal) instead."
)]
#[allow(deprecated)]
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    // Keep the modal and its focus scope alive until the exit spring settles.
    let mounted = signal(false);
    when(
        move || props.open.get() || mounted.get(),
        move || {
            let slide = animated_value(0.0);
            let fade = animated_value(0.0);
            let width = || (window().width.0 - 56.0).clamp(0.0, 320.0);
            let distance = animated_value(width());
            effect(move || distance.set(width()));
            let offset = slide.interpolate(&[0.0, 1.0], &[-1.0, 0.0]).mul(&distance);
            effect(move || {
                let open = props.open.get();
                if reduce_motion() {
                    slide.set(if open { 1.0 } else { 0.0 });
                    fade.set(if open { 1.0 } else { 0.0 });
                    if !open {
                        untracked(|| mounted.set(false));
                    }
                } else if mounted.get() {
                    // AndroidX NavigationDrawer uses different springs for entry and exit.
                    if open {
                        slide.spring(1.0, MotionToken::DefaultSpatial.spring());
                        fade.spring(1.0, MotionToken::DefaultEffects.spring());
                    } else {
                        let exit = slide.spring(0.0, MotionToken::FastSpatial.spring());
                        fade.spring(0.0, MotionToken::FastEffects.spring());
                        spawn(async move {
                            if exit.await && !props.open.get_untracked() {
                                mounted.set(false);
                            }
                        });
                    }
                }
            });
            let dismiss = move || {
                if props.open.get_untracked() {
                    cx.emit(DrawerEvent::Dismiss);
                }
            };
            let backdrop = overlay()
                .inset_0()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                .bind_opacity(&fade)
                .on_press(dismiss);
            let options = computed(move || {
                let mut drawer = design(|d| d.components.drawer.unwrap_or_default());
                drawer.merge(DrawerDefaults {
                    container_color: props.container_color.get(),
                    shape: props.shape.get(),
                    radius: props.radius.get(),
                });
                drawer
            });
            let panel = overlay()
                .left_0()
                .top_0()
                .bottom(|| (keyboard_height() - safe_area().bottom).max(Points::ZERO))
                .w(move || px(width()))
                .pt_safe_area()
                .pl_safe_area()
                .pb_safe_area()
                .flex_col()
                .rounded_r(move || {
                    let drawer = options.get();
                    let shape = drawer.shape.unwrap_or(ShapeToken::ExtraLarge);
                    px(drawer
                        .radius
                        .unwrap_or_else(|| design(|d| d.shapes.corner(shape)))
                        .max(0.0))
                })
                .overflow_hidden()
                .bg(move || {
                    options
                        .get()
                        .container_color
                        .unwrap_or(ColorRole::SurfaceContainerLow)
                        .resolve()
                })
                .text_color(|| theme().adaptive(|c| c.on_surface))
                .transition_colors()
                .ease_spring(MotionToken::DefaultEffects.spring())
                .bind_translate_x(&offset)
                .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                .child(props.children);
            nsh_base::dialog()
                .label(props.accessibility_label)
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
    )
}
