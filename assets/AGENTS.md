# AGENTS.md — assets

Rules for working in `assets/`.

## Sources of truth

- `branding/svg/*.svg` are the canonical logo/OG sources. `branding/png/`
  is generated output — never edit PNGs directly.
- `demo/svg/demo.svg` is the animated terminal demo (SMIL `<animate>`);
  `demo/svg/terminal.svg` is its static final frame. `demo/png/` and
  `demo/gif/` are generated.

## After editing an SVG

1. Run `assets/svg-to-png.sh` (requires `rsvg-convert`) to regenerate the
   sibling `png/` outputs.
2. If the SVG feeds the landing page (`branding/*`), run
   `assets/sync-assets.sh` to update `packages/landing/public/`.
3. `demo.gif` has no in-repo generator — flag to the user that it needs
   regeneration when `demo.svg` changes.

## Content rules

- Terminal/demo text must match real `colors` behaviour:
  - Commands are subcommands: `colors convert "#be185d"`,
    `colors palette "#be185d" -s analogous -n 5`,
    `colors figma hex "#be185d"`, `colors random 3 --seed 7`.
  - `--version` output is `colors <ver> (build <YYYY.MM.DD.hh.mm.ss>)`.
  - Global flags: `-j/--json`, `--swatch`.
- Keep the demo dark-terminal aesthetic: `#0b0b0b` background, `#141414`
  window, `#ff8a5c` prompt, `#7dd3a8` success, mono font stack.
- `og.svg` is 1280x640 (2:1); `logo.svg` is a 420x420 mark (colour-wheel
  segments) that renders as the site favicon.
