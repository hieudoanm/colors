# colors — editor extensions

Editor integrations for [colors](https://github.com/hieudoanm/colors) —
colour highlighting, picking, conversion, and palette generation, powered by
`colors-core` (wasm) or the `colors` CLI.

| Editor    | Directory    | Stack           | How it works                                                |
| --------- | ------------ | --------------- | ----------------------------------------------------------- |
| VS Code   | `vscode/`    | TypeScript      | `colors-core` compiled to WASM (`colors-vscode`)            |
| Zed       | `zed/`       | Rust            | `/colors <args>` slash command drives the `colors` CLI      |
| JetBrains | `jetbrains/` | Kotlin + Gradle | Right-click / `Tools → Colors` actions via the `colors` CLI |

## Build

```bash
# VS Code
pnpm --filter colors-vscode build

# Zed
make -C packages/extensions/editors/zed package

# JetBrains — plugin zip via the IntelliJ Gradle plugin
cd packages/extensions/editors/jetbrains && ./gradlew buildPlugin
```

Per-extension READMEs and `AGENTS.md` files document commands, packaging, and
conventions in detail.
