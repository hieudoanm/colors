//! `open-colors` — colour conversion and palette generation CLI.
//!
//! All colour math lives in the `color` crate (open-colors-core); this binary
//! only parses arguments, formats output, and dispatches.

use clap::{Parser, Subcommand};
use color::{parse, Color, PaletteStyle};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "open-colors",
    version = concat!(env!("CARGO_PKG_VERSION"), " (build ", env!("BUILD_TIME"), ")"),
    about = "Color conversion and palette generation",
    long_about = "Convert between HEX, RGB, HSL, HCL, OKLCH and CMYK, \
                  generate tonal palettes, and pick random colours."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,

    /// Output as JSON
    #[arg(long, short = 'j', global = true)]
    json: bool,

    /// Print ANSI truecolor swatches next to hex values
    #[arg(long, global = true)]
    swatch: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Convert any colour notation to every colour space
    Convert {
        /// #hex (3/4/6/8 digits), CSS colour name, rgb()/rgba(), hsl()/hsla(),
        /// hcl(), oklch(), hsv() or cmyk() — comma or space separated
        color: String,
    },
    /// Convert RGB values (0–255)
    Rgb { r: i32, g: i32, b: i32 },
    /// Convert HSL values (h 0–360, s/l 0–100)
    Hsl { h: f64, s: f64, l: f64 },
    /// Convert CIELCH values (h 0–360, c ≥ 0, l 0–100)
    Hcl { h: f64, c: f64, l: f64 },
    /// Convert OKLCH values (l 0–1, c ≥ 0, h 0–360)
    Oklch { l: f64, c: f64, h: f64 },
    /// Convert CMYK values (0–100)
    Cmyk { c: f64, m: f64, y: f64, k: f64 },
    /// Generate a tonal palette around a base colour
    Palette {
        /// base colour in any supported notation
        color: String,
        /// mono | analogous | triadic | complementary
        #[arg(long, short = 's', default_value = "mono")]
        style: String,
        /// number of colours in the ramp
        #[arg(long, short = 'n', default_value_t = 7)]
        steps: usize,
    },
    /// Generate random colours
    Random {
        /// how many colours to generate
        #[arg(default_value_t = 1)]
        count: usize,
        /// seed for reproducible output
        #[arg(long)]
        seed: Option<u64>,
    },
    /// Figma colour palettes: closest-match lookup and palette browsing
    Figma {
        #[command(subcommand)]
        command: FigmaCommand,
    },
}

#[derive(Subcommand)]
enum FigmaCommand {
    /// Find the closest named Figma colour to a hex code
    Hex { hex: String },
    /// List all Figma palette names
    List,
    /// Look up a Figma colour palette by name
    Name { name: String },
    /// Display all Figma palettes with their colours
    Palettes,
}

fn resolve(input: &str) -> Result<Color, String> {
    parse(input)
}

fn conversions_json(c: &Color, input: &str) -> serde_json::Value {
    let (h, s, l) = c.rgb.to_hsl();
    let (hh, cc, ll) = c.to_hcl();
    let (ol, oc, oh) = c.to_oklch();
    let (cy, m, y, k) = c.to_cmyk();
    let white = Color::from_rgb(color::Rgb {
        r: 255,
        g: 255,
        b: 255,
    });
    let black = Color::from_rgb(color::Rgb { r: 0, g: 0, b: 0 });
    serde_json::json!({
        "input": input,
        "hex": c.to_hex(),
        "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
        "hsl": { "h": h, "s": s, "l": l },
        "hcl": { "h": hh, "c": cc, "l": ll },
        "oklch": { "l": ol, "c": oc, "h": oh },
        "cmyk": { "c": cy, "m": m, "y": y, "k": k },
        "luminance": c.luminance(),
        "contrast_white": (c.contrast(&white) * 100.0).round() / 100.0,
        "contrast_black": (c.contrast(&black) * 100.0).round() / 100.0,
    })
}

fn print_conversions(c: &Color, input: &str) {
    let (h, s, l) = c.rgb.to_hsl();
    let (hh, cc, ll) = c.to_hcl();
    let (ol, oc, oh) = c.to_oklch();
    let (cy, m, y, k) = c.to_cmyk();
    println!("Input    : {input}");
    println!("HEX      : {}", c.to_hex());
    println!("RGB      : {}", c.rgb);
    println!("HSL      : h={h:.2}°, s={s:.2}%, l={l:.2}%");
    println!("HCL      : h={hh:.2}°, c={cc:.2}, l={ll:.2}");
    println!("OKLCH    : L={ol:.3}, C={oc:.3}, H={oh:.2}°");
    println!("CMYK     : C={cy:.1}%, M={m:.1}%, Y={y:.1}%, K={k:.1}%");
    println!("Luminance: {:.3}", c.luminance());
}

fn print_swatches(colors: &[Color]) {
    for c in colors {
        let hex = c.to_hex();
        let rgb = c.rgb;
        // Two blocks of truecolor background so the swatch is visible.
        println!(
            "\x1b[48;2;{};{};{}m      \x1b[0m {}",
            rgb.r, rgb.g, rgb.b, hex
        );
    }
}

fn run(cli: &Cli) -> Result<(), String> {
    match &cli.command {
        Command::Convert { color } => {
            let c = resolve(color)?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, color)).unwrap()
                );
            } else {
                print_conversions(&c, color);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Rgb { r, g, b } => {
            let c = Color::from_rgb(color::Rgb::new(*r, *g, *b)?);
            let input = format!("rgb({r}, {g}, {b})");
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, &input)).unwrap()
                );
            } else {
                print_conversions(&c, &input);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Hsl { h, s, l } => {
            let c = Color::from_rgb(color::Hsl::new(*h, *s, *l)?.to_rgb());
            let input = format!("hsl({h}, {s}, {l})");
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, &input)).unwrap()
                );
            } else {
                print_conversions(&c, &input);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Hcl { h, c: ch, l } => {
            let c = Color::from_rgb(color::Hcl::new(*h, *ch, *l)?.to_rgb());
            let input = format!("hcl({h}, {ch}, {l})");
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, &input)).unwrap()
                );
            } else {
                print_conversions(&c, &input);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Oklch { l, c: ch, h } => {
            let c = Color::from_rgb(color::Oklch::new(*l, *ch, *h)?.to_rgb());
            let input = format!("oklch({l}, {ch}, {h})");
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, &input)).unwrap()
                );
            } else {
                print_conversions(&c, &input);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Cmyk { c: cy, m, y, k } => {
            let c = Color::from_rgb(color::Cmyk::new(*cy, *m, *y, *k)?.to_rgb());
            let input = format!("cmyk({cy}, {m}, {y}, {k})");
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&conversions_json(&c, &input)).unwrap()
                );
            } else {
                print_conversions(&c, &input);
                if cli.swatch {
                    print_swatches(&[c]);
                }
            }
        }
        Command::Palette {
            color,
            style,
            steps,
        } => {
            let base = resolve(color)?;
            let style = PaletteStyle::parse(style)?;
            let colors = color::palette(&base, style, *steps);
            if cli.json {
                let out: Vec<serde_json::Value> = colors
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "hex": c.to_hex(),
                            "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "base": base.to_hex(),
                        "style": style.as_str(),
                        "colors": out,
                    }))
                    .unwrap()
                );
            } else {
                println!("Palette ({}) around {}", style.as_str(), base.to_hex());
                for c in &colors {
                    println!("  {}", c.to_hex());
                }
                if cli.swatch {
                    print_swatches(&colors);
                }
            }
        }
        Command::Random { count, seed } => {
            let colors = color::random_colors(*count, *seed);
            if cli.json {
                let out: Vec<serde_json::Value> = colors
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "hex": c.to_hex(),
                            "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&out).unwrap());
            } else {
                for c in &colors {
                    println!("{}  {}", c.to_hex(), c.rgb);
                }
                if cli.swatch {
                    print_swatches(&colors);
                }
            }
        }
        Command::Figma { command } => run_figma(command, cli.json)?,
    }
    Ok(())
}

fn run_figma(cmd: &FigmaCommand, json: bool) -> Result<(), String> {
    match cmd {
        FigmaCommand::Hex { hex } => {
            let c = color::figma::closest(hex).ok_or_else(|| format!("invalid hex: {hex}"))?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "input": hex,
                        "name": c.name,
                        "hex": c.hex,
                        "distance": c.distance,
                        "exact_match": c.exact_match,
                        "palettes": c.palettes,
                    }))
                    .unwrap()
                );
            } else if c.exact_match {
                println!("Exact match: {} {}", c.hex, c.name);
            } else {
                println!(
                    "Closest match: {} {} (distance: {:.2})",
                    c.hex, c.name, c.distance
                );
            }
            if !json {
                for p in c.palettes.iter().take(3) {
                    println!("Palette: {p}");
                }
            }
        }
        FigmaCommand::List => {
            let names = color::figma::palette_names();
            if json {
                println!("{}", serde_json::to_string(&names).unwrap());
            } else {
                for n in names {
                    println!("{n}");
                }
            }
        }
        FigmaCommand::Name { name } => {
            if let Some((pn, colors)) = color::figma::palette(name) {
                if json {
                    let out: Vec<serde_json::Value> = colors
                        .iter()
                        .map(|c| serde_json::json!({ "name": c.name, "hex": c.hex }))
                        .collect();
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "palette": pn,
                            "colors": out,
                        }))
                        .unwrap()
                    );
                } else {
                    println!("Palette: {pn}");
                    for c in colors {
                        println!("  {} {}", c.hex, c.name);
                    }
                }
                return Ok(());
            }
            // Not a palette — try a colour-name lookup, then palette suggestions.
            if let Some(hex) = color::figma::lookup(name) {
                let exact = color::figma::exact_name(name);
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "name": exact,
                            "hex": hex,
                        }))
                        .unwrap()
                    );
                } else {
                    println!("{hex} {exact}");
                }
                return Ok(());
            }
            let ql = name.to_lowercase();
            let suggestions: Vec<&str> = color::figma::palette_names()
                .into_iter()
                .filter(|n| n.to_lowercase().contains(&ql))
                .collect();
            if !suggestions.is_empty() {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "error": format!("palette '{name}' not found"),
                            "similar": suggestions,
                        }))
                        .unwrap()
                    );
                } else {
                    println!("Palette '{name}' not found. Did you mean?");
                    for s in suggestions {
                        println!("  {s}");
                    }
                }
                return Ok(());
            }
            return Err(format!("palette '{name}' not found"));
        }
        FigmaCommand::Palettes => {
            if json {
                let out: Vec<serde_json::Value> = color::figma::palettes()
                    .iter()
                    .map(|(pn, colors)| {
                        serde_json::json!({
                            "palette": pn,
                            "colors": colors.iter().map(|c| serde_json::json!({
                                "name": c.name, "hex": c.hex,
                            })).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&out).unwrap());
            } else {
                for (pn, colors) in color::figma::palettes() {
                    println!("Palette: {pn}");
                    for c in colors.iter().take(8) {
                        println!("  {} {}", c.hex, c.name);
                    }
                    if colors.len() > 8 {
                        println!("  … {} more", colors.len() - 8);
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
