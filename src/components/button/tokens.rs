use crate::theme::{ButtonDefaults, Design, ShapeToken, TextStyle, TypographyToken};
use nsh_core::prelude::*;

/// Material 3 Expressive button scale.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum ButtonSize {
    /// 32 logical pixels.
    ExtraSmall,
    /// 40 logical pixels.
    #[default]
    Small,
    /// 56 logical pixels.
    Medium,
    /// 96 logical pixels.
    Large,
    /// 136 logical pixels.
    ExtraLarge,
    /// Custom minimum height in logical pixels.
    Custom(f32),
}

crate::theme::numeric_token!(
    ButtonSize, "a button size or a positive height", |v| v > 0.0,
    ExtraSmall => "extraSmall", Small => "small", Medium => "medium",
    Large => "large", ExtraLarge => "extraLarge",
);

/// Resting shape for a Material button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonShape {
    /// Pill or circle.
    #[default]
    Round,
    /// Size-dependent rounded rectangle.
    Square,
}

#[derive(Clone, PartialEq)]
pub(super) struct Metrics {
    pub height: f32,
    pub padding: f32,
    pub spacing: f32,
    pub icon: f32,
    pub outline: f32,
    pub label: TextStyle,
    pub radius: f32,
    pub pressed: f32,
}

impl Metrics {
    // Resolve the theme before blending so custom sizes follow scoped roles.
    fn preset(size: ButtonSize, kind: super::Kind, design: &Design) -> Self {
        use ButtonSize::*;
        use ShapeToken as Corner;
        use TypographyToken as Type;
        let small_icon = match kind {
            super::Kind::Button => 20.0,
            super::Kind::Icon => 24.0,
        };
        let (dimensions, label, square, active) = match size {
            ExtraSmall => (
                (32.0, 12.0, 4.0, 20.0, 1.0),
                Type::LabelLarge,
                Corner::Medium,
                Corner::Small,
            ),
            Small => (
                (40.0, 16.0, 8.0, small_icon, 1.0),
                Type::LabelLarge,
                Corner::Medium,
                Corner::Small,
            ),
            Medium => (
                (56.0, 24.0, 8.0, 24.0, 1.0),
                Type::TitleMedium,
                Corner::Large,
                Corner::Medium,
            ),
            Large => (
                (96.0, 48.0, 12.0, 32.0, 2.0),
                Type::HeadlineSmall,
                Corner::ExtraLarge,
                Corner::Large,
            ),
            ExtraLarge => (
                (136.0, 64.0, 16.0, 40.0, 3.0),
                Type::HeadlineLarge,
                Corner::ExtraLarge,
                Corner::Large,
            ),
            Custom(height) => return Self::custom(height, kind, design),
        };
        let (height, padding, spacing, icon, outline) = dimensions;
        Self {
            height,
            padding,
            spacing,
            icon,
            outline,
            label: design.text_style(label),
            radius: design.shapes.corner(square),
            pressed: design.shapes.corner(active),
        }
    }

    fn custom(height: f32, kind: super::Kind, design: &Design) -> Self {
        use ButtonSize::*;
        if !height.is_finite() || height <= 0.0 {
            return Self::preset(Small, kind, design);
        }
        let mut lower = Self::preset(ExtraSmall, kind, design);
        if height <= lower.height {
            return lower.scaled(height);
        }
        for size in [Small, Medium, Large, ExtraLarge] {
            let upper = Self::preset(size, kind, design);
            if height == upper.height {
                return upper;
            }
            if height < upper.height {
                let t = (height - lower.height) / (upper.height - lower.height);
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let a = &lower.label;
                let b = &upper.label;
                return Self {
                    height,
                    padding: mix(lower.padding, upper.padding),
                    spacing: mix(lower.spacing, upper.spacing),
                    icon: mix(lower.icon, upper.icon),
                    outline: mix(lower.outline, upper.outline),
                    radius: mix(lower.radius, upper.radius),
                    pressed: mix(lower.pressed, upper.pressed),
                    label: TextStyle {
                        font_size: mix(a.font_size, b.font_size),
                        line_height: mix(a.line_height, b.line_height),
                        letter_spacing: mix(a.letter_spacing, b.letter_spacing),
                        font_weight: mix(a.font_weight.into(), b.font_weight.into()).round() as u16,
                        font_family: a.font_family.clone().or_else(|| b.font_family.clone()),
                        font_variation_settings: a
                            .font_variation_settings
                            .clone()
                            .or_else(|| b.font_variation_settings.clone()),
                    },
                };
            }
            lower = upper;
        }
        lower.scaled(height)
    }

    fn scaled(mut self, height: f32) -> Self {
        let scale = height / self.height;
        self.height = height;
        self.padding *= scale;
        self.spacing *= scale;
        self.icon *= scale;
        self.outline *= scale;
        self.radius *= scale;
        self.pressed *= scale;
        self.label.font_size *= scale;
        self.label.line_height *= scale;
        self.label.letter_spacing *= scale;
        self
    }

    pub fn resolve(options: ButtonDefaults, kind: super::Kind, design: &Design) -> Self {
        let mut metrics = Self::preset(options.size.unwrap_or_default(), kind, design);
        let limit = metrics.height / 2.0;
        if options.shape.unwrap_or_default() == ButtonShape::Round {
            metrics.radius = design.shapes.radius(ShapeToken::Full, metrics.height);
        }
        metrics.radius = options.radius.unwrap_or(metrics.radius).clamp(0.0, limit);
        metrics.pressed = options
            .pressed_radius
            .or(options.radius)
            .unwrap_or(metrics.pressed)
            .clamp(0.0, limit);
        metrics
    }
}
