use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, prelude::*};

/// Presentation style of a Material 3 dialog.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogVariant {
    /// Centered floating dialog card over a dimmed scrim.
    #[default]
    Basic,
    /// Full-viewport modal dialog with a top app bar.
    FullScreen,
}

/// Properties for [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Presentation style (`basic` or `fullScreen`).
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// Show the dialog.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Dialog headline text.
    pub title: Prop<Option<SharedString>>,
    /// Optional hero icon shown centered above the title in basic dialogs.
    pub icon: Prop<Option<Slot>>,
    /// Action buttons slot (bottom-right in basic dialogs, top-right in full-screen dialogs).
    pub actions: Prop<Option<Slot>>,
    /// Accessible name of the dialog.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Dismiss when pressing the dimmed backdrop (basic dialogs only, default `true`).
    #[prop(default = true)]
    pub close_on_backdrop: Prop<bool>,
    /// Dialog body content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape, system back, close button, or backdrop press requested dismissal.
    Dismiss,
}

/// A Material 3 Basic or Full-Screen Dialog with spring entrance/exit transitions.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let progress = animated_value(0.0);
            let scale = progress.interpolate(&[0.0, 1.0], &[0.92, 1.0]);

            effect(move || {
                let open = props.open.get();
                if motion.reduced() {
                    progress.set(if open { 1.0 } else { 0.0 });
                    if !open {
                        untracked(|| mounted.set(false));
                    }
                } else if mounted.get() {
                    if open {
                        progress.spring(1.0, motion.spring(MotionToken::DefaultSpatial));
                    } else {
                        let exit = progress.spring(0.0, motion.spring(MotionToken::FastEffects));
                        spawn(async move {
                            if exit.await && !props.open.get_untracked() {
                                mounted.set(false);
                            }
                        });
                    }
                }
            });

            let dismiss = move || {
                if props.open.get_untracked() {
                    cx.emit(DialogEvent::Dismiss);
                }
            };

            let backdrop = overlay()
                .inset_0()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                .bind_opacity(&progress)
                .on_press(move || {
                    if props.variant.get_untracked() == DialogVariant::Basic
                        && props.close_on_backdrop.get_untracked()
                    {
                        dismiss();
                    }
                });

            let content = dynamic(move || match props.variant.get() {
                DialogVariant::Basic => Some(
                    overlay()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .pt_safe_area_plus(px(24.0))
                        .pb_safe_area_plus(px(24.0))
                        .pl_safe_area_plus(px(24.0))
                        .pr_safe_area_plus(px(24.0))
                        .pointer_events(PointerEvents::BoxNone)
                        .child(
                            view()
                                .min_w(px(280.0))
                                .max_w(px(560.0))
                                .w_full()
                                .flex_col()
                                .p(px(24.0))
                                .gap(px(16.0))
                                .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
                                .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                                .bg(|| theme().adaptive(|c| c.surface_container_high))
                                .text_color(|| theme().adaptive(|c| c.on_surface))
                                .state_inline_style(|| Elevation::Level3.surface_style())
                                .bind_opacity(&progress)
                                .bind_transform(TransformKind::Scale, &scale)
                                .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                                .child(props.icon.place(|slot| {
                                    slot.self_center()
                                        .size(px(24.0))
                                        .items_center()
                                        .justify_center()
                                        .text_color(|| theme().adaptive(|c| c.secondary))
                                }))
                                .child(dynamic(move || {
                                    let title = props.title.get()?;
                                    let has_icon = props.icon.get().is_some();
                                    Some(
                                        text(title)
                                            .style_when(move || has_icon, |s| s.text_center())
                                            .text_color(|| theme().adaptive(|c| c.on_surface))
                                            .state_inline_style(|| {
                                                design(|d| {
                                                    d.text_style(TypographyToken::HeadlineSmall)
                                                        .style()
                                                })
                                            }),
                                    )
                                }))
                                .child(
                                    scroll()
                                        .max_h(px(420.0))
                                        .child(
                                            view()
                                                .flex_col()
                                                .text_color(|| {
                                                    theme().adaptive(|c| c.on_surface_variant)
                                                })
                                                .state_inline_style(|| {
                                                    design(|d| {
                                                        d.text_style(TypographyToken::BodyMedium)
                                                            .style()
                                                    })
                                                })
                                                .child(props.children),
                                        ),
                                )
                                .child(props.actions.place(|slot| {
                                    slot.flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(8.0))
                                        .pt(px(8.0))
                                })),
                        )
                        .into_element(),
                ),
                DialogVariant::FullScreen => Some(
                    overlay()
                        .inset_0()
                        .flex_col()
                        .bg(|| theme().adaptive(|c| c.surface))
                        .text_color(|| theme().adaptive(|c| c.on_surface))
                        .bind_opacity(&progress)
                        .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                        .child(
                            view()
                                .flex_col()
                                .flex_shrink_0()
                                .w_full()
                                .pt_safe_area()
                                .pl_safe_area()
                                .pr_safe_area()
                                .bg(|| theme().adaptive(|c| c.surface_container_low))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .h(px(56.0))
                                        .px(px(12.0))
                                        .gap(px(12.0))
                                        .child(
                                            nsh_base::button()
                                                .accessibility_label("Close")
                                                .size(px(40.0))
                                                .rounded_full()
                                                .items_center()
                                                .justify_center()
                                                .text_color(|| theme().adaptive(|c| c.on_surface))
                                                .transition_colors()
                                                .style_with(MotionToken::FastEffects.transition())
                                                .hover(|s| {
                                                    s.bg(|| {
                                                        state_layer(
                                                            AdaptiveColor::TRANSPARENT,
                                                            theme().adaptive(|c| c.on_surface),
                                                            0.08,
                                                        )
                                                    })
                                                })
                                                .active(|s| {
                                                    s.bg(|| {
                                                        state_layer(
                                                            AdaptiveColor::TRANSPARENT,
                                                            theme().adaptive(|c| c.on_surface),
                                                            0.10,
                                                        )
                                                    })
                                                })
                                                .focus_visible(|s| {
                                                    s.outline(px(3.0))
                                                        .outline_offset(px(2.0))
                                                        .outline_color(|| {
                                                            theme().adaptive(|c| c.secondary)
                                                        })
                                                })
                                                .on_press(dismiss)
                                                .child(icon::draw(icon::outlined::CLOSE).size(px(24.0))),
                                        )
                                        .child(
                                            text(move || props.title.get().unwrap_or_default())
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .state_inline_style(|| {
                                                    design(|d| {
                                                        d.typography
                                                            .resolve(TypographyToken::TitleLarge)
                                                            .style()
                                                    })
                                                }),
                                        )
                                        .child(props.actions.place(|slot| {
                                            slot.flex_row().items_center().gap(px(8.0))
                                        })),
                                ),
                        )
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .child(
                                    view()
                                        .flex_col()
                                        .pt(px(24.0))
                                        .pl_safe_area_plus(px(24.0))
                                        .pr_safe_area_plus(px(24.0))
                                        .pb_safe_area_plus(px(24.0))
                                        .child(props.children),
                                ),
                        )
                        .into_element(),
                ),
            });

            nsh_base::dialog()
                .label(move || {
                    props
                        .accessibility_label
                        .get()
                        .or_else(|| props.title.get())
                        .unwrap_or_else(|| SharedString::from("Dialog"))
                })
                .status_bar_translucent(true)
                .animation(nsh_core::ModalAnimation::None)
                .close_on_escape(false)
                .close_on_swipe(false)
                .close_on_backdrop_press(false)
                .auto_focus(true)
                .on_cancel(dismiss)
                .child(backdrop)
                .child(content)
        },
    )
}
