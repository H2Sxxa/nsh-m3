use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{PanActivation, prelude::*, time::Instant};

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

#[derive(Clone)]
struct CarouselContext {
    variant: Prop<CarouselVariant>,
    item_height: Prop<f32>,
    gap: Prop<f32>,
    viewport_w: Signal<f32>,
    /// Continuous scroll position in item-index units (`0.0 ..= (count - 1)`).
    position: Signal<f32>,
    item_count: Rc<std::cell::Cell<usize>>,
    item_count_signal: Signal<usize>,
    snap_to: Rc<dyn Fn(f32)>,
}

/// Properties for [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Layout strategy (`multiBrowse`, `uncontained`, `hero`, `fullScreen`).
    #[prop(default)]
    pub variant: Prop<CarouselVariant>,
    /// Height of carousel items in logical pixels (default `220`).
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
    match variant {
        CarouselVariant::MultiBrowse => {
            let small = 56.0_f32;
            let large = (w * 0.46).clamp(200.0, 360.0);
            let medium = (w * 0.26).clamp(110.0, 210.0);
            (large, medium, small)
        }
        CarouselVariant::Hero => {
            let small = 56.0_f32;
            let large = (w - small - gap).max(180.0);
            (large, small, small)
        }
        CarouselVariant::CenterAlignedHero => {
            let small = 56.0_f32;
            let large = (w - 2.0 * (small + gap)).max(180.0);
            (large, small, small)
        }
        CarouselVariant::Uncontained => (220.0, 220.0, 220.0),
        CarouselVariant::FullScreen => (w, w, w),
    }
}

fn item_width_at(variant: CarouselVariant, dist: f32, viewport_w: f32, gap: f32) -> f32 {
    let (large, medium, small) = keyline_sizes(variant, viewport_w, gap);
    match variant {
        CarouselVariant::MultiBrowse => {
            if dist <= 1.0 {
                lerp(large, medium, dist)
            } else if dist <= 2.0 {
                lerp(medium, small, dist - 1.0)
            } else {
                small
            }
        }
        CarouselVariant::Hero | CarouselVariant::CenterAlignedHero => {
            if dist <= 1.0 {
                lerp(large, small, dist)
            } else {
                small
            }
        }
        CarouselVariant::Uncontained => large,
        CarouselVariant::FullScreen => large,
    }
}

/// Compute `(x, visible_width, mask_inner_width)` for item `idx` given continuous `pos` and viewport `W`.
/// Uses edge-anchored interpolation so the first slide sits flush-left and the last slide sits flush-right,
/// with zero trailing dead space.
fn layout_item(
    idx: usize,
    count: usize,
    pos: f32,
    variant: CarouselVariant,
    viewport_w: f32,
    gap: f32,
    explicit_w: Option<f32>,
) -> (f32, f32, f32) {
    let (large, _, _) = keyline_sizes(variant, viewport_w, gap);
    let inner_w = explicit_w.unwrap_or(large).max(52.0);
    if count == 0 {
        return (0.0, inner_w, inner_w);
    }

    let width_of = |i: usize| -> f32 {
        if let Some(w) = explicit_w {
            w.max(52.0)
        } else {
            item_width_at(variant, (i as f32 - pos).abs(), viewport_w, gap)
        }
    };

    // Cumulative x position of each item in the strip.
    let mut total_w = 0.0_f32;
    let mut item_x = 0.0_f32;
    let mut my_w = inner_w;
    for i in 0..count {
        let w_i = width_of(i);
        if i == idx {
            item_x = total_w;
            my_w = w_i;
        }
        total_w += w_i;
        if i + 1 < count {
            total_w += gap;
        }
    }

    let max_scroll = (total_w - viewport_w).max(0.0);
    let scroll_t = if count > 1 {
        (pos / (count - 1) as f32).clamp(-0.15, 1.15)
    } else {
        0.0
    };
    let scroll_offset = scroll_t * max_scroll;
    (item_x - scroll_offset, my_w, inner_w)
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
    did_drag: bool,
}

/// A Material 3 Carousel with official keyline mask-clipping (content never squishes),
/// edge-to-edge viewport layout, direct pointer-captured horizontal drag, rubber-band overscroll,
/// and `DefaultSpatial` spring snap-to-item physics.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let init_pos = props.active_index.get_untracked().unwrap_or(0) as f32;
    let position = signal(init_pos);
    let item_count = Rc::new(std::cell::Cell::new(0usize));
    let item_count_signal = signal(0usize);
    let viewport_w = signal(600.0_f32);
    let drag = stored(DragState::default());

    let spring_state = Rc::new(RefCell::new(SnapSpring {
        pos: init_pos,
        vel: 0.0,
        target: init_pos,
        last_tick: Instant::now(),
    }));
    let spring_gen = Arc::new(AtomicU64::new(0));

    let animate_to: Rc<dyn Fn(f32)> = {
        let spring_state = Rc::clone(&spring_state);
        let spring_gen = Arc::clone(&spring_gen);
        let item_count = Rc::clone(&item_count);
        Rc::new(move |target: f32| {
            let max_idx = item_count.get().saturating_sub(1) as f32;
            let clamped = target.clamp(0.0, max_idx);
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

    {
        let animate_to = Rc::clone(&animate_to);
        let item_count = Rc::clone(&item_count);
        effect(move || {
            if let Some(idx) = props.active_index.get() {
                let max_idx = item_count.get().saturating_sub(1) as f32;
                let clamped = (idx as f32).clamp(0.0, max_idx);
                if (position.get_untracked() - clamped).abs() > 0.01 {
                    animate_to(clamped);
                }
            }
        });
    }

    provide_context(CarouselContext {
        variant: props.variant,
        item_height: props.item_height,
        gap: props.gap,
        viewport_w,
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
        let item_count = Rc::clone(&item_count);
        move |vel_x: f32| {
            let was_drag = drag.with(|d| {
                if !d.active {
                    return false;
                }
                d.active = false;
                let dragged = d.did_drag;
                d.did_drag = false;
                dragged
            });
            if !was_drag {
                return;
            }
            let cur = position.get_untracked();
            let max_idx = item_count.get().saturating_sub(1) as f32;
            // Fling velocity shifts target by +/-1 slide for snappy M3 swipe feel.
            let target = if vel_x < -120.0 {
                (cur.floor() + 1.0).clamp(0.0, max_idx)
            } else if vel_x > 120.0 {
                (cur.ceil() - 1.0).clamp(0.0, max_idx)
            } else {
                cur.round().clamp(0.0, max_idx)
            };
            let large = keyline_sizes(
                props.variant.get_untracked(),
                viewport_w.get_untracked(),
                props.gap.get_untracked(),
            )
            .0;
            let stride = (large * 0.75).clamp(140.0, 260.0);
            spring_state.borrow_mut().vel = (-vel_x / stride).clamp(-8.0, 8.0);
            animate_to(target);
        }
    };

    let finish_release = finish_drag.clone();
    let finish_term = finish_drag;

    let key_animate = Rc::clone(&animate_to);
    let key_count = Rc::clone(&item_count);
    view()
        .relative()
        .focusable(true)
        .w_full()
        .h(move || px(props.item_height.get().max(80.0)))
        .overflow_hidden()
        .on_key_down(move |e: &KeyEvent| {
            let max_idx = key_count.get().saturating_sub(1) as f32;
            let cur = position.get_untracked().round();
            match e.key.as_str() {
                "ArrowLeft" => key_animate((cur - 1.0).clamp(0.0, max_idx)),
                "ArrowRight" => key_animate((cur + 1.0).clamp(0.0, max_idx)),
                "Home" => key_animate(0.0),
                "End" => key_animate(max_idx),
                _ => {}
            }
        })
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 && (viewport_w.get_untracked() - b.size.width.0).abs() > 0.5 {
                viewport_w.set(b.size.width.0);
            }
        })
        // Use platform-native horizontal pan activation so outer vertical scroll views
        // (especially on Android/iOS) yield immediately to horizontal swipes while keeping
        // taps free for inner CarouselItem tap-to-focus.
        .claim_touches(TouchClaim::on_pan(PanActivation::horizontal(px(6.0), px(28.0))))
        .keep_touches(true)
        .on_responder_grant({
            let spring_gen = Arc::clone(&spring_gen);
            move |_: &ResponderEvent| {
                spring_gen.fetch_add(1, Ordering::Relaxed);
                let base = position.get_untracked();
                drag.with(|d| {
                    d.active = true;
                    d.base_pos = base;
                    d.did_drag = true;
                });
            }
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let max_idx = item_count.get().saturating_sub(1) as f32;
            let large = keyline_sizes(
                props.variant.get_untracked(),
                viewport_w.get_untracked(),
                props.gap.get_untracked(),
            )
            .0;
            let stride = (large * 0.75).clamp(140.0, 260.0);
            let raw = drag.with(|d| d.base_pos) - e.gesture.delta.x.0 / stride;
            // Soft rubber-band resistance past either end.
            let next = if raw < 0.0 {
                raw * 0.25
            } else if raw > max_idx {
                max_idx + (raw - max_idx) * 0.25
            } else {
                raw
            };
            position.set(next);
        })
        .on_responder_release(move |e: &ResponderEvent| finish_release(e.gesture.vx))
        .on_responder_terminate(move |_: &ResponderEvent| finish_term(0.0))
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
    let geom = move || -> (f32, f32, f32) {
        let Some(ref c) = ctx_geom else {
            return (0.0, 220.0, 220.0);
        };
        layout_item(
            my_index,
            c.item_count_signal.get().max(c.item_count.get()),
            c.position.get(),
            c.variant.get(),
            c.viewport_w.get(),
            c.gap.get().max(0.0),
            props.width.get(),
        )
    };

    let geom_cap = geom.clone();
    let caption_opacity = move || -> f32 {
        let (_, vis_w, _) = geom_cap();
        ((vis_w - 104.0) / 56.0).clamp(0.0, 1.0)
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
            (c.snap_to)(my_index as f32);
        }
    };

    let geom_x = geom.clone();
    let geom_w = geom.clone();
    let geom_inner = geom;

    let item_bg = move || {
        props
            .container_color
            .get()
            .unwrap_or(ColorRole::SurfaceContainerHigh)
            .resolve()
    };
    let item_fg = || theme().adaptive(|c| c.on_surface);

    // Outer rounded mask window (`vis_w`) clips the fixed-width inner stage (`inner_w`) without squishing content.
    nsh_base::button()
        .accessibility_label(move || {
            props
                .title
                .get()
                .or_else(|| Some(SharedString::from(format!("Slide {}", my_index + 1))))
        })
        .absolute()
        .top_0()
        .left(move || px(geom_x().0))
        .w(move || px(geom_w().1))
        .h(height_px)
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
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
                .w(move || px(geom_inner().2))
                .h_full()
                .flex_col()
                .justify_end()
                .child(view().flex_1().child(props.children))
                .child(caption),
        )
}
