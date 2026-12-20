use nsh_core::{
    Color,
    element::{Style, StyleRefinement},
    prelude::*,
};

/// Material surface elevation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Elevation {
    /// Flat surface.
    #[default]
    Level0,
    /// 1 dp.
    Level1,
    /// 3 dp.
    Level2,
    /// 6 dp.
    Level3,
    /// 8 dp.
    Level4,
    /// 12 dp.
    Level5,
    /// Exact height in logical pixels, including fractional values.
    Custom(f32),
}

super::numeric_token!(
    Elevation, "an elevation level or a non-negative height", |v| v >= 0.0,
    Level0 => "level0", Level1 => "level1", Level2 => "level2",
    Level3 => "level3", Level4 => "level4", Level5 => "level5",
);

impl Elevation {
    /// Material elevation in logical pixels.
    pub fn height(self) -> f32 {
        match self {
            Self::Level0 => 0.0,
            Self::Level1 => 1.0,
            Self::Level2 => 3.0,
            Self::Level3 => 6.0,
            Self::Level4 => 8.0,
            Self::Level5 => 12.0,
            Self::Custom(height) if height.is_finite() => height.max(0.0),
            Self::Custom(_) => 0.0,
        }
    }

    pub(crate) fn surface_style(self) -> Style {
        if self.height() == 0.0 {
            return StyleRefinement::default().shadow_none().into();
        }
        let palette = super::theme();
        self.style(if dark() {
            palette.dark.shadow
        } else {
            palette.light.shadow
        })
    }

    /// Approximate a raised surface with key and ambient NSH shadows.
    pub fn style(self, shadow: Color) -> Style {
        self.apply_shadow(StyleRefinement::default(), shadow).into()
    }

    pub(crate) fn apply_shadow(self, style: StyleRefinement, shadow: Color) -> StyleRefinement {
        let height = self.height();
        if height == 0.0 {
            return style.shadow_none();
        }
        let layer = |offset, blur, opacity: f32| BoxShadow {
            offset_x: px(0.0),
            offset_y: px(offset),
            blur: px(blur),
            spread: px(0.0),
            color: Hsla::from(shadow).opacity(opacity).into(),
            inset: false,
        };
        style.shadow([
            layer(height, height * 2.0 + 1.0, 0.15),
            layer(1.0, height.min(4.0) + 1.0, 0.30),
        ])
    }
}
