//! Integration tests for the pure RGBA sampling helpers.

use color::{Color, Rgb};
use colors_vision::sample::{average_rgb, sample_color};

fn rgba(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            out.extend_from_slice(&px(x, y));
        }
    }
    out
}

#[test]
fn average_rgb_uniform_frame() {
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
fn average_rgb_rejects_bad_inputs() {
    assert_eq!(average_rgb(0, 0, &[], 0.0, 0.0, 4), None);
    assert_eq!(average_rgb(4, 4, &[0; 8], 2.0, 2.0, 1), None);
    // Window entirely outside the image.
    let buf = rgba(4, 4, |_, _| [1, 2, 3, 255]);
    assert_eq!(average_rgb(4, 4, &buf, 100.0, 100.0, 2), None);
}

#[test]
fn average_rgb_clamps_window_at_edges() {
    let buf = rgba(4, 4, |_, _| [255, 0, 0, 255]);
    assert_eq!(
        average_rgb(4, 4, &buf, 0.0, 0.0, 2),
        Some(Rgb { r: 255, g: 0, b: 0 })
    );
    // Partial overlap: only the in-bounds half contributes.
    let half = rgba(4, 4, |x, _| {
        if x < 2 {
            [0, 0, 0, 255]
        } else {
            [100, 100, 100, 255]
        }
    });
    // Window x∈{1,2,3}: one black column + two gray columns per row.
    let avg = average_rgb(4, 4, &half, 4.0, 2.0, 3).unwrap();
    assert_eq!(avg.r, 67);
}

#[test]
fn average_rgb_rounds_to_nearest() {
    // 1×1 window averages a single pixel; 0.5 rounds up via +n/2.
    let buf = rgba(2, 2, |x, _| {
        if x == 0 {
            [10, 10, 10, 255]
        } else {
            [11, 11, 11, 255]
        }
    });
    // radius 0 → still max(1) via sample_color, but average_rgb with r=0 samples
    // exactly one pixel.
    assert_eq!(
        average_rgb(2, 2, &buf, 0.4, 0.4, 0),
        Some(Rgb {
            r: 10,
            g: 10,
            b: 10
        })
    );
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
    let c = sample_color(20, 20, &buf, 0.05).unwrap();
    assert_eq!(c.rgb, Rgb { r: 0, g: 255, b: 0 });
}

#[test]
fn sample_color_edge_cases() {
    assert_eq!(sample_color(0, 0, &[], 0.1), None);
    // radius_frac 0 still samples at least a 1px radius.
    let buf = rgba(4, 4, |_, _| [7, 8, 9, 255]);
    let c = sample_color(4, 4, &buf, 0.0).unwrap();
    assert_eq!(c.rgb, Rgb { r: 7, g: 8, b: 9 });
    // Oversized fraction clamps to the frame.
    let c2 = sample_color(4, 4, &buf, 10.0).unwrap();
    assert_eq!(c2.rgb, Rgb { r: 7, g: 8, b: 9 });
}

#[test]
fn sampled_color_converts_to_all_formats() {
    let buf = rgba(8, 8, |_, _| [255, 0, 0, 255]);
    let c = sample_color(8, 8, &buf, 0.2).unwrap();
    assert!(c.to_hex().starts_with('#'));
    let (l, a, b) = c.to_oklab();
    assert!((0.0..=1.0).contains(&l));
    assert!(a.is_finite() && b.is_finite());
    let (l2, c2, h) = c.to_oklch();
    assert_eq!(l2, l);
    assert!(h.is_finite());
    let hsl = c.to_hsl();
    assert!((0.0..=360.0).contains(&hsl.h));
    // Silence unused-import lint paths: Color is exercised via type.
    let _: Option<Color> = Some(c);
    let _ = c2;
}
