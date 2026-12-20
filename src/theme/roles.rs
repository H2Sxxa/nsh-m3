use std::{cell::OnceCell, collections::BTreeMap};

use material_colors::{color::Rgb, scheme::Scheme};
use nsh_core::{Color, prelude::*};

use super::{ColorOverride, SchemeVariant, Theme};

// Keep the public roles and the conversion from Material RGB in sync.
macro_rules! color_roles {
    ($($variant:ident => $role:ident => $name:literal),+ $(,)?) => {
        /// A semantic color reference resolved against the current component scope.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
        pub enum ColorRole {
            $(
                #[doc = concat!("Material `", $name, "` role.")]
                $variant,
            )+
        }

        impl ColorRole {
            /// Read this role from both appearances of the nearest theme.
            pub fn resolve(self) -> AdaptiveColor {
                self.resolve_in(&super::theme())
            }

            pub(crate) fn resolve_in(self, palette: &Theme) -> AdaptiveColor {
                palette.adaptive(|colors| match self {
                    $(Self::$variant => colors.$role,)+
                })
            }
        }

        /// Semantic colors for a single appearance, packed as NSH RGBA.
        #[derive(Debug, Clone, PartialEq, Eq, JsObject)]
        pub struct ColorScheme {
            $(
                #[doc = concat!("Material `", stringify!($role), "` role.")]
                pub $role: Color,
            )+
        }

        /// Exact colors keyed by Material role, independent of palette generation.
        #[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
        #[prop(exact)]
        pub struct ColorOverrides {
            $(
                #[doc = concat!("Override `", $name, "`.")]
                pub $role: Option<ColorOverride>,
            )+
        }

        impl ColorOverrides {
            pub(super) fn merge(&mut self, patch: Self) {
                $(if let Some(color) = patch.$role {
                    let current = self.$role.get_or_insert_default();
                    current.light = color.light.or(current.light);
                    current.dark = color.dark.or(current.dark);
                })+
            }

            pub(super) fn apply(&self, palette: &mut Theme) {
                $(if let Some(color) = self.$role {
                    if let Some(light) = color.light {
                        palette.light.$role = light;
                    }
                    if let Some(dark) = color.dark {
                        palette.dark.$role = dark;
                    }
                })+
            }
        }

        impl From<Scheme> for ColorScheme {
            fn from(scheme: Scheme) -> Self {
                Self { $($role: opaque(scheme.$role)),+ }
            }
        }

        impl ColorScheme {
            pub(super) fn apply_vars(&mut self, vars: &BTreeMap<String, Color>) {
                $(if let Some(color) = vars.get($name) {
                    self.$role = *color;
                })+
            }

            pub(super) fn css_vars(&self) -> BTreeMap<String, Color> {
                BTreeMap::from([$(($name.to_owned(), self.$role)),+])
            }
        }

        impl Theme {
            /// Adaptive `m3-*` tokens to layer over the app's NSH tokens.
            pub fn tokens(&self) -> Tokens {
                let mut result = Tokens::default();
                $(result.set_color($name, self.adaptive(|colors| colors.$role));)+
                result
            }

            // A complete app palette needs no second pass through Material's
            // generator. Generate missing roles together on the first miss.
            pub(super) fn from_app(app: &Tokens) -> Self {
                let fallback = OnceCell::new();
                let system = || fallback.get_or_init(|| {
                    Self::from_system(SchemeVariant::default(), 0.0)
                });
                $(let $role = app.color($name)
                    .unwrap_or_else(|| system().adaptive(|colors| colors.$role));)+
                Self {
                    light: ColorScheme { $($role: $role.light.into()),+ },
                    dark: ColorScheme { $($role: $role.dark.into()),+ },
                }
            }
        }
    };
}

color_roles! {
    Primary => primary => "m3-primary",
    OnPrimary => on_primary => "m3-on-primary",
    PrimaryContainer => primary_container => "m3-primary-container",
    OnPrimaryContainer => on_primary_container => "m3-on-primary-container",
    InversePrimary => inverse_primary => "m3-inverse-primary",
    PrimaryFixed => primary_fixed => "m3-primary-fixed",
    PrimaryFixedDim => primary_fixed_dim => "m3-primary-fixed-dim",
    OnPrimaryFixed => on_primary_fixed => "m3-on-primary-fixed",
    OnPrimaryFixedVariant => on_primary_fixed_variant => "m3-on-primary-fixed-variant",
    Secondary => secondary => "m3-secondary",
    OnSecondary => on_secondary => "m3-on-secondary",
    SecondaryContainer => secondary_container => "m3-secondary-container",
    OnSecondaryContainer => on_secondary_container => "m3-on-secondary-container",
    SecondaryFixed => secondary_fixed => "m3-secondary-fixed",
    SecondaryFixedDim => secondary_fixed_dim => "m3-secondary-fixed-dim",
    OnSecondaryFixed => on_secondary_fixed => "m3-on-secondary-fixed",
    OnSecondaryFixedVariant => on_secondary_fixed_variant => "m3-on-secondary-fixed-variant",
    Tertiary => tertiary => "m3-tertiary",
    OnTertiary => on_tertiary => "m3-on-tertiary",
    TertiaryContainer => tertiary_container => "m3-tertiary-container",
    OnTertiaryContainer => on_tertiary_container => "m3-on-tertiary-container",
    TertiaryFixed => tertiary_fixed => "m3-tertiary-fixed",
    TertiaryFixedDim => tertiary_fixed_dim => "m3-tertiary-fixed-dim",
    OnTertiaryFixed => on_tertiary_fixed => "m3-on-tertiary-fixed",
    OnTertiaryFixedVariant => on_tertiary_fixed_variant => "m3-on-tertiary-fixed-variant",
    Error => error => "m3-error",
    OnError => on_error => "m3-on-error",
    ErrorContainer => error_container => "m3-error-container",
    OnErrorContainer => on_error_container => "m3-on-error-container",
    Surface => surface => "m3-surface",
    SurfaceDim => surface_dim => "m3-surface-dim",
    SurfaceBright => surface_bright => "m3-surface-bright",
    SurfaceTint => surface_tint => "m3-surface-tint",
    OnSurface => on_surface => "m3-on-surface",
    OnSurfaceVariant => on_surface_variant => "m3-on-surface-variant",
    SurfaceContainerLowest => surface_container_lowest => "m3-surface-container-lowest",
    SurfaceContainerLow => surface_container_low => "m3-surface-container-low",
    SurfaceContainer => surface_container => "m3-surface-container",
    SurfaceContainerHigh => surface_container_high => "m3-surface-container-high",
    SurfaceContainerHighest => surface_container_highest => "m3-surface-container-highest",
    SurfaceVariant => surface_variant => "m3-surface-variant",
    Outline => outline => "m3-outline",
    OutlineVariant => outline_variant => "m3-outline-variant",
    InverseSurface => inverse_surface => "m3-inverse-surface",
    InverseOnSurface => inverse_on_surface => "m3-inverse-on-surface",
    Background => background => "m3-background",
    OnBackground => on_background => "m3-on-background",
    Shadow => shadow => "m3-shadow",
    Scrim => scrim => "m3-scrim",
}

fn opaque(color: Rgb) -> Color {
    Color::rgba(color.red, color.green, color.blue, 255)
}
