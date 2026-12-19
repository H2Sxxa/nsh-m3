use nsh_core::prelude::*;

use super::{Elevation, ShapeToken, Shapes, Typography};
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
}

impl CardDefaults {
    pub(crate) fn merge(&mut self, patch: Self) {
        self.variant = patch.variant.or(self.variant);
        self.elevation = patch.elevation.or(self.elevation);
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
    /// Labeled and custom content buttons.
    pub button: Option<ButtonDefaults>,
    /// Icon-only buttons.
    pub icon_button: Option<ButtonDefaults>,
    /// Card surfaces.
    pub card: Option<CardDefaults>,
}

impl ComponentDefaults {
    pub(super) fn merge(&mut self, patch: Self) {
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

/// Resolved non-color settings shared by a component subtree.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    /// Material corner scale.
    pub shapes: Shapes,
    /// Material text styles.
    pub typography: Typography,
    /// Component-specific settings.
    pub components: ComponentDefaults,
}

impl Design {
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
