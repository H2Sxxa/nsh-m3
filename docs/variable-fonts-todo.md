# Variable Fonts (`font-variation-settings`) TODO

Upstream support landed in [`longbridge/nsh#7446`](https://github.com/longbridge/nsh/pull/7446) (`fontVariationSettings` in TSX/Tailwind and `Styled::font_variation_settings(impl IntoReactive<SharedString>)` in `nsh-core`).

---

## 0. Upstream Dependency

- [x] Bump `nsh-core` and `nsh-base` in `Cargo.toml` once a release containing `longbridge/nsh#7446` is published (`nsh-core = "0.11"`, `nsh-base = "0.11"`).
- [x] Verify `Styled::font_variation_settings` compiles cleanly and check whether any `.font_feature_settings(...)` call sites are affected by the Rust breaking change (`IntoReactive<SharedString>`).

---

## Architecture Direction: Minimal Primitives + Presets as Data

Users bring their own variable fonts (`brandFont` / `plainFont`); `nsh-m3` avoids closed preset enums or hardcoded font assumptions. Instead, it exposes:
1. **Minimal orthogonal primitives** on `TextStyle` / `Typography` (defaulting to `None` / `false` for zero overhead on non-variable fonts).
2. **Composable preset constructors** (pure functions returning plain `Typography` data) that users can adopt in one line or spread/override per token or font slot.

---

## 1. Foundations: Typography Primitives & Presets

- [x] Extend `TextStyle` (`src/theme/typography.rs`) with `font_variation_settings: Option<SharedString>` (raw CSS axis list), forward it in `TextStyle::apply()`, and update the manual `JsValue` impl (`from_js`, `to_js`, `ts_type`) so `fontVariationSettings?: string` stays assignable to NSH `StyleProp`.
- [x] Add minimal, font-agnostic semantic hooks on `Typography` (`src/theme/typography.rs`):
  - [x] `auto_opsz: Option<bool>` — automatically align `opsz` to each token's `font_size`.
  - [x] `selected_grade: Option<f32>` — `GRAD` delta applied by selection/navigation components on active/selected labels.
  - [x] `dark_grade_offset: Option<f32>` — `GRAD` halation compensation (e.g. `-25`) applied automatically in dark mode via `ThemeProvider`.
- [x] Implement deterministic axis merging when resolving a token: base hooks (`auto_opsz` + `dark_grade_offset`) -> interactive `GRAD` -> explicit token `font_variation_settings` override.
- [x] Provide composable `Typography` preset constructors (Rust + TSX helpers returning plain `Typography` objects, easy to spread/override and mix `brandFont` / `plainFont`):
  - [x] `optical(font_family)` / `M3.opticalTypography(fontFamily)` — `auto_opsz` only (fits `Inter`, `SF Pro`, etc.).
  - [x] `roboto_flex(font_family)` / `M3.robotoFlexTypography(fontFamily)` — `auto_opsz` + `selected_grade` + `dark_grade_offset`.
  - [x] `google_sans_flex(font_family)` / `M3.googleSansFlexTypography(fontFamily)` — same baseline plus `ROND` on `Brand` / `Emphasized` roles.

---

## 2. Zero-CLS Interaction States (`GRAD` Axis)

- [x] Wire `Typography.selected_grade` into active/selected labels for zero-CLS emphasis without shifting glyph widths or layout:
  - [x] `Tabs` (`src/components/tabs.rs`)
  - [x] `NavigationBar` (`src/components/navigation_bar.rs`)
  - [x] `NavigationRail` & `Sidebar` (`src/components/navigation_rail.rs`, `src/components/sidebar.rs`)
  - [x] `Chip` (`FilterChip` selected label, `src/components/chip.rs`)
  - [x] `ButtonGroup` (`src/components/button_group.rs`)
- [x] Ensure fallback styling (color / existing `fontWeight`) remains clear when `selected_grade` is unset or the active font lacks a `GRAD` axis.

---

## 3. Expressive Motion & Interactive Axes

- [ ] Integrate quantized spring-driven axis transitions with `src/theme/motion.rs` (quantize axis steps, e.g. increments of 5–10, to stay friendly to native font/typeface caches such as Android's 64-entry LRU):
  - [ ] `AppBar` scroll-collapse title interpolation (`wght` / `opsz` / `wdth`) (`src/components/app_bar.rs`)
  - [ ] `Button` / `SplitButton` press & toggle feedback (`ROND` / `GRAD`) paired with corner morphing (`src/components/button/`, `src/components/split_button.rs`)

---

## 4. Material Symbols Variable Font (Optional Mode)

- [ ] Evaluate an opt-in Material Symbols variable font icon renderer alongside the existing tree-shakable SVG catalog (`src/icon/`):
  - [ ] Expose `FILL` (`0` / `1`), `wght`, `GRAD`, and `opsz` controls.
  - [ ] Support smooth `FILL` `0 ↔ 1` transitions for selected states in `NavigationBar`, `NavigationRail`, and toggle `IconButton`.

---

## 5. Gallery Showcase & Documentation

- [x] Bundle a lightweight variable font (Google Sans Flex OFL `.woff2`) in `examples/gallery/fonts/`.
- [x] Update `examples/gallery/pages/Foundations.tsx` with interactive axis sliders (`wght`, `wdth`, `ROND`, `slnt`, `opsz`) and composable preset demo, plus `examples/gallery/pages/Home.tsx` showcase.
- [x] Update `README.md` and mark variable font tasks complete in `docs/m3e-components-todo.md`.

---

## Constraints & Notes

- **Progressive enhancement**: System fonts without custom axes silently ignore unsupported variation tags in `nsh`; never rely solely on `GRAD`/`ROND`/`wdth` for essential state contrast.
- **Cache budget**: Distinct `fontVariationSettings` strings allocate/cache platform font instances (Android retains the last 64 typefaces). Discrete state changes are cheap; continuous animations should quantize values and target focal text only.
- **Platform notes**: `nsh` ignores variation axes on GPUI/terminal backends and inside Windows RichEdit editable text inputs.
