# 08 — Tech Stack

| Layer       | Technology                                             |
| ----------- | ------------------------------------------------------ |
| Language    | Rust (Cargo workspace `crates/*`)                      |
| CLI         | clap                                                   |
| Color math  | `open-colors-core` (custom conversions, OKLCH/HCL)     |
| WASM        | `open-colors-wasm` → `@open.colors/wasm` via wasm-pack |
| Landing     | Next.js 16 static export, React, TS, Tailwind+DaisyUI  |
| Extensions  | VS Code/Zed/JetBrains packages                         |
| Releases    | Static binaries: macOS arm64/amd64, Linux x86_64       |
| CI          | GitHub Actions: test, release, Pages deploy            |
| Package mgr | cargo + pnpm + Turborepo                               |
