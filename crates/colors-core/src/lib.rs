//! `color` — colour conversions and palette math for the colors CLI.

pub mod color;
pub mod figma;
pub mod palette;

pub use color::{parse, Cmyk, Color, Hcl, Hsl, Oklch, Rgb, PI};
pub use palette::{palette, random_colors, PaletteStyle, Rng};
