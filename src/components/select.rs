use crate::components::text_field::{TextFieldSize, TextFieldVariant};
use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{ColorRole, Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::prelude::*;

/// A selectable option inside a [`Select`] (Material 3 Exposed Dropdown Menu).
#[derive(Debug, Clone, PartialEq, JsObject)]
#[prop(exact)]
pub struct SelectOption {
    /// Machine value emitted on selection.
    pub value: SharedString,
    /// Visible label text.
    pub label: SharedString,
    /// Disable selecting this option.
    pub disabled: Option<bool>,
}

/// Context passed to `render_item` in [`Select`] and [`Combobox`](crate::Combobox).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SelectItemContext {
    /// Machine value of the option.
    pub value: SharedString,
    /// Visible label text of the option.
    pub label: SharedString,
    /// Whether this option is currently selected.
    pub selected: bool,
    /// Whether this option is disabled.
    pub disabled: bool,
}

/// Properties for [`Select`], a Material 3 Exposed Dropdown Menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Visual style (`filled` or `outlined`).
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// Container height scale (`standard` 56dp default, `compact` 36dp, or a custom height).
    #[prop(default)]
    pub size: Prop<TextFieldSize>,
    /// Currently selected option value.
    pub value: Prop<Option<SharedString>>,
    /// Selectable options displayed in the dropdown menu.
    #[prop(default)]
    pub options: Prop<Vec<SelectOption>>,
    /// Optional label text.
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text shown when no option is selected.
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
    /// Disable opening and selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Optional custom renderer for each dropdown item's inner content.
    pub render_item: Prop<Option<Renderer<SelectItemContext>>>,
    /// Accessible name override for the dropdown trigger.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// Emitted when the user picks an option.
    #[args(value)]
    Change(String),
}

/// A Material 3 Exposed Dropdown Menu combining a field trigger with an anchored popup menu.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let open = signal(false);
    let hovered = signal(false);
    let trigger_width = signal(200.0_f32);
    let chevron_rot = animated_value(0.0);

    effect(move || {
        let active = open.get() && !props.disabled.get();
        let target_rot = if active { 180.0 } else { 0.0 };
        if motion.reduced() {
            chevron_rot.set(target_rot);
        } else {
            chevron_rot.spring(target_rot, motion.spring(MotionToken::FastSpatial));
        }
    });

    let is_error = move || props.error.get() || props.error_text.get().is_some();
    let is_outlined = move || props.variant.get() == TextFieldVariant::Outlined;
    let height = move || props.size.get().height();
    let is_compact = move || height() <= 42.0;
    let corner_radius = move || {
        let default_shape = if is_compact() {
            ShapeToken::Small
        } else {
            ShapeToken::Medium
        };
        design(|d| d.shapes.corner(props.shape.get().unwrap_or(default_shape)))
    };

    let selected_label = move || {
        let current = props.value.get()?;
        props.options.with(|opts| {
            opts.iter()
                .find(|opt| opt.value == current)
                .map(|opt| opt.label.clone())
        })
    };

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

    let trigger = nsh_base::button()
        .relative()
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
                .or_else(|| props.placeholder.get())
        })
        .w_full()
        .flex_col()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 0.0 && (trigger_width.get_untracked() - b.size.width.0).abs() > 0.5
            {
                trigger_width.set(b.size.width.0);
            }
        })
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
        .child(
            view()
                .flex_row()
                .items_center()
                .w_full()
                .min_h(move || px(height()))
                .px(move || px(if is_compact() { 12.0 } else { 16.0 }))
                .py(move || px(if is_compact() { 4.0 } else { 8.0 }))
                .gap(move || px(if is_compact() { 8.0 } else { 12.0 }))
                .child(props.leading_icon.place(move |slot| {
                    slot.size(move || px(if is_compact() { 18.0 } else { 24.0 }))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(move || theme().adaptive(|c| c.on_surface_variant))
                }))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .justify_center()
                        .child(dynamic(move || {
                            let label = props.label.get()?;
                            if is_compact() {
                                return None;
                            }
                            Some(
                                text(label)
                                    .number_of_lines(1)
                                    .text_color(label_color)
                                    .state_inline_style(|| {
                                        design(|d| {
                                            d.typography
                                                .resolve(TypographyToken::BodySmall)
                                                .style()
                                        })
                                    }),
                            )
                        }))
                        .child(
                            text(move || {
                                selected_label()
                                    .or_else(|| props.placeholder.get())
                                    .unwrap_or_default()
                            })
                            .number_of_lines(1)
                            .text_color(move || {
                                if props.disabled.get() {
                                    theme().adaptive(|c| c.on_surface).opacity(0.38)
                                } else if selected_label().is_some() {
                                    theme().adaptive(|c| c.on_surface)
                                } else {
                                    theme().adaptive(|c| c.on_surface_variant)
                                }
                            })
                            .state_inline_style(move || {
                                let token = if is_compact() {
                                    TypographyToken::BodyMedium
                                } else {
                                    TypographyToken::BodyLarge
                                };
                                design(|d| d.text_style(token).style())
                            }),
                        ),
                )
                .child(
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
                ),
        );

    let menu_surface = nsh_base::menu()
        .open(move || Some(open.get()))
        .presentation(nsh_base::MenuPresentation::Popover)
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(4.0)
        .close_on_press_outside(true)
        .on_open_change(move |ev: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = ev {
                if props.disabled.get_untracked() && *next {
                    return;
                }
                open.set(*next);
            }
        })
        .trigger(trigger)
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
                s.min_w(px(trigger_width.get().max(160.0)))
                    .max_h(px(280.0))
                    .px(px(6.0))
                    .py(px(6.0))
                    .gap(px(2.0))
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
        .child(each(
            move || props.options.get(),
            |opt| opt.value.clone(),
            move |opt_sig, _| {
                let is_selected = move || {
                    let cur = props.value.get();
                    opt_sig.with(|opt| cur.as_ref() == Some(&opt.value))
                };
                let is_disabled = move || opt_sig.with(|opt| opt.disabled.unwrap_or(false));
                let bg = move || {
                    if is_selected() {
                        theme().adaptive(|c| c.secondary_container)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                };
                let fg = move || {
                    if is_disabled() {
                        theme().adaptive(|c| c.on_surface).opacity(0.38)
                    } else if is_selected() {
                        theme().adaptive(|c| c.on_secondary_container)
                    } else {
                        theme().adaptive(|c| c.on_surface)
                    }
                };
                nsh_base::menu_item()
                    .disabled(is_disabled)
                    .close_on_select(true)
                    .w_full()
                    .min_h(px(44.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(12.0))
                    .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .bg(bg)
                    .text_color(fg)
                    .transition_colors()
                    .style_with(MotionToken::FastEffects.transition())
                    .hover(move |s| s.bg(move || state_layer(bg(), fg(), 0.08)))
                    .focus_visible(move |s| s.bg(move || state_layer(bg(), fg(), 0.10)))
                    .active(move |s| s.bg(move || state_layer(bg(), fg(), 0.10)))
                    .on_select(move || {
                        let val = opt_sig.with(|opt| opt.value.to_string());
                        open.set(false);
                        cx.emit(SelectEvent::Change(val));
                    })
                    .child(dynamic(move || {
                        if let Some(renderer) = props.render_item.get() {
                            let ctx = opt_sig.with(|opt| SelectItemContext {
                                value: opt.value.clone(),
                                label: opt.label.clone(),
                                selected: is_selected(),
                                disabled: opt.disabled.unwrap_or(false),
                            });
                            let key = format!("item:{}", ctx.value);
                            return renderer.render(key, ctx).flex_auto().into_element();
                        }
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .w_full()
                            .gap(px(12.0))
                            .child(
                                text(move || opt_sig.with(|opt| opt.label.clone()))
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .state_inline_style(|| {
                                        design(|d| {
                                            d.text_style(TypographyToken::BodyLarge).style()
                                        })
                                    }),
                            )
                            .child(dynamic(move || {
                                if !is_selected() {
                                    return None;
                                }
                                Some(icon::draw(icon::outlined::CHECK).size(px(18.0)))
                            }))
                            .into_element()
                    }))
            },
        ));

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
            view()
                .px(px(16.0))
                .pt(px(4.0))
                .child(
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
        .child(menu_surface)
        .child(footer)
}
