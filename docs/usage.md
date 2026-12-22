# Usage

`open-colors` converts between colour spaces, generates tonal palettes, looks up
Figma palettes, and picks random colours. Everything runs locally in a
single static binary.

```bash
open-colors <command> [options]
```

Global flags (accepted by every command):

| Flag            | Effect                                            |
| --------------- | ------------------------------------------------- |
| `-j, --json`    | Machine-readable JSON output                      |
| `--swatch`      | ANSI truecolour blocks next to hex values         |
| `-h, --help`    | Help                                              |
| `-V, --version` | `open-open-open-colors <ver> (build <timestamp>)` |

## convert

Any notation in, every space out — HEX, RGB, HSL, HCL, OKLCH, CMYK plus
relative luminance. `--json` also adds WCAG contrast ratios against white
and black.

Accepted input: `#rgb`/`#rgba`/`#rrggbb`/`#rrggbbaa`, any CSS colour name
(`red`, `rebeccapurple`, …), and `rgb()`/`rgba()`, `hsl()`/`hsla()`,
`hcl()`, `oklch()`, `hsv()`, `cmyk()` — comma or space separated, with
optional `/ alpha` or trailing alpha (parsed but dropped: colours are
opaque), percent rgb channels, and `deg`/`grad`/`rad`/`turn` hue units.

```bash
open-colors convert "#be185d"
open-colors convert "rgb(190, 24, 93)"
open-colors convert "hsl(335, 78%, 42%)"
open-colors convert "oklch(0.525, 0.199, 3.96)"
open-colors convert "cmyk(0, 87, 51, 26)"
open-colors convert "rebeccapurple"
open-colors convert "rgb(255 87 51 / 50%)"
```

## Space-specific converters

Typed entry points when you already know the space:

```bash
open-colors rgb 255 87 51        # r g b, each 0–255
open-colors hsl 11 100 60        # h 0–360, s/l 0–100
open-colors hcl 20 80 50         # h 0–360, c ≥ 0, l 0–100
open-colors oklch 0.7 0.15 200   # l 0–1, c ≥ 0, h 0–360
open-colors cmyk 0 60 100 10     # each 0–100
```

## palette

Tonal palette around a base colour.

```bash
open-colors palette "#6366f1"                    # mono ramp, 7 steps
open-colors palette "#be185d" -s analogous -n 5  # analogous, 5 steps
open-colors palette "#22c55e" -s triadic
open-colors palette "#f97316" -s complementary --swatch
```

Styles: `mono` (default), `analogous`, `triadic`, `complementary`.
`-n/--steps` sets the ramp length (default 7).

## random

Random colours, optionally seeded for reproducible output.

```bash
open-colors random            # one colour
open-colors random 5          # five colours
open-colors random 3 --seed 7 # reproducible
open-colors random 4 --json
```

## figma

Browse the bundled Figma colour palettes.

```bash
open-colors figma hex "#be185d"     # closest named Figma colour + its palette
open-colors figma name "Rose Garnet Meadow"   # palette by name
open-colors figma list              # all palette names
open-colors figma palettes          # every palette with its colours
```

## Output formats

- **Text (default)** — aligned key/value rows for conversions, one hex per
  line for palettes/random.
- **JSON (`-j`)** — a single JSON document on stdout; script-friendly.
- **Swatch (`--swatch`)** — prints an ANSI truecolour block beside each hex
  so previews show in any modern terminal.
