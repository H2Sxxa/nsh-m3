use material_colors::{
    color::Rgb,
    dynamic_color::{DynamicScheme, Variant},
    scheme::Scheme,
};
use nsh_core::{Color, prelude::*};

use super::ColorScheme;

/// Seed used when neither the app nor the platform supplies a color.
pub const DEFAULT_SEED: Color = Color(0x6750_a4ff);

/// How the seed influences the generated palettes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SchemeVariant {
    /// Balanced, with moderate chroma.
    #[default]
    TonalSpot,
    /// Subdued, low-chroma colors.
    Neutral,
    /// Saturated primary colors.
    Vibrant,
    /// Shift hues away from the source for stronger separation.
    Expressive,
    /// Keep the primary container close to the original seed.
    Fidelity,
}

impl From<SchemeVariant> for Variant {
    fn from(value: SchemeVariant) -> Self {
        match value {
            SchemeVariant::TonalSpot => Self::TonalSpot,
            SchemeVariant::Neutral => Self::Neutral,
            SchemeVariant::Vibrant => Self::Vibrant,
            SchemeVariant::Expressive => Self::Expressive,
            SchemeVariant::Fidelity => Self::Fidelity,
        }
    }
}

fn rgb(color: Color) -> Rgb {
    let [red, green, blue, _] = color.0.to_be_bytes();
    Rgb::new(red, green, blue)
}

/// Both appearances of a Material theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// Colors for light surfaces.
    pub light: ColorScheme,
    /// Colors for dark surfaces.
    pub dark: ColorScheme,
}

impl Theme {
    /// Generate both appearances from one seed. Alpha is ignored.
    /// Contrast runs from -1 (reduced) to 1 (maximum), with 0 as standard.
    pub fn from_seed(seed: Color, scheme: SchemeVariant, contrast: f64) -> Self {
        Self::generate(seed, seed, scheme, contrast)
    }

    pub(super) fn from_system(scheme: SchemeVariant, contrast: f64) -> Self {
        let seed = accent_color().unwrap_or_else(|| DEFAULT_SEED.into());
        Self::generate(seed.light.into(), seed.dark.into(), scheme, contrast)
    }

    fn generate(light: Color, dark: Color, scheme: SchemeVariant, contrast: f64) -> Self {
        let variant = scheme.into();
        let contrast = if contrast.is_nan() {
            0.0
        } else {
            contrast.clamp(-1.0, 1.0)
        };
        let day = DynamicScheme::by_variant(rgb(light), &variant, false, Some(contrast));
        let night = if light == dark {
            day.with_mode(true, contrast)
        } else {
            DynamicScheme::by_variant(rgb(dark), &variant, true, Some(contrast))
        };
        Self {
            light: Scheme::from(day).into(),
            dark: Scheme::from(night).into(),
        }
    }

    /// Pair one role across appearances for an adaptive NSH style.
    pub fn adaptive(&self, role: impl Fn(&ColorScheme) -> Color) -> AdaptiveColor {
        AdaptiveColor::new(role(&self.light), role(&self.dark))
    }
}
