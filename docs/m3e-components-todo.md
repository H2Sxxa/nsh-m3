# Material 3 Expressive (M3E) Roadmap

Implementation checklist tracking `nsh-m3`'s coverage of the Material 3 & Material 3 Expressive design system and component suite.

---

## Foundations

- [x] **Color Roles & Dynamic Scheme** — Seed-based Material You palettes (`tonalSpot`, `vibrant`, `expressive`, `neutral`, `monochrome`, `fidelity`, `content`) and contrast tuning (`src/theme/palette.rs`, `src/theme/roles.rs`)
- [x] **Typography** — Complete 30-token scale (15 Baseline + 15 Emphasized) with `brandFont` / `plainFont` family separation (`src/theme/typography.rs`)
- [x] **Motion Physics** — Official Spatial & Effects spring tokens with `reduceMotion` support (`src/theme/motion.rs`)
- [x] **Shape Scale & Morphing** — Corner radius tokens and spring-animated polygon morphing (`src/theme/shape.rs`, `src/shape.rs`)
- [x] **Extended Shape Library** — All 35 AndroidX `MaterialShape` geometries with `<Shape>` morphing (`src/shape.rs`, `src/components/shape_view.rs`)
- [x] **Elevation & Shadows** — M3 tonal elevation and shadow tokens (`src/theme/elevation.rs`)
- [x] **ThemeProvider & ThemeReveal** — Scoped theming and circular reveal transitions (`src/theme/provider.rs`, `src/components/theme_reveal.rs`)
- [x] **Ripple & State Layer** — Ink ripple and hover/focus/pressed state layers (`src/interaction/ripple.rs`)
- [x] **Material Symbols Icons** — Tree-shakable SVG icon catalog (`outlined` / `rounded` / `sharp`) (`src/icon/`)
- [x] **Variable Font Custom Axes (`GRAD` / `ROND` / `opsz` / `wdth`)** — `TextStyle.fontVariationSettings`, `Typography` hooks (`autoOpsz`, `selectedGrade`, `darkGradeOffset`), composable presets (`M3.opticalTypography`, `M3.robotoFlexTypography`, `M3.googleSansFlexTypography`), and zero-CLS `GRAD` selection states (`src/theme/typography.rs`, [details](variable-fonts-todo.md))

---

## 1. Actions

- [x] **Button** *(M3E Upgraded)* — 5 variants, 5 sizes (XS–XL), Round/Square press corner morphing (`src/components/button/`)
- [x] **IconButton** *(M3E Upgraded)* — 4 variants, 5 sizes, press morphing, toggle `selected` state, and Narrow/Default/Wide widths (`src/components/button/`)
- [x] **ButtonGroup** *(M3E New)* — Standard (neighbor-squeeze spring linkage) and Connected (replacing SegmentedButton) (`src/components/button_group.rs`)
- [x] **SplitButton** *(M3E New)* — Primary action + trailing menu toggle across 5 sizes with corner morphing and 180° chevron rotation (`src/components/split_button.rs`)
- [x] **FAB (Floating Action Button)** *(M3E Upgraded)* — Small / Standard / Medium / Large (`src/components/fab.rs`)
- [x] **Extended FAB** *(M3E Upgraded)* — Small / Standard / Medium / Large with spring scroll-collapse (`src/components/fab.rs`)
- [x] **FAB Menu** *(M3E New)* — Staggered spring-animated secondary action menu (replacing Speed Dial) (`src/components/fab.rs`)

---

## 2. Navigation

- [x] **AppBar (Top App Bar)** *(M3E Upgraded)* — Small / CenterAligned / Medium / Large variants, subtitle, and spring collapse (`src/components/app_bar.rs`)
- [x] **Navigation Drawer** *(Deprecated in M3E)* — Modal drawer (`src/components/drawer.rs`); use expanded/modal `NavigationRail` instead
- [x] **Sidebar / Navigation Rail** *(M3E Upgraded)* — `Sidebar` and Standard/Modal `NavigationRail` (96dp collapsed ↔ expanded, `hideOnCollapse`, `NavigationRailSection`, badges, vertical arrangement, sliding active pill) (`src/components/sidebar.rs`, `src/components/navigation_rail.rs`)
- [x] **Toolbar** *(M3E New)* — Floating (horizontal/vertical) and Docked toolbars in Standard & Vibrant colorways (`src/components/toolbar.rs`)
- [x] **Navigation Bar** *(M3E Upgraded)* — Bottom navigation bar with vertical/horizontal item layouts and spring indicator (`src/components/navigation_bar.rs`)
- [x] **Tabs** *(M3 Core)* — Primary & Secondary tabs with spring-sliding indicator (`src/components/tabs.rs`)
- [x] **Search** *(M3 Core)* — `SearchBar` and spring-animated `SearchView` (`src/components/search.rs`)

---

## 3. Communication

- [x] **LoadingIndicator & ContainedLoadingIndicator** *(M3E New)* — Continuous polygon-morphing loading indicators (`src/components/loading_indicator.rs`)
- [x] **ProgressIndicator (Linear & Circular)** *(M3E Upgraded)* — Determinate, Indeterminate, and Wavy variants (`src/components/progress_indicator.rs`)
- [x] **Badge** *(M3 Core)* — Small (dot) and Large (numeric counter) badges with spring pop (`src/components/badge.rs`)
- [x] **Snackbar** *(M3 Core)* — Transient toast with action, dismiss button, auto-dismiss timer, and horizontal swipe-to-dismiss (`src/components/snackbar.rs`)
- [x] **Tooltip** *(M3 Core)* — Plain and Rich (title + body + actions) tooltips (`src/components/tooltip.rs`)

---

## 4. Containment

- [x] **Card** *(M3 Core)* — Filled / Elevated / Outlined (`src/components/card.rs`)
- [x] **List (Expressive)** *(M3E Upgraded)* — Standard and M3E Segmented rounded-card list items (`src/components/list.rs`)
- [x] **Dialog** *(M3 Core)* — Basic and Full-screen dialogs (`src/components/dialog.rs`)
- [x] **Bottom Sheet** *(M3 Core)* — Standard & Modal sheets with native pull-down-to-dismiss physics (`src/components/sheet.rs`)
- [x] **Side Sheet** *(M3 Core)* — Standard & Modal side panels (`src/components/sheet.rs`)
- [x] **Carousel** *(M3 Core)* — Multi-browse / Hero / Uncontained / Full-screen with rounded mask-clipping and fling snap (`src/components/carousel.rs`)
- [x] **Divider** *(M3 Core)* — Horizontal & Vertical (Full-width / Inset / Middle-inset) (`src/components/divider.rs`)

---

## 5. Selection & Inputs

- [x] **Slider** *(M3E Upgraded)* — 5 sizes, wavy playback bar, ticks, range, vertical orientation, value indicator, and spring jump (`src/components/slider.rs`)
- [x] **Menu (Popup Menu)** *(M3E Upgraded)* — `Menu`, `MenuItem`, `MenuDivider`, `Submenu`, and `ContextMenu` (`src/components/menu.rs`)
- [x] **Switch** *(M3 Core)* — Pointer-captured 1:1 draggable toggle with optional thumb icons and spring physics (`src/components/switch.rs`)
- [x] **Checkbox** *(M3 Core)* — Checked, Unchecked, Indeterminate, and Error states with animated fill/mark transitions (`src/components/checkbox.rs`)
- [x] **RadioButton** *(M3 Core)* — `RadioButton` and `RadioGroup` (`src/components/radio.rs`)
- [x] **Chip** *(M3 Core)* — Assist / Filter / Input / Suggestion (`src/components/chip.rs`)
- [x] **DatePicker** *(M3 Core)* — Single & Range selection with continuous range band, year grid, plus `DatePickerDialog` and `DatePickerPopover` (`src/components/pickers.rs`)
- [x] **TimePicker** *(M3 Core)* — Draggable circular Dial (12h/24h) & keyboard Input modes with animated switching, plus `TimePickerDialog` and `TimePickerPopover` (`src/components/pickers.rs`)
- [x] **TextField** *(M3E Upgraded)* — Rounded M3E Filled (`surfaceContainer`, no legacy bottom underline, inset focus outline) & Outlined (unbroken 12dp `medium` border with inside-box floating label matching Filled, `onSurfaceVariant` label color, customizable `shape`) (`src/components/text_field.rs`)

---

## Upcoming

- [ ] **Variable Font Motion & Icon Font** — Optional quantized spring axis interpolation (`AppBar` / `Button`) and opt-in Material Symbols variable font mode ([details](variable-fonts-todo.md))
- [ ] **Rich Interaction Demos** — Expanded mobile & desktop responsive showcase patterns in `examples/gallery`
