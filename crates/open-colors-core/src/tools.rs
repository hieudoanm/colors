//! Colour tool operations ported from the lingo colors app: schemes,
//! mixing, tint/shade/tone, opacity compositing, temperature, Kelvin
//! conversion, colour-blindness simulation, contrast ratios and CSS
//! gradient strings.

use crate::color::{parse, Color, Hsl, Rgb};
use crate::palette::Rng;

fn clamp255(v: f64) -> i32 {
    v.round().clamp(0.0, 255.0) as i32
}

fn mix_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    Rgb {
        r: clamp255(a.r as f64 + (b.r as f64 - a.r as f64) * t),
        g: clamp255(a.g as f64 + (b.g as f64 - a.g as f64) * t),
        b: clamp255(a.b as f64 + (b.b as f64 - a.b as f64) * t),
    }
}

fn hsl_shift(base: &Color, dh: f64, dl: f64) -> Color {
    let hsl = base.to_hsl();
    Color::from_rgb(
        Hsl {
            h: (hsl.h + dh).rem_euclid(360.0),
            s: hsl.s,
            l: (hsl.l + dl).clamp(0.0, 100.0),
        }
        .to_rgb(),
    )
}

fn white() -> Color {
    Color::from_rgb(Rgb {
        r: 255,
        g: 255,
        b: 255,
    })
}

fn black() -> Color {
    Color::from_rgb(Rgb { r: 0, g: 0, b: 0 })
}

fn gray() -> Color {
    Color::from_rgb(Rgb {
        r: 128,
        g: 128,
        b: 128,
    })
}

/// Named colour schemes derived from a base colour, matching the lingo
/// `colorSchemes` output.
#[derive(Debug, Clone)]
pub struct ColorSchemes {
    pub complement: Color,
    pub analogous: [Color; 3],
    pub triadic: [Color; 3],
    pub monochromatic: [Color; 5],
}

/// Build complement/analogous/triadic/monochromatic schemes around `base`.
pub fn schemes(base: &Color) -> ColorSchemes {
    ColorSchemes {
        complement: hsl_shift(base, 180.0, 0.0),
        analogous: [
            hsl_shift(base, -30.0, 0.0),
            *base,
            hsl_shift(base, 30.0, 0.0),
        ],
        triadic: [
            *base,
            hsl_shift(base, 120.0, 0.0),
            hsl_shift(base, 240.0, 0.0),
        ],
        monochromatic: [
            hsl_shift(base, 0.0, -30.0),
            hsl_shift(base, 0.0, -15.0),
            *base,
            hsl_shift(base, 0.0, 15.0),
            hsl_shift(base, 0.0, 30.0),
        ],
    }
}

/// Weighted mix of two colours; `weight` is the share of `b` (0–1).
pub fn mix(a: &Color, b: &Color, weight: f64) -> Color {
    Color::from_rgb(mix_rgb(a.rgb, b.rgb, weight))
}

/// `count` evenly spaced shades↔tints around `base` (mixes toward black
/// and white), matching lingo `shadesAndTints`.
pub fn shades_tints(base: &Color, count: usize) -> Vec<Color> {
    let count = count.max(1);
    let mid = (count.saturating_sub(1)) as f64 / 2.0;
    (0..count)
        .map(|i| {
            let delta = (i as f64 - mid) / mid.max(1.0);
            if delta < 0.0 {
                mix(base, &black(), -delta)
            } else if delta > 0.0 {
                mix(base, &white(), delta)
            } else {
                *base
            }
        })
        .collect()
}

/// Mix `base` toward white (`tint`), black (`shade`) or mid-gray
/// (`tone`) by `weight` (0–1).
pub fn tint(base: &Color, weight: f64) -> Color {
    mix(base, &white(), weight)
}

/// See [`tint`].
pub fn shade(base: &Color, weight: f64) -> Color {
    mix(base, &black(), weight)
}

/// See [`tint`].
pub fn tone(base: &Color, weight: f64) -> Color {
    mix(base, &gray(), weight)
}

/// Alpha-composite `fg` over `bg` (both opaque sRGB), `alpha` 0–1.
pub fn composite(fg: &Color, bg: &Color, alpha: f64) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    Color::from_rgb(Rgb {
        r: clamp255(fg.rgb.r as f64 * a + bg.rgb.r as f64 * (1.0 - a)),
        g: clamp255(fg.rgb.g as f64 * a + bg.rgb.g as f64 * (1.0 - a)),
        b: clamp255(fg.rgb.b as f64 * a + bg.rgb.b as f64 * (1.0 - a)),
    })
}

/// Warm/cool/neutral classification by HSL hue and saturation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Temperature {
    Warm,
    Cool,
    Neutral,
}

impl Temperature {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Warm => "warm",
            Self::Cool => "cool",
            Self::Neutral => "neutral",
        }
    }
}

/// Classify a colour as warm, cool or neutral (lingo `colorTemperature`).
pub fn color_temperature(c: &Color) -> Temperature {
    let hsl = c.to_hsl();
    if hsl.s < 15.0 {
        return Temperature::Neutral;
    }
    if hsl.h <= 60.0 || hsl.h >= 330.0 {
        Temperature::Warm
    } else {
        Temperature::Cool
    }
}

/// Tanner Helland's Kelvin-to-RGB approximation, `kelvin` clamped to
/// 1000–10000.
pub fn kelvin_to_color(kelvin: f64) -> Color {
    let k = kelvin.clamp(1000.0, 10000.0) / 100.0;
    let red = if k <= 66.0 {
        255.0
    } else {
        329.698727446 * (k - 60.0).powf(-0.1332047592)
    };
    let green = if k <= 66.0 {
        99.4708025861 * k.ln() - 161.1195681661
    } else {
        288.1221695283 * (k - 60.0).powf(-0.0755148492)
    };
    let blue = if k >= 66.0 {
        255.0
    } else if k <= 19.0 {
        0.0
    } else {
        138.5177312231 * (k - 10.0).ln() - 305.0447927307
    };
    Color::from_rgb(Rgb {
        r: clamp255(red),
        g: clamp255(green),
        b: clamp255(blue),
    })
}

/// Colour-blindness simulation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlindnessType {
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl BlindnessType {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "protanopia" | "protan" | "red-blind" | "redblind" => Ok(Self::Protanopia),
            "deuteranopia" | "deuteran" | "green-blind" | "greenblind" => Ok(Self::Deuteranopia),
            "tritanopia" | "tritan" | "blue-blind" | "blueblind" => Ok(Self::Tritanopia),
            other => Err(format!(
                "unknown blindness type '{other}' (protanopia, deuteranopia, tritanopia)"
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Protanopia => "protanopia",
            Self::Deuteranopia => "deuteranopia",
            Self::Tritanopia => "tritanopia",
        }
    }
}

fn blindness_matrix(t: BlindnessType) -> [[f64; 3]; 3] {
    match t {
        BlindnessType::Protanopia => [
            [0.56667, 0.43333, 0.0],
            [0.55833, 0.44167, 0.0],
            [0.0, 0.24167, 0.75833],
        ],
        BlindnessType::Deuteranopia => [[0.625, 0.375, 0.0], [0.7, 0.3, 0.0], [0.0, 0.3, 0.7]],
        BlindnessType::Tritanopia => [
            [0.95, 0.05, 0.0],
            [0.0, 0.43333, 0.56667],
            [0.0, 0.475, 0.525],
        ],
    }
}

/// Simulate how `c` appears to a colour-blind viewer (Machado-style
/// matrices used by the lingo app).
pub fn blindness(c: &Color, t: BlindnessType) -> Color {
    let m = blindness_matrix(t);
    let px = [c.rgb.r as f64, c.rgb.g as f64, c.rgb.b as f64];
    let out: Vec<i32> = m
        .iter()
        .map(|row| clamp255(row[0] * px[0] + row[1] * px[1] + row[2] * px[2]))
        .collect();
    Color::from_rgb(Rgb {
        r: out[0],
        g: out[1],
        b: out[2],
    })
}

/// WCAG contrast ratio between two colours parsed from any notation.
/// Returns 0.0 when either input fails to parse.
pub fn contrast_ratio(first: &str, second: &str) -> f64 {
    match (parse(first), parse(second)) {
        (Ok(a), Ok(b)) => a.contrast(&b),
        _ => 0.0,
    }
}

/// One random colour with a random hue and mid saturation/lightness
/// (lingo `randomColor`).
pub fn random_color(rng: &mut Rng) -> Color {
    Color::from_rgb(
        Hsl {
            h: rng.next_f64() * 360.0,
            s: 50.0 + rng.next_f64() * 40.0,
            l: 35.0 + rng.next_f64() * 40.0,
        }
        .to_rgb(),
    )
}

/// `count` hue-coherent random colours: two base hues alternating with a
/// per-step hue/saturation/lightness drift (lingo `randomPalette`).
pub fn random_palette(count: usize, rng: &mut Rng) -> Vec<Color> {
    let hue = rng.next_f64() * 360.0;
    let secondary = (hue + 40.0 + rng.next_f64() * 80.0).rem_euclid(360.0);
    (0..count)
        .map(|i| {
            let base_hue = if i % 2 == 0 { hue } else { secondary };
            Color::from_rgb(
                Hsl {
                    h: (base_hue + i as f64 * 12.0).rem_euclid(360.0),
                    s: 45.0 + rng.next_f64() * 30.0,
                    l: 35.0 + rng.next_f64() * 35.0,
                }
                .to_rgb(),
            )
        })
        .collect()
}

/// CSS gradient string from hex colours, e.g.
/// `linear-gradient(135deg, #fff, #000)` or
/// `radial-gradient(circle at center, …)`.
pub fn gradient_css(colors: &[String], angle: f64, radial: bool) -> String {
    let joined = colors.join(", ");
    if radial {
        format!("radial-gradient(circle at center, {joined})")
    } else {
        format!("linear-gradient({angle}deg, {joined})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(hex: &str) -> Color {
        parse(hex).unwrap()
    }

    #[test]
    fn mix_known() {
        assert_eq!(mix(&c("#000000"), &c("#ffffff"), 0.5).to_hex(), "#808080");
        assert_eq!(mix(&c("#ff0000"), &c("#0000ff"), 0.0).to_hex(), "#FF0000");
        assert_eq!(mix(&c("#ff0000"), &c("#0000ff"), 1.0).to_hex(), "#0000FF");
    }

    #[test]
    fn tint_shade_tone() {
        assert_eq!(tint(&c("#808080"), 0.5).to_hex(), "#C0C0C0");
        assert_eq!(shade(&c("#808080"), 0.5).to_hex(), "#404040");
        assert_eq!(tone(&c("#ff0000"), 0.5).to_hex(), "#C04040");
    }

    #[test]
    fn shades_tints_count_and_ends() {
        let p = shades_tints(&c("#808080"), 9);
        assert_eq!(p.len(), 9);
        assert_eq!(p[0].to_hex(), "#000000");
        assert_eq!(p[8].to_hex(), "#FFFFFF");
        assert_eq!(p[4].to_hex(), "#808080");
        assert_eq!(shades_tints(&c("#808080"), 1).len(), 1);
    }

    #[test]
    fn composite_known() {
        // 50% white over black = #808080
        assert_eq!(
            composite(&c("#ffffff"), &c("#000000"), 0.5).to_hex(),
            "#808080"
        );
        assert_eq!(composite(&c("#fff"), &c("#000"), 0.0).to_hex(), "#000000");
        assert_eq!(composite(&c("#fff"), &c("#000"), 1.0).to_hex(), "#FFFFFF");
    }

    #[test]
    fn schemes_shape() {
        let s = schemes(&c("#ff0000"));
        assert_eq!(s.complement.to_hex(), "#00FFFF");
        assert_eq!(s.analogous.len(), 3);
        assert_eq!(s.triadic.len(), 3);
        assert_eq!(s.monochromatic.len(), 5);
        assert_eq!(s.monochromatic[2].to_hex(), "#FF0000");
    }

    #[test]
    fn temperature_classification() {
        assert_eq!(color_temperature(&c("#ff0000")), Temperature::Warm);
        assert_eq!(color_temperature(&c("#0000ff")), Temperature::Cool);
        assert_eq!(color_temperature(&c("#808080")), Temperature::Neutral);
    }

    #[test]
    fn kelvin_known() {
        // 6500K ≈ daylight white
        let day = kelvin_to_color(6500.0);
        assert!(day.rgb.is_valid());
        assert_eq!(
            kelvin_to_color(1000.0).to_hex(),
            kelvin_to_color(500.0).to_hex()
        );
    }

    #[test]
    fn blindness_types() {
        let red = c("#ff0000");
        let p = blindness(&red, BlindnessType::Protanopia);
        assert!(p.rgb.is_valid());
        assert_ne!(p.to_hex(), red.to_hex());
        assert_eq!(
            blindness(&red, BlindnessType::Protanopia).to_hex(),
            p.to_hex()
        );
        assert!(BlindnessType::parse("protanopia").is_ok());
        assert!(BlindnessType::parse("bogus").is_err());
        assert_eq!(BlindnessType::Deuteranopia.as_str(), "deuteranopia");
    }

    #[test]
    fn contrast_ratio_values() {
        assert!((contrast_ratio("#fff", "#000") - 21.0).abs() < 0.01);
        assert_eq!(contrast_ratio("#fff", "bogus"), 0.0);
    }

    #[test]
    fn random_deterministic() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(1);
        assert_eq!(random_color(&mut a).to_hex(), random_color(&mut b).to_hex());
        let mut c = Rng::new(2);
        assert_ne!(random_color(&mut a).to_hex(), random_color(&mut c).to_hex());
    }

    #[test]
    fn random_palette_shape() {
        let mut rng = Rng::new(42);
        let p = random_palette(6, &mut rng);
        assert_eq!(p.len(), 6);
        assert!(p.iter().all(|c| c.rgb.is_valid()));
    }

    #[test]
    fn gradient_css_strings() {
        let colors = vec!["#fff".to_string(), "#000".to_string()];
        assert_eq!(
            gradient_css(&colors, 135.0, false),
            "linear-gradient(135deg, #fff, #000)"
        );
        assert_eq!(
            gradient_css(&colors, 90.0, true),
            "radial-gradient(circle at center, #fff, #000)"
        );
    }
}
