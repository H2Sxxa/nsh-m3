# Component & Theming Design Guidelines

This document defines the conventions for designing and implementing Material 3 components in `nsh-m3`.

## 1. Theme Scope & NSH Token Boundary

NSH's built-in `Tokens` (`setTheme`, `theme.json`, and Tailwind `bg-m3-*` / `text-m3-*` utilities) are **app-global** by design — NSH does not provide subtree-scoped token trees.

Because of this boundary:
- **Scoped theming lives in `nsh-m3`'s `ThemeProvider`** (`provide_context::<Memo<Rc<Theme>>>` and `provide_context::<Memo<Design>>`).
- **Components MUST resolve colors through `theme()` / `ColorRole::resolve()`**, never by hardcoding `bg-m3-*` or `text-m3-*` classes internally.
- **Users should use `ColorRole` props** (such as `containerColor` / `contentColor`) to customize M3 surface and foreground roles so that overrides work identically inside nested `<ThemeProvider>` scopes and in pure Rust apps.
- **Use Tailwind `class` or inline `style` for layout and spacing** (`flex-1`, `width`, `margin`, `padding`, `gap`) or when intentionally referencing a fixed/app-global color outside `ThemeProvider`.

## 2. `ThemeProvider` Semantics

`<ThemeProvider>` establishes a local theme and design scope for its subtree.

### Palette resolution order
1. **Inheritance by default**: When none of `seed`, `scheme`, `contrast`, `colors`, or `theme` are supplied, `ThemeProvider` inherits the nearest enclosing `ThemeProvider` (or the app theme if none exists) without regenerating or cloning.
2. **Palette generation**:
   - If `seed` is set, generate a new palette from `(seed, scheme.unwrap_or_default(), contrast.unwrap_or_default())`.
   - If `seed` is omitted but `scheme` or `contrast` is set, generate from the system accent color (`Theme::from_system`).
   - Otherwise, clone the inherited palette before applying overrides.
3. **Overrides**:
   - Apply `theme.cssVars` (if provided) on top of the palette.
   - Apply typed `colors: ColorOverrides` (if provided) on top of that.
   - Imperative `ThemeProviderRef.setTheme(...)` overrides props until reset with `setTheme(null)`.

### Provider surface
- `ThemeProvider` paints its own surface with `container_color` (defaulting to `ColorRole::Surface`) and sets inherited foreground to `on_surface`, resolved against its own scoped palette.
- Always prefer `containerColor` on `<ThemeProvider>` over `class="bg-m3-..."` so the provider background stays bound to its own palette.

## 3. Component Props & `*Defaults` Alignment

Every themeable visual property of a component should be configurable both per-instance (on `XxxProps`) and per-scope (on `XxxDefaults` inside `ComponentDefaults`).

### Resolution precedence
Resolve every configurable property in this order:
```text
explicit prop  >  nearest ThemeProvider's design().components.<component>  >  M3 specification default
```

### Standard property names
Keep prop and default field names consistent across sibling components:
- `container_color: Option<ColorRole>` — container background role (`AppBar`, `Sidebar`, `Drawer`, `Card`, `ThemeProvider`).
- `content_color: Option<ColorRole>` — primary foreground/icon/text role (`AppBar`, etc.).
- `variant: Option<XxxVariant>` — M3 visual treatment (`Button`, `Card`).
- `shape: Option<ShapeToken>` and `radius: Option<f32>` — semantic corner role and exact logical-pixel override (`Button`, `Card`, `Drawer`).
- `elevation: Option<Elevation>` — M3 shadow level (`Card`).

### `shape` vs `radius` merge rule
When merging `*Defaults` across nested providers or between defaults and props:
- An explicit `radius` overrides `shape`.
- If a child layer sets `shape` without `radius`, clear the inherited `radius` so the new `shape` takes effect:
  ```rust
  if patch.shape.is_some() || patch.radius.is_some() {
      self.radius = patch.radius;
  }
  self.shape = patch.shape.or(self.shape);
  ```

### Struct conventions
- Annotate `*Defaults` and `ComponentDefaults` with `#[derive(..., JsObject)]` and `#[prop(exact)]` so typos in TSX fail fast.
- Merge `*Defaults` inside a `computed` when multiple fields interact (e.g. `Card`, `Drawer`, `Button`), or read `design(|d| d.components.<name>.unwrap_or_default())` directly for simple independent lookups.

## 4. Motion, State Layers & Accessibility

- **Motion**: Use `MotionToken` springs (`DefaultEffects`, `FastEffects`, `DefaultSpatial`, `FastSpatial`) for color, radius, shadow, and layout transitions. Always respect `reduce_motion()`.
- **Interaction feedback**: Use `crate::interaction::state_layer` (8% hover, 10% focus-visible/active) and `Ripple` for press feedback on interactive surfaces.
- **Primitives**: Build interactive behavior and accessibility (roles, focus, keyboard activation, modals, collapsibles) on `nsh_base` primitives rather than reimplementing them on raw `view()`.

## 5. Custom Builders & Render Props

Keep custom rendering APIs aligned with `nsh_base` across both Rust and TSX:

- **Static slots** (0 or 1 per component, no per-item data): use `Prop<Option<Slot>>` (`leading_icon`, `trailing_icon`, `actions`, `trigger`, `header`, `footer`).
- **Data-driven item builders**: use `render_item: Prop<Option<Renderer<XxxContext>>>` (`renderItem` in TSX), matching `nsh_base`'s `Select`, `Combobox`, `Command`, `Calendar`, and `Tree`. For other scoped parts, use `render_<part>` (e.g. `render_empty`, `render_group`); for single-surface callbacks, use `render` (e.g. `ThemeProvider`).
- **Flat context payloads**: Pass a `#[derive(Debug, Clone, PartialEq, JsObject)]` context struct containing both item data and resolved state (e.g. `SelectItemContext { value, label, selected, disabled }`) so callers do not recompute selection state externally.
- **Container ownership**: The component retains row chrome (padding, min-height, corner radius, hover/focus/selected state layers, keyboard navigation, and accessibility roles). `render_item` replaces only the inner row content and falls back to the M3 default when omitted.
