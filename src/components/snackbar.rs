use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{prelude::*, time::Instant};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// Material 3 tonal palette for [`Snackbar`] and [`SnackbarHost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SnackbarTone {
    /// Standard Material 3 high-contrast inverse surface (`inverseSurface`).
    #[default]
    Inverse,
    /// Primary tonal container (`primaryContainer`).
    Primary,
    /// Secondary tonal container (`secondaryContainer`).
    Secondary,
    /// Tertiary tonal container (`tertiaryContainer`).
    Tertiary,
    /// Error tonal container (`errorContainer`).
    Error,
    /// Elevated neutral surface (`surfaceContainerHigh`).
    Surface,
}

impl SnackbarTone {
    fn bg(self) -> AdaptiveColor {
        let t = theme();
        match self {
            Self::Inverse => t.adaptive(|c| c.inverse_surface),
            Self::Primary => t.adaptive(|c| c.primary_container),
            Self::Secondary => t.adaptive(|c| c.secondary_container),
            Self::Tertiary => t.adaptive(|c| c.tertiary_container),
            Self::Error => t.adaptive(|c| c.error_container),
            Self::Surface => t.adaptive(|c| c.surface_container_high),
        }
    }

    fn fg(self) -> AdaptiveColor {
        let t = theme();
        match self {
            Self::Inverse => t.adaptive(|c| c.inverse_on_surface),
            Self::Primary => t.adaptive(|c| c.on_primary_container),
            Self::Secondary => t.adaptive(|c| c.on_secondary_container),
            Self::Tertiary => t.adaptive(|c| c.on_tertiary_container),
            Self::Error => t.adaptive(|c| c.on_error_container),
            Self::Surface => t.adaptive(|c| c.on_surface),
        }
    }

    fn action(self) -> AdaptiveColor {
        let t = theme();
        match self {
            Self::Inverse => t.adaptive(|c| c.inverse_primary),
            Self::Primary => t.adaptive(|c| c.primary),
            Self::Secondary => t.adaptive(|c| c.secondary),
            Self::Tertiary => t.adaptive(|c| c.tertiary),
            Self::Error => t.adaptive(|c| c.error),
            Self::Surface => t.adaptive(|c| c.primary),
        }
    }
}

/// Viewport anchor for [`SnackbarHost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SnackbarPlacement {
    /// Bottom center (Material 3 default).
    #[default]
    BottomCenter,
    /// Bottom right (common for desktop apps).
    BottomRight,
    /// Bottom left.
    BottomLeft,
    /// Top center.
    TopCenter,
    /// Top right.
    TopRight,
    /// Top left.
    TopLeft,
}

impl SnackbarPlacement {
    fn is_top(self) -> bool {
        matches!(self, Self::TopCenter | Self::TopRight | Self::TopLeft)
    }
}

/// Properties for [`Snackbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SnackbarProps {
    /// Whether the snackbar is visible.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Brief message displayed in the snackbar.
    pub message: Prop<SharedString>,
    /// Material 3 tonal surface (`inverse` by default).
    #[prop(default)]
    pub tone: Prop<SnackbarTone>,
    /// Optional single-action button label.
    pub action_label: Prop<Option<SharedString>>,
    /// Show a trailing close icon button.
    #[prop(default)]
    pub closeable: Prop<bool>,
    /// Stack the action row below the message (M3 two-line / longer-action layout).
    #[prop(default)]
    pub stacked: Prop<bool>,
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

fn snackbar_surface(
    message: impl Fn() -> SharedString + Copy + 'static,
    tone: impl Fn() -> SnackbarTone + Copy + 'static,
    action_label: impl Fn() -> Option<SharedString> + Copy + 'static,
    closeable: impl Fn() -> bool + Copy + 'static,
    stacked: impl Fn() -> bool + Copy + 'static,
    on_action: impl Fn() + Copy + 'static,
    on_dismiss: impl Fn() + Copy + 'static,
) -> View {
    let action_btn = dynamic(move || {
        let label = action_label()?;
        let a11y_label = label.clone();
        let ink = move || tone().action();
        Some(
            nsh_base::button()
                .accessibility_label(move || Some(a11y_label.clone()))
                .px(px(12.0))
                .h(px(40.0))
                .rounded(px(design(|d| d.shapes.corner(ShapeToken::Full))))
                .items_center()
                .justify_center()
                .text_color(ink)
                .transition_colors()
                .ease_spring(MotionToken::FastEffects.spring())
                .hover(move |s| {
                    s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.08))
                })
                .active(move |s| {
                    s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.10))
                })
                .focus_visible(|s| {
                    s.outline(px(3.0))
                        .outline_offset(px(2.0))
                        .outline_color(|| theme().adaptive(|c| c.secondary))
                })
                .on_press(on_action)
                .child(text(label.clone()).state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::LabelLarge).style())
                })),
        )
    });

    let close_btn = dynamic(move || {
        if !closeable() {
            return None;
        }
        let ink = move || tone().fg();
        Some(
            nsh_base::button()
                .accessibility_label("Dismiss")
                .size(px(40.0))
                .rounded_full()
                .items_center()
                .justify_center()
                .text_color(ink)
                .transition_colors()
                .ease_spring(MotionToken::FastEffects.spring())
                .hover(move |s| {
                    s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.08))
                })
                .active(move |s| {
                    s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, ink(), 0.10))
                })
                .focus_visible(|s| {
                    s.outline(px(3.0))
                        .outline_offset(px(2.0))
                        .outline_color(|| theme().adaptive(|c| c.secondary))
                })
                .on_press(on_dismiss)
                .child(icon::draw(icon::outlined::CLOSE).size(px(24.0))),
        )
    });

    let has_trailing = move || action_label().is_some() || closeable();

    view()
        .role(AccessibilityRole::Alert)
        .min_w(px(288.0))
        .max_w(px(560.0))
        .min_h(move || px(if stacked() { 68.0 } else { 48.0 }))
        .pl(px(16.0))
        .pr(move || px(if has_trailing() { 8.0 } else { 16.0 }))
        .py(move || px(if stacked() { 10.0 } else { 4.0 }))
        .style_with(move |s| {
            if stacked() {
                s.flex_col().gap(px(4.0))
            } else {
                s.flex_row().items_center().gap(px(8.0))
            }
        })
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(move || tone().bg())
        .text_color(move || tone().fg())
        .state_inline_style(|| Elevation::Level3.surface_style())
        .child(
            text(message)
                .style_when(move || !stacked(), |s| s.flex_1().min_w(px(0.0)))
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::BodyMedium).style())
                }),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .style_when(stacked, |s| s.self_end())
                .child(action_btn)
                .child(close_btn),
        )
}

fn attach_swipe_dismiss(
    el: View,
    swipe_x: AnimatedValue,
    on_dismiss: impl Fn() + Copy + 'static,
) -> View {
    el.bind_translate_x(&swipe_x)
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
                on_dismiss();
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
            let hovered = signal(false);
            let generation = Rc::new(Cell::new(0u64));
            let remaining_ms = Rc::new(Cell::new(0u32));
            let started_at = Rc::new(Cell::new(None::<Instant>));
            let was_open = Rc::new(Cell::new(false));

            effect({
                let generation = Rc::clone(&generation);
                let remaining_ms = Rc::clone(&remaining_ms);
                let started_at = Rc::clone(&started_at);
                let was_open = Rc::clone(&was_open);
                move || {
                    let open = props.open.get();
                    let duration = props.duration_ms.get().unwrap_or(0);
                    let is_hovered = hovered.get();
                    let gen_id = generation.get().wrapping_add(1);
                    generation.set(gen_id);

                    let just_opened = open && !was_open.get();
                    was_open.set(open);

                    if just_opened {
                        remaining_ms.set(duration);
                        started_at.set(None);
                    }

                    if !open {
                        remaining_ms.set(0);
                        started_at.set(None);
                    } else if is_hovered {
                        if let Some(t0) = started_at.take() {
                            let elapsed = t0.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
                            remaining_ms.set(remaining_ms.get().saturating_sub(elapsed).max(400));
                        }
                    } else if remaining_ms.get() > 0 {
                        let ms = remaining_ms.get();
                        started_at.set(Some(Instant::now()));
                        let generation = Rc::clone(&generation);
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

            let surface = snackbar_surface(
                move || props.message.get(),
                move || props.tone.get(),
                move || props.action_label.get(),
                move || props.closeable.get(),
                move || props.stacked.get(),
                move || cx.emit(SnackbarEvent::Action),
                move || cx.emit(SnackbarEvent::Dismiss),
            )
            .mx(px(16.0))
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .bind_opacity(&progress)
            .bind_translate_y(&slide_y)
            .on_layout(move |_: &Bounds<Points>| mounted.set(true));

            overlay()
                .bottom_0()
                .left_0()
                .right_0()
                .pb_safe_area_plus(px(24.0))
                .pl_safe_area()
                .pr_safe_area()
                .items_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(attach_swipe_dismiss(surface, swipe_x, move || {
                    cx.emit(SnackbarEvent::Dismiss)
                }))
        },
    )
}

/// Options passed to [`SnackbarHostApi::show`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[prop(exact)]
pub struct SnackbarOptions {
    /// Optional deduplication key. Re-showing an active `id` updates it in place and resets its timer.
    pub id: Option<SharedString>,
    /// Brief message displayed in the snackbar.
    pub message: SharedString,
    /// Material 3 tonal surface (`inverse` by default).
    pub tone: Option<SnackbarTone>,
    /// Optional single-action button label.
    pub action_label: Option<SharedString>,
    /// Show a trailing close icon button (`false` by default).
    pub closeable: Option<bool>,
    /// Stack the action row below the message (`false` by default).
    pub stacked: Option<bool>,
    /// Auto-dismiss delay in milliseconds (`4000` by default; pass `0` to stay open until dismissed).
    pub duration_ms: Option<u32>,
}

/// Properties for [`SnackbarHost`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SnackbarHostProps {
    /// Viewport anchor (`bottomCenter` by default).
    #[prop(default)]
    pub placement: Prop<SnackbarPlacement>,
    /// Maximum simultaneous snackbars (`1` by default per Material 3; increase for desktop stacking).
    #[prop(default = 1)]
    pub max_visible: Prop<u32>,
}

/// Events emitted by [`SnackbarHost`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SnackbarHostEvent {
    /// The action button of the snackbar with `id` was pressed.
    #[args(id)]
    Action(String),
    /// The snackbar with `id` was dismissed via close button, swipe, or auto-dismiss timer.
    #[args(id)]
    Dismiss(String),
}

#[derive(Debug, Clone, PartialEq)]
struct HostedSnackbar {
    id: SharedString,
    revision: u64,
    message: SharedString,
    tone: SnackbarTone,
    action_label: Option<SharedString>,
    closeable: bool,
    stacked: bool,
    duration_ms: u32,
    dismissing: bool,
}

/// Imperative controller exposed via `ref` on [`SnackbarHost`].
pub struct SnackbarHostApi {
    queue: Signal<Vec<HostedSnackbar>>,
    next_id: Rc<Cell<u64>>,
    next_rev: Rc<Cell<u64>>,
}

#[methods]
impl SnackbarHostApi {
    /// Enqueue or update a snackbar and return its `id`.
    pub fn show(&self, options: SnackbarOptions) -> SharedString {
        let id = options.id.unwrap_or_else(|| {
            let n = self.next_id.get().wrapping_add(1);
            self.next_id.set(n);
            SharedString::from(format!("snackbar-{n}"))
        });
        let revision = self.next_rev.get().wrapping_add(1);
        self.next_rev.set(revision);
        let item = HostedSnackbar {
            id: id.clone(),
            revision,
            message: options.message,
            tone: options.tone.unwrap_or_default(),
            action_label: options.action_label,
            closeable: options.closeable.unwrap_or(false),
            stacked: options.stacked.unwrap_or(false),
            duration_ms: options.duration_ms.unwrap_or(4000),
            dismissing: false,
        };
        self.queue.update(|list| {
            if let Some(existing) = list.iter_mut().find(|entry| entry.id == id) {
                *existing = item;
            } else {
                list.push(item);
            }
        });
        id
    }

    /// Dismiss the snackbar with `id` if present.
    pub fn dismiss(&self, id: SharedString) {
        if reduce_motion() {
            self.queue.update(|list| list.retain(|entry| entry.id != id));
        } else {
            self.queue.update(|list| {
                if let Some(entry) = list.iter_mut().find(|entry| entry.id == id) {
                    entry.dismissing = true;
                }
            });
        }
    }

    /// Remove all queued and visible snackbars immediately.
    pub fn clear(&self) {
        self.queue.set(Vec::new());
    }
}

/// A Material 3 snackbar host managing a queue (default `maxVisible={1}`) or vertical stack of snackbars.
#[component(methods = SnackbarHostApi)]
pub fn SnackbarHost(props: SnackbarHostProps, cx: Scope<SnackbarHostEvent>) -> impl IntoElement {
    let queue = signal(Vec::<HostedSnackbar>::new());
    let next_id = Rc::new(Cell::new(0u64));
    let next_rev = Rc::new(Cell::new(0u64));
    cx.methods(SnackbarHostApi {
        queue,
        next_id,
        next_rev,
    });

    let visible = computed(move || {
        let limit = (props.max_visible.get().max(1)) as usize;
        queue.with(|list| list.iter().take(limit).cloned().collect::<Vec<_>>())
    });

    let request_dismiss = move |id: SharedString, emit_event: bool| {
        if emit_event {
            cx.emit(SnackbarHostEvent::Dismiss(id.to_string()));
        }
        if reduce_motion() {
            queue.update(|list| list.retain(|entry| entry.id != id));
        } else {
            queue.update(|list| {
                if let Some(entry) = list.iter_mut().find(|entry| entry.id == id) {
                    entry.dismissing = true;
                }
            });
        }
    };

    when(
        move || visible.with(|list| !list.is_empty()),
        move || {
            let rows = each(
                move || visible.get(),
                |item| item.id.clone(),
                move |item_sig, _| {
                    let id = item_sig.get_untracked().id;
                    let progress = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
                    let swipe_x = animated_value(0.0);
                    let start_y = if props.placement.get_untracked().is_top() {
                        -24.0
                    } else {
                        24.0
                    };
                    let slide_y = progress.interpolate(&[0.0, 1.0], &[start_y, 0.0]);
                    let hovered = signal(false);
                    let entered = Rc::new(Cell::new(false));
                    let timer_gen = Rc::new(Cell::new(0u64));
                    let last_rev = Rc::new(Cell::new(0u64));
                    let remaining_ms = Rc::new(Cell::new(0u32));
                    let started_at = Rc::new(Cell::new(None::<Instant>));

                    effect({
                        let id = id.clone();
                        let entered = Rc::clone(&entered);
                        let timer_gen = Rc::clone(&timer_gen);
                        let last_rev = Rc::clone(&last_rev);
                        let remaining_ms = Rc::clone(&remaining_ms);
                        let started_at = Rc::clone(&started_at);
                        move || {
                            let item = item_sig.get();
                            let is_hovered = hovered.get();
                            let gen_id = timer_gen.get().wrapping_add(1);
                            timer_gen.set(gen_id);

                            if item.dismissing {
                                started_at.set(None);
                                if reduce_motion() {
                                    let id = id.clone();
                                    request_animation_frame(move |_| {
                                        queue.update(|list| {
                                            list.retain(|e| e.id != id || !e.dismissing);
                                        });
                                    });
                                } else {
                                    let exit =
                                        progress.spring(0.0, MotionToken::FastEffects.spring());
                                    let id = id.clone();
                                    spawn(async move {
                                        if exit.await {
                                            queue.update(|list| {
                                                list.retain(|e| e.id != id || !e.dismissing);
                                            });
                                        }
                                    });
                                }
                                return;
                            }

                            if item.revision != last_rev.get() {
                                last_rev.set(item.revision);
                                remaining_ms.set(item.duration_ms);
                                started_at.set(None);
                            }

                            if !entered.get() {
                                entered.set(true);
                                if reduce_motion() {
                                    progress.set(1.0);
                                } else {
                                    progress.spring(1.0, MotionToken::DefaultSpatial.spring());
                                }
                            } else if !reduce_motion() {
                                progress.spring(1.0, MotionToken::DefaultSpatial.spring());
                            }

                            if is_hovered {
                                if let Some(t0) = started_at.take() {
                                    let elapsed =
                                        t0.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
                                    remaining_ms
                                        .set(remaining_ms.get().saturating_sub(elapsed).max(400));
                                }
                            } else if remaining_ms.get() > 0 {
                                let ms = remaining_ms.get();
                                started_at.set(Some(Instant::now()));
                                let id = id.clone();
                                let timer_gen = Rc::clone(&timer_gen);
                                spawn(async move {
                                    timer(Duration::from_millis(u64::from(ms))).await;
                                    if timer_gen.get() == gen_id {
                                        request_dismiss(id, true);
                                    }
                                });
                            }
                        }
                    });

                    let on_action = move || {
                        let current_id = item_sig.get_untracked().id;
                        cx.emit(SnackbarHostEvent::Action(current_id.to_string()));
                        request_dismiss(current_id, false);
                    };
                    let on_dismiss = move || {
                        let current_id = item_sig.get_untracked().id;
                        request_dismiss(current_id, true);
                    };

                    let surface = snackbar_surface(
                        move || item_sig.with(|i| i.message.clone()),
                        move || item_sig.with(|i| i.tone),
                        move || item_sig.with(|i| i.action_label.clone()),
                        move || item_sig.with(|i| i.closeable),
                        move || item_sig.with(|i| i.stacked),
                        on_action,
                        on_dismiss,
                    )
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
                    .bind_opacity(&progress)
                    .bind_translate_y(&slide_y);

                    attach_swipe_dismiss(surface, swipe_x, on_dismiss)
                },
            );

            overlay()
                .inset_0()
                .pt_safe_area_plus(px(24.0))
                .pb_safe_area_plus(px(24.0))
                .pl_safe_area_plus(px(24.0))
                .pr_safe_area_plus(px(24.0))
                .pointer_events(PointerEvents::BoxNone)
                .style_with(move |s| match props.placement.get() {
                    SnackbarPlacement::BottomCenter => {
                        s.flex_col_reverse().items_center().justify_start()
                    }
                    SnackbarPlacement::BottomRight => {
                        s.flex_col_reverse().items_end().justify_start()
                    }
                    SnackbarPlacement::BottomLeft => {
                        s.flex_col_reverse().items_start().justify_start()
                    }
                    SnackbarPlacement::TopCenter => s.flex_col().items_center().justify_start(),
                    SnackbarPlacement::TopRight => s.flex_col().items_end().justify_start(),
                    SnackbarPlacement::TopLeft => s.flex_col().items_start().justify_start(),
                })
                .gap(px(8.0))
                .child(rows)
        },
    )
}
