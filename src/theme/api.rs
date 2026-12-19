use std::collections::BTreeMap;

use nsh_core::{Color, prelude::*};

use super::{
    ColorOverrides, ComponentDefaults, DEFAULT_SEED, Elevation, MotionToken, SchemeVariant,
    ShapeToken, Shapes, TextStyle, Theme, Typography, TypographyToken,
};

/// Theme settings for `M3.theme()` and `ThemeProviderRef.setTheme()` in TSX.
#[derive(Default, JsObject)]
pub struct ThemeOptions {
    /// CSS seed color. Defaults to the standard violet seed.
    pub seed: Option<Color>,
    /// Defaults to tonal spot.
    pub scheme: Option<SchemeVariant>,
    /// Contrast from -1 to 1, defaulting to 0.
    pub contrast: Option<f64>,
    /// Exact role colors, applied after palette generation.
    pub colors: Option<ColorOverrides>,
    /// Custom corner scale.
    pub shapes: Option<Shapes>,
    /// Replacements for Material type roles.
    pub typography: Option<Typography>,
    /// Defaults for controls inside this scope.
    pub components: Option<ComponentDefaults>,
}

impl ThemeOptions {
    pub(super) fn palette(&self) -> Theme {
        Theme::from_seed(
            self.seed.unwrap_or(DEFAULT_SEED),
            self.scheme.unwrap_or_default(),
            self.contrast.unwrap_or_default(),
        )
    }
}

/// NSH theme variables keyed by `m3-*` role.
#[derive(Debug, Clone, PartialEq, Eq, JsObject)]
pub struct M3CssVars {
    /// Colors for light appearance.
    pub light: BTreeMap<String, Color>,
    /// Colors for dark appearance.
    pub dark: BTreeMap<String, Color>,
}

/// A theme accepted by NSH's `setTheme`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct M3Theme {
    /// Material colors in both appearances.
    pub css_vars: M3CssVars,
    /// Custom corner scale.
    #[prop(skip_none)]
    pub shapes: Option<Shapes>,
    /// Replacements for Material type roles.
    #[prop(skip_none)]
    pub typography: Option<Typography>,
    /// Defaults for controls inside this scope.
    #[prop(skip_none)]
    pub components: Option<ComponentDefaults>,
}

/// Material 3 tokens and Expressive motion for TSX.
#[module]
pub struct M3;

#[module]
impl M3 {
    /// Default corner radius for a surface's shorter side.
    pub fn radius(token: ShapeToken, extent: f32) -> f32 {
        Shapes::default().radius(token, extent)
    }

    /// Default Material text style for NSH.
    pub fn typography(token: TypographyToken) -> TextStyle {
        Typography::default().resolve(token)
    }

    /// Default Material elevation in logical pixels.
    pub fn elevation(level: Elevation) -> f32 {
        level.height()
    }

    /// NSH spring parameters for a Material 3 Expressive motion token.
    pub fn motion(token: MotionToken) -> Spring {
        token.spring()
    }

    /// Generate an NSH theme without changing the app. Pass `accentColor()` as the seed to follow the OS.
    pub fn theme(options: Option<ThemeOptions>) -> M3Theme {
        let options = options.unwrap_or_default();
        let mut palette = options.palette();
        if let Some(colors) = options.colors {
            colors.apply(&mut palette);
        }
        M3Theme {
            shapes: options.shapes,
            typography: options.typography,
            components: options.components,
            css_vars: M3CssVars {
                light: palette.light.css_vars(),
                dark: palette.dark.css_vars(),
            },
        }
    }
}
