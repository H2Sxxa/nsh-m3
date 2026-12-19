// NSH's PropEnum only supports strings. Keep the TS union, reader and writer
// in sync while preserving the named Rust variants.
macro_rules! numeric_token {
    ($ty:ident, $expected:literal, $valid:expr, $($variant:ident => $name:literal),+ $(,)?) => {
        impl nsh_core::element::JsValue for $ty {
            fn ts_type(types: &mut nsh_core::element::TsTypes) -> String {
                types.declare(stringify!($ty), |_| {
                    let names = [$(stringify!($name)),+].join(" | ");
                    format!("export type {} = {names} | number;", stringify!($ty))
                })
            }

            fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
                if let Some(number) = value.as_number() {
                    let height = number as f32;
                    if height.is_finite() && ($valid)(height) {
                        return Ok(Self::Custom(height));
                    }
                } else {
                    match value.as_string().as_deref() {
                        $(Some($name) => return Ok(Self::$variant),)+
                        _ => {}
                    }
                }
                Err(value.expected($expected))
            }

            fn to_js<'a>(&self, host: &'a dyn nsh_core::element::JsHost)
                -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError>
            {
                let name = match self {
                    $(Self::$variant => $name,)+
                    Self::Custom(height) => return height.to_js(host),
                };
                Ok(nsh_core::element::JsOwned::new(host, host.new_string(name)?))
            }
        }

        impl nsh_core::element::IntoProp<Option<$ty>, $ty> for f32 {
            fn into_prop(self) -> nsh_core::element::Reactive<Option<$ty>> {
                nsh_core::element::Reactive::Static(Some($ty::Custom(self)))
            }
        }
    };
}

pub(crate) use numeric_token;
