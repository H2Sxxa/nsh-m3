use crate::components::button::ButtonEvent;
use crate::icon;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{Elevation, MotionToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, element::LayoutTransition, prelude::*};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
struct FabMenuContext {
    open: Prop<bool>,
    variant: Prop<FabVariant>,
    count: Rc<Cell<usize>>,
}

/// Size of a Material 3 Floating Action Button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FabSize {
    /// 40dp compact FAB (deprecated in M3 Expressive; prefer `Standard` 56dp).
    Small,
    /// 56dp standard FAB (M3E Small Extended FAB).
    #[default]
    Standard,
    /// 80dp M3 Expressive medium FAB.
    Medium,
    /// 96dp large FAB.
    Large,
}

/// Color mapping of a Material 3 FAB.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FabVariant {
    /// `primaryContainer` / `onPrimaryContainer`.
    #[default]
    Primary,
    /// `secondaryContainer` / `onSecondaryContainer`.
    Secondary,
    /// `tertiaryContainer` / `onTertiaryContainer`.
    Tertiary,
    /// `surfaceContainerHigh` / `primary`.
    Surface,
}

fn fab_colors(variant: FabVariant) -> (AdaptiveColor, AdaptiveColor) {
    match variant {
        FabVariant::Primary => (
            theme().adaptive(|c| c.primary_container),
            theme().adaptive(|c| c.on_primary_container),
        ),
        FabVariant::Secondary => (
            theme().adaptive(|c| c.secondary_container),
            theme().adaptive(|c| c.on_secondary_container),
        ),
        FabVariant::Tertiary => (
            theme().adaptive(|c| c.tertiary_container),
            theme().adaptive(|c| c.on_tertiary_container),
        ),
        FabVariant::Surface => (
            theme().adaptive(|c| c.surface_container_high),
            theme().adaptive(|c| c.primary),
        ),
    }
}

fn fab_close_colors(variant: FabVariant) -> (AdaptiveColor, AdaptiveColor) {
    match variant {
        FabVariant::Primary | FabVariant::Surface => (
            theme().adaptive(|c| c.primary),
            theme().adaptive(|c| c.on_primary),
        ),
        FabVariant::Secondary => (
            theme().adaptive(|c| c.secondary),
            theme().adaptive(|c| c.on_secondary),
        ),
        FabVariant::Tertiary => (
            theme().adaptive(|c| c.tertiary),
            theme().adaptive(|c| c.on_tertiary),
        ),
    }
}

fn fab_metrics(size: FabSize) -> (f32, f32, f32) {
    // (box_size, corner_radius, icon_size)
    match size {
        FabSize::Small => (40.0, 12.0, 20.0),
        FabSize::Standard => (56.0, 16.0, 24.0),
        FabSize::Medium => (80.0, 20.0, 28.0),
        FabSize::Large => (96.0, 28.0, 36.0),
    }
}

/// Properties for [`Fab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FabProps {
    /// Accessible name of the primary action.
    pub accessibility_label: Prop<SharedString>,
    /// Size variant (`small`, `standard`, `medium`, `large`).
    #[prop(default)]
    pub size: Prop<FabSize>,
    /// Color variant (`primary`, `secondary`, `tertiary`, `surface`).
    #[prop(default)]
    pub variant: Prop<FabVariant>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Icon content.
    pub children: Prop<Children>,
}

/// A Material 3 Floating Action Button.
#[component]
pub fn Fab(props: FabProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let ripple = Ripple::new(move || !props.disabled.get());
    let bg = move || fab_colors(props.variant.get()).0;
    let fg = move || fab_colors(props.variant.get()).1;

    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.accessibility_label.get()))
        .size(move || px(fab_metrics(props.size.get()).0))
        .rounded(move || px(fab_metrics(props.size.get()).1))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .items_center()
        .justify_center()
        .bg(bg)
        .text_color(fg)
        .state_inline_style(move || {
            if props.disabled.get() {
                Elevation::Level0.surface_style()
            } else {
                Elevation::Level3.surface_style()
            }
        })
        .app_class("disabled:opacity-40 transition-[colors,border-radius,shadow]")
        .style_with(MotionToken::FastSpatial.transition())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(|s| s.rounded(px(12.0)))
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(ripple.layer(fg))
        .child(
            view()
                .size(move || px(fab_metrics(props.size.get()).2))
                .items_center()
                .justify_center()
                .child(props.children),
        );

    ripple.attach(button)
}

/// Properties for [`ExtendedFab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ExtendedFabProps {
    /// Visible label text.
    pub label: Prop<SharedString>,
    /// Leading icon slot.
    pub icon: Prop<Option<Slot>>,
    /// Size variant (`small`, `standard`, `medium`, `large`).
    #[prop(default = FabSize::Standard)]
    pub size: Prop<FabSize>,
    /// Color variant (`primary`, `secondary`, `tertiary`, `surface`).
    #[prop(default)]
    pub variant: Prop<FabVariant>,
    /// When `false`, collapses the label to a square icon-only FAB (for scroll collapse).
    #[prop(default = true)]
    pub expanded: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A Material 3 Extended FAB supporting smooth spring scroll-collapse via `expanded`.
#[component]
pub fn ExtendedFab(props: ExtendedFabProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let ripple = Ripple::new(move || !props.disabled.get());
    let bg = move || fab_colors(props.variant.get()).0;
    let fg = move || fab_colors(props.variant.get()).1;
    let node = element_ref();

    effect(move || {
        let _ = props.expanded.get();
        if !motion.reduced() {
            node.animate_layout(LayoutTransition::spring(motion.spring(MotionToken::FastSpatial)));
        }
    });

    let label_el = dynamic(move || {
        if !props.expanded.get() {
            return None;
        }
        Some(text(props.label).state_inline_style(move || {
            let token = match props.size.get() {
                FabSize::Small => TypographyToken::LabelLarge,
                FabSize::Standard => TypographyToken::TitleMedium,
                FabSize::Medium => TypographyToken::TitleLarge,
                FabSize::Large => TypographyToken::HeadlineSmall,
            };
            design(|d| d.text_style(token).style())
        }))
    });

    let extended_px = move || match props.size.get() {
        FabSize::Small => 14.0,
        FabSize::Standard => 16.0,
        FabSize::Medium => 26.0,
        FabSize::Large => 28.0,
    };
    let extended_gap = move || match props.size.get() {
        FabSize::Small => 8.0,
        FabSize::Standard => 8.0,
        FabSize::Medium => 12.0,
        FabSize::Large => 16.0,
    };

    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || px(fab_metrics(props.size.get()).0))
        .min_w(move || px(fab_metrics(props.size.get()).0))
        .px(move || px(if props.expanded.get() { extended_px() } else { 0.0 }))
        .gap(move || px(if props.expanded.get() { extended_gap() } else { 0.0 }))
        .rounded(move || px(fab_metrics(props.size.get()).1))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(bg)
        .text_color(fg)
        .state_inline_style(move || {
            if props.disabled.get() {
                Elevation::Level0.surface_style()
            } else {
                Elevation::Level3.surface_style()
            }
        })
        .app_class("disabled:opacity-40 transition-[colors,border-radius,shadow]")
        .style_with(MotionToken::FastSpatial.transition())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(ripple.layer(fg))
        .child(
            // Keep icon slot inside a plain view so NSH does not forward it to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(move || px(if props.expanded.get() { extended_gap() } else { 0.0 }))
                .child(props.icon.place(move |slot| {
                    slot.size(move || px(fab_metrics(props.size.get()).2))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(label_el),
        );

    view().element_ref(&node).child(ripple.attach(button))
}

/// Properties for [`FabMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FabMenuProps {
    /// Whether the secondary actions menu is expanded.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Accessible name for the FAB toggle trigger.
    #[prop(default = SharedString::from("Toggle actions"))]
    pub accessibility_label: Prop<SharedString>,
    /// Color variant for the trigger FAB.
    #[prop(default)]
    pub variant: Prop<FabVariant>,
    /// Optional custom icon when closed (defaults to `+` rotating into `×`).
    pub icon: Prop<Option<Slot>>,
    /// 2–6 [`FabMenuItem`] secondary actions revealed when open.
    pub children: Prop<Children>,
}

/// Events emitted by [`FabMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FabMenuEvent {
    /// User toggled the FAB menu open/closed.
    #[args(open)]
    Toggle(bool),
}

/// An M3 Expressive FAB Menu expanding 2–6 secondary actions above a morphing FAB.
#[component]
pub fn FabMenu(props: FabMenuProps, cx: Scope<FabMenuEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let item_count = Rc::new(Cell::new(0usize));
    provide_context(FabMenuContext {
        open: props.open,
        variant: props.variant,
        count: item_count,
    });
    let rot = animated_value(if props.open.get_untracked() && props.icon.get_untracked().is_none() {
        45.0
    } else {
        0.0
    });
    effect(move || {
        let angle = if props.open.get() && props.icon.get().is_none() {
            45.0
        } else {
            0.0
        };
        if motion.reduced() {
            rot.set(angle);
        } else {
            rot.spring(angle, motion.spring(MotionToken::FastSpatial));
        }
    });

    let ripple = Ripple::new(|| true);
    let bg = move || {
        if props.open.get() {
            fab_close_colors(props.variant.get()).0
        } else {
            fab_colors(props.variant.get()).0
        }
    };
    let fg = move || {
        if props.open.get() {
            fab_close_colors(props.variant.get()).1
        } else {
            fab_colors(props.variant.get()).1
        }
    };

    let trigger_icon = dynamic(move || {
        if props.icon.get().is_some() {
            if props.open.get() {
                Some(icon::draw(icon::outlined::CLOSE).size(px(24.0)).into_element())
            } else {
                None
            }
        } else {
            Some(icon::draw(icon::outlined::ADD).size(px(24.0)).into_element())
        }
    });

    let trigger = nsh_base::button()
        .accessibility_label(move || Some(props.accessibility_label.get()))
        .expanded(move || Some(props.open.get()))
        .size(px(56.0))
        .rounded(move || px(if props.open.get() { 28.0 } else { 16.0 }))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .items_center()
        .justify_center()
        .bg(bg)
        .text_color(fg)
        .state_inline_style(|| Elevation::Level3.surface_style())
        .app_class("transition-[colors,border-radius]")
        .style_with(MotionToken::FastSpatial.transition())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .on_press(move || cx.emit(FabMenuEvent::Toggle(!props.open.get_untracked())))
        .child(ripple.layer(fg))
        .child(
            view()
                .size(px(24.0))
                .items_center()
                .justify_center()
                .bind_rotate(&rot)
                .child(trigger_icon)
                .child(props.icon.place(move |slot| {
                    slot.size(px(24.0))
                        .items_center()
                        .justify_center()
                        .style_when(move || props.open.get(), |s| s.hidden())
                })),
        );

    let items_mounted = signal(props.open.get_untracked());
    let items = when(
        move || props.open.get() || items_mounted.get(),
        move || {
            let progress = animated_value(0.0);
            let slide_y = progress.interpolate(&[0.0, 1.0], &[18.0, 0.0]);
            let scale = progress.interpolate(&[0.0, 1.0], &[0.86, 1.0]);
            let alpha = progress.interpolate(&[0.0, 1.0], &[0.0, 1.0]);

            effect(move || {
                let open = props.open.get();
                if motion.reduced() {
                    progress.set(if open { 1.0 } else { 0.0 });
                    if !open {
                        untracked(|| items_mounted.set(false));
                    }
                } else if items_mounted.get() {
                    if open {
                        progress.spring(1.0, motion.spring(MotionToken::FastSpatial));
                    } else {
                        let exit = progress.spring(0.0, motion.spring(MotionToken::FastEffects));
                        spawn(async move {
                            if exit.await && !props.open.get_untracked() {
                                items_mounted.set(false);
                            }
                        });
                    }
                }
            });

            view()
                .flex_col()
                .items_end()
                .gap(px(8.0))
                .pb(px(12.0))
                .bind_translate_y(&slide_y)
                .bind_transform(TransformKind::Scale, &scale)
                .bind_opacity(&alpha)
                .on_layout(move |_: &Bounds<Points>| items_mounted.set(true))
                .child(props.children)
        },
    );

    view()
        .flex_col()
        .items_end()
        .child(items)
        .child(ripple.attach(trigger))
}

/// Properties for [`FabMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FabMenuItemProps {
    /// Action label text.
    pub label: Prop<SharedString>,
    /// Optional leading icon slot.
    pub icon: Prop<Option<Slot>>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A pill-shaped secondary action inside a [`FabMenu`] with staggered M3E spring entrance.
#[component]
pub fn FabMenuItem(props: FabMenuItemProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let ctx = use_context::<FabMenuContext>();
    let my_index = ctx
        .as_ref()
        .map(|c| {
            let idx = c.count.get();
            c.count.set(idx + 1);
            idx
        })
        .unwrap_or(0);

    let ripple = Ripple::new(move || !props.disabled.get());
    let menu_variant = ctx.as_ref().map(|c| c.variant);
    let bg = move || {
        let v = menu_variant.map(|v| v.get()).unwrap_or_default();
        fab_colors(v).0
    };
    let fg = move || {
        let v = menu_variant.map(|v| v.get()).unwrap_or_default();
        fab_colors(v).1
    };

    let stagger_prog = animated_value(if motion.reduced() { 1.0 } else { 0.0 });
    effect(move || {
        let open = ctx.as_ref().map(|c| c.open.get()).unwrap_or(true);
        if motion.reduced() {
            stagger_prog.set(if open { 1.0 } else { 0.0 });
        } else if open {
            let total = ctx.as_ref().map(|c| c.count.get()).unwrap_or(1).max(1);
            // Bottom-most item (nearest the FAB) springs in first.
            let order_from_bottom = total.saturating_sub(1).saturating_sub(my_index);
            let delay_ms = (order_from_bottom as u64) * 28;
            spawn(async move {
                if delay_ms > 0 {
                    timer(Duration::from_millis(delay_ms)).await;
                }
                if !motion.reduced() {
                    stagger_prog.spring(1.0, motion.spring(MotionToken::FastSpatial));
                }
            });
        } else {
            stagger_prog.spring(0.0, motion.spring(MotionToken::FastEffects));
        }
    });
    let item_y = stagger_prog.interpolate(&[0.0, 1.0], &[14.0, 0.0]);
    let item_scale = stagger_prog.interpolate(&[0.0, 1.0], &[0.88, 1.0]);

    let button = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .h(px(48.0))
        .px(px(20.0))
        .rounded(px(24.0))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(bg)
        .text_color(fg)
        .state_inline_style(|| Elevation::Level2.surface_style())
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .bind_translate_y(&item_y)
        .bind_transform(TransformKind::Scale, &item_scale)
        .bind_opacity(&stagger_prog)
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(ripple.layer(fg))
        .child(
            // Keep icon slot inside a plain view so NSH does not forward it to nsh_base::Button.
            view()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(props.icon.place(|slot| {
                    slot.size(px(20.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(text(props.label).state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::TitleSmall).style())
                })),
        );

    ripple.attach(button)
}
