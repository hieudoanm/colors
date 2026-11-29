# AGENTS.md — `packages/extensions/zed`

Zed extension for colors: a Rust `cdylib` compiled to `wasm32-wasip2` that
exposes a `/colors <args>` assistant slash command. Like the JetBrains
plugin it contains **no** colour math — it shells out to the `colors` CLI
(`Worktree::which`, else auto-downloads the matching `cli-colors-*`
release asset via `zed::download_file`).

## Layout

| Path             | Holds                                                          |
| ---------------- | -------------------------------------------------------------- |
| `extension.toml` | Zed manifest: id, metadata, `[slash_commands.colors]`          |
| `Cargo.toml`     | cdylib crate; only dep is `zed_extension_api = "=0.7.0"`       |
| `src/lib.rs`     | `Extension` impl: `run_slash_command` → CLI spawn + argv split |
| `Makefile`       | `build` / `package` / `lint` / `format` / `clean`              |
| `download/`      | `extension-zed-colors.tar.gz` release artifact                 |

## Rules

- Build target is **`wasm32-wasip2`** (not `wasip1`, not
  `wasm32-unknown-unknown`). `make build`/`make package` handle it.
- The crate is a member of the root Cargo workspace — the package tarball
  embeds a copy of the root `Cargo.lock` (see Makefile).
- `zed_extension_api` is pinned to `=0.7.0` for Zed ABI compatibility —
  do not update casually. In 0.7.0 `Command::output().status` is
  `Option<i32>` and `SlashCommandOutput` is a struct literal
  `{ text, sections }`, not `::new`.
- Keep `build_argv` (the shell-like arg splitter + subcommand validation)
  pure and unit-tested.
- Release asset name is fixed: `extension-zed-colors.tar.gz`.
