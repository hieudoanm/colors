//! Tonal palette generation and deterministic random colours.

use crate::color::{Color, Hsl, Rgb};

/// Palette construction style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteStyle {
    /// Same hue/saturation, lightness ramped dark → light.
    Mono,
    /// Hue drifts ±30° across the ramp (analogous colours).
    Analogous,
    /// Three triadic hues cycled through the ramp.
    Triadic,
    /// Base and complementary hues alternate through the ramp.
    Complementary,
}

impl PaletteStyle {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "mono" | "monochrome" | "shades" | "tints" => Ok(Self::Mono),
            "analogous" | "analog" => Ok(Self::Analogous),
            "triadic" => Ok(Self::Triadic),
            "complementary" | "complement" => Ok(Self::Complementary),
            other => Err(format!(
                "unknown palette style '{other}' (mono, analogous, triadic, complementary)"
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mono => "mono",
            Self::Analogous => "analogous",
            Self::Triadic => "triadic",
            Self::Complementary => "complementary",
        }
    }
}

/// Generate `steps` colours around `base`. Lightness is spread evenly from
/// ~12% to ~88%; the style controls hue rotation per step.
pub fn palette(base: &Color, style: PaletteStyle, steps: usize) -> Vec<Color> {
    let steps = steps.max(2);
    let hsl = base.to_hsl();
    (0..steps)
        .map(|i| {
            let t = i as f64 / (steps - 1) as f64;
            let l = 12.0 + t * 76.0;
            let h = match style {
                PaletteStyle::Mono => hsl.h,
                PaletteStyle::Analogous => hsl.h + (t - 0.5) * 60.0,
                PaletteStyle::Triadic => {
                    let third = (i % 3) as f64;
                    hsl.h + third * 120.0 + (t - 0.5) * 12.0
                }
                PaletteStyle::Complementary => {
                    (if i % 2 == 0 { hsl.h } else { hsl.h + 180.0 }) + (t - 0.5) * 8.0
                }
            };
            Color::from_rgb(
                Hsl {
                    h: h.rem_euclid(360.0),
                    s: hsl.s.clamp(5.0, 100.0),
                    l: l.clamp(0.0, 100.0),
                }
                .to_rgb(),
            )
        })
        .collect()
}

/// SplitMix64 — small deterministic PRNG so `--seed` output is stable
/// across platforms without pulling in a rand dependency.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform f64 in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `count` random colours. `seed` makes the sequence reproducible;
/// `None` seeds from the current time.
pub fn random_colors(count: usize, seed: Option<u64>) -> Vec<Color> {
    let seed = seed.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xC0FFEE)
    });
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|_| {
            let r = (rng.next_f64() * 256.0) as i32;
            let g = (rng.next_f64() * 256.0) as i32;
            let b = (rng.next_f64() * 256.0) as i32;
            Color::from_rgb(Rgb {
                r: r.clamp(0, 255),
                g: g.clamp(0, 255),
                b: b.clamp(0, 255),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::parse;

    #[test]
    fn palette_deterministic() {
        let base = parse("#6366f1").unwrap();
        let a = palette(&base, PaletteStyle::Mono, 7);
        let b = palette(&base, PaletteStyle::Mono, 7);
        assert_eq!(a, b);
        assert_eq!(a.len(), 7);
    }

    #[test]
    fn palette_lightness_spread() {
        let base = parse("#808080").unwrap();
        let p = palette(&base, PaletteStyle::Mono, 5);
        let ls: Vec<f64> = p.iter().map(|c| c.to_hsl().l).collect();
        assert!(
            ls.windows(2).all(|w| w[0] < w[1]),
            "lightness must increase"
        );
    }

    #[test]
    fn random_seeded() {
        let a = random_colors(4, Some(42));
        let b = random_colors(4, Some(42));
        assert_eq!(a, b);
        let c = random_colors(4, Some(43));
        assert_ne!(a, c);
    }
}
