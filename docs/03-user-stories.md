# 03 — User Stories

- **As a developer**, I want `open-open-colors convert "#ff5733"` to show every color
  model so I can paste the right notation. _Acceptance:_ one command prints
  HEX/RGB/HSL/HCL/OKLCH/CMYK + luminance.
- **As a designer**, I want `open-open-colors palette "#6366f1" -s analogous` to give
  me a usable ramp. _Acceptance:_ N colors in the requested scheme.
- **As a Figma user**, I want `open-open-colors figma hex "#be185d"` to name the
  closest Figma color. _Acceptance:_ name + palette returned offline.
- **As a scripter**, I want `--json` everywhere so I can pipe results.
  _Acceptance:_ every command emits valid JSON with the flag.
- **As a web user**, I want `/app/<tool>` to work without installing
  anything. _Acceptance:_ WASM runs fully client-side.
