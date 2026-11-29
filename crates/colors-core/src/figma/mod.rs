//! Embedded Figma color palette data (797 colours, 144 palettes).
pub mod data;

pub use data::{PaletteColor, FIGMA_COLORS, FIGMA_PALETTES, FIGMA_PALETTE_NAMES};

/// Result of a closest-color lookup against the Figma colour directory.
pub struct ClosestColor {
    pub name: String,
    pub hex: String,
    /// RGB Euclidean distance to the query, rounded to 2 decimals.
    pub distance: f64,
    pub exact_match: bool,
    /// Names of palettes containing the matched colour.
    pub palettes: Vec<String>,
}

fn parse_hex(s: &str) -> Option<(f64, f64, f64)> {
    let h = s.strip_prefix('#').unwrap_or(s);
    if h.len() != 6 {
        return None;
    }
    let r = i32::from_str_radix(&h[0..2], 16).ok()? as f64;
    let g = i32::from_str_radix(&h[2..4], 16).ok()? as f64;
    let b = i32::from_str_radix(&h[4..6], 16).ok()? as f64;
    Some((r, g, b))
}

fn dist(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt()
}

/// Find the named Figma colour closest to `hex` (with or without `#`).
pub fn closest(hex: &str) -> Option<ClosestColor> {
    let mut input = hex.trim().to_string();
    if !input.starts_with('#') {
        input = format!("#{input}");
    }
    let target = parse_hex(&input)?;

    let mut closest_name = "";
    let mut closest_dist = f64::MAX;
    let mut closest_hex = "";
    for (name, h) in data::all() {
        if let Some(c) = parse_hex(h) {
            let d = dist(target, c);
            if d < closest_dist {
                closest_dist = d;
                closest_name = name;
                closest_hex = h;
            }
        }
    }
    if closest_name.is_empty() {
        return None;
    }
    Some(ClosestColor {
        name: closest_name.to_string(),
        hex: closest_hex.to_string(),
        distance: (closest_dist * 100.0).round() / 100.0,
        exact_match: closest_dist == 0.0,
        palettes: data::find_palettes_by_hex(closest_hex),
    })
}

/// Look up a colour name (case-insensitive) → hex.
pub fn lookup(name: &str) -> Option<&'static str> {
    data::lookup(name)
}

/// All named colours as `(name, hex)` pairs.
pub fn all_colors() -> &'static [(&'static str, &'static str)] {
    data::all()
}

/// Exact (case-insensitive) colour name for a query, falling back to the query.
pub fn exact_name(query: &str) -> String {
    data::find_exact_name(query)
}

/// All palettes as `(name, colours)` pairs.
pub fn palettes() -> &'static [(&'static str, &'static [PaletteColor])] {
    data::palettes()
}

/// Sorted palette names.
pub fn palette_names() -> Vec<&'static str> {
    let mut names = data::palette_names().to_vec();
    names.sort_unstable();
    names
}

/// Palette names containing a colour with the given hex.
pub fn palettes_for_hex(hex: &str) -> Vec<String> {
    data::find_palettes_by_hex(hex)
}

/// Case-insensitive palette name lookup → its colours.
pub fn palette(name: &str) -> Option<(&'static str, &'static [PaletteColor])> {
    data::palettes()
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(n, c)| (*n, *c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closest_exact_match() {
        let c = closest("#735817").unwrap();
        assert_eq!(c.name, "Amber Forest Twilight");
        assert_eq!(c.hex, "#735817");
        assert!(c.exact_match);
        assert_eq!(c.distance, 0.0);
        assert!(!c.palettes.is_empty());
    }

    #[test]
    fn closest_without_hash_and_near() {
        let c = closest("735817").unwrap();
        assert!(c.exact_match);
        let near = closest("#735818").unwrap();
        assert!(!near.exact_match);
        assert!(near.distance > 0.0);
    }

    #[test]
    fn closest_invalid() {
        assert!(closest("not-a-hex").is_none());
        assert!(closest("#gggggg").is_none());
        assert!(closest("#12345").is_none());
        assert!(closest("").is_none());
    }

    #[test]
    fn lookup_case_insensitive() {
        assert_eq!(lookup("amber forest twilight"), Some("#735817"));
        assert_eq!(lookup("AMBER FOREST TWILIGHT"), Some("#735817"));
        assert!(lookup("no such colour").is_none());
    }

    #[test]
    fn all_colors_nonempty() {
        assert!(all_colors().len() > 700);
        assert!(all_colors()
            .iter()
            .all(|(n, h)| { !n.is_empty() && h.starts_with('#') && h.len() == 7 }));
    }

    #[test]
    fn exact_name_lookup() {
        assert_eq!(exact_name("amber forest twilight"), "Amber Forest Twilight");
        assert_eq!(exact_name("unknown colour"), "unknown colour");
    }

    #[test]
    fn palettes_listing() {
        assert!(palettes().len() > 100);
        assert!(palettes().iter().all(|(_, cs)| !cs.is_empty()));
        let names = palette_names();
        assert_eq!(names.len(), palettes().len());
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
    }

    #[test]
    fn test_palettes_for_hex() {
        let p = palettes_for_hex("#735817");
        assert!(p.contains(&"Amber Forest Twilight".to_string()));
        let names = palette_names();
        assert!(p.iter().all(|n| names.contains(&n.as_str())));
        assert!(palettes_for_hex("not-a-hex").is_empty());
    }

    #[test]
    fn palette_by_name() {
        let (name, colors) = palette("amber forest twilight").unwrap();
        assert_eq!(name, "Amber Forest Twilight");
        assert_eq!(colors.len(), 5);
        assert_eq!(colors[0].hex, "#735817");
        assert!(palette("no such palette").is_none());
    }
}
