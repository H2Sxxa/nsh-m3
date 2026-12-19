//! Material 3 inspired components for Native Shell.
#[forbid(missing_docs)]
#[forbid(unsafe_code)]
mod components;
mod interaction;
pub mod theme;

pub use components::button::{
    Button, ButtonEvent, ButtonProps, ButtonShape, ButtonSize, ButtonVariant, IconButton,
    IconButtonProps, button, icon_button,
};
pub use components::card::{Card, CardProps, CardVariant, card};
use nsh_core::prelude::{Registry, native_module};

/// Components exported to TSX as `nsh-m3`.
#[native_module("nsh-m3")]
fn native(registry: &mut Registry) {
    registry
        .register::<Button>()
        .register::<IconButton>()
        .register::<Card>()
        .register::<theme::ThemeProvider>()
        .module::<theme::M3>();
}
