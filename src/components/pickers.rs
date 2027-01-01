use crate::icon;
use crate::interaction::state_layer;
use crate::theme::{Elevation, MotionToken, ShapeToken, TypographyToken, design, theme};
use nsh_core::{TransformKind, TransformOrigin, element::LayoutTransition, prelude::*};

/// Selection mode of a Material 3 [`DatePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DatePickerMode {
    /// Pick a single calendar date (`YYYY-MM-DD`).
    #[default]
    Single,
    /// Pick a start and end date range (`YYYY-MM-DD..YYYY-MM-DD`).
    Range,
}

/// Properties for [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// `single` or `range` date selection.
    #[prop(default)]
    pub mode: Prop<DatePickerMode>,
    /// Selected date (`"YYYY-MM-DD"`) or range (`"YYYY-MM-DD..YYYY-MM-DD"`).
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional header title (`"Select date"` by default).
    pub title: Prop<Option<SharedString>>,
    /// Apply elevation shadow to the picker card (`true` by default; disabled inside dialogs).
    #[prop(default = true)]
    pub elevated: Prop<bool>,
}

/// Events emitted by [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerEvent {
    /// Emitted when a date or date range is selected (`"YYYY-MM-DD"` or `"YYYY-MM-DD..YYYY-MM-DD"`).
    #[args(value)]
    Change(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Ymd {
    year: i32,
    month: u32,
    day: u32,
}

impl Ymd {
    fn parse(s: &str) -> Option<Self> {
        let mut parts = s.trim().split('-');
        let year = parts.next()?.parse::<i32>().ok()?;
        let month = parts.next()?.parse::<u32>().ok()?;
        let day = parts.next()?.parse::<u32>().ok()?;
        if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    fn format(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Tomohiko Sakamoto's algorithm: 0 = Sunday .. 6 = Saturday.
fn weekday_sun0(year: i32, month: u32, day: u32) -> u32 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let w = (y + y / 4 - y / 100 + y / 400 + T[(month - 1) as usize] + day as i32).rem_euclid(7);
    w as u32
}

fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

fn month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    }
}

fn parse_range(raw: &str) -> (Option<Ymd>, Option<Ymd>) {
    if let Some((a, b)) = raw.split_once("..") {
        (Ymd::parse(a), Ymd::parse(b))
    } else {
        (Ymd::parse(raw), None)
    }
}

fn format_header_value(mode: DatePickerMode, raw: &str) -> SharedString {
    let (start, end) = parse_range(raw);
    match mode {
        DatePickerMode::Single => match start {
            Some(d) => SharedString::from(format!("{} {}, {}", month_short(d.month), d.day, d.year)),
            None => SharedString::from("No date selected"),
        },
        DatePickerMode::Range => match (start, end) {
            (Some(a), Some(b)) if a.year == b.year => SharedString::from(format!(
                "{} {} – {} {}",
                month_short(a.month),
                a.day,
                month_short(b.month),
                b.day
            )),
            (Some(a), Some(b)) => SharedString::from(format!(
                "{} {}, {} – {} {}, {}",
                month_short(a.month),
                a.day,
                a.year,
                month_short(b.month),
                b.day,
                b.year
            )),
            (Some(a), None) => {
                SharedString::from(format!("{} {} – End date", month_short(a.month), a.day))
            }
            (None, _) => SharedString::from("Start date – End date"),
        },
    }
}

/// A Material 3 Date Picker supporting single date and date range selection.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let initial = parse_range(&props.value.get_untracked()).0.unwrap_or(Ymd {
        year: 2026,
        month: 1,
        day: 1,
    });
    let view_year = signal(initial.year);
    let view_month = signal(initial.month);
    let range_anchor = signal(None::<Ymd>);
    let hovered_day = signal(None::<Ymd>);
    let picking_year = signal(false);
    let month_slide = animated_value(0.0);
    let month_alpha = animated_value(1.0);
    let range_reveal = animated_value(1.0);
    let sel_pop = animated_value(1.0);

    let animate_month = move |dir: f32| {
        if motion.reduced() {
            month_slide.set(0.0);
            month_alpha.set(1.0);
        } else {
            month_slide.set(dir * 26.0);
            month_alpha.set(0.25);
            month_slide.spring(0.0, motion.spring(MotionToken::FastSpatial));
            month_alpha.spring(1.0, motion.spring(MotionToken::FastEffects));
        }
    };

    let trigger_select_anim = move |completed_range: bool| {
        if motion.reduced() {
            sel_pop.set(1.0);
            range_reveal.set(1.0);
        } else {
            sel_pop.set(0.72);
            sel_pop.spring(1.0, motion.spring(MotionToken::FastSpatial));
            if completed_range {
                range_reveal.set(0.15);
                range_reveal.spring(1.0, motion.spring(MotionToken::DefaultSpatial));
            }
        }
    };

    let prev_month = move || {
        let m = view_month.get_untracked();
        if m == 1 {
            view_month.set(12);
            view_year.set(view_year.get_untracked() - 1);
        } else {
            view_month.set(m - 1);
        }
        animate_month(-1.0);
    };
    let next_month = move || {
        let m = view_month.get_untracked();
        if m == 12 {
            view_month.set(1);
            view_year.set(view_year.get_untracked() + 1);
        } else {
            view_month.set(m + 1);
        }
        animate_month(1.0);
    };

    let header = view()
        .flex_col()
        .gap(px(4.0))
        .px(px(20.0))
        .pt(px(16.0))
        .pb(px(12.0))
        .border_b_1()
        .border_color(|| theme().adaptive(|c| c.outline_variant))
        .child(
            text(move || {
                props.title.get().unwrap_or_else(|| match props.mode.get() {
                    DatePickerMode::Single => SharedString::from("Select date"),
                    DatePickerMode::Range => SharedString::from("Select range"),
                })
            })
            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
            .state_inline_style(|| {
                design(|d| d.text_style(TypographyToken::LabelMedium).style())
            }),
        )
        .child(
            text(move || format_header_value(props.mode.get(), &props.value.get()))
                .number_of_lines(1)
                .text_color(|| theme().adaptive(|c| c.on_surface))
                .state_inline_style(move || {
                    let token = match props.mode.get() {
                        DatePickerMode::Single => TypographyToken::HeadlineLarge,
                        DatePickerMode::Range => TypographyToken::HeadlineSmall,
                    };
                    design(|d| d.text_style(token).style())
                }),
        );

    let year_arrow_rot = animated_value(0.0);
    effect(move || {
        let deg = if picking_year.get() { 180.0 } else { 0.0 };
        if motion.reduced() {
            year_arrow_rot.set(deg);
        } else {
            year_arrow_rot.spring(deg, motion.spring(MotionToken::FastSpatial));
        }
    });

    let nav_bar = view()
        .flex_row()
        .items_center()
        .justify_between()
        .px(px(12.0))
        .py(px(8.0))
        .child(
            nsh_base::button()
                .accessibility_label("Choose year")
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .px(px(10.0))
                .h(px(36.0))
                .rounded_full()
                .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                .hover(|s| {
                    s.bg(|| {
                        state_layer(
                            AdaptiveColor::TRANSPARENT,
                            theme().adaptive(|c| c.on_surface_variant),
                            0.08,
                        )
                    })
                })
                .active(|s| {
                    s.bg(|| {
                        state_layer(
                            AdaptiveColor::TRANSPARENT,
                            theme().adaptive(|c| c.on_surface_variant),
                            0.10,
                        )
                    })
                })
                .focus_visible(|s| {
                    s.outline(px(2.0))
                        .outline_offset(px(2.0))
                        .outline_color(|| theme().adaptive(|c| c.secondary))
                })
                .on_press(move || picking_year.set(!picking_year.get_untracked()))
                .child(
                    text(move || {
                        SharedString::from(format!(
                            "{} {}",
                            month_name(view_month.get()),
                            view_year.get()
                        ))
                    })
                    .state_inline_style(|| {
                        design(|d| d.text_style(TypographyToken::TitleSmall).style())
                    }),
                )
                .child(
                    view()
                        .items_center()
                        .justify_center()
                        .bind_rotate(&year_arrow_rot)
                        .child(icon::draw(icon::outlined::KEYBOARD_ARROW_DOWN).size(px(18.0))),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    nsh_base::button()
                        .accessibility_label("Previous month")
                        .size(px(40.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .hover(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.08,
                                )
                            })
                        })
                        .active(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.10,
                                )
                            })
                        })
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(|| theme().adaptive(|c| c.secondary))
                        })
                        .on_press(prev_month)
                        .child(icon::draw(icon::outlined::CHEVRON_LEFT).size(px(20.0))),
                )
                .child(
                    nsh_base::button()
                        .accessibility_label("Next month")
                        .size(px(40.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .hover(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.08,
                                )
                            })
                        })
                        .active(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.10,
                                )
                            })
                        })
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(|| theme().adaptive(|c| c.secondary))
                        })
                        .on_press(next_month)
                        .child(icon::draw(icon::outlined::CHEVRON_RIGHT).size(px(20.0))),
                ),
        );

    let grid = dynamic(move || {
        if picking_year.get() {
            let cur_y = view_year.get();
            let start_y = cur_y - 12;
            let mut y_rows = view().flex_col().gap(px(6.0)).px(px(16.0)).pb(px(16.0));
            for r in 0..9 {
                let mut row = view().flex_row().justify_between().gap(px(8.0));
                for c in 0..3 {
                    let yr = start_y + r * 3 + c;
                    let active = yr == cur_y;
                    row = row.child(
                        nsh_base::button()
                            .accessibility_label(yr.to_string())
                            .flex_1()
                            .h(px(36.0))
                            .rounded_full()
                            .items_center()
                            .justify_center()
                            .bg(move || {
                                if active {
                                    theme().adaptive(|c| c.primary)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .text_color(move || {
                                if active {
                                    theme().adaptive(|c| c.on_primary)
                                } else {
                                    theme().adaptive(|c| c.on_surface)
                                }
                            })
                            .hover(|s| {
                                s.bg(move || {
                                    let base = if active {
                                        theme().adaptive(|c| c.primary)
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    };
                                    let ink = if active {
                                        theme().adaptive(|c| c.on_primary)
                                    } else {
                                        theme().adaptive(|c| c.on_surface)
                                    };
                                    state_layer(base, ink, 0.08)
                                })
                            })
                            .on_press(move || {
                                view_year.set(yr);
                                picking_year.set(false);
                            })
                            .child(text(SharedString::from(yr.to_string())).state_inline_style(
                                || {
                                    design(|d| {
                                        d.text_style(TypographyToken::BodyMedium).style()
                                    })
                                },
                            )),
                    );
                }
                y_rows = y_rows.child(row);
            }
            return Some(
                scroll()
                    .h(px(236.0))
                    .child(y_rows)
                    .into_element(),
            );
        }

        let y = view_year.get();
        let m = view_month.get();
        let first_wd = weekday_sun0(y, m, 1);
        let total_days = days_in_month(y, m);
        let (sel_start, sel_end) = parse_range(&props.value.get());
        let anchor = range_anchor.get();
        let hover_preview = if props.mode.get() == DatePickerMode::Range {
            match (anchor, hovered_day.get()) {
                (Some(a), Some(b)) if a != b => {
                    if a < b {
                        Some((a, b))
                    } else {
                        Some((b, a))
                    }
                }
                _ => None,
            }
        } else {
            None
        };

        let mut rows = view()
            .flex_col()
            .w_full()
            .px(px(12.0))
            .pb(px(16.0))
            .gap(px(2.0))
            .bind_translate_x(&month_slide)
            .bind_opacity(&month_alpha);
        let mut day = 1u32;
        for row_idx in 0..6 {
            if day > total_days {
                break;
            }
            let mut row = view().flex_row().w_full();
            for col in 0..7 {
                let cell_idx = row_idx * 7 + col;
                if cell_idx < first_wd || day > total_days {
                    row = row.child(view().flex_1().min_w(px(40.0)).h(px(40.0)));
                } else {
                    let current = Ymd {
                        year: y,
                        month: m,
                        day,
                    };
                    let has_span = matches!((sel_start, sel_end), (Some(a), Some(b)) if a < b);
                    let is_start = has_span && sel_start == Some(current);
                    let is_end = has_span && sel_end == Some(current);
                    let is_selected = sel_start == Some(current)
                        || sel_end == Some(current)
                        || anchor == Some(current);
                    let in_range = matches!((sel_start, sel_end), (Some(a), Some(b)) if current > a && current < b);
                    let in_preview = matches!(hover_preview, Some((a, b)) if current > a && current < b);
                    let is_preview_end = matches!(hover_preview, Some((a, b)) if (current == a || current == b) && !is_selected);
                    let btn_bg = move || {
                        if is_selected {
                            theme().adaptive(|c| c.primary)
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    };
                    let fg = move || {
                        if is_selected {
                            theme().adaptive(|c| c.on_primary)
                        } else if in_range {
                            theme().adaptive(|c| c.on_primary_container)
                        } else {
                            theme().adaptive(|c| c.on_surface)
                        }
                    };
                    let band = if in_range {
                        let round_left = col == 0 || day == 1;
                        let round_right = col == 6 || day == total_days;
                        Some(
                            view()
                                .absolute()
                                .inset_0()
                                .pointer_events(PointerEvents::None)
                                .bg(|| theme().adaptive(|c| c.primary_container))
                                .bind_transform(TransformKind::ScaleX, &range_reveal)
                                .bind_opacity(&range_reveal)
                                .style_when(move || round_left, |s| s.rounded_l(px(20.0)))
                                .style_when(move || round_right, |s| s.rounded_r(px(20.0))),
                        )
                    } else if in_preview {
                        let round_left = col == 0 || day == 1;
                        let round_right = col == 6 || day == total_days;
                        Some(
                            view()
                                .absolute()
                                .inset_0()
                                .pointer_events(PointerEvents::None)
                                .bg(|| theme().adaptive(|c| c.primary_container).opacity(0.45))
                                .style_when(move || round_left, |s| s.rounded_l(px(20.0)))
                                .style_when(move || round_right, |s| s.rounded_r(px(20.0))),
                        )
                    } else if is_start && col < 6 && day < total_days {
                        Some(
                            view()
                                .absolute()
                                .right_0()
                                .top_0()
                                .bottom_0()
                                .w(relative(0.5))
                                .pointer_events(PointerEvents::None)
                                .bg(|| theme().adaptive(|c| c.primary_container))
                                .bind_opacity(&range_reveal),
                        )
                    } else if is_end && col > 0 && day > 1 {
                        Some(
                            view()
                                .absolute()
                                .left_0()
                                .top_0()
                                .bottom_0()
                                .w(relative(0.5))
                                .pointer_events(PointerEvents::None)
                                .bg(|| theme().adaptive(|c| c.primary_container))
                                .bind_opacity(&range_reveal),
                        )
                    } else {
                        None
                    };
                    let label_str = SharedString::from(day.to_string());
                    let cell = view()
                        .relative()
                        .flex_1()
                        .min_w(px(40.0))
                        .h(px(40.0))
                        .items_center()
                        .justify_center()
                        .when_some(band, |v, b| v.child(b))
                        .when(is_selected, |v| {
                            v.child(
                                view()
                                    .absolute()
                                    .size(px(40.0))
                                    .rounded_full()
                                    .pointer_events(PointerEvents::None)
                                    .bg(|| theme().adaptive(|c| c.primary))
                                    .bind_transform(TransformKind::Scale, &sel_pop),
                            )
                        })
                        .when(is_preview_end, |v| {
                            v.child(
                                view()
                                    .absolute()
                                    .size(px(40.0))
                                    .rounded_full()
                                    .pointer_events(PointerEvents::None)
                                    .border_1()
                                    .border_color(|| theme().adaptive(|c| c.primary)),
                            )
                        })
                        .child(
                            nsh_base::button()
                                .accessibility_label(current.format())
                                .size(px(40.0))
                                .rounded_full()
                                .items_center()
                                .justify_center()
                                .bg(AdaptiveColor::TRANSPARENT)
                                .text_color(fg)
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    if range_anchor.get_untracked().is_some() {
                                        hovered_day.set(Some(current));
                                    }
                                })
                                .hover(|s| {
                                    s.bg(move || {
                                        state_layer(btn_bg(), fg(), 0.08)
                                    })
                                })
                                .active(|s| {
                                    s.bg(move || {
                                        state_layer(btn_bg(), fg(), 0.10)
                                    })
                                })
                                .focus_visible(|s| {
                                    s.outline(px(2.0))
                                        .outline_offset(px(2.0))
                                        .outline_color(|| theme().adaptive(|c| c.secondary))
                                })
                                .on_press(move || match props.mode.get_untracked() {
                                    DatePickerMode::Single => {
                                        trigger_select_anim(false);
                                        cx.emit(DatePickerEvent::Change(current.format()));
                                    }
                                    DatePickerMode::Range => {
                                        if let Some(start) = range_anchor.get_untracked() {
                                            let (a, b) = if current < start {
                                                (current, start)
                                            } else {
                                                (start, current)
                                            };
                                            range_anchor.set(None);
                                            trigger_select_anim(a < b);
                                            cx.emit(DatePickerEvent::Change(format!(
                                                "{}..{}",
                                                a.format(),
                                                b.format()
                                            )));
                                        } else {
                                            range_anchor.set(Some(current));
                                            trigger_select_anim(false);
                                            cx.emit(DatePickerEvent::Change(current.format()));
                                        }
                                    }
                                })
                                .child(text(label_str).state_inline_style(|| {
                                    design(|d| {
                                        d.text_style(TypographyToken::BodyMedium).style()
                                    })
                                })),
                        );
                    row = row.child(cell);
                    day += 1;
                }
            }
            rows = rows.child(row);
        }
        Some(rows.into_element())
    });

    view()
        .w_full()
        .min_w(px(328.0))
        .max_w(px(360.0))
        .flex_col()
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(|| theme().adaptive(|c| c.surface_container_high))
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .state_inline_style(move || {
            if props.elevated.get() {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .child(header)
        .child(nav_bar)
        .child(dynamic(move || {
            if picking_year.get() {
                None
            } else {
                let mut wr = view().flex_row().w_full().px(px(12.0)).pb(px(4.0));
                for wd in ["S", "M", "T", "W", "T", "F", "S"] {
                    wr = wr.child(
                        view()
                            .flex_1()
                            .min_w(px(40.0))
                            .h(px(32.0))
                            .items_center()
                            .justify_center()
                            .child(
                                text(wd)
                                    .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                                    .state_inline_style(|| {
                                        design(|d| d.text_style(TypographyToken::BodySmall).style())
                                    }),
                            ),
                    );
                }
                Some(wr)
            }
        }))
        .child(grid)
}

/// Interaction mode of a Material 3 [`TimePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimePickerMode {
    /// Interactive circular clock dial.
    #[default]
    Dial,
    /// Numeric stepper / keyboard input mode.
    Input,
}

/// Properties for [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerProps {
    /// `dial` (clock face) or `input` (numeric fields).
    #[prop(default)]
    pub mode: Prop<TimePickerMode>,
    /// Selected time in 24-hour `"HH:MM"` format (default `"09:30"`).
    #[prop(default = SharedString::from("09:30"))]
    pub value: Prop<SharedString>,
    /// Use 24-hour format instead of 12-hour AM/PM (`false` by default).
    #[prop(default)]
    pub is_24h: Prop<bool>,
    /// Optional header title (`"Select time"` by default).
    pub title: Prop<Option<SharedString>>,
    /// Show the built-in Dial / Keyboard Input mode toggle button (`true` by default).
    #[prop(default = true)]
    pub show_mode_toggle: Prop<bool>,
    /// Apply elevation shadow to the picker card (`true` by default; disabled inside dialogs).
    #[prop(default = true)]
    pub elevated: Prop<bool>,
}

/// Events emitted by [`TimePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerEvent {
    /// Emitted when the selected time changes (`"HH:MM"`).
    #[args(value)]
    Change(String),
}

fn parse_hm(raw: &str) -> (u32, u32) {
    let mut parts = raw.trim().split(':');
    let h = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(9)
        .min(23);
    let m = parts
        .next()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(30)
        .min(59);
    (h, m)
}

fn fmt_hm(h: u32, m: u32) -> String {
    format!("{:02}:{:02}", h % 24, m % 60)
}

/// A Material 3 Expressive Time Picker supporting interactive draggable Dial and Input modes
/// with spring mode transitions and shortest-arc clock hand + orb rotation.
#[component]
pub fn TimePicker(props: TimePickerProps, cx: Scope<TimePickerEvent>) -> impl IntoElement {
    let motion = crate::theme::motion();
    let editing_minutes = signal(false);
    let mode_override = signal(None::<TimePickerMode>);
    let active_mode = move || mode_override.get().unwrap_or_else(|| props.mode.get());
    let card_ref = element_ref();
    let mode_scale = animated_value(1.0);
    let mode_alpha = animated_value(1.0);
    let last_mode = std::cell::Cell::new(untracked(active_mode));

    effect(move || {
        let mode = active_mode();
        let changed = last_mode.replace(mode) != mode;
        if motion.reduced() {
            mode_scale.set(1.0);
            mode_alpha.set(1.0);
        } else if changed {
            card_ref.animate_layout(LayoutTransition::spring(
                motion.spring(MotionToken::DefaultSpatial),
            ));
            mode_scale.set(0.92);
            mode_alpha.set(0.0);
            mode_scale.spring(1.0, motion.spring(MotionToken::FastSpatial));
            mode_alpha.spring(1.0, motion.spring(MotionToken::FastEffects));
        }
    });

    let target_deg = move || {
        let (h, m) = parse_hm(&props.value.get());
        if editing_minutes.get() {
            (m as f32) * 6.0
        } else {
            ((h % 12) as f32) * 30.0
        }
    };
    let init_deg = untracked(target_deg);
    let last_deg = std::cell::Cell::new(init_deg);
    let hand_deg = animated_value(init_deg);
    effect(move || {
        let raw = target_deg();
        let prev = last_deg.get();
        let delta = ((raw - prev + 540.0).rem_euclid(360.0)) - 180.0;
        let next = prev + delta;
        last_deg.set(next);
        if motion.reduced() {
            hand_deg.set(next);
        } else {
            hand_deg.spring(next, motion.spring(MotionToken::FastSpatial));
        }
    });

    let emit_hm = move |h: u32, m: u32| {
        cx.emit(TimePickerEvent::Change(fmt_hm(h, m)));
    };

    let header = view()
        .flex_col()
        .gap(px(12.0))
        .child(
            text(move || {
                props
                    .title
                    .get()
                    .unwrap_or_else(|| SharedString::from("Select time"))
            })
            .text_color(|| theme().adaptive(|c| c.on_surface_variant))
            .state_inline_style(|| {
                design(|d| d.text_style(TypographyToken::LabelMedium).style())
            }),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    nsh_base::button()
                        .accessibility_label("Hour")
                        .w(px(76.0))
                        .h(px(64.0))
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::Small))))
                        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                        .items_center()
                        .justify_center()
                        .bg(move || {
                            if !editing_minutes.get() {
                                theme().adaptive(|c| c.primary_container)
                            } else {
                                theme().adaptive(|c| c.surface_container_highest)
                            }
                        })
                        .text_color(move || {
                            if !editing_minutes.get() {
                                theme().adaptive(|c| c.on_primary_container)
                            } else {
                                theme().adaptive(|c| c.on_surface)
                            }
                        })
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(|| theme().adaptive(|c| c.secondary))
                        })
                        .on_press(move || editing_minutes.set(false))
                        .child(
                            text(move || {
                                let (h, _) = parse_hm(&props.value.get());
                                let disp = if props.is_24h.get() {
                                    h
                                } else {
                                    let r = h % 12;
                                    if r == 0 { 12 } else { r }
                                };
                                SharedString::from(format!("{disp:02}"))
                            })
                            .state_inline_style(|| {
                                design(|d| d.text_style(TypographyToken::DisplaySmall).style())
                            }),
                        ),
                )
                .child(
                    text(":")
                        .text_color(|| theme().adaptive(|c| c.on_surface))
                        .state_inline_style(|| {
                            design(|d| d.text_style(TypographyToken::DisplaySmall).style())
                        }),
                )
                .child(
                    nsh_base::button()
                        .accessibility_label("Minute")
                        .w(px(76.0))
                        .h(px(64.0))
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::Small))))
                        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                        .items_center()
                        .justify_center()
                        .bg(move || {
                            if editing_minutes.get() {
                                theme().adaptive(|c| c.primary_container)
                            } else {
                                theme().adaptive(|c| c.surface_container_highest)
                            }
                        })
                        .text_color(move || {
                            if editing_minutes.get() {
                                theme().adaptive(|c| c.on_primary_container)
                            } else {
                                theme().adaptive(|c| c.on_surface)
                            }
                        })
                        .focus_visible(|s| {
                            s.outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(|| theme().adaptive(|c| c.secondary))
                        })
                        .on_press(move || editing_minutes.set(true))
                        .child(
                            text(move || {
                                let (_, m) = parse_hm(&props.value.get());
                                SharedString::from(format!("{m:02}"))
                            })
                            .state_inline_style(|| {
                                design(|d| d.text_style(TypographyToken::DisplaySmall).style())
                            }),
                        ),
                )
                .child(dynamic(move || {
                    if props.is_24h.get() {
                        return None;
                    }
                    let (h, m) = parse_hm(&props.value.get());
                    let is_pm = h >= 12;
                    Some(
                        view()
                            .flex_col()
                            .h(px(64.0))
                            .w(px(48.0))
                            .rounded(px(design(|d| d.shapes.corner(ShapeToken::Small))))
                            .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                            .overflow_hidden()
                            .border_1()
                            .border_color(|| theme().adaptive(|c| c.outline))
                            .child(
                                nsh_base::button()
                                    .accessibility_label("AM")
                                    .flex_1()
                                    .items_center()
                                    .justify_center()
                                    .bg(move || {
                                        if !is_pm {
                                            theme().adaptive(|c| c.tertiary_container)
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .text_color(move || {
                                        if !is_pm {
                                            theme().adaptive(|c| c.on_tertiary_container)
                                        } else {
                                            theme().adaptive(|c| c.on_surface_variant)
                                        }
                                    })
                                    .on_press(move || {
                                        if is_pm {
                                            emit_hm(h - 12, m);
                                        }
                                    })
                                    .child(text("AM").state_inline_style(|| {
                                        design(|d| {
                                            d.typography
                                                .resolve(TypographyToken::LabelMedium)
                                                .style()
                                        })
                                    })),
                            )
                            .child(
                                nsh_base::button()
                                    .accessibility_label("PM")
                                    .flex_1()
                                    .items_center()
                                    .justify_center()
                                    .border_t_1()
                                    .border_color(|| theme().adaptive(|c| c.outline))
                                    .bg(move || {
                                        if is_pm {
                                            theme().adaptive(|c| c.tertiary_container)
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .text_color(move || {
                                        if is_pm {
                                            theme().adaptive(|c| c.on_tertiary_container)
                                        } else {
                                            theme().adaptive(|c| c.on_surface_variant)
                                        }
                                    })
                                    .on_press(move || {
                                        if !is_pm {
                                            emit_hm(h + 12, m);
                                        }
                                    })
                                    .child(text("PM").state_inline_style(|| {
                                        design(|d| {
                                            d.typography
                                                .resolve(TypographyToken::LabelMedium)
                                                .style()
                                        })
                                    })),
                            ),
                    )
                })),
        );

    let body = dynamic(move || {
        let is_min = editing_minutes.get();
        let (h, m) = parse_hm(&props.value.get());
        let is_pm = h >= 12;

        match active_mode() {
            TimePickerMode::Dial => {
                // 12-position outer dial (+ inner 24h ring 00, 13..23 when `is_24h` and editing hours).
                let dial_size = 224.0_f32;
                let center = dial_size * 0.5;
                let outer_r = 86.0_f32;
                let inner_r = 52.0_f32;
                let show_24h_ring = props.is_24h.get() && !is_min;
                let is_inner_selected = show_24h_ring && (h == 0 || h >= 13);
                let active_r = if is_inner_selected { inner_r } else { outer_r };
                let selected_idx = if is_min {
                    ((m + 2) / 5) % 12
                } else {
                    h % 12
                };

                let apply_dial_point = move |x: f32, y: f32| {
                    let dx = x - center;
                    let dy = y - center;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist < 10.0 {
                        return;
                    }
                    let deg = (dy.atan2(dx).to_degrees() + 90.0).rem_euclid(360.0);
                    let (cur_h, cur_m) = parse_hm(&props.value.get_untracked());
                    if editing_minutes.get_untracked() {
                        let next_m = ((deg / 6.0).round() as u32) % 60;
                        if next_m != cur_m {
                            emit_hm(cur_h, next_m);
                        }
                    } else if props.is_24h.get_untracked() {
                        let idx = ((deg / 30.0).round() as u32) % 12;
                        let inner = dist < (inner_r + outer_r) * 0.5;
                        let next_h = if inner {
                            if idx == 0 { 0 } else { idx + 12 }
                        } else if idx == 0 {
                            12
                        } else {
                            idx
                        };
                        if next_h != cur_h {
                            emit_hm(next_h, cur_m);
                        }
                    } else {
                        let cur_pm = cur_h >= 12;
                        let idx = ((deg / 30.0).round() as u32) % 12;
                        let next_h = if cur_pm { idx + 12 } else { idx };
                        if next_h != cur_h {
                            emit_hm(next_h, cur_m);
                        }
                    }
                };

                let mut dial = view()
                    .relative()
                    .size(px(dial_size))
                    .self_center()
                    .rounded_full()
                    .bg(|| theme().adaptive(|c| c.surface_container_highest))
                    .claim_touches(TouchClaim::on_start().ask(|req: &ClaimRequest| req.claim()))
                    .keep_touches(true)
                    .on_responder_grant(move |e: &ResponderEvent| {
                        apply_dial_point(e.location.x.0, e.location.y.0);
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        apply_dial_point(e.location.x.0, e.location.y.0);
                    })
                    .on_responder_release(move |_: &ResponderEvent| {
                        if !editing_minutes.get_untracked() {
                            editing_minutes.set(true);
                        }
                    });

                // Rotating clock hand + traveling 36px primary selection orb at its tip
                dial = dial
                    .child(
                        view()
                            .absolute()
                            .left(px(center - 18.0))
                            .top(px(center - active_r - 18.0))
                            .w(px(36.0))
                            .h(px(active_r + 18.0))
                            .items_center()
                            .pointer_events(PointerEvents::None)
                            .style_with(move |s| {
                                s.transform_origin(TransformOrigin {
                                    x: DefiniteLength::Fraction(Percentage(0.5)),
                                    y: DefiniteLength::Absolute(AbsoluteLength::Points(px(
                                        active_r + 18.0,
                                    ))),
                                    z: Points::ZERO,
                                })
                            })
                            .bind_rotate(&hand_deg)
                            .child(
                                view()
                                    .size(px(36.0))
                                    .rounded_full()
                                    .bg(|| theme().adaptive(|c| c.primary)),
                            )
                            .child(
                                view()
                                    .w(px(2.0))
                                    .h(px((active_r - 18.0).max(0.0)))
                                    .bg(|| theme().adaptive(|c| c.primary)),
                            ),
                    )
                    .child(
                        view()
                            .absolute()
                            .left(px(center - 4.0))
                            .top(px(center - 4.0))
                            .size(px(8.0))
                            .rounded_full()
                            .pointer_events(PointerEvents::None)
                            .bg(|| theme().adaptive(|c| c.primary)),
                    );

                for idx in 0..12u32 {
                    let angle = (idx as f32) * (std::f32::consts::TAU / 12.0)
                        - std::f32::consts::FRAC_PI_2;
                    let cx_pt = center + outer_r * angle.cos();
                    let cy_pt = center + outer_r * angle.sin();
                    let active = idx == selected_idx && !is_inner_selected;
                    let label_num = if is_min {
                        idx * 5
                    } else if idx == 0 {
                        12
                    } else {
                        idx
                    };
                    let label = SharedString::from(if is_min {
                        format!("{label_num:02}")
                    } else {
                        label_num.to_string()
                    });

                    dial = dial.child(
                        view()
                            .absolute()
                            .left(px(cx_pt - 18.0))
                            .top(px(cy_pt - 18.0))
                            .size(px(36.0))
                            .items_center()
                            .justify_center()
                            .pointer_events(PointerEvents::None)
                            .text_color(move || {
                                if active {
                                    theme().adaptive(|c| c.on_primary)
                                } else {
                                    theme().adaptive(|c| c.on_surface)
                                }
                            })
                            .transition_colors()
                            .style_with(MotionToken::FastEffects.transition())
                            .child(text(label).state_inline_style(|| {
                                design(|d| {
                                    d.text_style(TypographyToken::BodyMedium).style()
                                })
                            })),
                    );

                    if show_24h_ring {
                        let ix = center + inner_r * angle.cos();
                        let iy = center + inner_r * angle.sin();
                        let inner_active = idx == selected_idx && is_inner_selected;
                        let inner_label = SharedString::from(if idx == 0 {
                            "00".to_owned()
                        } else {
                            (idx + 12).to_string()
                        });
                        dial = dial.child(
                            view()
                                .absolute()
                                .left(px(ix - 16.0))
                                .top(px(iy - 16.0))
                                .size(px(32.0))
                                .items_center()
                                .justify_center()
                                .pointer_events(PointerEvents::None)
                                .text_color(move || {
                                    if inner_active {
                                        theme().adaptive(|c| c.on_primary)
                                    } else {
                                        theme().adaptive(|c| c.on_surface_variant)
                                    }
                                })
                                .transition_colors()
                                .style_with(MotionToken::FastEffects.transition())
                                .child(text(inner_label).state_inline_style(|| {
                                    design(|d| {
                                        d.text_style(TypographyToken::LabelMedium).style()
                                    })
                                })),
                        );
                    }
                }
                Some(
                    dial.bind_transform(TransformKind::Scale, &mode_scale)
                        .bind_opacity(&mode_alpha)
                        .into_element(),
                )
            }
            TimePickerMode::Input => {
                // Direct keyboard input fields for Hour & Minute + quick steppers.
                let disp_h = if props.is_24h.get() {
                    h
                } else {
                    let r = h % 12;
                    if r == 0 { 12 } else { r }
                };
                let is_24h_val = props.is_24h.get();
                let num_box = |label: &'static str,
                               val: String,
                               on_edit: Box<dyn Fn(&str)>,
                               dec: Box<dyn Fn()>,
                               inc: Box<dyn Fn()>| {
                    view()
                        .flex_1()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            view()
                                .h(px(48.0))
                                .px(px(8.0))
                                .rounded(px(design(|d| d.shapes.corner(ShapeToken::Small))))
                                .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                                .bg(|| theme().adaptive(|c| c.surface_container_highest))
                                .items_center()
                                .justify_center()
                                .child(
                                    nsh_base::input()
                                        .w_full()
                                        .text_center()
                                        .max_length(2)
                                        .value(val)
                                        .text_color(|| theme().adaptive(|c| c.on_surface))
                                        .state_inline_style(|| {
                                            design(|d| {
                                                d.typography
                                                    .resolve(TypographyToken::HeadlineSmall)
                                                    .style()
                                            })
                                        })
                                        .on_change(move |s: &str| on_edit(s)),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    text(label)
                                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                                        .state_inline_style(|| {
                                            design(|d| {
                                                d.typography
                                                    .resolve(TypographyToken::LabelSmall)
                                                    .style()
                                            })
                                        }),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .gap(px(4.0))
                                        .child(
                                            nsh_base::button()
                                                .accessibility_label(format!("Decrease {label}"))
                                                .size(px(28.0))
                                                .rounded_full()
                                                .items_center()
                                                .justify_center()
                                                .bg(|| {
                                                    theme()
                                                        .adaptive(|c| c.surface_container_highest)
                                                })
                                                .text_color(|| theme().adaptive(|c| c.on_surface))
                                                .on_press(dec)
                                                .child(
                                                    icon::draw(icon::outlined::REMOVE)
                                                        .size(px(14.0)),
                                                ),
                                        )
                                        .child(
                                            nsh_base::button()
                                                .accessibility_label(format!("Increase {label}"))
                                                .size(px(28.0))
                                                .rounded_full()
                                                .items_center()
                                                .justify_center()
                                                .bg(|| {
                                                    theme()
                                                        .adaptive(|c| c.surface_container_highest)
                                                })
                                                .text_color(|| theme().adaptive(|c| c.on_surface))
                                                .on_press(inc)
                                                .child(
                                                    icon::draw(icon::outlined::ADD).size(px(14.0)),
                                                ),
                                        ),
                                ),
                        )
                };

                Some(
                    view()
                        .flex_row()
                        .gap(px(12.0))
                        .bind_transform(TransformKind::Scale, &mode_scale)
                        .bind_opacity(&mode_alpha)
                        .child(num_box(
                            "Hour",
                            format!("{disp_h:02}"),
                            Box::new(move |s: &str| {
                                if let Ok(v) = s.trim().parse::<u32>() {
                                    let clamped = if is_24h_val {
                                        v.min(23)
                                    } else {
                                        let h12 = v.clamp(1, 12) % 12;
                                        if is_pm { h12 + 12 } else { h12 }
                                    };
                                    emit_hm(clamped, m);
                                }
                            }),
                            Box::new(move || emit_hm((h + 23) % 24, m)),
                            Box::new(move || emit_hm((h + 1) % 24, m)),
                        ))
                        .child(num_box(
                            "Minute",
                            format!("{m:02}"),
                            Box::new(move |s: &str| {
                                if let Ok(v) = s.trim().parse::<u32>() {
                                    emit_hm(h, v.min(59));
                                }
                            }),
                            Box::new(move || emit_hm(h, (m + 59) % 60)),
                            Box::new(move || emit_hm(h, (m + 1) % 60)),
                        ))
                        .into_element(),
                )
            }
        }
    });

    let mode_toggle = dynamic(move || {
        if !props.show_mode_toggle.get() {
            return None;
        }
        let is_dial = active_mode() == TimePickerMode::Dial;
        let sym = if is_dial {
            icon::outlined::KEYBOARD
        } else {
            icon::outlined::SCHEDULE
        };
        let label = if is_dial {
            "Switch to text input"
        } else {
            "Switch to clock dial"
        };
        Some(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    nsh_base::button()
                        .accessibility_label(label)
                        .size(px(40.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .text_color(|| theme().adaptive(|c| c.on_surface_variant))
                        .hover(|s| {
                            s.bg(|| {
                                state_layer(
                                    AdaptiveColor::TRANSPARENT,
                                    theme().adaptive(|c| c.on_surface_variant),
                                    0.08,
                                )
                            })
                        })
                        .on_press(move || {
                            let next = match active_mode() {
                                TimePickerMode::Dial => TimePickerMode::Input,
                                TimePickerMode::Input => TimePickerMode::Dial,
                            };
                            mode_override.set(Some(next));
                        })
                        .child(icon::draw(sym).size(px(22.0))),
                ),
        )
    });

    view()
        .element_ref(&card_ref)
        .w_full()
        .max_w(px(280.0))
        .flex_col()
        .p(px(20.0))
        .gap(px(16.0))
        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
        .bg(|| theme().adaptive(|c| c.surface_container_high))
        .text_color(|| theme().adaptive(|c| c.on_surface))
        .state_inline_style(move || {
            if props.elevated.get() {
                Elevation::Level1.surface_style()
            } else {
                Elevation::Level0.surface_style()
            }
        })
        .transition_colors()
        .style_with(MotionToken::DefaultEffects.transition())
        .child(header)
        .child(body)
        .child(mode_toggle)
}

/// Events emitted by [`DatePickerDialog`] and [`TimePickerDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerDialogEvent {
    /// User confirmed the selected date or time.
    #[args(value)]
    Confirm(String),
    /// User cancelled or dismissed the dialog.
    Dismiss,
}

/// Properties for [`DatePickerDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerDialogProps {
    /// Whether the dialog is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// `single` or `range` date selection.
    #[prop(default)]
    pub mode: Prop<DatePickerMode>,
    /// Current date or range value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional header title.
    pub title: Prop<Option<SharedString>>,
    /// Confirm button label (`"OK"` by default).
    #[prop(default = SharedString::from("OK"))]
    pub confirm_label: Prop<SharedString>,
    /// Cancel button label (`"Cancel"` by default).
    #[prop(default = SharedString::from("Cancel"))]
    pub cancel_label: Prop<SharedString>,
}

/// A Material 3 modal Dialog hosting a [`DatePicker`] with Cancel and OK actions.
#[component]
pub fn DatePickerDialog(
    props: DatePickerDialogProps,
    cx: Scope<PickerDialogEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let draft = signal(props.value.get_untracked());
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
                    cx.emit(PickerDialogEvent::Dismiss);
                }
            };

            let backdrop = overlay()
                .inset_0()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                .bind_opacity(&progress)
                .on_press(dismiss);

            let card = overlay()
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
                        .w_full()
                        .max_w(px(360.0))
                        .flex_col()
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
                        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                        .overflow_hidden()
                        .bg(|| theme().adaptive(|c| c.surface_container_high))
                        .state_inline_style(|| Elevation::Level3.surface_style())
                        .bind_opacity(&progress)
                        .bind_transform(TransformKind::Scale, &scale)
                        .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                        .child(
                            date_picker()
                                .mode(props.mode)
                                .value(draft)
                                .title(props.title)
                                .elevated(false)
                                .on_change(move |val: &String| {
                                    draft.set(SharedString::from(val.clone()))
                                }),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap(px(8.0))
                                .px(px(16.0))
                                .pb(px(16.0))
                                .child(
                                    crate::button()
                                        .label(props.cancel_label)
                                        .variant(Some(crate::ButtonVariant::Text))
                                        .on_press(dismiss),
                                )
                                .child(
                                    crate::button()
                                        .label(props.confirm_label)
                                        .variant(Some(crate::ButtonVariant::Text))
                                        .on_press(move || {
                                            cx.emit(PickerDialogEvent::Confirm(
                                                draft.get_untracked().to_string(),
                                            ));
                                            dismiss();
                                        }),
                                ),
                        ),
                );

            nsh_base::dialog()
                .label("Select date")
                .status_bar_translucent(true)
                .animation(nsh_core::ModalAnimation::None)
                .close_on_escape(false)
                .close_on_swipe(false)
                .close_on_backdrop_press(false)
                .auto_focus(true)
                .on_cancel(dismiss)
                .child(backdrop)
                .child(card)
        },
    )
}

/// Properties for [`TimePickerDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerDialogProps {
    /// Whether the dialog is open.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Initial interaction mode (`dial` or `input`).
    #[prop(default)]
    pub mode: Prop<TimePickerMode>,
    /// Current time in `"HH:MM"` format.
    #[prop(default = SharedString::from("09:30"))]
    pub value: Prop<SharedString>,
    /// Use 24-hour format.
    #[prop(default)]
    pub is_24h: Prop<bool>,
    /// Optional header title.
    pub title: Prop<Option<SharedString>>,
    /// Confirm button label (`"OK"` by default).
    #[prop(default = SharedString::from("OK"))]
    pub confirm_label: Prop<SharedString>,
    /// Cancel button label (`"Cancel"` by default).
    #[prop(default = SharedString::from("Cancel"))]
    pub cancel_label: Prop<SharedString>,
}

/// A Material 3 modal Dialog hosting a [`TimePicker`] with built-in mode toggle and Cancel / OK actions.
#[component]
pub fn TimePickerDialog(
    props: TimePickerDialogProps,
    cx: Scope<PickerDialogEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let mounted = signal(false);

    when(
        move || props.open.get() || mounted.get(),
        move || {
            let draft = signal(props.value.get_untracked());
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
                    cx.emit(PickerDialogEvent::Dismiss);
                }
            };

            let backdrop = overlay()
                .inset_0()
                .focusable(false)
                .accessibility_elements_hidden(true)
                .bg(|| theme().adaptive(|c| c.scrim).opacity(0.32))
                .bind_opacity(&progress)
                .on_press(dismiss);

            let card = overlay()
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
                        .flex_col()
                        .rounded(px(design(|d| d.shapes.corner(ShapeToken::ExtraLarge))))
                        .style_with(|s| s.border_curve(design(|d| d.shapes.border_curve())))
                        .overflow_hidden()
                        .bg(|| theme().adaptive(|c| c.surface_container_high))
                        .state_inline_style(|| Elevation::Level3.surface_style())
                        .bind_opacity(&progress)
                        .bind_transform(TransformKind::Scale, &scale)
                        .on_layout(move |_: &Bounds<Points>| mounted.set(true))
                        .child(
                            time_picker()
                                .mode(props.mode)
                                .value(draft)
                                .is_24h(props.is_24h)
                                .title(props.title)
                                .show_mode_toggle(true)
                                .elevated(false)
                                .on_change(move |val: &String| {
                                    draft.set(SharedString::from(val.clone()))
                                }),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap(px(8.0))
                                .px(px(16.0))
                                .pb(px(16.0))
                                .child(
                                    crate::button()
                                        .label(props.cancel_label)
                                        .variant(Some(crate::ButtonVariant::Text))
                                        .on_press(dismiss),
                                )
                                .child(
                                    crate::button()
                                        .label(props.confirm_label)
                                        .variant(Some(crate::ButtonVariant::Text))
                                        .on_press(move || {
                                            cx.emit(PickerDialogEvent::Confirm(
                                                draft.get_untracked().to_string(),
                                            ));
                                            dismiss();
                                        }),
                                ),
                        ),
                );

            nsh_base::dialog()
                .label("Select time")
                .status_bar_translucent(true)
                .animation(nsh_core::ModalAnimation::None)
                .close_on_escape(false)
                .close_on_swipe(false)
                .close_on_backdrop_press(false)
                .auto_focus(true)
                .on_cancel(dismiss)
                .child(backdrop)
                .child(card)
        },
    )
}

/// Properties for [`DatePickerPopover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerPopoverProps {
    /// Controlled open state (omit for uncontrolled toggle on trigger press).
    pub open: Prop<Option<bool>>,
    /// `single` or `range` date selection.
    #[prop(default)]
    pub mode: Prop<DatePickerMode>,
    /// Selected date or range value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional header title.
    pub title: Prop<Option<SharedString>>,
    /// Preferred popover side (`bottom` by default).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (`start` by default).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Trigger element that opens the popover.
    pub trigger: Prop<Option<Slot>>,
}

/// A Material 3 anchored popover hosting a [`DatePicker`].
#[component]
pub fn DatePickerPopover(
    props: DatePickerPopoverProps,
    cx: Scope<DatePickerEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let internal_open = signal(false);
    let controlled = props.open;
    let is_open = move || controlled.get().unwrap_or_else(|| internal_open.get());

    nsh_base::popover()
        .open(move || Some(is_open()))
        .placement(props.placement)
        .align(props.align)
        .offset(px(6.0))
        .margin(px(8.0))
        .popup_starting_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.95)
            }
        })
        .popup_ending_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.97)
            }
        })
        .popup_style(|s| {
            s.transition_all()
                .style_with(MotionToken::FastSpatial.transition())
        })
        .on_open_change(move |ev: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = ev
                && controlled.get_untracked().is_none()
            {
                internal_open.set(*next);
            }
        })
        .trigger(view().child(props.trigger.place(move |slot| {
            slot.on_press(move || {
                if controlled.get_untracked().is_none() {
                    internal_open.set(!internal_open.get_untracked());
                }
            })
        })))
        .child(
            date_picker()
                .mode(props.mode)
                .value(props.value)
                .title(props.title)
                .on_change(move |val: &String| {
                    cx.emit(DatePickerEvent::Change(val.clone()));
                    if props.mode.get_untracked() == DatePickerMode::Single
                        && controlled.get_untracked().is_none()
                    {
                        internal_open.set(false);
                    }
                }),
        )
}

/// Properties for [`TimePickerPopover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerPopoverProps {
    /// Controlled open state (omit for uncontrolled toggle on trigger press).
    pub open: Prop<Option<bool>>,
    /// Initial interaction mode (`dial` or `input`).
    #[prop(default)]
    pub mode: Prop<TimePickerMode>,
    /// Selected time in `"HH:MM"` format.
    #[prop(default = SharedString::from("09:30"))]
    pub value: Prop<SharedString>,
    /// Use 24-hour format.
    #[prop(default)]
    pub is_24h: Prop<bool>,
    /// Optional header title.
    pub title: Prop<Option<SharedString>>,
    /// Preferred popover side (`bottom` by default).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (`start` by default).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Trigger element that opens the popover.
    pub trigger: Prop<Option<Slot>>,
}

/// A Material 3 anchored popover hosting a [`TimePicker`] with built-in mode toggle.
#[component]
pub fn TimePickerPopover(
    props: TimePickerPopoverProps,
    cx: Scope<TimePickerEvent>,
) -> impl IntoElement {
    let motion = crate::theme::motion();
    let internal_open = signal(false);
    let controlled = props.open;
    let is_open = move || controlled.get().unwrap_or_else(|| internal_open.get());

    nsh_base::popover()
        .open(move || Some(is_open()))
        .placement(props.placement)
        .align(props.align)
        .offset(px(6.0))
        .margin(px(8.0))
        .popup_starting_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.95)
            }
        })
        .popup_ending_style(move |s| {
            if motion.reduced() {
                s
            } else {
                s.opacity(0.0).scale(0.97)
            }
        })
        .popup_style(|s| {
            s.transition_all()
                .style_with(MotionToken::FastSpatial.transition())
        })
        .on_open_change(move |ev: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = ev
                && controlled.get_untracked().is_none()
            {
                internal_open.set(*next);
            }
        })
        .trigger(view().child(props.trigger.place(move |slot| {
            slot.on_press(move || {
                if controlled.get_untracked().is_none() {
                    internal_open.set(!internal_open.get_untracked());
                }
            })
        })))
        .child(
            time_picker()
                .mode(props.mode)
                .value(props.value)
                .is_24h(props.is_24h)
                .title(props.title)
                .show_mode_toggle(true)
                .on_change(move |val: &String| cx.emit(TimePickerEvent::Change(val.clone()))),
        )
}
