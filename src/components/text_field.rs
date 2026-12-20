use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{
    Color, TransformKind,
    canvas::{LineCap, LineJoin},
    element::Painter,
    prelude::*,
};

/// Visual style of a Material 3 text field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextFieldVariant {
    /// Filled container with a bottom active indicator line.
    #[default]
    Filled,
    /// Transparent container with a zero-CLS notched outline stroke and floating label.
    Outlined,
}

/// Properties for [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// Visual style (`filled` or `outlined`).
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// Current text value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Floating label text.
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text shown when empty and floated (or when no label is set).
    pub placeholder: Prop<Option<SharedString>>,
    /// Optional prefix text before the editable value.
    pub prefix: Prop<Option<SharedString>>,
    /// Optional suffix text after the editable value.
    pub suffix: Prop<Option<SharedString>>,
    /// Helper text displayed below the field.
    pub supporting_text: Prop<Option<SharedString>>,
    /// Error message displayed below the field (also activates error styling).
    pub error_text: Prop<Option<SharedString>>,
    /// Force error styling even without `errorText`.
    #[prop(default)]
    pub error: Prop<bool>,
    /// Optional container background override (for `filled` variant).
    pub container_color: Prop<Option<ColorRole>>,
    /// Maximum character count; also shows a live `len / max` counter.
    pub max_length: Prop<Option<u32>>,
    /// Mask text for passwords.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Allow multiple lines of input.
    #[prop(default)]
    pub multiline: Prop<bool>,
    /// Disable editing and interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allow selection/copying but prevent editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Optional trailing icon slot.
    pub trailing_icon: Prop<Option<Slot>>,
}

/// Events emitted by [`TextField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldEvent {
    /// Emitted when the text changes.
    #[args(value)]
    Change(String),
    /// Emitted when the user submits the field.
    #[args(value)]
    Submit(String),
    /// Emitted when the field gains focus.
    Focus,
    /// Emitted when the field loses focus.
    Blur,
}

fn draw_notched_outline(
    w: f32,
    h: f32,
    radius: f32,
    stroke_w: f32,
    color: Color,
    notch: Option<(f32, f32)>,
    float_progress: &AnimatedValue,
) -> Painter {
    let p = Painter::new();
    if w <= 2.0 || h <= 2.0 {
        return p;
    }
    let ins = stroke_w * 0.5;
    let l = ins;
    let t = ins;
    let r_edge = w - ins;
    let b = h - ins;
    let cr = radius.min((r_edge - l) * 0.5).min((b - t) * 0.5).max(0.0);

    let p = p
        .stroke_color(color)
        .line_width(stroke_w)
        .line_cap(LineCap::Round)
        .line_join(LineJoin::Round)
        .begin_path();

    let pt = |x: f32, y: f32| point(px(x), px(y));
    if let Some((n_start, n_end)) = notch {
        let ns = n_start.clamp(l + cr, r_edge - cr);
        let ne = n_end.clamp(ns, r_edge - cr);
        let mid = (ns + ne) * 0.5;
        let right_start = float_progress.interpolate(&[0.0, 1.0], &[mid, ne]);
        let left_end = float_progress.interpolate(&[0.0, 1.0], &[mid, ns]);
        p.move_to(&right_start, t)
            .line_to(r_edge - cr, t)
            .quadratic_curve_to(pt(r_edge, t), pt(r_edge, t + cr))
            .line_to(r_edge, b - cr)
            .quadratic_curve_to(pt(r_edge, b), pt(r_edge - cr, b))
            .line_to(l + cr, b)
            .quadratic_curve_to(pt(l, b), pt(l, b - cr))
            .line_to(l, t + cr)
            .quadratic_curve_to(pt(l, t), pt(l + cr, t))
            .line_to(&left_end, t)
            .stroke()
    } else {
        p.move_to(l + cr, t)
            .line_to(r_edge - cr, t)
            .quadratic_curve_to(pt(r_edge, t), pt(r_edge, t + cr))
            .line_to(r_edge, b - cr)
            .quadratic_curve_to(pt(r_edge, b), pt(r_edge - cr, b))
            .line_to(l + cr, b)
            .quadratic_curve_to(pt(l, b), pt(l, b - cr))
            .line_to(l, t + cr)
            .quadratic_curve_to(pt(l, t), pt(l + cr, t))
            .close_path()
            .stroke()
    }
}

/// A Material 3 Filled or Outlined text field with a true transparent notched outline (zero CLS),
/// spring floating label, center-out active indicator, supporting/error text, and character counter.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let focused = signal(false);
    let hovered = signal(false);
    let box_size = signal(Size::<Points>::default());
    let label_width = signal(0.0_f32);

    let is_error = move || props.error.get() || props.error_text.get().is_some();
    let is_outlined = move || props.variant.get() == TextFieldVariant::Outlined;
    let has_leading = move || props.leading_icon.get().is_some();
    let is_floated = move || {
        focused.get() || !props.value.get().is_empty() || props.prefix.get().is_some()
    };

    let float_progress = animated_value(if untracked(is_floated) { 1.0 } else { 0.0 });
    let focus_scale = animated_value(0.0);

    effect(move || {
        let target_float = if is_floated() { 1.0 } else { 0.0 };
        let target_focus = if focused.get() { 1.0 } else { 0.0 };
        if reduce_motion() {
            float_progress.set(target_float);
            focus_scale.set(target_focus);
        } else {
            float_progress.spring(target_float, MotionToken::DefaultSpatial.spring());
            focus_scale.spring(target_focus, MotionToken::FastSpatial.spring());
        }
    });

    // Filled: inside 42px content column (py 8px), input sits below the 18px label band;
    // label glides from centered (y=11) up to top (y=0).
    let filled_label_y = float_progress.interpolate(&[0.0, 1.0], &[11.0, 0.0]);
    // Outlined: anchored directly on 56px container at top=18px (20px line height -> center y=28);
    // floated rides up by -28px so its midpoint sits cleanly at y=0 inside the physical outline notch.
    let outlined_label_y = float_progress.interpolate(&[0.0, 1.0], &[0.0, -28.0]);
    let label_scale = float_progress.interpolate(&[0.0, 1.0], &[1.0, 0.75]);
    // Compensate for center-origin scaling (scale 0.75 shifts left edge right by 0.125 * label_width).
    let label_half_shrink = animated_value(0.0);
    effect(move || {
        label_half_shrink.set(label_width.get() * 0.125);
    });
    let filled_label_x = float_progress.mul(&label_half_shrink).mul(-1.0);
    let outlined_lead_shift = float_progress.interpolate(&[0.0, 1.0], &[0.0, -36.0]);
    let outlined_label_x_lead = outlined_lead_shift.add(&filled_label_x);

    let accent_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if is_error() {
            theme().adaptive(|c| c.error)
        } else if focused.get() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let filled_label = dynamic(move || {
        if is_outlined() {
            return None;
        }
        let label = props.label.get()?;
        Some(
            view()
                .absolute()
                .left_0()
                .top(px(0.0))
                .pointer_events(PointerEvents::None)
                .on_layout(move |b: &Bounds<Points>| {
                    if (label_width.get_untracked() - b.size.width.0).abs() > 0.5 {
                        label_width.set(b.size.width.0);
                    }
                })
                .bind_translate_x(&filled_label_x)
                .bind_translate_y(&filled_label_y)
                .bind_transform(TransformKind::Scale, &label_scale)
                .child(
                    text(label)
                        .number_of_lines(1)
                        .text_color(accent_color)
                        .transition_colors()
                        .ease_spring(MotionToken::FastEffects.spring())
                        .state_inline_style(|| {
                            design(|d| d.typography.resolve(TypographyToken::BodyLarge).style())
                        }),
                ),
        )
    });

    let outlined_label = dynamic(move || {
        if !is_outlined() {
            return None;
        }
        let label = props.label.get()?;
        let lead = has_leading();
        let node = view()
            .absolute()
            .left(px(if lead { 52.0 } else { 16.0 }))
            .top(px(16.0))
            .pointer_events(PointerEvents::None)
            .on_layout(move |b: &Bounds<Points>| {
                if (label_width.get_untracked() - b.size.width.0).abs() > 0.5 {
                    label_width.set(b.size.width.0);
                }
            });
        // IMPORTANT: translate MUST precede scale so scale(0.75) does not shrink translateX/Y.
        let node = if lead {
            node.bind_translate_x(&outlined_label_x_lead)
        } else {
            node.bind_translate_x(&filled_label_x)
        };
        Some(
            node.bind_translate_y(&outlined_label_y)
                .bind_transform(TransformKind::Scale, &label_scale)
                .child(
                    text(label)
                        .number_of_lines(1)
                        .text_color(accent_color)
                        .transition_colors()
                        .ease_spring(MotionToken::FastEffects.spring())
                        .state_inline_style(|| {
                            design(|d| d.typography.resolve(TypographyToken::BodyLarge).style())
                        }),
                ),
        )
    });

    // True physical notched outline drawn on GPU canvas: zero background patch, zero CLS.
    let outlined_stroke = dynamic(move || {
        if !is_outlined() {
            return None;
        }
        Some(
            canvas(move || {
                let sz = box_size.get();
                let disabled = props.disabled.get();
                let stroke_w = if focused.get() && !disabled { 2.0 } else { 1.0 };
                let p = theme();
                let scheme = if dark() { &p.dark } else { &p.light };
                let color = if disabled {
                    Color::from(Hsla::from(scheme.on_surface).opacity(0.12))
                } else if is_error() {
                    scheme.error
                } else if focused.get() {
                    scheme.primary
                } else if hovered.get() {
                    scheme.on_surface
                } else {
                    scheme.outline
                };
                let radius = design(|d| d.shapes.corner(ShapeToken::ExtraSmall));
                let lw = label_width.get();
                let notch = if props.label.get().is_some() && lw > 0.0 {
                    // Floated label left edge is at x=16.0 with scale=0.75 (origin x=0);
                    // symmetric 6px gap on both left and right edges.
                    const GAP: f32 = 6.0;
                    Some((16.0 - GAP, 16.0 + lw * 0.75 + GAP))
                } else {
                    None
                };
                draw_notched_outline(
                    sz.width.0,
                    sz.height.0,
                    radius,
                    stroke_w,
                    color,
                    notch,
                    &float_progress,
                )
            })
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None),
        )
    });

    let prefix_el = dynamic(move || {
        let prefix = props.prefix.get()?;
        Some(
            text(prefix)
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                .state_inline_style(|| {
                    design(|d| d.typography.resolve(TypographyToken::BodyLarge).style())
                }),
        )
    });

    let suffix_el = dynamic(move || {
        let suffix = props.suffix.get()?;
        Some(
            text(suffix)
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                .state_inline_style(|| {
                    design(|d| d.typography.resolve(TypographyToken::BodyLarge).style())
                }),
        )
    });

    let field_input = nsh_base::input()
        .flex_1()
        .min_w(px(0.0))
        .value(move || props.value.get().to_string())
        .placeholder(move || {
            if props.label.get().is_some() && !is_floated() {
                String::new()
            } else {
                props
                    .placeholder
                    .get()
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            }
        })
        .placeholder_color(move || {
            let p = theme();
            let c = if dark() {
                p.dark.on_surface_variant
            } else {
                p.light.on_surface_variant
            };
            Hsla::from(c)
        })
        .caret_color(move || {
            let p = theme();
            let scheme = if dark() { &p.dark } else { &p.light };
            let c = if is_error() {
                scheme.error
            } else {
                scheme.primary
            };
            Hsla::from(c)
        })
        .masked(props.masked)
        .multiline(props.multiline)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .when_some(props.max_length.get_untracked(), |el, max| {
            el.max_length(max)
        })
        .text_color(move || {
            if props.disabled.get() {
                theme().adaptive(|c| c.on_surface).opacity(0.38)
            } else {
                theme().adaptive(|c| c.on_surface)
            }
        })
        .state_inline_style(|| {
            design(|d| d.typography.resolve(TypographyToken::BodyLarge).style())
        })
        .on_focus(move || {
            focused.set(true);
            cx.emit(TextFieldEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            cx.emit(TextFieldEvent::Blur);
        })
        .on_change(move |text: &str| cx.emit(TextFieldEvent::Change(text.to_owned())))
        .on_submit(move |text: &str| cx.emit(TextFieldEvent::Submit(text.to_owned())));

    let indicator_bar = dynamic(move || {
        if is_outlined() {
            return None;
        }
        Some(
            view()
                .relative()
                .w_full()
                .h(px(2.0))
                .items_center()
                .justify_end()
                .child(
                    view()
                        .w_full()
                        .h(px(1.0))
                        .bg(move || {
                            if is_error() {
                                theme().adaptive(|c| c.error)
                            } else if hovered.get() && !props.disabled.get() {
                                theme().adaptive(|c| c.on_surface)
                            } else {
                                theme().adaptive(|c| c.on_surface_variant)
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || {
                            if is_error() {
                                theme().adaptive(|c| c.error)
                            } else {
                                theme().adaptive(|c| c.primary)
                            }
                        })
                        .bind_transform(TransformKind::ScaleX, &focus_scale),
                ),
        )
    });

    let container = view()
        .relative()
        .flex_col()
        .w_full()
        .on_layout(move |b: &Bounds<Points>| {
            if box_size.get_untracked() != b.size {
                box_size.set(b.size);
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .transition_colors()
        .ease_spring(MotionToken::FastEffects.spring())
        .style_with(move |s| {
            let radius = px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall)));
            let disabled = props.disabled.get();
            match props.variant.get() {
                TextFieldVariant::Filled => {
                    let base = if disabled {
                        theme().adaptive(|c| c.on_surface).opacity(0.04)
                    } else {
                        props
                            .container_color
                            .get()
                            .map(ColorRole::resolve)
                            .unwrap_or_else(|| {
                                theme().adaptive(|c| c.surface_container_highest)
                            })
                    };
                    let bg = if hovered.get() && !disabled && !focused.get() {
                        state_layer(base, theme().adaptive(|c| c.on_surface), 0.08)
                    } else {
                        base
                    };
                    s.rounded_t(radius).overflow_hidden().bg(bg)
                }
                TextFieldVariant::Outlined => {
                    let s = s.rounded(radius).bg(AdaptiveColor::TRANSPARENT);
                    if props.label.get().is_some() {
                        s.mt(px(8.0))
                    } else {
                        s
                    }
                }
            }
        })
        .child(outlined_stroke)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(8.0))
                .min_h(px(56.0))
                .child(props.leading_icon.place(move |slot| {
                    slot.size(px(24.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(move || theme().adaptive(|c| c.on_surface_variant))
                }))
                .child(
                    view()
                        .relative()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(40.0))
                        .flex_col()
                        .justify_center()
                        .style_when(
                            move || !is_outlined() && props.label.get().is_some(),
                            |s| s.pt(px(18.0)),
                        )
                        .child(filled_label)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .child(prefix_el)
                                .child(field_input)
                                .child(suffix_el),
                        ),
                )
                .child(props.trailing_icon.place(move |slot| {
                    slot.size(px(24.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(accent_color)
                })),
        )
        .child(outlined_label)
        .child(indicator_bar);

    let footer = dynamic(move || {
        let helper = props.error_text.get().or_else(|| props.supporting_text.get());
        let max_len = props.max_length.get();
        if helper.is_none() && max_len.is_none() {
            return None;
        }
        let helper_color = move || {
            if is_error() {
                theme().adaptive(|c| c.error)
            } else {
                theme().adaptive(|c| c.on_surface_variant)
            }
        };
        let count_text = max_len.map(|max| {
            let len = props.value.get().chars().count();
            SharedString::from(format!("{len} / {max}"))
        });
        Some(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(16.0))
                .pt(px(4.0))
                .gap(px(12.0))
                .child(
                    text(helper.unwrap_or_default())
                        .flex_1()
                        .text_color(helper_color)
                        .state_inline_style(|| {
                            design(|d| d.typography.resolve(TypographyToken::BodySmall).style())
                        }),
                )
                .when_some(count_text, |v, count| {
                    v.child(
                        text(count)
                            .flex_shrink_0()
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.typography.resolve(TypographyToken::BodySmall).style()
                                })
                            }),
                    )
                }),
        )
    });

    view().flex_col().w_full().child(container).child(footer)
}
