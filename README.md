# NSH M3

Material 3 inspired components for Native Shell. The library uses Rust
for the shared implementation and exposes the same controls to TSX as
an nshm. The design borrows selectively from Material 3 Expressive and
leaves room for desktop-specific choices.

## Try the gallery

With Rust and the NSH CLI installed, run these commands from the repository root.

```sh
cd examples/gallery
nsh check
nsh run
```

The gallery depends on this checkout by relative path. To add the module
to another NSH application, run `nsh add --path ../nsh-m3` from that
application, adjusting the path to this directory.

## Theme

### App color tokens

`nsh-m3` exposes 49 adaptive color roles under `m3-*`. Copy
[theme.json](examples/gallery/theme.json) into the app and add
`"theme": "theme.json"` to `nsh.json` for static class checking and typed
`token()` calls. If you already have a theme, merge the light and dark maps
into its `cssVars`. The file uses the default violet seed (`#6750A4`).
Regenerate it from the repo root with
`cargo run --quiet --example theme > examples/gallery/theme.json`.

To change the whole app, pass `M3.theme()` to NSH's `setTheme`.
Pass a fixed seed or read the system accent inside an effect.

```tsx
import { accentColor, effect, setTheme, Text, token, View } from "nsh";
import { Button, M3 } from "nsh-m3";

function App() {
  effect(() => {
    setTheme(M3.theme({ seed: accentColor(), scheme: "tonalSpot", contrast: 0 }));
  });
  return (
    <View class="bg-m3-surface border border-m3-outline-variant">
      <Text class="text-m3-on-surface">Settings</Text>
      <Text style={{ color: token("m3-on-surface-variant") }}>Appearance</Text>
      <Button label="Save" />
    </View>
  );
}
```

`M3.theme()` only generates a palette. Use it with NSH's `setTheme` when
replacing the entire app theme or defining aliases with `var(--m3-...)`.
NSH's `setTheme(null)` restores the theme from `nsh.json`.

```ts
import { setTheme } from "nsh";
import { M3 } from "nsh-m3";

const { cssVars } = M3.theme({ seed: "#008577" });
setTheme({
  cssVars: {
    ...cssVars,
    theme: { "action-fill": "var(--m3-primary)", "action-label": "var(--m3-on-primary)" },
  },
});
```

Outside a provider, controls read each available `m3-*` app token. Missing
roles follow the system accent, falling back to `#6750A4`. In Rust, overlay
a palette on the app's base tokens to keep its other colors, fonts and sizes.

```rust
use nsh_core::prelude::*;
use nsh_m3::theme::{DEFAULT_SEED, SchemeVariant, Theme};

let palette = Theme::from_seed(DEFAULT_SEED, SchemeVariant::TonalSpot, 0.0);
set_tokens(palette.tokens().over(&tokens()));
```

### Local component colors

A `ThemeProvider` changes the palette of `nsh-m3` controls in its subtree.
NSH classes and `token()` still use the app theme.

Use a provider to give a subtree its own surface, inherited text color and
palette. A seed generates a fresh palette. Without a seed, a provider with
`theme` or design overrides inherits the nearest palette. A bare provider
follows the system accent. Explicit seeds accept NSH CSS colors and ignore alpha.

Call `setTheme` on a provider ref to replace just its palette. Descendants
that inherit its colors follow it. Siblings outside the scope and nested
providers with their own seed keep their colors. Pass `null` to resume
the latest provider props, including any changes made during the override.

```tsx
import { Button, ThemeProvider, type ThemeProviderRef } from "nsh-m3";

function Preview() {
  let scope!: ThemeProviderRef;
  return (
    <ThemeProvider ref={scope} seed="#008577">
      <Button label="Try coral" onPress={() => scope.setTheme({ seed: "#d34d48" })} />
      <Button label="Reset" onPress={() => scope.setTheme(null)} />
    </ThemeProvider>
  );
}
```

Pass `colors` alone to update individual roles in place. Successive calls
merge by role and appearance. A CSS color sets both appearances. Omitted
roles and appearances keep following their original source.

```ts
scope.setTheme({ colors: { primary: "#00695c", onPrimary: "#ffffff" } });
scope.setTheme({ colors: { primary: { dark: "#80cbc4" } } });
```

Passing a seed, scheme or contrast starts a fresh palette and clears
previous color overrides. Colors in the same call apply last. Scoped design
overrides survive a palette change.

```ts
scope.setTheme({ seed: "#008577", colors: { outline: "#767676" } });
scope.setTheme(null);
```

In Rust, call the same method on the mounted provider's API.

```rust
use nsh_core::Color;
use nsh_m3::theme::{ColorOverride, ColorOverrides, ThemeOptions, ThemeProviderApi};

fn customize(scope: &ThemeProviderApi) {
    scope.set_theme(Some(ThemeOptions {
        colors: Some(ColorOverrides {
            primary: Some(Color(0x00695cff).into()),
            surface: Some(ColorOverride {
                dark: Some(Color(0x121212ff)),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    }));
}
```

- `scheme` accepts `tonalSpot` (default), `neutral`, `vibrant`, `expressive` or `fidelity`.
- `contrast` ranges from -1 to 1, with 0 for standard contrast.
- Light and dark appearances follow NSH's color scheme.

Pass `M3.theme(...)` or a partial set of `m3-*` colors to `theme`. Each
appearance overrides only the roles listed in its map. Use `{}` for an
appearance that should inherit everything. With a seed, overrides apply
on top of the generated colors. `scheme` and `contrast` tune generation.

```tsx
<ThemeProvider seed="#008577">
  <ThemeProvider
    theme={{
      cssVars: {
        light: { "m3-primary": "#61408e" },
        dark: { "m3-primary": "#d7baff" },
      },
    }}
    render={(colors) => (
      <View style={{ backgroundColor: colors.primaryContainer }}>
        <Text style={{ color: colors.onPrimaryContainer }}>Local colors</Text>
      </View>
    )}
  >
    <Button label="Local primary" />
  </ThemeProvider>
  <Button label="Outer primary" />
</ThemeProvider>
```

`render` receives the current appearance's 49 roles as camelCase fields.
NSH renders that content before the regular children and can recreate it
when colors change. Keep stateful controls in `children` or store their
state outside the callback. Open **ThemeProvider** in the gallery
to switch the outer seed and toggle a nested override.

In Rust, read a role inside a reactive style to follow the nearest provider.

```rust
use nsh_core::prelude::*;
use nsh_m3::theme::theme;

view().bg(|| theme().adaptive(|colors| colors.surface_container))
```

For a standalone palette, use `Theme::from_seed(color, SchemeVariant::Neutral, 0.0)`
from `nsh_m3::theme` and read `light` or `dark`.

## Expressive motion

Rust and TSX share the six springs from AndroidX Compose Material 3
[ExpressiveMotionTokens](https://github.com/androidx/androidx/blob/androidx-main/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ExpressiveMotionTokens.kt)
(version 41.1.19). Spatial springs allow overshoot for movement and resizing.
Effects springs are critically damped for colors and opacity.

| TSX token | Rust variant | Stiffness | Damping ratio |
| --- | --- | ---: | ---: |
| `fastSpatial` | `FastSpatial` | 800 | 0.6 |
| `defaultSpatial` | `DefaultSpatial` | 380 | 0.8 |
| `slowSpatial` | `SlowSpatial` | 200 | 0.8 |
| `fastEffects` | `FastEffects` | 3800 | 1.0 |
| `defaultEffects` | `DefaultEffects` | 1600 | 1.0 |
| `slowEffects` | `SlowEffects` | 800 | 1.0 |

Both APIs return NSH spring parameters with unit mass. NSH converts each
ratio to a damping coefficient and determines when the spring settles.
Native transitions and `createMotion` respect reduced motion by default.

```rust
use nsh_core::prelude::*;
use nsh_m3::theme::MotionToken;

view()
    .transition_transform()
    .ease_spring(MotionToken::FastSpatial.spring())
```

```tsx
import { createMotion, View } from "nsh";
import { M3 } from "nsh-m3";

function Panel() {
  const motion = createMotion({
    enter: {
      keyframes: { translateY: [24, 0] },
      spring: M3.motion("defaultSpatial"),
    },
  });
  return <View style={motion.style} />;
}
```

## Shapes, typography and elevation

`M3.radius("full", 40)` returns 20. The second argument is the shorter side
of the surface. The corner scale runs from `none` through `extraSmall`,
`small`, `medium`, `large`, `largeIncreased`, `extraLarge`,
`extraLargeIncreased` and `extraExtraLarge` to `full`.

`M3.typography("titleMedium")` returns a style for `Text` with font size,
line height, weight and letter spacing. Each of `display`, `headline`,
`title`, `body` and `label` has small, medium and large roles.
`M3.elevation("level2")` returns 3. Levels 0 through 5 correspond to
0, 1, 3, 6, 8 and 12 logical pixels. Raised controls approximate the
shadow with two NSH layers tinted by the palette's shadow color.

These helpers return the standard scale. Use `ThemeProvider` to customize
the controls in a subtree. NSH's app-level `setTheme` only consumes the
color variables. To use a generated theme's design settings, pass it to
`<ThemeProvider theme={M3.theme(options)}>`.

```tsx
import { Text } from "nsh";
import { Button, Card, IconButton, M3, ThemeProvider, type ThemeProviderRef } from "nsh-m3";

function Actions() {
  let scope!: ThemeProviderRef;
  return (
    <ThemeProvider
      ref={scope}
      shapes={{ medium: 10 }}
      typography={{ labelLarge: { ...M3.typography("labelLarge"), fontWeight: 600 } }}
      components={{
        button: { shape: "square", size: "small" },
        iconButton: { variant: "tonal" },
        card: { shape: "large" },
      }}
    >
      <Card variant="elevated" style={{ padding: 16, gap: 8 }}>
        <Button
          label="Change corners"
          leadingIcon={<Text>＋</Text>}
          onPress={() => scope.setTheme({ components: { button: { radius: 16, pressedRadius: 4 } } })}
        />
        <IconButton accessibilityLabel="Reset" onPress={() => scope.setTheme(null)}>
          <Text>↺</Text>
        </IconButton>
      </Card>
    </ThemeProvider>
  );
}
```

Settings inherit through nested scopes, including scopes with a new seed.
From lowest to highest priority, a scope applies inherited settings,
`theme`, direct provider props, provider ref patches and instance props.
A new shape clears inherited numeric radii. An explicit radius fixes both
states unless a pressed radius is supplied with it. Setting only
`pressedRadius` preserves the resting shape. `setTheme(null)` clears all
imperative overrides in that scope.

## Button, IconButton and Card

Buttons support `filled`, `elevated`, `tonal`, `outlined` and `text`.
Button defaults to filled and IconButton to text. Both accept `round`
and `square` shapes. The square preset uses rounded corners.

| Size | Height | Square radius | Pressed radius | Label role |
| --- | ---: | ---: | ---: | --- |
| `extraSmall` | 32 | 12 | 8 | labelLarge |
| `small` (default) | 40 | 12 | 8 | labelLarge |
| `medium` | 56 | 16 | 12 | titleMedium |
| `large` | 96 | 28 | 16 | headlineSmall |
| `extraLarge` | 136 | 28 | 16 | headlineLarge |

`Button` and `IconButton` also accept a positive numeric `size` in logical
pixels. It sets the minimum height and, for icon buttons, the width.
Between presets, NSH M3 interpolates padding, gap, icon size, outline,
typography and corners using the scoped theme. Below 32 or above 136,
dimensions scale proportionally from the nearest preset. Explicit radii
still take precedence. Card elevation accepts a non-negative number,
including fractions. The same values work in `components` and `setTheme`.

```tsx
<Button label="Save" size={48} />
<IconButton accessibilityLabel="Add" size={44}><Text>+</Text></IconButton>
<Card elevation={3.5}><Text>Details</Text></Card>
```

Rust builders accept `.size(48.0)` and `.elevation(3.5)`. For typed
defaults or reactive bindings use `ButtonSize::Custom(48.0)` and
`Elevation::Custom(3.5)`.

The round preset uses half the nominal height. The corner morph uses
`defaultEffects` to avoid bounce. Hover uses an 8% state layer and visible
focus uses 10%. Button and IconButton default to a bounded ripple on
press. The wave starts at the pointer, moves to the center and fades out
after release. Keyboard activation starts at the center. A new press
restarts the wave. The ripple uses the scoped foreground at 10% opacity.

Use `ripple={false}` in TSX or `.ripple(false)` in Rust to keep the uniform
10% pressed layer. Reduced motion also uses this static feedback. To set
defaults for a scope, pass `components={{ button: { ripple: false },
iconButton: { ripple: false } }}` to ThemeProvider or use its ref.

```tsx
scope.setTheme({ components: { button: { ripple: false } } });
<Button label="Preview" ripple={true} />
```

`loading` preserves the content layout, suppresses presses
and marks the button busy. The indicator stays still under reduced motion.

```tsx
<Button label="Save" variant="tonal" radius={10} onPress={save} />
<Button label="Next" trailingIcon={<Text>→</Text>} onPress={next} />
<Button label="Account" size="medium" onPress={openAccount}>
  <Avatar />
  <Text>Account</Text>
</Button>
```

Children replace the visible label. Keep `label` for an accessible name
when needed. IconButton requires `accessibilityLabel`. Icon slots center
content in a size-dependent box and inherit the foreground. Size images
to fit the box. Card is a non-interactive container with `filled`,
`elevated` and `outlined` variants. Use its children for actions and
`style` or `class` for padding.

In Rust, the same props are available on the builders.

```rust
use nsh_core::prelude::*;
use nsh_m3::{button, card, icon_button, ButtonSize, ButtonVariant, CardVariant};
use nsh_m3::theme::{Elevation, ShapeToken};

card()
    .variant(CardVariant::Elevated)
    .shape(ShapeToken::Large)
    .elevation(Elevation::Level2)
    .child(button().label("Save").variant(ButtonVariant::Tonal)
        .size(ButtonSize::Medium).radius(12.0).pressed_radius(6.0)
        .leading_icon(text("+")).on_press(save))
    .child(icon_button().accessibility_label("Close").child(text("×")).on_press(close))
```

Custom Rust controls can read scoped defaults inside bindings with
`design(|d| d.shapes.radius(ShapeToken::Medium, 40.0))` or
`design(|d| d.typography.resolve(TypographyToken::LabelLarge)).style()`
from `nsh_m3::theme`.

## Navigation defaults

`AppBar`, `Sidebar` and `Drawer` share the `surfaceContainerLow` background
by default. Assign a `ColorRole` to follow seed, contrast, appearance and
local palette changes. Use `colors` on the theme for exact role values.

```tsx
import { AppBar, M3, ThemeProvider } from "nsh-m3";

const navigation = M3.theme({
  components: {
    appBar: { containerColor: "surfaceContainer", contentColor: "onSurface" },
    sidebar: {
      containerColor: "surfaceContainer",
      activeIndicatorColor: "primaryContainer",
      activeContentColor: "onPrimaryContainer",
      expandedOpacity: 0.1,
    },
    drawer: { containerColor: "surfaceContainer", shape: "extraLarge" },
  },
});

<ThemeProvider theme={navigation}>
  <AppBar title="Library" />
  <AppBar title="Preview" containerColor="tertiaryContainer" />
</ThemeProvider>
```

To keep the application palette, pass `components` directly to the provider.
Override `expandedOpacity` on `SidebarGroup` and `activeIndicatorColor` or
`activeContentColor` on `SidebarItem`. A drawer accepts `radius` for an exact
corner size. In Rust, use `AppBarDefaults`, `SidebarDefaults` and `DrawerDefaults`
in `ComponentDefaults` or set the builder props directly, for example
`app_bar().title("Preview").container_color(ColorRole::TertiaryContainer)`.

## AppBar and Drawer

`AppBar` takes a `title`, a leading `navigation` slot and trailing actions
as children. Use `Drawer` for modal navigation on compact screens. Set
`open` to false on dismissal and after selecting a destination.

```tsx
import { signal, Text } from "nsh";
import { AppBar, Drawer, IconButton, Sidebar, SidebarItem } from "nsh-m3";

function Mail() {
  const open = signal(false);
  const page = signal("Inbox");
  return (
    <>
      <AppBar title={page()} navigation={
        <IconButton accessibilityLabel="Open folders" onPress={() => open.set(true)}>
          <Text>☰</Text>
        </IconButton>
      } />
      <Drawer open={open()} accessibilityLabel="Folders" onDismiss={() => open.set(false)}>
        <Sidebar style={{ width: "100%", height: "100%" }}>
          {["Inbox", "Sent"].map((label) => (
            <SidebarItem label={label} selected={page() === label}
              onPress={() => {
                page.set(label);
                open.set(false);
              }} />
          ))}
        </Sidebar>
      </Drawer>
    </>
  );
}
```

Rust builders expose `app_bar().title(...).navigation(...)` and
`drawer().open(...).accessibility_label(...).on_dismiss(...)`.

## Sidebar

Use `Sidebar` inside a row with a bounded height. Its optional `header` stays
above the scrolling list. Each `SidebarGroup` owns its expansion state.
The app selects the destination and renders its page.

```tsx
import { signal } from "nsh";
import { Sidebar, SidebarGroup, SidebarItem } from "nsh-m3";

const page = signal("Inbox");
<Sidebar>
  <SidebarGroup label="Mail" defaultExpanded>
    {["Inbox", "Sent"].map((label) => (
      <SidebarItem label={label} selected={page() === label} onPress={() => page.set(label)} />
    ))}
  </SidebarGroup>
</Sidebar>
```

The Rust builders are `sidebar()`, `sidebar_group()` and `sidebar_item()`.
Use `.default_expanded(true)` on a group and bind `.selected(move || ...)`
on each destination. See `examples/gallery/App.tsx` for responsive navigation.

## Verify

```sh
cargo fmt --check
cargo clippy --lib --locked -- -D warnings
nsh test examples/gallery/Button.test.ts
```
