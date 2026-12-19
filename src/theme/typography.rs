use nsh_core::{
    element::{Style, StyleRefinement},
    prelude::*,
};

/// Material text metrics in NSH logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
#[prop(exact)]
pub struct TextStyle {
    /// Font size.
    pub font_size: f32,
    /// Baseline spacing.
    pub line_height: f32,
    /// Numeric font weight.
    pub font_weight: u16,
    /// Additional spacing between glyphs.
    pub letter_spacing: f32,
}

impl TextStyle {
    /// Apply the same metrics as a TSX text style.
    pub fn style(self) -> Style {
        StyleRefinement::default()
            .text_size(px(self.font_size))
            .line_height(px(self.line_height))
            .font_weight(FontWeight(self.font_weight))
            .letter_spacing(px(self.letter_spacing))
            .into()
    }
}

macro_rules! type_scale {
    ($($token:ident => $field:ident: ($size:expr, $height:expr, $weight:expr, $tracking:expr)),+ $(,)?) => {
        /// Material type scale.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
        pub enum TypographyToken {
            $(#[doc = concat!("Material `", stringify!($token), "` style.")] $token,)+
        }

        /// Scoped replacements for individual text styles.
        #[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
        #[prop(exact)]
        pub struct Typography {
            $(#[doc = concat!("Replace `", stringify!($token), "`.")] pub $field: Option<TextStyle>,)+
        }

        impl Typography {
            pub(super) fn merge(&mut self, patch: Self) {
                $(self.$field = patch.$field.or(self.$field);)+
            }

            /// Resolve a role using the Compose Material 3 type scale.
            pub fn resolve(&self, token: TypographyToken) -> TextStyle {
                match token {
                    $(TypographyToken::$token => self.$field.unwrap_or(TextStyle {
                        font_size: $size, line_height: $height, font_weight: $weight, letter_spacing: $tracking,
                    }),)+
                }
            }
        }
    };
}

// AndroidX TypeScaleTokens, in size, line height, weight and tracking order.
type_scale! {
    DisplayLarge => display_large: (57.0, 64.0, 400, -0.25),
    DisplayMedium => display_medium: (45.0, 52.0, 400, 0.0),
    DisplaySmall => display_small: (36.0, 44.0, 400, 0.0),
    HeadlineLarge => headline_large: (32.0, 40.0, 400, 0.0),
    HeadlineMedium => headline_medium: (28.0, 36.0, 400, 0.0),
    HeadlineSmall => headline_small: (24.0, 32.0, 400, 0.0),
    TitleLarge => title_large: (22.0, 28.0, 400, 0.0),
    TitleMedium => title_medium: (16.0, 24.0, 500, 0.15),
    TitleSmall => title_small: (14.0, 20.0, 500, 0.1),
    BodyLarge => body_large: (16.0, 24.0, 400, 0.5),
    BodyMedium => body_medium: (14.0, 20.0, 400, 0.25),
    BodySmall => body_small: (12.0, 16.0, 400, 0.4),
    LabelLarge => label_large: (14.0, 20.0, 500, 0.1),
    LabelMedium => label_medium: (12.0, 16.0, 500, 0.5),
    LabelSmall => label_small: (11.0, 16.0, 500, 0.5),
}
