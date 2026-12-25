# packages/extensions — open.colors editor extensions

Editor integrations for [open.colors](../../README.md), the color conversion
and palette CLI. All colour math lives in `crates/open-colors-wasm` /
`open-colors-core` — the Zed and JetBrains integrations contain **no** colour
math and shell out to the `open-colors` CLI instead.

## Layout

- `editors/vscode/` (`open-colors-vscode`) — VS Code extension: highlights,
  picks and converts colour literals using `open-colors-core` compiled to
  WebAssembly (`wasm/` generated output, gitignored; `scripts/ensure-wasm.mjs`
  builds it when missing).
- `editors/zed/` (`open-colors-zed`) — Zed extension: `/open-colors <args>`
  assistant slash command; shells out to the `open-colors` CLI
  (`Worktree::which`, else auto-downloads the matching `cli-open-colors-*`
  release asset).
- `editors/jetbrains/` (`open-colors-jetbrains`) — IntelliJ Platform plugin
  (Kotlin, IntelliJ Platform Gradle plugin 2.x): `Colors →` actions shell out
  to the `open-colors` CLI; path configurable in Settings → Tools →
  open-colors.

## Commands

Run inside each editor directory:

```bash
pnpm install && pnpm build && pnpm typecheck && pnpm lint   # vscode
cargo build --target wasm32-wasip2                          # zed
./gradlew build                                             # jetbrains
```

## Conventions

- Never reimplement colour parsing/conversion in TypeScript or Kotlin — use
  the wasm module (VS Code) or the CLI (Zed/JetBrains).
- Keep CLI auto-download behaviour aligned with `zed::download_file`
  conventions; document the configured CLI path setting.
