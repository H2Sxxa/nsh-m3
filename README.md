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

## Button

The first control supports `filled` (default), `tonal`, `outlined` and
`text` variants. The label names the action for assistive technology.
The color palette follows the app's light or dark appearance.

```tsx
import { Button } from "nsh-m3";

<Button label="Save" variant="tonal" onPress={save} />
```

In a Rust component, use the builder directly.

```rust
use nsh_m3::{button, ButtonVariant};

button().label("Save").variant(ButtonVariant::Tonal).on_press(save)
```

## Verify

```sh
cargo fmt --check
cargo clippy --lib --locked -- -D warnings
nsh test examples/gallery/Button.test.ts
```
