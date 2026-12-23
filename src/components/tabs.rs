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
struct TabsVariantContext(Prop<TabsVariant>);

/// Properties for [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// `primary` or `secondary` tab styling.
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    /// Accessible label for the tab list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`Tab`] items.
    pub children: Prop<Children>,
}

/// Material 3 Primary or Secondary Tabs with native spring-sliding indicator built on `nsh_base::Tabs`.
#[component]
pub fn Tabs(props: TabsProps) -> impl IntoElement {
    provide_context(TabsVariantContext(props.variant));

    nsh_base::tabs()
        .orientation(Some(Axis::Horizontal))
        .accessibility_label(props.accessibility_label)
        .flex_row()
        .w_full()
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
        .child(props.children)
}

/// Properties for [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Visible tab label.
    pub label: Prop<SharedString>,
    /// Optional icon slot.
    pub icon: Prop<Option<Slot>>,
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
    let variant_ctx = use_context::<TabsVariantContext>();
    let is_primary = move || {
        variant_ctx
            .map(|c| c.0.get() == TabsVariant::Primary)
            .unwrap_or(true)
    };
    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else if props.selected.get() {
            theme().adaptive(|c| c.primary)
        } else {
            theme().adaptive(|c| c.on_surface_variant)
        }
    };

    nsh_base::tab()
        .selected(props.selected)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .flex_1()
        .items_center()
        .justify_center()
        .px(px(16.0))
        .py(px(10.0))
        .min_h(px(48.0))
        .text_color(fg)
        .transition_colors()
        .ease_spring(MotionToken::FastEffects.spring())
        .hover(|s| s.bg(move || state_layer(AdaptiveColor::TRANSPARENT, fg(), 0.08)))
        .style_with(move |s| {
            if is_primary() {
                s.flex_col().gap(px(4.0))
            } else {
                s.flex_row().gap(px(8.0))
            }
        })
        .on_press(move || cx.emit(ButtonEvent::Press))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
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
                    slot.size(px(20.0))
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                }))
                .child(text(props.label).number_of_lines(1).state_inline_style(move || {
                    let selected = props.selected.get();
                    design(|d| {
                        if selected {
                            d.selected_text_style(TypographyToken::TitleSmall)
                        } else {
                            d.text_style(TypographyToken::TitleSmall)
                        }
                        .style()
                    })
                })),
        )
}
