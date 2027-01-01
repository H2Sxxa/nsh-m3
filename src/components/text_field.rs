use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Visual style of a Material 3 Expressive text field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextFieldVariant {
    /// Filled rounded container (`surfaceContainer`) with inset focus/error outline (no legacy bottom underline).
    #[default]
    Filled,
    /// Transparent rounded container with an unbroken outline stroke and inside-box floating label.
    Outlined,
}

/// Container height scale for [`TextField`] and [`SearchBar`](crate::SearchBar).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum TextFieldSize {
    /// Compact 36 logical pixels for dense desktop sidebars, toolbars, and settings rows.
    Compact,
    /// Standard Material 3 height of 56 logical pixels.
    #[default]
    Standard,
    /// Custom minimum height in logical pixels.
    Custom(f32),
}

crate::theme::numeric_token!(
    TextFieldSize, "a text field size or a positive height", |v| v > 0.0,
    Compact => "compact", Standard => "standard",
);

impl TextFieldSize {
    /// Resolved height in logical pixels.
    pub fn height(self) -> f32 {
        match self {
            Self::Compact => 36.0,
            Self::Standard => 56.0,
            Self::Custom(h) if h.is_finite() && h > 0.0 => h,
            Self::Custom(_) => 56.0,
        }
    }
}

#[derive(Clone, Copy)]
struct FieldMetrics {
    height: f32,
    px: f32,
    py: f32,
    gap: f32,
    icon: f32,
    inner_min_h: f32,
    filled_label_pt: f32,
    typography: TypographyToken,
}

impl FieldMetrics {
    fn resolve(size: TextFieldSize) -> Self {
        let height = size.height();
        if height <= 42.0 {
            let py = 4.0;
            Self {
                height,
                px: 12.0,
                py,
                gap: 8.0,
                icon: 18.0,
                inner_min_h: (height - py * 2.0).max(20.0),
                filled_label_pt: 14.0,
                typography: TypographyToken::BodyMedium,
            }
        } else {
            let py = 8.0;
            Self {
                height,
                px: 16.0,
                py,
                gap: 12.0,
                icon: 24.0,
                inner_min_h: (height - py * 2.0).max(24.0),
                filled_label_pt: 18.0,
                typography: TypographyToken::BodyLarge,
            }
        }
    }
}

/// Properties for [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// Visual style (`filled` or `outlined`).
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// Container height scale (`standard` 56dp default, `compact` 36dp, or a custom height).
    #[prop(default)]
    pub size: Prop<TextFieldSize>,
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
    /// Optional container background override (for `filled` variant, defaults to `surfaceContainer`).
    pub container_color: Prop<Option<ColorRole>>,
    /// Container corner shape role (`medium` / 12dp by default per M3 Expressive).
    pub shape: Prop<Option<ShapeToken>>,
    /// Maximum character count; also shows a live `len / max` counter.
    pub max_length: Prop<Option<u32>>,
    /// Mask text for passwords.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Allow multiple lines of input.
    #[prop(default)]
    pub multiline: Prop<bool>,
    /// Software keyboard layout (`default`, `number-pad`, `decimal-pad`, `numeric`,
    /// `numbers-and-punctuation`, `email-address`, `phone-pad`, `url`).
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Label of the software keyboard's return key (`default`, `done`, `go`, `next`, `search`, `send`).
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Automatic capitalization mode (`sentences` by default, `none`, `words`, `characters`).
    #[prop(default)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enable system spelling and text corrections (`true` by default).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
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

/// A Material 3 Expressive Filled or Outlined text field with rounded M3E container geometry,
/// inside-box spring floating label (shared by both filled and outlined variants), supporting/error text, and character counter.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let focused = signal(false);
    let hovered = signal(false);
    let label_width = signal(0.0_f32);

    let is_error = move || props.error.get() || props.error_text.get().is_some();
    let is_floated = move || {
        focused.get() || !props.value.get().is_empty() || props.prefix.get().is_some()
    };

    let float_progress = animated_value(if untracked(is_floated) { 1.0 } else { 0.0 });

    effect(move || {
        let target_float = if is_floated() { 1.0 } else { 0.0 };
        if motion.reduced() {
            float_progress.set(target_float);
        } else {
            float_progress.spring(target_float, motion.spring(MotionToken::DefaultSpatial));
        }
    });

    let metrics = move || FieldMetrics::resolve(props.size.get());
    let is_compact = move || metrics().height <= 42.0;
    let corner_radius = move || {
        let default_shape = if is_compact() {
            ShapeToken::Small
        } else {
            ShapeToken::Medium
        };
        design(|d| d.shapes.corner(props.shape.get().unwrap_or(default_shape)))
    };

    // Both Filled and Outlined (M3E): label glides from centered inside the inner content column up to top (y=0).
    let label_rest_y = animated_value(8.0);
    effect(move || {
        let m = metrics();
        let line_h = if m.height <= 42.0 { 20.0 } else { 24.0 };
        label_rest_y.set(((m.inner_min_h - line_h) * 0.5).max(0.0));
    });

    let label_y = float_progress
        .interpolate(&[0.0, 1.0], &[1.0, 0.0])
        .mul(&label_rest_y);
    let label_scale = float_progress.interpolate(&[0.0, 1.0], &[1.0, 0.75]);
    // Compensate for center-origin scaling (scale 0.75 shifts left edge right by 0.125 * label_width).
    let label_half_shrink = animated_value(0.0);
    effect(move || {
        label_half_shrink.set(label_width.get() * 0.125);
    });
    let label_x = float_progress.mul(&label_half_shrink).mul(-1.0);

    // M3E spec: label text uses `onSurfaceVariant` (even when focused), switching only for error/disabled.
    let label_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if is_error() {
            theme().adaptive(|c| c.error)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let compact_label = dynamic(move || {
        if !is_compact() {
            return None;
        }
        let label = props.label.get()?;
        Some(
            text(label)
                .number_of_lines(1)
                .px(px(2.0))
                .pb(px(4.0))
                .text_color(label_color)
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::LabelMedium).style())
                }),
        )
    });

    let floating_label = dynamic(move || {
        if is_compact() {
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
                .bind_translate_x(&label_x)
                .bind_translate_y(&label_y)
                .bind_transform(TransformKind::Scale, &label_scale)
                .child(
                    text(label)
                        .number_of_lines(1)
                        .text_color(label_color)
                        .transition_colors()
                        .style_with(MotionToken::FastEffects.transition())
                        .state_inline_style(move || {
                            let token = metrics().typography;
                            design(|d| d.text_style(token).style())
                        }),
                ),
        )
    });

    let prefix_el = dynamic(move || {
        let prefix = props.prefix.get()?;
        Some(
            text(prefix)
                .text_color(move || {
                    if props.disabled.get() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else {
                        theme().adaptive(|c| c.on_surface)
                    }
                })
                .state_inline_style(move || {
                    let token = metrics().typography;
                    design(|d| d.text_style(token).style())
                }),
        )
    });

    let suffix_el = dynamic(move || {
        let suffix = props.suffix.get()?;
        Some(
            text(suffix)
                .text_color(move || {
                    if props.disabled.get() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else {
                        theme().adaptive(|c| c.on_surface)
                    }
                })
                .state_inline_style(move || {
                    let token = metrics().typography;
                    design(|d| d.text_style(token).style())
                }),
        )
    });

    let field_input = nsh_base::input()
        .flex_1()
        .min_w(px(0.0))
        .value(move || props.value.get().to_string())
        .placeholder(move || {
            if !is_compact() && props.label.get().is_some() && !is_floated() {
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
            let hsla = Hsla::from(c);
            if props.disabled.get() {
                hsla.opacity(0.38)
            } else {
                hsla
            }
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
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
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
        .state_inline_style(move || {
            let token = metrics().typography;
            design(|d| d.text_style(token).style())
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

    let container = view()
        .relative()
        .flex_col()
        .w_full()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .style_with(move |s| {
            let radius = px(corner_radius());
            let disabled = props.disabled.get();
            let focus_w = if is_compact() { 2.0 } else { 3.0 };
            match props.variant.get() {
                TextFieldVariant::Filled => {
                    let base = if disabled {
                        theme().adaptive(|c| c.on_surface).opacity(0.04)
                    } else {
                        props
                            .container_color
                            .get()
                            .map(ColorRole::resolve)
                            .unwrap_or_else(|| theme().adaptive(|c| c.surface_container))
                    };
                    let bg = if hovered.get() && !disabled && !focused.get() {
                        state_layer(base, theme().adaptive(|c| c.on_surface), 0.08)
                    } else {
                        base
                    };
                    let focus_color = if !disabled && is_error() {
                        theme().adaptive(|c| c.error)
                    } else if !disabled && focused.get() {
                        theme().adaptive(|c| c.primary)
                    } else if is_error() {
                        theme().adaptive(|c| c.error).opacity(0.0)
                    } else {
                        theme().adaptive(|c| c.primary).opacity(0.0)
                    };
                    s.rounded(radius)
                        .border_curve(design(|d| d.shapes.border_curve()))
                        .overflow_hidden()
                        .bg(bg)
                        .outline(px(focus_w))
                        .outline_offset(px(-focus_w))
                        .outline_color(focus_color)
                }
                TextFieldVariant::Outlined => {
                    let border_color = if disabled {
                        theme().adaptive(|c| c.on_surface).opacity(0.12)
                    } else if is_error() {
                        theme().adaptive(|c| c.error)
                    } else if focused.get() {
                        theme().adaptive(|c| c.primary)
                    } else if hovered.get() {
                        theme().adaptive(|c| c.on_surface)
                    } else {
                        theme().adaptive(|c| c.outline)
                    };
                    let focus_color = if !disabled && focused.get() {
                        if is_error() {
                            theme().adaptive(|c| c.error)
                        } else {
                            theme().adaptive(|c| c.primary)
                        }
                    } else if is_error() {
                        theme().adaptive(|c| c.error).opacity(0.0)
                    } else {
                        theme().adaptive(|c| c.primary).opacity(0.0)
                    };
                    s.rounded(radius)
                        .border_curve(design(|d| d.shapes.border_curve()))
                        .overflow_hidden()
                        .bg(AdaptiveColor::TRANSPARENT)
                        .border(px(1.0))
                        .border_color(border_color)
                        .outline(px(focus_w))
                        .outline_offset(px(-focus_w))
                        .outline_color(focus_color)
                }
            }
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(move || px(metrics().gap))
                .px(move || px(metrics().px))
                .py(move || px(metrics().py))
                .min_h(move || px(metrics().height))
                .child(props.leading_icon.place(move |slot| {
                    slot.size(move || px(metrics().icon))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(move || {
                            if props.disabled.get() {
                                theme().adaptive(|c| c.on_surface).opacity(0.38)
                            } else {
                                theme().adaptive(|c| c.on_surface_variant)
                            }
                        })
                }))
                .child(
                    view()
                        .relative()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(move || px(metrics().inner_min_h))
                        .flex_col()
                        .justify_center()
                        .style_when(
                            move || !is_compact() && props.label.get().is_some(),
                            move |s| s.pt(px(metrics().filled_label_pt)),
                        )
                        .child(floating_label)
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
                    slot.size(move || px(metrics().icon))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(label_color)
                })),
        );

    let footer = dynamic(move || {
        let helper = props.error_text.get().or_else(|| props.supporting_text.get());
        let max_len = props.max_length.get();
        if helper.is_none() && max_len.is_none() {
            return None;
        }
        let helper_color = move || {
            if props.disabled.get() {
                theme().adaptive(|c| c.on_surface).opacity(0.38)
            } else if is_error() {
                theme().adaptive(|c| c.error)
            } else {
                theme().adaptive(|c| c.on_surface_variant)
            }
        };
        let char_count = props.value.get().chars().count();
        let over_limit = max_len.is_some_and(|max| char_count > max as usize);
        let count_text = max_len.map(|max| SharedString::from(format!("{char_count} / {max}")));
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
                            design(|d| d.text_style(TypographyToken::BodySmall).style())
                        }),
                )
                .when_some(count_text, |v, count| {
                    v.child(
                        text(count)
                            .flex_shrink_0()
                            .text_color(move || {
                                if props.disabled.get() {
                                    theme().adaptive(|c| c.on_surface).opacity(0.38)
                                } else if is_error() || over_limit {
                                    theme().adaptive(|c| c.error)
                                } else {
                                    theme().adaptive(|c| c.on_surface_variant)
                                }
                            })
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::BodySmall).style()
                                })
                            }),
                    )
                }),
        )
    });

    view()
        .flex_col()
        .w_full()
        .child(compact_label)
        .child(container)
        .child(footer)
}
