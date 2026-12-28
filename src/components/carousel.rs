use std::cell::Cell;
use std::rc::Rc;

use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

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
    item_count: Rc<Cell<usize>>,
    item_count_signal: Signal<usize>,
    scroll_to_index: Rc<dyn Fn(usize)>,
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

fn estimated_max_scroll(
    count: usize,
    variant: CarouselVariant,
    viewport_w: f32,
    gap: f32,
) -> f32 {
    if count <= 1 {
        return 0.0;
    }
    let mut total = 0.0_f32;
    for i in 0..count {
        total += item_width_at(variant, i as f32, viewport_w, gap);
        if i + 1 < count {
            total += gap;
        }
    }
    (total - viewport_w).max(0.0)
}

/// A Material 3 Carousel built on native horizontal scrolling (`scroll().horizontal()`)
/// with M3 keyline mask-clipping (content never squishes), native snap-to-item physics,
/// and effortless nested scrolling on mobile (Android/iOS) and desktop.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let init_pos = props.active_index.get_untracked().unwrap_or(0) as f32;
    let position = signal(init_pos);
    let item_count = Rc::new(Cell::new(0usize));
    let item_count_signal = signal(0usize);
    let viewport_w = signal(600.0_f32);
    let measured_max_scroll = signal(0.0_f32);
    let scroller = element_ref();

    let effective_max_scroll = {
        let item_count = Rc::clone(&item_count);
        move || {
            let measured = measured_max_scroll.get();
            if measured > 1.0 {
                return measured;
            }
            let count = item_count_signal.get().max(item_count.get());
            estimated_max_scroll(
                count,
                props.variant.get(),
                viewport_w.get(),
                props.gap.get().max(0.0),
            )
        }
    };

    let effective_max_scroll_untracked = {
        let item_count = Rc::clone(&item_count);
        move || {
            let measured = measured_max_scroll.get_untracked();
            if measured > 1.0 {
                return measured;
            }
            let count = item_count_signal.get_untracked().max(item_count.get());
            estimated_max_scroll(
                count,
                props.variant.get_untracked(),
                viewport_w.get_untracked(),
                props.gap.get_untracked().max(0.0),
            )
        }
    };

    let scroll_to_index: Rc<dyn Fn(usize)> = {
        let item_count = Rc::clone(&item_count);
        let max_scroll_fn = effective_max_scroll_untracked.clone();
        Rc::new(move |idx: usize| {
            let count = item_count.get();
            if count <= 1 {
                return;
            }
            let clamped = idx.min(count - 1);
            let max_s = max_scroll_fn();
            let target_x = (clamped as f32 / (count - 1) as f32) * max_s;
            scroller.scroll_to(point(px(target_x), px(0.0)), !reduce_motion());
        })
    };

    // Reset measured scroll range when variant or gap changes so snap offsets recompute cleanly.
    effect(move || {
        let _ = props.variant.get();
        let _ = props.gap.get();
        untracked(|| {
            if measured_max_scroll.get_untracked() != 0.0 {
                measured_max_scroll.set(0.0);
            }
        });
    });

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
        position,
        item_count: Rc::clone(&item_count),
        item_count_signal,
        scroll_to_index: Rc::clone(&scroll_to_index),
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
    let key_scroll = Rc::clone(&scroll_to_index);
    let key_count = Rc::clone(&item_count);
    let scroll_count = Rc::clone(&item_count);

    scroll()
        .horizontal()
        .scrollbar(false)
        .bounces(true)
        .disable_interval_momentum(true)
        .element_ref(&scroller)
        .focusable(true)
        .w_full()
        .h(move || px(props.item_height.get().max(80.0)))
        .items_center()
        .gap(move || px(props.gap.get().max(0.0)))
        .snap_offsets(move || {
            let count = item_count_signal.get().max(snap_count.get());
            if count <= 1 {
                return Vec::new();
            }
            let max_s = effective_max_scroll();
            if max_s <= 1.0 {
                return Vec::new();
            }
            let step = max_s / (count - 1) as f32;
            (0..count).map(|i| px(i as f32 * step)).collect()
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
            let max_s = (e.content_size.width.0 - e.size.width.0).max(0.0);
            if max_s > 1.0 && measured_max_scroll.get_untracked() <= 1.0 {
                measured_max_scroll.set(max_s);
            }
            let count = scroll_count.get();
            let next_pos = if count > 1 && max_s > 1.0 {
                (e.offset.x.0 / max_s).clamp(0.0, 1.0) * (count - 1) as f32
            } else {
                0.0
            };
            if (position.get_untracked() - next_pos).abs() > 1e-4 {
                position.set(next_pos);
            }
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
    let widths = move || -> (f32, f32) {
        let Some(ref c) = ctx_geom else {
            return (220.0, 220.0);
        };
        let variant = c.variant.get();
        let vw = c.viewport_w.get();
        let gap = c.gap.get().max(0.0);
        let (large, _, _) = keyline_sizes(variant, vw, gap);
        if let Some(explicit) = props.width.get() {
            let w = explicit.max(52.0);
            return (w, w);
        }
        let inner_w = large.max(52.0);
        let vis_w = item_width_at(variant, (my_index as f32 - c.position.get()).abs(), vw, gap);
        (vis_w, inner_w)
    };

    let widths_cap = widths.clone();
    let caption_opacity = move || -> f32 {
        let (vis_w, _) = widths_cap();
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
            (c.scroll_to_index)(my_index);
        }
    };

    let widths_outer = widths.clone();
    let widths_inner = widths;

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
        .flex_shrink_0()
        .w(move || px(widths_outer().0))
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
                .w(move || px(widths_inner().1))
                .h_full()
                .flex_col()
                .justify_end()
                .child(view().flex_1().child(props.children))
                .child(caption),
        )
}
