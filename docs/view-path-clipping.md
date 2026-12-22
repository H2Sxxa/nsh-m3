# View-level arbitrary path clipping (`clip-path: path(...)`)

Investigation date: 2026-12-22

Status: blocked upstream in `nsh-core 0.10.1`. `Avatar` currently supports `ShapeToken` (`border-radius`) clipping only; photo/child clipping to M3 Expressive `MaterialShape` silhouettes requires upstream support in NSH.

## Summary

Material 3 Expressive defines 35 non-rectangular silhouettes (`MaterialShape`: Cookie, Clover, Flower, Squircle, Arch, etc.) intended not only as solid color containers, but also as image/content masks (for example, expressive `Avatar` photos, media `Card`s, and `Carousel` items).

In `nsh-core 0.10.1`, view-level clipping cannot clip child `<Image>` or `<View>` subtrees to an arbitrary vector path.

## Findings in `nsh-core 0.10.1`

- `src/effects.rs`:
  - `pub clip_path: Option<ClipInset>`
  - `pub mask_images: Vec<Gradient>`
- `src/style.rs`:
  - `ClipPath` only parses CSS `inset(... round ...)` into `ClipInset`.
- `src/element/style.rs`:
  - `Styled::clip_path(&mut self, clip: impl IntoReactive<ClipInset>)` only accepts `ClipInset`.
- `src/element/host.rs`:
  - `CanvasOp::Clip(Option<Path>, FillRule)` supports arbitrary `Path` clipping, but only inside `Canvas` / `Painter` 2D draw lists — it cannot clip arbitrary child elements such as `<Image>`.

## Impact on `nsh-m3`

1. **`Avatar` (`src/components/avatar.rs`)**: Can clip photos using `ShapeToken` (`full` circle and rounded squares), but cannot clip `<Image>` to M3E `MaterialShape` silhouettes.
2. **`Shape` (`src/components/shape_view.rs`)**: Renders any of the 35 M3E shapes with spring morphing behind centered icons/initials, but cannot mask child images or subtrees to the morphing path.
3. **Media containers (`Card`, `Carousel`)**: Cannot use M3E expressive shapes as photo masks.

## Upstream Contribution Assessment

**Worth contributing to NSH** — high leverage for both `nsh-m3` and general NSH apps (custom avatars, squircles, hero masks, SVG-shaped cards):

- **Core API**: Generalize `ClipPath` from `ClipInset` to an enum (e.g., `ClipShape::Inset(ClipInset) | ClipShape::Path { path: Path, rule: FillRule }`, plus CSS `path("...")` / `polygon(...)` parsing) while preserving `ClipInset` compatibility and hit-test clipping (`presses_outside_a_clip_path_pass_through`).
- **Platform renderers**: Each backend already has native path clipping primitives (Skia `clipPath`, Apple `CAShapeLayer` mask, Android `Canvas.clipPath` / `ViewOutlineProvider`, Windows Direct2D geometry layer, Web `clip-path: path(...)`).
- **Follow-up in `nsh-m3`**: Once available, `Shape` can clip its children directly and `Avatar` can accept `MaterialShape` (including spring morphing on hover/press).
