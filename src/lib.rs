//! Material 3 inspired components for Native Shell.
mod components;
#[forbid(missing_docs)]
#[forbid(unsafe_code)]
/// Material Symbols and themed icon components.
pub mod icon;
mod interaction;
/// Reusable Material 3 expressive shape geometry.
pub mod shape;
pub mod theme;

pub use components::app_bar::{AppBar, AppBarProps, app_bar};
pub use components::button::{
    Button, ButtonEvent, ButtonProps, ButtonShape, ButtonSize, ButtonVariant, IconButton,
    IconButtonProps, button, icon_button,
};
pub use components::card::{Card, CardProps, CardVariant, card};
pub use components::drawer::{Drawer, DrawerEvent, DrawerProps, drawer};
pub use components::loading_indicator::{
    ContainedLoadingIndicator, LoadingIndicator, LoadingIndicatorProps, contained_loading_indicator,
    loading_indicator,
};
pub use components::menu::{
    Menu, MenuDivider, MenuDividerProps, MenuEvent, MenuItem, MenuItemEvent, MenuItemProps,
    MenuProps, menu, menu_divider, menu_item,
};
pub use components::progress_indicator::{
    CircularProgressIndicator, CircularProgressIndicatorProps, LinearProgressIndicator,
    LinearProgressIndicatorProps, circular_progress_indicator, linear_progress_indicator,
};
pub use components::shape_view::{Shape, ShapeProps, shape};
pub use components::sidebar::{
    Sidebar, SidebarGroup, SidebarGroupProps, SidebarItem, SidebarItemProps, SidebarProps, sidebar,
    sidebar_group, sidebar_item,
};
pub use components::slider::{Slider, SliderEvent, SliderProps, SliderSize, slider};
pub use components::theme_reveal::{
    ThemeReveal, ThemeRevealProps, ThemeToggleButton, ThemeToggleButtonProps, theme_reveal,
    theme_toggle_button,
};
pub use icon::{Icon, IconProps, MaterialSymbol, draw};
pub use shape::{MaterialShape, SpinnerShape};
use nsh_core::prelude::{Registry, native_module};

/// Components exported to TSX as `nsh-m3`.
#[native_module("nsh-m3")]
fn native(registry: &mut Registry) {
    registry
        .register::<AppBar>()
        .register::<Drawer>()
        .register::<Icon>()
        .register::<LoadingIndicator>()
        .register::<ContainedLoadingIndicator>()
        .register::<LinearProgressIndicator>()
        .register::<CircularProgressIndicator>()
        .register::<Shape>()
        .register::<Menu>()
        .register::<MenuItem>()
        .register::<MenuDivider>()
        .register::<Button>()
        .register::<IconButton>()
        .register::<Card>()
        .register::<Sidebar>()
        .register::<SidebarGroup>()
        .register::<SidebarItem>()
        .register::<Slider>()
        .register::<ThemeReveal>()
        .register::<ThemeToggleButton>()
        .register::<theme::ThemeProvider>()
        .module::<theme::M3>();
}

/// Access to the complete Material Symbols SVG catalog.
pub use md_icons as material_symbols;
