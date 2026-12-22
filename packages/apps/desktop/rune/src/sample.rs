//! Pure pixel-sampling helpers over straight-alpha sRGB RGBA8 buffers.
//! No camera or UI dependencies, so this module is fully unit-testable.

use color::{Color, Rgb};

/// Arithmetic-mean sRGB over the square centred at (`cx`, `cy`) with half-side
/// `radius` pixels. Pixels outside the image are skipped; returns `None` when
/// the window covers no pixel at all.
pub fn average_rgb(
    width: u32,
    height: u32,
    rgba: &[u8],
    cx: f64,
    cy: f64,
    radius: u32,
) -> Option<Rgb> {
    if width == 0 || height == 0 || rgba.len() < width as usize * height as usize * 4 {
        return None;
    }
    let r = radius as i64;
    let cx = cx.round() as i64;
    let cy = cy.round() as i64;
    let mut sum = [0u64; 3];
    let mut n = 0u64;
    for y in (cy - r).max(0)..=(cy + r).min(height as i64 - 1) {
        for x in (cx - r).max(0)..=(cx + r).min(width as i64 - 1) {
            let i = ((y as u32 * width + x as u32) * 4) as usize;
            sum[0] += u64::from(rgba[i]);
            sum[1] += u64::from(rgba[i + 1]);
            sum[2] += u64::from(rgba[i + 2]);
            n += 1;
        }
    }
    if n == 0 {
        return None;
    }
    let ch = |v: u64| ((v + n / 2) / n).min(255) as i32;
    Some(Rgb {
        r: ch(sum[0]),
        g: ch(sum[1]),
        b: ch(sum[2]),
    })
}

/// Samples the centre of the frame. `radius_frac` is the half-side of the
/// sampling square as a fraction of the frame's smaller dimension
/// (e.g. `0.05` = 5%).
pub fn sample_color(width: u32, height: u32, rgba: &[u8], radius_frac: f32) -> Option<Color> {
    if width == 0 || height == 0 {
        return None;
    }
    let radius = ((width.min(height) as f32 * radius_frac).round() as u32).max(1);
    average_rgb(
        width,
        height,
        rgba,
        f64::from(width) / 2.0,
        f64::from(height) / 2.0,
        radius,
    )
    .map(Color::from_rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(w: u32, h: u32, px: fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                out.extend_from_slice(&px(x, y));
            }
        }
        out
    }

    #[test]
    fn uniform_frame_returns_that_colour() {
        let buf = rgba(8, 8, |_, _| [10, 20, 30, 255]);
        assert_eq!(
            average_rgb(8, 8, &buf, 4.0, 4.0, 2),
            Some(Rgb {
                r: 10,
                g: 20,
                b: 30
            })
        );
    }

    #[test]
    fn averages_two_halves() {
        // Left half black, right half white; centre sample straddles the seam.
        let buf = rgba(10, 10, |x, _| {
            if x < 5 {
                [0, 0, 0, 255]
            } else {
                [200, 200, 200, 255]
            }
        });
        let avg = average_rgb(10, 10, &buf, 4.5, 5.0, 4).unwrap();
        // Window x in [1, 9]: 4 black columns + 5 white columns per row.
        assert_eq!(avg.r, 111); // per-pixel mean = 1000/9 ≈ 111
    }

    #[test]
    fn alpha_channel_is_ignored() {
        let buf = rgba(4, 4, |_, _| [100, 150, 200, 0]);
        assert_eq!(
            average_rgb(4, 4, &buf, 2.0, 2.0, 1),
            Some(Rgb {
                r: 100,
                g: 150,
                b: 200
            })
        );
    }

    #[test]
    fn window_clamped_at_edges() {
        let buf = rgba(4, 4, |_, _| [255, 0, 0, 255]);
        // Window centred on the corner is clamped to the in-bounds pixels.
        assert_eq!(
            average_rgb(4, 4, &buf, 0.0, 0.0, 2),
            Some(Rgb { r: 255, g: 0, b: 0 })
        );
        // Window entirely outside the image covers no pixel.
        assert_eq!(average_rgb(4, 4, &buf, 100.0, 100.0, 2), None);
    }

    #[test]
    fn empty_or_short_buffer_returns_none() {
        assert_eq!(average_rgb(0, 0, &[], 0.0, 0.0, 4), None);
        assert_eq!(sample_color(0, 0, &[], 0.1), None);
        assert_eq!(average_rgb(4, 4, &[0; 8], 2.0, 2.0, 1), None);
    }

    #[test]
    fn sample_color_uses_frame_centre() {
        let buf = rgba(20, 20, |x, y| {
            if (8..12).contains(&x) && (8..12).contains(&y) {
                [0, 255, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        });
        // radius = 20 * 0.05 = 1 → 3×3 window at the centre, fully inside green.
        let c = sample_color(20, 20, &buf, 0.05).unwrap();
        assert_eq!(c.rgb, Rgb { r: 0, g: 255, b: 0 });
    }
}
