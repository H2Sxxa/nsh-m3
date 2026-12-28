<div align="center">

# nsh-m3

**Material 3 Expressive (M3E) components and design system for [Native Shell (NSH)](https://github.com/longbridge/nsh).**

[![Live Demo](https://img.shields.io/badge/Live%20Demo-Gallery-6750A4?style=for-the-badge&logo=materialdesign&logoColor=white)](https://h2sxxa.github.io/nsh-m3/)
[![Crates.io](https://img.shields.io/crates/v/nsh-m3?style=for-the-badge&logo=rust&color=B3261E)](https://crates.io/crates/nsh-m3)
[![License: MIT](https://img.shields.io/badge/License-MIT-386A20?style=for-the-badge)](LICENSE)
[![NSH](https://img.shields.io/badge/NSH-0.11-006A6A?style=for-the-badge)](https://github.com/longbridge/nsh)

<br />

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/hero-light.png" />
  <img alt="nsh-m3 Interactive Gallery" src="docs/assets/hero-light.png" width="100%" />
</picture>

</div>

<br />

`nsh-m3` is an NSH module (`nshm` crate, `#[native_module("nsh-m3")]`) written in Rust that works in both **TSX** and **pure Rust** NSH apps. It layers Material 3 Expressive visual design, dynamic color schemes, spring motion physics, 35 morphing shapes, and Material Symbols icons over `nsh-core` and `nsh-base` — rendered through each platform's own native views.

---

## Live Demo

Explore every component interactively with live, reactive TSX code snippets in the web gallery:

- **[Launch Live Demo →](https://h2sxxa.github.io/nsh-m3/)**

Or run the native gallery directly on desktop, mobile, or web from [`examples/gallery`](examples/gallery):

```sh
cd examples/gallery
nsh run                  # native desktop (macOS / Windows / Linux)
nsh run --target web     # local browser preview
nsh package --target web # build static web bundle
```

---

## Showcase

| Date & Time Pickers | Selection Controls |
| :---: | :---: |
| <img src="docs/assets/pickers.png" alt="Date & Time Pickers" width="100%" /> | <img src="docs/assets/controls.png" alt="Switch, Checkbox & Radio" width="100%" /> |

| Outlined & Filled TextField | Carousel & Segmented List |
| :---: | :---: |
| <img src="docs/assets/textfield.png" alt="TextField" width="100%" /> | <img src="docs/assets/carousel.png" alt="List, Divider & Carousel" width="100%" /> |

| 35 Morphing M3E Shapes | Light & Dark Dynamic Themes |
| :---: | :---: |
| <img src="docs/assets/shapes.png" alt="35 M3E Shapes" width="100%" /> | <img src="docs/assets/hero-dark.png" alt="Dark Theme Gallery" width="100%" /> |

| M3E NavigationBar & Expanded NavigationRail |
| :---: |
| <img src="docs/assets/navigation.png" alt="M3E NavigationBar & Expanded NavigationRail" width="100%" /> |

---

## Highlights

- **Dynamic Color & Theming** — Seed-based Material You palette generation (`tonalSpot`, `vibrant`, `expressive`, `neutral`, `monochrome`, `fidelity`, `content`), contrast tuning, scoped `ThemeProvider`, `M3` theme API, and circular `ThemeReveal` transitions.
- **M3E Typography Scale** — All 30 tokens (15 Baseline + 15 Emphasized) with `brandFont` / `plainFont` separation.
- **Expressive Spring Motion** — Official Spatial & Effects spring tokens (`fastSpatial`, `defaultSpatial`, `slowSpatial`, `fastEffects`, `defaultEffects`, `slowEffects`), honoring `reduceMotion` across every component.
- **35 Morphing Material Shapes** — Complete AndroidX `MaterialShape` catalog with spring-animated `<Shape>` morphing and polygon `<LoadingIndicator>`.
- **Native Pointer & Gesture Physics** — Pointer-captured 1:1 dragging for `Switch`, `Slider`, `TimePicker` dial, `Carousel` mask-clipping with fling snap, `BottomSheet` pull-to-dismiss, and `Snackbar` swipe-to-dismiss.
- **Material Symbols** — Tree-shakable SVG icon catalog (`outlined` / `rounded` / `sharp`) tinted via `currentColor`.

---

## Installation

Install `nsh-m3` as an NSH module (`nshm`) in your app directory:

```sh
# From crates.io
nsh add nsh-m3

# From GitHub
nsh add github:H2Sxxa/nsh-m3

# Or from a local checkout
nsh add --path ../nsh-m3
```

`nsh add` records `nsh-m3` in `nsh.json` `"dependencies"`, pins it in `nsh.lock`, and makes it available to both TSX and Rust code.

---

## Quick Start

### In a TSX App (`nsh init my-app --template ts`)

Run `nsh check` after `nsh add` so NSH generates `.nsh/types/nsh-m3.d.ts`, then import components from `"nsh-m3"` in `App.tsx`:

```tsx
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  AppBar,
  Button,
  Switch,
  TextField,
  ThemeProvider,
  ThemeReveal,
  ThemeToggleButton,
} from "nsh-m3";

function App() {
  const name = signal("Ada Lovelace");
  const notifications = signal(true);

  return (
    <ThemeReveal>
      <ThemeProvider seed="#6750A4" scheme="expressive" class="flex-1 flex-col">
        <AppBar title="NSH M3">
          <ThemeToggleButton />
        </AppBar>
        <View class="flex-col gap-4 p-6" style={{ maxWidth: 420 }}>
          <TextField
            variant="outlined"
            label="Full name"
            value={name()}
            onChange={({ value }) => name.set(value)}
          />
          <Switch
            checked={notifications()}
            icons
            label="Enable notifications"
            onChange={({ checked }) => notifications.set(checked)}
          />
          <Button label="Continue" variant="filled" />
        </View>
      </ThemeProvider>
    </ThemeReveal>
  );
}

mount(() => <Window id="main" title="My M3 App">{App}</Window>);
```

### In a Rust App (`nsh init my-app --template rust`)

Add `nsh-m3` to `Cargo.toml` and compose directly with the Rust builder functions (`theme_provider`, `app_bar`, `button`, `switch`, `text_field`, etc.):

```rust
use nsh_core::prelude::*;
use nsh_m3::{ButtonVariant, TextFieldVariant, app_bar, button, switch, text_field, theme_provider};

#[component]
pub fn App() -> impl IntoElement {
    let name = signal(SharedString::from("Ada Lovelace"));
    let notifications = signal(true);

    theme_provider()
        .flex_1()
        .flex_col()
        .child(app_bar().title("NSH M3"))
        .child(
            view()
                .flex_col()
                .gap(px(16.0))
                .p(px(24.0))
                .max_w(px(420.0))
                .child(
                    text_field()
                        .variant(TextFieldVariant::Outlined)
                        .label(Some("Full name".into()))
                        .value(name)
                        .on_change(move |v: &String| name.set(SharedString::from(v.clone()))),
                )
                .child(
                    switch()
                        .checked(notifications)
                        .icons(true)
                        .label(Some("Enable notifications".into()))
                        .on_change(move |checked: &bool| notifications.set(*checked)),
                )
                .child(button().label("Continue").variant(Some(ButtonVariant::Filled))),
        )
}
```

---

## Components

| Category | Exports (`nsh-m3`) |
| :--- | :--- |
| **Foundations** | `ThemeProvider`, `ThemeReveal`, `ThemeToggleButton`, `Shape` (35 M3E shapes), `Icon`, `M3` |
| **Actions** | `Button`, `IconButton` (toggle + narrow/default/wide), `ButtonGroup`, `ButtonGroupItem`, `SplitButton`, `Fab`, `ExtendedFab`, `FabMenu`, `FabMenuItem`, `Toolbar` |
| **Selection & Inputs** | `Switch`, `Checkbox`, `RadioGroup`, `RadioButton`, `Chip`, `Slider`, `TextField`, `Menu`, `MenuGroup`, `MenuItem`, `MenuDivider`, `Submenu`, `ContextMenu`, `DatePicker`, `DatePickerDialog`, `DatePickerPopover`, `TimePicker`, `TimePickerDialog`, `TimePickerPopover` |
| **Communication** | `LoadingIndicator`, `ContainedLoadingIndicator`, `RefreshIndicator`, `LinearProgressIndicator`, `CircularProgressIndicator`, `Badge`, `Avatar`, `Snackbar`, `SnackbarHost`, `Tooltip` |
| **Containment** | `Card`, `List`, `ListItem`, `Dialog`, `BottomSheet`, `SideSheet`, `Carousel`, `CarouselItem`, `Divider` |
| **Navigation** | `AppBar`, `SearchAppBar`, `NavigationRail`, `NavigationRailItem`, `NavigationRailSection`, `NavigationBar`, `NavigationBarItem`, `Tabs`, `Tab`, `SearchBar`, `SearchView`, `Sidebar`, `SidebarGroup`, `SidebarItem` |

---

## Development

```sh
cd examples/gallery
nsh check    # cargo check + tsc against generated .nsh/types
nsh build    # bundle & validate TSX + native crate
nsh test     # run headless tests
nsh run      # launch the gallery (--target windows, macos, linux, ios, android, web)
```

For the Rust crate alone:

```sh
cargo check --all-targets
cargo test
```

---

## Roadmap

See [docs/m3e-components-todo.md](docs/m3e-components-todo.md) for the complete Material 3 Expressive roadmap and implementation checklist.

- Variable font custom axes (`fontVariationSettings`, `autoOpsz`, `selectedGrade`, `darkGradeOffset`, and composable presets `M3.opticalTypography` / `M3.robotoFlexTypography` / `M3.googleSansFlexTypography`) are supported on `nsh >= 0.11`; bring your own variable font via `brandFont` / `plainFont`.
