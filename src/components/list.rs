use std::cell::Cell;
use std::rc::Rc;

use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

/// Visual style of a Material 3 [`List`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ListVariant {
    /// Standard contiguous list on surface.
    #[default]
    Standard,
    /// M3 Expressive segmented card list with 2dp gaps, outer 16dp / inner 4dp corners, and selection shape morph.
    Segmented,
}

#[derive(Clone)]
struct ListContext {
    variant: Prop<ListVariant>,
    count: Rc<Cell<usize>>,
    count_signal: Signal<usize>,
}

/// Properties for [`List`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListProps {
    /// `standard` or M3 Expressive `segmented` list style.
    #[prop(default)]
    pub variant: Prop<ListVariant>,
    /// [`ListItem`] children.
    pub children: Prop<Children>,
}

/// A Material 3 List supporting Standard and M3 Expressive Segmented styles.
#[component]
pub fn List(props: ListProps) -> impl IntoElement {
    let count = Rc::new(Cell::new(0usize));
    let count_signal = signal(0usize);
    provide_context(ListContext {
        variant: props.variant,
        count,
        count_signal,
    });

    view()
        .flex_col()
        .w_full()
        .style_with(move |s| match props.variant.get() {
            ListVariant::Standard => s.gap(px(0.0)),
            ListVariant::Segmented => s.gap(px(2.0)),
        })
        .child(props.children)
}

/// Properties for [`ListItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Primary headline text.
    pub headline: Prop<SharedString>,
    /// Optional supporting description below the headline.
    pub supporting_text: Prop<Option<SharedString>>,
    /// Optional small overline text above the headline.
    pub overline: Prop<Option<SharedString>>,
    /// Optional leading avatar, icon, or control slot.
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing icon, metadata, or control slot.
    pub trailing: Prop<Option<Slot>>,
    /// Whether this item is selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Enable press interaction and ripple (`true` by default).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
}

/// A Material 3 ListItem with headline, overline, supporting text, leading/trailing slots,
/// and true M3E Segmented per-item corner morphing.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let ctx = use_context::<ListContext>();
    let my_index = ctx
        .as_ref()
        .map(|c| {
            let idx = c.count.get();
            c.count.set(idx + 1);
            let count_cell = Rc::clone(&c.count);
            let count_sig = c.count_signal;
            effect(move || {
                let total = count_cell.get();
                untracked(|| {
                    if count_sig.get_untracked() != total {
                        count_sig.set(total);
                    }
                });
            });
            let count_cell = Rc::clone(&c.count);
            cleanup(move || {
                let next = count_cell.get().saturating_sub(1);
                count_cell.set(next);
                count_sig.try_set(next);
            });
            idx
        })
        .unwrap_or(0);

    let list_variant = ctx.as_ref().map(|c| c.variant);
    let list_count = ctx.as_ref().map(|c| c.count_signal);
    let segmented = move || {
        list_variant
            .map(|v| v.get() == ListVariant::Segmented)
            .unwrap_or(false)
    };
    let ripple = Ripple::new(move || props.interactive.get() && !props.disabled.get());

    let bg = move || {
        if props.selected.get() {
            theme().adaptive(|c| c.secondary_container)
        } else if segmented() {
            theme().adaptive(|c| c.surface_container_low)
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };
    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface)
        }
    };

    let overline_el = dynamic(move || {
        let overline = props.overline.get()?;
        Some(
            text(overline)
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::LabelSmall).style())
                }),
        )
    });

    let supporting_el = dynamic(move || {
        let sup = props.supporting_text.get()?;
        Some(
            text(sup)
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::BodyMedium).style())
                }),
        )
    });

    let corner_radii = move || -> (f32, f32) {
        if !segmented() {
            return (0.0, 0.0);
        }
        let outer = design(|d| d.shapes.corner(ShapeToken::Large));
        let inner = design(|d| d.shapes.corner(ShapeToken::ExtraSmall));
        if props.selected.get() {
            // M3E selected segmented list item morphs all 4 corners to large pill-card radius.
            (outer, outer)
        } else {
            let total = list_count.map(|c| c.get()).unwrap_or(1).max(1);
            let top_r = if my_index == 0 { outer } else { inner };
            let bot_r = if my_index + 1 >= total { outer } else { inner };
            (top_r, bot_r)
        }
    };

    let button = nsh_base::button()
        .disabled(move || props.disabled.get() || !props.interactive.get())
        .selected(props.selected)
        .accessibility_label(move || Some(props.headline.get()))
        .flex_row()
        .items_center()
        .w_full()
        .min_h(move || {
            let has_overline = props.overline.get().is_some();
            let has_supporting = props.supporting_text.get().is_some();
            px(match (has_overline, has_supporting) {
                (true, true) => 88.0,
                (true, false) | (false, true) => 72.0,
                (false, false) => 56.0,
            })
        })
        .px(px(16.0))
        .py(px(10.0))
        .bg(bg)
        .text_color(fg)
        .style_with(move |s| {
            let (top_r, bot_r) = corner_radii();
            s.rounded_t(px(top_r)).rounded_b(px(bot_r))
        })
        .app_class("transition-[colors,border-radius]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .hover(|s| {
            s.bg(move || {
                if props.interactive.get() {
                    state_layer(bg(), fg(), 0.08)
                } else {
                    bg()
                }
            })
        })
        .active(move |s| {
            if segmented() && props.interactive.get() {
                let pressed_r = design(|d| d.shapes.corner(ShapeToken::Medium));
                s.rounded_t(px(pressed_r)).rounded_b(px(pressed_r))
            } else {
                s
            }
        })
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .child(ripple.layer_corners(fg, move || {
            if ripple.pressed() && segmented() && props.interactive.get() {
                Corners::all(px(design(|d| d.shapes.corner(ShapeToken::Medium))))
            } else {
                let (top_r, bot_r) = corner_radii();
                Corners {
                    top_left: px(top_r),
                    top_right: px(top_r),
                    bottom_left: px(bot_r),
                    bottom_right: px(bot_r),
                }
            }
        }))
        .child(
            // Keep leading/trailing slots inside a plain view so NSH does not forward them to nsh_base::Button.
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap(px(16.0))
                .child(props.leading.place(|slot| {
                    slot.flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                }))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .gap(px(2.0))
                        .child(overline_el)
                        .child(text(props.headline).state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::BodyLarge).style())
                        }))
                        .child(supporting_el),
                )
                .child(props.trailing.place(|slot| {
                    slot.flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                })),
        );

    ripple.attach(button)
}
