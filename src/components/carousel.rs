use std::cell::Cell;
use std::rc::Rc;

use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{MouseButton, prelude::*};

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
    /// Native scroll offset in logical pixels (`0.0 ..= (count - 1) * stride`).
    scroll_x: Signal<f32>,
    /// Continuous scroll position in item-index units (`0.0 ..= (count - 1)`).
    position: Signal<f32>,
    item_count: Rc<Cell<usize>>,
    item_count_signal: Signal<usize>,
    scroll_to_index: Rc<dyn Fn(usize)>,
    suppress_click: Rc<Cell<bool>>,
}

/// Properties for [`Carousel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Layout strategy (`multiBrowse`, `uncontained`, `hero`, `centerAlignedHero`, `fullScreen`).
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

/// Constant per-item scroll stride (`large + gap`), matching AndroidX M3 Carousel's
/// fixed-page-size scroll track so scrolling is always linear and 1:1 with pointer motion.
fn scroll_stride(variant: CarouselVariant, viewport_w: f32, gap: f32) -> f32 {
    let (large, _, _) = keyline_sizes(variant, viewport_w, gap);
    (large + gap).max(120.0)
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
        CarouselVariant::Uncontained | CarouselVariant::FullScreen => large,
    }
}

/// Compute `(viewport_x, visible_width, mask_inner_width)` for item `idx` given continuous `pos`.
/// Uses edge-anchored interpolation so the first slide sits flush-left and the last slide sits
/// flush-right while the underlying scroll track remains constant-stride.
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

    let max_vis_scroll = (total_w - viewport_w).max(0.0);
    let scroll_t = if count > 1 {
        (pos / (count - 1) as f32).clamp(-0.15, 1.15)
    } else {
        0.0
    };
    (item_x - scroll_t * max_vis_scroll, my_w, inner_w)
}

/// A Material 3 Carousel built on a constant-stride native horizontal scroll track
/// (following AndroidX Material 3's fixed-stride pager + keyline mask-clipping architecture)
/// for linear 1:1 scrolling, native snap physics, and smooth nested scrolling on mobile & desktop.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let init_pos = props.active_index.get_untracked().unwrap_or(0) as f32;
    let position = signal(init_pos);
    let scroll_x = signal(0.0_f32);
    let item_count = Rc::new(Cell::new(0usize));
    let item_count_signal = signal(0usize);
    let viewport_w = signal(600.0_f32);
    let mouse_drag = stored(None::<(f32, f32, bool)>);
    let suppress_click = Rc::new(Cell::new(false));
    let scroller = element_ref();

    let current_stride = move || {
        scroll_stride(
            props.variant.get(),
            viewport_w.get(),
            props.gap.get().max(0.0),
        )
    };

    let current_stride_untracked = move || {
        scroll_stride(
            props.variant.get_untracked(),
            viewport_w.get_untracked(),
            props.gap.get_untracked().max(0.0),
        )
    };

    let scroll_to_index: Rc<dyn Fn(usize)> = {
        let item_count = Rc::clone(&item_count);
        Rc::new(move |idx: usize| {
            let count = item_count.get();
            if count <= 1 {
                return;
            }
            let clamped = idx.min(count - 1);
            let target_x = clamped as f32 * current_stride_untracked();
            scroller.scroll_to(point(px(target_x), px(0.0)), !reduce_motion());
        })
    };

    {
        let scroll_to_index = Rc::clone(&scroll_to_index);
        let item_count = Rc::clone(&item_count);
        effect(move || {
            if let Some(idx) = props.active_index.get() {
                let max_idx = item_count.get().saturating_sub(1);
                let clamped = (idx as usize).min(max_idx);
                if (position.get_untracked() - clamped as f32).abs() > 0.05 {
                    scroll_to_index(clamped);
                }
            }
        });
    }

    provide_context(CarouselContext {
        variant: props.variant,
        item_height: props.item_height,
        gap: props.gap,
        viewport_w,
        scroll_x,
        position,
        item_count: Rc::clone(&item_count),
        item_count_signal,
        scroll_to_index: Rc::clone(&scroll_to_index),
        suppress_click: Rc::clone(&suppress_click),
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

    let snap_count = Rc::clone(&item_count);
    let track_count = Rc::clone(&item_count);
    let key_scroll = Rc::clone(&scroll_to_index);
    let key_count = Rc::clone(&item_count);
    let scroll_count = Rc::clone(&item_count);
    let drag_count = Rc::clone(&item_count);
    let drag_snap = Rc::clone(&scroll_to_index);
    let drag_suppress = Rc::clone(&suppress_click);

    let finish_mouse_drag = {
        let drag_snap = Rc::clone(&drag_snap);
        let drag_count = Rc::clone(&drag_count);
        move || {
            let was_dragged = mouse_drag.with(|state| state.take().is_some_and(|(_, _, d)| d));
            if was_dragged {
                let max_idx = drag_count.get().saturating_sub(1);
                let target = (position.get_untracked().round().max(0.0) as usize).min(max_idx);
                drag_snap(target);
            }
        }
    };
    let finish_up = finish_mouse_drag.clone();
    let finish_leave = finish_mouse_drag.clone();

    scroll()
        .horizontal()
        .flex_row()
        .scrollbar(false)
        .bounces(true)
        .smooth_wheel(true)
        .disable_interval_momentum(true)
        .element_ref(&scroller)
        .focusable(true)
        .w_full()
        .h(move || px(props.item_height.get().max(80.0)))
        .snap_offsets(move || {
            let count = item_count_signal.get().max(snap_count.get());
            if count <= 1 {
                return Vec::new();
            }
            let stride = current_stride();
            (0..count).map(|i| px(i as f32 * stride)).collect()
        })
        .on_key_down(move |e: &KeyEvent| {
            let max_idx = key_count.get().saturating_sub(1);
            let cur = (position.get_untracked().round().max(0.0) as usize).min(max_idx);
            match e.key.as_str() {
                "ArrowLeft" => key_scroll(cur.saturating_sub(1)),
                "ArrowRight" => key_scroll((cur + 1).min(max_idx)),
                "Home" => key_scroll(0),
                "End" => key_scroll(max_idx),
                _ => {}
            }
        })
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 1.0 && (viewport_w.get_untracked() - b.size.width.0).abs() > 0.5 {
                viewport_w.set(b.size.width.0);
            }
        })
        .on_scroll(move |e: &ScrollEvent| {
            if e.size.width.0 > 1.0 && (viewport_w.get_untracked() - e.size.width.0).abs() > 0.5 {
                viewport_w.set(e.size.width.0);
            }
            let x = e.offset.x.0;
            if (scroll_x.get_untracked() - x).abs() > 1e-3 {
                scroll_x.set(x);
            }
            let count = scroll_count.get();
            let stride = current_stride_untracked();
            let next_pos = if count > 1 && stride > 1.0 {
                (x / stride).clamp(-0.15, (count - 1) as f32 + 0.15)
            } else {
                0.0
            };
            if (position.get_untracked() - next_pos).abs() > 1e-4 {
                position.set(next_pos);
            }
        })
        .on_mouse_move(move |e: &MouseEvent| {
            if e.pressed_button == Some(MouseButton::Left) {
                let page_x = e.page_position.x.0;
                let scroll_target = mouse_drag.with(|state| {
                    let (start_x, start_scroll, dragged) = match *state {
                        Some(s) => s,
                        None => {
                            let cur = scroll_x.get_untracked();
                            *state = Some((page_x, cur, false));
                            return None;
                        }
                    };
                    let dx = page_x - start_x;
                    if dragged || dx.abs() > 5.0 {
                        *state = Some((start_x, start_scroll, true));
                        drag_suppress.set(true);
                        let max_s =
                            drag_count.get().saturating_sub(1) as f32 * current_stride_untracked();
                        Some((start_scroll - dx).clamp(0.0, max_s))
                    } else {
                        None
                    }
                });
                if let Some(next_x) = scroll_target {
                    scroller.scroll_to(point(px(next_x), px(0.0)), false);
                }
            } else {
                finish_mouse_drag();
            }
        })
        .on_mouse_up(move |_: &MouseEvent| finish_up())
        .on_mouse_leave(move |_: &MouseEvent| finish_leave())
        .child(
            // Constant-width scroll track: `viewport_w + (count - 1) * stride`, so max scroll
            // is always `(count - 1) * stride` with zero layout collapse or feedback oscillation.
            view()
                .relative()
                .flex_shrink_0()
                .h_full()
                .w(move || {
                    let count = item_count_signal.get().max(track_count.get());
                    let stride = current_stride();
                    px(viewport_w.get() + count.saturating_sub(1) as f32 * stride)
                })
                .child(props.children),
        )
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
        let count = c.item_count_signal.get().max(c.item_count.get());
        let (vis_x, vis_w, inner_w) = layout_item(
            my_index,
            count,
            c.position.get(),
            c.variant.get(),
            c.viewport_w.get(),
            c.gap.get().max(0.0),
            props.width.get(),
        );
        (c.scroll_x.get() + vis_x, vis_w, inner_w)
    };

    let geom_cap = geom.clone();
    let caption_opacity = move || -> f32 {
        let (_, vis_w, _) = geom_cap();
        ((vis_w - 104.0) / 56.0).clamp(0.0, 1.0)
    };

    let ctx_h = ctx.clone();
    let height_px = move || {
        px(ctx_h
            .as_ref()
            .map(|c| c.item_height.get())
            .unwrap_or(220.0)
            .max(80.0))
    };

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
            if c.suppress_click.replace(false) {
                return;
            }
            (c.scroll_to_index)(my_index);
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
