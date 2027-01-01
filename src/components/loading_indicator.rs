use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_core::prelude::*;
use nsh_core::time::Instant;

use crate::shape::{SpinnerShape, morph_drawing, morph_sequence, shape_scale_factor};
use crate::theme::theme;

const MORPH_DURATION_MS: f64 = 650.0;
const ROTATION_DURATION_MS: f64 = 4666.0;
// Matches AndroidX LoadingIndicator spring(dampingRatio = 0.6f, stiffness = 200f).
const MORPH_SPRING: Spring = Spring {
    stiffness: 200.0,
    damping: 16.970562,
    mass: 1.0,
    velocity: None,
    frame_rate: None,
};
const INDICATOR_SIZE: f32 = 38.0;
const CONTAINER_SIZE: f32 = 48.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct AnimationFrame {
    morph_index: u64,
    morph_progress: f32,
    global_rotation: f32,
}

impl Default for AnimationFrame {
    fn default() -> Self {
        Self {
            morph_index: 0,
            morph_progress: 0.0,
            global_rotation: 0.0,
        }
    }
}

fn animate_frame(
    motion: crate::theme::MotionScope,
    frame: Signal<AnimationFrame>,
    started: Instant,
    generation: Arc<AtomicU64>,
    my_generation: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_generation {
            return;
        }
        if motion.reduced() {
            frame.set(AnimationFrame::default());
            return;
        }

        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let morph_position = elapsed_ms / MORPH_DURATION_MS;
        let morph_index = morph_position.floor() as u64;
        // Keep unclamped so the underdamped spring overshoots (~1.095) on rotation.
        // Note: if `nsh_core::Spring::progress` expects seconds instead of ms,
        // divide `(morph_position.fract() * MORPH_DURATION_MS)` by `1000.0`.
        let morph_progress =
            MORPH_SPRING.progress((morph_position.fract() * MORPH_DURATION_MS) as f32);
        let global_rotation = (elapsed_ms / ROTATION_DURATION_MS).rem_euclid(1.0) as f32 * 360.0;

        frame.set(AnimationFrame {
            morph_index,
            morph_progress,
            global_rotation,
        });
        animate_frame(motion, frame, started, generation, my_generation);
    });
}

/// Properties shared by M3 Expressive loading indicators.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct LoadingIndicatorProps {
    /// Active indicator size in logical pixels. Defaults to 38.
    pub size: Prop<Option<f32>>,
    /// The sequence of shapes to rotate through. At least two are required.
    pub shapes: Prop<Option<Vec<SpinnerShape>>>,
    /// Accessible name announced while the indicator is visible.
    pub accessibility_label: Prop<Option<SharedString>>,
}

#[derive(Clone, Copy)]
enum LoadingIndicatorVariant {
    Uncontained,
    Contained,
}

fn indicator(props: LoadingIndicatorProps, variant: LoadingIndicatorVariant) -> impl IntoElement {
    let motion = crate::theme::motion();
    let shapes = computed(move || {
        let shapes = props.shapes.get().unwrap_or_else(|| {
            vec![
                SpinnerShape::SoftBurst,
                SpinnerShape::Cookie9Sided,
                SpinnerShape::Pentagon,
                SpinnerShape::Pill,
                SpinnerShape::Sunny,
                SpinnerShape::Cookie4Sided,
                SpinnerShape::Oval,
            ]
        });
        assert!(
            shapes.len() > 1,
            "LoadingIndicator requires at least two shapes"
        );
        shapes
    });
    let morphs = computed(move || morph_sequence(&shapes.get()));
    let active_size = move || props.size.get().unwrap_or(INDICATOR_SIZE).max(0.0);
    let container_size = move || active_size() * (CONTAINER_SIZE / INDICATOR_SIZE);
    let scale_factor =
        computed(move || shape_scale_factor(&shapes.get()) * (INDICATOR_SIZE / CONTAINER_SIZE));
    let frame = signal(AnimationFrame::default());
    let generation = Arc::new(AtomicU64::new(0));
    {
        let generation = Arc::clone(&generation);
        effect(move || {
            let next_gen = generation.fetch_add(1, Ordering::Relaxed) + 1;
            if !motion.reduced() {
                animate_frame(motion, frame, Instant::now(), Arc::clone(&generation), next_gen);
            }
        });
    }
    let label = move || {
        props
            .accessibility_label
            .get()
            .unwrap_or_else(|| "Loading".into())
    };
    let active_color = match variant {
        LoadingIndicatorVariant::Contained => {
            move || theme().adaptive(|colors| colors.on_primary_container)
        }
        LoadingIndicatorVariant::Uncontained => move || theme().adaptive(|colors| colors.primary),
    };
    let content = canvas(move || {
        let current = if motion.reduced() {
            AnimationFrame::default()
        } else {
            frame.get()
        };
        morphs.with(|morphs| {
            let index = (current.morph_index % morphs.len() as u64) as usize;
            morph_drawing(
                &morphs[index],
                current.morph_progress.clamp(0.0, 1.0),
                scale_factor.get(),
                container_size(),
            )
        })
    })
    .size(move || px(container_size()))
    .text_color(active_color)
    .rotate(move || {
        deg(if motion.reduced() {
            0.0
        } else {
            let current = frame.get();
            let morph_rotation = (current.morph_index % 4) as f32 * 90.0;
            morph_rotation + current.morph_progress * 90.0 + current.global_rotation
        })
    });

    if matches!(variant, LoadingIndicatorVariant::Contained) {
        view()
            .size(move || px(container_size()))
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(move || theme().adaptive(|colors| colors.primary_container))
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(label)
            .child(content)
    } else {
        view()
            .size(move || px(container_size()))
            .items_center()
            .justify_center()
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(label)
            .child(content)
    }
}

/// An uncontained M3 Expressive loading indicator.
#[component]
pub fn LoadingIndicator(props: LoadingIndicatorProps) -> impl IntoElement {
    indicator(props, LoadingIndicatorVariant::Uncontained)
}

/// An M3 Expressive loading indicator with a circular contrast container.
#[component]
pub fn ContainedLoadingIndicator(props: LoadingIndicatorProps) -> impl IntoElement {
    indicator(props, LoadingIndicatorVariant::Contained)
}
