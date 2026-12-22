//! Colour conversions between HEX, RGB, HSL, HCL, OKLCH and CMYK.
//!
//! Math ported from the omni CLI `open-colors` module (itself a Go port); the
//! formulas are the standard sRGB↔CIELAB/OKLab transforms.

use std::fmt;

use crate::named;

pub const PI: f64 = std::f64::consts::PI;

fn linearize(u: f64) -> f64 {
    if u <= 0.04045 {
        u / 12.92
    } else {
        ((u + 0.055) / 1.055).powf(2.4)
    }
}

fn delinearize(u: f64) -> f64 {
    if u <= 0.0 {
        0.0
    } else if u >= 1.0 {
        1.0
    } else if u <= 0.0031308 {
        12.92 * u
    } else {
        1.055 * u.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_to_hsl(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let mut h = 0.0;
    let mut s = 0.0;
    let l = (max + min) / 2.0;
    if max != min {
        let d = max - min;
        s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        if max == r {
            h = (g - b) / d;
            if g < b {
                h += 6.0;
            }
        } else if max == g {
            h = (b - r) / d + 2.0;
        } else {
            h = (r - g) / d + 4.0;
        }
        h *= 60.0;
    }
    (h, s * 100.0, l * 100.0)
}

fn rgb255_to_oklab(r: i32, g: i32, b: i32) -> (f64, f64, f64) {
    let to_lin = |v: f64| {
        let v = v / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let r = to_lin(r as f64);
    let g = to_lin(g as f64);
    let b = to_lin(b as f64);
    let l_ = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m_ = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s_ = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let cl = l_.cbrt();
    let cm = m_.cbrt();
    let cs = s_.cbrt();
    let l = 0.2104542553 * cl + 0.7936177850 * cm - 0.0040720468 * cs;
    let a = 1.9779984951 * cl - 2.4285922050 * cm + 0.4505937099 * cs;
    let bb = 0.0259040371 * cl + 0.7827717662 * cm - 0.8086757660 * cs;
    (l, a, bb)
}

fn rgb255_to_oklch(r: i32, g: i32, b: i32) -> (f64, f64, f64) {
    let (l, a, bb) = rgb255_to_oklab(r, g, b);
    let c = (a * a + bb * bb).sqrt();
    let mut h = bb.atan2(a) * (180.0 / PI);
    if h < 0.0 {
        h += 360.0;
    }
    (l, c, h)
}

fn rgb255_to_hcl(r: i32, g: i32, b: i32) -> (f64, f64, f64) {
    let r = linearize(r as f64 / 255.0);
    let g = linearize(g as f64 / 255.0);
    let b = linearize(b as f64 / 255.0);
    let x = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b;
    let f = |t: f64| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let fx = f(x / 0.95047);
    let fy = f(y / 1.00000);
    let fz = f(z / 1.08883);
    let l = 116.0 * fy - 16.0;
    let a = 500.0 * (fx - fy);
    let bb = 200.0 * (fy - fz);
    let c = (a * a + bb * bb).sqrt();
    let mut h = bb.atan2(a) * (180.0 / PI);
    if h < 0.0 {
        h += 360.0;
    }
    (h, c, l)
}

fn rgb255_to_cmyk(r: i32, g: i32, b: i32) -> (f64, f64, f64, f64) {
    let r = r as f64 / 255.0;
    let g = g as f64 / 255.0;
    let b = b as f64 / 255.0;
    let k = 1.0 - r.max(g).max(b);
    if k == 1.0 {
        return (0.0, 0.0, 0.0, 1.0);
    }
    (
        (1.0 - r - k) / (1.0 - k),
        (1.0 - g - k) / (1.0 - k),
        (1.0 - b - k) / (1.0 - k),
        k,
    )
}

/// sRGB channel triple, 0–255.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: i32,
    pub g: i32,
    pub b: i32,
}

impl Rgb {
    pub fn new(r: i32, g: i32, b: i32) -> Result<Self, String> {
        let c = Self { r, g, b };
        if c.is_valid() {
            Ok(c)
        } else {
            Err("RGB values must be between 0 and 255".to_string())
        }
    }

    pub fn is_valid(&self) -> bool {
        (0..=255).contains(&self.r) && (0..=255).contains(&self.g) && (0..=255).contains(&self.b)
    }

    pub fn to_hex(&self) -> Result<String, String> {
        if !self.is_valid() {
            return Err("invalid RGB value".to_string());
        }
        Ok(format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b))
    }

    /// (h° 0–360, s% 0–100, l% 0–100)
    pub fn to_hsl(&self) -> (f64, f64, f64) {
        rgb_to_hsl(
            self.r as f64 / 255.0,
            self.g as f64 / 255.0,
            self.b as f64 / 255.0,
        )
    }

    /// (h° 0–360, s% 0–100, v% 0–100) — HSV
    pub fn to_hsv(&self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let v = max * 100.0;
        if d == 0.0 {
            return (0.0, 0.0, v);
        }
        let s = d / max * 100.0;
        let mut h = if max == r {
            60.0 * (((g - b) / d) % 6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        if h < 0.0 {
            h += 360.0;
        }
        (h, s, v)
    }

    /// CMYK components scaled to 0–100.
    pub fn to_cmyk(&self) -> (f64, f64, f64, f64) {
        let (c, m, y, k) = rgb255_to_cmyk(self.r, self.g, self.b);
        (c * 100.0, m * 100.0, y * 100.0, k * 100.0)
    }

    /// (h° 0–360, c 0–~100+, l 0–100) — CIELCH
    pub fn to_hcl(&self) -> (f64, f64, f64) {
        rgb255_to_hcl(self.r, self.g, self.b)
    }

    /// (L 0–1, C 0–~0.4, h° 0–360) — OKLCH
    pub fn to_oklch(&self) -> (f64, f64, f64) {
        rgb255_to_oklch(self.r, self.g, self.b)
    }

    /// (L 0–1, a, b) — OKLab
    pub fn to_oklab(&self) -> (f64, f64, f64) {
        rgb255_to_oklab(self.r, self.g, self.b)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.r, self.g, self.b)
    }
}

/// HSL colour: h in degrees, s/l in percent (0–100).
#[derive(Debug, Clone, Copy)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

impl Hsl {
    pub fn new(h: f64, s: f64, l: f64) -> Result<Self, String> {
        if !(0.0..=360.0).contains(&h) || !(0.0..=100.0).contains(&s) || !(0.0..=100.0).contains(&l)
        {
            return Err("HSL: h must be 0–360, s/l must be 0–100".to_string());
        }
        Ok(Self { h, s, l })
    }

    pub fn to_rgb(&self) -> Rgb {
        let h = self.h.rem_euclid(360.0);
        let s = self.s / 100.0;
        let l = self.l / 100.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;
        let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
        if h < 60.0 {
            r = c;
            g = x;
        } else if h < 120.0 {
            r = x;
            g = c;
        } else if h < 180.0 {
            g = c;
            b = x;
        } else if h < 240.0 {
            g = x;
            b = c;
        } else if h < 300.0 {
            r = x;
            b = c;
        } else {
            r = c;
            b = x;
        }
        let ch = |v: f64| -> i32 { (v * 255.0).round().clamp(0.0, 255.0) as i32 };
        Rgb {
            r: ch(r + m),
            g: ch(g + m),
            b: ch(b + m),
        }
    }
}

/// HSV colour: h in degrees, s/v in percent (0–100).
#[derive(Debug, Clone, Copy)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

impl Hsv {
    pub fn new(h: f64, s: f64, v: f64) -> Result<Self, String> {
        if !(0.0..=360.0).contains(&h) || !(0.0..=100.0).contains(&s) || !(0.0..=100.0).contains(&v)
        {
            return Err("HSV: h must be 0–360, s/v must be 0–100".to_string());
        }
        Ok(Self { h, s, v })
    }

    pub fn to_rgb(&self) -> Rgb {
        let h = self.h.rem_euclid(360.0);
        let s = self.s / 100.0;
        let v = self.v / 100.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
        if h < 60.0 {
            r = c;
            g = x;
        } else if h < 120.0 {
            r = x;
            g = c;
        } else if h < 180.0 {
            g = c;
            b = x;
        } else if h < 240.0 {
            g = x;
            b = c;
        } else if h < 300.0 {
            r = x;
            b = c;
        } else {
            r = c;
            b = x;
        }
        let ch = |v: f64| -> i32 { (v * 255.0).round().clamp(0.0, 255.0) as i32 };
        Rgb {
            r: ch(r + m),
            g: ch(g + m),
            b: ch(b + m),
        }
    }
}

/// CIELCH: h in degrees, c ≥ 0, l 0–100.
#[derive(Debug, Clone, Copy)]
pub struct Hcl {
    pub h: f64,
    pub c: f64,
    pub l: f64,
}

impl Hcl {
    pub fn new(h: f64, c: f64, l: f64) -> Result<Self, String> {
        if !(0.0..=360.0).contains(&h) || c < 0.0 || !(0.0..=100.0).contains(&l) {
            return Err("HCL: h must be 0–360, c ≥ 0, l must be 0–100".to_string());
        }
        Ok(Self { h, c, l })
    }

    pub fn to_rgb(&self) -> Rgb {
        let h_rad = self.h * PI / 180.0;
        let a = self.c * h_rad.cos();
        let b = self.c * h_rad.sin();
        let fy = (self.l + 16.0) / 116.0;
        let fx = a / 500.0 + fy;
        let fz = fy - b / 200.0;
        let finv = |t: f64| {
            if t * t * t > 0.008856 {
                t * t * t
            } else {
                (t - 16.0 / 116.0) / 7.787
            }
        };
        let x = 0.95047 * finv(fx);
        let y = 1.00000 * finv(fy);
        let z = 1.08883 * finv(fz);
        let r = 3.2404542 * x - 1.5371385 * y - 0.4985314 * z;
        let g = -0.9692660 * x + 1.8760108 * y + 0.0415560 * z;
        let b = 0.0556434 * x - 0.2040259 * y + 1.0572252 * z;
        let ch = |v: f64| -> i32 { (delinearize(v) * 255.0).round().clamp(0.0, 255.0) as i32 };
        Rgb {
            r: ch(r),
            g: ch(g),
            b: ch(b),
        }
    }
}

/// OKLCH: l 0–1, c ≥ 0, h in degrees.
#[derive(Debug, Clone, Copy)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Oklch {
    pub fn new(l: f64, c: f64, h: f64) -> Result<Self, String> {
        if !(0.0..=1.0).contains(&l) || c < 0.0 || !(0.0..=360.0).contains(&h) {
            return Err("OKLCH: l must be 0–1, c ≥ 0, h must be 0–360".to_string());
        }
        Ok(Self { l, c, h })
    }

    pub fn to_rgb(&self) -> Rgb {
        let h_rad = self.h * PI / 180.0;
        let a = self.c * h_rad.cos();
        let b = self.c * h_rad.sin();
        let l_ = self.l + 0.3963377774 * a + 0.2158037573 * b;
        let m_ = self.l - 0.1055613458 * a - 0.0638541728 * b;
        let s_ = self.l - 0.0894841775 * a - 1.2914855480 * b;
        let cl = l_.cbrt();
        let cm = m_.cbrt();
        let cs = s_.cbrt();
        let r = 4.0767416621 * cl - 3.3077115913 * cm + 0.2309699292 * cs;
        let g = -1.2684380046 * cl + 2.6097574011 * cm - 0.3413193965 * cs;
        let b = -0.0041960863 * cl - 0.7034186147 * cm + 1.7076147010 * cs;
        let ch = |v: f64| -> i32 { (delinearize(v) * 255.0).round().clamp(0.0, 255.0) as i32 };
        Rgb {
            r: ch(r),
            g: ch(g),
            b: ch(b),
        }
    }
}

/// CMYK components in percent (0–100).
#[derive(Debug, Clone, Copy)]
pub struct Cmyk {
    pub c: f64,
    pub m: f64,
    pub y: f64,
    pub k: f64,
}

impl Cmyk {
    pub fn new(c: f64, m: f64, y: f64, k: f64) -> Result<Self, String> {
        for v in [c, m, y, k] {
            if !(0.0..=100.0).contains(&v) {
                return Err("CMYK components must be between 0 and 100".to_string());
            }
        }
        Ok(Self { c, m, y, k })
    }

    pub fn to_rgb(&self) -> Rgb {
        let c = self.c / 100.0;
        let m = self.m / 100.0;
        let y = self.y / 100.0;
        let k = self.k / 100.0;
        let ch = |comp: f64| -> i32 {
            ((1.0 - (comp * (1.0 - k) + k).min(1.0)) * 255.0)
                .round()
                .clamp(0.0, 255.0) as i32
        };
        Rgb {
            r: ch(c),
            g: ch(m),
            b: ch(y),
        }
    }
}

/// Any parsed colour — stores the sRGB triple; conversions are computed on
/// demand so every colour space round-trips through one canonical form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub rgb: Rgb,
}

impl Color {
    pub fn from_rgb(rgb: Rgb) -> Self {
        Self { rgb }
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.rgb.r, self.rgb.g, self.rgb.b)
    }

    pub fn to_hsl(&self) -> Hsl {
        let (h, s, l) = self.rgb.to_hsl();
        Hsl { h, s, l }
    }

    pub fn to_hcl(&self) -> (f64, f64, f64) {
        self.rgb.to_hcl()
    }

    /// (h° 0–360, s% 0–100, v% 0–100) — HSV
    pub fn to_hsv(&self) -> (f64, f64, f64) {
        self.rgb.to_hsv()
    }

    pub fn to_oklch(&self) -> (f64, f64, f64) {
        self.rgb.to_oklch()
    }

    /// (L 0–1, a, b) — OKLab
    pub fn to_oklab(&self) -> (f64, f64, f64) {
        self.rgb.to_oklab()
    }

    pub fn to_cmyk(&self) -> (f64, f64, f64, f64) {
        self.rgb.to_cmyk()
    }

    /// Relative luminance (WCAG), 0–1.
    pub fn luminance(&self) -> f64 {
        let f = |v: i32| linearize(v as f64 / 255.0);
        0.2126 * f(self.rgb.r) + 0.7152 * f(self.rgb.g) + 0.0722 * f(self.rgb.b)
    }

    /// WCAG contrast ratio against another colour, 1–21.
    pub fn contrast(&self, other: &Color) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

fn parse_hex(s: &str) -> Result<Color, String> {
    let mut hex = s.trim().trim_start_matches('#').to_string();
    match hex.len() {
        // #rgba — drop the alpha nibble.
        4 => hex = hex.chars().take(3).flat_map(|c| [c, c]).collect(),
        3 => hex = hex.chars().flat_map(|c| [c, c]).collect(),
        // #rrggbbaa — drop the alpha byte.
        8 => hex.truncate(6),
        6 => {}
        _ => return Err(format!("invalid hex colour: {s}")),
    }
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("invalid hex colour: {s}"));
    }
    let r = i32::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
    let g = i32::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
    let b = i32::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
    Ok(Color::from_rgb(Rgb { r, g, b }))
}

/// Numeric suffix on a colour component.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Unit {
    Plain,
    Percent,
    Deg,
    Grad,
    Rad,
    Turn,
}

/// Parse one component token like `50%`, `11deg`, `0.5turn` or `64.9`.
fn component(tok: &str) -> Result<(f64, Unit), String> {
    let t = tok.trim();
    // Order matters: "grad" ends in "rad", so it must be tested first.
    let (num, unit) = if let Some(p) = t.strip_suffix('%') {
        (p, Unit::Percent)
    } else if let Some(p) = t.strip_suffix("turn") {
        (p, Unit::Turn)
    } else if let Some(p) = t.strip_suffix("grad") {
        (p, Unit::Grad)
    } else if let Some(p) = t.strip_suffix("rad") {
        (p, Unit::Rad)
    } else if let Some(p) = t.strip_suffix("deg") {
        (p, Unit::Deg)
    } else {
        (t, Unit::Plain)
    };
    let v: f64 = num
        .trim()
        .parse()
        .map_err(|_| format!("invalid colour component: {tok}"))?;
    Ok((v, unit))
}

/// Split a functional colour's argument list into `(value, unit)` channels.
/// Accepts comma or whitespace separators, an optional `/ alpha` suffix and
/// a trailing alpha component (both dropped — [`Color`] is opaque).
fn channels(inner: &str, expected: usize, what: &str) -> Result<Vec<(f64, Unit)>, String> {
    let body = inner.split('/').next().unwrap_or(inner);
    let mut parts: Vec<&str> = if body.contains(',') {
        body.split(',').map(str::trim).collect()
    } else {
        body.split_whitespace().collect()
    };
    if parts.len() == expected + 1 {
        parts.pop();
    }
    if parts.len() != expected {
        return Err(format!("{what}() needs {expected} components"));
    }
    parts.iter().map(|t| component(t)).collect()
}

/// Hue in degrees from any CSS angle unit.
fn hue_deg(v: f64, u: Unit) -> f64 {
    match u {
        Unit::Grad => v * 0.9,
        Unit::Rad => v * 180.0 / PI,
        Unit::Turn => v * 360.0,
        _ => v,
    }
}

/// RGB channel: percentages scale to 0–255, plain values are used as-is.
fn rgb_chan(v: f64, u: Unit) -> f64 {
    if u == Unit::Percent {
        v * 255.0 / 100.0
    } else {
        v
    }
}

/// Extract the inside of `name(...)`, requiring the closing paren.
fn inner_of(s: &str) -> Result<&str, String> {
    let open = s
        .find('(')
        .ok_or_else(|| format!("unrecognised colour: {s}"))?;
    let inner = s[open + 1..]
        .strip_suffix(')')
        .ok_or_else(|| format!("unclosed colour function: {s}"))?;
    Ok(inner.trim())
}

fn starts_fn(lower: &str, names: &[&str]) -> bool {
    names.iter().any(|n| lower.starts_with(&format!("{n}(")))
}

/// Parse a colour from `#hex`/`#rgba`/`#rrggbbaa`, CSS named colours,
/// `rgb()/rgba()`, `hsl()/hsla()`, `hcl()`, `oklch()`, `hsv()` or `cmyk()`
/// notation — comma or whitespace separated, with optional alpha (dropped:
/// [`Color`] is opaque) and CSS angle/percent units.
pub fn parse(input: &str) -> Result<Color, String> {
    let s = input.trim();
    let lower = s.to_ascii_lowercase();
    if starts_fn(&lower, &["rgb", "rgba"]) {
        let n = channels(inner_of(s)?, 3, "rgb")?;
        return Ok(Color::from_rgb(Rgb::new(
            rgb_chan(n[0].0, n[0].1).round() as i32,
            rgb_chan(n[1].0, n[1].1).round() as i32,
            rgb_chan(n[2].0, n[2].1).round() as i32,
        )?));
    }
    if starts_fn(&lower, &["hsl", "hsla"]) {
        let n = channels(inner_of(s)?, 3, "hsl")?;
        return Ok(Color::from_rgb(
            Hsl::new(hue_deg(n[0].0, n[0].1), n[1].0, n[2].0)?.to_rgb(),
        ));
    }
    if starts_fn(&lower, &["hcl"]) {
        let n = channels(inner_of(s)?, 3, "hcl")?;
        return Ok(Color::from_rgb(
            Hcl::new(hue_deg(n[0].0, n[0].1), n[1].0, n[2].0)?.to_rgb(),
        ));
    }
    if starts_fn(&lower, &["oklch"]) {
        let n = channels(inner_of(s)?, 3, "oklch")?;
        return Ok(Color::from_rgb(
            Oklch::new(n[0].0, n[1].0, hue_deg(n[2].0, n[2].1))?.to_rgb(),
        ));
    }
    if starts_fn(&lower, &["hsv"]) {
        let n = channels(inner_of(s)?, 3, "hsv")?;
        return Ok(Color::from_rgb(
            Hsv::new(hue_deg(n[0].0, n[0].1), n[1].0, n[2].0)?.to_rgb(),
        ));
    }
    if starts_fn(&lower, &["cmyk"]) {
        let n = channels(inner_of(s)?, 4, "cmyk")?;
        return Ok(Color::from_rgb(
            Cmyk::new(n[0].0, n[1].0, n[2].0, n[3].0)?.to_rgb(),
        ));
    }
    if let Some(hex) = named::lookup(&lower) {
        return parse_hex(hex);
    }
    if (s.starts_with('#') || s.len() == 3 || s.len() == 6 || s.len() == 4 || s.len() == 8)
        && s.chars().all(|c| c.is_ascii_hexdigit() || c == '#')
    {
        return parse_hex(s);
    }
    Err(format!("unrecognised colour: {input}"))
}

pub fn is_valid_hex(hex: &str) -> bool {
    let h = hex.trim().trim_start_matches('#');
    matches!(h.len(), 3 | 4 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let c = parse("#ff5733").unwrap();
        assert_eq!(c.to_hex(), "#FF5733");
        assert_eq!(
            c.rgb,
            Rgb {
                r: 255,
                g: 87,
                b: 51
            }
        );
    }

    #[test]
    fn short_hex() {
        let c = parse("#f53").unwrap();
        assert_eq!(c.to_hex(), "#FF5533");
    }

    #[test]
    fn rgb_parse() {
        let c = parse("rgb(255, 87, 51)").unwrap();
        assert_eq!(c.to_hex(), "#FF5733");
    }

    #[test]
    fn hsl_roundtrip() {
        let c = parse("hsl(11, 100%, 60%)").unwrap();
        let (h, s, l) = c.rgb.to_hsl();
        assert!((h - 11.0).abs() < 1.0);
        assert!(s > 99.0);
        assert!((l - 60.0).abs() < 1.0);
    }

    #[test]
    fn hcl_oklch_cmyk_parse() {
        for input in [
            "hcl(20, 80, 50)",
            "oklch(0.6, 0.15, 250)",
            "cmyk(0, 50, 100, 0)",
        ] {
            let c = parse(input).unwrap();
            assert!(is_valid_hex(&c.to_hex()));
        }
    }

    #[test]
    fn black_white() {
        assert_eq!(parse("#000").unwrap().rgb, Rgb { r: 0, g: 0, b: 0 });
        assert_eq!(
            parse("#ffffff").unwrap().rgb,
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
    }

    #[test]
    fn modern_and_alpha_syntax() {
        // Alpha hex — alpha channel dropped.
        assert_eq!(parse("#f538").unwrap().to_hex(), "#FF5533");
        assert_eq!(parse("#ff573380").unwrap().to_hex(), "#FF5733");
        // rgba()/hsla() aliases and /alpha suffix.
        assert_eq!(parse("rgba(255, 87, 51, 0.5)").unwrap().to_hex(), "#FF5733");
        assert_eq!(parse("rgb(255 87 51 / 50%)").unwrap().to_hex(), "#FF5733");
        // hsl(11,100%,60%) rounds to #FF5833 — one step off #FF5733.
        assert_eq!(
            parse("hsla(11, 100%, 60%, 0.5)").unwrap().to_hex(),
            "#FF5833"
        );
        assert_eq!(parse("hsl(11 100% 60% / 0.5)").unwrap().to_hex(), "#FF5833");
        // Percent rgb channels and angle units.
        assert_eq!(parse("rgb(100%, 34%, 20%)").unwrap().to_hex(), "#FF5733");
        let c = parse("hsl(0.0306turn 100% 60%)").unwrap();
        assert_eq!(c.to_hex(), "#FF5833");
        // Missing paren is rejected.
        assert!(parse("rgb(1,2,3").is_err());
    }

    #[test]
    fn named_colours() {
        assert_eq!(parse("red").unwrap().to_hex(), "#FF0000");
        assert_eq!(parse("RebeccaPurple").unwrap().to_hex(), "#663399");
        assert_eq!(parse("rebeccapurple").unwrap().to_hex(), "#663399");
        assert_eq!(parse("grey").unwrap().to_hex(), "#808080");
        assert!(parse("transparent").is_err());
        assert!(parse("notacolor").is_err());
    }

    #[test]
    fn invalid() {
        assert!(parse("#gg0000").is_err());
        assert!(parse("rgb(300,0,0)").is_err());
        assert!(parse("hello").is_err());
    }

    #[test]
    fn contrast_white_black() {
        let w = parse("#fff").unwrap();
        let k = parse("#000").unwrap();
        let ratio = w.contrast(&k);
        assert!((ratio - 21.0).abs() < 0.01);
    }

    #[test]
    fn rgb_new_validation() {
        assert!(Rgb::new(0, 128, 255).is_ok());
        assert!(Rgb::new(-1, 0, 0).is_err());
        assert!(Rgb::new(0, 256, 0).is_err());
        assert!(Rgb { r: 1, g: 2, b: 3 }.is_valid());
        assert!(!Rgb { r: 300, g: 0, b: 0 }.is_valid());
        assert_eq!(Rgb { r: 1, g: 2, b: 3 }.to_hex().unwrap(), "#010203");
        assert!(Rgb { r: -1, g: 0, b: 0 }.to_hex().is_err());
        assert_eq!(Rgb { r: 1, g: 2, b: 3 }.to_string(), "rgb(1, 2, 3)");
    }

    #[test]
    fn hsl_new_and_convert() {
        assert!(Hsl::new(0.0, 0.0, 0.0).is_ok());
        assert!(Hsl::new(360.0, 100.0, 100.0).is_ok());
        assert!(Hsl::new(-1.0, 50.0, 50.0).is_err());
        assert!(Hsl::new(0.0, 101.0, 50.0).is_err());
        assert!(Hsl::new(0.0, 50.0, -1.0).is_err());

        let red = Hsl::new(0.0, 100.0, 50.0).unwrap().to_rgb();
        assert_eq!(red, Rgb { r: 255, g: 0, b: 0 });
        let gray = Hsl::new(0.0, 0.0, 50.0).unwrap().to_rgb();
        assert_eq!(gray.r, gray.g);
        assert_eq!(gray.g, gray.b);
    }

    #[test]
    fn hcl_new_validation() {
        assert!(Hcl::new(0.0, 0.0, 0.0).is_ok());
        assert!(Hcl::new(360.0, 100.0, 100.0).is_ok());
        assert!(Hcl::new(361.0, 0.0, 50.0).is_err());
        assert!(Hcl::new(0.0, -1.0, 50.0).is_err());
        assert!(Hcl::new(0.0, 0.0, 101.0).is_err());

        let white = Hcl::new(0.0, 0.0, 100.0).unwrap().to_rgb();
        assert_eq!(
            white,
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
        let black = Hcl::new(0.0, 0.0, 0.0).unwrap().to_rgb();
        assert_eq!(black, Rgb { r: 0, g: 0, b: 0 });
    }

    #[test]
    fn oklch_new_validation() {
        assert!(Oklch::new(0.0, 0.0, 0.0).is_ok());
        assert!(Oklch::new(1.0, 0.4, 360.0).is_ok());
        assert!(Oklch::new(1.1, 0.0, 0.0).is_err());
        assert!(Oklch::new(0.5, -0.1, 0.0).is_err());
        assert!(Oklch::new(0.5, 0.0, 361.0).is_err());

        let gray = Oklch::new(0.6, 0.0, 0.0).unwrap().to_rgb();
        assert!(gray.is_valid());
        assert_eq!(gray.r, gray.g);
        assert_eq!(gray.g, gray.b);
    }

    #[test]
    fn oklab_matches_oklch() {
        for hex in ["#FFFFFF", "#FF5733", "#123456", "#808080"] {
            let c = parse(hex).unwrap();
            let (l, a, b) = c.to_oklab();
            let (l2, c2, h2) = c.to_oklch();
            assert!((l - l2).abs() < 1e-9, "{hex}: L {l} vs {l2}");
            let c_from_ab = (a * a + b * b).sqrt();
            assert!(
                (c_from_ab - c2).abs() < 1e-9,
                "{hex}: C {c_from_ab} vs {c2}"
            );
            let h_from_ab = b.atan2(a).to_degrees().rem_euclid(360.0);
            let dh = (h_from_ab - h2).abs().min(360.0 - (h_from_ab - h2).abs());
            assert!(dh < 1e-6, "{hex}: h {h_from_ab} vs {h2}");
        }
        let white = parse("#FFFFFF").unwrap().to_oklab();
        assert!((white.0 - 1.0).abs() < 1e-3);
        assert!(white.1.abs() < 1e-3 && white.2.abs() < 1e-3);
    }

    #[test]
    fn cmyk_new_and_convert() {
        assert!(Cmyk::new(0.0, 0.0, 0.0, 0.0).is_ok());
        assert!(Cmyk::new(100.0, 100.0, 100.0, 100.0).is_ok());
        assert!(Cmyk::new(-1.0, 0.0, 0.0, 0.0).is_err());
        assert!(Cmyk::new(0.0, 0.0, 0.0, 101.0).is_err());

        let red = Cmyk::new(0.0, 100.0, 100.0, 0.0).unwrap().to_rgb();
        assert_eq!(red, Rgb { r: 255, g: 0, b: 0 });
        let black = Cmyk::new(0.0, 0.0, 0.0, 100.0).unwrap().to_rgb();
        assert_eq!(black, Rgb { r: 0, g: 0, b: 0 });
        let white = Cmyk::new(0.0, 0.0, 0.0, 0.0).unwrap().to_rgb();
        assert_eq!(
            white,
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
    }

    #[test]
    fn rgb_to_cmyk_known() {
        let c = parse("#FF0000").unwrap();
        let (cy, m, y, k) = c.to_cmyk();
        assert!((cy - 0.0).abs() < 0.01);
        assert!((m - 100.0).abs() < 0.5);
        assert!((y - 100.0).abs() < 0.5);
        assert!((k - 0.0).abs() < 0.01);
    }

    #[test]
    fn parse_variants() {
        assert_eq!(parse("  #ff5733  ").unwrap().to_hex(), "#FF5733");
        assert_eq!(parse("ff5733").unwrap().to_hex(), "#FF5733");
        assert_eq!(parse("RGB(255, 87, 51)").unwrap().to_hex(), "#FF5733");
        assert_eq!(parse("hsl(120, 100%, 25%)").unwrap().to_hex(), "#008000");
        assert!(parse("rgb(1,2)").is_err());
        assert!(parse("rgb(a,b,c)").is_err());
        assert!(parse("cmyk(0,0,0)").is_err());
        assert!(parse("hsl(400, 50, 50)").is_err());
        assert!(parse("oklch(2, 0, 0)").is_err());
        assert!(parse("#12345").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn is_valid_hex_cases() {
        assert!(is_valid_hex("#ff5733"));
        assert!(is_valid_hex("ff5733"));
        assert!(is_valid_hex("#f53"));
        assert!(!is_valid_hex("#ff573"));
        assert!(!is_valid_hex("#gg5733"));
        assert!(!is_valid_hex("hello"));
        assert!(!is_valid_hex(""));
    }

    #[test]
    fn luminance_bounds() {
        assert_eq!(parse("#000").unwrap().luminance(), 0.0);
        assert!((parse("#fff").unwrap().luminance() - 1.0).abs() < 0.001);
    }

    #[test]
    fn contrast_self_is_one() {
        let c = parse("#808080").unwrap();
        assert!((c.contrast(&c) - 1.0).abs() < 0.001);
    }

    #[test]
    fn display_impls() {
        let c = parse("#336699").unwrap();
        assert_eq!(c.to_string(), "#336699");
        assert_eq!(format!("{}", c.rgb), "rgb(51, 102, 153)");
    }
}
