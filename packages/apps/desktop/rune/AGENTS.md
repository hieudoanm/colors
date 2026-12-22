# AGENTS.md — packages/apps/desktop/rune (`colors-vision` binary)

Colors Vision: desktop camera colour meter. Rune + rune-kit UI (git-pinned rev
`be1ddc976a440563649e9b78f1044d9f7699f799`, features `shell-layout`, `table`,
`extra-widgets`), `nokhwa` webcam capture, `open-colors-core` for all colour
conversions. Package and binary are `colors-vision` — `rune` names only the UI
framework/platform, not the app.

## Commands

```bash
cargo run -p colors-vision                  # run the app (binary: colors-vision)
cargo run -p colors-vision -- --no-camera   # UI without webcam (testing)
cargo test -p colors-vision
cargo clippy -p colors-vision --all-targets -- -D warnings
cargo fmt -p colors-vision -- --check
cargo llvm-cov -p colors-vision --all-targets   # line coverage ≥ 80%
```

## Conventions

- Colour math lives in `open-colors-core` only — never reimplement
  conversions here; call `Color`/`Rgb` methods (`to_hex`, `to_oklab`,
  `to_oklch`, `to_hsl`, …).
- `src/sample.rs` stays pure (RGBA slice in, `Color` out, no camera/UI deps)
  so sampling stays unit-testable; keep tests there.
- UI is **Rune + rune-kit, never egui/eframe** — same stack and Linear theme
  as the sibling `rune` apps in `open.deck`/`open.pad`.
- Camera frames flow worker thread → shared `rune::Pixels::set` (which wakes
  the window itself); status goes over a `std::sync::mpsc` channel drained in
  `State::poll`. Do not reintroduce per-frame frame copies or unbounded queues.
- `nokhwa` uses the `camera-sync-impl` feature so `Camera` is `Send` for the
  capture thread — do not remove the feature. `camera.rs` probes camera
  indices 0–3 and three `RequestedFormatType`s (exact 1280×720, exact
  640×480, then `AbsoluteHighestResolution`) and rejects pixel formats
  `decode_image::<RgbAFormat>` can't handle, with a decode-failure watchdog.
- `src/sensor.rs` is the macOS ambient-light-sensor fallback (the
  os6/nocamera technique): IOKit HID FFI reads CIE XYZ, a private
  `DisplayServices` brightness boost + borderless screen-saver-level
  `NSWindow` (objc2-app-kit) flashes the built-in display white→black→white.
  `build.rs` adds `/System/Library/PrivateFrameworks` to the link search —
  do not remove it. All platform code is `cfg(target_os = "macos")`; the pure
  colour math lives in `sensor::math` so it stays unit-testable.
- Camera failure surfaces as a `Dialog::alert` modal in `view.rs` with a
  `CopyButton` error report and a "Use light sensor" action; dismissal is
  tracked by `State::error_dismissed` and resets when status leaves `Failed`.
- The reticle mirrors `SurfaceFit::Fit` letterboxing math from the laid-out
  preview rect (`El::on_layout` → `State::preview_size`); keep the two in sync
  if the fit mode changes.
- `packages/apps/` is outside the pnpm workspace; this crate is a Cargo
  workspace member via `packages/apps/desktop/rune` in the root `members`.
- The crate is lib + bin: `src/lib.rs` exposes the modules so `tests/` can
  drive them headlessly; `src/main.rs` is only the `AppSpec`/`App` entry.
- App icon sources: `assets/ColorsVision.iconset/` + `ColorsVision.icns`
  (regenerate from `assets/branding/svg/logo.svg` at the repo root via
  rsvg-convert + ImageMagick + `iconutil`); `packaging/` holds the Linux
  `.desktop`/PNG and Windows `.ico`. macOS `.app` bundles come from
  `scripts/package-app.sh` — the `NSCameraUsageDescription` in its Info.plist
  is required for camera access.
- The view keeps a 14pt spacer above the header (`view.rs`) to clear the
  macOS traffic lights — same convention as the sibling `rune` apps; do not
  remove it.

## Validation

`cargo test -p colors-vision`, `cargo clippy -p colors-vision
--all-targets -- -D warnings`, `cargo fmt --all -- --check`,
`cargo llvm-cov -p colors-vision --all-targets` (≥80% lines), and
`cargo build -p colors-vision` must pass. `tests/` holds the integration
suite; `src/camera.rs`'s capture loop, `src/sensor.rs`'s macOS FFI, and
`src/main.rs` are the hardware/entry-bound code left uncovered — the root
`Makefile` coverage target ignores those three files for llvm-cov. Do not
unit-test them against real devices.
