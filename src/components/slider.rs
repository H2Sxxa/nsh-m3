use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_base::{SliderScale, SliderThumbContext, SliderValue};
use nsh_core::{
    Color,
    canvas::{Drawing, LineCap, LineJoin},
    element::Painter,
    geometry::Axis,
    prelude::*,
    time::Instant,
};

use crate::theme::{MotionToken, TypographyToken, design, theme};

const HANDLE_WIDTH: f32 = 4.0;
const HANDLE_GAP: f32 = 6.0;
const INNER_RADIUS: f32 = 2.0;
const STOP_DOT_RADIUS: f32 = 2.0;
const WAVY_THICKNESS: f32 = 4.0;
const WAVY_AMPLITUDE: f32 = 3.0;
const WAVY_WAVELENGTH: f32 = 36.0;
const WAVY_PERIOD_MS: f64 = 1100.0;
const DEFAULT_LENGTH: f32 = 240.0;

/// Material 3 Expressive slider track and handle scale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SliderSize {
    /// 16px track, 44px handle (M3E default).
    #[default]
    ExtraSmall,
    /// 24px track, 44px handle.
    Small,
    /// 40px track, 52px handle.
    Medium,
    /// 56px track, 68px handle.
    Large,
    /// 96px track, 108px handle.
    ExtraLarge,
}

#[derive(Clone, Copy)]
struct SizeMetrics {
    track: f32,
    handle_length: f32,
    outer_radius: f32,
}

impl SliderSize {
    const fn metrics(self) -> SizeMetrics {
        match self {
            Self::ExtraSmall => SizeMetrics {
                track: 16.0,
                handle_length: 44.0,
                outer_radius: 8.0,
            },
            Self::Small => SizeMetrics {
                track: 24.0,
                handle_length: 44.0,
                outer_radius: 8.0,
            },
            Self::Medium => SizeMetrics {
                track: 40.0,
                handle_length: 52.0,
                outer_radius: 12.0,
            },
            Self::Large => SizeMetrics {
                track: 56.0,
                handle_length: 68.0,
                outer_radius: 16.0,
            },
            Self::ExtraLarge => SizeMetrics {
                track: 96.0,
                handle_length: 108.0,
                outer_radius: 28.0,
            },
        }
    }
}

/// Properties for [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled value: a number, or `[start, end]` for a range slider.
    pub value: Prop<Option<SliderValue>>,
    /// Initial value when uncontrolled. Defaults to 0.
    #[prop(default)]
    pub default_value: Prop<SliderValue>,
    /// Minimum value. Defaults to 0.
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum value. Defaults to 100.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step increment. Set to 0 for continuous values. Defaults to 1.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Linear or logarithmic scale. Defaults to `"linear"`.
    #[prop(default)]
    pub scale: Prop<SliderScale>,
    /// Track orientation: `"horizontal"` (default) or `"vertical"`.
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// M3 Expressive track and handle size preset. Defaults to `"extraSmall"`.
    #[prop(default)]
    pub size: Prop<SliderSize>,
    /// Start the active fill from the center of the track (M3E Centered Slider). Ignored for range sliders.
    #[prop(default)]
    pub centered: Prop<bool>,
    /// Optional M3E inset icon rendered inside the track (best suited for `medium`, `large`, and `extraLarge` sizes).
    pub icon: Prop<Option<Slot>>,
    /// Render the active segment as an M3 Expressive wavy playback scrubber.
    #[prop(default)]
    pub wavy: Prop<bool>,
    /// Animate the wave phase when `wavy` is enabled (set false when paused to flatten). Defaults to true.
    #[prop(default = true)]
    pub playing: Prop<bool>,
    /// Show discrete tick marks along the track when `step > 0`. Defaults to false.
    #[prop(default)]
    pub ticks: Prop<bool>,
    /// Show a floating value indicator bubble above the handle while dragging or focused. Defaults to true.
    #[prop(default = true)]
    pub value_indicator: Prop<bool>,
    /// Disable interaction and dim the slider.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for the slider (or end handle on a range).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Accessible name for the start handle on a range slider.
    pub start_accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Value changed during a drag, track press, or key step.
    #[args(value)]
    Change(SliderValue),
    /// Interaction finished (pointer released or key step committed).
    #[args(value)]
    ChangeEnd(SliderValue),
}

fn animate_clock(
    motion: crate::theme::MotionScope,
    elapsed_ms: Signal<f64>,
    started: Instant,
    generation: Arc<AtomicU64>,
    my_generation: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_generation {
            return;
        }
        if motion.reduced() {
            elapsed_ms.set(0.0);
            return;
        }
        elapsed_ms.set(started.elapsed().as_secs_f64() * 1000.0);
        animate_clock(motion, elapsed_ms, started, generation, my_generation);
    });
}

#[derive(Clone, Copy)]
struct SpringAxis {
    pos: f32,
    vel: f32,
}

impl SpringAxis {
    fn step(&mut self, target: f32, dt: f32, spring: Spring) -> bool {
        (self.pos, self.vel) =
            crate::theme::step_spring(spring, self.pos, self.vel, target, dt);
        if (self.pos - target).abs() < 1e-4 && self.vel.abs() < 1e-3 {
            self.pos = target;
            self.vel = 0.0;
            true
        } else {
            false
        }
    }
}

struct SpringState {
    start: SpringAxis,
    end: SpringAxis,
    target: SliderValue,
    target_start_frac: f32,
    target_end_frac: f32,
    last_tick: Instant,
}

fn step_slider_spring(
    motion: crate::theme::MotionScope,
    state: Rc<RefCell<SpringState>>,
    visual_fractions: Signal<Option<(u64, (f32, f32))>>,
    generation: Arc<AtomicU64>,
    my_generation: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_generation {
            return;
        }
        if motion.reduced() {
            let mut st = state.borrow_mut();
            st.start = SpringAxis {
                pos: st.target_start_frac,
                vel: 0.0,
            };
            st.end = SpringAxis {
                pos: st.target_end_frac,
                vel: 0.0,
            };
            drop(st);
            visual_fractions.set(None);
            return;
        }

        let spring = motion.spring(MotionToken::FastSpatial);
        let now = Instant::now();
        let (next_pair, done) = {
            let mut st = state.borrow_mut();
            let dt = (now.duration_since(st.last_tick).as_secs_f32()).clamp(0.001, 0.05);
            st.last_tick = now;
            let (ts, te) = (st.target_start_frac, st.target_end_frac);
            let done_start = st.start.step(ts, dt, spring);
            let done_end = st.end.step(te, dt, spring);
            let done = done_start && done_end;
            ((st.start.pos.clamp(0.0, 1.0), st.end.pos.clamp(0.0, 1.0)), done)
        };
        if done {
            visual_fractions.set(None);
        } else {
            visual_fractions.set(Some((my_generation, next_pair)));
            step_slider_spring(motion, state, visual_fractions, generation, my_generation);
        }
    });
}

fn value_fraction(v: f64, min: f64, max: f64, scale: SliderScale) -> f32 {
    if !v.is_finite() || max <= min {
        return 0.0;
    }
    let clamped = v.clamp(min, max);
    let frac = match scale {
        SliderScale::Logarithmic if min > 0.0 => (clamped / min).ln() / (max / min).ln(),
        _ => (clamped - min) / (max - min),
    };
    (frac as f32).clamp(0.0, 1.0)
}

fn format_value(v: f64, step: f64) -> String {
    if !v.is_finite() {
        return "0".to_owned();
    }
    if step >= 1.0 || (v - v.round()).abs() < 1e-4 {
        format!("{}", v.round() as i64)
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

struct SliderColors {
    active: Color,
    track: Color,
    active_tick: Color,
    inactive_tick: Color,
}

fn resolved_colors(disabled: bool) -> SliderColors {
    let palette = theme();
    let colors = if dark() {
        &palette.dark
    } else {
        &palette.light
    };
    if disabled {
        let on_surface = Hsla::from(colors.on_surface);
        SliderColors {
            active: on_surface.opacity(0.38).into(),
            track: on_surface.opacity(0.12).into(),
            active_tick: Hsla::from(colors.surface).opacity(0.38).into(),
            inactive_tick: on_surface.opacity(0.38).into(),
        }
    } else {
        SliderColors {
            active: colors.primary,
            track: colors.secondary_container,
            active_tick: Hsla::from(colors.on_primary).opacity(0.65).into(),
            inactive_tick: Hsla::from(colors.on_secondary_container)
                .opacity(0.65)
                .into(),
        }
    }
}

fn fill_rounded_box(
    p: Painter,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radii: Corners<Points>,
    color: Color,
) -> Painter {
    if w <= 0.5 || h <= 0.5 {
        return p;
    }
    let max_r = (w.min(h) * 0.5).max(0.0);
    let clamp = |r: Points| px(r.0.clamp(0.0, max_r));
    let clamped = Corners {
        top_left: clamp(radii.top_left),
        top_right: clamp(radii.top_right),
        bottom_right: clamp(radii.bottom_right),
        bottom_left: clamp(radii.bottom_left),
    };
    p.fill_color(color)
        .begin_path()
        .round_rect_corners(
            Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
            clamped,
        )
        .fill()
}

fn stroke_wavy_horizontal(
    mut p: Painter,
    x0: f32,
    x1: f32,
    cy: f32,
    amplitude: f32,
    phase: f32,
    color: Color,
) -> Painter {
    if x1 <= x0 + 0.5 {
        return p;
    }
    p = p
        .stroke_color(color)
        .line_width(WAVY_THICKNESS)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        .begin_path();
    if amplitude <= 0.05 {
        return p.move_to(x0, cy).line_to(x1, cy).stroke();
    }
    let span = x1 - x0;
    let steps = ((span / 2.0).ceil() as usize).max(2);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + span * t;
        let y = cy + amplitude * (TAU * x / WAVY_WAVELENGTH - phase).sin();
        p = if i == 0 {
            p.move_to(x, y)
        } else {
            p.line_to(x, y)
        };
    }
    p.stroke()
}

#[allow(clippy::too_many_arguments)]
fn draw_slider(
    width: f32,
    height: f32,
    axis: Axis,
    metrics: SizeMetrics,
    is_range: bool,
    centered: bool,
    f_start: f32,
    f_end: f32,
    min: f64,
    max: f64,
    step: f64,
    wavy: bool,
    playing: bool,
    ticks: bool,
    disabled: bool,
    elapsed_ms: f64,
) -> Drawing {
    let mut p = Painter::new();
    let colors = resolved_colors(disabled);
    let gap = HANDLE_WIDTH * 0.5 + HANDLE_GAP;
    let outer = px(metrics.outer_radius);
    let inner = px(INNER_RADIUS);
    let is_centered = centered && !is_range;

    match axis {
        Axis::Horizontal => {
            if width <= 2.0 {
                return p.finish();
            }
            let cy = height * 0.5;
            let track_h = if wavy { WAVY_THICKNESS } else { metrics.track };
            let ty = cy - track_h * 0.5;
            let x_start = f_start * width;
            let x_end = f_end * width;

            if is_range {
                // Leading inactive segment
                let lead_end = (x_start - gap).max(0.0);
                p = fill_rounded_box(
                    p,
                    0.0,
                    ty,
                    lead_end,
                    track_h,
                    Corners {
                        top_left: outer,
                        bottom_left: outer,
                        top_right: inner,
                        bottom_right: inner,
                    },
                    colors.track,
                );
                // Active middle segment
                let act_x0 = (x_start + gap).min(width);
                let act_x1 = (x_end - gap).max(act_x0);
                if wavy {
                    let phase = ((elapsed_ms % WAVY_PERIOD_MS) / WAVY_PERIOD_MS) as f32 * TAU;
                    let amp = if playing { WAVY_AMPLITUDE } else { 0.0 };
                    p = stroke_wavy_horizontal(p, act_x0, act_x1, cy, amp, phase, colors.active);
                } else {
                    p = fill_rounded_box(
                        p,
                        act_x0,
                        ty,
                        act_x1 - act_x0,
                        track_h,
                        Corners::all(inner),
                        colors.active,
                    );
                }
                // Trailing inactive segment
                let trail_x0 = (x_end + gap).min(width);
                p = fill_rounded_box(
                    p,
                    trail_x0,
                    ty,
                    width - trail_x0,
                    track_h,
                    Corners {
                        top_left: inner,
                        bottom_left: inner,
                        top_right: outer,
                        bottom_right: outer,
                    },
                    colors.track,
                );
            } else if is_centered {
                let x_mid = width * 0.5;
                let center_half = HANDLE_GAP * 0.5;
                let left_end = (x_end - gap).max(0.0);
                let right_x0 = (x_end + gap).min(width);
                if x_end > x_mid {
                    let left_inactive_end = (x_mid - center_half).min(left_end).max(0.0);
                    p = fill_rounded_box(
                        p,
                        0.0,
                        ty,
                        left_inactive_end,
                        track_h,
                        Corners {
                            top_left: outer,
                            bottom_left: outer,
                            top_right: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    let act_x0 = x_mid + center_half;
                    if left_end > act_x0 + 0.5 {
                        p = fill_rounded_box(
                            p,
                            act_x0,
                            ty,
                            left_end - act_x0,
                            track_h,
                            Corners::all(inner),
                            colors.active,
                        );
                    }
                    p = fill_rounded_box(
                        p,
                        right_x0,
                        ty,
                        width - right_x0,
                        track_h,
                        Corners {
                            top_left: inner,
                            bottom_left: inner,
                            top_right: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                } else if x_end < x_mid {
                    p = fill_rounded_box(
                        p,
                        0.0,
                        ty,
                        left_end,
                        track_h,
                        Corners {
                            top_left: outer,
                            bottom_left: outer,
                            top_right: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    let act_x1 = x_mid - center_half;
                    if act_x1 > right_x0 + 0.5 {
                        p = fill_rounded_box(
                            p,
                            right_x0,
                            ty,
                            act_x1 - right_x0,
                            track_h,
                            Corners::all(inner),
                            colors.active,
                        );
                    }
                    let right_inactive_x0 = (x_mid + center_half).max(right_x0).min(width);
                    p = fill_rounded_box(
                        p,
                        right_inactive_x0,
                        ty,
                        width - right_inactive_x0,
                        track_h,
                        Corners {
                            top_left: inner,
                            bottom_left: inner,
                            top_right: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                } else {
                    p = fill_rounded_box(
                        p,
                        0.0,
                        ty,
                        left_end,
                        track_h,
                        Corners {
                            top_left: outer,
                            bottom_left: outer,
                            top_right: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    p = fill_rounded_box(
                        p,
                        right_x0,
                        ty,
                        width - right_x0,
                        track_h,
                        Corners {
                            top_left: inner,
                            bottom_left: inner,
                            top_right: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                }
                // Stop dots at both ends when not covered by the handle
                if !ticks {
                    let inset = (track_h * 0.5).max(STOP_DOT_RADIUS * 2.0);
                    if left_end > inset + STOP_DOT_RADIUS * 2.0 {
                        p = p
                            .fill_color(colors.active)
                            .begin_path()
                            .arc(inset, cy, STOP_DOT_RADIUS, 0.0, TAU)
                            .fill();
                    }
                    if width - right_x0 > inset + STOP_DOT_RADIUS * 2.0 {
                        p = p
                            .fill_color(colors.active)
                            .begin_path()
                            .arc(width - inset, cy, STOP_DOT_RADIUS, 0.0, TAU)
                            .fill();
                    }
                }
            } else {
                // Single slider: active from 0 to x_end - gap
                let act_end = (x_end - gap).max(0.0);
                if wavy {
                    let r = WAVY_THICKNESS * 0.5;
                    let phase = ((elapsed_ms % WAVY_PERIOD_MS) / WAVY_PERIOD_MS) as f32 * TAU;
                    let amp = if playing && f_end > 0.02 {
                        WAVY_AMPLITUDE
                    } else {
                        0.0
                    };
                    p = stroke_wavy_horizontal(p, r, act_end, cy, amp, phase, colors.active);
                } else {
                    p = fill_rounded_box(
                        p,
                        0.0,
                        ty,
                        act_end,
                        track_h,
                        Corners {
                            top_left: outer,
                            bottom_left: outer,
                            top_right: inner,
                            bottom_right: inner,
                        },
                        colors.active,
                    );
                }
                // Inactive from x_end + gap to width
                let track_x0 = (x_end + gap).min(width);
                p = fill_rounded_box(
                    p,
                    track_x0,
                    ty,
                    width - track_x0,
                    track_h,
                    Corners {
                        top_left: inner,
                        bottom_left: inner,
                        top_right: outer,
                        bottom_right: outer,
                    },
                    colors.track,
                );
                // Trailing stop dot
                if !ticks && width - track_x0 > STOP_DOT_RADIUS * 4.0 {
                    let dot_x = width - (track_h * 0.5).max(STOP_DOT_RADIUS * 2.0);
                    p = p
                        .fill_color(colors.active)
                        .begin_path()
                        .arc(dot_x, cy, STOP_DOT_RADIUS, 0.0, TAU)
                        .fill();
                }
            }

            if ticks && step > 0.0 && max > min {
                let count = ((max - min) / step).round() as usize;
                if (2..=40).contains(&count) {
                    for i in 0..=count {
                        let frac = i as f32 / count as f32;
                        let tx = (STOP_DOT_RADIUS * 2.0)
                            + frac * (width - STOP_DOT_RADIUS * 4.0).max(0.0);
                        let near_handle = (tx - x_end).abs() < gap + 3.0
                            || (is_range && (tx - x_start).abs() < gap + 3.0);
                        let near_center = is_centered
                            && (tx - width * 0.5).abs() < HANDLE_GAP * 0.5 + STOP_DOT_RADIUS;
                        if near_handle || near_center {
                            continue;
                        }
                        let is_active = if is_range {
                            frac >= f_start && frac <= f_end
                        } else if is_centered {
                            let lo = f_end.min(0.5);
                            let hi = f_end.max(0.5);
                            frac >= lo && frac <= hi
                        } else {
                            frac <= f_end
                        };
                        let dot_color = if is_active {
                            colors.active_tick
                        } else {
                            colors.inactive_tick
                        };
                        p = p
                            .fill_color(dot_color)
                            .begin_path()
                            .arc(tx, cy, STOP_DOT_RADIUS, 0.0, TAU)
                            .fill();
                    }
                }
            }
        }
        Axis::Vertical => {
            if height <= 2.0 {
                return p.finish();
            }
            let cx = width * 0.5;
            let track_w = metrics.track;
            let tx = cx - track_w * 0.5;
            // Vertical slider has min at bottom (y = height), max at top (y = 0)
            let y_start = (1.0 - f_start) * height;
            let y_end = (1.0 - f_end) * height;

            if is_range {
                // Top inactive (0 .. y_end - gap)
                let top_h = (y_end - gap).max(0.0);
                p = fill_rounded_box(
                    p,
                    tx,
                    0.0,
                    track_w,
                    top_h,
                    Corners {
                        top_left: outer,
                        top_right: outer,
                        bottom_left: inner,
                        bottom_right: inner,
                    },
                    colors.track,
                );
                // Middle active (y_end + gap .. y_start - gap)
                let act_y0 = (y_end + gap).min(height);
                let act_y1 = (y_start - gap).max(act_y0);
                p = fill_rounded_box(
                    p,
                    tx,
                    act_y0,
                    track_w,
                    act_y1 - act_y0,
                    Corners::all(inner),
                    colors.active,
                );
                // Bottom inactive (y_start + gap .. height)
                let bot_y0 = (y_start + gap).min(height);
                p = fill_rounded_box(
                    p,
                    tx,
                    bot_y0,
                    track_w,
                    height - bot_y0,
                    Corners {
                        top_left: inner,
                        top_right: inner,
                        bottom_left: outer,
                        bottom_right: outer,
                    },
                    colors.track,
                );
            } else if is_centered {
                let y_mid = height * 0.5;
                let center_half = HANDLE_GAP * 0.5;
                let top_h = (y_end - gap).max(0.0);
                let bot_y0 = (y_end + gap).min(height);
                if y_end < y_mid {
                    p = fill_rounded_box(
                        p,
                        tx,
                        0.0,
                        track_w,
                        top_h,
                        Corners {
                            top_left: outer,
                            top_right: outer,
                            bottom_left: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    let act_y1 = y_mid - center_half;
                    if act_y1 > bot_y0 + 0.5 {
                        p = fill_rounded_box(
                            p,
                            tx,
                            bot_y0,
                            track_w,
                            act_y1 - bot_y0,
                            Corners::all(inner),
                            colors.active,
                        );
                    }
                    let bot_inactive_y0 = (y_mid + center_half).max(bot_y0).min(height);
                    p = fill_rounded_box(
                        p,
                        tx,
                        bot_inactive_y0,
                        track_w,
                        height - bot_inactive_y0,
                        Corners {
                            top_left: inner,
                            top_right: inner,
                            bottom_left: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                } else if y_end > y_mid {
                    let top_inactive_h = (y_mid - center_half).min(top_h).max(0.0);
                    p = fill_rounded_box(
                        p,
                        tx,
                        0.0,
                        track_w,
                        top_inactive_h,
                        Corners {
                            top_left: outer,
                            top_right: outer,
                            bottom_left: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    let act_y0 = y_mid + center_half;
                    if top_h > act_y0 + 0.5 {
                        p = fill_rounded_box(
                            p,
                            tx,
                            act_y0,
                            track_w,
                            top_h - act_y0,
                            Corners::all(inner),
                            colors.active,
                        );
                    }
                    p = fill_rounded_box(
                        p,
                        tx,
                        bot_y0,
                        track_w,
                        height - bot_y0,
                        Corners {
                            top_left: inner,
                            top_right: inner,
                            bottom_left: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                } else {
                    p = fill_rounded_box(
                        p,
                        tx,
                        0.0,
                        track_w,
                        top_h,
                        Corners {
                            top_left: outer,
                            top_right: outer,
                            bottom_left: inner,
                            bottom_right: inner,
                        },
                        colors.track,
                    );
                    p = fill_rounded_box(
                        p,
                        tx,
                        bot_y0,
                        track_w,
                        height - bot_y0,
                        Corners {
                            top_left: inner,
                            top_right: inner,
                            bottom_left: outer,
                            bottom_right: outer,
                        },
                        colors.track,
                    );
                }
            } else {
                // Top inactive (0 .. y_end - gap)
                let top_h = (y_end - gap).max(0.0);
                p = fill_rounded_box(
                    p,
                    tx,
                    0.0,
                    track_w,
                    top_h,
                    Corners {
                        top_left: outer,
                        top_right: outer,
                        bottom_left: inner,
                        bottom_right: inner,
                    },
                    colors.track,
                );
                // Bottom active (y_end + gap .. height)
                let act_y0 = (y_end + gap).min(height);
                p = fill_rounded_box(
                    p,
                    tx,
                    act_y0,
                    track_w,
                    height - act_y0,
                    Corners {
                        top_left: inner,
                        top_right: inner,
                        bottom_left: outer,
                        bottom_right: outer,
                    },
                    colors.active,
                );
            }
        }
    }
    p.finish()
}

/// An M3 Expressive slider built on `nsh_base::Slider` supporting 5 size presets,
/// wavy playback scrubbers, discrete ticks, range selection, vertical orientation,
/// and floating value indicators.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let controlled = props.value;
    let internal = signal(props.default_value.get_untracked());
    let drag_pending = signal(None::<SliderValue>);
    let current_value = move || {
        drag_pending
            .get()
            .or_else(|| controlled.get())
            .unwrap_or_else(|| internal.get())
    };
    let in_drag = Rc::new(Cell::new(false));
    let snap_next = Rc::new(Cell::new(false));

    let min = props.min;
    let max = props.max;
    let step = props.step;
    let scale = props.scale;
    let disabled = props.disabled;
    let value_indicator = props.value_indicator;

    let target_fractions = move || {
        let v = current_value();
        let (lo, hi, sc) = (min.get(), max.get(), scale.get());
        (
            value_fraction(v.start(), lo, hi, sc),
            value_fraction(v.end(), lo, hi, sc),
        )
    };

    let init_val = controlled
        .get_untracked()
        .unwrap_or_else(|| internal.get_untracked());
    let (init_start, init_end) = (
        value_fraction(
            init_val.start(),
            min.get_untracked(),
            max.get_untracked(),
            scale.get_untracked(),
        ),
        value_fraction(
            init_val.end(),
            min.get_untracked(),
            max.get_untracked(),
            scale.get_untracked(),
        ),
    );
    let visual_fractions = signal(None::<(u64, (f32, f32))>);
    let spring_state = Rc::new(RefCell::new(SpringState {
        start: SpringAxis {
            pos: init_start,
            vel: 0.0,
        },
        end: SpringAxis {
            pos: init_end,
            vel: 0.0,
        },
        target: init_val,
        target_start_frac: init_start,
        target_end_frac: init_end,
        last_tick: Instant::now(),
    }));
    let spring_gen = Arc::new(AtomicU64::new(0));
    {
        let spring_state = Rc::clone(&spring_state);
        let spring_gen = Arc::clone(&spring_gen);
        let snap_next = Rc::clone(&snap_next);
        effect(move || {
            let v = current_value();
            let (ts, te) = target_fractions();
            let reduced = motion.reduced();
            let immediate = reduced || snap_next.replace(false);
            let mut st = spring_state.borrow_mut();
            st.target = v;
            st.target_start_frac = ts;
            st.target_end_frac = te;
            if immediate {
                st.start = SpringAxis { pos: ts, vel: 0.0 };
                st.end = SpringAxis { pos: te, vel: 0.0 };
                drop(st);
                spring_gen.fetch_add(1, Ordering::Relaxed);
                return;
            }
            let delta = (st.start.pos - ts).abs().max((st.end.pos - te).abs());
            if delta > 1e-4 {
                st.last_tick = Instant::now();
                let next_gen = spring_gen.fetch_add(1, Ordering::Relaxed) + 1;
                drop(st);
                step_slider_spring(
                    motion,
                    Rc::clone(&spring_state),
                    visual_fractions,
                    Arc::clone(&spring_gen),
                    next_gen,
                );
            }
        });
    }

    let effective_fractions = {
        let spring_gen = Arc::clone(&spring_gen);
        move || {
            if motion.reduced() || drag_pending.get().is_some() {
                return target_fractions();
            }
            let cur_gen = spring_gen.load(Ordering::Relaxed);
            match visual_fractions.get() {
                Some((gen_id, pair)) if gen_id == cur_gen => pair,
                _ => target_fractions(),
            }
        }
    };

    let axis = props.axis.get_untracked();
    let measured = signal(match axis {
        Axis::Horizontal => Size::new(px(DEFAULT_LENGTH), px(44.0)),
        Axis::Vertical => Size::new(px(44.0), px(DEFAULT_LENGTH)),
    });

    let elapsed_ms = signal(0.0_f64);
    let generation = Arc::new(AtomicU64::new(0));
    let should_animate =
        move || props.wavy.get() && props.playing.get() && !disabled.get() && !motion.reduced();
    {
        let generation = Arc::clone(&generation);
        effect(move || {
            let next_gen = generation.fetch_add(1, Ordering::Relaxed) + 1;
            if should_animate() {
                animate_clock(
                    motion,
                    elapsed_ms,
                    Instant::now(),
                    Arc::clone(&generation),
                    next_gen,
                );
            }
        });
    }

    let metrics = move || props.size.get().metrics();
    let cross_extent = move || metrics().handle_length;

    let track_canvas = canvas({
        let effective_fractions = effective_fractions.clone();
        move || {
            let sz = measured.get();
            let (f_start, f_end) = effective_fractions();
            draw_slider(
                sz.width.0,
                sz.height.0,
                axis,
                metrics(),
                current_value().is_range(),
                props.centered.get(),
                f_start,
                f_end,
                min.get(),
                max.get(),
                step.get(),
                props.wavy.get(),
                props.playing.get(),
                props.ticks.get(),
                disabled.get(),
                if should_animate() {
                    elapsed_ms.get()
                } else {
                    0.0
                },
            )
        }
    })
    .absolute()
    .inset_0()
    .app_class("pointer-events-none");

    let thumb_fractions = effective_fractions.clone();
    let base_slider = nsh_base::slider()
        .w_full()
        .h_full()
        .value(move || Some(current_value()))
        .min(min)
        .max(max)
        .step(step)
        .scale(scale)
        .axis(axis)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .start_accessibility_label(props.start_accessibility_label)
        .on_change({
            let in_drag = Rc::clone(&in_drag);
            let snap_next = Rc::clone(&snap_next);
            let spring_state = Rc::clone(&spring_state);
            let spring_gen = Arc::clone(&spring_gen);
            move |next: &SliderValue| {
                let already_dragging = in_drag.replace(true);
                if already_dragging {
                    // Continuous drag: cancel any in-flight spring and follow the pointer 1:1.
                    snap_next.set(true);
                    drag_pending.set(Some(*next));
                    let (lo, hi, sc) = (min.get_untracked(), max.get_untracked(), scale.get_untracked());
                    let pair = (
                        value_fraction(next.start(), lo, hi, sc),
                        value_fraction(next.end(), lo, hi, sc),
                    );
                    let mut st = spring_state.borrow_mut();
                    st.start = SpringAxis { pos: pair.0, vel: 0.0 };
                    st.end = SpringAxis { pos: pair.1, vel: 0.0 };
                    st.target = *next;
                    st.target_start_frac = pair.0;
                    st.target_end_frac = pair.1;
                    drop(st);
                    spring_gen.fetch_add(1, Ordering::Relaxed);
                    visual_fractions.set(None);
                }
                if controlled.get_untracked().is_none() {
                    internal.set(*next);
                }
                cx.emit(SliderEvent::Change(*next));
            }
        })
        .on_change_end({
            let in_drag = Rc::clone(&in_drag);
            move |next: &SliderValue| {
                in_drag.set(false);
                if controlled.get_untracked().is_none() {
                    internal.set(*next);
                }
                drag_pending.set(None);
                cx.emit(SliderEvent::ChangeEnd(*next));
            }
        })
        .track_style(move |s| match axis {
            Axis::Horizontal => s.w_full().h(px(cross_extent())).justify_center(),
            Axis::Vertical => s.h_full().w(px(cross_extent())).items_center(),
        })
        .indicator_style(move |s| match axis {
            Axis::Horizontal => s.w_full().h(px(cross_extent())),
            Axis::Vertical => s.h_full().w(px(cross_extent())),
        })
        .thumb_class("group focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-m3-secondary")
        .thumb_style(move |s| {
            let len = cross_extent();
            match axis {
                Axis::Horizontal => s.w(px(HANDLE_WIDTH + HANDLE_GAP * 2.0)).h(px(len)),
                Axis::Vertical => s.w(px(len)).h(px(HANDLE_WIDTH + HANDLE_GAP * 2.0)),
            }
            .rounded_full()
            .bg(AdaptiveColor::TRANSPARENT)
        })
        .render_thumb(move |ctx: &SliderThumbContext| {
            let is_start = ctx.start;
            let label = move || {
                let v = current_value();
                let num = if is_start { v.start() } else { v.end() };
                format_value(num, step.get())
            };
            let delta = {
                let effective_fractions = thumb_fractions.clone();
                move || {
                    let (vs, ve) = effective_fractions();
                    let (ts, te) = target_fractions();
                    let (vf, tf) = if is_start { (vs, ts) } else { (ve, te) };
                    let sz = measured.get();
                    match axis {
                        Axis::Horizontal => (vf - tf) * sz.width.0,
                        Axis::Vertical => (tf - vf) * sz.height.0,
                    }
                }
            };
            let handle_bar = view()
                .map(|v| match axis {
                    Axis::Horizontal => v
                        .w(px(HANDLE_WIDTH))
                        .h(move || px(cross_extent()))
                        .app_class("group-data-dragging:scale-x-50 transition-transform"),
                    Axis::Vertical => v
                        .w(move || px(cross_extent()))
                        .h(px(HANDLE_WIDTH))
                        .app_class("group-data-dragging:scale-y-50 transition-transform"),
                })
                .rounded_full()
                .bg(move || {
                    if disabled.get() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else {
                        theme().adaptive(|c| c.primary)
                    }
                })
                .style_with(MotionToken::FastSpatial.transition());

            view()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .style_with(move |s| match axis {
                    Axis::Horizontal => s.translate_x(px(delta())),
                    Axis::Vertical => s.translate_y(px(delta())),
                })
                .child(handle_bar)
                .child(dynamic(move || {
                    value_indicator.get().then(|| {
                        view()
                            .absolute()
                            .map(|v| match axis {
                                Axis::Horizontal => v
                                    .bottom(px(cross_extent() + 10.0))
                                    .left(relative(0.5))
                                    .translate_x(relative(-0.5)),
                                Axis::Vertical => v
                                    .left(px(cross_extent() + 10.0))
                                    .top(relative(0.5))
                                    .translate_y(relative(-0.5)),
                            })
                            .min_w(px(44.0))
                            .min_h(px(28.0))
                            .px(px(12.0))
                            .py(px(6.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(|| theme().adaptive(|c| c.inverse_surface))
                            .text_color(|| theme().adaptive(|c| c.inverse_on_surface))
                            .app_class(
                                "opacity-0 scale-90 group-data-dragging:opacity-100 group-data-dragging:scale-100 \
                                 group-focus-visible:opacity-100 group-focus-visible:scale-100 transition-all",
                            )
                            .style_with(MotionToken::FastSpatial.transition())
                            .child(
                                text(label)
                                    .flex_shrink_0()
                                    .number_of_lines(1)
                                    .text_center()
                                    .state_inline_style(|| {
                                        design(|d| {
                                            d.typography
                                                .resolve(TypographyToken::LabelMedium)
                                                .style()
                                        })
                                    }),
                            )
                    })
                }))
        });

    {
        let generation = Arc::clone(&generation);
        let spring_gen = Arc::clone(&spring_gen);
        cleanup(move || {
            generation.fetch_add(1, Ordering::Relaxed);
            spring_gen.fetch_add(1, Ordering::Relaxed);
        });
    }

    let inset_icon = {
        let effective_fractions = effective_fractions.clone();
        props.icon.place(move |slot| {
            let icon_sz = move || match props.size.get() {
                SliderSize::ExtraSmall | SliderSize::Small => 18.0,
                SliderSize::Medium | SliderSize::Large => 24.0,
                SliderSize::ExtraLarge => 32.0,
            };
            let pad = move || match props.size.get() {
                SliderSize::ExtraSmall | SliderSize::Small => 6.0,
                SliderSize::Medium => 10.0,
                SliderSize::Large => 14.0,
                SliderSize::ExtraLarge => 20.0,
            };
            let on_active = {
                let effective_fractions = effective_fractions.clone();
                move || {
                    let (_, f_end) = effective_fractions();
                    let sz = measured.get();
                    let threshold = pad() + icon_sz() + HANDLE_WIDTH * 0.5 + HANDLE_GAP;
                    if props.centered.get() || current_value().is_range() {
                        false
                    } else {
                        match axis {
                            Axis::Horizontal => f_end * sz.width.0 > threshold,
                            Axis::Vertical => f_end * sz.height.0 > threshold,
                        }
                    }
                }
            };
            let fg = move || {
                if disabled.get() {
                    theme().adaptive(|c| c.on_surface).opacity(0.38)
                } else if on_active() {
                    theme().adaptive(|c| c.on_primary)
                } else {
                    theme().adaptive(|c| c.on_secondary_container)
                }
            };
            slot.absolute()
                .pointer_events(PointerEvents::None)
                .items_center()
                .justify_center()
                .size(move || px(icon_sz()))
                .text_color(fg)
                .style_with(move |s| match axis {
                    Axis::Horizontal => s
                        .left(px(pad()))
                        .top(relative(0.5))
                        .translate_y(relative(-0.5)),
                    Axis::Vertical => s
                        .bottom(px(pad()))
                        .left(relative(0.5))
                        .translate_x(relative(-0.5)),
                })
        })
    };

    let in_drag_up = Rc::clone(&in_drag);
    let in_drag_leave = Rc::clone(&in_drag);
    view()
        .relative()
        .map(|v| match axis {
            Axis::Horizontal => v.w_full().h(move || px(cross_extent())),
            Axis::Vertical => v.h(px(DEFAULT_LENGTH)).w(move || px(cross_extent())),
        })
        .on_mouse_up(move |_: &MouseEvent| {
            in_drag_up.set(false);
            if drag_pending.get_untracked().is_some() {
                drag_pending.set(None);
            }
        })
        .on_mouse_leave(move |e: &MouseEvent| {
            if e.pressed_button.is_none() {
                in_drag_leave.set(false);
                if drag_pending.get_untracked().is_some() {
                    drag_pending.set(None);
                }
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            if bounds.size.width.0 > 0.0 && bounds.size.height.0 > 0.0 {
                measured.set(bounds.size);
            }
        })
        .child(track_canvas)
        .child(inset_icon)
        .child(base_slider)
}
