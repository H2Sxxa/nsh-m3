use std::cell::Cell;
use std::rc::Rc;

use crate::components::button::{ButtonEvent, ButtonSize};
use crate::interaction::{Ripple, state_layer};
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

#[derive(Clone, Copy)]
struct GroupMetrics {
    height: f32,
    px: f32,
    gap: f32,
    icon: f32,
    inner_radius: f32,
    label: TypographyToken,
}

impl GroupMetrics {
    fn resolve(size: ButtonSize) -> Self {
        match size {
            ButtonSize::ExtraSmall => Self {
                height: 32.0,
                px: 12.0,
                gap: 6.0,
                icon: 20.0,
                inner_radius: 4.0,
                label: TypographyToken::LabelLarge,
            },
            ButtonSize::Small => Self {
                height: 40.0,
                px: 16.0,
                gap: 8.0,
                icon: 20.0,
                inner_radius: 8.0,
                label: TypographyToken::LabelLarge,
            },
            ButtonSize::Medium => Self {
                height: 56.0,
                px: 24.0,
                gap: 8.0,
                icon: 24.0,
                inner_radius: 8.0,
                label: TypographyToken::TitleMedium,
            },
            ButtonSize::Large => Self {
                height: 96.0,
                px: 48.0,
                gap: 12.0,
                icon: 32.0,
                inner_radius: 16.0,
                label: TypographyToken::HeadlineSmall,
            },
            ButtonSize::ExtraLarge => Self {
                height: 136.0,
                px: 64.0,
                gap: 16.0,
                icon: 40.0,
                inner_radius: 20.0,
                label: TypographyToken::HeadlineLarge,
            },
            ButtonSize::Custom(h) => {
                let height = if h.is_finite() && h > 0.0 { h } else { 40.0 };
                let label = if height <= 34.0 {
                    TypographyToken::LabelMedium
                } else if height <= 48.0 {
                    TypographyToken::LabelLarge
                } else {
                    TypographyToken::TitleMedium
                };
                Self {
                    height,
                    px: (height * 0.38).clamp(8.0, 48.0),
                    gap: (height * 0.18).clamp(4.0, 16.0),
                    icon: (height * 0.45).clamp(14.0, 40.0),
                    inner_radius: (height * 0.15).clamp(4.0, 20.0),
                    label,
                }
            }
        }
    }
}

/// Layout style of an M3 Expressive [`ButtonGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonGroupVariant {
    /// Separate buttons with expressive neighbor-squeeze spring physics.
    #[default]
    Standard,
    /// Connected buttons with tight 2dp seams and pill outer ends (replaces SegmentedButton).
    Connected,
}

#[derive(Clone)]
pub(crate) struct ButtonGroupContext {
    pub(crate) variant: Prop<ButtonGroupVariant>,
    pub(crate) size: Prop<ButtonSize>,
    pub(crate) count: Rc<Cell<usize>>,
    pub(crate) count_signal: Signal<usize>,
    /// `(index, layout_width)` of the currently pressed item in this group.
    pub(crate) pressed: Signal<Option<(usize, f32)>>,
}

/// Shared neighbor-squeeze spring state for any button (`Button`, `IconButton`, `ButtonGroupItem`)
/// placed inside a [`ButtonGroup`].
#[derive(Clone)]
pub(crate) struct GroupSqueeze {
    pub(crate) group: ButtonGroupContext,
    pub(crate) my_index: usize,
    pub(crate) my_width: Signal<f32>,
    local_pressed: Signal<bool>,
    pub(crate) scale_x: AnimatedValue,
    pub(crate) shift_x: AnimatedValue,
    pub(crate) inv_scale_x: AnimatedNode,
}

impl GroupSqueeze {
    pub(crate) fn set_pressed(&self, down: bool) {
        self.local_pressed.set(down);
        if down {
            self.group
                .pressed
                .set(Some((self.my_index, self.my_width.get_untracked())));
        } else if self
            .group
            .pressed
            .get_untracked()
            .is_some_and(|(idx, _)| idx == self.my_index)
        {
            self.group.pressed.set(None);
        }
    }

    pub(crate) fn record_width(&self, width: f32) {
        if width > 0.0 && (self.my_width.get_untracked() - width).abs() > 0.5 {
            self.my_width.set(width);
        }
    }
}

/// Registers the calling button with its enclosing [`ButtonGroup`], if any, and drives M3E
/// Standard ButtonGroup neighbor-squeeze spring physics. Returns `None` outside a `ButtonGroup`.
pub(crate) fn use_button_group_squeeze(
    disabled: impl Fn() -> bool + 'static,
) -> Option<GroupSqueeze> {
    let group = use_context::<ButtonGroupContext>()?;
    let my_index = group.count.get();
    group.count.set(my_index + 1);
    {
        let count = Rc::clone(&group.count);
        let count_sig = group.count_signal;
        effect(move || {
            let total = count.get();
            untracked(|| {
                if count_sig.get_untracked() != total {
                    count_sig.set(total);
                }
            });
        });
    }
    {
        let count = Rc::clone(&group.count);
        let count_sig = group.count_signal;
        cleanup(move || {
            let next = count.get().saturating_sub(1);
            count.set(next);
            count_sig.try_set(next);
        });
    }

    let local_pressed = signal(false);
    let my_width = signal(0.0_f32);
    let scale_x = animated_value(1.0);
    let shift_x = animated_value(0.0);
    // Piecewise-linear 1/x over [0.70, 1.30] keeps inner icon & label 1:1 undistorted (<0.12% error)
    // while staying phase-locked with the container's GPU spring animation.
    let inv_scale_x = scale_x.interpolate(
        &[
            0.70, 0.75, 0.80, 0.85, 0.90, 0.95, 1.00, 1.05, 1.10, 1.15, 1.20, 1.25, 1.30,
        ],
        &[
            1.0 / 0.70,
            1.0 / 0.75,
            1.0 / 0.80,
            1.0 / 0.85,
            1.0 / 0.90,
            1.0 / 0.95,
            1.0,
            1.0 / 1.05,
            1.0 / 1.10,
            1.0 / 1.15,
            1.0 / 1.20,
            1.0 / 1.25,
            1.0 / 1.30,
        ],
    );

    let group_variant = group.variant;
    let group_pressed = group.pressed;
    let group_count = Rc::clone(&group.count);
    let scale_x_eff = scale_x.clone();
    let shift_x_eff = shift_x.clone();

    // M3E Standard ButtonGroup neighbor-squeeze geometry:
    // - Connected variant never scales (corner morphing only, per M3E spec).
    // - Standard variant expands the pressed item by ~15% (clamped 8..20dp) while immediate
    //   neighbors yield the exact same distance, keeping the group's outer edges and 8dp gaps fixed.
    effect(move || {
        let is_connected = group_variant.get() == ButtonGroupVariant::Connected;
        let (target_scale, target_shift) = if disabled() || is_connected {
            (1.0_f32, 0.0_f32)
        } else {
            let total = group_count.get();
            let w = my_width.get();
            if total <= 1 || w <= 1.0 {
                (1.0, 0.0)
            } else if local_pressed.get() {
                let delta = (w * 0.15).clamp(8.0, 20.0);
                let s = ((w + delta) / w).min(1.25);
                let actual_delta = (s - 1.0) * w;
                let shift = if my_index == 0 {
                    // Keep outer left edge fixed; expand rightward into right neighbor.
                    actual_delta * 0.5
                } else if my_index + 1 == total {
                    // Keep outer right edge fixed; expand leftward into left neighbor.
                    -actual_delta * 0.5
                } else {
                    // Middle item expands symmetrically into both neighbors.
                    0.0
                };
                (s, shift)
            } else if let Some((active_idx, active_w)) = group_pressed.get()
                && active_idx.abs_diff(my_index) == 1
                && active_w > 1.0
            {
                let active_delta = (active_w * 0.15).clamp(8.0, 20.0).min(active_w * 0.25);
                let active_at_edge = active_idx == 0 || active_idx + 1 == total;
                // Edge pressed item pushes its single neighbor by full delta; middle splits half each.
                let yield_px = if active_at_edge {
                    active_delta
                } else {
                    active_delta * 0.5
                };
                let new_w = (w - yield_px).max(w * 0.72);
                let actual_yield = w - new_w;
                let s = new_w / w;
                let shift = if my_index < active_idx {
                    // Left neighbor: keep outer left edge fixed, pull right edge inward.
                    -actual_yield * 0.5
                } else {
                    // Right neighbor: keep outer right edge fixed, pull left edge inward.
                    actual_yield * 0.5
                };
                (s, shift)
            } else {
                (1.0, 0.0)
            }
        };

        if reduce_motion() {
            scale_x_eff.set(target_scale);
            shift_x_eff.set(target_shift);
        } else {
            let spring = MotionToken::FastSpatial.spring();
            scale_x_eff.spring(target_scale, spring);
            shift_x_eff.spring(target_shift, spring);
        }
    });

    Some(GroupSqueeze {
        group,
        my_index,
        my_width,
        local_pressed,
        scale_x,
        shift_x,
        inv_scale_x,
    })
}

/// Properties for [`ButtonGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// `standard` (spaced with neighbor squeeze) or `connected` (segmented).
    #[prop(default)]
    pub variant: Prop<ButtonGroupVariant>,
    /// Container height scale (`extraSmall` 32dp, `small` 40dp default, `medium`, `large`, `extraLarge`, or a custom height).
    #[prop(default)]
    pub size: Prop<ButtonSize>,
    /// Override gap in logical pixels (`8` for standard, `2` for connected).
    pub spacing: Prop<Option<f32>>,
    /// [`ButtonGroupItem`] or [`Button`] children.
    pub children: Prop<Children>,
}

/// An M3 Expressive button group (Standard with neighbor squeeze, or Connected replacing SegmentedButton).
#[component]
pub fn ButtonGroup(props: ButtonGroupProps) -> impl IntoElement {
    let count = Rc::new(Cell::new(0usize));
    let count_signal = signal(0usize);
    let pressed = signal(None::<(usize, f32)>);
    provide_context(ButtonGroupContext {
        variant: props.variant,
        size: props.size,
        count,
        count_signal,
        pressed,
    });

    view()
        .flex_row()
        .items_center()
        .style_with(move |s| {
            let gap = props.spacing.get().unwrap_or(match props.variant.get() {
                ButtonGroupVariant::Standard => 8.0,
                ButtonGroupVariant::Connected => 2.0,
            });
            s.gap(px(gap))
        })
        .child(props.children)
}

/// Properties for [`ButtonGroupItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupItemProps {
    /// Button label text.
    pub label: Prop<SharedString>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Whether this item is currently selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// A selectable item inside a [`ButtonGroup`] with M3E spring shape morphing and neighbor squeeze.
#[component]
pub fn ButtonGroupItem(props: ButtonGroupItemProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let squeeze = use_button_group_squeeze(move || props.disabled.get());
    let ripple = Ripple::new(move || !props.disabled.get());

    let group_variant = squeeze.as_ref().map(|s| s.group.variant);
    let group_size = squeeze.as_ref().map(|s| s.group.size);
    let corner_count = squeeze.as_ref().map(|s| s.group.count_signal);
    let my_index = squeeze.as_ref().map(|s| s.my_index).unwrap_or(0);

    let is_connected = move || {
        group_variant
            .map(|v| v.get() == ButtonGroupVariant::Connected)
            .unwrap_or(false)
    };

    let bg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.12)
        } else if props.selected.get() {
            theme().adaptive(|c| c.secondary_container)
        } else {
            theme().adaptive(|c| c.surface_container)
        }
    };

    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.on_secondary_container)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let metrics = move || {
        GroupMetrics::resolve(group_size.map(|s| s.get()).unwrap_or_default())
    };

    // Exact half-height avoids border-radius spring overshoot / corner flicker.
    // Connected variant applies outer pill corners directly on edge items so parent overflow_hidden is not needed.
    let corner_radii = move || -> (f32, f32) {
        let m = metrics();
        let half = m.height * 0.5;
        if props.selected.get() || !is_connected() {
            return (half, half);
        }
        let inner = m.inner_radius.min(half);
        let total = corner_count.map(|c| c.get()).unwrap_or(1).max(1);
        let left_r = if my_index == 0 { half } else { inner };
        let right_r = if my_index + 1 >= total { half } else { inner };
        (left_r, right_r)
    };

    let squeeze_layout = squeeze.clone();
    let squeeze_down = squeeze.clone();
    let squeeze_up = squeeze.clone();
    let squeeze_press = squeeze.clone();

    let mut button = nsh_base::button()
        .disabled(props.disabled)
        .selected(props.selected)
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || px(metrics().height))
        .px(move || px(metrics().px))
        .on_layout(move |b: &Bounds<Points>| {
            if let Some(ref s) = squeeze_layout {
                s.record_width(b.size.width.0);
            }
        })
        .style_with(move |s| {
            let (l, r) = corner_radii();
            s.rounded_l(px(l)).rounded_r(px(r))
        })
        .bg(bg)
        .text_color(fg)
        .app_class("transition-[colors,border-radius]")
        .ease_spring(MotionToken::FastSpatial.spring())
        .hover(|s| s.bg(move || state_layer(bg(), fg(), 0.08)))
        .focus_visible(|s| {
            s.bg(move || state_layer(bg(), fg(), 0.10))
                .outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .active(move |s| {
            let pr = (metrics().height * 0.25).clamp(6.0, 16.0);
            s.rounded_l(px(pr))
                .rounded_r(px(pr))
                .bg(move || state_layer(bg(), fg(), 0.10))
        })
        .on_press_down(move || {
            if !props.disabled.get_untracked()
                && let Some(ref s) = squeeze_down
            {
                s.set_pressed(true);
            }
        })
        .on_press_up(move || {
            if let Some(ref s) = squeeze_up {
                s.set_pressed(false);
            }
        })
        .on_press(move || {
            if let Some(ref s) = squeeze_press {
                s.set_pressed(false);
            }
            cx.emit(ButtonEvent::Press);
        })
        .child(ripple.layer_corners(fg, move || {
            if ripple.pressed() {
                let pr = (metrics().height * 0.25).clamp(6.0, 16.0);
                Corners::all(px(pr))
            } else {
                let (l, r) = corner_radii();
                Corners {
                    top_left: px(l),
                    bottom_left: px(l),
                    top_right: px(r),
                    bottom_right: px(r),
                }
            }
        }));

    let mut inner = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || px(metrics().gap))
        .child(props.leading_icon.place(move |slot| {
            slot.size(move || px(metrics().icon))
                .items_center()
                .justify_center()
                .flex_shrink_0()
        }))
        .child(text(props.label).state_inline_style(move || {
            let token = metrics().label;
            let selected = props.selected.get();
            design(|d| {
                if selected {
                    d.selected_text_style(token)
                } else {
                    d.text_style(token)
                }
                .style()
            })
        }));

    if let Some(ref s) = squeeze {
        button = button
            .bind_translate_x(&s.shift_x)
            .bind_transform(TransformKind::ScaleX, &s.scale_x);
        inner = inner.bind_transform(TransformKind::ScaleX, &s.inv_scale_x);
    }

    ripple.attach(button.child(inner))
}
