use std::collections::BTreeMap;

use nsh_core::{
    Color,
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes},
};

/// Exact role colors. An omitted appearance keeps its previous color.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColorOverride {
    /// Replacement in light mode.
    pub light: Option<Color>,
    /// Replacement in dark mode.
    pub dark: Option<Color>,
}

impl From<Color> for ColorOverride {
    fn from(color: Color) -> Self {
        Self {
            light: Some(color),
            dark: Some(color),
        }
    }
}

impl JsValue for ColorOverride {
    fn ts_type(_: &mut TsTypes) -> String {
        "string | { light: string; dark?: string } | { dark: string; light?: string }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(css) = value.as_string() {
            return Color::parse(&css)
                .map(Self::from)
                .ok_or_else(|| value.expected("a color"));
        }
        let mut colors = BTreeMap::<String, Color>::from_js(value)?;
        let light = colors.remove("light");
        let dark = colors.remove("dark");
        if !colors.is_empty() || (light.is_none() && dark.is_none()) {
            return Err(value.expected("a color or an object with light and/or dark colors"));
        }
        Ok(Self { light, dark })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let mut colors = BTreeMap::new();
        if let Some(light) = self.light {
            colors.insert("light".to_owned(), light);
        }
        if let Some(dark) = self.dark {
            colors.insert("dark".to_owned(), dark);
        }
        colors.to_js(host)
    }
}
