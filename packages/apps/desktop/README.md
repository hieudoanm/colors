# packages/apps/desktop — open.colors desktop app

`colors-vision` — desktop camera colour meter. Single Rust binary: Rune +
rune-kit UI, `nokhwa` webcam capture, `open-colors-core` for all colour
conversions (plus a macOS ambient-light-sensor fallback). See
`rune/AGENTS.md` for details.

## Layout

- `rune/` (`colors-vision`):
  - `src/sample.rs` — pure RGBA-slice → `Color` sampling (unit-testable)
  - `src/camera.rs` — `nokhwa` capture thread (`camera-sync-impl` feature
    keeps `Camera: Send`)
  - `src/sensor.rs` — macOS IOKit HID ambient-light sensor + display-flash
    fallback (`cfg(target_os = "macos")`; `build.rs` links PrivateFrameworks)
  - `src/theme.rs`/`src/view.rs` — Linear theme UI
  - Standalone crate, own `Cargo.lock`, git-pinned Rune/rune-kit

## Commands

Run inside `rune/`:

```bash
cargo run -p colors-vision                  # the app
cargo run -p colors-vision -- --no-camera   # UI without webcam (testing)
cargo test -p colors-vision
cargo llvm-cov -p colors-vision --all-targets   # ≥80% line coverage
```

## Conventions

- Colour math lives in `open-colors-core` only — never reimplement
  conversions; call `Color`/`Rgb` methods.
- Camera frames flow worker → shared `rune::Pixels::set`; status over an
  mpsc channel drained in `State::poll` — no per-frame copies or unbounded
  queues.
- UI is Rune + rune-kit, never egui/eframe.
