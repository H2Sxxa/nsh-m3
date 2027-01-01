use crate::components::button::ButtonEvent;
use crate::interaction::state_layer;
use crate::theme::{MotionToken, TypographyToken, design, theme};
use nsh_core::{geometry::Axis, prelude::*};

/// Visual hierarchy of Material 3 [`Tabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TabsVariant {
    /// Primary tabs with stacked icon + label and rounded active indicator bar.
    #[default]
    Primary,
    /// Secondary tabs with inline icon + label and full-width bottom indicator bar.
    Secondary,
}

#[derive(Clone, Copy)]
struct TabsContext {
    variant: Prop<TabsVariant>,
    scrollable: Prop<bool>,
}

/// Properties for [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// `primary` or `secondary` tab styling.
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    /// Allow horizontal scrolling with content-sized tabs instead of fixed equal widths.
    #[prop(default)]
    pub scrollable: Prop<bool>,
    /// Accessible label for the tab list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`Tab`] items.
    pub children: Prop<Children>,
}

/// Material 3 Primary or Secondary Tabs with native spring-sliding indicator built on `nsh_base::Tabs`.
#[component]
pub fn Tabs(props: TabsProps) -> impl IntoElement {
    provide_context(TabsContext {
        variant: props.variant,
        scrollable: props.scrollable,
    });

    let tabs_el = nsh_base::tabs()
        .orientation(Some(Axis::Horizontal))
        .accessibility_label(props.accessibility_label)
        .flex_row()
        .style_when(move || !props.scrollable.get(), |s| s.w_full())
        .bg(|| theme().adaptive(|c| c.surface))
        .border_b_1()
        .border_color(|| theme().adaptive(|c| c.outline_variant))
        .indicator_style(move |s| {
            let is_primary = props.variant.get() == TabsVariant::Primary;
            let s = s
                .bottom_0()
                .h(px(if is_primary { 3.0 } else { 2.0 }))
                .bg(theme().adaptive(|c| c.primary));
            if is_primary {
                s.mx(px(16.0)).rounded_t(px(3.0))
            } else {
                s
            }
        })
        .child(props.children);

    if props.scrollable.get_untracked() {
        scroll()
            .horizontal()
            .w_full()
            .bg(|| theme().adaptive(|c| c.surface))
            .child(tabs_el)
            .into_element()
    } else {
        tabs_el.into_element()
    }
}

/// Properties for [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Visible tab label (may be omitted for icon-only Primary tabs).
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional icon slot.
    pub icon: Prop<Option<Slot>>,
    /// Optional numeric badge count.
    pub badge_count: Prop<Option<u32>>,
    /// Show a small 6dp dot badge when `badgeCount` is not set.
    #[prop(default)]
    pub badge_dot: Prop<bool>,
    /// Whether this tab is currently active.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disable interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// An individual tab inside [`Tabs`].
#[component]
pub fn Tab(props: TabProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let ctx = use_context::<TabsContext>();
    let is_primary = move || {
        ctx.map(|c| c.variant.get() == TabsVariant::Primary)
            .unwrap_or(true)
    };
    let is_scrollable = move || ctx.map(|c| c.scrollable.get()).unwrap_or(false);
    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            if is_primary() {
                theme().adaptive(|c| c.primary)
            } else {
                theme().adaptive(|c| c.on_surface)
            }
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    let badge_el = dynamic(move || {
        if let Some(count) = props.badge_count.get() {
            let text_val = if count > 999 {
                SharedString::from("999+")
            } else {
                SharedString::from(count.to_string())
            };
            Some(
                view()
                    .h(px(16.0))
                    .min_w(px(16.0))
                    .px(px(4.0))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .bg(|| theme().adaptive(|c| c.error))
                    .text_color(|| theme().adaptive(|c| c.on_error))
                    .child(text(text_val).state_inline_style(|| {
                        design(|d| d.text_style(TypographyToken::LabelSmall).style())
                    })),
            )
        } else if props.badge_dot.get() {
            Some(
                view()
                    .size(px(6.0))
                    .rounded_full()
                    .bg(|| theme().adaptive(|c| c.error)),
            )
        } else {
            None
        }
    });

    nsh_base::tab()
        .selected(props.selected)
        .disabled(props.disabled)
        .accessibility_label(move || {
            let l = props.label.get();
            (!l.is_empty()).then_some(l)
        })
        .style_with(move |s| {
            let s = if is_scrollable() {
                s.flex_shrink_0()
            } else {
                s.flex_1()
            };
            if is_primary() {
                s.flex_col().gap(px(4.0))
            } else {
                s.flex_row().gap(px(8.0))
            }
        })
        .items_center()
        .justify_center()
        .px(px(16.0))
        .py(px(10.0))
        .min_h(px(48.0))
        .text_color(fg)
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .hover(|s| {
            s.bg(move || {
                if props.disabled.get() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)
                }
            })
        })
        .active(|s| {
            s.bg(move || {
                if props.disabled.get() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.10)
                }
            })
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .focus_visible(|s| {
            s.outline(px(3.0))
                .outline_offset(px(-3.0))
                .outline_color(|| theme().adaptive(|c| c.secondary))
        })
        .child(
            // Wrap icon slot in a plain view so NSH does not forward it to nsh_base::Tab.
            view()
                .items_center()
                .justify_center()
                .style_with(move |s| {
                    if is_primary() {
                        s.flex_col().gap(px(4.0))
                    } else {
                        s.flex_row().gap(px(8.0))
                    }
                })
                .child(props.icon.place(|slot| {
                    slot.size(px(24.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(dynamic(move || {
                            let label = props.label.get();
                            if label.is_empty() {
                                return None;
                            }
                            Some(text(label).number_of_lines(1).state_inline_style(move || {
                                let selected = props.selected.get();
                                design(|d| {
                                    if selected {
                                        d.selected_text_style(TypographyToken::TitleSmall)
                                    } else {
                                        d.text_style(TypographyToken::TitleSmall)
                                    }
                                    .style()
                                })
                            }))
                        }))
                        .child(badge_el),
                ),
        )
}
