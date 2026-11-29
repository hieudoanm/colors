//! `colors-wasm` — WebAssembly bindings for the `color` core crate.
//!
//! Build with `wasm-pack build crates/colors-wasm --target web` (or
//! `cargo build --target wasm32-unknown-unknown`). Exposes colour parsing,
//! conversion, palettes, random colours and Figma lookups to JS.

use wasm_bindgen::prelude::*;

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
        "luminance": c.luminance(),
    })
}

fn to_js(v: serde_json::Value) -> JsValue {
    serde_wasm_bindgen::to_value(&v).unwrap_or(JsValue::NULL)
}

/// Parse any supported notation and return every colour space as a JS
/// object, or `null` on parse failure.
#[wasm_bindgen]
pub fn convert(input: &str) -> JsValue {
    match color::parse(input) {
        Ok(c) => to_js(conversions(&c, input)),
        Err(_) => JsValue::NULL,
    }
}

/// Generate a tonal palette. `style`: mono | analogous | triadic |
/// complementary. Returns an array of `{hex, rgb}` objects.
#[wasm_bindgen]
pub fn palette(input: &str, style: &str, steps: usize) -> JsValue {
    let Ok(base) = color::parse(input) else {
        return JsValue::NULL;
    };
    let Ok(style) = color::PaletteStyle::parse(style) else {
        return JsValue::NULL;
    };
    let colors = color::palette(&base, style, steps);
    let out: Vec<serde_json::Value> = colors
        .iter()
        .map(|c| {
            serde_json::json!({
                "hex": c.to_hex(),
                "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
            })
        })
        .collect();
    to_js(serde_json::Value::Array(out))
}

/// `count` random colours as `{hex, rgb}` objects. `seed` makes the
/// sequence reproducible; pass -1 for a time-based seed.
#[wasm_bindgen]
pub fn random(count: usize, seed: i64) -> JsValue {
    let colors = color::random_colors(count, (seed >= 0).then_some(seed as u64));
    let out: Vec<serde_json::Value> = colors
        .iter()
        .map(|c| {
            serde_json::json!({
                "hex": c.to_hex(),
                "rgb": { "r": c.rgb.r, "g": c.rgb.g, "b": c.rgb.b },
            })
        })
        .collect();
    to_js(serde_json::Value::Array(out))
}

/// Closest Figma colour to a hex code: `{name, hex, distance,
/// exact_match, palettes}` or `null`.
#[wasm_bindgen]
pub fn figma_closest(hex: &str) -> JsValue {
    match color::figma::closest(hex) {
        Some(c) => to_js(serde_json::json!({
            "name": c.name,
            "hex": c.hex,
            "distance": c.distance,
            "exact_match": c.exact_match,
            "palettes": c.palettes,
        })),
        None => JsValue::NULL,
    }
}

/// Figma palette by name → `{palette, colors:[{name, hex}]}` or `null`.
#[wasm_bindgen]
pub fn figma_palette(name: &str) -> JsValue {
    match color::figma::palette(name) {
        Some((pn, colors)) => to_js(serde_json::json!({
            "palette": pn,
            "colors": colors.iter().map(|c| serde_json::json!({
                "name": c.name, "hex": c.hex,
            })).collect::<Vec<_>>(),
        })),
        None => JsValue::NULL,
    }
}

/// All Figma palette names as a JS array of strings.
#[wasm_bindgen]
pub fn figma_palette_names() -> JsValue {
    to_js(serde_json::Value::Array(
        color::figma::palette_names()
            .iter()
            .map(|n| serde_json::Value::String(n.to_string()))
            .collect(),
    ))
}
