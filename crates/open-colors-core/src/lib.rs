//! `color` — colour conversions and palette math for the open-colors CLI.

pub mod color;
pub mod figma;
mod named;
pub mod palette;
pub mod tools;

pub use color::{parse, Cmyk, Color, Hcl, Hsl, Hsv, Oklch, Rgb, PI};
pub use palette::{palette, random_colors, PaletteStyle, Rng};
pub use tools::{
    blindness, color_temperature, composite, contrast_ratio, gradient_css, kelvin_to_color, mix,
    random_color, random_palette, schemes, shade, shades_tints, tint, tone, BlindnessType,
    ColorSchemes, Temperature,
};
