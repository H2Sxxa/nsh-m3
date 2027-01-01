use std::cell::Cell;
use std::rc::Rc;

use crate::components::loading_indicator::contained_loading_indicator;
use crate::theme::{Elevation, MotionToken};
use nsh_core::{TransformKind, prelude::*};

const MAX_PULL_DISTANCE: f32 = 116.0;
const RESTING_REFRESH_OFFSET: f32 = 16.0;
const HIDDEN_INDICATOR_Y: f32 = -56.0;

/// Properties for [`RefreshIndicator`], an M3 Expressive pull-to-refresh container driven by [`ContainedLoadingIndicator`](crate::ContainedLoadingIndicator).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RefreshIndicatorProps {
    /// Whether a refresh operation is currently in progress. Set back to `false` when complete.
    #[prop(default)]
    pub refreshing: Prop<bool>,
    /// Disable pull-to-refresh gesture handling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Vertical pull distance in logical pixels required to trigger `Refresh` (default `72`).
    #[prop(default = 72.0)]
    pub threshold: Prop<f32>,
    /// Accessible label announced for the refresh indicator.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Scrollable content hosted inside the refresh container.
    pub children: Prop<Children>,
}

/// Events emitted by [`RefreshIndicator`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RefreshIndicatorEvent {
    /// Emitted when the user pulls past `threshold` and releases.
    Refresh,
}

/// An M3 Expressive pull-to-refresh container pairing rubber-band scroll resistance
/// with a spring-animated [`ContainedLoadingIndicator`](crate::ContainedLoadingIndicator).
#[component]
pub fn RefreshIndicator(
    props: RefreshIndicatorProps,
    cx: Scope<RefreshIndicatorEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let at_top = Rc::new(Cell::new(true));
    let dragging = Rc::new(Cell::new(false));
    let last_pull = Rc::new(Cell::new(0.0_f32));

    let init_refreshing = props.refreshing.get_untracked();
    let indicator_y = animated_value(if init_refreshing {
        RESTING_REFRESH_OFFSET
    } else {
        HIDDEN_INDICATOR_Y
    });
    let indicator_scale = animated_value(if init_refreshing { 1.0 } else { 0.5 });
    let indicator_alpha = animated_value(if init_refreshing { 1.0 } else { 0.0 });
    let content_y = animated_value(if init_refreshing { 56.0 } else { 0.0 });

    {
        let dragging = Rc::clone(&dragging);
        effect(move || {
            let active = props.refreshing.get();
            if dragging.get() {
                return;
            }
            let (ty, sc, al, cy) = if active {
                (RESTING_REFRESH_OFFSET, 1.0_f32, 1.0_f32, 56.0_f32)
            } else {
                (HIDDEN_INDICATOR_Y, 0.5_f32, 0.0_f32, 0.0_f32)
            };
            if motion.reduced() {
                indicator_y.set(ty);
                indicator_scale.set(sc);
                indicator_alpha.set(al);
                content_y.set(cy);
            } else {
                let spatial = motion.spring(MotionToken::FastSpatial);
                let effects = motion.spring(MotionToken::FastEffects);
                indicator_y.spring(ty, spatial);
                indicator_scale.spring(sc, spatial);
                indicator_alpha.spring(al, effects);
                content_y.spring(cy, spatial);
            }
        });
    }

    let snap_idle = move || {
        let active = props.refreshing.get_untracked();
        let (ty, sc, al, cy) = if active {
            (RESTING_REFRESH_OFFSET, 1.0_f32, 1.0_f32, 56.0_f32)
        } else {
            (HIDDEN_INDICATOR_Y, 0.5_f32, 0.0_f32, 0.0_f32)
        };
        if motion.reduced() {
            indicator_y.set(ty);
            indicator_scale.set(sc);
            indicator_alpha.set(al);
            content_y.set(cy);
        } else {
            let spatial = motion.spring(MotionToken::FastSpatial);
            let effects = motion.spring(MotionToken::FastEffects);
            indicator_y.spring(ty, spatial);
            indicator_scale.spring(sc, spatial);
            indicator_alpha.spring(al, effects);
            content_y.spring(cy, spatial);
        }
    };

    let at_top_claim = Rc::clone(&at_top);
    let at_top_scroll = Rc::clone(&at_top);
    let dragging_grant = Rc::clone(&dragging);
    let dragging_move = Rc::clone(&dragging);
    let dragging_rel = Rc::clone(&dragging);
    let dragging_term = Rc::clone(&dragging);
    let last_pull_grant = Rc::clone(&last_pull);
    let last_pull_move = Rc::clone(&last_pull);
    let last_pull_rel = Rc::clone(&last_pull);

    view()
        .relative()
        .flex_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .claim_touches(TouchClaim::on_move().ask(move |req: &ClaimRequest| {
            let d = req.event.gesture.delta;
            if at_top_claim.get()
                && !props.disabled.get_untracked()
                && !props.refreshing.get_untracked()
                && d.y.0 > 4.0
                && d.y.0 > d.x.0.abs()
            {
                req.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |_: &ResponderEvent| {
            dragging_grant.set(true);
            last_pull_grant.set(0.0);
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if !dragging_move.get() {
                return;
            }
            let dy = e.gesture.delta.y.0.max(0.0);
            let damped = (1.0 - 1.0 / (0.55 * dy / MAX_PULL_DISTANCE + 1.0)) * MAX_PULL_DISTANCE;
            last_pull_move.set(damped);
            let threshold = props.threshold.get_untracked().max(32.0);
            let progress = (damped / threshold).clamp(0.0, 1.0);
            indicator_y.set(HIDDEN_INDICATOR_Y + (damped * 0.85));
            indicator_scale.set(0.55 + 0.45 * progress);
            indicator_alpha.set(progress);
            content_y.set(damped * 0.65);
        })
        .on_responder_release(move |_: &ResponderEvent| {
            if !dragging_rel.replace(false) {
                return;
            }
            let pulled = last_pull_rel.replace(0.0);
            let threshold = props.threshold.get_untracked().max(32.0);
            if pulled >= threshold && !props.disabled.get_untracked() {
                if motion.reduced() {
                    indicator_y.set(RESTING_REFRESH_OFFSET);
                    indicator_scale.set(1.0);
                    indicator_alpha.set(1.0);
                    content_y.set(56.0);
                } else {
                    let spatial = motion.spring(MotionToken::FastSpatial);
                    indicator_y.spring(RESTING_REFRESH_OFFSET, spatial);
                    indicator_scale.spring(1.0, spatial);
                    indicator_alpha.spring(1.0, motion.spring(MotionToken::FastEffects));
                    content_y.spring(56.0, spatial);
                }
                cx.emit(RefreshIndicatorEvent::Refresh);
            } else {
                snap_idle();
            }
        })
        .on_responder_terminate(move |_: &ResponderEvent| {
            if dragging_term.replace(false) {
                snap_idle();
            }
        })
        .child(
            scroll()
                .flex_1()
                .w_full()
                .h_full()
                .on_scroll(move |e: &ScrollEvent| {
                    at_top_scroll.set(e.offset.y.0 <= 1.0);
                })
                .child(
                    view()
                        .flex_col()
                        .w_full()
                        .bind_translate_y(&content_y)
                        .child(props.children),
                ),
        )
        .child(
            view()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .items_center()
                .pointer_events(PointerEvents::None)
                .bind_translate_y(&indicator_y)
                .bind_transform(TransformKind::Scale, &indicator_scale)
                .bind_opacity(&indicator_alpha)
                .child(
                    view()
                        .rounded_full()
                        .state_inline_style(|| Elevation::Level2.surface_style())
                        .child(
                            contained_loading_indicator()
                                .accessibility_label(props.accessibility_label),
                        ),
                ),
        )
}
