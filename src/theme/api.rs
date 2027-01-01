use std::collections::BTreeMap;

use nsh_core::{Color, prelude::*};

use super::{
    ColorOverrides, ComponentDefaults, DEFAULT_SEED, Elevation, MotionConfig, MotionToken,
    SchemeVariant, ShapeToken, Shapes, TextStyle, Theme, Typography, TypographyToken,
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
    /// Motion settings inherited by Material components.
    pub motion: Option<MotionConfig>,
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
    /// Motion settings inherited by Material components.
    #[prop(skip_none)]
    pub motion: Option<MotionConfig>,
    /// Replacements for Material type roles.
    #[prop(skip_none)]
    pub typography: Option<Typography>,
    /// Defaults for controls inside this scope.
    #[prop(skip_none)]
    pub components: Option<ComponentDefaults>,
}

/// Curve type for a layout spring phase, matching NSH `LayoutAnimationType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum LayoutSpringType {
    /// Physical spring curve.
    Spring,
    /// Decelerating ease-out curve.
    EaseOut,
}

/// Property animated during create/delete layout phases, matching NSH `LayoutAnimationProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum LayoutSpringProperty {
    /// Opacity fade.
    Opacity,
}

/// Create phase of a [`LayoutSpringConfig`], matching NSH `LayoutAnimationAnimation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, JsObject)]
pub struct LayoutSpringCreatePhase {
    /// Curve type (`"easeOut"`).
    pub r#type: LayoutSpringType,
    /// Animated property (`"opacity"`).
    pub property: LayoutSpringProperty,
    /// Duration in milliseconds.
    pub duration: u32,
}

/// Update phase of a [`LayoutSpringConfig`], matching NSH `LayoutAnimationAnimation`.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct LayoutSpringUpdatePhase {
    /// Curve type (`"spring"`).
    pub r#type: LayoutSpringType,
    /// Physical spring stiffness `k`.
    pub stiffness: f32,
    /// Physical spring damping coefficient `c`.
    pub damping: f32,
    /// Physical spring mass `m`.
    pub mass: f32,
}

/// Delete phase of a [`LayoutSpringConfig`], matching NSH `LayoutAnimationAnimation`.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct LayoutSpringDeletePhase {
    /// Curve type (`"easeOut"`).
    pub r#type: LayoutSpringType,
    /// Animated property (`"opacity"`).
    pub property: LayoutSpringProperty,
    /// Duration in milliseconds.
    pub duration: u32,
}

/// Layout animation preset compatible with NSH `LayoutAnimation.configureNext(...)`.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct LayoutSpringConfig {
    /// Fallback duration in milliseconds.
    pub duration: u32,
    /// Animation for newly mounted views.
    pub create: LayoutSpringCreatePhase,
    /// Animation for moved or resized views.
    pub update: LayoutSpringUpdatePhase,
    /// Animation for removed views.
    pub delete: LayoutSpringDeletePhase,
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

    /// Composable typography preset enabling optical sizing (`opsz`) for variable fonts such as Inter.
    pub fn optical_typography(font_family: SharedString) -> Typography {
        Typography::optical(font_family)
    }

    /// Composable typography preset tuned for Roboto Flex (`opsz`, zero-CLS selected `GRAD`, dark-mode `GRAD` offset).
    pub fn roboto_flex_typography(font_family: SharedString) -> Typography {
        Typography::roboto_flex(font_family)
    }

    /// Composable typography preset tuned for Google Sans Flex (adds `ROND` on emphasized brand roles).
    pub fn google_sans_flex_typography(font_family: SharedString) -> Typography {
        Typography::google_sans_flex(font_family)
    }

    /// Default Material elevation in logical pixels.
    pub fn elevation(level: Elevation) -> f32 {
        level.height()
    }

    /// NSH spring parameters for a Material 3 Expressive motion token.
    pub fn motion(token: MotionToken) -> Spring {
        token.spring()
    }

    /// Material 3 Expressive layout animation preset for `LayoutAnimation.configureNext(...)`.
    /// Defaults to `defaultSpatial` when `token` is omitted.
    pub fn layout_spring(token: Option<MotionToken>) -> LayoutSpringConfig {
        let token = token.unwrap_or(MotionToken::DefaultSpatial);
        let (stiffness, damping, mass) = token.physics();
        let duration = token.fallback_duration_ms();
        let fade_duration = (duration / 2).max(120);
        LayoutSpringConfig {
            duration,
            create: LayoutSpringCreatePhase {
                r#type: LayoutSpringType::EaseOut,
                property: LayoutSpringProperty::Opacity,
                duration: fade_duration,
            },
            update: LayoutSpringUpdatePhase {
                r#type: LayoutSpringType::Spring,
                stiffness,
                damping,
                mass,
            },
            delete: LayoutSpringDeletePhase {
                r#type: LayoutSpringType::EaseOut,
                property: LayoutSpringProperty::Opacity,
                duration: fade_duration,
            },
        }
    }

    /// Material 3 Expressive spring phase for `sharedBounds` / `sharedElement` (`sharedTransition`).
    /// Defaults to `defaultSpatial` when `token` is omitted.
    pub fn shared_spring(token: Option<MotionToken>) -> LayoutSpringUpdatePhase {
        let token = token.unwrap_or(MotionToken::DefaultSpatial);
        let (stiffness, damping, mass) = token.physics();
        LayoutSpringUpdatePhase {
            r#type: LayoutSpringType::Spring,
            stiffness,
            damping,
            mass,
        }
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
            motion: options.motion,
            typography: options.typography,
            components: options.components,
            css_vars: M3CssVars {
                light: palette.light.css_vars(),
                dark: palette.dark.css_vars(),
            },
        }
    }
}
