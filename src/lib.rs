//! Material 3 inspired components for Native Shell.
#[forbid(missing_docs)]
#[forbid(unsafe_code)]
mod components;
mod interaction;
pub mod theme;

pub use components::app_bar::{AppBar, AppBarProps, app_bar};
pub use components::button::{
    Button, ButtonEvent, ButtonProps, ButtonShape, ButtonSize, ButtonVariant, IconButton,
    IconButtonProps, button, icon_button,
};
pub use components::card::{Card, CardProps, CardVariant, card};
pub use components::drawer::{Drawer, DrawerEvent, DrawerProps, drawer};
pub use components::sidebar::{
    Sidebar, SidebarGroup, SidebarGroupProps, SidebarItem, SidebarItemProps, SidebarProps, sidebar,
    sidebar_group, sidebar_item,
};
pub use components::theme_reveal::{
    ThemeReveal, ThemeRevealProps, ThemeToggleButton, ThemeToggleButtonProps, theme_reveal,
    theme_toggle_button,
};
use nsh_core::prelude::{Registry, native_module};

/// Components exported to TSX as `nsh-m3`.
#[native_module("nsh-m3")]
fn native(registry: &mut Registry) {
    registry
        .register::<AppBar>()
        .register::<Drawer>()
        .register::<Button>()
        .register::<IconButton>()
        .register::<Card>()
        .register::<Sidebar>()
        .register::<SidebarGroup>()
        .register::<SidebarItem>()
        .register::<ThemeReveal>()
        .register::<ThemeToggleButton>()
        .register::<theme::ThemeProvider>()
        .module::<theme::M3>();
}
