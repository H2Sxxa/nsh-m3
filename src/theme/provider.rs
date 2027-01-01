use std::rc::Rc;

use nsh_core::{
    Color,
    element::{Style, StyleRefinement},
    prelude::*,
};

use super::{
    ColorOverrides, ColorRole, ColorScheme, ComponentDefaults, Design, M3Theme, MotionConfig,
    MotionToken, SchemeVariant, Shapes, TextAppearance, Theme, ThemeOptions, Typography,
};

// Share the app palette across controls outside a local provider.
struct AppTheme(Memo<Rc<Theme>>);

impl Default for AppTheme {
    fn default() -> Self {
        Self(computed(|| Rc::new(Theme::from_app(&tokens()))))
    }
}

fn app_theme() -> Memo<Rc<Theme>> {
    global::<AppTheme>().with(|app| app.0)
}

/// Read the nearest provider or the app theme in a reactive style.
pub fn theme() -> Rc<Theme> {
    use_context::<Memo<Rc<Theme>>>()
        .unwrap_or_else(app_theme)
        .get()
}

/// Options for a scoped theme.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeProviderProps {
    /// Generate a new palette before applying any local theme colors.
    #[prop(default)]
    pub seed: Prop<Option<Color>>,
    /// Palette style. Defaults to tonal spot when generating a palette.
    pub scheme: Prop<Option<SchemeVariant>>,
    /// Contrast between -1 and 1. Defaults to 0 when generating a palette.
    pub contrast: Prop<Option<f64>>,
    /// Exact role colors, applied after palette generation or inheritance.
    pub colors: Prop<Option<ColorOverrides>>,
    /// Local `m3-*` colors. Without a seed, unspecified roles inherit from the enclosing theme.
    pub theme: Prop<Option<M3Theme>>,
    /// Background role for the provider's own surface, `surface` by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Custom corner scale.
    pub shapes: Prop<Option<Shapes>>,
    /// Scoped motion scheme, spring overrides and reduced-motion preference.
    pub motion: Prop<Option<MotionConfig>>,
    /// Replacements for Material type roles.
    pub typography: Prop<Option<Typography>>,
    /// Defaults for controls inside this scope.
    pub components: Prop<Option<ComponentDefaults>>,
    /// Draw custom content with the scoped colors for the current appearance, before children.
    pub render: Prop<Option<Renderer<ColorScheme>>>,
    /// Controls that share this theme.
    pub children: Prop<Children>,
}

#[derive(Clone, Default, PartialEq)]
struct LocalOverrides {
    palette: Option<Rc<Theme>>,
    colors: Option<ColorOverrides>,
    design: Design,
}

/// Methods on an individual theme provider.
pub struct ThemeProviderApi {
    overrides: Signal<LocalOverrides>,
}

#[methods]
impl ThemeProviderApi {
    /// Patch colors and design defaults, generate a palette, or pass `null` to resume the provider props.
    pub fn set_theme(&self, options: Option<ThemeOptions>) {
        let Some(options) = options else {
            self.overrides.set(LocalOverrides::default());
            return;
        };
        let generate = options.seed.is_some()
            || options.scheme.is_some()
            || options.contrast.is_some()
            || (options.colors.is_none()
                && options.shapes.is_none()
                && options.motion.is_none()
                && options.typography.is_none()
                && options.components.is_none());
        let palette = generate.then(|| Rc::new(options.palette()));
        self.overrides.update(|local| {
            if let Some(palette) = palette {
                local.palette = Some(palette);
                local.colors = None;
            }
            if let Some(colors) = options.colors {
                local.colors.get_or_insert_default().merge(colors);
            }
            local.design.apply(
                options.shapes,
                options.motion,
                options.typography,
                options.components,
            );
        });
    }
}

/// Provide a themed surface, inheriting its foreground into child text.
#[component(methods = ThemeProviderApi)]
pub fn ThemeProvider(props: ThemeProviderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    // Capture the enclosing scope before installing our own context.
    let parent = use_context::<Memo<Rc<Theme>>>();
    let overrides = signal(LocalOverrides::default());
    cx.methods(ThemeProviderApi { overrides });
    let parent_design = use_context::<Memo<Design>>();
    let settings = computed(move || {
        let mut design = parent_design.map(|parent| parent.get()).unwrap_or_default();
        props.theme.with(|local| {
            if let Some(local) = local {
                design.apply(
                    local.shapes,
                    local.motion,
                    local.typography.clone(),
                    local.components,
                );
            }
        });
        design.apply(
            props.shapes.get(),
            props.motion.get(),
            props.typography.get(),
            props.components.get(),
        );
        overrides.with(|local| {
            let patch = &local.design;
            design.apply(
                Some(patch.shapes),
                Some(patch.motion),
                Some(patch.typography.clone()),
                Some(patch.components),
            );
        });
        design.dark_mode = design.typography.dark_grade_offset.is_some() && dark();
        design
    });
    provide_context(settings);
    // Palette and typography changes must not restart animation effects.
    provide_context(computed(move || settings.with(|design| design.motion)));
    let configured = computed(move || {
        let seed = props.seed.get();
        let scheme = props.scheme.get();
        let contrast = props.contrast.get();
        let generated = seed.is_some() || scheme.is_some() || contrast.is_some();
        props.theme.with(|local| {
            props.colors.with(|color_overrides| {
                if !generated && local.is_none() && color_overrides.is_none() {
                    return parent.unwrap_or_else(app_theme).get();
                }
                let mut palette = match seed {
                    Some(seed) => Theme::from_seed(
                        seed,
                        scheme.unwrap_or_default(),
                        contrast.unwrap_or_default(),
                    ),
                    None if generated => Theme::from_system(
                        scheme.unwrap_or_default(),
                        contrast.unwrap_or_default(),
                    ),
                    None => (*parent.unwrap_or_else(app_theme).get()).clone(),
                };
                if let Some(local) = local {
                    palette.light.apply_vars(&local.css_vars.light);
                    palette.dark.apply_vars(&local.css_vars.dark);
                }
                if let Some(color_overrides) = color_overrides {
                    color_overrides.apply(&mut palette);
                }
                Rc::new(palette)
            })
        })
    });
    let colors = computed(move || {
        overrides.with(|local| {
            let mut palette = local.palette.clone().unwrap_or_else(|| configured.get());
            if let Some(colors) = &local.colors {
                colors.apply(Rc::make_mut(&mut palette));
            }
            palette
        })
    });
    provide_context(colors);
    view()
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .bg(move || {
            let palette = colors.get();
            match props.container_color.get() {
                Some(role) => role.resolve_in(&palette),
                None => palette.adaptive(|c| c.surface),
            }
        })
        .text_color(move || colors.get().adaptive(|c| c.on_surface))
        .state_inline_style(move || {
            settings.with(|design| {
                let mut style = StyleRefinement::default();
                let mut changed = false;
                if let Some(family) = &design.typography.plain_font {
                    style = style.font_family(family.clone());
                    changed = true;
                }
                let appearance = if design.dark_mode {
                    TextAppearance::Dark
                } else {
                    TextAppearance::Light
                };
                if let Some(variations) = design.typography.inherited_variation_settings(appearance)
                {
                    style = style.font_variation_settings(variations);
                    changed = true;
                }
                if changed {
                    style.into()
                } else {
                    Style::default()
                }
            })
        })
        .child(dynamic(move || {
            let render = props.render.get()?;
            let palette = colors.get();
            let current = if dark() {
                &palette.dark
            } else {
                &palette.light
            };
            Some(render.render("colors", current.clone()))
        }))
        .child(props.children)
}
