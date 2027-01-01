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

pub use components::app_bar::{
    AppBar, AppBarProps, AppBarVariant, SearchAppBar, SearchAppBarProps, app_bar, search_app_bar,
};
pub use components::avatar::{
    Avatar, AvatarEvent, AvatarProps, AvatarSize, AvatarTone, avatar,
};
pub use components::badge::{Badge, BadgeProps, badge};
pub use components::button::{
    Button, ButtonEvent, ButtonProps, ButtonShape, ButtonSize, ButtonVariant, IconButton,
    IconButtonProps, IconButtonWidth, button, icon_button,
};
pub use components::button_group::{
    ButtonGroup, ButtonGroupItem, ButtonGroupItemProps, ButtonGroupProps, ButtonGroupVariant,
    button_group, button_group_item,
};
pub use components::card::{Card, CardProps, CardVariant, card};
pub use components::carousel::{
    Carousel, CarouselEvent, CarouselItem, CarouselItemProps, CarouselOrientation, CarouselProps,
    CarouselVariant, carousel, carousel_item,
};
pub use components::checkbox::{Checkbox, CheckboxEvent, CheckboxProps, checkbox};
pub use components::chip::{Chip, ChipEvent, ChipProps, ChipVariant, chip};
pub use components::combobox::{Combobox, ComboboxEvent, ComboboxProps, combobox};
pub use components::dialog::{Dialog, DialogEvent, DialogProps, DialogVariant, dialog};
pub use components::divider::{Divider, DividerInset, DividerOrientation, DividerProps, divider};
pub use components::fab::{
    ExtendedFab, ExtendedFabProps, Fab, FabMenu, FabMenuEvent, FabMenuItem, FabMenuItemProps,
    FabMenuProps, FabProps, FabSize, FabVariant, extended_fab, fab, fab_menu, fab_menu_item,
};
pub use components::list::{
    List, ListItem, ListItemProps, ListProps, ListVariant, list, list_item,
};
pub use components::loading_indicator::{
    ContainedLoadingIndicator, LoadingIndicator, LoadingIndicatorProps, contained_loading_indicator,
    loading_indicator,
};
pub use components::menu::{
    ContextMenu, ContextMenuProps, Menu, MenuColor, MenuDivider, MenuDividerProps, MenuEvent,
    MenuGroup, MenuGroupProps, MenuItem, MenuItemEvent, MenuItemProps, MenuProps, Submenu,
    SubmenuEvent, SubmenuProps, context_menu, menu, menu_divider, menu_group, menu_item, submenu,
};
pub use components::navigation_bar::{
    NavigationBar, NavigationBarItem, NavigationBarItemProps, NavigationBarLayout,
    NavigationBarProps, navigation_bar, navigation_bar_item,
};
pub use components::navigation_rail::{
    NavigationRail, NavigationRailArrangement, NavigationRailEvent, NavigationRailItem,
    NavigationRailItemProps, NavigationRailProps, NavigationRailSection,
    NavigationRailSectionProps, navigation_rail, navigation_rail_item, navigation_rail_section,
};
pub use components::pickers::{
    DatePicker, DatePickerDialog, DatePickerDialogProps, DatePickerEvent, DatePickerMode,
    DatePickerPopover, DatePickerPopoverProps, DatePickerProps, PickerDialogEvent, TimePicker,
    TimePickerDialog, TimePickerDialogProps, TimePickerEvent, TimePickerMode, TimePickerPopover,
    TimePickerPopoverProps, TimePickerProps, date_picker, date_picker_dialog, date_picker_popover,
    time_picker, time_picker_dialog, time_picker_popover,
};
pub use components::progress_indicator::{
    CircularProgressIndicator, CircularProgressIndicatorProps, LinearProgressIndicator,
    LinearProgressIndicatorProps, circular_progress_indicator, linear_progress_indicator,
};
pub use components::refresh_indicator::{
    RefreshIndicator, RefreshIndicatorEvent, RefreshIndicatorProps, refresh_indicator,
};
pub use components::radio::{
    RadioButton, RadioButtonEvent, RadioButtonProps, RadioGroup, RadioGroupProps, radio_button,
    radio_group,
};
pub use components::search::{
    SearchBar, SearchBarProps, SearchEvent, SearchView, SearchViewProps, SearchViewVariant,
    search_bar, search_view,
};
pub use components::select::{
    Select, SelectEvent, SelectItemContext, SelectOption, SelectProps, select,
};
pub use components::shape_view::{Shape, ShapeProps, shape};
pub use components::sheet::{
    BottomSheet, BottomSheetEvent, BottomSheetProps, SheetDetent, SheetEvent, SideSheet,
    SideSheetProps, bottom_sheet, side_sheet,
};
pub use components::sidebar::{
    Sidebar, SidebarGroup, SidebarGroupProps, SidebarItem, SidebarItemProps, SidebarProps, sidebar,
    sidebar_group, sidebar_item,
};
pub use components::slider::{Slider, SliderEvent, SliderProps, SliderSize, slider};
pub use components::snackbar::{
    Snackbar, SnackbarEvent, SnackbarHost, SnackbarHostApi, SnackbarHostEvent, SnackbarHostProps,
    SnackbarOptions, SnackbarPlacement, SnackbarProps, SnackbarTone, snackbar, snackbar_host,
};
pub use components::split_button::{SplitButton, SplitButtonEvent, SplitButtonProps, split_button};
pub use components::switch::{Switch, SwitchEvent, SwitchProps, switch};
pub use components::tabs::{Tab, TabProps, Tabs, TabsProps, TabsVariant, tab, tabs};
pub use components::text_field::{
    TextField, TextFieldEvent, TextFieldProps, TextFieldSize, TextFieldVariant, text_field,
};
pub use nsh_base::AvatarStatus;
pub use nsh_core::{AutoCapitalize, KeyboardType, ReturnKeyType};
pub use components::theme_reveal::{
    ThemeReveal, ThemeRevealProps, ThemeToggleButton, ThemeToggleButtonProps, theme_reveal,
    theme_toggle_button,
};
pub use components::toolbar::{
    Toolbar, ToolbarColor, ToolbarProps, ToolbarVariant, toolbar,
};
pub use components::tooltip::{Tooltip, TooltipProps, tooltip};
pub use icon::{Icon, IconColor, IconProps, MaterialSymbol, draw};
pub use shape::{MaterialShape, SpinnerShape};
use nsh_core::prelude::{Registry, native_module};

/// Components exported to TSX as `nsh-m3`.
#[native_module("nsh-m3")]
fn native(registry: &mut Registry) {
    registry
        .register::<AppBar>()
        .register::<SearchAppBar>()
        .register::<Avatar>()
        .register::<Badge>()
        .register::<BottomSheet>()
        .register::<Dialog>()
        .register::<Icon>()
        .register::<LoadingIndicator>()
        .register::<ContainedLoadingIndicator>()
        .register::<LinearProgressIndicator>()
        .register::<CircularProgressIndicator>()
        .register::<RefreshIndicator>()
        .register::<Shape>()
        .register::<Menu>()
        .register::<MenuGroup>()
        .register::<MenuItem>()
        .register::<MenuDivider>()
        .register::<Submenu>()
        .register::<ContextMenu>()
        .register::<Button>()
        .register::<IconButton>()
        .register::<ButtonGroup>()
        .register::<ButtonGroupItem>()
        .register::<SplitButton>()
        .register::<Fab>()
        .register::<ExtendedFab>()
        .register::<FabMenu>()
        .register::<FabMenuItem>()
        .register::<Toolbar>()
        .register::<Card>()
        .register::<Carousel>()
        .register::<CarouselItem>()
        .register::<Checkbox>()
        .register::<Chip>()
        .register::<Combobox>()
        .register::<DatePicker>()
        .register::<DatePickerDialog>()
        .register::<DatePickerPopover>()
        .register::<Divider>()
        .register::<List>()
        .register::<ListItem>()
        .register::<NavigationBar>()
        .register::<NavigationBarItem>()
        .register::<NavigationRail>()
        .register::<NavigationRailItem>()
        .register::<NavigationRailSection>()
        .register::<RadioGroup>()
        .register::<RadioButton>()
        .register::<SearchBar>()
        .register::<SearchView>()
        .register::<Select>()
        .register::<SideSheet>()
        .register::<Sidebar>()
        .register::<SidebarGroup>()
        .register::<SidebarItem>()
        .register::<Slider>()
        .register::<Snackbar>()
        .register::<SnackbarHost>()
        .register::<Switch>()
        .register::<Tab>()
        .register::<Tabs>()
        .register::<TextField>()
        .register::<ThemeReveal>()
        .register::<ThemeToggleButton>()
        .register::<TimePicker>()
        .register::<TimePickerDialog>()
        .register::<TimePickerPopover>()
        .register::<Tooltip>()
        .register::<theme::ThemeProvider>()
        .module::<theme::M3>();
}

/// Access to the complete Material Symbols SVG catalog.
pub use md_icons as material_symbols;
