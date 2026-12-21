//! Material 3 Expressive springs, shared by Rust components and TSX.

use nsh_core::prelude::{PropEnum, Spring};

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
    /// Physical spring parameters `(stiffness, damping, mass)` for this token.
    pub fn physics(self) -> (f32, f32, f32) {
        let (stiffness, ratio) = self.stiffness_and_ratio();
        let damping = 2.0 * ratio * stiffness.sqrt();
        (stiffness, damping, 1.0)
    }

    fn stiffness_and_ratio(self) -> (f32, f32) {
        // AndroidX Compose Material 3, ExpressiveMotionTokens.kt v41.1.19.
        // Compose specifies a damping ratio; NSH uses the physical coefficient c = 2 * zeta * sqrt(k * m).
        match self {
            Self::FastSpatial => (800.0, 0.6),
            Self::DefaultSpatial => (380.0, 0.8),
            Self::SlowSpatial => (200.0, 0.8),
            Self::FastEffects => (3800.0, 1.0),
            Self::DefaultEffects => (1600.0, 1.0),
            Self::SlowEffects => (800.0, 1.0),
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

    /// The native spring for this token, with unit mass.
    pub fn spring(self) -> Spring {
        let (stiffness, ratio) = self.stiffness_and_ratio();
        Spring::from_stiffness(stiffness).damping_ratio(ratio)
    }
}
