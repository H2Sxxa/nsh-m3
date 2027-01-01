use crate::theme::{ColorRole, MotionToken, TypographyToken, design};
use nsh_core::{TransformKind, prelude::*};

/// Properties for [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Numeric count for a large badge. When `None`, renders a small 6dp dot.
    pub count: Prop<Option<u32>>,
    /// Maximum displayed number before showing `{max}+` (default `999`).
    pub max_count: Prop<Option<u32>>,
    /// Custom label override (renders a large pill badge).
    pub label: Prop<Option<SharedString>>,
    /// Hide the badge while still rendering any anchored `children`.
    #[prop(default)]
    pub hidden: Prop<bool>,
    /// Container color role, `error` by default.
    pub container_color: Prop<Option<ColorRole>>,
    /// Text color role, `onError` by default.
    pub content_color: Prop<Option<ColorRole>>,
    /// Render inline as a standalone badge instead of anchoring to top-right of `children`.
    #[prop(default)]
    pub inline: Prop<bool>,
    /// Accessible description for screen readers (e.g. `"4 unread notifications"`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional anchor element. When provided (and `inline` is false), the badge is positioned at its top-right corner.
    pub children: Prop<Children>,
}

/// A Material 3 badge: a small dot or large numeric counter, standalone or anchored to a child.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let badge_scale = animated_value(if props.hidden.get_untracked() {
        0.0
    } else {
        1.0
    });
    let badge_alpha = animated_value(if props.hidden.get_untracked() {
        0.0
    } else {
        1.0
    });
    effect(move || {
        let target = if props.hidden.get() { 0.0 } else { 1.0 };
        if motion.reduced() {
            badge_scale.set(target);
            badge_alpha.set(target);
        } else {
            badge_scale.spring(target, motion.spring(MotionToken::FastSpatial));
            badge_alpha.spring(target, motion.spring(MotionToken::FastEffects));
        }
    });

    let badge_text = computed(move || {
        if let Some(label) = props.label.get() {
            return Some(label);
        }
        let count = props.count.get()?;
        let max = props.max_count.get().unwrap_or(999);
        if count > max {
            Some(SharedString::from(format!("{max}+")))
        } else {
            Some(SharedString::from(count.to_string()))
        }
    });

    let pill = dynamic(move || {
        let text_val = badge_text.get();
        let bg = move || {
            props
                .container_color
                .get()
                .unwrap_or(ColorRole::Error)
                .resolve()
        };
        let fg = move || {
            props
                .content_color
                .get()
                .unwrap_or(ColorRole::OnError)
                .resolve()
        };
        if let Some(label) = text_val {
            let single_char = label.chars().count() <= 1;
            Some(
                view()
                    .h(px(16.0))
                    .min_w(px(16.0))
                    .px(px(if single_char { 0.0 } else { 4.0 }))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .bg(bg)
                    .text_color(fg)
                    .transition_colors()
                    .style_with(MotionToken::FastEffects.transition())
                    .child(
                        text(label)
                            .number_of_lines(1)
                            .text_center()
                            .state_inline_style(|| {
                                design(|d| d.text_style(TypographyToken::LabelSmall).style())
                            }),
                    ),
            )
        } else {
            Some(
                view()
                    .size(px(6.0))
                    .rounded_full()
                    .bg(bg)
                    .transition_colors()
                    .style_with(MotionToken::FastEffects.transition()),
            )
        }
    });

    view()
        .relative()
        .flex_row()
        .items_center()
        .optional_label(props.accessibility_label)
        .child(props.children)
        .child(
            view()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(move || props.hidden.get())
                .bind_transform(TransformKind::Scale, &badge_scale)
                .bind_opacity(&badge_alpha)
                .style_with(move |s| {
                    if props.inline.get() {
                        s
                    } else if badge_text.get().is_some() {
                        s.absolute().top(px(-4.0)).right(px(-6.0))
                    } else {
                        s.absolute().top(px(0.0)).right(px(0.0))
                    }
                })
                .child(pill),
        )
}
