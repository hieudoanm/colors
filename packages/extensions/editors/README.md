# open.colors — editor extensions

Editor integrations for [colors](https://github.com/hieudoanm/open.colors) —
colour highlighting, picking, conversion, and palette generation, powered by
`open-colors-core` (wasm) or the `open-colors` CLI.

| Editor    | Directory    | Stack           | How it works                                                          |
| --------- | ------------ | --------------- | --------------------------------------------------------------------- |
| VS Code   | `vscode/`    | TypeScript      | `open-colors-core` compiled to WASM (`open-colors-vscode`)            |
| Zed       | `zed/`       | Rust            | `/open-open-colors <args>` slash command drives the `open-colors` CLI |
| JetBrains | `jetbrains/` | Kotlin + Gradle | Right-click / `Tools → Colors` actions via the `open-colors` CLI      |

## Build

```bash
# VS Code
pnpm --filter open-colors-vscode build

# Zed
make -C packages/extensions/editors/zed package

# JetBrains — plugin zip via the IntelliJ Gradle plugin
cd packages/extensions/editors/jetbrains && ./gradlew buildPlugin
```

Per-extension READMEs and `AGENTS.md` files document commands, packaging, and
conventions in detail.
