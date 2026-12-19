# Reactive effect write warnings

Investigation date: 2026-12-19

Status: investigation complete. No nsh-m3 code changes were made; the
root fix belongs in NSH.

## Summary

The debug warning

```text
warn core::reactive a signal was written in an effect: it makes the graph
run again from inside a run. For a value that follows another use
`computed` or `linked_signal` (TS: `linkedSignal`); for a reaction to an
event write it in the listener (reported in debug builds only)
```

is emitted by NSH's debug-only `warn_write` check. The gallery shows three
warnings on startup:

1. `galleryTheme` calls `setTheme` inside an effect. NSH writes its internal
   theme-version signal, which triggers the warning.
2. The `Disabled` button's `Ripple` effect writes `press.set(None)`.
3. The `Loading` button's `Ripple` effect writes `press.set(None)`.

The `setTheme` warning is an NSH-internal write: the signal is not app state,
and `set_tokens` should use an internal write path that skips the diagnostic.

The `Ripple` warnings are no-op writes: `Signal::set` calls `warn_write`
before checking whether the value changed, so `press.set(None)` warns even
when `press` is already `None`.

## Environment

- `nsh 0.10.0 (f82061a nightly 2026-12-19)`
- `nsh-core` / `nsh-base` 0.10.1 in `Cargo.lock` (updated from 0.10.0)
- NSH source checkout:
  `C:\Users\h2sxx\.cargo\git\checkouts\nsh-9218b667fc8c8325\f82061a\crates`
- nsh-m3 commit: `42e7a2e fix: CLS`

## `setTheme` call chain

1. `crates/nsh-js/src/env.rs:339` — `set_theme`
2. `crates/nsh-js/src/env.rs:384` — `set_tokens(cx, Arc::new(tokens))`
3. `crates/nsh-js/src/env.rs:300` — `set_tokens`
4. `crates/nsh-js/src/env.rs:308`:

   ```rust
   reactive::set_signal(cx, e.tokens_signal.get(), number(version as f32));
   ```

5. `crates/nsh-js/src/reactive.rs:1524` — `r::write(Js::new(cx), id, value)`
6. `crates/nsh-core/src/reactive.rs:1492` — `write` calls `warn_write`
7. `crates/nsh-core/src/reactive.rs:1815` — `warn_write` checks that the node
   is a `Kind::Signal` and that the current listener is `Effect | UserEffect`,
   then logs once per signal slot generation (`(id, generation)`).

`tokens_signal` is created by NSH at `crates/nsh-js/src/env.rs:295`. The
app's effect only provides the active listener context; the signal being
written is NSH's internal theme version, not an app signal. `warn_write` runs
before `changed()`, so writing an equal value would also warn.

## `Ripple` call chain

- `src/components/button/mod.rs:151` creates `Ripple::new(...)`.
- `src/interaction/ripple.rs:30-34`:

  ```rust
  effect(move || {
      if !ripple.enabled() {
          ripple.press.set(None);
      }
  });
  ```

- `Ripple::enabled()` is false for disabled and loading buttons, so the
  effect runs `ripple.press.set(None)` on mount when `press` is already
  `None`.
- Rust `Signal::set` (`crates/nsh-core/src/element/reactive.rs:911`) calls
  `warn_write` at line 914 before `write_signal` checks equality
  (`check_signal_write`).

## Why updating NSH increased warnings

The diagnostic is new:

- `nsh-core 0.9.0`: no `warn_write` diagnostic.
- `143d97fe5` (2026-12-16, #6257): added the effect/component-body write
  diagnostic for JS writes.
- `d5bd54d56` (2026-12-17, #6408): filtered out non-signal (memo) writes with
  `node.kind != Kind::Signal` to reduce noise.
- `440e9a401` (2026-12-18, #6595): extended the diagnostic to Rust
  `Signal::set` and `try_set`. Previously Rust `.set` inside an effect was
  silent.

The current nightly `f82061a` (2026-12-19) contains all three changes.
Updating the CLI therefore exposed warnings that were previously silent,
especially from Rust components such as `Ripple`.

## Experiments

- Window only: 0 warnings.
- Window + disabled `Button` + loading `Button`: 2 warnings (one per `Ripple`).
- Window + `effect(() => setTheme(...))` with a fixed seed: 1 warning.
- Full gallery startup (Button page): 3 warnings = 1 `setTheme` + 2 `Ripple`.
- `Button.test.ts`: 3 tests pass; 3 warnings per app start, plus one extra
  warning after theme switching in the second test.

## Upstream recommendations

1. Make NSH internal writes skip the diagnostic while still updating and
   notifying observers.

   `set_tokens` at `crates/nsh-js/src/env.rs:308` should use an internal write
   API (for example `write_internal` / `set_signal_internal`) or
   `untracked_with`. The same applies to other runtime-owned signals written
   from JS APIs (theme, color scheme, accent color, and similar state).

2. Report only real changes.

   Move `warn_write` after `changed()` in
   `crates/nsh-core/src/reactive.rs:1490-1492`, and after
   `check_signal_write` returns `Changed` in
   `crates/nsh-core/src/element/reactive.rs:911-925` for `Signal::set` /
   `try_set`. A no-op write does not make the graph run again and should not
   warn.

3. Keep the warning for real effect writes.

   If a component needs a deliberate reset (for example clearing `press` when
   a pressed button becomes disabled), wrap only the reset in `untracked` or
   move it to the state-change listener. Do not globally exempt
   component-owned signals; that would hide genuine derived-state loops.

## Local workarounds (not applied)

- `galleryTheme`: compute the theme while tracking, then call
  `untracked(() => setTheme(next))`. Do not put `seed()`, `scheme()`,
  `contrast()`, or `accentColor()` inside `untracked`, or the effect loses
  its dependencies.
- `Ripple`: guard with `if ripple.press.get_untracked().is_some()` before
  writing, and wrap the reset in `untracked` if the cancellation is
  deliberate.

These are workarounds; the root fix belongs upstream.

## References

- nsh-m3: `src/interaction/ripple.rs:30`,
  `src/components/button/mod.rs:151`, `examples/gallery/pages/Colors.tsx:25`
- NSH commits: `143d97fe5`, `d5bd54d56`, `440e9a401`, current `f82061a`
