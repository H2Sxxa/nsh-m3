use crate::components::select::SelectOption;
use crate::components::text_field::{TextFieldSize, TextFieldVariant};
use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{ColorRole, Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_base::SelectItem;
use nsh_core::{TransformKind, prelude::*};

/// Properties for [`Combobox`], a Material 3 Editable / Searchable Exposed Dropdown Menu.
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
    /// Optional label text shown above the input (hidden in `compact` size).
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
    /// Optional container background override (for `filled` variant).
    pub container_color: Prop<Option<ColorRole>>,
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

/// A Material 3 Editable / Searchable Exposed Dropdown Menu built on `nsh_base::Combobox`,
/// supporting live type-to-filter, keyboard navigation, clear button, and mobile sheet presentation.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let open = signal(false);
    let hovered = signal(false);
    let chevron_rot = animated_value(0.0);
    let focus_scale = animated_value(0.0);

    effect(move || {
        let active = open.get() && !props.disabled.get();
        let target_rot = if active { 180.0 } else { 0.0 };
        let target_focus = if active { 1.0 } else { 0.0 };
        if reduce_motion() {
            chevron_rot.set(target_rot);
            focus_scale.set(target_focus);
        } else {
            chevron_rot.spring(target_rot, MotionToken::FastSpatial.spring());
            focus_scale.spring(target_focus, MotionToken::FastSpatial.spring());
        }
    });

    let is_error = move || props.error.get() || props.error_text.get().is_some();
    let is_outlined = move || props.variant.get() == TextFieldVariant::Outlined;
    let height = move || props.size.get().height();
    let is_compact = move || height() <= 42.0;

    let accent_color = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if is_error() {
            theme().adaptive(|c| c.error)
        } else if open.get() {
            theme().adaptive(|c| c.primary)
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

    let field_box = nsh_base::combobox()
        .items(items)
        .value(selected_vec)
        .placeholder(move || {
            props
                .placeholder
                .get()
                .or_else(|| if is_compact() { props.label.get() } else { None })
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
        .gap(move || px(if is_compact() { 8.0 } else { 10.0 }))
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
            let typo = design(|d| d.typography.resolve(token));
            let fg = if props.disabled.get() {
                p.adaptive(|c| c.on_surface).opacity(0.38)
            } else {
                p.adaptive(|c| c.on_surface)
            };
            typo.apply(
                s.flex_1()
                    .min_w(px(0.0))
                    .text_color(fg)
                    .placeholder_color(Hsla::from(placeholder_c))
                    .caret_color(Hsla::from(caret_c)),
            )
        })
        .prefix(props.leading_icon.place(move |slot| {
            slot.size(move || px(if is_compact() { 18.0 } else { 22.0 }))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(move || theme().adaptive(|c| c.on_surface_variant))
        }))
        .clear_button_style(|s| {
            s.size(px(24.0))
                .rounded_full()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(theme().adaptive(|c| c.on_surface_variant))
        })
        .clear_button(icon::draw(icon::outlined::CLOSE).size(px(16.0)))
        .clear_button_accessibility_label("Clear selection")
        .trigger_button(
            view()
                .size(move || px(if is_compact() { 18.0 } else { 24.0 }))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(accent_color)
                .bind_rotate(&chevron_rot)
                .child(
                    icon::draw(icon::outlined::ARROW_DROP_DOWN)
                        .size(move || px(if is_compact() { 18.0 } else { 22.0 })),
                ),
        )
        .popup_starting_style(|s| {
            if reduce_motion() {
                s
            } else {
                s.opacity(0.0).scale(0.96)
            }
        })
        .popup_ending_style(|s| {
            if reduce_motion() {
                s
            } else {
                s.opacity(0.0).scale(0.98)
            }
        })
        .popup_style(move |s| {
            let radius = px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall)));
            let palette = theme();
            let shadow = if dark() {
                palette.dark.shadow
            } else {
                palette.light.shadow
            };
            Elevation::Level2.apply_shadow(
                s.max_h(px(280.0))
                    .py(px(4.0))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(palette.adaptive(|c| c.surface_container))
                    .text_color(palette.adaptive(|c| c.on_surface))
                    .transition_all()
                    .ease_spring(MotionToken::FastSpatial.spring()),
                shadow,
            )
        })
        .item_class("focus:bg-m3-on-surface/8 selected:bg-m3-secondary-container selected:text-m3-on-secondary-container disabled:opacity-38")
        .item_style(|s| {
            let typo = design(|d| d.typography.resolve(TypographyToken::BodyLarge));
            typo.apply(
                s.w_full()
                    .min_h(px(44.0))
                    .px(px(16.0))
                    .py(px(8.0))
                    .flex_row()
                    .items_center()
                    .text_color(theme().adaptive(|c| c.on_surface)),
            )
        })
        .empty(
            view()
                .w_full()
                .px(px(16.0))
                .py(px(12.0))
                .items_center()
                .child(
                    text(props.empty_text)
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .state_inline_style(|| {
                            design(|d| d.typography.resolve(TypographyToken::BodyMedium).style())
                        }),
                ),
        )
        .on_open_change(move |ev: &nsh_base::ComboboxEvent| {
            if let nsh_base::ComboboxEvent::OpenChange(next, _) = ev {
                open.set(*next);
            }
        })
        .on_change(move |values: &Vec<SharedString>| {
            let first = values.first().map(|s| s.to_string());
            cx.emit(ComboboxEvent::Change(first));
        })
        .on_query_change(move |q: &SharedString| {
            cx.emit(ComboboxEvent::QueryChange(q.to_string()));
        });

    let label_header = dynamic(move || {
        let label = props.label.get()?;
        if is_compact() {
            return None;
        }
        Some(
            view().px(px(16.0)).pt(px(6.0)).child(
                text(label)
                    .number_of_lines(1)
                    .text_color(accent_color)
                    .state_inline_style(|| {
                        design(|d| d.typography.resolve(TypographyToken::BodySmall).style())
                    }),
            ),
        )
    });

    let container = view()
        .relative()
        .w_full()
        .flex_col()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .transition_colors()
        .ease_spring(MotionToken::FastEffects.spring())
        .style_with(move |s| {
            let radius = px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall)));
            let disabled = props.disabled.get();
            if is_outlined() {
                s.rounded(radius).bg(AdaptiveColor::TRANSPARENT)
            } else {
                let base = if disabled {
                    theme().adaptive(|c| c.on_surface).opacity(0.04)
                } else {
                    props
                        .container_color
                        .get()
                        .map(ColorRole::resolve)
                        .unwrap_or_else(|| theme().adaptive(|c| c.surface_container_highest))
                };
                let bg = if hovered.get() && !disabled && !open.get() {
                    state_layer(base, theme().adaptive(|c| c.on_surface), 0.08)
                } else {
                    base
                };
                s.rounded_t(radius).overflow_hidden().bg(bg)
            }
        })
        .child(dynamic(move || {
            if !is_outlined() {
                return None;
            }
            Some(
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .transition_colors()
                    .ease_spring(MotionToken::FastEffects.spring())
                    .style_with(move |s| {
                        let radius = px(design(|d| d.shapes.corner(ShapeToken::ExtraSmall)));
                        let disabled = props.disabled.get();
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
                        let border_w = if open.get() && !disabled { 2.0 } else { 1.0 };
                        s.rounded(radius)
                            .border(px(border_w))
                            .border_color(border_color)
                    }),
            )
        }))
        .child(label_header)
        .child(field_box)
        .child(dynamic(move || {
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
                    .child(view().w_full().h(px(1.0)).bg(move || {
                        if is_error() {
                            theme().adaptive(|c| c.error)
                        } else if hovered.get() && !props.disabled.get() {
                            theme().adaptive(|c| c.on_surface)
                        } else {
                            theme().adaptive(|c| c.on_surface_variant)
                        }
                    }))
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
        }));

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
                        design(|d| d.typography.resolve(TypographyToken::BodySmall).style())
                    }),
            ),
        )
    });

    view().flex_col().w_full().child(container).child(footer)
}
