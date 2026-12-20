use std::time::Duration;

use nsh_core::{time::Instant, TransitionFallback};
use nsh_core::prelude::*;
use nsh_core::shader::{Shader, TransitionKey};

use crate::components::button::{ButtonShape, ButtonSize, ButtonVariant, icon_button};
use crate::icon::{draw, outlined};

const THEME_REVEAL_DURATION_MS: u64 = 700;
const PENDING_PRESS_TTL: Duration = Duration::from_secs(2);

const THEME_REVEAL_SHADER: &str = include_str!("theme_reveal.wgsl");

#[derive(Clone)]
struct ThemeRevealState {
    origin: Signal<[f32; 2]>,
    phase: Signal<bool>,
    pending: Signal<Option<([f32; 2], Instant)>>,
}

impl ThemeRevealState {
    fn remember_press(&self, position: &Point<Points>) {
        let size = window();
        let width = size.width.0.max(1.0);
        let height = size.height.0.max(1.0);
        let uv = [
            (position.x.0 / width).clamp(0.0, 1.0),
            (position.y.0 / height).clamp(0.0, 1.0),
        ];
        self.pending.set(Some((uv, Instant::now())));
    }

    fn toggle(&self) {
        let origin = self
            .pending
            .get()
            .filter(|(_, pressed_at)| pressed_at.elapsed() <= PENDING_PRESS_TTL)
            .map(|(uv, _)| uv)
            .unwrap_or([0.5, 0.5]);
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
    let origin = signal([0.5_f32, 0.5_f32]);
    let phase = signal(false);
    let pending = signal(None::<([f32; 2], Instant)>);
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
                draw(if dark() {
                    outlined::LIGHT_MODE
                } else {
                    outlined::DARK_MODE
                })
            })
        }))
        .child(props.children);
    if let Some(reveal) = reveal_for_press {
        button = button.on_press_down(move |position: &Point<Points>| {
            if !props.disabled.get() {
                reveal.remember_press(position);
            }
        });
    }
    button
}
