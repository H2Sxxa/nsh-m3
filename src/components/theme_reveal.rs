use std::time::Duration;

use nsh_core::TransitionFallback;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use nsh_core::shader::{Shader, TransitionKey};

use crate::components::button::{ButtonShape, ButtonSize, ButtonVariant, icon_button};

const THEME_REVEAL_DURATION_MS: u64 = 700;

const THEME_REVEAL_SHADER: &str = r#"
struct Uniforms {
  origin: vec2f,
}

fn shade(uv: vec2f) -> vec4f {
  let size = max(nsh.size, vec2f(1.0));
  let origin = clamp(uniforms.origin, vec2f(0.0), size);
  let corner = vec2f(
    max(origin.x, size.x - origin.x),
    max(origin.y, size.y - origin.y),
  );
  let feather = 2.0;
  let eased = 1.0 - pow(1.0 - smoothstep(0.0, 1.0, nsh.progress), 3.0);
  let radius = (length(corner) + feather) * eased;
  let distance = length(uv * size - origin);
  let reveal = 1.0 - smoothstep(max(radius - feather, 0.0), radius + feather, distance);
  return mix(sample_from(uv), sample_to(uv), reveal);
}
"#;

const MOON_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="M20.5 14A9 9 0 0 1 10 3.5 9 9 0 1 0 20.5 14Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

const SUN_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path d="M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M12 1v2 M12 21v2 M1 12h2 M21 12h2 M4 4l1.5 1.5 M18.5 18.5L20 20 M4 20l1.5-1.5 M18.5 5.5L20 4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

#[derive(Clone)]
struct ThemeRevealState {
    origin: Signal<[f32; 2]>,
    phase: Signal<bool>,
    pending: Signal<Option<[f32; 2]>>,
}

impl ThemeRevealState {
    fn remember_press(&self, position: &Point<Points>) {
        self.pending.set(Some([position.x.0, position.y.0]));
    }

    fn toggle(&self) {
        let origin = self.pending.get().unwrap_or_else(|| {
            let size = window();
            [size.width.0 * 0.5, size.height.0 * 0.5]
        });
        self.pending.set(None);
        if !reduce_motion() {
            self.origin.set(origin);
            self.phase.update(|phase| *phase = !*phase);
        }
        set_color_scheme(next_appearance());
    }
}

fn next_appearance() -> Appearance {
    if dark() {
        Appearance::Light
    } else {
        Appearance::Dark
    }
}

/// Properties of the full-window circular theme transition.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ThemeRevealProps {
    /// Content whose color scheme changes are revealed from the toggle's press position.
    pub children: Prop<Children>,
}

/// Reveals color scheme changes from the theme toggle's press position.
///
/// Wrap the app content with this component and use [`ThemeToggleButton`] inside it.
#[component]
pub fn ThemeReveal(props: ThemeRevealProps) -> impl IntoElement {
    let origin = signal([0.0_f32, 0.0_f32]);
    let phase = signal(false);
    let pending = signal(None::<[f32; 2]>);
    provide_context(ThemeRevealState {
        origin,
        phase,
        pending,
    });
    let mut transition = shader_transition()
        .flex_1()
        .uniform("origin", move || origin.get())
        .value(move || TransitionKey::Bool(phase.get()))
        .duration(Duration::from_millis(THEME_REVEAL_DURATION_MS))
        .fallback(TransitionFallback::Fade);
    if shaders_available() {
        let shader = Shader::compile(THEME_REVEAL_SHADER)
            .expect("built-in theme reveal shader must compile");
        transition = transition.source(shader);
    }
    view().flex_1().child(transition.child(props.children))
}

/// Properties of the light/dark theme toggle.
#[derive(Clone, Copy, Debug, PartialEq, Props)]
pub struct ThemeToggleButtonProps {
    /// Accessible action name; defaults to "Dark theme" or "Light theme".
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Visual emphasis, defaulting to the icon button's text style.
    pub variant: Prop<Option<ButtonVariant>>,
    /// Size of the container and its content.
    pub size: Prop<Option<ButtonSize>>,
    /// Round or square resting shape.
    pub shape: Prop<Option<ButtonShape>>,
    /// Prevent switching while unavailable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Custom icon content; defaults to a sun or moon.
    pub children: Prop<Children>,
}

/// Toggles between the light and dark color schemes.
///
/// Inside [`ThemeReveal`] it starts the reveal from the press position. Without it, the color
/// scheme changes immediately. With reduced motion enabled, it always changes immediately.
#[component]
pub fn ThemeToggleButton(props: ThemeToggleButtonProps) -> impl IntoElement {
    let reveal = use_context::<ThemeRevealState>();
    let label = move || -> SharedString {
        props.accessibility_label.get().unwrap_or_else(|| {
            if dark() {
                "Light theme".into()
            } else {
                "Dark theme".into()
            }
        })
    };
    let reveal_for_press = reveal.clone();
    let reveal_for_click = reveal;
    let mut button = icon_button()
        .accessibility_label(label)
        .variant(move || props.variant.get())
        .size(move || props.size.get())
        .shape(move || props.shape.get())
        .disabled(move || props.disabled.get())
        .on_press(move || {
            if let Some(reveal) = &reveal_for_click {
                reveal.toggle();
            } else {
                set_color_scheme(next_appearance());
            }
        })
        .child(dynamic(move || {
            props.children.get().is_empty().then(|| {
                svg(move || ImageSrc::svg_markup(if dark() { SUN_ICON } else { MOON_ICON }))
                    .size_full()
            })
        }))
        .child(props.children);
    if let Some(reveal) = reveal_for_press {
        button = button.on_press_down(move |position: &Point<Points>| {
            reveal.remember_press(position);
        });
    }
    button
}
