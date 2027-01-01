use crate::theme::{Elevation, MotionToken, theme};
use nsh_core::{TransformKind, geometry::Axis, prelude::*};

/// Layout variant of an M3 Expressive [`Toolbar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolbarVariant {
    /// Pill-shaped floating toolbar above content.
    #[default]
    Floating,
    /// Full-width docked bottom toolbar.
    Docked,
}

/// Color style of an M3 Expressive [`Toolbar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolbarColor {
    /// Neutral `surfaceContainer` with `onSurfaceVariant` icons.
    #[default]
    Standard,
    /// Expressive `primaryContainer` with `onPrimaryContainer` icons.
    Vibrant,
}

/// Properties for [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// `floating` (pill) or `docked` (full-width).
    #[prop(default)]
    pub variant: Prop<ToolbarVariant>,
    /// `standard` or `vibrant` color mapping.
    #[prop(default)]
    pub color: Prop<ToolbarColor>,
    /// Axis for floating toolbars (`horizontal` by default).
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// Cross-axis thickness in logical pixels (height for horizontal, width for vertical).
    /// Defaults to the M3 Expressive `64`dp spec; pass a smaller value (e.g. `42`) for compact desktop toolbars.
    pub size: Prop<Option<f32>>,
    /// Collapse / hide the toolbar smoothly with a spring slide & fade (for scroll-hide).
    #[prop(default)]
    pub collapsed: Prop<bool>,
    /// Accessible label for the toolbar.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional M3 Expressive FAB paired beside a `floating` toolbar.
    pub fab: Prop<Option<Slot>>,
    /// Action controls (typically [`IconButton`]s and [`Button`]s).
    pub children: Prop<Children>,
}

/// An M3 Expressive Floating or Docked Toolbar built on `nsh_base::Toolbar`.
#[component]
pub fn Toolbar(props: ToolbarProps) -> impl IntoElement {
    let motion = crate::theme::motion();
    let reveal = animated_value(if props.collapsed.get_untracked() {
        0.0
    } else {
        1.0
    });
    effect(move || {
        let target = if props.collapsed.get() { 0.0 } else { 1.0 };
        if motion.reduced() {
            reveal.set(target);
        } else {
            reveal.spring(target, motion.spring(MotionToken::FastSpatial));
        }
    });
    let slide_y = reveal.interpolate(&[0.0, 1.0], &[24.0, 0.0]);
    let scale = reveal.interpolate(&[0.0, 1.0], &[0.92, 1.0]);

    let bg = move || match props.color.get() {
        ToolbarColor::Standard => theme().adaptive(|c| c.surface_container),
        ToolbarColor::Vibrant => theme().adaptive(|c| c.primary_container),
    };
    let fg = move || match props.color.get() {
        ToolbarColor::Standard => theme().adaptive(|c| c.on_surface_variant),
        ToolbarColor::Vibrant => theme().adaptive(|c| c.on_primary_container),
    };

    let has_fab = move || {
        props.variant.get() == ToolbarVariant::Floating && props.fab.get().is_some()
    };

    let bar = nsh_base::toolbar()
        .axis(props.axis)
        .accessibility_label(props.accessibility_label)
        .bg(bg)
        .text_color(fg)
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .style_with(move |s| {
            let thickness = props.size.get().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(64.0);
            let pad = (thickness * 0.125).round().clamp(4.0, 8.0);
            match props.variant.get() {
                ToolbarVariant::Floating => {
                    let s = s.rounded_full().p(px(pad)).gap(px(4.0)).items_center();
                    match props.axis.get() {
                        Axis::Horizontal => s.flex_row().min_h(px(thickness)),
                        Axis::Vertical => s.flex_col().min_w(px(thickness)),
                    }
                }
                ToolbarVariant::Docked => s
                    .w_full()
                    .min_h(px(thickness))
                    .px(px((pad * 2.0).clamp(8.0, 16.0)))
                    .py(px(pad))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0)),
            }
        })
        .state_inline_style(move || match props.variant.get() {
            ToolbarVariant::Floating => Elevation::Level3.surface_style(),
            ToolbarVariant::Docked => Elevation::Level0.surface_style(),
        })
        .child(props.children);

    view()
        .items_center()
        .style_with(move |s| {
            let s = match props.variant.get() {
                ToolbarVariant::Docked => s.w_full(),
                ToolbarVariant::Floating => s,
            };
            if has_fab() {
                let s = s.gap(px(8.0));
                match props.axis.get() {
                    Axis::Horizontal => s.flex_row(),
                    Axis::Vertical => s.flex_col(),
                }
            } else {
                s
            }
        })
        .bind_translate_y(&slide_y)
        .bind_transform(TransformKind::Scale, &scale)
        .bind_opacity(&reveal)
        .style_when(move || props.collapsed.get(), |s| {
            s.pointer_events(PointerEvents::None)
        })
        .child(bar)
        .child(props.fab.place(move |slot| {
            slot.flex_shrink_0()
                .style_when(move || props.variant.get() != ToolbarVariant::Floating, |s| s.hidden())
        }))
}
