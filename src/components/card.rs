use crate::components::button::ButtonEvent;
use crate::interaction::{Ripple, state_layer};
use crate::theme::{CardDefaults, ColorRole, Elevation, MotionToken, ShapeToken, design, theme};
use nsh_core::prelude::*;

/// Surface treatment of a card.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardVariant {
    /// Tinted surface.
    #[default]
    Filled,
    /// Raised surface with a shadow.
    Elevated,
    /// Bordered surface.
    Outlined,
}

/// Properties for [`Card`], a Material 3 surface container (static or interactive).
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardProps {
    /// Surface treatment.
    pub variant: Prop<Option<CardVariant>>,
    /// Corner role, medium by default.
    pub shape: Prop<Option<ShapeToken>>,
    /// Exact corner radius.
    pub radius: Prop<Option<f32>>,
    /// Override the variant's shadow level.
    pub elevation: Prop<Option<Elevation>>,
    /// Override the surface role used by the card container.
    pub container_color: Prop<Option<ColorRole>>,
    /// Enable M3 interactive card behavior (press event, ripple, hover state layer & elevation bump, focus ring).
    #[prop(default)]
    pub clickable: Prop<bool>,
    /// Disable interaction and dim the surface when `clickable` is true.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name when `clickable` is true.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Card content, including any interactive controls.
    pub children: Prop<Children>,
}

/// A Material 3 card surface supporting static and clickable interactive modes.
#[component]
pub fn Card(props: CardProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let options = computed(move || {
        design(|settings| {
            let mut card = settings.components.card.unwrap_or_default();
            card.merge(CardDefaults {
                variant: props.variant.get(),
                shape: props.shape.get(),
                radius: props.radius.get(),
                elevation: props.elevation.get(),
                container_color: props.container_color.get(),
            });
            card
        })
    });
    let variant = move || options.get().variant.unwrap_or_default();
    let corner_radius = move || {
        let card = options.get();
        let shape = card.shape.unwrap_or(ShapeToken::Medium);
        px(card
            .radius
            .unwrap_or_else(|| design(|d| d.shapes.corner(shape)))
            .max(0.0))
    };
    let bg = move || {
        if props.disabled.get() && props.clickable.get() {
            return match variant() {
                CardVariant::Outlined => theme().adaptive(|c| c.surface),
                _ => theme().adaptive(|c| c.surface_variant).opacity(0.38),
            };
        }
        options
            .get()
            .container_color
            .map(ColorRole::resolve)
            .unwrap_or_else(|| {
                theme().adaptive(|colors| match variant() {
                    CardVariant::Filled => colors.surface_container_highest,
                    CardVariant::Elevated => colors.surface_container_low,
                    CardVariant::Outlined => colors.surface,
                })
            })
    };
    let rest_elevation = move || {
        if props.disabled.get() && props.clickable.get() {
            return Elevation::Level0;
        }
        let default = match variant() {
            CardVariant::Elevated => Elevation::Level1,
            _ => Elevation::Level0,
        };
        options.get().elevation.unwrap_or(default)
    };
    let hovered = signal(false);

    if props.clickable.get_untracked() {
        let ripple = Ripple::new(move || !props.disabled.get());
        let ink = || theme().adaptive(|c| c.on_surface);
        let btn = nsh_base::button()
            .disabled(props.disabled)
            .accessibility_label(props.accessibility_label)
            .rounded(corner_radius)
            .bg(bg)
            .text_color(move || {
                if props.disabled.get() {
                    theme().adaptive(|c| c.on_surface).opacity(0.38)
                } else {
                    theme().adaptive(|c| c.on_surface)
                }
            })
            .style_with(move |s| {
                let s = s.border_curve(design(|d| d.shapes.border_curve()));
                if variant() == CardVariant::Outlined {
                    let color = if props.disabled.get() {
                        theme().adaptive(|c| c.outline).opacity(0.12)
                    } else {
                        theme().adaptive(|c| c.outline_variant)
                    };
                    s.border_1().border_color(color)
                } else {
                    s.border(px(0.0)).border_color(AdaptiveColor::TRANSPARENT)
                }
            })
            .state_inline_style(move || {
                let elev = if hovered.get() && !props.disabled.get() {
                    match rest_elevation() {
                        Elevation::Level0 => Elevation::Level1,
                        Elevation::Level1 => Elevation::Level2,
                        other => other,
                    }
                } else {
                    rest_elevation()
                };
                elev.surface_style()
            })
            .app_class("transition-[colors,border-radius,shadow]")
            .style_with(MotionToken::DefaultEffects.transition())
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .hover(|s| {
                s.bg(move || {
                    if props.disabled.get() {
                        bg()
                    } else {
                        state_layer(bg(), ink(), 0.08)
                    }
                })
            })
            .active(|s| {
                s.bg(move || {
                    if props.disabled.get() {
                        bg()
                    } else {
                        state_layer(bg(), ink(), 0.10)
                    }
                })
            })
            .focus_visible(|s| {
                s.outline(px(3.0))
                    .outline_offset(px(2.0))
                    .outline_color(|| theme().adaptive(|c| c.secondary))
            })
            .on_press(move || cx.emit(ButtonEvent::Press))
            .child(ripple.layer(ink))
            .child(props.children);
        return ripple.attach(btn).into_element();
    }

    view()
        .rounded(corner_radius)
        .bg(bg)
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .style_with(move |s| {
            let s = s.border_curve(design(|d| d.shapes.border_curve()));
            if variant() == CardVariant::Outlined {
                s.border_1()
                    .border_color(theme().adaptive(|c| c.outline_variant))
            } else {
                s.border(px(0.0)).border_color(AdaptiveColor::TRANSPARENT)
            }
        })
        .state_inline_style(move || rest_elevation().surface_style())
        .app_class("transition-[colors,border-radius,shadow]")
        .style_with(MotionToken::DefaultEffects.transition())
        .child(props.children)
        .into_element()
}
