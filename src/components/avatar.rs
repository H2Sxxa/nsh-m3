use crate::theme::{MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_base::AvatarStatus;
use nsh_core::{element::ImageSrc, prelude::*};

/// Size scale for [`Avatar`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum AvatarSize {
    /// 24 logical pixels (compact chips, inline mentions).
    ExtraSmall,
    /// 32 logical pixels (dense list items, toolbars).
    Small,
    /// 40 logical pixels (standard Material 3 list / app bar avatar).
    #[default]
    Medium,
    /// 56 logical pixels (profile cards, dialogs).
    Large,
    /// 72 logical pixels (account headers, hero profiles).
    ExtraLarge,
    /// Custom diameter in logical pixels.
    Custom(f32),
}

crate::theme::numeric_token!(
    AvatarSize, "an avatar size or a positive diameter", |v| v > 0.0,
    ExtraSmall => "extraSmall", Small => "small", Medium => "medium",
    Large => "large", ExtraLarge => "extraLarge",
);

impl AvatarSize {
    /// Resolved diameter in logical pixels.
    pub fn diameter(self) -> f32 {
        match self {
            Self::ExtraSmall => 24.0,
            Self::Small => 32.0,
            Self::Medium => 40.0,
            Self::Large => 56.0,
            Self::ExtraLarge => 72.0,
            Self::Custom(d) if d.is_finite() && d > 0.0 => d,
            Self::Custom(_) => 40.0,
        }
    }

    fn typography(self) -> TypographyToken {
        let d = self.diameter();
        if d <= 26.0 {
            TypographyToken::LabelSmall
        } else if d <= 36.0 {
            TypographyToken::LabelMedium
        } else if d <= 48.0 {
            TypographyToken::TitleSmall
        } else if d <= 64.0 {
            TypographyToken::TitleLarge
        } else {
            TypographyToken::HeadlineSmall
        }
    }
}

/// Tonal palette role for [`Avatar`] fallback containers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AvatarTone {
    /// `primaryContainer` / `onPrimaryContainer` (default).
    #[default]
    Primary,
    /// `secondaryContainer` / `onSecondaryContainer`.
    Secondary,
    /// `tertiaryContainer` / `onTertiaryContainer`.
    Tertiary,
    /// `surfaceContainerHighest` / `onSurfaceVariant`.
    Surface,
}

impl AvatarTone {
    fn colors(self) -> (AdaptiveColor, AdaptiveColor) {
        let p = theme();
        match self {
            Self::Primary => (
                p.adaptive(|c| c.primary_container),
                p.adaptive(|c| c.on_primary_container),
            ),
            Self::Secondary => (
                p.adaptive(|c| c.secondary_container),
                p.adaptive(|c| c.on_secondary_container),
            ),
            Self::Tertiary => (
                p.adaptive(|c| c.tertiary_container),
                p.adaptive(|c| c.on_tertiary_container),
            ),
            Self::Surface => (
                p.adaptive(|c| c.surface_container_highest),
                p.adaptive(|c| c.on_surface_variant),
            ),
        }
    }
}

/// Properties for [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// Image source (URL, `asset:/`, `data:`, or imported image).
    pub src: Prop<Option<ImageSrc>>,
    /// Person or entity name used for accessibility and automatic initials fallback.
    pub name: Prop<Option<SharedString>>,
    /// Diameter scale (`extraSmall` 24, `small` 32, `medium` 40 default, `large` 56, `extraLarge` 72, or custom px).
    #[prop(default)]
    pub size: Prop<AvatarSize>,
    /// Tonal container role for the fallback background and initials.
    #[prop(default)]
    pub tone: Prop<AvatarTone>,
    /// Corner shape token (`full` circle by default; use `medium` or `large` for rounded-square avatars).
    #[prop(default = ShapeToken::Full)]
    pub shape: Prop<ShapeToken>,
    /// Delay in milliseconds before showing the fallback while the image loads (`0` by default).
    #[prop(default)]
    pub fallback_delay: Prop<f64>,
    /// Custom fallback slot (e.g. an `<Icon />`) shown instead of generated initials.
    pub fallback: Prop<Option<Slot>>,
    /// Accessible label override (pass `""` to mark as decorative).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional overlay children (e.g. a status dot or badge positioned absolutely).
    pub children: Prop<Children>,
}

/// Events emitted by [`Avatar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AvatarEvent {
    /// Emitted when the avatar image's loading status changes.
    #[args(status)]
    StatusChange(AvatarStatus),
}

/// A Material 3 avatar backed by `nsh_base::Avatar` with tonal fallback surfaces,
/// automatic grapheme initials, M3E shape tokens, and zero-CLS image fade-in.
#[component]
pub fn Avatar(props: AvatarProps, cx: Scope<AvatarEvent>) -> impl IntoElement {
    let radius = move || {
        let d = props.size.get().diameter();
        px(design(|ds| ds.shapes.radius(props.shape.get(), d)))
    };

    nsh_base::avatar()
        .src(props.src)
        .name(props.name)
        .fallback_delay(props.fallback_delay)
        .when(props.fallback.get_untracked().is_some(), |el| {
            el.fallback(props.fallback.place(|s| s))
        })
        .accessibility_label(props.accessibility_label)
        .relative()
        .flex_shrink_0()
        .size(move || px(props.size.get().diameter()))
        .rounded(radius)
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .overflow_hidden()
        .image_class("object-cover")
        .image_style(move |s| {
            s.size_full()
                .rounded(radius())
                .border_curve(design(|d| d.shapes.border_curve()))
                .transition_opacity()
                .style_with(MotionToken::FastEffects.transition())
        })
        .fallback_style(move |s| {
            let (bg, fg) = props.tone.get().colors();
            let typo = design(|ds| ds.text_style(props.size.get().typography()));
            typo.apply_metrics(
                s.size_full()
                    .items_center()
                    .justify_center()
                    .rounded(radius())
                    .border_curve(design(|d| d.shapes.border_curve()))
                    .bg(bg)
                    .text_color(fg),
            )
        })
        .on_status_change(move |status: &AvatarStatus| {
            cx.emit(AvatarEvent::StatusChange(*status));
        })
        .child(props.children)
}
