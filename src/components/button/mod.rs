mod tokens;

pub use tokens::{ButtonShape, ButtonSize};

use crate::interaction::{Ripple, state_layer};
use crate::theme::{ButtonDefaults, Elevation, MotionToken, design, theme};
use nsh_core::prelude::*;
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

#[derive(Clone, Copy, PartialEq)]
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

fn surface(
    kind: Kind,
    appearance: Memo<Appearance>,
    disabled: Prop<bool>,
    loading: Prop<bool>,
    cx: Scope<ButtonEvent>,
) -> nsh_base::ButtonElement {
    use ButtonVariant::*;
    let container = move || match appearance.get().variant {
        Filled => theme().adaptive(|c| c.primary),
        Elevated => theme().adaptive(|c| c.surface_container_low),
        Tonal => theme().adaptive(|c| c.secondary_container),
        Outlined | Text => AdaptiveColor::TRANSPARENT,
    };
    let content = move || match appearance.get().variant {
        Filled => theme().adaptive(|c| c.on_primary),
        Tonal => theme().adaptive(|c| c.on_secondary_container),
        Text if kind == Kind::Icon => theme().adaptive(|c| c.on_surface_variant),
        Elevated | Outlined | Text => theme().adaptive(|c| c.primary),
    };
    let radius = move || px(appearance.get().metrics.radius);
    let height = move || px(appearance.get().metrics.height);

    let ripple = Ripple::new(move || appearance.get().ripple && !disabled.get() && !loading.get());
    let button = nsh_base::button()
        .disabled(move || disabled.get() || loading.get())
        .busy(loading)
        .on_press(move || cx.emit(ButtonEvent::Press))
        .app_class("disabled:opacity-40 transition-[colors,border-radius,opacity,shadow]")
        .style_with(move |style| {
            let appearance = appearance.get();
            if appearance.variant == Outlined {
                style
                    .outline(px(appearance.metrics.outline))
                    .outline_offset(px(-appearance.metrics.outline))
                    .outline_color(move || theme().adaptive(|c| c.outline))
            } else {
                style.outline_none()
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
        .child(ripple.layer(content))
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
    let appearance = computed(move || {
        Appearance::resolve(
            Kind::Button,
            ButtonDefaults {
                variant: props.variant.get(),
                size: props.size.get(),
                shape: props.shape.get(),
                radius: props.radius.get(),
                pressed_radius: props.pressed_radius.get(),
                ripple: props.ripple.get(),
            },
        )
    });
    let content = view()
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

    surface(Kind::Button, appearance, props.disabled, props.loading, cx)
        .accessibility_label(move || {
            let label = props.label.get();
            (!label.is_empty()).then_some(label)
        })
        .px(move || px(appearance.get().metrics.padding))
        .child(content)
}

/// An icon-only action with an explicit accessible name.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let appearance = computed(move || {
        Appearance::resolve(
            Kind::Icon,
            ButtonDefaults {
                variant: props.variant.get(),
                size: props.size.get(),
                shape: props.shape.get(),
                radius: props.radius.get(),
                pressed_radius: props.pressed_radius.get(),
                ripple: props.ripple.get(),
            },
        )
    });
    surface(Kind::Icon, appearance, props.disabled, props.loading, cx)
        .accessibility_label(move || props.accessibility_label.get())
        .w(move || px(appearance.get().metrics.height))
        .child(
            icon_box(view(), appearance)
                .opacity(move || if props.loading.get() { 0.0 } else { 1.0_f32 })
                .child(props.children),
        )
}
