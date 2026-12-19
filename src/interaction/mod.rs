mod ripple;

use nsh_core::prelude::*;

pub(crate) use ripple::Ripple;

// Composite the state layer below the label, including on transparent
// outlined and text buttons. Hsla::blend alone preserves the base alpha.
pub(crate) fn state_layer(
    base: AdaptiveColor,
    content: AdaptiveColor,
    opacity: f32,
) -> AdaptiveColor {
    let over = |background: Hsla, ink: Hsla| {
        let layer = ink.opacity(opacity);
        if background.a == 0.0 {
            return layer;
        }
        let alpha = layer.a + background.a * (1.0 - layer.a);
        background.blend(layer.alpha(layer.a / alpha)).alpha(alpha)
    };
    AdaptiveColor::new(
        over(base.light, content.light),
        over(base.dark, content.dark),
    )
}
