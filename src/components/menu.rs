use nsh_base::{MenuPresentation, OpenChangeReason};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::interaction::state_layer;
use crate::theme::{ColorRole, Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};

/// Color style of an M3 Expressive [`Menu`] or [`ContextMenu`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MenuColor {
    /// Neutral surface container with standard emphasis.
    #[default]
    Standard,
    /// High-emphasis M3 Expressive tertiary container colorway.
    Vibrant,
}

#[derive(Clone, Copy)]
struct MenuContext {
    color: Prop<MenuColor>,
    grouped: Prop<bool>,
}

/// Properties for [`Menu`], an M3 Expressive anchored popup menu (or mobile bottom sheet).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// Controlled open state. Omit to let the menu manage its own state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Presentation mode: `"popover"` (default, matching Material 3 anchored menus on all platforms), `"auto"`, or `"sheet"`.
    #[prop(default = MenuPresentation::Popover)]
    pub presentation: Prop<MenuPresentation>,
    /// Preferred side of the trigger for popover presentation. Defaults to `"bottom"`.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge. Defaults to `"start"`.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Distance between trigger and popup in logical pixels. Defaults to 4.
    pub offset: Prop<Option<f32>>,
    /// Close when pressing outside the popup. Defaults to true.
    #[prop(default = true)]
    pub close_on_press_outside: Prop<bool>,
    /// Color style (`standard` or M3 Expressive `vibrant`).
    #[prop(default)]
    pub color: Prop<MenuColor>,
    /// Render children as M3 Expressive gap-separated [`MenuGroup`] cards instead of one combined surface.
    #[prop(default)]
    pub grouped: Prop<bool>,
    /// Container surface role override. Defaults to `surfaceContainer` (`tertiaryContainer` when `vibrant`).
    pub container_color: Prop<Option<ColorRole>>,
    /// Container corner role. Defaults to `large` (16px).
    pub shape: Prop<Option<ShapeToken>>,
    /// Element that toggles the menu when pressed.
    pub trigger: Prop<Option<Slot>>,
    /// Menu items (`MenuItem`, `MenuDivider`, `MenuGroup`, `Submenu`), instantiated when opened.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Menu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    /// Open state changed or requested a change, with the reason.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// The menu finished opening.
    Open,
    /// The menu finished closing.
    Close,
    /// The user dismissed the menu without selecting an item.
    Cancel,
}

/// Properties for [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// Primary label text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional leading icon slot.
    pub leading_icon: Prop<Option<Slot>>,
    /// Optional trailing icon slot.
    pub trailing_icon: Prop<Option<Slot>>,
    /// Optional trailing text such as a keyboard shortcut.
    pub trailing_text: Prop<Option<SharedString>>,
    /// Disable interaction and dim the item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Style the item with the Material error role for destructive actions.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Optional checked state for checkable or radio menu items.
    pub checked: Prop<Option<bool>>,
    /// Optional accessibility role override (`"menuitemcheckbox"`, `"menuitemradio"`).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Close the enclosing menu when selected. Defaults to true.
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
    /// Accessible name override when the label alone is not descriptive enough.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// The item was activated.
    Select,
}

/// Properties for [`Submenu`], a cascading submenu inside a [`Menu`] or [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SubmenuProps {
    /// Label of the trigger row.
    pub label: Prop<SharedString>,
    /// Optional leading icon slot on the trigger row.
    pub leading_icon: Prop<Option<Slot>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Disable opening this submenu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Nested menu items.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Submenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubmenuEvent {
    /// Submenu open state changed.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// A Material 3 cascading submenu inside a [`Menu`] or [`ContextMenu`].
#[component]
pub fn Submenu(props: SubmenuProps, cx: Scope<SubmenuEvent>) -> impl IntoElement {
    let fg = move || {
        if props.disabled.get() {
            theme().adaptive(|c| c.on_surface).opacity(0.38)
        } else {
            theme().adaptive(|c| c.on_surface)
        }
    };
    let trigger = view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .min_h(px(40.0))
        .px(px(12.0))
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::Medium))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .text_color(fg)
        .child(props.leading_icon.place(|slot| {
            slot.size(px(20.0))
                .items_center()
                .justify_center()
                .flex_shrink_0()
        }))
        .child(
            text(props.label)
                .flex_1()
                .min_w(px(0.0))
                .state_inline_style(|| {
                    design(|d| d.text_style(TypographyToken::LabelLarge).style())
                }),
        )
        .child(
            crate::icon::draw(crate::icon::outlined::ARROW_RIGHT)
                .size(px(18.0))
                .flex_shrink_0(),
        );

    nsh_base::submenu()
        .open(props.open)
        .disabled(props.disabled)
        .offset(px(4.0))
        .on_open_change(move |ev: &nsh_base::SubmenuEvent| {
            let nsh_base::SubmenuEvent::OpenChange(open, reason) = ev;
            cx.emit(SubmenuEvent::OpenChange(*open, *reason));
        })
        .trigger(trigger)
        .child(view().flex_col().w_full().gap(px(2.0)).child(props.children))
}

/// Properties for [`ContextMenu`], a right-click / long-press Material 3 menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Disable opening the context menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Presentation mode (`popover` by default, `auto`, or `sheet`).
    #[prop(default = MenuPresentation::Popover)]
    pub presentation: Prop<MenuPresentation>,
    /// Color style (`standard` or M3 Expressive `vibrant`).
    #[prop(default)]
    pub color: Prop<MenuColor>,
    /// Render children as M3 Expressive gap-separated [`MenuGroup`] cards.
    #[prop(default)]
    pub grouped: Prop<bool>,
    /// Container surface role override. Defaults to `surfaceContainer` (`tertiaryContainer` when `vibrant`).
    pub container_color: Prop<Option<ColorRole>>,
    /// Container corner role. Defaults to `large`.
    pub shape: Prop<Option<ShapeToken>>,
    /// Target region that opens the context menu on secondary click or long press.
    pub trigger: Prop<Option<Slot>>,
    /// Menu items (`MenuItem`, `MenuDivider`, `MenuGroup`, `Submenu`).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// A Material 3 right-click / long-press context menu built on `nsh_base::ContextMenu`.
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    provide_context(MenuContext {
        color: props.color,
        grouped: props.grouped,
    });
    let container_color = props.container_color;
    let shape = props.shape;
    let color = props.color;
    let grouped = props.grouped;
    nsh_base::context_menu()
        .open(props.open)
        .disabled(props.disabled)
        .presentation(props.presentation)
        .offset(px(4.0))
        .margin(px(8.0))
        .popup_style(move |s| {
            apply_menu_surface_style(s, color.get(), grouped.get(), container_color.get(), shape.get())
        })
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
        .backdrop_style(|s| s.bg(|| theme().adaptive(|c| c.scrim).opacity(0.32)))
        .grabber(true)
        .grabber_style(|s| {
            s.w(px(32.0))
                .h(px(4.0))
                .my(px(10.0))
                .self_center()
                .rounded_full()
                .bg(|| theme().adaptive(|c| c.on_surface_variant).opacity(0.4))
        })
        .on_open_change(move |ev: &nsh_base::ContextMenuEvents| {
            if let nsh_base::ContextMenuEvents::OpenChange(open, reason) = ev {
                cx.emit(MenuEvent::OpenChange(*open, *reason));
            }
        })
        .on_open(move || cx.emit(MenuEvent::Open))
        .on_close(move || cx.emit(MenuEvent::Close))
        .on_cancel(move || cx.emit(MenuEvent::Cancel))
        .trigger(props.trigger.place(|slot| slot))
        .child(
            view()
                .flex_col()
                .w_full()
                .style_with(move |s| {
                    if grouped.get() {
                        s.gap(px(4.0)).px(px(10.0)).pt(px(6.0)).pb(px(12.0))
                    } else {
                        s.gap(px(2.0))
                    }
                })
                .child(props.children),
        )
}

/// Properties for [`MenuDivider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MenuDividerProps {}

/// Properties for [`MenuGroup`], an M3 Expressive rounded card section inside a grouped [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuGroupProps {
    /// Optional container corner role override. Defaults to `large` (16px).
    pub shape: Prop<Option<ShapeToken>>,
    /// [`MenuItem`] or [`Submenu`] children in this group.
    pub children: Prop<Children>,
}

fn menu_surface_roles(color: MenuColor, container: Option<ColorRole>) -> (AdaptiveColor, AdaptiveColor) {
    let palette = theme();
    let bg = container
        .unwrap_or(match color {
            MenuColor::Standard => ColorRole::SurfaceContainer,
            MenuColor::Vibrant => ColorRole::TertiaryContainer,
        })
        .resolve();
    let fg = match color {
        MenuColor::Standard => palette.adaptive(|c| c.on_surface),
        MenuColor::Vibrant => palette.adaptive(|c| c.on_tertiary_container),
    };
    (bg, fg)
}

fn apply_menu_surface_style(
    style: StyleRefinement,
    color: MenuColor,
    grouped: bool,
    container: Option<ColorRole>,
    shape: Option<ShapeToken>,
) -> StyleRefinement {
    if grouped {
        return style
            .min_w(px(160.0))
            .max_w(px(300.0))
            .flex_col()
            .bg(AdaptiveColor::TRANSPARENT)
            .transition_all()
            .style_with(MotionToken::FastSpatial.transition());
    }
    let radius = design(|d| d.shapes.corner(shape.unwrap_or(ShapeToken::Large)));
    let (bg, fg) = menu_surface_roles(color, container);
    let palette = theme();
    let shadow = if dark() {
        palette.dark.shadow
    } else {
        palette.light.shadow
    };
    Elevation::Level2.apply_shadow(
        style
            .min_w(px(140.0))
            .max_w(px(280.0))
            .px(px(4.0))
            .py(px(6.0))
            .flex_col()
            .rounded(px(radius))
            .border_curve(design(|d| d.shapes.border_curve()))
            .bg(bg)
            .text_color(fg)
            .transition_all()
            .style_with(MotionToken::FastSpatial.transition()),
        shadow,
    )
}

/// An M3 Expressive popup menu built on `nsh_base::Menu` for native positioning,
/// keyboard navigation, typeahead, and accessibility.
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    provide_context(MenuContext {
        color: props.color,
        grouped: props.grouped,
    });
    let container_color = props.container_color;
    let shape = props.shape;
    let color = props.color;
    let grouped = props.grouped;
    let offset = props.offset;
    let controlled = props.open;
    let internal_open = signal(props.default_open.get_untracked());
    let is_open = move || controlled.get().unwrap_or_else(|| internal_open.get());

    nsh_base::menu()
        .open(move || Some(is_open()))
        .presentation(props.presentation)
        .placement(props.placement)
        .align(props.align)
        .offset(move || px(offset.get().unwrap_or(4.0)))
        .margin(px(8.0))
        .close_on_press_outside(props.close_on_press_outside)
        .popup_style(move |s| {
            apply_menu_surface_style(s, color.get(), grouped.get(), container_color.get(), shape.get())
        })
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
        .backdrop_style(|s| s.bg(|| theme().adaptive(|c| c.scrim).opacity(0.32)))
        .grabber(true)
        .grabber_style(|s| {
            s.w(px(32.0))
                .h(px(4.0))
                .my(px(10.0))
                .self_center()
                .rounded_full()
                .bg(|| theme().adaptive(|c| c.on_surface_variant).opacity(0.4))
        })
        .trigger(view().child(props.trigger.place(move |trigger| {
            trigger
                .accessibility_state(move || nsh_core::AccessibilityState {
                    expanded: Some(is_open()),
                    has_popup: true,
                    ..nsh_core::AccessibilityState::default()
                })
                .on_press(move || {
                    let next = !controlled
                        .get_untracked()
                        .unwrap_or_else(|| internal_open.get_untracked());
                    if controlled.get_untracked().is_none() {
                        internal_open.set(next);
                    }
                    cx.emit(MenuEvent::OpenChange(next, OpenChangeReason::TriggerPress));
                })
        })))
        .on_open_change(move |event: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, reason) = event {
                if controlled.get_untracked().is_none() {
                    internal_open.set(*next);
                }
                cx.emit(MenuEvent::OpenChange(*next, *reason));
            }
        })
        .on_open(move || cx.emit(MenuEvent::Open))
        .on_close(move || cx.emit(MenuEvent::Close))
        .on_cancel(move || cx.emit(MenuEvent::Cancel))
        .child(
            view()
                .flex_col()
                .w_full()
                .style_with(move |s| {
                    if grouped.get() {
                        s.gap(px(4.0)).px(px(10.0)).pt(px(6.0)).pb(px(12.0))
                    } else {
                        s.gap(px(2.0))
                    }
                })
                .child(props.children),
        )
}

fn icon_slot(slot: Prop<Option<Slot>>) -> impl IntoElement {
    slot.place(|content| {
        content
            .size(px(20.0))
            .flex_shrink_0()
            .items_center()
            .justify_center()
    })
}

/// An M3 Expressive item inside [`Menu`].
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let menu_ctx = use_context::<MenuContext>();
    let is_vibrant = move || {
        menu_ctx
            .map(|c| c.color.get() == MenuColor::Vibrant)
            .unwrap_or(false)
    };
    let checked = props.checked;
    let destructive = props.destructive;
    let disabled = props.disabled;
    let is_checked = move || checked.get() == Some(true);

    let foreground = move || {
        let palette = theme();
        if destructive.get() {
            palette.adaptive(|c| c.error)
        } else if is_checked() {
            if is_vibrant() {
                palette.adaptive(|c| c.on_tertiary)
            } else {
                palette.adaptive(|c| c.on_secondary_container)
            }
        } else if is_vibrant() {
            palette.adaptive(|c| c.on_tertiary_container)
        } else {
            palette.adaptive(|c| c.on_surface)
        }
    };

    let base_bg = move || {
        if is_checked() {
            if is_vibrant() {
                theme().adaptive(|c| c.tertiary)
            } else {
                theme().adaptive(|c| c.secondary_container)
            }
        } else {
            AdaptiveColor::TRANSPARENT
        }
    };

    nsh_base::menu_item()
        .disabled(disabled)
        .destructive(destructive)
        .checked(checked)
        .role(props.role)
        .close_on_select(props.close_on_select)
        .accessibility_label(props.accessibility_label)
        .on_select(move || cx.emit(MenuItemEvent::Select))
        .w_full()
        .min_h(px(44.0))
        .px(px(12.0))
        .py(px(8.0))
        .gap(px(12.0))
        .flex_row()
        .items_center()
        .rounded(move || px(design(|d| d.shapes.corner(ShapeToken::Medium))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(base_bg)
        .text_color(foreground)
        .opacity(move || if disabled.get() { 0.38 } else { 1.0_f32 })
        .hover(move |s| s.bg(move || state_layer(base_bg(), foreground(), 0.08)))
        .active(move |s| s.bg(move || state_layer(base_bg(), foreground(), 0.12)))
        .focus_visible(|s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(|| theme().adaptive(|c| c.secondary))
        })
        .transition_colors()
        .style_with(MotionToken::FastEffects.transition())
        .child(
            // Keep slots inside a plain view so NSH does not try to forward them to nsh_base::MenuItem.
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(icon_slot(props.leading_icon))
                .child(
                    text(props.label)
                        .flex_1()
                        .state_inline_style(move || {
                            let token = if is_checked() {
                                TypographyToken::LabelLargeEmphasized
                            } else {
                                TypographyToken::LabelLarge
                            };
                            design(|d| d.text_style(token).style())
                        }),
                )
                .child(dynamic(move || {
                    let trailing = props.trailing_text.get()?;
                    Some(
                        text(trailing)
                            .flex_shrink_0()
                            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                            .state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::LabelMedium).style()
                                })
                            }),
                    )
                }))
                .child(icon_slot(props.trailing_icon)),
        )
}

/// A horizontal divider between groups of items in [`Menu`].
#[component]
pub fn MenuDivider(_props: MenuDividerProps) -> impl IntoElement {
    nsh_base::menu_separator()
        .w_full()
        .h(px(1.0))
        .my(px(4.0))
        .bg(|| theme().adaptive(|c| c.outline_variant))
}

/// An M3 Expressive gap-separated rounded group card inside a grouped [`Menu`] or [`ContextMenu`].
#[component]
pub fn MenuGroup(props: MenuGroupProps) -> impl IntoElement {
    let menu_ctx = use_context::<MenuContext>();
    let is_grouped = move || menu_ctx.map(|c| c.grouped.get()).unwrap_or(false);
    let menu_color = move || menu_ctx.map(|c| c.color.get()).unwrap_or_default();

    view()
        .role(AccessibilityRole::Group)
        .flex_col()
        .w_full()
        .gap(px(2.0))
        .style_with(move |s| {
            if !is_grouped() {
                return s;
            }
            let radius = design(|d| d.shapes.corner(props.shape.get().unwrap_or(ShapeToken::Large)));
            let (bg, fg) = menu_surface_roles(menu_color(), None);
            let palette = theme();
            let shadow = if dark() {
                palette.dark.shadow
            } else {
                palette.light.shadow
            };
            Elevation::Level2.apply_shadow(
                s.px(px(4.0))
                    .py(px(6.0))
                    .rounded(px(radius))
                    .border_curve(design(|d| d.shapes.border_curve()))
                    .bg(bg)
                    .text_color(fg),
                shadow,
            )
        })
        .child(props.children)
}
