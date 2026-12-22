use nsh_core::{
    element::{
        DECLARATIONS, JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, Style, StyleRefinement,
        TsTypes,
    },
    prelude::*,
};

/// Material text metrics in NSH logical pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    /// Font size.
    pub font_size: f32,
    /// Baseline spacing.
    pub line_height: f32,
    /// Numeric font weight.
    pub font_weight: u16,
    /// Additional spacing between glyphs.
    pub letter_spacing: f32,
    /// Optional font family or CSS fallback list.
    pub font_family: Option<SharedString>,
}

// Manual JsValue so `fontFamily?: string` stays assignable to NSH's `StyleProp<TextStyle>`
// (derived `Option<SharedString>` emits `string | null`).
impl JsValue for TextStyle {
    fn ts_type(types: &mut TsTypes) -> String {
        if DECLARATIONS {
            types.declare("TextStyle", |_| {
                "/** Material text metrics in NSH logical pixels. */\n\
                 export interface TextStyle {\n  \
                   /** Font size. */\n  \
                   fontSize: number;\n  \
                   /** Baseline spacing. */\n  \
                   lineHeight: number;\n  \
                   /** Numeric font weight. */\n  \
                   fontWeight: number;\n  \
                   /** Additional spacing between glyphs. */\n  \
                   letterSpacing: number;\n  \
                   /** Optional font family or CSS fallback list. */\n  \
                   fontFamily?: string;\n\
                 }"
                .to_owned()
            })
        } else {
            String::new()
        }
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("an object"));
        }
        for key in value.keys()? {
            if ![
                "fontSize",
                "lineHeight",
                "fontWeight",
                "letterSpacing",
                "fontFamily",
            ]
            .contains(&key.as_str())
            {
                return Err(PropError(format!("unknown field `{key}`")));
            }
        }
        let required = |key: &str| -> Result<JsOwned<'_>, PropError> {
            let field = value.field(key)?;
            if field.get().kind() == JsKind::Undefined {
                return Err(PropError(format!("`{key}` is missing")));
            }
            Ok(field)
        };
        let font_size = f32::from_js(required("fontSize")?.get())?;
        let line_height = f32::from_js(required("lineHeight")?.get())?;
        let font_weight = u16::from_js(required("fontWeight")?.get())?;
        let letter_spacing = f32::from_js(required("letterSpacing")?.get())?;
        let font_family_field = value.field("fontFamily")?;
        let font_family = if matches!(
            font_family_field.get().kind(),
            JsKind::Undefined | JsKind::Null
        ) {
            None
        } else {
            Some(SharedString::from_js(font_family_field.get())?)
        };
        Ok(Self {
            font_size,
            line_height,
            font_weight,
            letter_spacing,
            font_family,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let owned = JsOwned::new(host, host.new_object()?);
        let object = owned.get().raw();
        host.set_field(object, "fontSize", self.font_size.to_js(host)?.into_raw())?;
        host.set_field(
            object,
            "lineHeight",
            self.line_height.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            object,
            "fontWeight",
            self.font_weight.to_js(host)?.into_raw(),
        )?;
        host.set_field(
            object,
            "letterSpacing",
            self.letter_spacing.to_js(host)?.into_raw(),
        )?;
        if let Some(family) = &self.font_family {
            host.set_field(object, "fontFamily", family.to_js(host)?.into_raw())?;
        }
        Ok(owned)
    }
}

impl TextStyle {
    /// Apply this typography role's metrics onto an existing [`StyleRefinement`].
    pub(crate) fn apply(&self, mut style: StyleRefinement) -> StyleRefinement {
        style = style
            .text_size(px(self.font_size))
            .line_height(px(self.line_height))
            .font_weight(FontWeight(self.font_weight))
            .letter_spacing(px(self.letter_spacing));
        if let Some(family) = &self.font_family {
            style = style.font_family(family.clone());
        }
        style
    }

    /// Apply the same metrics as a TSX text style.
    pub fn style(&self) -> Style {
        self.apply(StyleRefinement::default()).into()
    }
}

macro_rules! type_scale {
    ($($token:ident => $field:ident: ($role:ident, $size:expr, $height:expr, $weight:expr, $tracking:expr, $emphasized:expr, $baseline:ident, $emph:ident)),+ $(,)?) => {
        /// Material 3 Expressive type scale (baseline and emphasized roles).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
        pub enum TypographyToken {
            $(#[doc = concat!("Material `", stringify!($token), "` style.")] $token,)+
        }

        impl TypographyToken {
            /// Whether this token uses the expressive emphasized weight.
            pub const fn is_emphasized(self) -> bool {
                match self {
                    $(Self::$token => $emphasized,)+
                }
            }

            /// Whether this token uses the brand font family (Display, Headline, and TitleLarge).
            pub const fn is_brand(self) -> bool {
                match self {
                    $(Self::$token => matches!(FontRole::$role, FontRole::Brand),)+
                }
            }

            /// The emphasized twin of this token.
            pub const fn emphasized(self) -> Self {
                match self {
                    $(Self::$token => Self::$emph,)+
                }
            }

            /// The baseline twin of this token.
            pub const fn baseline(self) -> Self {
                match self {
                    $(Self::$token => Self::$baseline,)+
                }
            }
        }

        /// Scoped font families and replacements for individual text styles.
        #[derive(Debug, Clone, Default, PartialEq, JsObject)]
        #[prop(exact)]
        pub struct Typography {
            /// Font family for Display, Headline, and TitleLarge roles; falls back to `plain_font`.
            pub brand_font: Option<SharedString>,
            /// Font family for TitleMedium, TitleSmall, Body, and Label roles, and default inherited text.
            pub plain_font: Option<SharedString>,
            $(#[doc = concat!("Replace `", stringify!($token), "`.")] pub $field: Option<TextStyle>,)+
        }

        impl Typography {
            pub(super) fn merge(&mut self, patch: Self) {
                self.brand_font = patch.brand_font.or_else(|| self.brand_font.take());
                self.plain_font = patch.plain_font.or_else(|| self.plain_font.take());
                $(self.$field = patch.$field.or_else(|| self.$field.take());)+
            }

            fn family_for(&self, token: TypographyToken) -> Option<SharedString> {
                if token.is_brand() {
                    self.brand_font.clone().or_else(|| self.plain_font.clone())
                } else {
                    self.plain_font.clone()
                }
            }

            /// Resolve a role using the Material 3 Expressive type scale.
            pub fn resolve(&self, token: TypographyToken) -> TextStyle {
                let family = self.family_for(token);
                match token {
                    $(TypographyToken::$token => match &self.$field {
                        Some(custom) => TextStyle {
                            font_family: custom.font_family.clone().or(family),
                            ..custom.clone()
                        },
                        None => TextStyle {
                            font_size: $size,
                            line_height: $height,
                            font_weight: $weight,
                            letter_spacing: $tracking,
                            font_family: family,
                        },
                    },)+
                }
            }
        }
    };
}

enum FontRole {
    Brand,
    Plain,
}

// AndroidX Material 3 Expressive TypeScaleTokens:
// role (Brand/Plain), size, line height, weight, tracking, is_emphasized, baseline twin, emphasized twin.
type_scale! {
    DisplayLarge => display_large: (Brand, 57.0, 64.0, 400, -0.25, false, DisplayLarge, DisplayLargeEmphasized),
    DisplayMedium => display_medium: (Brand, 45.0, 52.0, 400, 0.0, false, DisplayMedium, DisplayMediumEmphasized),
    DisplaySmall => display_small: (Brand, 36.0, 44.0, 400, 0.0, false, DisplaySmall, DisplaySmallEmphasized),
    HeadlineLarge => headline_large: (Brand, 32.0, 40.0, 400, 0.0, false, HeadlineLarge, HeadlineLargeEmphasized),
    HeadlineMedium => headline_medium: (Brand, 28.0, 36.0, 400, 0.0, false, HeadlineMedium, HeadlineMediumEmphasized),
    HeadlineSmall => headline_small: (Brand, 24.0, 32.0, 400, 0.0, false, HeadlineSmall, HeadlineSmallEmphasized),
    TitleLarge => title_large: (Brand, 22.0, 28.0, 400, 0.0, false, TitleLarge, TitleLargeEmphasized),
    TitleMedium => title_medium: (Plain, 16.0, 24.0, 500, 0.15, false, TitleMedium, TitleMediumEmphasized),
    TitleSmall => title_small: (Plain, 14.0, 20.0, 500, 0.1, false, TitleSmall, TitleSmallEmphasized),
    BodyLarge => body_large: (Plain, 16.0, 24.0, 400, 0.5, false, BodyLarge, BodyLargeEmphasized),
    BodyMedium => body_medium: (Plain, 14.0, 20.0, 400, 0.25, false, BodyMedium, BodyMediumEmphasized),
    BodySmall => body_small: (Plain, 12.0, 16.0, 400, 0.4, false, BodySmall, BodySmallEmphasized),
    LabelLarge => label_large: (Plain, 14.0, 20.0, 500, 0.1, false, LabelLarge, LabelLargeEmphasized),
    LabelMedium => label_medium: (Plain, 12.0, 16.0, 500, 0.5, false, LabelMedium, LabelMediumEmphasized),
    LabelSmall => label_small: (Plain, 11.0, 16.0, 500, 0.5, false, LabelSmall, LabelSmallEmphasized),
    DisplayLargeEmphasized => display_large_emphasized: (Brand, 57.0, 64.0, 500, -0.25, true, DisplayLarge, DisplayLargeEmphasized),
    DisplayMediumEmphasized => display_medium_emphasized: (Brand, 45.0, 52.0, 500, 0.0, true, DisplayMedium, DisplayMediumEmphasized),
    DisplaySmallEmphasized => display_small_emphasized: (Brand, 36.0, 44.0, 500, 0.0, true, DisplaySmall, DisplaySmallEmphasized),
    HeadlineLargeEmphasized => headline_large_emphasized: (Brand, 32.0, 40.0, 500, 0.0, true, HeadlineLarge, HeadlineLargeEmphasized),
    HeadlineMediumEmphasized => headline_medium_emphasized: (Brand, 28.0, 36.0, 500, 0.0, true, HeadlineMedium, HeadlineMediumEmphasized),
    HeadlineSmallEmphasized => headline_small_emphasized: (Brand, 24.0, 32.0, 500, 0.0, true, HeadlineSmall, HeadlineSmallEmphasized),
    TitleLargeEmphasized => title_large_emphasized: (Brand, 22.0, 28.0, 500, 0.0, true, TitleLarge, TitleLargeEmphasized),
    TitleMediumEmphasized => title_medium_emphasized: (Plain, 16.0, 24.0, 700, 0.15, true, TitleMedium, TitleMediumEmphasized),
    TitleSmallEmphasized => title_small_emphasized: (Plain, 14.0, 20.0, 700, 0.1, true, TitleSmall, TitleSmallEmphasized),
    BodyLargeEmphasized => body_large_emphasized: (Plain, 16.0, 24.0, 500, 0.5, true, BodyLarge, BodyLargeEmphasized),
    BodyMediumEmphasized => body_medium_emphasized: (Plain, 14.0, 20.0, 500, 0.25, true, BodyMedium, BodyMediumEmphasized),
    BodySmallEmphasized => body_small_emphasized: (Plain, 12.0, 16.0, 500, 0.4, true, BodySmall, BodySmallEmphasized),
    LabelLargeEmphasized => label_large_emphasized: (Plain, 14.0, 20.0, 700, 0.1, true, LabelLarge, LabelLargeEmphasized),
    LabelMediumEmphasized => label_medium_emphasized: (Plain, 12.0, 16.0, 700, 0.5, true, LabelMedium, LabelMediumEmphasized),
    LabelSmallEmphasized => label_small_emphasized: (Plain, 11.0, 16.0, 700, 0.5, true, LabelSmall, LabelSmallEmphasized),
}
