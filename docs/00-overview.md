# 00 — Overview

Product vision and scope for `colors`.

- **What it is:** an offline color toolkit — conversions between
  HEX/RGB/HSL/HCL/OKLCH/CMYK, palette generation, Figma palette lookup,
  random colors — as one static Rust binary (`colors`), a WASM build
  (`@colors/wasm`) powering browser tools, and editor extensions.
- **Why it exists:** color math shouldn't need a network call or an
  Electron app — a single static binary does it all.
- **Surfaces:** `crates/colors-cli` (`colors` binary), `crates/colors-core`
  (all math + Figma data), `crates/colors-wasm`, `packages/landing`
  (site + `/app` tools), `packages/extensions/*`.
- **Scope boundary:** local computation only — no network, no telemetry;
  Figma data is bundled, not fetched.
