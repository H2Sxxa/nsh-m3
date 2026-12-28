use crate::theme::MotionToken;
use nsh_core::{TransformKind, prelude::*};

// AndroidX material-ripple, RippleAnimation.kt.
const EXPAND_MS: f32 = 225.0;
const FADE_IN_MS: f32 = 75.0;
const FADE_OUT_MS: f32 = 150.0;

#[derive(Clone, Copy, PartialEq)]
struct Press {
    id: u64,
    origin: Option<Point<Points>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Ripple {
    enabled: Memo<bool>,
    size: Signal<Size<Points>>,
    press: Signal<Option<Press>>,
    released: Signal<bool>,
}

impl Ripple {
    pub fn new(enabled: impl Fn() -> bool + 'static) -> Self {
        Self {
            enabled: computed(move || enabled() && !reduce_motion()),
            size: signal(Size::default()),
            press: signal(None),
            released: signal(false),
        }
    }

    pub fn enabled(self) -> bool {
        self.enabled.get()
    }

    pub fn pressed(self) -> bool {
        self.press.with(Option::is_some) && !self.released.get()
    }

    pub fn press_origin(self) -> Memo<Option<Point<Points>>> {
        computed(move || {
            if self.enabled() {
                self.press.get().and_then(|press| press.origin)
            } else {
                None
            }
        })
    }

    fn start(self, origin: Option<Point<Points>>) {
        if !self.enabled() {
            return;
        }
        // A second press at the same point still starts a new animation.
        let id = self
            .press
            .get_untracked()
            .map_or(0, |press| press.id.wrapping_add(1));
        self.released.set(false);
        self.press.set(Some(Press { id, origin }));
    }

    pub fn attach(self, button: nsh_base::ButtonElement) -> nsh_base::ButtonElement {
        // nsh_base's button event omits coordinates. Listen on
        // the same root so the base button still owns activation and cancellation.
        let down = move |payload: &EventPayload| {
            let origin = match payload {
                EventPayload::Press(event) if event.clicks > 0 => Some(event.position),
                _ => None,
            };
            self.start(origin);
        };
        let activate = move |payload: &EventPayload| {
            // Keyboard and accessibility activation can arrive without a down/up pair.
            if matches!(
                payload,
                EventPayload::None | EventPayload::Press(PressEvent { clicks: 0, .. })
            ) {
                self.start(None);
                self.released.set(true);
            }
        };
        // Keep overflow clipping on the ripple overlay layer instead of the button
        // itself: toggling `overflow: hidden` on the button activates Android's
        // static `ViewOutlineProvider` clip at the final target radius before the
        // `border-radius` transition animates, causing small->pill morphs to snap.
        button
            .on_layout(move |bounds: &Bounds<Points>| self.size.set(bounds.size))
            .__listen(EventKind::PressDown, down.into_listener())
            .on_press_up(move || self.released.set(true))
            .__listen(EventKind::Press, activate.into_listener())
    }

    pub fn layer_rounded(
        self,
        ink: impl Fn() -> AdaptiveColor + Copy + 'static,
        radius: impl Fn() -> Points + Copy + 'static,
    ) -> AnyElement {
        self.layer_corners(ink, move || Corners::all(radius()))
    }

    pub fn layer_corners(
        self,
        ink: impl Fn() -> AdaptiveColor + Copy + 'static,
        corners: impl Fn() -> Corners<Points> + Copy + 'static,
    ) -> AnyElement {
        // The dynamic region owns the animation nodes and tasks. Replacing
        // a wave or removing the button disposes them together.
        dynamic(move || {
            if !self.enabled() {
                return None;
            }
            let press = self.press.get()?;
            let size = self.size.get();
            let (width, height) = (size.width.0, size.height.0);
            if width <= 0.0 || height <= 0.0 {
                return None;
            }
            let (x, y) = press.origin.map_or((0.0, 0.0), |point| {
                (point.x.0 - width * 0.5, point.y.0 - height * 0.5)
            });
            let radius = width.hypot(height) * 0.5 + 10.0;
            let scale = animated_value(width.max(height) * 0.3 / radius);
            let offset = animated_value(1.0);
            let alpha = animated_value(0.0);
            let expanded = signal(false);

            alpha.timing(1.0, FADE_IN_MS, Easing::Linear);
            offset.timing(0.0, EXPAND_MS, Easing::Linear);
            let expansion = scale.timing(1.0, EXPAND_MS, Easing::Bezier(0.4, 0.0, 0.2, 1.0));
            spawn(async move {
                expansion.await;
                expanded.set(true);
            });
            effect(move || {
                if !self.released.get() {
                    return;
                }
                if !expanded.get() {
                    // Keep quick taps visible until the wave covers the button.
                    alpha.set(1.0);
                    return;
                }
                let fade = alpha.timing(0.0, FADE_OUT_MS, Easing::Linear);
                spawn(async move {
                    fade.await;
                    if self.press.get_untracked() == Some(press) {
                        self.press.set(None);
                    }
                });
            });

            Some(
                view()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .style_with(move |s| {
                        let c = corners();
                        s.rounded_tl(c.top_left)
                            .rounded_tr(c.top_right)
                            .rounded_br(c.bottom_right)
                            .rounded_bl(c.bottom_left)
                    })
                    .app_class("transition-[border-radius]")
                    .ease_spring(MotionToken::FastSpatial.spring())
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .absolute()
                            .size(px(radius * 2.0))
                            .rounded_full()
                            .bg(move || ink().opacity(0.10))
                            .bind_opacity(&alpha)
                            .bind_transform(TransformKind::TranslateX, &offset.mul(x))
                            .bind_transform(TransformKind::TranslateY, &offset.mul(y))
                            .bind_transform(TransformKind::Scale, &scale),
                    ),
            )
        })
    }
}
