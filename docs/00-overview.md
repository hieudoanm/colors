# 00 — Overview

Product vision and scope for `open-colors`.

- **What it is:** an offline color toolkit — conversions between
  HEX/RGB/HSL/HCL/OKLCH/CMYK, palette generation, Figma palette lookup,
  random colors — as one static Rust binary (`open-colors`), a WASM build
  (`@open.colors/wasm`) powering browser tools, and editor extensions.
- **Why it exists:** color math shouldn't need a network call or an
  Electron app — a single static binary does it all.
- **Surfaces:** `crates/open-colors-cli` (`open-colors` binary), `crates/open-colors-core`
  (all math + Figma data), `crates/open-colors-wasm`, `packages/landing`
  (site + `/app` tools), `packages/extensions/*`.
- **Scope boundary:** local computation only — no network, no telemetry;
  Figma data is bundled, not fetched.
