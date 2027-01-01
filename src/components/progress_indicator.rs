use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_core::{
    AccessibilityValue, Color,
    canvas::{Drawing, LineCap, LineJoin},
    element::Painter,
    prelude::*,
    time::Instant,
};

use crate::theme::theme;

const LINEAR_DEFAULT_WIDTH: f32 = 240.0;
const LINEAR_DEFAULT_THICKNESS: f32 = 4.0;
const LINEAR_DEFAULT_WAVELENGTH: f32 = 40.0;
const LINEAR_DEFAULT_AMPLITUDE: f32 = 3.0;
const LINEAR_DEFAULT_GAP: f32 = 4.0;
const LINEAR_INDETERMINATE_MS: f64 = 1800.0;
const LINEAR_WAVE_PERIOD_MS: f64 = 1000.0;

const CIRCULAR_DEFAULT_SIZE: f32 = 40.0;
const CIRCULAR_WAVY_DEFAULT_SIZE: f32 = 48.0;
const CIRCULAR_DEFAULT_THICKNESS: f32 = 4.0;
const CIRCULAR_DEFAULT_WAVELENGTH: f32 = 15.0;
const CIRCULAR_DEFAULT_AMPLITUDE: f32 = 1.6;
const CIRCULAR_DEFAULT_GAP: f32 = 4.0;
const CIRCULAR_INDETERMINATE_MS: f64 = 1332.0;
const CIRCULAR_ROTATION_MS: f64 = 4500.0;
const CIRCULAR_WAVE_PERIOD_MS: f64 = 1600.0;

/// Properties for [`LinearProgressIndicator`].
#[derive(Clone, Debug, PartialEq, Props)]
pub struct LinearProgressIndicatorProps {
    /// Progress from 0.0 to 1.0. Omit for an indeterminate indicator.
    pub value: Prop<Option<f32>>,
    /// Render the M3 Expressive wavy active indicator.
    #[prop(default)]
    pub wavy: Prop<bool>,
    /// Stroke thickness in logical pixels. Defaults to 4.
    pub thickness: Prop<Option<f32>>,
    /// Gap between active indicator and track in logical pixels. Defaults to 4.
    pub gap: Prop<Option<f32>>,
    /// Wavelength in logical pixels when `wavy` is enabled. Defaults to 40.
    pub wavelength: Prop<Option<f32>>,
    /// Wave amplitude in logical pixels when `wavy` is enabled. Defaults to 3.
    pub amplitude: Prop<Option<f32>>,
    /// Show the trailing stop dot on determinate tracks. Defaults to true.
    pub stop_indicator: Prop<Option<bool>>,
    /// Accessible name announced for the progress bar.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Properties for [`CircularProgressIndicator`].
#[derive(Clone, Debug, PartialEq, Props)]
pub struct CircularProgressIndicatorProps {
    /// Progress from 0.0 to 1.0. Omit for an indeterminate indicator.
    pub value: Prop<Option<f32>>,
    /// Render the M3 Expressive wavy active arc.
    #[prop(default)]
    pub wavy: Prop<bool>,
    /// Outer diameter in logical pixels. Defaults to 40 (48 when `wavy`).
    pub size: Prop<Option<f32>>,
    /// Stroke thickness in logical pixels. Defaults to 4.
    pub thickness: Prop<Option<f32>>,
    /// Gap between active arc and track in logical pixels. Defaults to 4.
    pub gap: Prop<Option<f32>>,
    /// Wavelength along the circumference when `wavy` is enabled. Defaults to 15.
    pub wavelength: Prop<Option<f32>>,
    /// Radial wave amplitude in logical pixels when `wavy` is enabled. Defaults to 1.6.
    pub amplitude: Prop<Option<f32>>,
    /// Accessible name announced for the progress bar.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn clamp_progress(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

fn resolved_colors() -> (Color, Color) {
    let palette = theme();
    let colors = if dark() {
        &palette.dark
    } else {
        &palette.light
    };
    (colors.primary, colors.secondary_container)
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

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn cubic_ease(t: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let mut u = t;
    for _ in 0..5 {
        let inv = 1.0 - u;
        let x = 3.0 * inv * inv * u * x1 + 3.0 * inv * u * u * x2 + u * u * u;
        let dx = 3.0 * inv * inv * x1 + 6.0 * inv * u * (x2 - x1) + 3.0 * u * u * (1.0 - x2);
        if dx.abs() < 1e-5 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let inv = 1.0 - u;
    3.0 * inv * inv * u * y1 + 3.0 * inv * u * u * y2 + u * u * u
}

fn linear_indeterminate_segments(elapsed_ms: f64) -> [(f32, f32); 2] {
    let cycle = ((elapsed_ms % LINEAR_INDETERMINATE_MS) / LINEAR_INDETERMINATE_MS) as f32;
    let head1 = cubic_ease(cycle / 0.417, 0.2, 0.0, 0.8, 1.0);
    let tail1 = cubic_ease((cycle - 0.185) / 0.472, 0.4, 0.0, 1.0, 1.0);
    let head2 = cubic_ease((cycle - 0.556) / 0.315, 0.0, 0.0, 0.65, 1.0);
    let tail2 = cubic_ease((cycle - 0.704) / 0.296, 0.1, 0.0, 0.45, 1.0);
    [(tail1, head1), (tail2, head2)]
}

#[derive(Clone, Copy)]
struct WaveParams {
    wavy: bool,
    amplitude: f32,
    wavelength: f32,
    phase: f32,
}

fn stroke_linear_segment(mut p: Painter, x0: f32, x1: f32, cy: f32, wave: WaveParams) -> Painter {
    if x1 <= x0 {
        return p;
    }
    p = p.begin_path();
    if !wave.wavy || wave.amplitude <= 0.05 || wave.wavelength <= 1.0 {
        return p.move_to(x0, cy).line_to(x1, cy).stroke();
    }
    let span = x1 - x0;
    let steps = ((span / 2.0).ceil() as usize).max(2);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + span * t;
        let y = cy + wave.amplitude * (TAU * x / wave.wavelength - wave.phase).sin();
        p = if i == 0 {
            p.move_to(x, y)
        } else {
            p.line_to(x, y)
        };
    }
    p.stroke()
}

#[allow(clippy::too_many_arguments)]
fn draw_linear(
    motion: crate::theme::MotionScope,
    width: f32,
    height: f32,
    value: Option<f32>,
    wavy: bool,
    thickness: f32,
    gap: f32,
    wavelength: f32,
    amplitude: f32,
    stop_indicator: bool,
    elapsed_ms: f64,
    active_color: Color,
    track_color: Color,
) -> Drawing {
    let mut p = Painter::new()
        .line_width(thickness)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);
    if width <= thickness {
        return p.finish();
    }
    let r = thickness * 0.5;
    let cy = height * 0.5;
    let usable = (width - thickness).max(0.0);
    let phase = ((elapsed_ms % LINEAR_WAVE_PERIOD_MS) / LINEAR_WAVE_PERIOD_MS) as f32 * TAU;

    match value {
        Some(raw) => {
            let progress = clamp_progress(raw);
            let active_len = usable * progress;
            let active_end = r + active_len;
            let track_start = if progress > 0.0 {
                (active_end + gap + thickness).min(width - r)
            } else {
                r
            };
            if width - r > track_start + 0.5 {
                p = p
                    .stroke_color(track_color)
                    .begin_path()
                    .move_to(track_start, cy)
                    .line_to(width - r, cy)
                    .stroke();
            }
            if progress > 0.0 {
                let ramp = smoothstep(progress / 0.1) * smoothstep((1.0 - progress) / 0.05);
                let eff_amp = if wavy { amplitude * ramp } else { 0.0 };
                p = p.stroke_color(active_color);
                p = stroke_linear_segment(
                    p,
                    r,
                    active_end.max(r + 0.01),
                    cy,
                    WaveParams {
                        wavy,
                        amplitude: eff_amp,
                        wavelength,
                        phase,
                    },
                );
            }
            if stop_indicator && progress < 1.0 {
                p = p
                    .fill_color(active_color)
                    .begin_path()
                    .arc(width - r, cy, r, 0.0, TAU)
                    .fill();
            }
        }
        None => {
            let segments = if motion.reduced() {
                [(0.15, 0.55), (0.0, 0.0)]
            } else {
                linear_indeterminate_segments(elapsed_ms)
            };
            let mut active_ranges: Vec<(f32, f32)> = segments
                .into_iter()
                .filter_map(|(s, e)| {
                    let x0 = r + usable * s.clamp(0.0, 1.0);
                    let x1 = r + usable * e.clamp(0.0, 1.0);
                    (x1 > x0 + 0.5).then_some((x0, x1))
                })
                .collect();
            active_ranges.sort_by(|a, b| a.0.total_cmp(&b.0));

            let sep = gap + thickness;
            let mut cursor = r;
            p = p.stroke_color(track_color);
            for &(x0, x1) in &active_ranges {
                let seg_end = (x0 - sep).min(width - r);
                if seg_end > cursor + 0.5 {
                    p = p
                        .begin_path()
                        .move_to(cursor, cy)
                        .line_to(seg_end, cy)
                        .stroke();
                }
                cursor = (x1 + sep).max(cursor);
            }
            if width - r > cursor + 0.5 {
                p = p
                    .begin_path()
                    .move_to(cursor, cy)
                    .line_to(width - r, cy)
                    .stroke();
            }

            p = p.stroke_color(active_color);
            for (x0, x1) in active_ranges {
                p = stroke_linear_segment(
                    p,
                    x0,
                    x1,
                    cy,
                    WaveParams {
                        wavy,
                        amplitude,
                        wavelength,
                        phase,
                    },
                );
            }
        }
    }
    p.finish()
}

fn stroke_circular_arc(
    mut p: Painter,
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    sweep: f32,
    wave: WaveParams,
) -> Painter {
    if sweep <= 0.001 || radius <= 0.5 {
        return p;
    }
    p = p.begin_path();
    if !wave.wavy || wave.amplitude <= 0.05 || wave.wavelength <= 1.0 {
        return p
            .arc(cx, cy, radius, start_angle, start_angle + sweep)
            .stroke();
    }
    let waves = ((TAU * radius) / wave.wavelength).round().max(4.0);
    let arc_len = radius * sweep;
    let steps = ((arc_len / 1.5).ceil() as usize).max(8);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let angle = start_angle + sweep * t;
        let r = radius + wave.amplitude * (waves * angle - wave.phase).sin();
        let x = cx + r * angle.cos();
        let y = cy + r * angle.sin();
        p = if i == 0 {
            p.move_to(x, y)
        } else {
            p.line_to(x, y)
        };
    }
    p.stroke()
}

#[allow(clippy::too_many_arguments)]
fn draw_circular(
    motion: crate::theme::MotionScope,
    size: f32,
    value: Option<f32>,
    wavy: bool,
    thickness: f32,
    gap: f32,
    wavelength: f32,
    amplitude: f32,
    elapsed_ms: f64,
    active_color: Color,
    track_color: Color,
) -> Drawing {
    let mut p = Painter::new()
        .line_width(thickness)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round);
    let pad = thickness * 0.5 + if wavy { amplitude } else { 0.0 };
    let radius = (size * 0.5 - pad).max(1.0);
    let cx = size * 0.5;
    let cy = size * 0.5;
    let gap_angle = (gap + thickness) / radius;
    let phase = ((elapsed_ms % CIRCULAR_WAVE_PERIOD_MS) / CIRCULAR_WAVE_PERIOD_MS) as f32 * TAU;

    let (start_angle, sweep, eff_amp) = match value {
        Some(raw) => {
            let progress = clamp_progress(raw);
            let ramp = smoothstep(progress / 0.1) * smoothstep((1.0 - progress) / 0.05);
            (-FRAC_PI_2, progress * TAU, amplitude * ramp)
        }
        None => {
            if motion.reduced() {
                (-FRAC_PI_2, TAU * 0.35, amplitude)
            } else {
                let cycle_pos = elapsed_ms / CIRCULAR_INDETERMINATE_MS;
                let step = cycle_pos.floor();
                let cycle = cycle_pos.fract() as f32;
                let tau64 = std::f64::consts::TAU;
                let base_rot =
                    ((elapsed_ms / CIRCULAR_ROTATION_MS) * tau64).rem_euclid(tau64) as f32;
                let head = cubic_ease((cycle * 2.0).min(1.0), 0.4, 0.0, 0.2, 1.0);
                let tail = cubic_ease(((cycle - 0.5) * 2.0).max(0.0), 0.4, 0.0, 0.2, 1.0);
                let min_sweep = 0.06 * TAU;
                let max_extra = 0.69 * TAU;
                let step_rot = (step * max_extra as f64).rem_euclid(tau64) as f32;
                let sweep = min_sweep + (head - tail).max(0.0) * max_extra;
                let start = -FRAC_PI_2 + base_rot + step_rot + tail * max_extra;
                (start, sweep, amplitude)
            }
        }
    };

    let track_sweep = if sweep <= 0.001 {
        TAU
    } else {
        (TAU - sweep - 2.0 * gap_angle).max(0.0)
    };
    if track_sweep > 0.01 {
        let track_start = if sweep <= 0.001 {
            -FRAC_PI_2
        } else {
            start_angle + sweep + gap_angle
        };
        p = p
            .stroke_color(track_color)
            .begin_path()
            .arc(cx, cy, radius, track_start, track_start + track_sweep)
            .stroke();
    }

    if sweep > 0.001 {
        p = p.stroke_color(active_color);
        p = stroke_circular_arc(
            p,
            cx,
            cy,
            radius,
            start_angle,
            sweep,
            WaveParams {
                wavy,
                amplitude: eff_amp,
                wavelength,
                phase,
            },
        );
    }
    p.finish()
}

/// An M3 Expressive linear progress indicator supporting flat, wavy, determinate, and indeterminate states.
#[component]
pub fn LinearProgressIndicator(props: LinearProgressIndicatorProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let measured_width = signal(LINEAR_DEFAULT_WIDTH);
    let elapsed_ms = signal(0.0_f64);
    let generation = Arc::new(AtomicU64::new(0));
    let should_animate = move || {
        let value = props.value.get();
        let wavy = props.wavy.get();
        let needs_wave = wavy
            && value.is_some_and(|v| {
                let p = clamp_progress(v);
                p > 0.0 && p < 1.0
            });
        (value.is_none() || needs_wave) && !motion.reduced()
    };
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
    {
        let generation = Arc::clone(&generation);
        cleanup(move || {
            generation.fetch_add(1, Ordering::Relaxed);
        });
    }

    let thickness = move || props.thickness.get().unwrap_or(LINEAR_DEFAULT_THICKNESS).max(1.0);
    let amplitude = move || props.amplitude.get().unwrap_or(LINEAR_DEFAULT_AMPLITUDE).max(0.0);
    let height = move || {
        if props.wavy.get() {
            thickness() + amplitude() * 2.0
        } else {
            thickness()
        }
    };

    let drawing = canvas(move || {
        let (active_color, track_color) = resolved_colors();
        draw_linear(
            motion,
            measured_width.get(),
            height(),
            props.value.get(),
            props.wavy.get(),
            thickness(),
            props.gap.get().unwrap_or(LINEAR_DEFAULT_GAP).max(0.0),
            props
                .wavelength
                .get()
                .unwrap_or(LINEAR_DEFAULT_WAVELENGTH)
                .max(4.0),
            amplitude(),
            props.stop_indicator.get().unwrap_or(true),
            if should_animate() {
                elapsed_ms.get()
            } else {
                0.0
            },
            active_color,
            track_color,
        )
    })
    .w_full()
    .h(move || px(height()));

    view()
        .w_full()
        .h(move || px(height()))
        .on_layout(move |bounds: &Bounds<Points>| {
            if bounds.size.width.0 > 0.0 {
                measured_width.set(bounds.size.width.0);
            }
        })
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(props.accessibility_label)
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(1.0),
                now: props.value.get().map(clamp_progress),
                text: None,
                ..Default::default()
            })
        })
        .child(drawing)
}

/// An M3 Expressive circular progress indicator supporting flat, wavy, determinate, and indeterminate states.
#[component]
pub fn CircularProgressIndicator(props: CircularProgressIndicatorProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let elapsed_ms = signal(0.0_f64);
    let generation = Arc::new(AtomicU64::new(0));
    let should_animate = move || {
        let value = props.value.get();
        let wavy = props.wavy.get();
        let needs_wave = wavy
            && value.is_some_and(|v| {
                let p = clamp_progress(v);
                p > 0.0 && p < 1.0
            });
        (value.is_none() || needs_wave) && !motion.reduced()
    };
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
    {
        let generation = Arc::clone(&generation);
        cleanup(move || {
            generation.fetch_add(1, Ordering::Relaxed);
        });
    }

    let size = move || {
        props
            .size
            .get()
            .unwrap_or(if props.wavy.get() {
                CIRCULAR_WAVY_DEFAULT_SIZE
            } else {
                CIRCULAR_DEFAULT_SIZE
            })
            .max(8.0)
    };

    let drawing = canvas(move || {
        let (active_color, track_color) = resolved_colors();
        draw_circular(
            motion,
            size(),
            props.value.get(),
            props.wavy.get(),
            props
                .thickness
                .get()
                .unwrap_or(CIRCULAR_DEFAULT_THICKNESS)
                .max(1.0),
            props.gap.get().unwrap_or(CIRCULAR_DEFAULT_GAP).max(0.0),
            props
                .wavelength
                .get()
                .unwrap_or(CIRCULAR_DEFAULT_WAVELENGTH)
                .max(4.0),
            props
                .amplitude
                .get()
                .unwrap_or(CIRCULAR_DEFAULT_AMPLITUDE)
                .max(0.0),
            if should_animate() {
                elapsed_ms.get()
            } else {
                0.0
            },
            active_color,
            track_color,
        )
    })
    .size(move || px(size()));

    view()
        .size(move || px(size()))
        .items_center()
        .justify_center()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .optional_label(props.accessibility_label)
        .accessibility_value(move || {
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(1.0),
                now: props.value.get().map(clamp_progress),
                text: None,
                ..Default::default()
            })
        })
        .child(drawing)
}
