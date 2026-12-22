# open.colors — JetBrains plugin

Colour conversion and palette generation inside JetBrains IDEs (IntelliJ
IDEA, PyCharm, GoLand, …) powered by the shared `open-colors` CLI.

## Features

- **Convert Colour** — right-click in the editor or `Tools → Colors →
Convert Colour`. Picks up a colour literal under the caret (`#hex`,
  `rgb()`, `hsl()`, `hcl()`, `oklch()`, `cmyk()`), converts it to every
  space, and lets you copy the chosen notation — HEX, RGB, HSL, HCL, OKLCH
  or CMYK — to the clipboard. The chosen value can also replace the literal
  in place. With no literal under the caret it prompts for any colour
  input.
- **Generate Palette** — `Tools → Colors → Generate Palette`. Free-form
  input: `#be185d [mono|analogous|triadic|complementary] [steps]`.
- **Random Colours** — `Tools → Colors → Random Colours`.

## Requirements

- JetBrains IDE 2024.3 or newer.
- The `open-colors` CLI on `PATH`, or a custom path in
  **Settings → Tools → open-colors**.

The plugin shells out to the CLI — the same approach as the Zed extension —
so it supports every notation `open-colors-core` parses.

## Build & run

```bash
./gradlew runIde        # sandbox IDE with the plugin installed
./gradlew buildPlugin   # → build/distributions/open-colors-jetbrains-0.0.1.zip
./gradlew test koverVerify
```

Kotlin + IntelliJ Platform Gradle plugin (`org.jetbrains.intellij.platform`
2.x), modeled on `vectors/packages/extensions/editors/jetbrains`.

## Install

**Settings → Plugins → ⚙ → Install Plugin from Disk…** and pick the
`.zip` from `build/distributions/`.
