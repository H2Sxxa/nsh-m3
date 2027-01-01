use crate::components::text_field::TextFieldSize;
use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Properties for [`SearchBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBarProps {
    /// Current query text.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Placeholder hint text (`"Search"` by default).
    #[prop(default = SharedString::from("Search"))]
    pub placeholder: Prop<SharedString>,
    /// Container height scale (`standard` 56dp default, `compact` 36dp, or a custom height).
    #[prop(default)]
    pub size: Prop<TextFieldSize>,
    /// Optional leading slot (defaults to a Material search icon).
    pub leading: Prop<Option<Slot>>,
    /// Optional trailing slot (e.g. avatar or voice icon).
    pub trailing: Prop<Option<Slot>>,
    /// Show a clear button when `value` is non-empty (`true` by default).
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Disable editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SearchBar`] and [`SearchView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchEvent {
    /// Query text changed.
    #[args(value)]
    Change(String),
    /// User submitted the search query.
    #[args(value)]
    Submit(String),
    /// User pressed the clear button.
    Clear,
    /// User requested closing a [`SearchView`].
    Dismiss,
}

/// A Material 3 pill-shaped Search Bar.
#[component]
pub fn SearchBar(props: SearchBarProps, cx: Scope<SearchEvent>) -> impl IntoElement {
    let height = move || props.size.get().height();
    let is_compact = move || height() <= 42.0;

    let clear_btn = dynamic(move || {
        if props.disabled.get() || !props.clearable.get() || props.value.get().is_empty() {
            return None;
        }
        let h = height();
        let btn_size = (h - 12.0).clamp(24.0, 36.0);
        let icon_size = if h <= 42.0 { 16.0 } else { 20.0 };
        let pressed_r = (btn_size * 0.25).clamp(6.0, 8.0);
        let fg = || theme().adaptive(|c| c.on_surface_variant);
        Some(
            nsh_base::button()
                .accessibility_label("Clear search")
                .size(px(btn_size))
                .rounded(px(btn_size * 0.5))
                .items_center()
                .justify_center()
                .text_color(fg)
                .app_class("transition-[colors,border-radius,opacity]")
                .style_with(MotionToken::FastSpatial.transition())
                .hover(|s| s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)))
                .active(move |s| {
                    s.rounded(px(pressed_r))
                        .bg(move || state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10))
                })
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(|| theme().adaptive(|c| c.secondary))
                })
                .on_press(move || {
                    cx.emit(SearchEvent::Change(String::new()));
                    cx.emit(SearchEvent::Clear);
                })
                .child(icon::draw(icon::outlined::CLOSE).size(px(icon_size))),
        )
    });

    let container_bg = || theme().adaptive(|c| c.surface_container_high);
    view()
        .flex_row()
        .items_center()
        .w_full()
        .h(move || px(height()))
        .px(move || px(if is_compact() { 12.0 } else { 16.0 }))
        .gap(move || px(if is_compact() { 8.0 } else { 16.0 }))
        .rounded_full()
        .bg(container_bg)
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .opacity(move || if props.disabled.get() { 0.38 } else { 1.0_f32 })
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .hover(|s| {
            s.bg(move || {
                if props.disabled.get() {
                    container_bg()
                } else {
                    state_layer(container_bg(), theme().adaptive(|c| c.on_surface), 0.08)
                }
            })
        })
        .child(dynamic(move || {
            if props.leading.get().is_some() {
                None
            } else {
                let compact = is_compact();
                let box_sz = if compact { 20.0 } else { 24.0 };
                let icon_sz = if compact { 18.0 } else { 22.0 };
                Some(
                    view()
                        .size(px(box_sz))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .child(icon::draw(icon::outlined::SEARCH).size(px(icon_sz))),
                )
            }
        }))
        .child(props.leading.place(move |slot| {
            slot.size(move || px(if is_compact() { 20.0 } else { 24.0 }))
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
        }))
        .child(
            nsh_base::input()
                .flex_1()
                .min_w(px(0.0))
                .value(move || props.value.get().to_string())
                .placeholder(move || props.placeholder.get().to_string())
                .placeholder_color(|| {
                    let p = theme();
                    Hsla::from(if dark() {
                        p.dark.on_surface_variant
                    } else {
                        p.light.on_surface_variant
                    })
                })
                .caret_color(|| {
                    let p = theme();
                    Hsla::from(if dark() {
                        p.dark.primary
                    } else {
                        p.light.primary
                    })
                })
                .disabled(props.disabled)
                .return_key_type(ReturnKeyType::Search)
                .text_color(|| theme().adaptive(|c| c.on_surface))
                .state_inline_style(move || {
                    let token = if is_compact() {
                        TypographyToken::BodyMedium
                    } else {
                        TypographyToken::BodyLarge
                    };
                    design(|d| d.text_style(token).style())
                })
                .on_change(move |text: &str| cx.emit(SearchEvent::Change(text.to_owned())))
                .on_submit(move |text: &str| cx.emit(SearchEvent::Submit(text.to_owned()))),
        )
        .child(clear_btn)
        .child(props.trailing.place(|slot| {
            slot.flex_shrink_0()
                .items_center()
                .justify_center()
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
        }))
}

/// Presentation style of a Material 3 [`SearchView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchViewVariant {
    /// Floating / docked rounded search card (recommended for tablet & desktop).
    #[default]
    Docked,
    /// Edge-to-edge full-screen search view (recommended for compact mobile viewports).
    FullScreen,
}

/// Properties for [`SearchView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchViewProps {
    /// Presentation style (`docked` or `fullScreen`).
    #[prop(default)]
    pub variant: Prop<SearchViewVariant>,
    /// Whether the modal search view is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Current query text.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Placeholder text.
    #[prop(default = SharedString::from("Search"))]
    pub placeholder: Prop<SharedString>,
    /// Optional trailing slot in the search header (e.g. voice search icon).
    pub trailing: Prop<Option<Slot>>,
    /// Accessible label for the search view.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Search suggestions or results displayed below the search header.
    pub children: Prop<Children>,
}

/// A Material 3 Search View overlay with a back button, active search input, and scrollable results.
#[component]
pub fn SearchView(props: SearchViewProps, cx: Scope<SearchEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let fade = animated_value(0.0);
            let panel_scale = fade.interpolate(&[0.0, 1.0], &[0.94, 1.0]);
            let panel_y = fade.interpolate(&[0.0, 1.0], &[-16.0, 0.0]);

            effect(move || {
                let open = props.open.get();
                if motion.reduced() {
                    fade.set(if open { 1.0 } else { 0.0 });
                    if !open {
                        untracked(|| mounted.set(false));
                    }
                } else if mounted.get() {
                    if open {
                        fade.spring(1.0, motion.spring(MotionToken::DefaultSpatial));
                    } else {
                        let exit = fade.spring(0.0, motion.spring(MotionToken::FastEffects));
                        spawn(async move {
                            if exit.await && !props.open.get_untracked() {
                                mounted.set(false);
                            }
                        });
                    }
                }
            });

            let dismiss = move || {
                if props.open.get_untracked() {
                    cx.emit(SearchEvent::Dismiss);
                }
            };

            let fg = || theme().adaptive(|c| c.on_surface);
            let is_full = move || props.variant.get() == SearchViewVariant::FullScreen;

            let panel = overlay()
                .inset_0()
                .items_center()
                .justify_start()
                .style_with(move |s| {
                    if is_full() {
                        s
                    } else {
                        s.pt_safe_area_plus(px(24.0))
                            .pb_safe_area_plus(px(24.0))
                            .pl_safe_area_plus(px(24.0))
                            .pr_safe_area_plus(px(24.0))
                    }
                })
                .pointer_events(PointerEvents::BoxNone)
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .overflow_hidden()
                        .bg(|| theme().adaptive(|c| c.surface_container_high))
                        .text_color(fg)
                        .style_with(move |s| {
                            if is_full() {
                                s.h_full()
                                    .pt_safe_area()
                                    .pl_safe_area()
                                    .pr_safe_area()
                                    .pb_safe_area()
                                    .rounded(px(0.0))
                            } else {
                                s.max_w(px(640.0))
                                    .max_h(px(520.0))
                                    .border_curve(design(|d| d.shapes.border_curve()))
                                    .rounded(px(design(|d| {
                                        d.shapes.corner(ShapeToken::ExtraLarge)
                                    })))
                            }
                        })
                        .state_inline_style(move || {
                            if is_full() {
                                Elevation::Level0.surface_style()
                            } else {
                                Elevation::Level3.surface_style()
                            }
                        })
                        .bind_opacity(&fade)
                        .bind_translate_y(&panel_y)
                        .bind_transform(TransformKind::Scale, &panel_scale)
                        .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .h(move || px(if is_full() { 72.0 } else { 56.0 }))
                                .px(px(12.0))
                                .gap(px(8.0))
                                .border_b_1()
                                .border_color(|| theme().adaptive(|c| c.outline_variant))
                                .child(
                                    nsh_base::button()
                                        .accessibility_label("Back")
                                        .size(px(40.0))
                                        .rounded(px(20.0))
                                        .items_center()
                                        .justify_center()
                                        .text_color(fg)
                                        .app_class("transition-[colors,border-radius]")
                                        .style_with(MotionToken::FastSpatial.transition())
                                        .hover(|s| {
                                            s.bg(move || {
                                                state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)
                                            })
                                        })
                                        .active(|s| {
                                            s.rounded(px(12.0)).bg(move || {
                                                state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10)
                                            })
                                        })
                                        .focus_visible(|s| {
                                            s.outline(px(3.0))
                                                .outline_offset(px(2.0))
                                                .outline_color(|| theme().adaptive(|c| c.secondary))
                                        })
                                        .on_press(dismiss)
                                        .child(
                                            icon::draw(icon::outlined::ARROW_BACK).size(px(24.0)),
                                        ),
                                )
                                .child(
                                    nsh_base::input()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .auto_focus(true)
                                        .return_key_type(ReturnKeyType::Search)
                                        .value(move || props.value.get().to_string())
                                        .placeholder(move || props.placeholder.get().to_string())
                                        .placeholder_color(|| {
                                            let p = theme();
                                            Hsla::from(if dark() {
                                                p.dark.on_surface_variant
                                            } else {
                                                p.light.on_surface_variant
                                            })
                                        })
                                        .caret_color(|| {
                                            let p = theme();
                                            Hsla::from(if dark() {
                                                p.dark.primary
                                            } else {
                                                p.light.primary
                                            })
                                        })
                                        .text_color(fg)
                                        .state_inline_style(|| {
                                            design(|d| {
                                                d.text_style(TypographyToken::BodyLarge).style()
                                            })
                                        })
                                        .on_change(move |text: &str| {
                                            cx.emit(SearchEvent::Change(text.to_owned()))
                                        })
                                        .on_submit(move |text: &str| {
                                            cx.emit(SearchEvent::Submit(text.to_owned()))
                                        }),
                                )
                                .child(dynamic(move || {
                                    if props.value.get().is_empty() {
                                        return None;
                                    }
                                    Some(
                                        nsh_base::button()
                                            .accessibility_label("Clear")
                                            .size(px(40.0))
                                            .rounded(px(20.0))
                                            .items_center()
                                            .justify_center()
                                            .text_color(fg)
                                            .app_class(
                                                "transition-[colors,border-radius,opacity]",
                                            )
                                            .style_with(MotionToken::FastSpatial.transition())
                                            .hover(|s| {
                                                s.bg(move || {
                                                    state_layer(
                                                        AdaptiveColor::TRANSPARENT,
                                                        fg(),
                                                        0.08,
                                                    )
                                                })
                                            })
                                            .active(|s| {
                                                s.rounded(px(12.0)).bg(move || {
                                                    state_layer(
                                                        AdaptiveColor::TRANSPARENT,
                                                        fg(),
                                                        0.10,
                                                    )
                                                })
                                            })
                                            .focus_visible(|s| {
                                                s.outline(px(3.0))
                                                    .outline_offset(px(2.0))
                                                    .outline_color(|| {
                                                        theme().adaptive(|c| c.secondary)
                                                    })
                                            })
                                            .on_press(move || {
                                                cx.emit(SearchEvent::Change(String::new()));
                                                cx.emit(SearchEvent::Clear);
                                            })
                                            .child(
                                                icon::draw(icon::outlined::CLOSE).size(px(24.0)),
                                            ),
                                    )
                                }))
                                .child(props.trailing.place(|slot| {
                                    slot.flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                                })),
                        )
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .child(view().flex_col().p(px(8.0)).child(props.children)),
                        ),
                );

            let backdrop = overlay()
                .inset_0()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                .bind_opacity(&fade)
                .on_press(dismiss);

            nsh_base::dialog()
                .label(move || {
                    props
                        .accessibility_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Search"))
                })
                .status_bar_translucent(true)
                .animation(nsh_core::ModalAnimation::None)
                .close_on_escape(false)
                .close_on_swipe(false)
                .close_on_backdrop_press(false)
                .auto_focus(true)
                .on_cancel(dismiss)
                .child(backdrop)
                .child(panel)
        },
    )
}
