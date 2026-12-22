use std::process::Command;

fn colors(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_open-colors"))
        .args(args)
        .output()
        .expect("failed to run colors")
}

fn stdout(args: &[&str]) -> String {
    let out = colors(args);
    assert!(
        out.status.success(),
        "colors {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(args: &[&str]) -> String {
    let out = colors(args);
    assert!(
        !out.status.success(),
        "colors {args:?} unexpectedly succeeded"
    );
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn version() {
    let out = colors(&["--version"]);
    assert!(out.status.success());
    let v = String::from_utf8_lossy(&out.stdout);
    assert!(v.contains("open-colors 0.0.1"));
    assert!(v.contains("build"));
}

#[test]
fn convert_text() {
    let out = stdout(&["convert", "#be185d"]);
    assert!(out.contains("HEX      : #BE185D"));
    assert!(out.contains("RGB      : rgb(190, 24, 93)"));
    assert!(out.contains("HSL"));
    assert!(out.contains("HCL"));
    assert!(out.contains("OKLCH"));
    assert!(out.contains("CMYK"));
    assert!(out.contains("Luminance"));
}

#[test]
fn convert_json() {
    let out = stdout(&["convert", "#ff0000", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["hex"], "#FF0000");
    assert_eq!(v["rgb"]["r"], 255);
    assert_eq!(v["rgb"]["g"], 0);
    assert_eq!(v["rgb"]["b"], 0);
    assert!(v["hsl"]["h"].is_number());
    assert!(v["cmyk"]["m"].is_number());
    assert!(v["luminance"].is_number());
    assert!(v["contrast_white"].is_number());
    assert!(v["contrast_black"].is_number());
}

#[test]
fn convert_swatch() {
    let out = stdout(&["convert", "#ff0000", "--swatch"]);
    assert!(out.contains("\x1b[48;2;255;0;0m"));
}

#[test]
fn convert_invalid() {
    let err = stderr(&["convert", "not-a-color"]);
    assert!(err.contains("error:"));
}

#[test]
fn space_commands() {
    for args in [
        vec!["rgb", "255", "0", "0"],
        vec!["hsl", "0", "100", "50"],
        vec!["hcl", "20", "80", "50"],
        vec!["oklch", "0.6", "0.15", "250"],
        vec!["cmyk", "0", "100", "100", "0"],
    ] {
        let out = stdout(&args);
        assert!(out.contains("HEX"), "{args:?} missing HEX line");
    }
}

#[test]
fn space_commands_json() {
    for args in [
        vec!["rgb", "0", "255", "0", "-j"],
        vec!["hsl", "120", "100", "25", "-j"],
        vec!["hcl", "120", "50", "50", "-j"],
        vec!["oklch", "0.5", "0.1", "200", "-j"],
        vec!["cmyk", "100", "0", "0", "0", "-j"],
    ] {
        let out = stdout(&args);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v["hex"].is_string(), "{args:?}");
    }
}

#[test]
fn space_commands_out_of_range() {
    assert!(!colors(&["rgb", "300", "0", "0"]).status.success());
    assert!(!colors(&["hsl", "400", "50", "50"]).status.success());
    assert!(!colors(&["hcl", "0", "-1", "50"]).status.success());
    assert!(!colors(&["oklch", "2", "0", "0"]).status.success());
    assert!(!colors(&["cmyk", "0", "0", "0", "101"]).status.success());
}

#[test]
fn palette_text() {
    let out = stdout(&["palette", "#6366f1", "--style", "triadic", "-n", "5"]);
    assert!(out.contains("Palette (triadic)"));
    assert_eq!(out.lines().filter(|l| l.starts_with("  #")).count(), 5);
}

#[test]
fn palette_json() {
    let out = stdout(&["palette", "#808080", "-s", "mono", "-n", "4", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["style"], "mono");
    assert_eq!(v["colors"].as_array().unwrap().len(), 4);
}

#[test]
fn palette_bad_style_and_color() {
    let err = stderr(&["palette", "#fff", "-s", "neon"]);
    assert!(err.contains("unknown palette style"));
    let err = stderr(&["palette", "bogus"]);
    assert!(err.contains("error:"));
}

#[test]
fn palette_swatch() {
    let out = stdout(&["palette", "#123456", "-n", "3", "--swatch"]);
    assert!(out.contains("\x1b[48;2;"));
}

#[test]
fn random_text() {
    let out = stdout(&["random", "3", "--seed", "42"]);
    assert_eq!(out.lines().count(), 3);
    assert!(out.contains("rgb("));
}

#[test]
fn random_deterministic() {
    let a = stdout(&["random", "5", "--seed", "7"]);
    let b = stdout(&["random", "5", "--seed", "7"]);
    assert_eq!(a, b);
    let c = stdout(&["random", "5", "--seed", "8"]);
    assert_ne!(a, c);
}

#[test]
fn random_json_and_default_count() {
    let out = stdout(&["random", "2", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v.as_array().unwrap().len(), 2);
    let out = stdout(&["random"]);
    assert_eq!(out.lines().count(), 1);
}

#[test]
fn figma_hex_exact() {
    let out = stdout(&["figma", "hex", "#735817"]);
    assert!(out.contains("Exact match"));
    assert!(out.contains("Amber Forest Twilight"));
}

#[test]
fn figma_hex_close() {
    let out = stdout(&["figma", "hex", "#123456"]);
    assert!(out.contains("Closest match"));
}

#[test]
fn figma_hex_invalid() {
    let err = stderr(&["figma", "hex", "bogus"]);
    assert!(err.contains("invalid hex"));
}

#[test]
fn figma_hex_json() {
    let out = stdout(&["figma", "hex", "#735817", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["exact_match"], true);
    assert!(v["palettes"].is_array());
}

#[test]
fn figma_list() {
    let out = stdout(&["figma", "list"]);
    assert!(out.lines().count() > 100);
    assert!(out.contains("Amber Forest Twilight"));
}

#[test]
fn figma_list_json() {
    let out = stdout(&["figma", "list", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v.as_array().unwrap().len() > 100);
}

#[test]
fn figma_name() {
    let out = stdout(&["figma", "name", "amber forest twilight"]);
    assert!(out.contains("Palette: Amber Forest Twilight"));
    assert!(out.contains("#735817"));
}

#[test]
fn figma_name_json_and_missing() {
    let out = stdout(&["figma", "name", "Amber Forest Twilight", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["palette"], "Amber Forest Twilight");
    assert!(!v["colors"].as_array().unwrap().is_empty());

    let err = stderr(&["figma", "name", "no such palette"]);
    assert!(err.contains("palette 'no such palette' not found"));
}

#[test]
fn figma_name_colour_lookup_and_suggestions() {
    // A colour name (not a palette) resolves to its hex.
    let out = stdout(&["figma", "name", "Amber Forest Twilight 2"]);
    assert!(out.contains("#FBAB04"));

    // A partial palette name prints suggestions instead of failing.
    let out = stdout(&["figma", "name", "amber"]);
    assert!(out.contains("Did you mean?"));
    assert!(out.contains("Amber Forest Twilight"));
}

#[test]
fn figma_palettes() {
    let out = stdout(&["figma", "palettes"]);
    assert!(out.contains("Palette: Amber Forest Twilight"));
    assert!(out.contains("…") || out.lines().count() > 100);
}

#[test]
fn figma_palettes_json() {
    let out = stdout(&["figma", "palettes", "-j"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v.as_array().unwrap().len() > 100);
}

#[test]
fn missing_subcommand_fails() {
    let out = colors(&[]);
    assert!(!out.status.success());
}
