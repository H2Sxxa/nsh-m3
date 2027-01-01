use crate::components::select::{SelectItemContext, SelectOption};
use crate::components::text_field::{TextFieldSize, TextFieldVariant};
use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{ColorRole, Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_base::{SelectEntry, SelectItem};
use nsh_core::{TransformKind, prelude::*};

/// Properties for [`Combobox`], a Material 3 Expressive Editable / Searchable Exposed Dropdown Menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// Visual style (`filled` or `outlined`).
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// Container height scale (`standard` 56dp default, `compact` 36dp, or a custom height).
    #[prop(default)]
    pub size: Prop<TextFieldSize>,
    /// Currently selected option value (`None` when nothing is selected).
    pub value: Prop<Option<SharedString>>,
    /// Selectable options displayed and filtered in the dropdown menu.
    #[prop(default)]
    pub options: Prop<Vec<SelectOption>>,
    /// Optional floating label text (rendered in the notched outline or filled header; hidden in `compact`).
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Helper text displayed below the field.
    pub supporting_text: Prop<Option<SharedString>>,
    /// Error message displayed below the field (also activates error styling).
    pub error_text: Prop<Option<SharedString>>,
    /// Force error styling even without `errorText`.
    #[prop(default)]
    pub error: Prop<bool>,
    /// Optional container background override (for `filled` variant, defaults to `surfaceContainer`).
    pub container_color: Prop<Option<ColorRole>>,
    /// Container corner shape role (`medium` / 12dp on standard, `small` / 8dp on compact by default).
    pub shape: Prop<Option<ShapeToken>>,
    /// Show a clear button while an option is selected (`true` by default).
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Filter `options` automatically as the user types (`true` by default; set `false` for async/server filtering).
    #[prop(default = true)]
    pub filterable: Prop<bool>,
    /// Mark the dropdown list as loading (hides `emptyText` while fetching remote results).
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Disable typing, opening, and selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Text shown in the dropdown when no option matches the current query (`"No matches"` by default).
    #[prop(default = SharedString::from("No matches"))]
    pub empty_text: Prop<SharedString>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Optional custom renderer for each dropdown item's inner content.
    pub render_item: Prop<Option<Renderer<SelectItemContext>>>,
    /// Accessible name override for the combobox.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Combobox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// Emitted when the selected value changes (`None` when cleared).
    #[args(value)]
    Change(Option<String>),
    /// Emitted as the user types a filter query.
    #[args(query)]
    QueryChange(String),
}

/// A Material 3 Expressive Editable / Searchable Exposed Dropdown Menu built on `nsh_base::Combobox`,
/// matching [`TextField`](crate::TextField) (rounded M3E geometry, inside-box floating label,
/// 3dp focus outline) and [`Menu`](crate::Menu) (16dp expressive surface, rounded rows, checked indicator).
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let open = signal(false);
    let hovered = signal(false);
    let query = signal(String::new());
    let label_width = signal(0.0_f32);

    let is_error = move || props.error.get() || props.error_text.get().is_some();
    let is_outlined = move || props.variant.get() == TextFieldVariant::Outlined;
    let has_leading = move || props.leading_icon.get().is_some();
    let height = move || props.size.get().height();
    let is_compact = move || height() <= 42.0;
    let has_label = move || !is_compact() && props.label.get().is_some();
    let corner_radius = move || {
        let default_shape = if is_compact() {
            ShapeToken::Small
        } else {
            ShapeToken::Medium
        };
        design(|d| d.shapes.corner(props.shape.get().unwrap_or(default_shape)))
    };
    let is_floated = move || {
        open.get()
            || props.value.get().is_some_and(|v| !v.is_empty())
            || !query.get().is_empty()
            || props.placeholder.get().is_some()
    };

    let chevron_rot = animated_value(0.0);
    let float_progress = animated_value(if untracked(is_floated) { 1.0 } else { 0.0 });

    effect(move || {
        let active = open.get() && !props.disabled.get();
        let target_rot = if active { 180.0 } else { 0.0 };
        let target_float = if is_floated() { 1.0 } else { 0.0 };
        if motion.reduced() {
            chevron_rot.set(target_rot);
            float_progress.set(target_float);
        } else {
            chevron_rot.spring(target_rot, motion.spring(MotionToken::FastSpatial));
            float_progress.spring(target_float, motion.spring(MotionToken::DefaultSpatial));
        }
    });

    let label_rest_y = animated_value(8.0);
    let label_half_shrink = animated_value(0.0);
    effect(move || {
        let h = height();
        let inner_min_h = (h - 16.0).max(24.0);
        label_rest_y.set(((inner_min_h - 24.0) * 0.5).max(0.0));
    });
    effect(move || {
        label_half_shrink.set(label_width.get() * 0.125);
    });

    let label_y = float_progress
        .interpolate(&[0.0, 1.0], &[1.0, 0.0])
        .mul(&label_rest_y);
    let label_scale = float_progress.interpolate(&[0.0, 1.0], &[1.0, 0.75]);
    let label_x = float_progress.mul(&label_half_shrink).mul(-1.0);

    let label_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if is_error() {
            theme().adaptive(|c| c.error)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let items = move || {
        props.options.with(|opts| {
            opts.iter()
                .map(|opt| {
                    SelectItem::new(opt.value.clone(), opt.label.clone())
                        .disabled(opt.disabled.unwrap_or(false))
                })
                .collect::<Vec<_>>()
        })
    };

    let selected_vec = move || {
        Some(
            props
                .value
                .get()
                .map(|v| vec![v])
                .unwrap_or_default(),
        )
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
        let left = if has_leading() { 16.0 + 24.0 + 12.0 } else { 16.0 };
        Some(
            view()
                .absolute()
                .left(px(left))
                .top(px(8.0))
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
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::BodyLarge).style())
                        }),
                ),
        )
    });

    let field_box = nsh_base::combobox()
        .items(items)
        .value(selected_vec)
        .placeholder(move || {
            if has_label() && !is_floated() {
                None
            } else {
                props
                    .placeholder
                    .get()
                    .or_else(|| if is_compact() { props.label.get() } else { None })
            }
        })
        .cleanable(props.clearable)
        .filterable(props.filterable)
        .loading(props.loading)
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
                .or_else(|| props.placeholder.get())
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .margin(px(8.0))
        .w_full()
        .flex_row()
        .items_center()
        .min_h(move || px(height()))
        .px(move || px(if is_compact() { 12.0 } else { 16.0 }))
        .py(move || px(if is_compact() { 4.0 } else { 8.0 }))
        .gap(move || px(if is_compact() { 8.0 } else { 12.0 }))
        .input_style(move |s| {
            let p = theme();
            let placeholder_c = if dark() {
                p.dark.on_surface_variant
            } else {
                p.light.on_surface_variant
            };
            let caret_c = if is_error() {
                if dark() { p.dark.error } else { p.light.error }
            } else if dark() {
                p.dark.primary
            } else {
                p.light.primary
            };
            let token = if is_compact() {
                TypographyToken::BodyMedium
            } else {
                TypographyToken::BodyLarge
            };
            let typo = design(|d| d.text_style(token));
            let fg = if props.disabled.get() {
                p.adaptive(|c| c.on_surface).opacity(0.38)
            } else {
                p.adaptive(|c| c.on_surface)
            };
            let s = s
                .flex_1()
                .min_w(px(0.0))
                .text_color(fg)
                .placeholder_color(Hsla::from(placeholder_c))
                .caret_color(Hsla::from(caret_c));
            let s = if has_label() { s.pt(px(18.0)) } else { s };
            typo.apply_metrics(s)
        })
        .prefix(props.leading_icon.place(move |slot| {
            slot.size(move || px(if is_compact() { 18.0 } else { 24.0 }))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(move || theme().adaptive(|c| c.on_surface_variant))
        }))
        .clear_button_class(
            "rounded-[14px] hover:bg-m3-on-surface/8 active:bg-m3-on-surface/10 \
             active:rounded-[8px] transition-[colors,border-radius,opacity]",
        )
        .clear_button_style(|s| {
            s.size(px(28.0))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(theme().adaptive(|c| c.on_surface_variant))
                .style_with(MotionToken::FastSpatial.transition())
        })
        .clear_button(icon::draw(icon::outlined::CLOSE).size(px(18.0)))
        .clear_button_accessibility_label("Clear selection")
        .trigger_button(
            view()
                .size(move || px(if is_compact() { 24.0 } else { 28.0 }))
                .rounded(move || px(if is_compact() { 12.0 } else { 14.0 }))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(label_color)
                .app_class(
                    "hover:bg-m3-on-surface/8 active:bg-m3-on-surface/10 \
                     active:rounded-[8px] transition-[colors,border-radius]",
                )
                .style_with(MotionToken::FastSpatial.transition())
                .child(
                    view()
                        .items_center()
                        .justify_center()
                        .bind_rotate(&chevron_rot)
                        .child(
                            icon::draw(icon::outlined::ARROW_DROP_DOWN)
                                .size(move || px(if is_compact() { 18.0 } else { 22.0 })),
                        ),
                ),
        )
        .popup_starting_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.95)
            }
        })
        .popup_ending_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.97)
            }
        })
        .popup_style(move |s| {
            let radius = px(design(|d| d.shapes.corner(ShapeToken::Large)));
            let palette = theme();
            let shadow = if dark() {
                palette.dark.shadow
            } else {
                palette.light.shadow
            };
            Elevation::Level2.apply_shadow(
                s.max_h(px(280.0))
                    .px(px(6.0))
                    .py(px(6.0))
                    .rounded(radius)
                    .border_curve(design(|d| d.shapes.border_curve()))
                    .overflow_hidden()
                    .bg(palette.adaptive(|c| c.surface_container))
                    .text_color(palette.adaptive(|c| c.on_surface))
                    .border_1()
                    .border_color(palette.adaptive(|c| c.outline_variant).opacity(0.45))
                    .transition_all()
                    .style_with(MotionToken::FastSpatial.transition()),
                shadow,
            )
        })
        .list_style(|s| s.flex_col().gap(px(2.0)))
        .item_class(
            "group rounded-[12px] hover:bg-m3-on-surface/8 focus:bg-m3-on-surface/8 \
             active:bg-m3-on-surface/10 selected:bg-m3-secondary-container \
             selected:text-m3-on-secondary-container disabled:opacity-38 transition-colors",
        )
        .item_style(|s| {
            let typo = design(|d| d.text_style(TypographyToken::LabelLarge));
            typo.apply_metrics(
                s.w_full()
                    .min_h(px(44.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .text_color(theme().adaptive(|c| c.on_surface))
                    .style_with(MotionToken::FastEffects.transition()),
            )
        })
        .render_item(move |entry: &SelectEntry| {
            let entry_index = entry.index;
            let entry_val = entry.value.clone();
            let title = entry.title.clone();
            let entry_disabled = entry.disabled;
            dynamic(move || {
                let is_selected = props.value.get().as_ref() == Some(&entry_val);
                if let Some(renderer) = props.render_item.get() {
                    let ctx = SelectItemContext {
                        value: entry_val.clone(),
                        label: title.clone(),
                        selected: is_selected,
                        disabled: entry_disabled,
                    };
                    return renderer
                        .render(format!("item:{entry_index}:{entry_val}"), ctx)
                        .flex_auto()
                        .into_element();
                }
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .gap(px(12.0))
                    .child(
                        text(title.clone())
                            .flex_1()
                            .min_w(px(0.0))
                            .number_of_lines(1),
                    )
                    .child(if is_selected {
                        Some(
                            icon::draw(icon::outlined::CHECK)
                                .size(px(18.0))
                                .flex_shrink_0(),
                        )
                    } else {
                        None
                    })
                    .into_element()
            })
        })
        .empty(
            view()
                .w_full()
                .px(px(16.0))
                .py(px(14.0))
                .items_center()
                .child(
                    text(props.empty_text)
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::BodyMedium).style())
                        }),
                ),
        )
        .on_open_change(move |ev: &nsh_base::ComboboxEvent| {
            if let nsh_base::ComboboxEvent::OpenChange(next, _) = ev {
                open.set(*next);
                if !*next {
                    query.set(String::new());
                }
            }
        })
        .on_change(move |values: &Vec<SharedString>| {
            let first = values.first().map(|s| s.to_string());
            query.set(String::new());
            cx.emit(ComboboxEvent::Change(first));
        })
        .on_query_change(move |q: &SharedString| {
            let s = q.to_string();
            query.set(s.clone());
            cx.emit(ComboboxEvent::QueryChange(s));
        });

    let container = view()
        .relative()
        .w_full()
        .flex_col()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .style_with(move |s| {
            let radius = px(corner_radius());
            let disabled = props.disabled.get();
            let focus_w = if is_compact() { 2.0 } else { 3.0 };
            if is_outlined() {
                let border_color = if disabled {
                    theme().adaptive(|c| c.on_surface).opacity(0.12)
                } else if is_error() {
                    theme().adaptive(|c| c.error)
                } else if open.get() {
                    theme().adaptive(|c| c.primary)
                } else if hovered.get() {
                    theme().adaptive(|c| c.on_surface)
                } else {
                    theme().adaptive(|c| c.outline)
                };
                let focus_color = if !disabled && open.get() {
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
            } else {
                let base = if disabled {
                    theme().adaptive(|c| c.on_surface).opacity(0.06)
                } else {
                    props
                        .container_color
                        .get()
                        .map(ColorRole::resolve)
                        .unwrap_or_else(|| theme().adaptive(|c| c.surface_container))
                };
                let bg = if hovered.get() && !disabled && !open.get() {
                    state_layer(base, theme().adaptive(|c| c.on_surface), 0.08)
                } else {
                    base
                };
                let focus_color = if !disabled && is_error() {
                    theme().adaptive(|c| c.error)
                } else if !disabled && open.get() {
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
        })
        .child(floating_label)
        .child(field_box);

    let footer = dynamic(move || {
        let helper = props.error_text.get().or_else(|| props.supporting_text.get())?;
        let helper_color = move || {
            if is_error() {
                theme().adaptive(|c| c.error)
            } else {
                theme().adaptive(|c| c.on_surface_variant)
            }
        };
        Some(
            view().px(px(16.0)).pt(px(4.0)).child(
                text(helper)
                    .text_color(helper_color)
                    .state_inline_style(|| {
                        design(|d| d.text_style(TypographyToken::BodySmall).style())
                    }),
            ),
        )
    });

    view()
        .flex_col()
        .w_full()
        .child(compact_label)
        .child(container)
        .child(footer)
}
