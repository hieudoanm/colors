// Colors — Zed extension.
//
// Zed's extension API exposes no editor decoration or hover surface, so the
// only user-invokable hook is the assistant slash command:
// `/open-open-colors <args>` runs the `open-colors` CLI and returns its output.
//
// The binary is taken from PATH when present (`Worktree::which`), otherwise
// the matching `cli-open-colors-*` release asset is downloaded into the
// extension's working directory once.
//
// Argument handling: a leading subcommand (`convert`, `rgb`, `hsl`, `hcl`,
// `oklch`, `cmyk`, `palette`, `random`, `figma`) is passed through as-is;
// anything else is treated as a colour and converted.

use std::sync::Mutex;

use zed::process::Command;
use zed_extension_api::{self as zed, DownloadedFileType};

const RELEASE_BASE: &str = "https://github.com/hieudoanm/open.colors/releases/download/latest";
const BINARY_NAME: &str = "open-colors";
const SUBCOMMANDS: [&str; 9] = [
    "convert", "rgb", "hsl", "hcl", "oklch", "cmyk", "palette", "random", "figma",
];

struct ColorsExtension {
    /// Cached path to a downloaded CLI binary (None until first download).
    binary: Mutex<Option<String>>,
}

impl zed::Extension for ColorsExtension {
    fn new() -> Self {
        Self {
            binary: Mutex::new(None),
        }
    }

    fn run_slash_command(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
        worktree: Option<&zed::Worktree>,
    ) -> zed::Result<zed::SlashCommandOutput> {
        if command.name != "open-colors" {
            return Err(format!("unknown command: {}", command.name));
        }
        let worktree = worktree.ok_or("no worktree for /open-colors")?;
        let bin = self.colors_binary(worktree)?;
        let joined = args.join(" ");
        let argv = build_argv(&joined);

        let output = run_colors(&bin, &argv)?;
        if output.status != Some(0) {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("open-colors failed: {}", stderr.trim()));
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            return Err("open-colors produced no output".into());
        }
        Ok(zed::SlashCommandOutput {
            text,
            sections: vec![],
        })
    }
}

/// `/open-colors #be185d` -> `convert #be185d`; `/open-colors palette ...` passes
/// through. Global flags (`--json`, `--swatch`) are left untouched.
fn build_argv(args: &str) -> Vec<String> {
    let trimmed = args.trim();
    let tokens: Vec<String> = trimmed
        .split_whitespace()
        .map(|t| t.trim_matches(|c| c == '"' || c == '\'').to_string())
        .collect();
    let is_subcommand = tokens
        .first()
        .is_some_and(|first| SUBCOMMANDS.contains(&first.as_str()));
    if is_subcommand || tokens.is_empty() {
        tokens
    } else {
        let mut argv = vec!["convert".to_string()];
        argv.extend(tokens);
        argv
    }
}

/// Try the cached download path first (`./<bin>`, the extension working
/// directory, where `download_file` places binaries) and then the bare name
/// (PATH lookup) if spawning fails.
fn run_colors(bin: &str, argv: &[String]) -> zed::Result<zed::process::Output> {
    let mut last_err = String::new();
    for candidate in [format!("./{bin}"), bin.to_string()] {
        match Command::new(&candidate).args(argv).output() {
            Ok(out) => return Ok(out),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

impl ColorsExtension {
    fn colors_binary(&self, worktree: &zed::Worktree) -> zed::Result<String> {
        if let Some(path) = worktree.which("open-colors") {
            return Ok(path);
        }

        let mut cache = self.binary.lock().map_err(|e| e.to_string())?;
        if let Some(path) = cache.as_ref() {
            return Ok(path.clone());
        }

        let (os, arch) = zed::current_platform();
        let (asset, local_name) = match (os, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => {
                ("cli-open-colors-aarch64-apple-darwin", BINARY_NAME)
            }
            (zed::Os::Mac, zed::Architecture::X8664) => {
                ("cli-open-colors-x86_64-apple-darwin", BINARY_NAME)
            }
            (zed::Os::Linux, zed::Architecture::X8664) => {
                ("cli-open-colors-x86_64-unknown-linux-gnu", BINARY_NAME)
            }
            (zed::Os::Windows, zed::Architecture::X8664) => (
                "cli-open-colors-x86_64-pc-windows-msvc.exe",
                "open-colors.exe",
            ),
            _ => return Err("no open-colors release binary for this platform".into()),
        };

        let url = format!("{RELEASE_BASE}/{asset}");
        zed::download_file(&url, local_name, DownloadedFileType::Uncompressed)?;
        if os != zed::Os::Windows {
            zed::make_file_executable(local_name)?;
        }

        *cache = Some(local_name.to_string());
        Ok(local_name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::build_argv;

    #[test]
    fn bare_colour_gets_convert() {
        assert_eq!(build_argv("#be185d"), vec!["convert", "#be185d"]);
    }

    #[test]
    fn subcommands_pass_through() {
        assert_eq!(
            build_argv("palette \"#be185d\" -s analogous -n 5"),
            vec!["palette", "#be185d", "-s", "analogous", "-n", "5"]
        );
        assert_eq!(build_argv("figma hex #fff"), vec!["figma", "hex", "#fff"]);
        assert_eq!(
            build_argv("random 3 --seed 7"),
            vec!["random", "3", "--seed", "7"]
        );
    }

    #[test]
    fn global_flags_do_not_trigger_convert() {
        // `--json` is a clap global flag, so `convert --json #fff` is valid.
        assert_eq!(build_argv("--json #fff"), vec!["convert", "--json", "#fff"]);
    }
}

zed::register_extension!(ColorsExtension);
