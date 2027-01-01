use crate::components::search::SearchEvent;
use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{ColorRole, MotionToken, TypographyToken, design, theme};
use nsh_core::{element::LayoutTransition, prelude::*};

/// Layout variant of a Material 3 top app bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AppBarVariant {
    /// Standard 64dp top app bar with leading-aligned title.
    #[default]
    Small,
    /// 64dp top app bar with centered title.
    CenterAligned,
    /// M3 Expressive Medium Flexible two-row app bar (collapses to 64dp when `collapsed`).
    Medium,
    /// M3 Expressive Large Flexible two-row app bar (collapses to 64dp when `collapsed`).
    Large,
}

/// Content of a Material 3 top app bar.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppBarProps {
    /// Layout variant (`small`, `centerAligned`, `medium`, `large`).
    #[prop(default)]
    pub variant: Prop<AppBarVariant>,
    /// Center-align title and subtitle (also active for `centerAligned` variant; applies to M3E Flexible `medium`/`large` too).
    #[prop(default)]
    pub centered: Prop<bool>,
    /// Background role, `surfaceContainerLow` by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Foreground role for the title and inherited text.
    pub content_color: Prop<Option<ColorRole>>,
    /// Current page title.
    pub title: Prop<SharedString>,
    /// Optional M3 Expressive subtitle displayed below the title.
    pub subtitle: Prop<Option<SharedString>>,
    /// Collapse `medium` or `large` variants down to `small` height on scroll.
    #[prop(default)]
    pub collapsed: Prop<bool>,
    /// Leading control, such as an icon button that opens a drawer.
    pub navigation: Prop<Option<Slot>>,
    /// Trailing actions.
    pub children: Prop<Children>,
}

/// A Material 3 top app bar supporting Small, Center-Aligned, Medium, and Large variants with optional subtitle and scroll collapse.
#[component]
pub fn AppBar(props: AppBarProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let defaults = || design(|d| d.components.app_bar.unwrap_or_default());
    let bar_ref = element_ref();
    let initialized = std::cell::Cell::new(false);
    effect(move || {
        let _ = props.collapsed.get();
        if initialized.get() && !motion.reduced() {
            bar_ref.animate_layout(LayoutTransition::spring(
                motion.spring(MotionToken::DefaultSpatial),
            ));
        } else {
            initialized.set(true);
        }
    });
    let is_expanded = move || {
        matches!(
            props.variant.get(),
            AppBarVariant::Medium | AppBarVariant::Large
        ) && !props.collapsed.get()
    };

    let bg = move || {
        props
            .container_color
            .get()
            .or(defaults().container_color)
            .unwrap_or(if props.collapsed.get() {
                ColorRole::SurfaceContainer
            } else {
                ColorRole::SurfaceContainerLow
            })
            .resolve()
    };
    let fg = move || {
        props
            .content_color
            .get()
            .or(defaults().content_color)
            .unwrap_or(ColorRole::OnSurface)
            .resolve()
    };

    let is_centered = move || {
        props.centered.get() || props.variant.get() == AppBarVariant::CenterAligned
    };

    let inline_title = dynamic(move || {
        if is_expanded() {
            return None;
        }
        let centered = is_centered();
        Some(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .style_when(move || centered, |s| s.items_center())
                .child(
                    text(props.title)
                        .number_of_lines(1)
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::TitleLarge).style())
                        }),
                )
                .child(dynamic(move || {
                    let sub = props.subtitle.get()?;
                    Some(
                        text(sub)
                            .number_of_lines(1)
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::LabelMedium).style()
                                })
                            }),
                    )
                })),
        )
    });

    let expanded_title = dynamic(move || {
        if !is_expanded() {
            return None;
        }
        let centered = is_centered();
        let token = match props.variant.get() {
            AppBarVariant::Large => TypographyToken::HeadlineLarge,
            _ => TypographyToken::HeadlineMedium,
        };
        Some(
            view()
                .flex_col()
                .px(px(16.0))
                .pb(px(12.0))
                .pt(move || {
                    px(if props.variant.get() == AppBarVariant::Large {
                        20.0
                    } else {
                        8.0
                    })
                })
                .gap(px(4.0))
                .style_when(move || centered, |s| s.items_center())
                .child(
                    text(props.title)
                        .style_when(move || centered, |s| s.text_center())
                        .state_inline_style(move || {
                            design(|d| d.text_style(token).style())
                        }),
                )
                .child(dynamic(move || {
                    let sub = props.subtitle.get()?;
                    Some(
                        text(sub)
                            .style_when(move || centered, |s| s.text_center())
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::BodyMedium).style()
                                })
                            }),
                    )
                })),
        )
    });

    view()
        .element_ref(&bar_ref)
        .flex_col()
        .flex_shrink_0()
        .w_full()
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(bg)
        .text_color(fg)
        .child(
            view()
                .flex_row()
                .items_center()
                .min_h(px(64.0))
                .px(px(12.0))
                .gap(px(12.0))
                .child(props.navigation.place(|slot| slot.flex_shrink_0()))
                .child(inline_title)
                .child(dynamic(move || {
                    is_expanded().then(|| view().flex_1())
                }))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .flex_shrink_0()
                        .child(props.children),
                ),
        )
        .child(expanded_title)
}

/// Properties for [`SearchAppBar`], an M3 Expressive top app bar with an embedded pill search field.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchAppBarProps {
    /// Current query text.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Placeholder hint text (`"Search"` by default).
    #[prop(default = SharedString::from("Search"))]
    pub placeholder: Prop<SharedString>,
    /// Background role for the app bar container (`surfaceContainerLow` by default).
    pub container_color: Prop<Option<ColorRole>>,
    /// Leading control outside the search pill (e.g. menu or back icon button).
    pub navigation: Prop<Option<Slot>>,
    /// Optional leading slot inside the search pill (defaults to a Material search icon).
    pub search_leading: Prop<Option<Slot>>,
    /// Optional trailing slot inside the search pill (e.g. voice search icon).
    pub search_trailing: Prop<Option<Slot>>,
    /// Show a clear button inside the search pill when `value` is non-empty (`true` by default).
    #[prop(default = true)]
    pub clearable: Prop<bool>,
    /// Disable editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing actions outside the search pill (e.g. avatar or overflow menu).
    pub children: Prop<Children>,
}

/// An M3 Expressive Search App Bar supporting icons both inside and outside the pill search field.
#[component]
pub fn SearchAppBar(props: SearchAppBarProps, cx: Scope<SearchEvent>) -> impl IntoElement {
    let bg = move || {
        props
            .container_color
            .get()
            .unwrap_or(ColorRole::SurfaceContainerLow)
            .resolve()
    };

    let clear_btn = dynamic(move || {
        if !props.clearable.get() || props.value.get().is_empty() {
            return None;
        }
        let fg = || theme().adaptive(|c| c.on_surface_variant);
        Some(
            nsh_base::button()
                .accessibility_label("Clear search")
                .size(px(32.0))
                .rounded(px(16.0))
                .items_center()
                .justify_center()
                .text_color(fg)
                .app_class("transition-[colors,border-radius,opacity]")
                .style_with(MotionToken::FastSpatial.transition())
                .hover(|s| s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)))
                .active(|s| {
                    s.rounded(px(8.0))
                        .bg(move || state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10))
                })
                .on_press(move || {
                    cx.emit(SearchEvent::Change(String::new()));
                    cx.emit(SearchEvent::Clear);
                })
                .child(icon::draw(icon::outlined::CLOSE).size(px(20.0))),
        )
    });

    view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .w_full()
        .min_h(px(64.0))
        .px(px(12.0))
        .py(px(8.0))
        .gap(px(8.0))
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(bg)
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .child(props.navigation.place(|slot| slot.flex_shrink_0()))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .h(px(48.0))
                .px(px(16.0))
                .gap(px(10.0))
                .flex_row()
                .items_center()
                .rounded_full()
                .bg(|| theme().adaptive(|c| c.surface_container_high))
                .text_color(|| theme().adaptive(|c| c.on_surface))
                .transition_colors()
                .style_with(MotionToken::FastEffects.transition())
                .child(dynamic(move || {
                    if props.search_leading.get().is_some() {
                        None
                    } else {
                        Some(
                            view()
                                .size(px(22.0))
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                                .child(icon::draw(icon::outlined::SEARCH).size(px(20.0))),
                        )
                    }
                }))
                .child(props.search_leading.place(|slot| {
                    slot.size(px(22.0))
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
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::BodyLarge).style())
                        })
                        .on_change(move |text: &str| cx.emit(SearchEvent::Change(text.to_owned())))
                        .on_submit(move |text: &str| cx.emit(SearchEvent::Submit(text.to_owned()))),
                )
                .child(clear_btn)
                .child(props.search_trailing.place(|slot| {
                    slot.flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                })),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .flex_shrink_0()
                .child(props.children),
        )
}
