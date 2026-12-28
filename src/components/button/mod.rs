mod tokens;

pub use tokens::{ButtonShape, ButtonSize};

use crate::components::button_group::{GroupSqueeze, use_button_group_squeeze};
use crate::interaction::{Ripple, state_layer};
use crate::theme::{ButtonDefaults, Elevation, MotionToken, design, theme};
use nsh_core::{TransformKind, prelude::*};
use tokens::Metrics;

/// Visual emphasis of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// Primary action.
    #[default]
    Filled,
    /// Surface with a shadow.
    Elevated,
    /// Secondary action on a tinted surface.
    Tonal,
    /// Action with a visible boundary.
    Outlined,
    /// Low-emphasis action.
    Text,
}

/// Properties shared by the Rust and TSX button.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ButtonProps {
    /// Visible text, or the accessible name when children replace the text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Content before the label.
    pub leading_icon: Prop<Option<Slot>>,
    /// Content after the label.
    pub trailing_icon: Prop<Option<Slot>>,
    /// Visual emphasis of the action.
    pub variant: Prop<Option<ButtonVariant>>,
    /// Size of the container and its content.
    pub size: Prop<Option<ButtonSize>>,
    /// Round or square resting shape.
    pub shape: Prop<Option<ButtonShape>>,
    /// Optional toggle selection state. When `Some`, activates M3E toggle button styling and shape morph.
    pub selected: Prop<Option<bool>>,
    /// Fixed radius unless a pressed radius is supplied.
    pub radius: Prop<Option<f32>>,
    /// Override the corner radius while pressed.
    pub pressed_radius: Prop<Option<f32>>,
    /// Animate a bounded ripple on press, enabled by default.
    pub ripple: Prop<Option<bool>>,
    /// Prevent activation while unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Show progress and suppress activation.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Custom content.
    pub children: Prop<Children>,
}

/// Width proportion of an M3 Expressive [`IconButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum IconButtonWidth {
    /// Square container (`1.0x` height).
    #[default]
    Default,
    /// Compact horizontal width (`0.8x` height).
    Narrow,
    /// Expanded horizontal width (`1.3x` height).
    Wide,
}

/// Properties of an icon-only action.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct IconButtonProps {
    /// Name announced by screen readers.
    pub accessibility_label: Prop<SharedString>,
    /// Visual emphasis of the action.
    pub variant: Prop<Option<ButtonVariant>>,
    /// Size of the container and its content.
    pub size: Prop<Option<ButtonSize>>,
    /// Round or square resting shape.
    pub shape: Prop<Option<ButtonShape>>,
    /// Narrow, default, or wide container width.
    #[prop(default)]
    pub width: Prop<IconButtonWidth>,
    /// Optional toggle selection state. When `Some`, activates M3E toggle icon button styling and shape morph.
    pub selected: Prop<Option<bool>>,
    /// Fixed radius unless a pressed radius is supplied.
    pub radius: Prop<Option<f32>>,
    /// Override the corner radius while pressed.
    pub pressed_radius: Prop<Option<f32>>,
    /// Animate a bounded ripple on press, enabled by default.
    pub ripple: Prop<Option<bool>>,
    /// Prevent activation while unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Show progress and suppress activation.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Custom content.
    pub children: Prop<Children>,
}

/// Events emitted by a button.
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ButtonEvent {
    /// The user activated the button.
    Press,
    /// A pointer press started, at its position in the root view.
    #[args(event)]
    PressDown(Point<Points>),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Button,
    Icon,
}

#[derive(Clone, PartialEq)]
struct Appearance {
    variant: ButtonVariant,
    metrics: Metrics,
    ripple: bool,
}

impl Appearance {
    fn resolve(kind: Kind, patch: ButtonDefaults) -> Self {
        design(|settings| {
            let mut options = match kind {
                Kind::Button => settings.components.button,
                Kind::Icon => settings.components.icon_button,
            }
            .unwrap_or_default();
            options.merge(patch);
            let variant = options.variant.unwrap_or(match kind {
                Kind::Button => ButtonVariant::Filled,
                Kind::Icon => ButtonVariant::Text,
            });
            let metrics = Metrics::resolve(options, kind, settings);
            Self {
                variant,
                metrics,
                ripple: options.ripple.unwrap_or(true),
            }
        })
    }
}

fn toggle_shape(
    base_shape: Option<ButtonShape>,
    selected: Option<bool>,
) -> Option<ButtonShape> {
    match selected {
        Some(true) => Some(match base_shape.unwrap_or(ButtonShape::Round) {
            ButtonShape::Round => ButtonShape::Square,
            ButtonShape::Square => ButtonShape::Round,
        }),
        _ => base_shape,
    }
}

fn surface_colors(
    kind: Kind,
    variant: ButtonVariant,
    selected: Option<bool>,
) -> (AdaptiveColor, AdaptiveColor) {
    use ButtonVariant::*;
    if let Some(is_selected) = selected {
        return match (kind, variant, is_selected) {
            (_, Filled, true) => (
                theme().adaptive(|c| c.primary),
                theme().adaptive(|c| c.on_primary),
            ),
            (Kind::Icon, Filled, false) => (
                theme().adaptive(|c| c.surface_container_highest),
                theme().adaptive(|c| c.primary),
            ),
            (Kind::Button, Filled, false) => (
                theme().adaptive(|c| c.surface_container),
                theme().adaptive(|c| c.on_surface_variant),
            ),
            (Kind::Icon, Tonal, true) => (
                theme().adaptive(|c| c.secondary_container),
                theme().adaptive(|c| c.on_secondary_container),
            ),
            (Kind::Icon, Tonal, false) => (
                theme().adaptive(|c| c.surface_container_highest),
                theme().adaptive(|c| c.on_surface_variant),
            ),
            (Kind::Button, Tonal, true) => (
                theme().adaptive(|c| c.secondary),
                theme().adaptive(|c| c.on_secondary),
            ),
            (Kind::Button, Tonal, false) => (
                theme().adaptive(|c| c.secondary_container),
                theme().adaptive(|c| c.on_secondary_container),
            ),
            (Kind::Button, Elevated, true) => (
                theme().adaptive(|c| c.primary),
                theme().adaptive(|c| c.on_primary),
            ),
            (Kind::Button, Elevated, false) => (
                theme().adaptive(|c| c.surface_container_low),
                theme().adaptive(|c| c.primary),
            ),
            (_, Outlined, true) => (
                theme().adaptive(|c| c.inverse_surface),
                theme().adaptive(|c| c.inverse_on_surface),
            ),
            (_, Outlined, false) => (
                AdaptiveColor::TRANSPARENT,
                theme().adaptive(|c| c.on_surface_variant),
            ),
            (Kind::Button, Text, true) => (
                theme().adaptive(|c| c.secondary_container),
                theme().adaptive(|c| c.on_secondary_container),
            ),
            (Kind::Button, Text, false) => (
                AdaptiveColor::TRANSPARENT,
                theme().adaptive(|c| c.primary),
            ),
            (Kind::Icon, Text | Elevated, true) => (
                AdaptiveColor::TRANSPARENT,
                theme().adaptive(|c| c.primary),
            ),
            (Kind::Icon, Text | Elevated, false) => (
                AdaptiveColor::TRANSPARENT,
                theme().adaptive(|c| c.on_surface_variant),
            ),
        };
    }

    let container = match variant {
        Filled => theme().adaptive(|c| c.primary),
        Elevated => theme().adaptive(|c| c.surface_container_low),
        Tonal => theme().adaptive(|c| c.secondary_container),
        Outlined | Text => AdaptiveColor::TRANSPARENT,
    };
    let content = match variant {
        Filled => theme().adaptive(|c| c.on_primary),
        Tonal => theme().adaptive(|c| c.on_secondary_container),
        Text if kind == Kind::Icon => theme().adaptive(|c| c.on_surface_variant),
        Elevated | Outlined | Text => theme().adaptive(|c| c.primary),
    };
    (container, content)
}

fn surface(
    kind: Kind,
    appearance: Memo<Appearance>,
    selected: Prop<Option<bool>>,
    disabled: Prop<bool>,
    loading: Prop<bool>,
    squeeze: Option<&GroupSqueeze>,
    cx: Scope<ButtonEvent>,
) -> nsh_base::ButtonElement {
    use ButtonVariant::*;
    let container = move || surface_colors(kind, appearance.get().variant, selected.get()).0;
    let content = move || surface_colors(kind, appearance.get().variant, selected.get()).1;
    let radius = move || px(appearance.get().metrics.radius);
    let height = move || px(appearance.get().metrics.height);

    let ripple = Ripple::new(move || appearance.get().ripple && !disabled.get() && !loading.get());
    let squeeze_press = squeeze.cloned();
    let mut button = nsh_base::button()
        .disabled(move || disabled.get() || loading.get())
        .selected(move || selected.get().unwrap_or(false))
        .busy(loading)
        .on_press(move || {
            if let Some(ref s) = squeeze_press {
                s.set_pressed(false);
            }
            cx.emit(ButtonEvent::Press);
        })
        .app_class("disabled:opacity-40 transition-[colors,border-radius,opacity,shadow]")
        .style_with(move |style| {
            let appearance = appearance.get();
            if appearance.variant == Outlined {
                let color = if selected.get() == Some(true) {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme().adaptive(|c| c.outline)
                };
                style
                    .border(px(appearance.metrics.outline))
                    .border_color(color)
            } else {
                style.border(px(0.0)).border_color(AdaptiveColor::TRANSPARENT)
            }
        })
        .focus_visible(|style| {
            style
                .outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(|| theme().adaptive(|c| c.primary))
        })
        .min_h(height)
        .flex_row()
        .items_center()
        .justify_center()
        .rounded(radius)
        .bg(container)
        .text_color(content)
        .state_inline_style(move || {
            if appearance.get().variant == Elevated {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .ease_spring(MotionToken::DefaultEffects.spring())
        .hover(|style| style.bg(move || state_layer(container(), content(), 0.08)))
        .focus_visible(|style| style.bg(move || state_layer(container(), content(), 0.10)))
        .active(|style| {
            style
                .rounded(move || px(appearance.get().metrics.pressed))
                .bg(move || {
                    if ripple.enabled() {
                        container()
                    } else {
                        state_layer(container(), content(), 0.10)
                    }
                })
        })
        .disabled_style(|style| style.bg(container).rounded(radius))
        .child(ripple.layer_rounded(content, move || {
            if ripple.pressed() {
                px(appearance.get().metrics.pressed)
            } else {
                radius()
            }
        }))
        .child(dynamic(move || {
            loading.get().then(|| {
                view()
                    .absolute()
                    .size(move || px(appearance.get().metrics.icon))
                    .rounded_full()
                    .border(px(2.0))
                    .border_color(content)
                    .border_t_color(AdaptiveColor::TRANSPARENT)
                    .style_when(|| !reduce_motion(), |s| s.animate_spin())
            })
        }));
    if let Some(s) = squeeze {
        let squeeze_layout = s.clone();
        let squeeze_down = s.clone();
        let squeeze_up = s.clone();
        button = button
            .on_layout(move |b: &Bounds<Points>| squeeze_layout.record_width(b.size.width.0))
            .bind_translate_x(&s.shift_x)
            .bind_transform(TransformKind::ScaleX, &s.scale_x)
            .on_press_down(move || {
                if !disabled.get_untracked() && !loading.get_untracked() {
                    squeeze_down.set_pressed(true);
                }
            })
            .on_press_up(move || squeeze_up.set_pressed(false));
    }

    let press_down = move |payload: &EventPayload| {
        if let EventPayload::Press(event) = payload
            && event.clicks > 0
        {
            cx.emit(ButtonEvent::PressDown(event.page_position));
        }
    };
    ripple
        .attach(button)
        .__listen(EventKind::PressDown, press_down.into_listener())
}

// Keep icon glyphs independent of the label's line height, weight and tracking.
fn icon_box<T: Styled>(element: T, appearance: Memo<Appearance>) -> T {
    let size = move || px(appearance.get().metrics.icon);
    element
        .size(size)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_center()
        .text_size(size)
        .line_height(size)
        .font_weight(FontWeight::NORMAL)
        .letter_spacing(px(0.0))
}

/// A Material action with a label or custom content and optional icons.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let squeeze = use_button_group_squeeze(move || props.disabled.get() || props.loading.get());
    let group_size = squeeze.as_ref().map(|s| s.group.size);
    let appearance = computed(move || {
        Appearance::resolve(
            Kind::Button,
            ButtonDefaults {
                variant: props.variant.get(),
                size: props.size.get().or_else(|| group_size.map(|s| s.get())),
                shape: toggle_shape(props.shape.get(), props.selected.get()),
                radius: props.radius.get(),
                pressed_radius: props.pressed_radius.get(),
                ripple: props.ripple.get(),
            },
        )
    });
    let mut content = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || px(appearance.get().metrics.spacing))
        .opacity(move || if props.loading.get() { 0.0 } else { 1.0_f32 })
        .state_inline_style(move || appearance.get().metrics.label.style())
        .child(
            props
                .leading_icon
                .place(move |slot| icon_box(slot, appearance)),
        )
        .child(dynamic(move || {
            props.children.get().is_empty().then(|| text(props.label))
        }))
        .children_each(props.children, |child, _| {
            if child.is_text() {
                text("").child(child).into_element()
            } else {
                child.into_element()
            }
        })
        .child(
            props
                .trailing_icon
                .place(move |slot| icon_box(slot, appearance)),
        );
    if let Some(ref s) = squeeze {
        content = content.bind_transform(TransformKind::ScaleX, &s.inv_scale_x);
    }

    surface(
        Kind::Button,
        appearance,
        props.selected,
        props.disabled,
        props.loading,
        squeeze.as_ref(),
        cx,
    )
        .accessibility_label(move || {
            let label = props.label.get();
            (!label.is_empty()).then_some(label)
        })
        .px(move || {
            let app = appearance.get();
            let inset = if app.variant == ButtonVariant::Outlined {
                app.metrics.outline
            } else {
                0.0
            };
            px((app.metrics.padding - inset).max(0.0))
        })
        .child(content)
}

/// An icon-only action with an explicit accessible name, optional toggle state, and M3E width variants.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let squeeze = use_button_group_squeeze(move || props.disabled.get() || props.loading.get());
    let group_size = squeeze.as_ref().map(|s| s.group.size);
    let appearance = computed(move || {
        Appearance::resolve(
            Kind::Icon,
            ButtonDefaults {
                variant: props.variant.get(),
                size: props.size.get().or_else(|| group_size.map(|s| s.get())),
                shape: toggle_shape(props.shape.get(), props.selected.get()),
                radius: props.radius.get(),
                pressed_radius: props.pressed_radius.get(),
                ripple: props.ripple.get(),
            },
        )
    });
    let width_px = move || {
        let h = appearance.get().metrics.height;
        let factor = match props.width.get() {
            IconButtonWidth::Default => 1.0,
            IconButtonWidth::Narrow => 0.8,
            IconButtonWidth::Wide => 1.3,
        };
        px((h * factor).round())
    };
    let mut inner = icon_box(view(), appearance)
        .opacity(move || if props.loading.get() { 0.0 } else { 1.0_f32 })
        .child(props.children);
    if let Some(ref s) = squeeze {
        inner = inner.bind_transform(TransformKind::ScaleX, &s.inv_scale_x);
    }

    surface(
        Kind::Icon,
        appearance,
        props.selected,
        props.disabled,
        props.loading,
        squeeze.as_ref(),
        cx,
    )
        .accessibility_label(move || props.accessibility_label.get())
        .w(width_px)
        .child(inner)
}
