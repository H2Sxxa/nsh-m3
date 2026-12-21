use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;
use std::time::Duration;

/// Properties for [`Snackbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SnackbarProps {
    /// Whether the snackbar is visible.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Brief message displayed in the snackbar.
    pub message: Prop<SharedString>,
    /// Optional single-action button label.
    pub action_label: Prop<Option<SharedString>>,
    /// Show a trailing close icon button.
    #[prop(default)]
    pub closeable: Prop<bool>,
    /// Optional auto-dismiss delay in milliseconds (e.g. `4000`). Omit to stay open until dismissed.
    pub duration_ms: Prop<Option<u32>>,
}

/// Events emitted by [`Snackbar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SnackbarEvent {
    /// The action button was pressed.
    Action,
    /// The close button was pressed or auto-dismiss timer elapsed.
    Dismiss,
}

/// A Material 3 snackbar providing brief feedback at the bottom of the screen.
#[component]
pub fn Snackbar(props: SnackbarProps, cx: Scope<SnackbarEvent>) -> impl IntoElement {
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let progress = animated_value(0.0);
            let swipe_x = animated_value(0.0);
            let slide_y = progress.interpolate(&[0.0, 1.0], &[24.0, 0.0]);
            let generation = std::rc::Rc::new(std::cell::Cell::new(0u64));

            effect({
                let generation = std::rc::Rc::clone(&generation);
                move || {
                    let open = props.open.get();
                    let duration = props.duration_ms.get();
                    let gen_id = generation.get().wrapping_add(1);
                    generation.set(gen_id);

                    if open
                        && let Some(ms) = duration
                        && ms > 0
                    {
                        let generation = std::rc::Rc::clone(&generation);
                        spawn(async move {
                            timer(Duration::from_millis(u64::from(ms))).await;
                            if generation.get() == gen_id && props.open.get_untracked() {
                                cx.emit(SnackbarEvent::Dismiss);
                            }
                        });
                    }

                if reduce_motion() {
                    progress.set(if open { 1.0 } else { 0.0 });
                    if !open {
                        untracked(|| mounted.set(false));
                    }
                } else if mounted.get() {
                    if open {
                        progress.spring(1.0, MotionToken::DefaultSpatial.spring());
                    } else {
                        let exit = progress.spring(0.0, MotionToken::FastEffects.spring());
                        spawn(async move {
                            if exit.await && !props.open.get_untracked() {
                                mounted.set(false);
                            }
                        });
                    }
                }
                }
            });

            let action_btn = dynamic(move || {
                let label = props.action_label.get()?;
                let a11y_label = label.clone();
                let ink = || theme().adaptive(|c| c.inverse_primary);
                Some(
                    nsh_base::button()
                        .accessibility_label(move || Some(a11y_label.clone()))
                        .px(px(12.0))
                        .h(px(36.0))
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::Full))))
                        .items_center()
                        .justify_center()
                        .text_color(ink)
                        .hover(|s| {
                            s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.08))
                        })
                        .on_press(move || cx.emit(SnackbarEvent::Action))
                        .child(text(label.clone()).state_inline_style(|| {
                            design(|d| d.typography.resolve(TypographyToken::LabelLarge).style())
                        })),
                )
            });

            let close_btn = dynamic(move || {
                if !props.closeable.get() {
                    return None;
                }
                let ink = || theme().adaptive(|c| c.inverse_on_surface);
                Some(
                    nsh_base::button()
                        .accessibility_label("Dismiss")
                        .size(px(36.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .text_color(ink)
                        .hover(|s| {
                            s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.08))
                        })
                        .on_press(move || cx.emit(SnackbarEvent::Dismiss))
                        .child(icon::draw(icon::outlined::CLOSE).size(px(20.0))),
                )
            });

            overlay()
                .bottom(px(24.0))
                .left_0()
                .right_0()
                .items_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(
                    view()
                        .min_w(px(288.0))
                        .max_w(px(560.0))
                        .min_h(px(48.0))
                        .mx(px(16.0))
                        .pl(px(16.0))
                        .pr(px(8.0))
                        .py(px(6.0))
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall))))
                        .bg(|| theme().adaptive(|c| c.inverse_surface))
                        .text_color(|| theme().adaptive(|c| c.inverse_on_surface))
                        .state_inline_style(|| Elevation::Level3.surface_style())
                        .bind_opacity(&progress)
                        .bind_translate_x(&swipe_x)
                        .bind_translate_y(&slide_y)
                        .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                        .claim_touches(TouchClaim::on_move().ask(|req: &ClaimRequest| {
                            let d = req.event.gesture.delta;
                            if d.x.0.abs() > d.y.0.abs() && d.x.0.abs() > 4.0 {
                                req.claim();
                            }
                        }))
                        .keep_touches(true)
                        .on_responder_move(move |e: &ResponderEvent| {
                            swipe_x.set(e.gesture.delta.x.0);
                        })
                        .on_responder_release(move |e: &ResponderEvent| {
                            let dx = e.gesture.delta.x.0;
                            let vx = e.gesture.vx;
                            if dx.abs() > 72.0 || vx.abs() > 360.0 {
                                cx.emit(SnackbarEvent::Dismiss);
                            } else if reduce_motion() {
                                swipe_x.set(0.0);
                            } else {
                                swipe_x.spring(0.0, MotionToken::FastSpatial.spring());
                            }
                        })
                        .on_responder_terminate(move |_: &ResponderEvent| {
                            if reduce_motion() {
                                swipe_x.set(0.0);
                            } else {
                                swipe_x.spring(0.0, MotionToken::FastSpatial.spring());
                            }
                        })
                        .child(
                            text(props.message)
                                .flex_1()
                                .min_w(px(0.0))
                                .state_inline_style(|| {
                                    design(|d| {
                                        d.typography.resolve(TypographyToken::BodyMedium).style()
                                    })
                                }),
                        )
                        .child(action_btn)
                        .child(close_btn),
                )
        },
    )
}
