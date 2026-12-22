# Colors Vision

Camera colour meter for macOS (and other desktop platforms). Point your webcam
at an object and Colors Vision reports the average colour inside a reticle — in HEX,
RGB, OKLab, OKLCH, and HSL — powered by `open-colors-core` for all colour math.

Built with [Rune](https://github.com/anomalyco/rune) + `rune-kit` (git-pinned,
same stack as the `rune` apps in `open.deck`/`open.pad`), with the shared
Linear-inspired dark theme.

## Features

- Live webcam preview (up to 1280×720) via `nokhwa`, published through a
  shared `rune::Pixels` handle — frames wake the UI directly, no polling
- Corner-bracket reticle drawn over the letterboxed image, tracking the actual
  drawn frame rect
- Readouts: `#RRGGBB`, `rgb()`, `oklab()`, `oklch()`, `hsl()` — each with an
  icon copy button (`CopyButton`, clipboard via `Tx::copy`)
- Freeze switch to hold a reading while you reposition the object
- Sample-window slider (1–25% of the frame's smaller dimension)
- `--no-camera` flag to run the UI without a camera (for testing)
- Camera failure opens a modal with the full error — copyable in one click —
  plus a **Use light sensor** fallback on macOS (True Tone Macs): the screen
  flashes and the ambient light sensor reads the object's colour, no camera
  needed. **Calibrate white** measures a white object first and stores it as
  the per-device reference (NSUserDefaults), keeping colours accurate on
  screens dimmer than nocamera's HDR flash

## Requirements

- Rust stable (workspace toolchain)
- A webcam; on macOS the app needs camera permission (granted on first launch).
  The light-sensor fallback needs a True Tone MacBook (MBP 2018+, Air 2019+)

## Usage

```sh
cargo run -p colors-vision                 # binary: target/debug/colors-vision
cargo run -p colors-vision -- --no-camera
```

Aim the centre reticle at the object, then copy whichever format you need.

## Platforms

- **macOS** — `./scripts/package-app.sh` builds release binaries for arm64 and
  x86_64 and assembles `Colors Vision.app` bundles (ad-hoc signed, icon
  bundled, camera usage description included). Copy `target/dist/ColorsVision.app`
  to `/Applications` for the real dock icon — a bare `cargo run` binary shows
  the generic icon.
- **Linux** — `cargo build --release`; `packaging/colors-vision.desktop` +
  `packaging/colors-vision.png` provide launcher/icon entries.
- **Windows** — `cargo build --release`; `packaging/colors-vision.ico` is the
  app icon (embed with a resource compiler if desired).

## Layout

- `src/main.rs` — `AppSpec`/`App` wiring and the `poll` hook
- `src/state.rs` — `State`: shared `Pixels`, capture status, sampling config
- `src/camera.rs` — `nokhwa` capture thread → `Pixels::set` + status channel
- `src/sensor.rs` — macOS ambient-light-sensor fallback (IOKit HID + screen
  flash); pure colour math in `sensor::math`
- `src/sample.rs` — pure RGBA pixel-averaging + colour sampling (unit-tested)
- `src/view.rs` — preview/reticle/readouts/sampling controls
- `src/theme.rs` — Linear palette through `rune-kit` (`#5e6ad2` accent,
  `#08090a` dark bg)

## License

MIT — see the repository root `LICENSE`.
