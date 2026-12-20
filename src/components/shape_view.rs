use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use nsh_core::{prelude::*, time::Instant};

use crate::shape::{MaterialShape, MorphPath, morph_drawing, morph_pair, shape_drawing};
use crate::theme::{ColorRole, MotionToken};

const DEFAULT_SHAPE_SIZE: f32 = 64.0;

/// Properties for [`Shape`], a reusable M3 Expressive shape container with smooth spring morphing.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ShapeProps {
    /// Which of the 35 M3 Expressive shapes to display. Changing this smoothly morphs to the new shape.
    #[prop(default = MaterialShape::Circle)]
    pub shape: Prop<MaterialShape>,
    /// Outer square size in logical pixels. Defaults to 64.
    pub size: Prop<Option<f32>>,
    /// Fill color role. Defaults to `primaryContainer`.
    pub container_color: Prop<Option<ColorRole>>,
    /// Inherited text and icon color role for centered children. Defaults to `onPrimaryContainer`.
    pub content_color: Prop<Option<ColorRole>>,
    /// Clockwise rotation in degrees. Defaults to 0.
    pub rotation: Prop<Option<f32>>,
    /// Optional content centered inside the shape (icons, labels, avatars).
    pub children: Prop<Children>,
}

struct MorphState {
    current_shape: MaterialShape,
    anim: Option<MorphAnim>,
    running: bool,
}

impl MorphState {
    fn sync_target(&mut self, next: MaterialShape, reduced: bool) {
        if next == self.current_shape {
            return;
        }
        let prev = self.current_shape;
        self.current_shape = next;
        self.running = false;
        if reduced {
            self.anim = None;
        } else {
            self.anim = Some(MorphAnim {
                morph: morph_pair(prev, next),
                pos: 0.0,
                vel: 0.0,
                last_tick: Instant::now(),
            });
        }
    }
}

struct MorphAnim {
    morph: MorphPath,
    pos: f32,
    vel: f32,
    last_tick: Instant,
}

fn step_morph(
    state: Rc<RefCell<MorphState>>,
    tick: Signal<u64>,
    generation: Arc<AtomicU64>,
    my_gen: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_gen {
            return;
        }
        if reduce_motion() {
            let mut guard = state.borrow_mut();
            guard.anim = None;
            guard.running = false;
            drop(guard);
            tick.update(|n| *n = n.wrapping_add(1));
            return;
        }
        let spring = MotionToken::DefaultSpatial.spring();
        let now = Instant::now();
        let done = {
            let mut guard = state.borrow_mut();
            let Some(st) = guard.anim.as_mut() else {
                guard.running = false;
                return;
            };
            let dt = now.duration_since(st.last_tick).as_secs_f32().clamp(0.001, 0.05);
            st.last_tick = now;
            let substeps = 4;
            let h = dt / substeps as f32;
            for _ in 0..substeps {
                let force = -spring.stiffness * (st.pos - 1.0) - spring.damping * st.vel;
                st.vel += (force / spring.mass) * h;
                st.pos += st.vel * h;
            }
            let settled = (st.pos - 1.0).abs() < 1e-3 && st.vel.abs() < 1e-2;
            if settled {
                guard.anim = None;
                guard.running = false;
            }
            settled
        };
        tick.update(|n| *n = n.wrapping_add(1));
        if !done {
            step_morph(state, tick, generation, my_gen);
        }
    });
}

/// Renders any of the 35 Material 3 Expressive shapes, morphing smoothly with an M3E spring
/// when `shape` changes (suppressed automatically when `reduce_motion()` is active).
#[component]
pub fn Shape(props: ShapeProps) -> impl IntoElement {
    let state = Rc::new(RefCell::new(MorphState {
        current_shape: props.shape.get_untracked(),
        anim: None,
        running: false,
    }));
    let tick = signal(0_u64);
    let generation = Arc::new(AtomicU64::new(0));

    {
        let state = Rc::clone(&state);
        let generation = Arc::clone(&generation);
        effect(move || {
            let next = props.shape.get();
            let reduced = reduce_motion();
            let mut guard = state.borrow_mut();
            guard.sync_target(next, reduced);
            if reduced {
                guard.anim = None;
                guard.running = false;
                generation.fetch_add(1, Ordering::Relaxed);
                return;
            }
            if guard.anim.is_some() && !guard.running {
                guard.running = true;
                if let Some(anim) = guard.anim.as_mut() {
                    anim.last_tick = Instant::now();
                }
                let my_gen = generation.fetch_add(1, Ordering::Relaxed) + 1;
                drop(guard);
                step_morph(Rc::clone(&state), tick, Arc::clone(&generation), my_gen);
            }
        });
    }

    let size = move || props.size.get().unwrap_or(DEFAULT_SHAPE_SIZE).max(4.0);
    let fill_color = move || {
        props
            .container_color
            .get()
            .unwrap_or(ColorRole::PrimaryContainer)
            .resolve()
    };
    let fg_color = move || {
        props
            .content_color
            .get()
            .unwrap_or(ColorRole::OnPrimaryContainer)
            .resolve()
    };

    let bg_canvas = canvas({
        let state = Rc::clone(&state);
        move || {
            let _ = tick.get();
            let next = props.shape.get();
            let sz = size();
            let reduced = reduce_motion();

            let mut guard = state.borrow_mut();
            guard.sync_target(next, reduced);
            if !reduced
                && let Some(anim) = guard.anim.as_ref()
            {
                return morph_drawing(&anim.morph, anim.pos.clamp(0.0, 1.0), 1.0, sz);
            }
            shape_drawing(next, sz)
        }
    })
    .absolute()
    .inset_0()
    .size(move || px(size()))
    .text_color(fill_color)
    .rotate(move || deg(props.rotation.get().unwrap_or(0.0)));

    view()
        .relative()
        .size(move || px(size()))
        .items_center()
        .justify_center()
        .text_color(fg_color)
        .child(bg_canvas)
        .child(props.children)
}
