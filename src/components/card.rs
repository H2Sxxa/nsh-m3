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

/// A non-interactive surface for related content.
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
    /// Card content, including any interactive controls.
    pub children: Prop<Children>,
}

/// A Material surface. Its children own their actions and padding.
#[component]
pub fn Card(props: CardProps) -> impl IntoElement {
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
    view()
        .rounded(move || {
            let card = options.get();
            let shape = card.shape.unwrap_or(ShapeToken::Medium);
            px(card
                .radius
                .unwrap_or_else(|| design(|d| d.shapes.corner(shape)))
                .max(0.0))
        })
        .bg(move || {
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
        })
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .outline(px(1.0))
        .outline_offset(px(-1.0))
        .outline_color(move || {
            if variant() == CardVariant::Outlined {
                theme().adaptive(|c| c.outline_variant)
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .state_inline_style(move || {
            let default = match variant() {
                CardVariant::Elevated => Elevation::Level1,
                _ => Elevation::Level0,
            };
            options.get().elevation.unwrap_or(default).surface_style()
        })
        .app_class("transition-[colors,border-radius,shadow]")
        .ease_spring(MotionToken::DefaultEffects.spring())
        .child(props.children)
}
