//! Material 3 Expressive springs, shared by Rust components and TSX.

use std::collections::BTreeMap;

use nsh_core::{
    element::{JsHost, JsIn, JsOwned, JsValue, PropError, StyleRefinement, TsTypes},
    prelude::*,
};

/// Material motion scheme for spatial and effects springs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MotionScheme {
    /// M3 Expressive default with lively spatial overshoot.
    #[default]
    Expressive,
    /// M3 Standard scheme with calmer, higher-damping spatial springs.
    Standard,
}

/// Unit-mass spring parameters. Omitted fields inherit from the parent or the selected scheme.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpringOverride {
    /// Positive spring stiffness.
    pub stiffness: Option<f32>,
    /// Positive damping ratio; 1 is critically damped.
    pub damping_ratio: Option<f32>,
}

// Reject non-settling springs at the TSX boundary, before an animation starts.
impl JsValue for SpringOverride {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SpringOverride", |_| {
            "export interface SpringOverride { stiffness?: number | null; dampingRatio?: number | null }".into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let mut spring = Self::default();
        for (key, field) in BTreeMap::<String, Option<f32>>::from_js(value)? {
            if let Some(number) = field
                && (!number.is_finite() || number <= 0.0)
            {
                return Err(PropError(format!(
                    "spring {key} must be finite and positive, got {number}"
                )));
            }
            match key.as_str() {
                "stiffness" => spring.stiffness = field,
                "dampingRatio" => spring.damping_ratio = field,
                _ => return Err(PropError(format!("unknown spring field {key}"))),
            }
        }
        Ok(spring)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let mut fields = BTreeMap::new();
        if let Some(stiffness) = self.stiffness {
            fields.insert("stiffness".to_owned(), stiffness);
        }
        if let Some(ratio) = self.damping_ratio {
            fields.insert("dampingRatio".to_owned(), ratio);
        }
        fields.to_js(host)
    }
}

impl SpringOverride {
    fn resolve(self, token: MotionToken, scheme: MotionScheme) -> Spring {
        let (stiffness, ratio) = token.stiffness_and_ratio(scheme);
        Spring::from_stiffness(self.stiffness.unwrap_or(stiffness))
            .damping_ratio(self.damping_ratio.unwrap_or(ratio))
    }

    fn merge(&mut self, patch: Self) {
        self.stiffness = patch.stiffness.or(self.stiffness);
        self.damping_ratio = patch.damping_ratio.or(self.damping_ratio);
    }
}

// Keep token names, theme fields and their resolution in sync.
macro_rules! motion_tokens {
    ($(#[doc = $doc:literal] $token:ident => $field:ident),+ $(,)?) => {
        /// Spatial springs can overshoot. Effects springs settle without bouncing by default.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
        pub enum MotionToken {
            $(#[doc = $doc] $token,)+
        }

        /// Per-token overrides for the spatial and effects springs.
        #[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
        #[prop(exact)]
        pub struct MotionSprings {
            $(#[doc = $doc] pub $field: Option<SpringOverride>,)+
        }

        impl MotionSprings {
            fn merge(&mut self, patch: Self) {
                $(if let Some(value) = patch.$field {
                    self.$field.get_or_insert_default().merge(value);
                })+
            }

            fn overrides(&self, token: MotionToken) -> Option<SpringOverride> {
                match token {
                    $(MotionToken::$token => self.$field,)+
                }
            }
        }
    };
}

motion_tokens! {
    /// Small, quick movements.
    FastSpatial => fast_spatial,
    /// Typical changes in position or bounds.
    DefaultSpatial => default_spatial,
    /// Large movements.
    SlowSpatial => slow_spatial,
    /// Quick changes in color or opacity.
    FastEffects => fast_effects,
    /// Color changes and button shape transitions.
    DefaultEffects => default_effects,
    /// Gradual changes in color or opacity.
    SlowEffects => slow_effects,
}

/// Scoped motion defaults for Material components.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
#[prop(exact)]
pub struct MotionConfig {
    /// Base spring scheme, expressive by default.
    pub scheme: Option<MotionScheme>,
    /// Skip animations in this scope. False never overrides the OS preference.
    pub reduce_motion: Option<bool>,
    /// Override individual spring parameters, inheriting unspecified values.
    pub springs: Option<MotionSprings>,
}

impl MotionConfig {
    pub(super) fn merge(&mut self, patch: Self) {
        self.scheme = patch.scheme.or(self.scheme);
        self.reduce_motion = patch.reduce_motion.or(self.reduce_motion);
        if let Some(springs) = patch.springs {
            self.springs.get_or_insert_default().merge(springs);
        }
    }

    /// Resolve a native spring, applying local overrides to the scheme.
    pub fn spring(&self, token: MotionToken) -> Spring {
        self.springs
            .as_ref()
            .and_then(|springs| springs.overrides(token))
            .unwrap_or_default()
            .resolve(token, self.scheme.unwrap_or_default())
    }
}

/// Capture the nearest provider while constructing a component. The handle remains
/// reactive in effects and can also be used in event and animation frame callbacks.
pub fn motion() -> MotionScope {
    MotionScope(use_context::<Memo<MotionConfig>>())
}

/// A live reference to a component's motion settings.
#[derive(Clone, Copy)]
pub struct MotionScope(Option<Memo<MotionConfig>>);

impl MotionScope {
    /// Whether this scope or the operating system requests reduced motion.
    pub fn reduced(self) -> bool {
        reduce_motion()
            || self
                .0
                .is_some_and(|config| config.with(|m| m.reduce_motion == Some(true)))
    }

    /// Resolve the token against the current scoped configuration.
    pub fn spring(self, token: MotionToken) -> Spring {
        match self.0 {
            Some(config) => config.with(|m| m.spring(token)),
            None => token.spring(),
        }
    }
}

impl MotionToken {
    /// Bind both the transition curve and the reduced-motion policy to the current scope.
    pub(crate) fn transition(self) -> impl Fn(StyleRefinement) -> StyleRefinement {
        let scope = motion();
        move |style| {
            if scope.reduced() {
                style.transition_none()
            } else {
                style.ease_spring(scope.spring(self))
            }
        }
    }

    /// Physical spring parameters `(stiffness, damping, mass)` for this token under the Expressive scheme.
    pub fn physics(self) -> (f32, f32, f32) {
        self.physics_for(MotionScheme::Expressive)
    }

    /// Physical spring parameters `(stiffness, damping, mass)` for this token under `scheme`.
    pub fn physics_for(self, scheme: MotionScheme) -> (f32, f32, f32) {
        let spring = self.spring_for(scheme);
        (spring.stiffness, spring.damping, spring.mass)
    }

    fn stiffness_and_ratio(self, scheme: MotionScheme) -> (f32, f32) {
        // AndroidX Compose Material 3, ExpressiveMotionTokens.kt & StandardMotionTokens.kt.
        match (scheme, self) {
            (MotionScheme::Expressive, Self::FastSpatial) => (800.0, 0.6),
            (MotionScheme::Expressive, Self::DefaultSpatial) => (380.0, 0.8),
            (MotionScheme::Expressive, Self::SlowSpatial) => (200.0, 0.8),
            (MotionScheme::Standard, Self::FastSpatial) => (1400.0, 0.9),
            (MotionScheme::Standard, Self::DefaultSpatial) => (700.0, 0.9),
            (MotionScheme::Standard, Self::SlowSpatial) => (300.0, 0.9),
            (_, Self::FastEffects) => (3800.0, 1.0),
            (_, Self::DefaultEffects) => (1600.0, 1.0),
            (_, Self::SlowEffects) => (800.0, 1.0),
        }
    }

    /// Approximate duration in milliseconds for non-spring fallbacks (e.g. exit fades).
    pub fn fallback_duration_ms(self) -> u32 {
        match self {
            Self::FastSpatial => 220,
            Self::DefaultSpatial => 280,
            Self::SlowSpatial => 360,
            Self::FastEffects => 150,
            Self::DefaultEffects => 200,
            Self::SlowEffects => 260,
        }
    }

    /// The native spring for this token under the Expressive scheme, with unit mass.
    pub fn spring(self) -> Spring {
        self.spring_for(MotionScheme::Expressive)
    }

    /// The native spring for this token under `scheme`, with unit mass.
    pub fn spring_for(self, scheme: MotionScheme) -> Spring {
        SpringOverride::default().resolve(self, scheme)
    }
}

// Canvas animations also accept custom springs. Preserve the existing four
// semi-implicit steps for presets; use backward Euler when a stiff spring
// would make the explicit force update unstable at this frame interval.
pub(crate) fn step_spring(
    spring: Spring,
    mut position: f32,
    mut velocity: f32,
    target: f32,
    dt: f32,
) -> (f32, f32) {
    if spring.settle_ms() == 0.0 {
        return (target, 0.0);
    }
    let h = dt / 4.0;
    let drag = h * (spring.damping + h * spring.stiffness);
    for _ in 0..4 {
        let force = spring.stiffness * (target - position);
        if drag < 2.0 * spring.mass {
            velocity += (force - spring.damping * velocity) * h / spring.mass;
        } else {
            velocity = (spring.mass * velocity + force * h) / (spring.mass + drag);
        }
        position += velocity * h;
    }
    (position, velocity)
}
