use nsh_core::prelude::*;

/// Corner curve style shared by Material surfaces and controls.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CornerCurve {
    /// Circular quarter-arc corners (Material 3 default).
    #[default]
    Circular,
    /// Continuous-curvature (superellipse / squircle) corners, easing smoothly into straight edges.
    Continuous,
}

impl CornerCurve {
    /// Convert to NSH's native [`BorderCurve`].
    pub fn to_border_curve(self) -> BorderCurve {
        match self {
            Self::Circular => BorderCurve::Circular,
            Self::Continuous => BorderCurve::Continuous,
        }
    }
}

// Keep the public names, default radii and per-scope overrides together.
macro_rules! shapes {
    ($($token:ident => $field:ident = $radius:expr),+ $(,)?) => {
        /// Material corner roles shared by surfaces and controls.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
        pub enum ShapeToken {
            $(#[doc = concat!("Material `", stringify!($token), "` corner.")] $token,)+
        }

        /// Replace individual corner radii in logical pixels, or opt into continuous corners.
        #[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
        #[prop(exact)]
        pub struct Shapes {
            $(#[doc = concat!("Radius for `", stringify!($token), "`.")] pub $field: Option<f32>,)+
            /// Corner curve style (`"circular"` by default, or `"continuous"` for superellipse / squircle corners).
            pub curve: Option<CornerCurve>,
        }

        impl Shapes {
            pub(super) fn merge(&mut self, patch: Self) {
                $(self.$field = patch.$field.or(self.$field);)+
                self.curve = patch.curve.or(self.curve);
            }

            /// Resolve a corner for the surface's shorter side.
            pub fn radius(self, token: ShapeToken, extent: f32) -> f32 {
                self.corner(token).min(extent.max(0.0) / 2.0)
            }

            /// Resolved corner curve style for surfaces in this scope.
            pub fn corner_curve(self) -> CornerCurve {
                self.curve.unwrap_or_default()
            }

            pub(crate) fn border_curve(self) -> BorderCurve {
                self.corner_curve().to_border_curve()
            }

            // Match NSH rounded_full for surfaces measured after layout.
            pub(crate) fn corner(self, token: ShapeToken) -> f32 {
                let radius = match token {
                    $(ShapeToken::$token => self.$field.unwrap_or($radius),)+
                };
                radius.max(0.0)
            }
        }
    };
}

shapes! {
    None => none = 0.0,
    ExtraSmall => extra_small = 4.0,
    Small => small = 8.0,
    Medium => medium = 12.0,
    Large => large = 16.0,
    LargeIncreased => large_increased = 20.0,
    ExtraLarge => extra_large = 28.0,
    ExtraLargeIncreased => extra_large_increased = 32.0,
    ExtraExtraLarge => extra_extra_large = 48.0,
    Full => full = 9999.0,
}
