//! Material design tokens and scoped defaults for Native Shell components.

mod api;
mod color_override;
mod defaults;
mod elevation;
mod motion;
mod numeric_token;
pub(crate) use numeric_token::numeric_token;
mod palette;
mod provider;
mod roles;
mod shape;
mod typography;

pub use api::{
    LayoutSpringConfig, LayoutSpringCreatePhase, LayoutSpringDeletePhase, LayoutSpringProperty,
    LayoutSpringType, LayoutSpringUpdatePhase, M3, M3CssVars, M3Theme, ThemeOptions,
};
pub use color_override::ColorOverride;
pub use defaults::{
    AppBarDefaults, ButtonDefaults, CardDefaults, ComponentDefaults, Design, SidebarDefaults,
    design,
};
pub use elevation::Elevation;
pub(crate) use motion::step_spring;
pub use motion::{
    MotionConfig, MotionScheme, MotionScope, MotionSprings, MotionToken, SpringOverride, motion,
};
pub use palette::{DEFAULT_SEED, SchemeVariant, Theme};
pub use provider::{
    ThemeProvider, ThemeProviderApi, ThemeProviderElement, ThemeProviderProps, theme,
    theme_provider,
};
pub use roles::{ColorOverrides, ColorRole, ColorScheme};
pub use shape::{CornerCurve, ShapeToken, Shapes};
pub use typography::{TextAppearance, TextEmphasis, TextStyle, Typography, TypographyToken};
