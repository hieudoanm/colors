# 03 — User Stories

- **As a developer**, I want `colors convert "#ff5733"` to show every color
  model so I can paste the right notation. *Acceptance:* one command prints
  HEX/RGB/HSL/HCL/OKLCH/CMYK + luminance.
- **As a designer**, I want `colors palette "#6366f1" -s analogous` to give
  me a usable ramp. *Acceptance:* N colors in the requested scheme.
- **As a Figma user**, I want `colors figma hex "#be185d"` to name the
  closest Figma color. *Acceptance:* name + palette returned offline.
- **As a scripter**, I want `--json` everywhere so I can pipe results.
  *Acceptance:* every command emits valid JSON with the flag.
- **As a web user**, I want `/app/<tool>` to work without installing
  anything. *Acceptance:* WASM runs fully client-side.
