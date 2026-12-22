# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` are the canonical logo/OG sources. `branding/png/`
  is generated output — never edit PNGs directly.
- `demo/svg/demo.svg` is the animated terminal demo (SMIL `<animate>`);
  `demo/svg/terminal.svg` is its static final frame. `demo/png/` and
  `demo/gif/` are generated.

## Commands

```bash
./assets/svg-to-png.sh            # regenerate PNGs (requires rsvg-convert)
./assets/sync-assets.sh           # copy branding into packages/landing/public/
```

`demo.gif` has no in-repo generator — flag to the user that it needs
regeneration when `demo.svg` changes.

## Conventions

- Terminal/demo text must match real `open-colors` behaviour:
  - Commands are subcommands: `open-open-colors convert "#be185d"`,
    `open-open-colors palette "#be185d" -s analogous -n 5`,
    `open-open-colors figma hex "#be185d"`, `open-open-colors random 3 --seed 7`.
  - `--version` output is `open-open-open-colors <ver> (build <YYYY.MM.DD.hh.mm.ss>)`.
  - Global flags: `-j/--json`, `--swatch`.
- Keep the demo dark-terminal aesthetic: `#0b0b0b` background, `#141414`
  window, `#ff8a5c` prompt, `#7dd3a8` success, mono font stack.
- `og.svg` is 1280x640 (2:1); `logo.svg` is a 420x420 mark (colour-wheel
  segments) that renders as the site favicon.

## Validation

Regenerated PNGs committed alongside the SVG change; landing assets in sync
after `sync-assets.sh`.

## Brand mark

- The logo/favicon glyph must come from a **`react-icons/pi` (Phosphor) icon
  SVG** — the same icon set the landing page uses — not a hand-drawn path.
  Keep the existing background/stroke styling when swapping glyphs.
