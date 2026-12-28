use std::collections::BTreeMap;

use nsh_core::{
    FontVariationSettings,
    element::{
        DECLARATIONS, JsHost, JsIn, JsKind, JsOwned, JsValue, PropError, Style, StyleRefinement,
        TsTypes,
    },
    prelude::*,
};

/// Visual appearance used when resolving theme-aware font variations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAppearance {
    /// Standard light surface.
    Light,
    /// Dark surface (applies `dark_grade_offset` when configured).
    Dark,
}

/// Interactive emphasis state used when resolving font variations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEmphasis {
    /// Default resting state.
    Resting,
    /// Selected or active state (applies `selected_grade` when configured).
    Selected,
}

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
    /// Optional CSS `font-variation-settings` string (e.g. `"'GRAD' 50, 'opsz' 16"` or `"normal"`).
    pub font_variation_settings: Option<SharedString>,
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
                   fontFamily?: string;\n  \
                   /** Optional CSS font-variation-settings string (e.g. \"'GRAD' 50, 'opsz' 16\" or \"normal\"). */\n  \
                   fontVariationSettings?: string;\n\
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
                "fontVariationSettings",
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
        let font_variation_field = value.field("fontVariationSettings")?;
        let font_variation_settings = if matches!(
            font_variation_field.get().kind(),
            JsKind::Undefined | JsKind::Null
        ) {
            None
        } else {
            Some(SharedString::from_js(font_variation_field.get())?)
        };
        Ok(Self {
            font_size,
            line_height,
            font_weight,
            letter_spacing,
            font_family,
            font_variation_settings,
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
        if let Some(variations) = &self.font_variation_settings {
            host.set_field(
                object,
                "fontVariationSettings",
                variations.to_js(host)?.into_raw(),
            )?;
        }
        Ok(owned)
    }
}

impl TextStyle {
    /// Apply this typography role's size/weight/tracking metrics without pinning `font_family`
    /// (for non-reactive `FnOnce` part-style setters so `font_family` still inherits reactively from `ThemeProvider`).
    pub(crate) fn apply_metrics(&self, style: StyleRefinement) -> StyleRefinement {
        style
            .text_size(px(self.font_size))
            .line_height(px(self.line_height))
            .font_weight(FontWeight(self.font_weight))
            .letter_spacing(px(self.letter_spacing))
    }

    /// Apply this typography role's metrics onto an existing [`StyleRefinement`].
    pub(crate) fn apply(&self, mut style: StyleRefinement) -> StyleRefinement {
        style = self.apply_metrics(style);
        if let Some(family) = &self.font_family {
            style = style.font_family(family.clone());
        }
        if let Some(variations) = &self.font_variation_settings {
            style = style.font_variation_settings(variations.clone());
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

        /// Scoped font families, variable font hooks, and replacements for individual text styles.
        #[derive(Debug, Clone, Default, PartialEq, JsObject)]
        #[prop(exact)]
        pub struct Typography {
            /// Font family for Display, Headline, and TitleLarge roles; falls back to `plain_font`.
            pub brand_font: Option<SharedString>,
            /// Font family for TitleMedium, TitleSmall, Body, and Label roles, and default inherited text.
            pub plain_font: Option<SharedString>,
            /// Automatically align the OpenType `opsz` axis to each token's `font_size`.
            pub auto_opsz: Option<bool>,
            /// Extra `GRAD` axis delta applied to selected/active labels in navigation and selection controls.
            pub selected_grade: Option<f32>,
            /// `GRAD` axis offset (for example `-25`) applied in dark mode to counter halation.
            pub dark_grade_offset: Option<f32>,
            $(#[doc = concat!("Replace `", stringify!($token), "`.")] pub $field: Option<TextStyle>,)+
        }

        impl Typography {
            pub(super) fn merge(&mut self, patch: Self) {
                self.brand_font = patch.brand_font.or_else(|| self.brand_font.take());
                self.plain_font = patch.plain_font.or_else(|| self.plain_font.take());
                self.auto_opsz = patch.auto_opsz.or(self.auto_opsz);
                self.selected_grade = patch.selected_grade.or(self.selected_grade);
                self.dark_grade_offset = patch.dark_grade_offset.or(self.dark_grade_offset);
                $(self.$field = patch.$field.or_else(|| self.$field.take());)+
            }

            fn family_for(&self, token: TypographyToken) -> Option<SharedString> {
                if token.is_brand() {
                    self.brand_font.clone().or_else(|| self.plain_font.clone())
                } else {
                    self.plain_font.clone()
                }
            }

            /// Resolve inherited root `font-variation-settings` for plain text inside a `ThemeProvider`.
            pub(crate) fn inherited_variation_settings(
                &self,
                appearance: TextAppearance,
            ) -> Option<SharedString> {
                let offset = match appearance {
                    TextAppearance::Dark => self.dark_grade_offset.unwrap_or(0.0),
                    TextAppearance::Light => 0.0,
                };
                if offset.is_finite() && offset != 0.0 {
                    Some(format_axis_entries([(*b"GRAD", offset)]))
                } else {
                    None
                }
            }

            /// Resolve a role using the Material 3 Expressive type scale in light resting state.
            pub fn resolve(&self, token: TypographyToken) -> TextStyle {
                self.resolve_in(token, TextAppearance::Light, TextEmphasis::Resting)
            }

            /// Resolve a role with appearance-aware dark `GRAD` compensation and interactive `GRAD` emphasis.
            pub fn resolve_in(
                &self,
                token: TypographyToken,
                appearance: TextAppearance,
                emphasis: TextEmphasis,
            ) -> TextStyle {
                let family = self.family_for(token);
                let mut resolved = match token {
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
                            font_variation_settings: None,
                        },
                    },)+
                };
                let dark_offset = match appearance {
                    TextAppearance::Dark => self.dark_grade_offset.unwrap_or(0.0),
                    TextAppearance::Light => 0.0,
                };
                let selected_delta = match emphasis {
                    TextEmphasis::Selected => self.selected_grade.unwrap_or(0.0),
                    TextEmphasis::Resting => 0.0,
                };
                resolved.font_variation_settings = merge_variation_settings(
                    resolved.font_size,
                    self.auto_opsz.unwrap_or(false),
                    resolved.font_variation_settings.as_ref(),
                    dark_offset + selected_delta,
                );
                resolved
            }

            /// Composable preset enabling optical sizing (`opsz`) for variable fonts such as Inter or SF Pro.
            pub fn optical(font_family: impl Into<SharedString>) -> Self {
                Self {
                    plain_font: Some(font_family.into()),
                    auto_opsz: Some(true),
                    ..Self::default()
                }
            }

            /// Composable preset tuned for Roboto Flex (`opsz`, zero-CLS selected `GRAD`, and dark-mode `GRAD` compensation).
            pub fn roboto_flex(font_family: impl Into<SharedString>) -> Self {
                Self {
                    plain_font: Some(font_family.into()),
                    auto_opsz: Some(true),
                    selected_grade: Some(50.0),
                    dark_grade_offset: Some(-25.0),
                    ..Self::default()
                }
            }

            /// Composable preset tuned for Google Sans Flex (adds `ROND` on emphasized brand roles on top of `roboto_flex`).
            pub fn google_sans_flex(font_family: impl Into<SharedString>) -> Self {
                let mut typography = Self::roboto_flex(font_family);
                let baseline = Self::default();
                let round = |token: TypographyToken| -> TextStyle {
                    let mut style = baseline.resolve(token);
                    style.font_variation_settings = Some(SharedString::from("\"ROND\" 100"));
                    style
                };
                typography.display_large_emphasized = Some(round(TypographyToken::DisplayLargeEmphasized));
                typography.display_medium_emphasized = Some(round(TypographyToken::DisplayMediumEmphasized));
                typography.display_small_emphasized = Some(round(TypographyToken::DisplaySmallEmphasized));
                typography.headline_large_emphasized = Some(round(TypographyToken::HeadlineLargeEmphasized));
                typography.headline_medium_emphasized = Some(round(TypographyToken::HeadlineMediumEmphasized));
                typography.headline_small_emphasized = Some(round(TypographyToken::HeadlineSmallEmphasized));
                typography.title_large_emphasized = Some(round(TypographyToken::TitleLargeEmphasized));
                typography
            }
        }
    };
}

enum FontRole {
    Brand,
    Plain,
}

fn format_axis_entries(entries: impl IntoIterator<Item = ([u8; 4], f32)>) -> SharedString {
    let mut parts = Vec::new();
    for (tag, value) in entries {
        let normalized = value + 0.0;
        let tag_str = std::str::from_utf8(&tag).unwrap_or("????");
        parts.push(format!("\"{tag_str}\" {normalized}"));
    }
    SharedString::from(parts.join(", "))
}

fn merge_variation_settings(
    font_size: f32,
    auto_opsz: bool,
    explicit: Option<&SharedString>,
    grade_delta: f32,
) -> Option<SharedString> {
    let has_grade_delta = grade_delta.is_finite() && grade_delta != 0.0;
    if let Some(raw) = explicit
        && raw.trim().eq_ignore_ascii_case("normal")
    {
        return if has_grade_delta {
            Some(format_axis_entries([(*b"GRAD", grade_delta)]))
        } else {
            Some(SharedString::from("normal"))
        };
    }

    let mut axes = BTreeMap::<[u8; 4], f32>::new();
    if auto_opsz && font_size.is_finite() {
        axes.insert(*b"opsz", font_size);
    }
    if let Some(raw) = explicit {
        if let Some(parsed) = FontVariationSettings::parse(raw) {
            for &(tag, value) in parsed.axes() {
                axes.insert(tag, value);
            }
        } else if axes.is_empty() && !has_grade_delta {
            return Some(raw.clone());
        }
    }
    if has_grade_delta {
        *axes.entry(*b"GRAD").or_insert(0.0) += grade_delta;
    }

    if axes.is_empty() {
        None
    } else {
        Some(format_axis_entries(axes))
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_font_axes_merge_and_presets() {
        let default_style = Typography::default().resolve(TypographyToken::BodyMedium);
        assert_eq!(default_style.font_variation_settings, None);

        let optical = Typography::optical("Inter");
        let title = optical.resolve(TypographyToken::TitleLarge);
        assert_eq!(title.font_family.as_deref(), Some("Inter"));
        assert_eq!(
            title.font_variation_settings.as_deref(),
            Some("\"opsz\" 22")
        );

        let roboto = Typography::roboto_flex("Roboto Flex");
        let dark_selected = roboto.resolve_in(
            TypographyToken::LabelLarge,
            TextAppearance::Dark,
            TextEmphasis::Selected,
        );
        assert_eq!(
            dark_selected.font_variation_settings.as_deref(),
            Some("\"GRAD\" 25, \"opsz\" 14")
        );

        let gsf = Typography::google_sans_flex("Google Sans Flex");
        let hero = gsf.resolve_in(
            TypographyToken::DisplayLargeEmphasized,
            TextAppearance::Light,
            TextEmphasis::Resting,
        );
        assert_eq!(
            hero.font_variation_settings.as_deref(),
            Some("\"ROND\" 100, \"opsz\" 57")
        );

        let mut reset_typo = Typography::roboto_flex("Roboto Flex");
        let mut custom = Typography::default().resolve(TypographyToken::BodyMedium);
        custom.font_variation_settings = Some(SharedString::from("normal"));
        reset_typo.body_medium = Some(custom);
        assert_eq!(
            reset_typo
                .resolve_in(
                    TypographyToken::BodyMedium,
                    TextAppearance::Light,
                    TextEmphasis::Resting,
                )
                .font_variation_settings
                .as_deref(),
            Some("normal")
        );
    }
}
