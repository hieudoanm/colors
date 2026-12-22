# 05 — Data Model

- **Color** — parsed into a canonical internal representation; conversions
  are pure functions between RGB/HSL/HCL/OKLCH/CMYK spaces.
- **Palette** — ordered list of colors generated from a base + scheme
  (analogous, complementary, …) with a count.
- **Figma dataset** — bundled palette/name tables compiled into
  `open-colors-core`; lookup returns the closest named color by distance.
- **Random** — seeded PRNG so `--seed` gives reproducible sets.
- **JSON contract** — every command's `--json` output is a stable
  machine-readable shape (inputs + computed fields).
