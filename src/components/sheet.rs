use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

mod detents;
pub use detents::SheetDetent;

/// Events emitted by [`SideSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SheetEvent {
    /// Escape, system back, close button, or backdrop press requested dismissal.
    Dismiss,
}

/// Events emitted by [`BottomSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BottomSheetEvent {
    /// Escape, system back, a downward swipe, or backdrop press requested dismissal.
    Dismiss,
    /// A user interaction settled at a different index in the original detents array.
    #[args(index)]
    DetentChange(u32),
}

/// Properties for [`BottomSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BottomSheetProps {
    /// Show the bottom sheet.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Modal presentation with dimmed scrim (`true` by default). When `false`, renders as an inline standard sheet.
    #[prop(default = true)]
    pub modal: Prop<bool>,
    /// Show the Material drag handle pill at the top (`true` by default).
    #[prop(default = true)]
    pub show_handle: Prop<bool>,
    /// Snap heights. Omit for a content-sized sheet with pull-to-dismiss.
    /// With detents the sheet scrolls its children; pass content, not a nested vertical scroll.
    #[prop(default)]
    pub detents: Prop<Vec<SheetDetent>>,
    /// Index in `detents` on each open (default 0).
    #[prop(default)]
    pub initial_detent: Prop<u32>,
    /// Optional sheet title.
    pub title: Prop<Option<SharedString>>,
    /// Accessible name of the sheet.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Sheet content.
    pub children: Prop<Children>,
}

/// Extra solid skirt below the bottom edge of a modal bottom sheet so upward
/// rubber-band dragging and spring overshoot never expose a transparent gap.
const BOTTOM_SHEET_SKIRT: f32 = 96.0;
/// Asymptotic cap for upward rubber-band drag distance (always well below `BOTTOM_SHEET_SKIRT`).
const BOTTOM_SHEET_MAX_UPWARD_PULL: f32 = 48.0;

/// A Material 3 Standard or Modal Bottom Sheet with spring slide animation.
#[component]
pub fn BottomSheet(props: BottomSheetProps, cx: Scope<BottomSheetEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let is_modal = props.modal.get_untracked();
            let handle_pill = move || {
                if !props.show_handle.get() {
                    return None;
                }
                Some(
                    view()
                        .w(px(32.0))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(|| theme().adaptive(|c| c.on_surface_variant).opacity(0.4)),
                )
            };
            let handle_row = move || {
                handle_pill().map(|pill| {
                    view()
                        .w_full()
                        .py(px(16.0))
                        .items_center()
                        .justify_center()
                        .child(pill)
                })
            };

            let title_el = move || {
                let title = props.title.get()?;
                Some(
                    text(title)
                        .px(px(24.0))
                        .pb(px(12.0))
                        .text_color(|| theme().adaptive(|c| c.on_surface))
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::TitleLarge).style())
                        }),
                )
            };

            let slide = animated_value(0.0);
            let drag_y = animated_value(0.0);
            let fade = animated_value(0.0);
            let distance = animated_value(320.0);
            let offset_y = slide
                .interpolate(&[0.0, 1.0], &[1.0, 0.0])
                .mul(&distance)
                .add(&drag_y);

            effect(move || {
                let open = props.open.get();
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
                        let exit = slide.spring(0.0, motion.spring(MotionToken::DefaultEffects));
                        fade.spring(0.0, motion.spring(MotionToken::FastEffects));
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
                    cx.emit(BottomSheetEvent::Dismiss);
                }
            };

            let stops = computed(move || detents::Stops::resolve(props.detents.get()));
            let expandable = computed(move || stops.with(|s| !s.is_empty()));
            let sheet_card = dynamic(move || {
                let card = view()
                    .w_full()
                    .flex_col()
                    .when(is_modal, |v| {
                        v.pb(px(BOTTOM_SHEET_SKIRT)).mb(px(-BOTTOM_SHEET_SKIRT))
                    })
                    .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                    .bg(|| theme().adaptive(|c| c.surface_container_low))
                    .text_color(|| theme().adaptive(|c| c.on_surface))
                    .state_inline_style(|| Elevation::Level1.surface_style())
                    .bind_translate_y(&offset_y)
                    .on_layout(move |bounds: &Bounds<Points>| {
                        let visible_h = if is_modal {
                            (bounds.size.height.0 - BOTTOM_SHEET_SKIRT).max(160.0)
                        } else {
                            bounds.size.height.0.max(160.0)
                        };
                        // Slide slightly past the laid-out height so the top edge clears the viewport cleanly on dismiss.
                        distance.set(visible_h + 24.0);
                        if !mounted.get_untracked() {
                            mounted.set(true);
                        }
                    });
                let body = view()
                    .flex_col()
                    .when(is_modal, |v| {
                        v.pl_safe_area_plus(px(24.0))
                            .pr_safe_area_plus(px(24.0))
                            .pb_safe_area_plus(px(24.0))
                    })
                    .when(!is_modal, |v| v.px(px(24.0)).pb(px(24.0)))
                    // Defer placement until the previous body's region has released the children
                    // when switching between a scrolling and a content-sized sheet.
                    .child(dynamic(move || props.children));
                if expandable.get() {
                    let sheet = detents::SnapSheet::new(
                        stops,
                        props.open,
                        props.initial_detent,
                        cx,
                        motion,
                    );
                    return sheet
                        .card(card, is_modal)
                        .child(dynamic(move || {
                            handle_pill().map(|pill| sheet.handle(pill))
                        }))
                        .child(dynamic(title_el))
                        .child(sheet.scroll(body));
                }
                card.max_w(px(640.0))
                    .rounded_t(move || px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
                    // Pull-down gesture on the sheet/handle to dismiss with rubber-band resistance.
                    .claim_touches(TouchClaim::on_move().ask(|req: &ClaimRequest| {
                        let d = req.event.gesture.delta;
                        if d.y.0.abs() > d.x.0.abs() && d.y.0.abs() > 4.0 {
                            req.claim();
                        }
                    }))
                    .keep_touches(true)
                    .on_responder_move(move |e: &ResponderEvent| {
                        let dy = e.gesture.delta.y.0;
                        // Downward 1:1 follow; upward asymptotic rubber-band bounded well inside the skirt.
                        let clamped = if dy < 0.0 {
                            if is_modal {
                                let d = -dy;
                                -(1.0 - 1.0 / (0.55 * d / BOTTOM_SHEET_MAX_UPWARD_PULL + 1.0))
                                    * BOTTOM_SHEET_MAX_UPWARD_PULL
                            } else {
                                0.0
                            }
                        } else {
                            dy
                        };
                        drag_y.set(clamped);
                    })
                    .on_responder_release(move |e: &ResponderEvent| {
                        let dy = e.gesture.delta.y.0;
                        let vy = e.gesture.vy;
                        if dy > 80.0 || vy > 420.0 {
                            dismiss();
                        } else if motion.reduced() {
                            drag_y.set(0.0);
                        } else {
                            drag_y.spring(0.0, motion.spring(MotionToken::FastSpatial));
                        }
                    })
                    .on_responder_terminate(move |_: &ResponderEvent| {
                        if motion.reduced() {
                            drag_y.set(0.0);
                        } else {
                            drag_y.spring(0.0, motion.spring(MotionToken::FastSpatial));
                        }
                    })
                    .child(dynamic(handle_row))
                    .child(dynamic(title_el))
                    .child(body)
            });

            if is_modal {
                let backdrop = overlay()
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                    .bind_opacity(&fade)
                    .on_press(dismiss);

                nsh_base::dialog()
                    .label(move || {
                        props
                            .accessibility_label
                            .get()
                            .or_else(|| props.title.get())
                            .unwrap_or_else(|| SharedString::from("Bottom sheet"))
                    })
                    .status_bar_translucent(true)
                    .animation(nsh_core::ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_swipe(false)
                    .close_on_backdrop_press(false)
                    .auto_focus(true)
                    .on_cancel(dismiss)
                    .child(backdrop)
                    .child(
                        overlay()
                            .inset_0()
                            .justify_end()
                            .items_center()
                            .overflow_hidden()
                            .pointer_events(PointerEvents::BoxNone)
                            .child(sheet_card),
                    )
                    .into_element()
            } else {
                sheet_card.into_element()
            }
        },
    )
}

/// Properties for [`SideSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideSheetProps {
    /// Show the side sheet.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Modal presentation with dimmed scrim (`true` by default). When `false`, renders inline.
    #[prop(default = true)]
    pub modal: Prop<bool>,
    /// Sheet header title.
    pub title: Prop<Option<SharedString>>,
    /// Optional leading header affordance (e.g. a back button for nested side sheet navigation).
    pub leading: Prop<Option<Slot>>,
    /// Optional footer action buttons slot.
    pub actions: Prop<Option<Slot>>,
    /// Panel width in logical pixels (default `360`).
    #[prop(default = 360.0)]
    pub width: Prop<f32>,
    /// Accessible name of the side sheet.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Side sheet body content.
    pub children: Prop<Children>,
}

/// A Material 3 Standard or Modal Side Sheet sliding in from the trailing edge.
#[component]
pub fn SideSheet(props: SideSheetProps, cx: Scope<SheetEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let slide = animated_value(0.0);
            let fade = animated_value(0.0);
            let width_fn = move || props.width.get().clamp(256.0, (window().width.0 - 72.0).max(256.0));
            let distance = animated_value(width_fn());
            effect(move || distance.set(width_fn()));
            let offset_x = slide.interpolate(&[0.0, 1.0], &[1.0, 0.0]).mul(&distance);

            effect(move || {
                let open = props.open.get();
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
                        let exit = slide.spring(0.0, motion.spring(MotionToken::DefaultEffects));
                        fade.spring(0.0, motion.spring(MotionToken::FastEffects));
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
                    cx.emit(SheetEvent::Dismiss);
                }
            };

            let header = view()
                .flex_row()
                .items_center()
                .justify_between()
                .pl(px(24.0))
                .pr(px(16.0))
                .py(px(16.0))
                .gap(px(12.0))
                .child(props.leading.place(|slot| slot.flex_shrink_0()))
                .child(
                    text(move || props.title.get().unwrap_or_default())
                        .flex_1()
                        .min_w(px(0.0))
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::TitleLarge).style())
                        }),
                )
                .child(
                    nsh_base::button()
                        .accessibility_label("Close")
                        .size(px(40.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .transition_colors()
                        .style_with(MotionToken::FastEffects.transition())
                        .hover(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.08,
                                )
                            })
                        })
                        .active(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.10,
                                )
                            })
                        })
                        .focus_visible(|s| {
                            s.outline(px(3.0))
                                .outline_offset(px(2.0))
                                .outline_color(|| theme().adaptive(|c| c.secondary))
                        })
                        .on_press(dismiss)
                        .child(icon::draw(icon::outlined::CLOSE).size(px(24.0))),
                );

            let is_modal = props.modal.get_untracked();
            let panel = view()
                .flex_col()
                .w(move || px(width_fn()))
                .h_full()
                .when(is_modal, |v| {
                    v.pt_safe_area()
                        .pr_safe_area()
                        .pb_safe_area()
                        .rounded_l(move || px(design(|d| d.shapes.corner(ShapeToken::Large))))
                        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                        .bg(|| theme().adaptive(|c| c.surface_container_low))
                        .state_inline_style(|| Elevation::Level1.surface_style())
                })
                .when(!is_modal, |v| {
                    v.bg(|| theme().adaptive(|c| c.surface))
                        .border_l_1()
                        .border_color(|| theme().adaptive(|c| c.outline_variant))
                        .state_inline_style(|| Elevation::Level0.surface_style())
                })
                .overflow_hidden()
                .text_color(|| theme().adaptive(|c| c.on_surface))
                .bind_translate_x(&offset_x)
                .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                .child(header)
                .child(
                    scroll()
                        .flex_1()
                        .min_h(px(0.0))
                        .child(view().flex_col().px(px(24.0)).pb(px(20.0)).child(props.children)),
                )
                .child(props.actions.place(|slot| {
                    slot.flex_row()
                        .items_center()
                        .justify_start()
                        .gap(px(8.0))
                        .px(px(24.0))
                        .py(px(16.0))
                        .border_t_1()
                        .border_color(|| theme().adaptive(|c| c.outline_variant))
                }));

            if is_modal {
                let backdrop = overlay()
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                    .bind_opacity(&fade)
                    .on_press(dismiss);

                nsh_base::dialog()
                    .label(move || {
                        props
                            .accessibility_label
                            .get()
                            .or_else(|| props.title.get())
                            .unwrap_or_else(|| SharedString::from("Side sheet"))
                    })
                    .status_bar_translucent(true)
                    .animation(nsh_core::ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_swipe(false)
                    .close_on_backdrop_press(false)
                    .auto_focus(true)
                    .on_cancel(dismiss)
                    .child(backdrop)
                    .child(overlay().right_0().top_0().bottom_0().child(panel))
                    .into_element()
            } else {
                panel.into_element()
            }
        },
    )
}
