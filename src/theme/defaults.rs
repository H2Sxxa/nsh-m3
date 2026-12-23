use nsh_core::prelude::*;

use super::{
    ColorRole, Elevation, ShapeToken, Shapes, TextAppearance, TextEmphasis, TextStyle, Typography,
    TypographyToken,
};
use crate::{ButtonShape, ButtonSize, ButtonVariant, CardVariant};

/// Defaults shared by text and icon buttons, configured separately.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct ButtonDefaults {
    /// Visual emphasis.
    pub variant: Option<ButtonVariant>,
    /// Container and content dimensions.
    pub size: Option<ButtonSize>,
    /// Resting shape preset.
    pub shape: Option<ButtonShape>,
    /// Fixed radius unless a pressed radius is also supplied.
    pub radius: Option<f32>,
    /// Animate a bounded ripple on press. Defaults to true.
    pub ripple: Option<bool>,
    /// Radius during activation.
    pub pressed_radius: Option<f32>,
}

impl ButtonDefaults {
    pub(crate) fn merge(&mut self, patch: Self) {
        self.variant = patch.variant.or(self.variant);
        self.size = patch.size.or(self.size);
        self.ripple = patch.ripple.or(self.ripple);
        if patch.shape.is_some() || patch.radius.is_some() {
            self.radius = patch.radius;
            self.pressed_radius = None;
        }
        self.pressed_radius = patch.pressed_radius.or(self.pressed_radius);
        self.shape = patch.shape.or(self.shape);
    }
}

/// Defaults for card surfaces.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct CardDefaults {
    /// Container treatment.
    pub variant: Option<CardVariant>,
    /// Semantic corner role.
    pub shape: Option<ShapeToken>,
    /// Exact corner radius.
    pub radius: Option<f32>,
    /// Shadow level.
    pub elevation: Option<Elevation>,
    /// Background role overriding the variant's default surface.
    pub container_color: Option<ColorRole>,
}

impl CardDefaults {
    pub(crate) fn merge(&mut self, patch: Self) {
        self.variant = patch.variant.or(self.variant);
        self.elevation = patch.elevation.or(self.elevation);
        self.container_color = patch.container_color.or(self.container_color);
        if patch.shape.is_some() || patch.radius.is_some() {
            self.radius = patch.radius;
        }
        self.shape = patch.shape.or(self.shape);
    }
}

/// Color roles for the top app bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct AppBarDefaults {
    /// Background role.
    pub container_color: Option<ColorRole>,
    /// Title and inherited foreground role.
    pub content_color: Option<ColorRole>,
}

/// Color roles and state layers shared by sidebar components.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct SidebarDefaults {
    /// Background role.
    pub container_color: Option<ColorRole>,
    /// Selected destination background.
    pub active_indicator_color: Option<ColorRole>,
    /// Selected destination icon and label.
    pub active_content_color: Option<ColorRole>,
    /// Opacity of the expanded group heading's state layer, from zero to one.
    pub expanded_opacity: Option<f32>,
}

/// Background and outer corners of a modal drawer.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct DrawerDefaults {
    /// Background role.
    pub container_color: Option<ColorRole>,
    /// Corner role for the exposed edge.
    pub shape: Option<ShapeToken>,
    /// Exact corner radius in logical pixels.
    pub radius: Option<f32>,
}

impl DrawerDefaults {
    pub(crate) fn merge(&mut self, patch: Self) {
        self.container_color = patch.container_color.or(self.container_color);
        if patch.shape.is_some() || patch.radius.is_some() {
            self.radius = patch.radius;
        }
        self.shape = patch.shape.or(self.shape);
    }
}

/// Per-component defaults in the nearest provider.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct ComponentDefaults {
    /// Top app bars.
    pub app_bar: Option<AppBarDefaults>,
    /// Sidebars, groups and destinations.
    pub sidebar: Option<SidebarDefaults>,
    /// Modal drawers.
    pub drawer: Option<DrawerDefaults>,
    /// Labeled and custom content buttons.
    pub button: Option<ButtonDefaults>,
    /// Icon-only buttons.
    pub icon_button: Option<ButtonDefaults>,
    /// Card surfaces.
    pub card: Option<CardDefaults>,
}

impl ComponentDefaults {
    pub(super) fn merge(&mut self, patch: Self) {
        if let Some(bar) = patch.app_bar {
            let current = self.app_bar.get_or_insert_default();
            current.container_color = bar.container_color.or(current.container_color);
            current.content_color = bar.content_color.or(current.content_color);
        }
        if let Some(sidebar) = patch.sidebar {
            let current = self.sidebar.get_or_insert_default();
            current.container_color = sidebar.container_color.or(current.container_color);
            current.active_indicator_color = sidebar
                .active_indicator_color
                .or(current.active_indicator_color);
            current.active_content_color = sidebar
                .active_content_color
                .or(current.active_content_color);
            current.expanded_opacity = sidebar.expanded_opacity.or(current.expanded_opacity);
        }
        if let Some(drawer) = patch.drawer {
            self.drawer.get_or_insert_default().merge(drawer);
        }
        if let Some(button) = patch.button {
            self.button.get_or_insert_default().merge(button);
        }
        if let Some(icon) = patch.icon_button {
            self.icon_button.get_or_insert_default().merge(icon);
        }
        if let Some(card) = patch.card {
            self.card.get_or_insert_default().merge(card);
        }
    }
}

/// Resolved design settings shared by a component subtree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    /// Material corner scale.
    pub shapes: Shapes,
    /// Material text styles.
    pub typography: Typography,
    /// Component-specific settings.
    pub components: ComponentDefaults,
    pub(crate) dark_mode: bool,
}

impl Design {
    fn appearance(&self) -> TextAppearance {
        if self.dark_mode {
            TextAppearance::Dark
        } else {
            TextAppearance::Light
        }
    }

    /// Resolve a Material text role with this scope's appearance and typography hooks.
    pub fn text_style(&self, token: TypographyToken) -> TextStyle {
        self.typography
            .resolve_in(token, self.appearance(), TextEmphasis::Resting)
    }

    /// Resolve a Material text role for a selected/active state, applying `selected_grade` when configured.
    pub fn selected_text_style(&self, token: TypographyToken) -> TextStyle {
        self.typography
            .resolve_in(token, self.appearance(), TextEmphasis::Selected)
    }

    pub(super) fn apply(
        &mut self,
        shapes: Option<Shapes>,
        typography: Option<Typography>,
        components: Option<ComponentDefaults>,
    ) {
        if let Some(shapes) = shapes {
            self.shapes.merge(shapes);
        }
        if let Some(typography) = typography {
            self.typography.merge(typography);
        }
        if let Some(components) = components {
            self.components.merge(components);
        }
    }
}

/// Read design settings reactively without copying the type scale.
pub fn design<T>(read: impl FnOnce(&Design) -> T) -> T {
    match use_context::<Memo<Design>>() {
        Some(scope) => scope.with(read),
        None => read(&Design::default()),
    }
}
