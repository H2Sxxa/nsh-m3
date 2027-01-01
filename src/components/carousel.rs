use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{PanActivation, prelude::*, time::Instant};

// ── Gesture & Snap Tuning Constants ──────────────────────────────────────────
// Grouped here so touch feel on physical Android/iOS devices is easy to tune.

/// Main-axis movement (pt) required before the carousel claims a pan gesture.
const PAN_ACTIVE_OFFSET_PT: f32 = 6.0;
/// Cross-axis movement (pt) allowed before yielding back to an outer scroll view.
const PAN_FAIL_OFFSET_PT: f32 = 28.0;
/// Rolling time window (ms) used to compute release velocity.
const VELOCITY_WINDOW_MS: f64 = 70.0;
/// If the pointer pauses longer than this (ms) before lifting, fling velocity is cleared.
const PAUSE_CANCEL_MS: f64 = 50.0;
/// Minimum drag distance (pt) required to trigger a quick swipe or fling.
const SWIPE_MIN_PX: f32 = 28.0;
/// Minimum release velocity (pt/s) to count as a fast fling.
const FLING_MIN_VEL: f32 = 200.0;
/// Maximum gesture duration (ms) to count as a short swipe.
const SHORT_SWIPE_MAX_MS: f64 = 360.0;
/// Fraction of a slide's visual stride required for a slow drag to commit.
const DRAG_COMMIT_RATIO: f32 = 0.35;
/// Upper cap (pt) on slow-drag commit distance so wide cards (Hero/FullScreen) stay easy to swipe.
const DRAG_COMMIT_MAX_PX: f32 = 72.0;

/// Layout strategy of a Material 3 [`Carousel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarouselVariant {
    /// M3 Multi-browse: large focused item, medium neighbor, and small peek items filling the viewport.
    #[default]
    MultiBrowse,
    /// Unconstrained horizontal stream of uniformly sized items.
    Uncontained,
    /// Large hero card flanked by a compact peek card filling the viewport.
    Hero,
    /// Centered hero card flanked by compact peek cards on both sides.
    CenterAlignedHero,
    /// Full-width card carousel.
    FullScreen,
}

/// Scroll axis of a Material 3 [`Carousel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarouselOrientation {
    /// Horizontal scrolling carousel (default for Multi-browse, Hero, Center-aligned hero, Uncontained).
    #[default]
    Horizontal,
    /// Vertical scrolling carousel (recommended by M3 for Full-screen carousels in portrait).
    Vertical,
}

#[derive(Clone)]
struct CarouselContext {
    variant: Prop<CarouselVariant>,
    orientation: Prop<CarouselOrientation>,
    item_height: Prop<f32>,
    gap: Prop<f32>,
    viewport_w: Signal<f32>,
    viewport_h: Signal<f32>,
    /// Continuous scroll position in item-index units (`0.0 ..= max_pos`).
    position: Signal<f32>,
    item_count: Rc<std::cell::Cell<usize>>,
    item_count_signal: Signal<usize>,
    snap_to: Rc<dyn Fn(f32)>,
}

impl CarouselContext {
    fn main_size(&self) -> f32 {
        if self.orientation.get() == CarouselOrientation::Vertical {
            self.viewport_h.get()
        } else {
            self.viewport_w.get()
        }
    }
}

/// Properties for [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Layout strategy (`multiBrowse`, `uncontained`, `hero`, `centerAlignedHero`, `fullScreen`).
    #[prop(default)]
    pub variant: Prop<CarouselVariant>,
    /// Scroll axis (`horizontal` by default; `vertical` recommended for M3 Full-screen portrait feeds).
    #[prop(default)]
    pub orientation: Prop<CarouselOrientation>,
    /// Height of the carousel viewport in logical pixels (default `220`).
    #[prop(default = 220.0)]
    pub item_height: Prop<f32>,
    /// Gap between items in logical pixels (default `8`).
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    /// Controlled active item index.
    pub active_index: Prop<Option<u32>>,
    /// [`CarouselItem`] slides.
    pub children: Prop<Children>,
}

/// Events emitted by [`Carousel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// Emitted when the primary focused item index changes.
    #[args(index)]
    Change(u32),
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn keyline_sizes(variant: CarouselVariant, viewport_w: f32, gap: f32) -> (f32, f32, f32) {
    let w = viewport_w.max(240.0);
    let small = 56.0_f32;
    match variant {
        CarouselVariant::MultiBrowse => {
            let available = (w - small - 2.0 * gap).max(small * 2.0);
            let large = (available * 0.64).clamp(112.0, 360.0);
            let medium = (available - large).clamp(small, 210.0);
            (large, medium, small)
        }
        CarouselVariant::Hero => {
            let large = (w - small - gap).max(160.0);
            (large, small, small)
        }
        CarouselVariant::CenterAlignedHero => {
            let large = (w - 2.0 * (small + gap)).max(160.0);
            (large, small, small)
        }
        CarouselVariant::Uncontained => (220.0, 220.0, 220.0),
        CarouselVariant::FullScreen => (w, w, w),
    }
}

/// Exact 1:1 visual pixel distance traveled per slide (`pos: k -> k + 1`).
fn drag_stride(variant: CarouselVariant, viewport_w: f32, gap: f32) -> f32 {
    let (large, _, _) = keyline_sizes(variant, viewport_w, gap);
    (large + gap.max(0.0)).max(80.0)
}

/// Maximum reachable scroll position in item-index units.
/// For `Uncontained`, all items have uniform width so scrolling past `max_scroll / step`
/// produces no visual movement — cap `max_pos` at the real scroll bound to eliminate dead zones.
fn max_position(variant: CarouselVariant, count: usize, viewport_w: f32, gap: f32) -> f32 {
    let max_idx = count.saturating_sub(1) as f32;
    if count <= 1 {
        return 0.0;
    }
    match variant {
        CarouselVariant::Uncontained => {
            let (large, _, _) = keyline_sizes(variant, viewport_w, gap);
            let gap = gap.max(0.0);
            let total_w = count as f32 * large + max_idx * gap;
            let max_scroll = (total_w - viewport_w).max(0.0);
            let step = (large + gap).max(1.0);
            (max_scroll / step).min(max_idx)
        }
        _ => max_idx,
    }
}

/// Absorb tiny trailing micro-steps (< 0.25 of a slide) at `max_pos` so `Uncontained`
/// doesn't get stuck on a 4px remainder stop at the right edge.
fn snap_stop(target: f32, max_pos: f32) -> f32 {
    let clamped = target.clamp(0.0, max_pos);
    if max_pos > 0.0 && (max_pos - clamped) < 0.25 {
        max_pos
    } else {
        clamped
    }
}

/// Previous discrete snap stop from `cur`, handling absorbed fractional `max_pos`
/// without ever overshooting an extra slide in the middle of the strip.
fn prev_stop(cur: f32, max_pos: f32) -> f32 {
    let clamped = cur.clamp(0.0, max_pos);
    let floor_max = max_pos.floor();
    let effective = if max_pos > 0.0 && (max_pos - floor_max) < 0.25 && clamped >= floor_max {
        floor_max
    } else {
        clamped
    };
    (effective.ceil() - 1.0).max(0.0)
}

fn item_width_at(
    variant: CarouselVariant,
    idx: usize,
    count: usize,
    pos: f32,
    viewport_w: f32,
    gap: f32,
) -> f32 {
    let (large, medium, small) = keyline_sizes(variant, viewport_w, gap);
    match variant {
        CarouselVariant::MultiBrowse => {
            let delta = idx as f32 - pos;
            if count >= 2 && idx + 2 == count && pos >= (count - 2) as f32 {
                let t = (pos - (count - 2) as f32).clamp(0.0, 1.0);
                lerp(large, medium, t)
            } else if delta <= -1.0 {
                small
            } else if delta < 0.0 {
                lerp(large, small, -delta)
            } else if delta <= 1.0 {
                lerp(large, medium, delta)
            } else if delta <= 2.0 {
                lerp(medium, small, delta - 1.0)
            } else {
                small
            }
        }
        CarouselVariant::Hero | CarouselVariant::CenterAlignedHero => {
            let dist = (idx as f32 - pos).abs();
            if dist <= 1.0 {
                lerp(large, small, dist)
            } else {
                small
            }
        }
        CarouselVariant::Uncontained | CarouselVariant::FullScreen => large,
    }
}

/// Compute `(mask_pos, vis_size, inner_size, inner_offset)` along the main axis for item `idx`.
/// Anchors each variant's focal keyline cleanly to its M3 slot (flush-start for MultiBrowse/Hero/Uncontained/FullScreen,
/// centered for CenterAlignedHero) and clamps to `[0, max_scroll]` so the strip sits flush at both ends with zero dead space.
/// For `Uncontained`, clips the rounded mask window smoothly against `[0, viewport_main]` while shifting `inner_offset`
/// so content never squishes and edge items retain rounded corners as they enter/exit.
fn layout_item(
    idx: usize,
    count: usize,
    pos: f32,
    variant: CarouselVariant,
    viewport_main: f32,
    gap: f32,
    explicit_size: Option<f32>,
) -> (f32, f32, f32, f32) {
    let (large, _, small) = keyline_sizes(variant, viewport_main, gap);
    let inner_size = explicit_size.unwrap_or(large).max(52.0);
    if count == 0 {
        return (0.0, inner_size, inner_size, 0.0);
    }

    let max_pos = max_position(variant, count, viewport_main, gap);
    let width_pos = pos.clamp(0.0, max_pos);
    let overscroll = pos - width_pos;

    let size_of = |i: usize| -> f32 {
        if let Some(s) = explicit_size {
            s.max(52.0)
        } else {
            item_width_at(variant, i, count, width_pos, viewport_main, gap)
        }
    };

    // Cumulative main-axis position of each item in the strip.
    let mut total_size = 0.0_f32;
    let mut item_pos = 0.0_f32;
    let mut my_size = inner_size;
    for i in 0..count {
        let s_i = size_of(i);
        if i == idx {
            item_pos = total_size;
            my_size = s_i;
        }
        total_size += s_i;
        if i + 1 < count {
            total_size += gap;
        }
    }

    let max_scroll = (total_size - viewport_main).max(0.0);
    let step = if let Some(s) = explicit_size {
        s.max(52.0) + gap
    } else {
        match variant {
            CarouselVariant::MultiBrowse
            | CarouselVariant::Hero
            | CarouselVariant::CenterAlignedHero => small + gap,
            CarouselVariant::Uncontained => inner_size + gap,
            CarouselVariant::FullScreen => large + gap,
        }
    };
    let anchor_pos = match variant {
        CarouselVariant::CenterAlignedHero => width_pos - 1.0,
        _ => width_pos,
    };
    let base_scroll = (anchor_pos * step).clamp(0.0, max_scroll);
    let scroll_offset = base_scroll + overscroll * step;
    let raw_pos = item_pos - scroll_offset;

    if matches!(variant, CarouselVariant::Uncontained) {
        // MDC-Android UncontainedCarouselStrategy-style rounded cutoff mask at container bounds.
        let vis_start = raw_pos.max(0.0);
        let vis_end = (raw_pos + my_size).min(viewport_main);
        let vis_size = (vis_end - vis_start).max(0.0);
        let inner_offset = raw_pos - vis_start;
        (vis_start, vis_size, inner_size, inner_offset)
    } else {
        (raw_pos, my_size, inner_size, 0.0)
    }
}

struct SnapSpring {
    pos: f32,
    vel: f32,
    target: f32,
    last_tick: Instant,
}

fn step_snap_spring(
    st_rc: Rc<RefCell<SnapSpring>>,
    position: Signal<f32>,
    generation: Arc<AtomicU64>,
    my_gen: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_gen {
            return;
        }
        if reduce_motion() {
            let mut st = st_rc.borrow_mut();
            st.pos = st.target;
            st.vel = 0.0;
            let snapped = st.target;
            drop(st);
            position.set(snapped);
            return;
        }
        let spring = MotionToken::DefaultSpatial.spring();
        let now = Instant::now();
        let (next_pos, done) = {
            let mut st = st_rc.borrow_mut();
            let dt = now.duration_since(st.last_tick).as_secs_f32().clamp(0.001, 0.05);
            st.last_tick = now;
            let substeps = 4;
            let h = dt / substeps as f32;
            for _ in 0..substeps {
                let force = -spring.stiffness * (st.pos - st.target) - spring.damping * st.vel;
                st.vel += (force / spring.mass) * h;
                st.pos += st.vel * h;
            }
            if (st.pos - st.target).abs() < 1e-3 && st.vel.abs() < 5e-3 {
                st.pos = st.target;
                st.vel = 0.0;
                (st.pos, true)
            } else {
                (st.pos, false)
            }
        };
        position.set(next_pos);
        if !done {
            step_snap_spring(st_rc, position, generation, my_gen);
        }
    });
}

#[derive(Default)]
struct DragState {
    active: bool,
    base_pos: f32,
    start_ms: f64,
    last_dx: f32,
    did_drag: bool,
    /// Rolling `(timestamp_ms, delta_x)` samples over the last ~70ms to resist
    /// Android lift-frame deceleration while cancelling fling if the finger paused.
    samples: Vec<(f64, f32)>,
}

impl DragState {
    fn record(&mut self, timestamp_ms: f64, dx: f32) {
        self.last_dx = dx;
        self.samples.push((timestamp_ms, dx));
        let cutoff = timestamp_ms - VELOCITY_WINDOW_MS;
        while self.samples.len() > 2 && self.samples[0].0 < cutoff {
            self.samples.remove(0);
        }
    }

    /// Returns `(paused, window_vx)` at `release_ms`.
    fn recent_velocity(&self, release_ms: f64) -> (bool, f32) {
        let (Some(first), Some(last)) = (self.samples.first(), self.samples.last()) else {
            return (false, 0.0);
        };
        if release_ms - last.0 > PAUSE_CANCEL_MS {
            return (true, 0.0);
        }
        let dt_ms = last.0 - first.0;
        if dt_ms < 8.0 {
            return (false, 0.0);
        }
        (false, (last.1 - first.1) / (dt_ms as f32 / 1000.0))
    }
}

/// A Material 3 Carousel with official keyline mask-clipping (content never squishes),
/// edge-to-edge viewport layout, horizontal & vertical scroll axes, 1:1 pointer-captured drag,
/// rubber-band overscroll, and `DefaultSpatial` spring snap-to-item physics.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let init_pos = props.active_index.get_untracked().unwrap_or(0) as f32;
    let position = signal(init_pos);
    let item_count = Rc::new(std::cell::Cell::new(0usize));
    let item_count_signal = signal(0usize);
    let viewport_w = signal(600.0_f32);
    let viewport_h = signal(props.item_height.get_untracked().max(80.0));
    let drag = stored(DragState::default());

    let spring_state = Rc::new(RefCell::new(SnapSpring {
        pos: init_pos,
        vel: 0.0,
        target: init_pos,
        last_tick: Instant::now(),
    }));
    let spring_gen = Arc::new(AtomicU64::new(0));

    let main_size_untracked = move || {
        if props.orientation.get_untracked() == CarouselOrientation::Vertical {
            viewport_h.get_untracked()
        } else {
            viewport_w.get_untracked()
        }
    };

    let max_pos_untracked = {
        let item_count = Rc::clone(&item_count);
        move || {
            max_position(
                props.variant.get_untracked(),
                item_count.get(),
                main_size_untracked(),
                props.gap.get_untracked(),
            )
        }
    };

    let animate_to: Rc<dyn Fn(f32)> = {
        let spring_state = Rc::clone(&spring_state);
        let spring_gen = Arc::clone(&spring_gen);
        let max_pos_untracked = max_pos_untracked.clone();
        Rc::new(move |target: f32| {
            let max_pos = max_pos_untracked();
            let clamped = target.clamp(0.0, max_pos);
            if reduce_motion() {
                spring_gen.fetch_add(1, Ordering::Relaxed);
                let mut st = spring_state.borrow_mut();
                st.pos = clamped;
                st.vel = 0.0;
                st.target = clamped;
                drop(st);
                position.set(clamped);
            } else {
                let mut st = spring_state.borrow_mut();
                st.pos = position.get_untracked();
                st.target = clamped;
                st.last_tick = Instant::now();
                let next_gen = spring_gen.fetch_add(1, Ordering::Relaxed) + 1;
                drop(st);
                step_snap_spring(
                    Rc::clone(&spring_state),
                    position,
                    Arc::clone(&spring_gen),
                    next_gen,
                );
            }
        })
    };

    {
        let spring_gen = Arc::clone(&spring_gen);
        cleanup(move || {
            spring_gen.fetch_add(1, Ordering::Relaxed);
        });
    }

    // Re-clamp position when variant, orientation, viewport size, or item count changes.
    {
        let animate_to = Rc::clone(&animate_to);
        let item_count = Rc::clone(&item_count);
        effect(move || {
            let count = item_count_signal.get().max(item_count.get());
            let main = if props.orientation.get() == CarouselOrientation::Vertical {
                viewport_h.get()
            } else {
                viewport_w.get()
            };
            let max_pos = max_position(props.variant.get(), count, main, props.gap.get());
            let cur = position.get_untracked();
            if cur > max_pos + 0.01 {
                animate_to(max_pos);
            }
        });
    }

    {
        let animate_to = Rc::clone(&animate_to);
        let max_pos_untracked = max_pos_untracked.clone();
        effect(move || {
            if let Some(idx) = props.active_index.get() {
                let max_pos = max_pos_untracked();
                let clamped = (idx as f32).clamp(0.0, max_pos);
                if (position.get_untracked() - clamped).abs() > 0.01 {
                    animate_to(clamped);
                }
            }
        });
    }

    provide_context(CarouselContext {
        variant: props.variant,
        orientation: props.orientation,
        item_height: props.item_height,
        gap: props.gap,
        viewport_w,
        viewport_h,
        position,
        item_count: Rc::clone(&item_count),
        item_count_signal,
        snap_to: Rc::clone(&animate_to),
    });

    let last_idx = stored(init_pos.round() as u32);
    {
        let item_count = Rc::clone(&item_count);
        effect(move || {
            let max_idx = item_count.get().saturating_sub(1) as u32;
            let cur = (position.get().round().max(0.0) as u32).min(max_idx);
            let prev = last_idx.with(|v| {
                let old = *v;
                *v = cur;
                old
            });
            if cur != prev {
                cx.emit(CarouselEvent::Change(cur));
            }
        });
    }

    let finish_drag = {
        let animate_to = Rc::clone(&animate_to);
        let spring_state = Rc::clone(&spring_state);
        let max_pos_untracked = max_pos_untracked.clone();
        move |release_ms: f64, event_vel: f32| {
            let drag_info = drag.with(|d| {
                if !d.active {
                    return None;
                }
                d.active = false;
                let dragged = d.did_drag;
                d.did_drag = false;
                let duration_ms = (release_ms - d.start_ms).max(0.0);
                let total_delta = d.last_dx;
                let (paused, window_vel) = d.recent_velocity(release_ms);
                d.samples.clear();
                dragged.then_some((duration_ms, total_delta, paused, window_vel))
            });
            let Some((duration_ms, total_delta, paused, window_vel)) = drag_info else {
                return;
            };
            let vel = if paused {
                0.0
            } else if window_vel.abs() > event_vel.abs() {
                window_vel
            } else {
                event_vel
            };
            let cur = position.get_untracked();
            let max_pos = max_pos_untracked();
            let variant = props.variant.get_untracked();
            let stride = drag_stride(variant, main_size_untracked(), props.gap.get_untracked());

            // Embla / Swiper / Compose singleAdvance model:
            // 1:1 tracking during drag; single-slide advance on quick swipe, fast fling,
            // or committed drag (>= min(35% of slide, 72pt)) so wide cards (Hero/FullScreen)
            // don't require an edge-to-edge drag on mobile screens.
            let commit_px = (stride * DRAG_COMMIT_RATIO).min(DRAG_COMMIT_MAX_PX);
            let is_fast_fling =
                !paused && total_delta.abs() >= SWIPE_MIN_PX && vel.abs() >= FLING_MIN_VEL;
            let is_short_swipe =
                !paused && total_delta.abs() >= SWIPE_MIN_PX && duration_ms <= SHORT_SWIPE_MAX_MS;
            let is_committed_drag = total_delta.abs() >= commit_px;
            let target = if is_fast_fling || is_short_swipe || is_committed_drag {
                let swipe_forward = if is_fast_fling {
                    vel < 0.0
                } else {
                    total_delta < 0.0
                };
                if swipe_forward {
                    snap_stop(cur.max(0.0).floor() + 1.0, max_pos)
                } else {
                    prev_stop(cur, max_pos)
                }
            } else {
                snap_stop(cur.round(), max_pos)
            };
            spring_state.borrow_mut().vel = (-vel / stride).clamp(-6.0, 6.0);
            animate_to(target);
        }
    };

    let finish_release = finish_drag.clone();
    let finish_term = finish_drag;

    let key_animate = Rc::clone(&animate_to);
    let key_max_pos = max_pos_untracked.clone();
    let move_max_pos = max_pos_untracked;
    let pan_claim = if props.orientation.get_untracked() == CarouselOrientation::Vertical {
        TouchClaim::on_pan(PanActivation::vertical(
            px(PAN_ACTIVE_OFFSET_PT),
            px(PAN_FAIL_OFFSET_PT),
        ))
    } else {
        TouchClaim::on_pan(PanActivation::horizontal(
            px(PAN_ACTIVE_OFFSET_PT),
            px(PAN_FAIL_OFFSET_PT),
        ))
    };

    view()
        .relative()
        .focusable(true)
        .w_full()
        .h(move || px(props.item_height.get().max(80.0)))
        .overflow_hidden()
        .on_key_down(move |e: &KeyEvent| {
            let max_pos = key_max_pos();
            let cur = position.get_untracked();
            let is_vertical = props.orientation.get_untracked() == CarouselOrientation::Vertical;
            let prev_key = if is_vertical { "ArrowUp" } else { "ArrowLeft" };
            let next_key = if is_vertical { "ArrowDown" } else { "ArrowRight" };
            if e.key.as_str() == prev_key {
                key_animate(prev_stop(cur, max_pos));
            } else if e.key.as_str() == next_key {
                key_animate(snap_stop(cur.floor() + 1.0, max_pos));
            } else if e.key.as_str() == "Home" {
                key_animate(0.0);
            } else if e.key.as_str() == "End" {
                key_animate(max_pos);
            }
        })
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 && (viewport_w.get_untracked() - b.size.width.0).abs() > 0.5 {
                viewport_w.set(b.size.width.0);
            }
            if b.size.height.0 > 1.0 && (viewport_h.get_untracked() - b.size.height.0).abs() > 0.5 {
                viewport_h.set(b.size.height.0);
            }
        })
        // Use platform-native directional pan activation so outer scroll views
        // (especially on Android/iOS) yield immediately while keeping taps free
        // for inner CarouselItem tap-to-focus.
        .claim_touches(pan_claim)
        .keep_touches(true)
        .on_responder_grant({
            let spring_gen = Arc::clone(&spring_gen);
            move |e: &ResponderEvent| {
                spring_gen.fetch_add(1, Ordering::Relaxed);
                let base = position.get_untracked();
                drag.with(|d| {
                    d.active = true;
                    d.base_pos = base;
                    d.start_ms = e.timestamp;
                    d.last_dx = 0.0;
                    d.did_drag = true;
                    d.samples.clear();
                    d.record(e.timestamp, 0.0);
                });
            }
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let max_pos = move_max_pos();
            let stride = drag_stride(
                props.variant.get_untracked(),
                main_size_untracked(),
                props.gap.get_untracked(),
            );
            let is_vertical = props.orientation.get_untracked() == CarouselOrientation::Vertical;
            let delta_main = if is_vertical {
                e.gesture.delta.y.0
            } else {
                e.gesture.delta.x.0
            };
            let base = drag.with(|d| {
                d.record(e.timestamp, delta_main);
                d.base_pos
            });
            let raw = base - delta_main / stride;
            // Soft rubber-band resistance past either end.
            let next = if raw < 0.0 {
                raw * 0.25
            } else if raw > max_pos {
                max_pos + (raw - max_pos) * 0.25
            } else {
                raw
            };
            position.set(next);
        })
        .on_responder_release(move |e: &ResponderEvent| {
            let vel = if props.orientation.get_untracked() == CarouselOrientation::Vertical {
                e.gesture.vy
            } else {
                e.gesture.vx
            };
            finish_release(e.timestamp, vel);
        })
        .on_responder_terminate(move |e: &ResponderEvent| {
            let vel = if props.orientation.get_untracked() == CarouselOrientation::Vertical {
                e.gesture.vy
            } else {
                e.gesture.vx
            };
            finish_term(e.timestamp, vel);
        })
        .child(props.children)
}

/// Properties for [`CarouselItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    /// Optional title overlay displayed at the bottom of the card when expanded.
    pub title: Prop<Option<SharedString>>,
    /// Optional subtitle overlay below the title.
    pub subtitle: Prop<Option<SharedString>>,
    /// Explicit width override in logical pixels.
    pub width: Prop<Option<f32>>,
    /// Container color role, `surfaceContainerHigh` by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Custom item content.
    pub children: Prop<Children>,
}

/// A Material 3 Carousel slide rendered at full keyline width inside a masked rounded window
/// so text and imagery never squish during scroll morphing.
#[component]
pub fn CarouselItem(props: CarouselItemProps) -> impl IntoElement {
    let ctx = use_context::<CarouselContext>();
    let my_index = ctx
        .as_ref()
        .map(|c| {
            let idx = c.item_count.get();
            c.item_count.set(idx + 1);
            let count_cell = Rc::clone(&c.item_count);
            let count_sig = c.item_count_signal;
            effect(move || {
                let total = count_cell.get();
                untracked(|| {
                    if count_sig.get_untracked() != total {
                        count_sig.set(total);
                    }
                });
            });
            let count_cell = Rc::clone(&c.item_count);
            cleanup(move || {
                let next = count_cell.get().saturating_sub(1);
                count_cell.set(next);
                count_sig.try_set(next);
            });
            idx
        })
        .unwrap_or(0);

    let ctx_geom = ctx.clone();
    let geom = move || -> (f32, f32, f32, f32) {
        let Some(ref c) = ctx_geom else {
            return (0.0, 220.0, 220.0, 0.0);
        };
        layout_item(
            my_index,
            c.item_count_signal.get().max(c.item_count.get()),
            c.position.get(),
            c.variant.get(),
            c.main_size(),
            c.gap.get().max(0.0),
            props.width.get(),
        )
    };

    let ctx_orient_cap = ctx.clone();
    let geom_cap = geom.clone();
    let caption_opacity = move || -> f32 {
        let (_, vis_size, _, _) = geom_cap();
        let is_vertical = ctx_orient_cap
            .as_ref()
            .is_some_and(|c| c.orientation.get() == CarouselOrientation::Vertical);
        if is_vertical {
            ((vis_size - 72.0) / 48.0).clamp(0.0, 1.0)
        } else {
            ((vis_size - 104.0) / 56.0).clamp(0.0, 1.0)
        }
    };

    let ctx_h = ctx.clone();
    let height_px = move || px(ctx_h.as_ref().map(|c| c.item_height.get()).unwrap_or(220.0).max(80.0));

    let caption = dynamic(move || {
        let title = props.title.get();
        let subtitle = props.subtitle.get();
        if title.is_none() && subtitle.is_none() {
            return None;
        }
        let cap_op = caption_opacity.clone();
        Some(
            view()
                .flex_col()
                .gap(px(2.0))
                .px(px(16.0))
                .py(px(14.0))
                .bg(|| theme().adaptive(|c| c.surface_container_lowest).opacity(0.78))
                .opacity(cap_op)
                .when_some(title, |v, t| {
                    v.child(
                        text(t)
                            .number_of_lines(1)
                            .text_color(|| theme().adaptive(|c| c.on_surface))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::TitleMedium).style()
                                })
                            }),
                    )
                })
                .when_some(subtitle, |v, s| {
                    v.child(
                        text(s)
                            .number_of_lines(1)
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::BodySmall).style()
                                })
                            }),
                    )
                }),
        )
    });

    let ctx_sel = ctx.clone();
    let on_select = move || {
        if let Some(ref c) = ctx_sel {
            // FullScreen has no peek cards to tap-to-focus.
            if c.variant.get_untracked() == CarouselVariant::FullScreen {
                return;
            }
            (c.snap_to)(my_index as f32);
        }
    };

    let is_vert = {
        let ctx = ctx.clone();
        move || {
            ctx.as_ref()
                .is_some_and(|c| c.orientation.get() == CarouselOrientation::Vertical)
        }
    };
    let is_vert_left = is_vert.clone();
    let is_vert_top = is_vert.clone();
    let is_vert_w = is_vert.clone();
    let is_vert_h = is_vert.clone();
    let is_vert_in_left = is_vert.clone();
    let is_vert_in_top = is_vert.clone();
    let is_vert_in_w = is_vert.clone();
    let is_vert_in_h = is_vert;

    let ctx_w_outer = ctx.clone();
    let ctx_w_inner = ctx.clone();
    let height_px_outer = height_px.clone();
    let height_px_inner = height_px;

    let geom_left = geom.clone();
    let geom_top = geom.clone();
    let geom_w = geom.clone();
    let geom_h = geom.clone();
    let geom_in_left = geom.clone();
    let geom_in_top = geom.clone();
    let geom_in_w = geom.clone();
    let geom_in_h = geom;

    let item_bg = move || {
        props
            .container_color
            .get()
            .unwrap_or(ColorRole::SurfaceContainerHigh)
            .resolve()
    };
    let item_fg = || theme().adaptive(|c| c.on_surface);

    // Outer rounded mask window (`vis_size`) clips the fixed-size inner stage (`inner_size`) without squishing content.
    nsh_base::button()
        .accessibility_label(move || {
            props
                .title
                .get()
                .or_else(|| Some(SharedString::from(format!("Slide {}", my_index + 1))))
        })
        .absolute()
        .left(move || if is_vert_left() { px(0.0) } else { px(geom_left().0) })
        .top(move || if is_vert_top() { px(geom_top().0) } else { px(0.0) })
        .w(move || {
            if is_vert_w() {
                px(ctx_w_outer.as_ref().map(|c| c.viewport_w.get()).unwrap_or(600.0))
            } else {
                px(geom_w().1)
            }
        })
        .h(move || if is_vert_h() { px(geom_h().1) } else { height_px_outer() })
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .overflow_hidden()
        .bg(item_bg)
        .text_color(item_fg)
        .transition_colors()
        .ease_spring(MotionToken::DefaultEffects.spring())
        .hover(move |s| s.bg(move || state_layer(item_bg(), item_fg(), 0.08)))
        .active(move |s| s.bg(move || state_layer(item_bg(), item_fg(), 0.10)))
        .focus_visible(|s| {
            s.outline(px(3.0))
                .outline_offset(px(-3.0))
                .outline_color(|| theme().adaptive(|c| c.secondary))
        })
        .on_press(on_select)
        .child(
            view()
                .relative()
                .left(move || if is_vert_in_left() { px(0.0) } else { px(geom_in_left().3) })
                .top(move || if is_vert_in_top() { px(geom_in_top().3) } else { px(0.0) })
                .w(move || {
                    if is_vert_in_w() {
                        px(ctx_w_inner.as_ref().map(|c| c.viewport_w.get()).unwrap_or(600.0))
                    } else {
                        px(geom_in_w().2)
                    }
                })
                .h(move || if is_vert_in_h() { px(geom_in_h().2) } else { height_px_inner() })
                .flex_col()
                .justify_end()
                .child(view().flex_1().child(props.children))
                .child(caption),
        )
}
