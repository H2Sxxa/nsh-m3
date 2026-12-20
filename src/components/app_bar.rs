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
    /// Two-row 112dp top app bar with HeadlineSmall title (collapses to 64dp when `collapsed`).
    Medium,
    /// Two-row 152dp top app bar with HeadlineMedium title (collapses to 64dp when `collapsed`).
    Large,
}

/// Content of a Material 3 top app bar.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AppBarProps {
    /// Layout variant (`small`, `centerAligned`, `medium`, `large`).
    #[prop(default)]
    pub variant: Prop<AppBarVariant>,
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
    let defaults = || design(|d| d.components.app_bar.unwrap_or_default());
    let bar_ref = element_ref();
    let initialized = std::cell::Cell::new(false);
    effect(move || {
        let _ = props.collapsed.get();
        if initialized.get() && !reduce_motion() {
            bar_ref.animate_layout(LayoutTransition::spring(MotionToken::DefaultSpatial.spring()));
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

    let inline_title = dynamic(move || {
        if is_expanded() {
            return None;
        }
        let centered = props.variant.get() == AppBarVariant::CenterAligned;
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
                            design(|d| d.typography.resolve(TypographyToken::TitleLarge).style())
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
                                    d.typography.resolve(TypographyToken::LabelMedium).style()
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
        let token = match props.variant.get() {
            AppBarVariant::Large => TypographyToken::HeadlineMedium,
            _ => TypographyToken::HeadlineSmall,
        };
        Some(
            view()
                .flex_col()
                .px(px(16.0))
                .pb(px(16.0))
                .pt(move || {
                    px(if props.variant.get() == AppBarVariant::Large {
                        28.0
                    } else {
                        12.0
                    })
                })
                .gap(px(4.0))
                .child(text(props.title).state_inline_style(move || {
                    design(|d| d.typography.resolve(token).style())
                }))
                .child(dynamic(move || {
                    let sub = props.subtitle.get()?;
                    Some(
                        text(sub)
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.typography.resolve(TypographyToken::BodyMedium).style()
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
        .transition_all()
        .ease_spring(MotionToken::DefaultSpatial.spring())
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
