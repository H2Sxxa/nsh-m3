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
    /// The native spring for this token, with unit mass.
    pub fn spring(self) -> Spring {
        // AndroidX Compose Material 3, ExpressiveMotionTokens.kt v41.1.19.
        // Compose specifies a damping ratio. NSH stores the physical coefficient.
        let (stiffness, ratio) = match self {
            Self::FastSpatial => (800.0, 0.6),
            Self::DefaultSpatial => (380.0, 0.8),
            Self::SlowSpatial => (200.0, 0.8),
            Self::FastEffects => (3800.0, 1.0),
            Self::DefaultEffects => (1600.0, 1.0),
            Self::SlowEffects => (800.0, 1.0),
        };
        Spring::from_stiffness(stiffness).damping_ratio(ratio)
    }
}
