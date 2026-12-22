//! `open-colors-wasm` — WebAssembly bindings for the `color` core crate.
//!
//! Build with `wasm-pack build crates/open-colors-wasm --target web` (or
//! `cargo build --target wasm32-unknown-unknown`). Exposes colour parsing,
//! conversion, palettes, random colours and Figma lookups to JS.

#[cfg(target_arch = "wasm32")]
use std::sync::atomic::{AtomicU64, Ordering};
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
static SEED_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Time-based seed for unseeded random colours. `SystemTime::now()` panics
/// on `wasm32-unknown-unknown`, so wasm builds read `Date.now()` via js-sys
/// and mix in a counter for sub-millisecond entropy.
fn entropy_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        let now = js_sys::Date::now() as u64;
        now.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(SEED_COUNTER.fetch_add(1, Ordering::Relaxed))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xC0FFEE)
    }
}

fn conversions(c: &color::Color, input: &str) -> serde_json::Value {
    let (h, s, l) = c.rgb.to_hsl();
    let (hh, cc, ll) = c.to_hcl();
    let (ol, oc, oh) = c.to_oklch();
    let (cy, m, y, k) = c.to_cmyk();
    serde_json::json!({
        "input": input,
        "hex": c.to_hex(),
        "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
        "hsl": { "h": h, "s": s, "l": l },
        "hcl": { "h": hh, "c": cc, "l": ll },
        "oklch": { "l": ol, "c": oc, "h": oh },
        "cmyk": { "c": cy, "m": m, "y": y, "k": k },
        "hsv": { "h": c.rgb.to_hsv().0, "s": c.rgb.to_hsv().1, "v": c.rgb.to_hsv().2 },
        "luminance": c.luminance(),
    })
}

fn swatch_json(c: &color::Color) -> serde_json::Value {
    serde_json::json!({
        "hex": c.to_hex(),
        "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
    })
}

fn to_js(v: serde_json::Value) -> JsValue {
    match serde_json::to_string(&v) {
        Ok(s) => JsValue::from_str(&s),
        Err(_) => JsValue::NULL,
    }
}

fn or_null(v: Option<serde_json::Value>) -> JsValue {
    v.map(to_js).unwrap_or(JsValue::NULL)
}

fn convert_value(input: &str) -> Option<serde_json::Value> {
    color::parse(input).ok().map(|c| conversions(&c, input))
}

fn palette_value(input: &str, style: &str, steps: usize) -> Option<serde_json::Value> {
    let base = color::parse(input).ok()?;
    let style = color::PaletteStyle::parse(style).ok()?;
    let colors: Vec<serde_json::Value> = color::palette(&base, style, steps)
        .iter()
        .map(swatch_json)
        .collect();
    Some(serde_json::Value::Array(colors))
}

fn random_value(count: usize, seed: i64) -> serde_json::Value {
    let seed = if seed >= 0 {
        seed as u64
    } else {
        entropy_seed()
    };
    let colors: Vec<serde_json::Value> = color::random_colors(count, Some(seed))
        .iter()
        .map(swatch_json)
        .collect();
    serde_json::Value::Array(colors)
}

fn figma_closest_value(hex: &str) -> Option<serde_json::Value> {
    color::figma::closest(hex).map(|c| {
        serde_json::json!({
            "name": c.name,
            "hex": c.hex,
            "distance": c.distance,
            "exact_match": c.exact_match,
            "palettes": c.palettes,
        })
    })
}

fn figma_palette_value(name: &str) -> Option<serde_json::Value> {
    color::figma::palette(name).map(|(pn, colors)| {
        serde_json::json!({
            "palette": pn,
            "colors": colors.iter().map(|c| serde_json::json!({
                "name": c.name, "hex": c.hex,
            })).collect::<Vec<_>>(),
        })
    })
}

fn figma_palette_names_value() -> serde_json::Value {
    serde_json::Value::Array(
        color::figma::palette_names()
            .iter()
            .map(|n| serde_json::Value::String(n.to_string()))
            .collect(),
    )
}

fn parse_color(input: &str) -> Option<color::Color> {
    color::parse(input).ok()
}

fn schemes_value(input: &str) -> Option<serde_json::Value> {
    let base = parse_color(input)?;
    let s = color::schemes(&base);
    let arr =
        |cs: &[color::Color]| -> Vec<serde_json::Value> { cs.iter().map(swatch_json).collect() };
    Some(serde_json::json!({
        "complement": swatch_json(&s.complement),
        "analogous": arr(&s.analogous),
        "triadic": arr(&s.triadic),
        "monochromatic": arr(&s.monochromatic),
    }))
}

fn mix_value(a: &str, b: &str, weight: f64) -> Option<serde_json::Value> {
    let (a, b) = (parse_color(a)?, parse_color(b)?);
    Some(swatch_json(&color::mix(&a, &b, weight)))
}

fn shades_tints_value(input: &str, count: usize) -> Option<serde_json::Value> {
    let base = parse_color(input)?;
    let colors: Vec<serde_json::Value> = color::shades_tints(&base, count)
        .iter()
        .map(swatch_json)
        .collect();
    Some(serde_json::Value::Array(colors))
}

fn composite_value(fg: &str, bg: &str, alpha: f64) -> Option<serde_json::Value> {
    let (fg, bg) = (parse_color(fg)?, parse_color(bg)?);
    Some(swatch_json(&color::composite(&fg, &bg, alpha)))
}

fn tint_shade_value(input: &str, kind: &str, weight: f64) -> Option<serde_json::Value> {
    let base = parse_color(input)?;
    let result = match kind.to_ascii_lowercase().as_str() {
        "tint" => color::tint(&base, weight),
        "shade" => color::shade(&base, weight),
        "tone" => color::tone(&base, weight),
        _ => return None,
    };
    Some(swatch_json(&result))
}

fn temperature_value(input: &str) -> Option<serde_json::Value> {
    parse_color(input)
        .map(|c| serde_json::Value::String(color::color_temperature(&c).as_str().to_string()))
}

fn kelvin_value(kelvin: f64) -> serde_json::Value {
    swatch_json(&color::kelvin_to_color(kelvin))
}

fn blindness_value(input: &str, t: &str) -> Option<serde_json::Value> {
    let c = parse_color(input)?;
    let t = color::BlindnessType::parse(t).ok()?;
    Some(swatch_json(&color::blindness(&c, t)))
}

fn random_color_value(seed: i64) -> serde_json::Value {
    let seed = if seed >= 0 {
        seed as u64
    } else {
        entropy_seed()
    };
    let mut rng = color::Rng::new(seed);
    swatch_json(&color::random_color(&mut rng))
}

fn random_palette_value(count: usize, seed: i64) -> serde_json::Value {
    let seed = if seed >= 0 {
        seed as u64
    } else {
        entropy_seed()
    };
    let mut rng = color::Rng::new(seed);
    let colors: Vec<serde_json::Value> = color::random_palette(count, &mut rng)
        .iter()
        .map(swatch_json)
        .collect();
    serde_json::Value::Array(colors)
}

fn gradient_value(colors_csv: &str, angle: f64, radial: bool) -> serde_json::Value {
    let colors: Vec<String> = colors_csv
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    serde_json::Value::String(color::gradient_css(&colors, angle, radial))
}

/// Parse any supported notation and return every colour space as a JS
/// object, or `null` on parse failure.
#[wasm_bindgen]
pub fn convert(input: &str) -> JsValue {
    or_null(convert_value(input))
}

/// Generate a tonal palette. `style`: mono | analogous | triadic |
/// complementary. Returns an array of `{hex, rgb}` objects.
#[wasm_bindgen]
pub fn palette(input: &str, style: &str, steps: usize) -> JsValue {
    or_null(palette_value(input, style, steps))
}

/// `count` random colours as `{hex, rgb}` objects. `seed` makes the
/// sequence reproducible; pass -1 for a time-based seed.
#[wasm_bindgen]
pub fn random(count: usize, seed: i64) -> JsValue {
    to_js(random_value(count, seed))
}

/// Closest Figma colour to a hex code: `{name, hex, distance,
/// exact_match, palettes}` or `null`.
#[wasm_bindgen]
pub fn figma_closest(hex: &str) -> JsValue {
    or_null(figma_closest_value(hex))
}

/// Figma palette by name → `{palette, colors:[{name, hex}]}` or `null`.
#[wasm_bindgen]
pub fn figma_palette(name: &str) -> JsValue {
    or_null(figma_palette_value(name))
}

/// All Figma palette names as a JS array of strings.
#[wasm_bindgen]
pub fn figma_palette_names() -> JsValue {
    to_js(figma_palette_names_value())
}

/// Named schemes around a colour: `{complement, analogous[], triadic[],
/// monochromatic[]}` of `{hex, rgb}` objects, or `null`.
#[wasm_bindgen]
pub fn schemes(input: &str) -> JsValue {
    or_null(schemes_value(input))
}

/// Weighted mix of two colours → `{hex, rgb}` or `null`.
#[wasm_bindgen]
pub fn mix(a: &str, b: &str, weight: f64) -> JsValue {
    or_null(mix_value(a, b, weight))
}

/// Evenly spaced shades↔tints → array of `{hex, rgb}` or `null`.
#[wasm_bindgen]
pub fn shades_tints(input: &str, count: usize) -> JsValue {
    or_null(shades_tints_value(input, count))
}

/// Alpha-composite `fg` over `bg` → `{hex, rgb}` or `null`.
#[wasm_bindgen]
pub fn composite(fg: &str, bg: &str, alpha: f64) -> JsValue {
    or_null(composite_value(fg, bg, alpha))
}

/// Shift toward white/black/mid-gray. `kind`: tint | shade | tone →
/// `{hex, rgb}` or `null`.
#[wasm_bindgen]
pub fn tint_shade(input: &str, kind: &str, weight: f64) -> JsValue {
    or_null(tint_shade_value(input, kind, weight))
}

/// Warm/cool/neutral classification → `"warm" | "cool" | "neutral"` or `null`.
#[wasm_bindgen]
pub fn temperature(input: &str) -> JsValue {
    or_null(temperature_value(input))
}

/// Tanner Helland Kelvin → RGB → `{hex, rgb}`.
#[wasm_bindgen]
pub fn kelvin(kelvin: f64) -> JsValue {
    to_js(kelvin_value(kelvin))
}

/// Simulate colour blindness. `t`: protanopia | deuteranopia | tritanopia
/// → `{hex, rgb}` or `null`.
#[wasm_bindgen]
pub fn blindness(input: &str, t: &str) -> JsValue {
    or_null(blindness_value(input, t))
}

/// WCAG contrast ratio between two colour notations → number (0 on parse failure).
#[wasm_bindgen]
pub fn contrast(a: &str, b: &str) -> JsValue {
    JsValue::from_f64(color::contrast_ratio(a, b))
}

/// One random colour → `{hex, rgb}`. `seed` -1 = time-based.
#[wasm_bindgen]
pub fn random_color(seed: i64) -> JsValue {
    to_js(random_color_value(seed))
}

/// Hue-coherent random palette → array of `{hex, rgb}`. `seed` -1 = time-based.
#[wasm_bindgen]
pub fn random_palette(count: usize, seed: i64) -> JsValue {
    to_js(random_palette_value(count, seed))
}

/// CSS gradient string. `colors_csv`: comma-separated hexes; `angle` in
/// degrees (ignored for radial); `radial` selects radial-gradient.
#[wasm_bindgen]
pub fn gradient(colors_csv: &str, angle: f64, radial: bool) -> JsValue {
    to_js(gradient_value(colors_csv, angle, radial))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_value_ok() {
        let v = convert_value("#ff0000").unwrap();
        assert_eq!(v["hex"], "#FF0000");
        assert_eq!(v["rgb"]["r"], 255);
        assert!(v["hsl"]["h"].is_number());
        assert!(v["hcl"]["c"].is_number());
        assert!(v["oklch"]["l"].is_number());
        assert!(v["cmyk"]["k"].is_number());
        assert!(v["luminance"].is_number());
        assert_eq!(v["input"], "#ff0000");
    }

    #[test]
    fn test_convert_value_bad_input() {
        assert!(convert_value("bogus").is_none());
        assert!(convert_value("").is_none());
    }

    #[test]
    fn test_palette_value_ok() {
        let v = palette_value("#6366f1", "analogous", 5).unwrap();
        let arr = v.as_array().unwrap();
        assert_eq!(arr.len(), 5);
        assert!(arr.iter().all(|c| c["hex"].is_string()));
        assert!(arr.iter().all(|c| c["rgb"]["r"].is_number()));
    }

    #[test]
    fn test_palette_value_bad_input_or_style() {
        assert!(palette_value("bogus", "mono", 5).is_none());
        assert!(palette_value("#fff", "neon", 5).is_none());
    }

    #[test]
    fn test_random_value_seeded() {
        let a = random_value(4, 42);
        let b = random_value(4, 42);
        assert_eq!(a, b);
        let arr = a.as_array().unwrap();
        assert_eq!(arr.len(), 4);
        assert!(arr.iter().all(|c| c["hex"].is_string()));
        let unseeded = random_value(2, -1);
        assert_eq!(unseeded.as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_figma_closest_lookup() {
        let v = figma_closest_value("#735817").unwrap();
        assert_eq!(v["name"], "Amber Forest Twilight");
        assert_eq!(v["exact_match"], true);
        assert!(v["palettes"].is_array());
        assert!(figma_closest_value("bogus").is_none());
    }

    #[test]
    fn test_figma_palette_lookup() {
        let v = figma_palette_value("amber forest twilight").unwrap();
        assert_eq!(v["palette"], "Amber Forest Twilight");
        assert!(!v["colors"].as_array().unwrap().is_empty());
        assert!(figma_palette_value("no such palette").is_none());
    }

    #[test]
    fn test_figma_names_lookup() {
        let v = figma_palette_names_value();
        let arr = v.as_array().unwrap();
        assert!(arr.len() > 100);
        assert!(arr.iter().all(|n| n.is_string()));
    }

    #[test]
    fn test_schemes_value() {
        let v = schemes_value("#ff0000").unwrap();
        assert_eq!(v["complement"]["hex"], "#00FFFF");
        assert_eq!(v["analogous"].as_array().unwrap().len(), 3);
        assert_eq!(v["triadic"].as_array().unwrap().len(), 3);
        assert_eq!(v["monochromatic"].as_array().unwrap().len(), 5);
        assert!(schemes_value("bogus").is_none());
    }

    #[test]
    fn test_mix_and_composite() {
        assert_eq!(
            mix_value("#000000", "#ffffff", 0.5).unwrap()["hex"],
            "#808080"
        );
        assert_eq!(
            composite_value("#ffffff", "#000000", 0.5).unwrap()["hex"],
            "#808080"
        );
        assert!(mix_value("bogus", "#fff", 0.5).is_none());
    }

    #[test]
    fn test_shades_tints_value() {
        let v = shades_tints_value("#808080", 5).unwrap();
        let arr = v.as_array().unwrap();
        assert_eq!(arr.len(), 5);
        assert_eq!(arr[0]["hex"], "#000000");
        assert_eq!(arr[4]["hex"], "#FFFFFF");
        assert!(shades_tints_value("bogus", 5).is_none());
    }

    #[test]
    fn test_tint_shade_value() {
        assert_eq!(
            tint_shade_value("#808080", "tint", 0.5).unwrap()["hex"],
            "#C0C0C0"
        );
        assert_eq!(
            tint_shade_value("#808080", "shade", 0.5).unwrap()["hex"],
            "#404040"
        );
        assert!(tint_shade_value("#808080", "neon", 0.5).is_none());
        assert!(tint_shade_value("bogus", "tint", 0.5).is_none());
    }

    #[test]
    fn test_temperature_kelvin_blindness() {
        assert_eq!(
            temperature_value("#ff0000").unwrap(),
            serde_json::Value::String("warm".to_string())
        );
        assert!(temperature_value("bogus").is_none());
        assert_eq!(kelvin_value(6500.0)["hex"].as_str().unwrap().len(), 7);
        let b = blindness_value("#ff0000", "protanopia").unwrap();
        assert_ne!(b["hex"], "#FF0000");
        assert!(blindness_value("#ff0000", "bogus").is_none());
    }

    #[test]
    fn test_random_tool_values() {
        let a = random_color_value(7);
        assert_eq!(a, random_color_value(7));
        assert!(a["hex"].is_string());
        let p = random_palette_value(4, 7);
        assert_eq!(p.as_array().unwrap().len(), 4);
        assert_eq!(p, random_palette_value(4, 7));
    }

    #[test]
    fn test_contrast_and_gradient() {
        let v = contrast_value_ratio("#fff", "#000");
        assert!((v - 21.0).abs() < 0.01);
        let g = gradient_value("#fff,#000", 135.0, false);
        assert_eq!(
            g,
            serde_json::Value::String("linear-gradient(135deg, #fff, #000)".to_string())
        );
    }

    fn contrast_value_ratio(a: &str, b: &str) -> f64 {
        color::contrast_ratio(a, b)
    }
}
