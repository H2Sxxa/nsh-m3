use std::time::Duration;

use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, SheetDetent as NativeDetent,
    element::{JsHost, JsIn, JsOwned, JsValue, LinkedSignal, PropError, TsTypes, linked_signal},
    prelude::*,
};

use super::{BOTTOM_SHEET_SKIRT, BottomSheetEvent};
use crate::theme::{MotionScope, MotionToken, ShapeToken, design, step_spring};

/// A resting height for a bottom sheet. Only `Fullscreen` removes the width cap and top corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SheetDetent {
    /// Half the window height.
    Medium,
    /// The available height below the top safe area.
    Large,
    /// A fixed height in logical points, capped at `Large`.
    /// Must be finite and positive.
    Height(f32),
    /// A fraction of `Large` in (0, 1].
    Fraction(f32),
    /// Fill the window, keeping the content inside the safe area.
    Fullscreen,
}

impl JsValue for SheetDetent {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SheetDetent", |_| {
            r#"export type SheetDetent = import("nsh").SheetDetent | "fullscreen";"#.into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.as_string().as_deref() == Some("fullscreen") {
            return Ok(Self::Fullscreen);
        }
        match NativeDetent::from_js(value)? {
            NativeDetent::Medium => Ok(Self::Medium),
            NativeDetent::Large => Ok(Self::Large),
            NativeDetent::Height(h) if h.0.is_finite() && h.0 > 0.0 => Ok(Self::Height(h.0)),
            NativeDetent::Fraction(f) if f.0 > 0.0 => Ok(Self::Fraction(f.0)),
            other => Err(PropError(format!(
                "expected a positive sheet detent, got {other:?}"
            ))),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match *self {
            Self::Medium => NativeDetent::Medium,
            Self::Large => NativeDetent::Large,
            Self::Height(h) => NativeDetent::Height(px(h)),
            Self::Fraction(f) => NativeDetent::Fraction(Percentage(f)),
            Self::Fullscreen => return "fullscreen".to_owned().to_js(host),
        }
        .to_js(host)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Stop {
    index: u32,
    height: f32,
    fullscreen: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stops {
    ordered: Vec<Stop>,
    heights: Vec<f32>,
    fullscreen: Vec<bool>,
}

impl Stops {
    pub(super) fn resolve(detents: Vec<SheetDetent>) -> Self {
        let screen = window().height.0;
        let room = (screen - safe_area().top.0).max(0.0);
        let mut stops = Vec::new();
        let mut heights = vec![0.0; detents.len()];
        let mut fullscreen = vec![false; detents.len()];
        for (index, detent) in detents.into_iter().enumerate() {
            let height = match detent {
                SheetDetent::Medium => (screen * 0.5).min(room),
                SheetDetent::Large => room,
                SheetDetent::Height(h) if h.is_finite() => h.min(room),
                SheetDetent::Fraction(f) if f <= 1.0 => room * f,
                SheetDetent::Fullscreen => screen,
                _ => continue,
            };
            if height > 0.0 {
                heights[index] = height;
                fullscreen[index] = detent == SheetDetent::Fullscreen;
                stops.push(Stop {
                    index: index as u32,
                    height,
                    fullscreen: detent == SheetDetent::Fullscreen,
                });
            }
        }
        // Equal geometry is one physical stop. A large and a fullscreen sheet can
        // share a height on desktop, but still differ in width and corner shape.
        stops.sort_by(|a, b| {
            a.height
                .total_cmp(&b.height)
                .then(a.fullscreen.cmp(&b.fullscreen))
        });
        stops.dedup_by(|a, b| a.height == b.height && a.fullscreen == b.fullscreen);
        Self {
            ordered: stops,
            heights,
            fullscreen,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.ordered.is_empty()
    }

    fn at(&self, index: u32) -> Stop {
        let index = index as usize;
        let height = self.heights.get(index).copied().unwrap_or_default();
        let prefer_fullscreen = self.fullscreen.get(index).copied().unwrap_or(false);
        self.ordered[self.nearest(height, prefer_fullscreen)]
    }

    fn last(&self) -> Stop {
        self.ordered[self.ordered.len() - 1]
    }

    fn nearest(&self, height: f32, prefer_fullscreen: bool) -> usize {
        self.ordered
            .iter()
            .enumerate()
            .fold(0, |best, (index, stop)| {
                let best_stop = self.ordered[best];
                let distance = (stop.height - height).abs();
                let best_distance = (best_stop.height - height).abs();
                let closer = distance < best_distance
                    || (distance == best_distance
                        && stop.fullscreen == prefer_fullscreen
                        && best_stop.fullscreen != prefer_fullscreen);
                if closer { index } else { best }
            })
    }

    fn fullscreen_progress(&self, height: f32, fullscreen_hint: bool) -> f32 {
        let top = self.last();
        if !top.fullscreen {
            return 0.0;
        }
        let previous = self
            .ordered
            .iter()
            .rev()
            .nth(1)
            .map_or(0.0, |stop| stop.height);
        if top.height > previous {
            ((height - previous) / (top.height - previous)).clamp(0.0, 1.0)
        } else if height < top.height {
            0.0
        } else if fullscreen_hint {
            1.0
        } else {
            0.0
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct SnapSheet {
    stops: Memo<Stops>,
    open: Prop<bool>,
    cx: Scope<BottomSheetEvent>,
    motion: MotionScope,
    settled: Signal<u32>,
    height: LinkedSignal<f32>,
    fullscreen_hint: LinkedSignal<bool>,
    pending: Stored<Option<Spawned<()>>>,
    scroller: ElementRef,
    offset: Stored<f32>,
    content: Stored<f32>,
    viewport: Stored<f32>,
}

impl SnapSheet {
    pub(super) fn new(
        stops: Memo<Stops>,
        open: Prop<bool>,
        initial: Prop<u32>,
        cx: Scope<BottomSheetEvent>,
        motion: MotionScope,
    ) -> Self {
        let settled = signal(initial.get_untracked());
        let height = linked_signal(move || stops.with(|s| s.at(settled.get()).height));
        let fullscreen_hint = linked_signal(move || stops.with(|s| s.at(settled.get()).fullscreen));
        let sheet = Self {
            stops,
            open,
            cx,
            motion,
            settled,
            height,
            fullscreen_hint,
            pending: stored(None),
            scroller: element_ref(),
            offset: stored(0.0),
            content: stored(0.0),
            viewport: stored(0.0),
        };
        let was_open = stored(true);
        effect(move || {
            let visible = open.get();
            stops.with(|_| ());
            sheet.cancel();
            if visible {
                sheet.scroll_to(0.0);
                if !was_open.get() {
                    untracked(|| {
                        let index = initial.get_untracked();
                        settled.set(index);
                        height.set(stops.with_untracked(|s| s.at(index).height));
                        fullscreen_hint.set(stops.with_untracked(|s| s.at(index).fullscreen));
                    });
                }
            }
            was_open.replace(visible);
        });
        sheet
    }

    fn cancel(self) {
        if let Some(task) = self.pending.replace(None) {
            task.cancel();
        }
    }

    fn snap(self, target: Stop, initial_velocity: f32) {
        self.cancel();
        if target != self.stops.with_untracked(Stops::last) {
            self.scroll_to(0.0);
        }
        let start = self.height.get_untracked();
        let initial_velocity = initial_velocity.clamp(-4000.0, 4000.0);
        if self.motion.reduced() || (start == target.height && initial_velocity.abs() < 1.0) {
            self.finish(target);
            return;
        }
        let spring = self.motion.spring(MotionToken::DefaultSpatial);
        let task = spawn(async move {
            let mut last = nsh_core::time::now();
            let top = self.stops.with_untracked(Stops::last).height;
            let mut pos = start;
            let mut vel = initial_velocity;
            loop {
                let now = next_frame().await;
                if self.motion.reduced() {
                    break;
                }
                let dt = now.duration_since(last).as_secs_f32().clamp(0.001, 0.05);
                last = now;
                (pos, vel) = step_spring(spring, pos, vel, target.height, dt);
                if pos > top {
                    pos = top;
                    if vel > 0.0 {
                        vel = 0.0;
                    }
                } else if pos < 0.0 {
                    pos = 0.0;
                    if vel < 0.0 {
                        vel = 0.0;
                    }
                }
                self.height.set(pos);
                if (pos - target.height).abs() < 0.5 && vel.abs() < 2.0 {
                    break;
                }
            }
            self.finish(target);
        });
        self.pending.replace(Some(task));
    }

    fn finish(self, target: Stop) {
        if !self.open.get_untracked() {
            return;
        }
        self.height.set(target.height);
        self.fullscreen_hint.set(target.fullscreen);
        let old = self
            .stops
            .with_untracked(|s| s.at(self.settled.get_untracked()));
        if target.index != old.index {
            self.settled.set(target.index);
            self.cx.emit(BottomSheetEvent::DetentChange(target.index));
        }
    }

    fn scroll_to(self, offset: f32) {
        if self.offset.replace(offset) != offset {
            self.scroller
                .scroll_to(Point::new(px(0.0), px(offset)), false);
        }
    }

    // Height followed by scroll offset forms one continuous axis in both directions.
    fn travel(self, delta: f32, floor: f32) {
        let top = self.stops.with_untracked(Stops::last).height;
        let height = self.height.get_untracked();
        let position = height + self.offset.get() + delta;
        let next_height = position.clamp(floor, top);
        self.height.set(next_height);
        if next_height < top {
            self.fullscreen_hint.set(false);
        }
        // A single wheel event can cross the last stop before the next layout.
        let viewport = self.viewport.get() + top - height;
        self.scroll_to((position - top).clamp(0.0, (self.content.get() - viewport).max(0.0)));
    }

    fn settle(self, velocity: f32) {
        let height = self.height.get_untracked();
        let target = self.stops.with_untracked(|s| {
            let (projected, prefer_fullscreen) = if self.offset.get() > 0.0 {
                (s.last().height, true)
            } else if velocity.abs() >= 500.0 {
                (height + velocity * 0.15, velocity > 0.0)
            } else {
                (height, self.fullscreen_hint.get_untracked())
            };
            s.ordered[s.nearest(projected, prefer_fullscreen)]
        });
        self.snap(target, velocity);
    }

    fn wheel(self, event: &WheelEvent) {
        let delta = event.delta.points(px(32.0));
        if delta.y.0.abs() <= delta.x.0.abs() {
            return;
        }
        self.cancel();
        let floor = self.stops.with_untracked(|s| s.ordered[0].height);
        self.travel(delta.y.0, floor);
        let task = set_timeout(Duration::from_millis(100), move || {
            self.pending.replace(None);
            self.settle(0.0);
        });
        self.pending.replace(Some(task));
    }

    pub(super) fn card(self, card: View, modal: bool) -> View {
        let skirt = if modal { BOTTOM_SHEET_SKIRT } else { 0.0 };
        let height = self.height;
        let fullscreen_hint = self.fullscreen_hint;
        let progress = computed(move || {
            self.stops
                .with(|s| s.fullscreen_progress(height.get(), fullscreen_hint.get()))
        });
        let last_y = stored(0.0);
        let last_move = stored(0.0);
        card.h(move || px(height.get() + skirt))
            .max_w(move || px(640.0 + (window().width.0 - 640.0).max(0.0) * progress.get()))
            .pt(move || px((height.get() - window().height.0 + safe_area().top.0).max(0.0)))
            .rounded_t(move || {
                px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge)) * (1.0 - progress.get()))
            })
            .overflow_hidden()
            .claim_touches(
                TouchClaim::on_pan(PanActivation::vertical(px(4.0), px(8.0))).ask(
                    move |req: &ClaimRequest| {
                        // NSH resets gesture.delta at grant; include the displacement that won the pan.
                        last_y.replace(-req.event.gesture.delta.y.0);
                        last_move.replace(req.event.timestamp);
                        req.claim();
                    },
                ),
            )
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                self.cancel();
                self.travel(last_y.replace(0.0), 0.0);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let y = e.gesture.delta.y.0;
                last_move.replace(e.timestamp);
                self.travel(last_y.replace(y) - y, 0.0);
            })
            .on_responder_release(move |e: &ResponderEvent| {
                // NSH retains the last move's velocity when the pointer rests before lift.
                let velocity = if e.timestamp - last_move.get() > 70.0 {
                    0.0
                } else {
                    -e.gesture.vy
                };
                let lowest = self.stops.with_untracked(|s| s.ordered[0]);
                let current = height.get_untracked();
                if modal
                    && current < lowest.height
                    && (current < lowest.height * 0.7 || velocity < -800.0)
                {
                    self.cx.emit(BottomSheetEvent::Dismiss);
                    after_answer(move || {
                        if self.open.get_untracked() {
                            self.snap(lowest, 0.0);
                        }
                    });
                } else {
                    self.settle(velocity);
                }
            })
            .on_responder_terminate(move |_: &ResponderEvent| {
                self.snap(
                    self.stops
                        .with_untracked(|s| s.at(self.settled.get_untracked())),
                    0.0,
                );
            })
            .on_wheel(move |e: &WheelEvent| self.wheel(e))
    }

    pub(super) fn scroll(self, body: View) -> Scroll {
        scroll()
            .flex_1()
            .min_h(px(0.0))
            .element_ref(&self.scroller)
            // The card consumes the pan and wheel once, forwarding only the remainder.
            .scrollable(false)
            .bounces(false)
            .on_layout(move |bounds: &Bounds<Points>| {
                self.viewport.replace(bounds.size.height.0);
            })
            .on_scroll(move |e: &ScrollEvent| {
                self.offset.replace(e.offset.y.0);
            })
            .child(body.on_layout(move |bounds: &Bounds<Points>| {
                self.content.replace(bounds.size.height.0);
            }))
    }

    pub(super) fn handle(self, pill: View) -> View {
        let step = move |by: isize| {
            let target = self.stops.with_untracked(|s| {
                let current = s.nearest(
                    self.height.get_untracked(),
                    self.fullscreen_hint.get_untracked(),
                );
                let next = current.saturating_add_signed(by).min(s.ordered.len() - 1);
                s.ordered[next]
            });
            self.snap(target, 0.0);
        };
        let first = move || self.snap(self.stops.with_untracked(|s| s.ordered[0]), 0.0);
        let last = move || self.snap(self.stops.with_untracked(Stops::last), 0.0);
        view()
            .w_full()
            .py(px(16.0))
            .items_center()
            .justify_center()
            .accessible(true)
            .focusable(true)
            .label("Sheet height")
            .role(AccessibilityRole::Adjustable)
            .accessibility_value(move || {
                self.stops.with(|s| {
                    Some(AccessibilityValue {
                        min: Some(0.0),
                        max: Some((s.ordered.len() - 1) as f32),
                        now: Some(s.nearest(self.height.get(), self.fullscreen_hint.get()) as f32),
                        ..Default::default()
                    })
                })
            })
            .accessibility_actions(
                ["increment", "decrement"]
                    .map(|name| AccessibilityActionDef {
                        name: name.into(),
                        label: None,
                    })
                    .to_vec(),
            )
            .on_accessibility_action(move |name: &str| match name {
                "increment" => step(1),
                "decrement" => step(-1),
                _ => {}
            })
            .on_key_down(move |e: &KeyEvent| match e.key.as_str() {
                "ArrowUp" => step(1),
                "ArrowDown" => step(-1),
                "Home" => first(),
                "End" => last(),
                _ => {}
            })
            .on_press(move || {
                let at_top = self.stops.with_untracked(|s| {
                    s.nearest(
                        self.height.get_untracked(),
                        self.fullscreen_hint.get_untracked(),
                    ) == s.ordered.len() - 1
                });
                if at_top { first() } else { step(1) }
            })
            .child(pill)
    }
}
