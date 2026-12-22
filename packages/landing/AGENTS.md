# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export landing page + Tailwind CSS v4 + DaisyUI
5, deployed to GitHub Pages at `https://hieudoanm.github.io/open.colors/`
(project site — `basePath: "/open.colors"`, `assetPrefix` likewise in
production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run test         # vitest
pnpm run test:coverage  # vitest + v8, 80% thresholds enforced
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, and the global `Navbar`/`Footer` (all
  content passed as props).
- `src/app/page.tsx` — page content as data passed to the shared components.
- `src/app/app/` — WASM-powered browser tools: `/app/` hub plus one route per
  tool (`/app/converter/`, `/app/palette/`, `/app/figma/`, … — the registry is
  `src/components/color-tools/index.ts`, `COLOR_TOOLS`).
- `src/app/downloads/page.tsx` — release binaries (`cli-open-colors-<target>`)
  and the `scripts/install.sh` snippet.
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`). These files are **byte-identical
  across all `hieudoanm/*/packages/landing` repos** — do not fork them; pass
  content via props instead.
- `src/app/globals.css` — Tailwind v4 imports + the custom DaisyUI
  `open-colors-light`/`open-colors-dark` themes.
- `public/` — `favicon.ico`, `favicon.svg`, `logo.*`, `og.png`, `robots.txt`,
  `sitemap.xml`, `humans.txt`, `llms.txt`, served under `/open.colors/` in
  production.

## Conventions

- Every colour computation goes through `@open.colors/wasm` (JSON-string results
  parsed with `parseWasm` in `src/app/app/shared.ts`); never reimplement colour
  math in TS. `WasmGate` wraps each tool page until `init()` resolves.
- Tool pages live at `src/app/app/<slug>/page.tsx` and pull title/description/
  component from the `COLOR_TOOLS` registry — add tools there, not per-page.
- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features or API routes.
- `basePath`/`assetPrefix` are `/open.colors` in production builds; `next/link`
  and metadata get it automatically, raw `<img src>` paths must include it (see
  the `LOGO` constant in `layout.tsx`).
- Themes are `open-colors-light` and `open-colors-dark` (dark default);
  `ThemeToggle` persists the choice in `localStorage` under `open-colors-theme`.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- Design follows the "AI unslop" rules: no filler badges, monospace only for
  code/commands, real CLI output in demos.
- Terminal output must reflect real `open-colors` output — regenerate it if the
  CLI output format changes. Demo commands use the real subcommands (`convert`,
  `palette`, `figma`, `random`) and real flag names.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run test` (80% coverage) +
`pnpm run build` (static export must produce `out/`).

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may
all differ from your training data. Read the relevant guide in
`node_modules/next/dist/docs/` (resolved from this file's directory; in
monorepos the `next` package may not be visible from the repo root) before
writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at
`node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a
diff only re-creates the uncommitted change; committing it with your work keeps
the tree clean.

<!-- END:nextjs-agent-rules -->
