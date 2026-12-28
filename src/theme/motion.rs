//! Material 3 Expressive springs, shared by Rust components and TSX.

use nsh_core::prelude::{PropEnum, Spring};

/// Material 3 Expressive motion scheme: Expressive (bouncier spatial springs) or Standard (critically damped).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MotionScheme {
    /// M3 Expressive default with lively spatial overshoot.
    #[default]
    Expressive,
    /// M3 Standard scheme with calmer, higher-damping spatial springs.
    Standard,
}

/// Spatial springs can overshoot. Effects springs settle without bouncing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum MotionToken {
    /// Small, quick movements.
    FastSpatial,
    /// Typical changes in position or bounds.
    DefaultSpatial,
    /// Large movements.
    SlowSpatial,
    /// Quick changes in color or opacity.
    FastEffects,
    /// Color changes and button shape transitions.
    DefaultEffects,
    /// Gradual changes in color or opacity.
    SlowEffects,
}

impl MotionToken {
    /// Physical spring parameters `(stiffness, damping, mass)` for this token under the Expressive scheme.
    pub fn physics(self) -> (f32, f32, f32) {
        self.physics_for(MotionScheme::Expressive)
    }

    /// Physical spring parameters `(stiffness, damping, mass)` for this token under `scheme`.
    pub fn physics_for(self, scheme: MotionScheme) -> (f32, f32, f32) {
        let (stiffness, ratio) = self.stiffness_and_ratio(scheme);
        let damping = 2.0 * ratio * stiffness.sqrt();
        (stiffness, damping, 1.0)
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
        let (stiffness, ratio) = self.stiffness_and_ratio(scheme);
        Spring::from_stiffness(stiffness).damping_ratio(ratio)
    }
}
