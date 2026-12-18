//! Material 3 inspired components for Native Shell.

mod button;
mod theme;

pub use button::{Button, ButtonEvent, ButtonProps, ButtonVariant, button};
use nsh_core::prelude::{Registry, native_module};

/// Components exported to TSX as `nsh-m3`.
#[native_module("nsh-m3")]
fn native(registry: &mut Registry) {
    registry.register::<Button>();
}
