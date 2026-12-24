//! The single screen: camera preview with sampling reticle on the left,
//! colour readouts and sampling controls on the right.

use color::Color as SampledColor;
use rune::{canvas, col, el, row, text, Color, El, ScrollSpec, Shape, SurfaceFit};
use rune_kit::{Button, ButtonVariant, ControlSize, CopyButton, Dialog, Kit, Slider, Switch};

use crate::sensor::{self, Phase as SensorPhase};
use crate::state::{CameraStatus, State};
use crate::theme;

/// The open.colors logo glyph (colour-wheel mark) in its native 512 space —
/// `assets/branding/svg/logo.svg`, inner path only.
const LOGO_PATH: &str = "M512 256c0 .9 0 1.8 0 2.7c-.4 36.5-33.6 61.3-70.1 61.3L344 320c-26.5 0-48 21.5-48 48c0 3.4 .4 6.7 1 9.9c2.1 10.2 6.5 20 10.8 29.9c6.1 13.8 12.1 27.5 12.1 42c0 31.8-21.6 60.7-53.4 62c-3.5 .1-7 .2-10.6 .2C114.6 512 0 397.4 0 256S114.6 0 256 0S512 114.6 512 256zM128 288a32 32 0 1 0 -64 0 32 32 0 1 0 64 0zm0-96a32 32 0 1 0 0-64 32 32 0 1 0 0 64zM288 96a32 32 0 1 0 -64 0 32 32 0 1 0 64 0zm96 96a32 32 0 1 0 0-64 32 32 0 1 0 0 64z";

/// Dark ink of the brand mark (`#0A0A0A` in the logo).
const MARK_INK: Color = Color {
    r: 0.039,
    g: 0.039,
    b: 0.039,
    a: 1.0,
};

fn brand_mark() -> El {
    let glyph = Shape::new().fill_svg(LOGO_PATH, MARK_INK);
    col()
        .size(30.0, 30.0)
        .center()
        .fill(Color::WHITE)
        .radius(7.0)
        .child(
            canvas(glyph.view_box(512.0, 512.0))
                .key("mark")
                .size(22.0, 22.0),
        )
}

fn swatch_color(c: &SampledColor) -> Color {
    Color {
        r: c.rgb.r as f32 / 255.0,
        g: c.rgb.g as f32 / 255.0,
        b: c.rgb.b as f32 / 255.0,
        a: 1.0,
    }
}

fn header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(brand_mark())
        .child(
            col()
                .gap(1.0)
                .child(
                    text("Colors Vision")
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text("camera colour meter")
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        )
        .child(el().grow(1.0))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k)
                .key("theme-toggle"),
        )
        .child(
            text(if s.frozen { "frozen" } else { "live" })
                .font(k.ty.caption())
                .color(if s.frozen {
                    theme::warning()
                } else {
                    k.c.text_faint
                }),
        )
}

/// Corner-bracket reticle in a 100×100 coordinate space, drawn twice: a soft
/// dark underlay for contrast on bright objects, then the accent brackets.
fn reticle_shape() -> Shape {
    const L: f32 = 16.0;
    const IN: f32 = 5.0;
    const EDGE: f32 = 100.0 - 2.0 * IN;
    let mut shape = Shape::new();
    for (cx, cy, sx, sy) in [
        (IN, IN, 1.0, 1.0),
        (EDGE + IN, IN, -1.0, 1.0),
        (IN, EDGE + IN, 1.0, -1.0),
        (EDGE + IN, EDGE + IN, -1.0, -1.0),
    ] {
        let bracket = vec![[cx + sx * L, cy], [cx, cy], [cx, cy + sy * L]];
        shape = shape
            .stroke(bracket.clone(), 6.0, theme::with_alpha(Color::BLACK, 0.45))
            .stroke(bracket, 2.6, theme::accent());
    }
    // Centre dot.
    shape.rect([48.5, 48.5, 3.0, 3.0], theme::accent())
}

fn preview(s: &State, k: &Kit) -> El {
    let (fw, fh) = s.frame.size();
    let (w, h) = (s.preview_size[0], s.preview_size[1]);
    let wrap = el()
        .key("preview")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(k.c.bg_deep)
        .clip_rounded(10.0)
        .border(1.0, k.c.border_muted)
        .on_layout(|s: &mut State, rect: [f32; 4]| {
            s.preview_size = [rect[2], rect[3]];
        });

    if fw == 0 || fh == 0 || w <= 1.0 || h <= 1.0 {
        return wrap.child(
            el().absolute(0.0, 0.0)
                .size(w.max(1.0), h.max(1.0))
                .center()
                .child(
                    text("waiting for camera…")
                        .font(k.ty.body)
                        .color(k.c.text_faint),
                ),
        );
    }

    // `pixels_fit(Fit)` letterboxes inside the element; mirror that math to
    // place the reticle over the drawn image, not the letterbox bars.
    let scale = (w / fw as f32).min(h / fh as f32);
    let draw_w = fw as f32 * scale;
    let draw_h = fh as f32 * scale;
    let ox = (w - draw_w) / 2.0;
    let oy = (h - draw_h) / 2.0;
    let radius = fw.min(fh) as f32 * s.sample_frac * scale;
    let cx = ox + draw_w / 2.0;
    let cy = oy + draw_h / 2.0;

    wrap.child(
        el().absolute(0.0, 0.0)
            .size(w, h)
            .pixels_fit(&s.frame, SurfaceFit::Fit),
    )
    .child(
        canvas(reticle_shape().view_box(100.0, 100.0))
            .key("reticle")
            .absolute(cx - radius, cy - radius)
            .size(radius * 2.0, radius * 2.0),
    )
}

fn sensor_label(phase: SensorPhase, calibrating: bool) -> &'static str {
    match (phase, calibrating) {
        (_, true) if phase != SensorPhase::Done => "light sensor · hold something white…",
        (SensorPhase::Light, _) => "light sensor · illuminating…",
        (SensorPhase::Room, _) => "light sensor · reading room light…",
        (SensorPhase::Colour, _) => "light sensor · reading colour…",
        (SensorPhase::Done, _) => "light sensor",
    }
}

/// Ink colour that stays readable on top of a colour preview — near-black on
/// light swatches, white on dark ones.
fn preview_ink(c: &SampledColor) -> Color {
    let lum = (0.2126 * c.rgb.r as f32 + 0.7152 * c.rgb.g as f32 + 0.0722 * c.rgb.b as f32) / 255.0;
    if lum > 0.45 {
        MARK_INK
    } else {
        Color::WHITE
    }
}

fn status_line(s: &State, k: &Kit) -> El {
    let (label, color) = if let Some(phase) = s.sensor_phase() {
        (
            sensor_label(phase, s.calibrating_white).to_string(),
            theme::accent(),
        )
    } else {
        match &s.status {
            CameraStatus::Starting => ("camera starting…".to_string(), k.c.text_muted),
            CameraStatus::Live { width, height } => {
                (format!("camera live · {width}×{height}"), theme::success())
            }
            CameraStatus::Failed(_) => ("camera unavailable".to_string(), theme::danger()),
            CameraStatus::Disabled => ("camera disabled".to_string(), k.c.text_faint),
        }
    };
    let mut bar = row()
        .w_full()
        .items_center()
        .gap(10.0)
        .child(text(label).font(k.ty.caption()).color(color));
    if let Some(err) = &s.sensor_error {
        bar = bar
            .child(
                text(format!("sensor: {err}"))
                    .font(k.ty.caption())
                    .color(theme::warning())
                    .truncate(),
            )
            .child(
                CopyButton::lazy(|s: &mut State| s.sensor_error.clone())
                    .bind(&s.copies.sensor_error, |st: &mut State| {
                        &mut st.copies.sensor_error
                    })
                    .control_size(ControlSize::Small)
                    .help("Copy sensor error")
                    .build(k)
                    .key("copy-sensor-error"),
            );
    } else if let Some(detail) = &s.sensor_detail {
        bar = bar
            .child(
                text(format!("sensor: {detail}"))
                    .font(k.ty.caption())
                    .color(k.c.text_muted)
                    .truncate(),
            )
            .child(
                CopyButton::lazy(|s: &mut State| s.sensor_detail.clone())
                    .bind(&s.copies.sensor_detail, |st: &mut State| {
                        &mut st.copies.sensor_detail
                    })
                    .control_size(ControlSize::Small)
                    .help("Copy sensor readings")
                    .build(k)
                    .key("copy-sensor-detail"),
            );
    } else if let Some(notice) = &s.sensor_notice {
        bar = bar.child(
            text(format!("sensor: {notice}"))
                .font(k.ty.caption())
                .color(theme::success())
                .truncate(),
        );
    }
    if matches!(s.status, CameraStatus::Failed(_)) && sensor::supported() && !s.sensor_active() {
        bar = bar.child(
            Button::new("Use light sensor")
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.start_sensor())
                .build(k)
                .key("sensor-retry"),
        );
    }
    if let Some(c) = s.color {
        let (l, _, _) = c.to_oklab();
        bar = bar.child(
            text(format!("sampled luminance {:.2}", l))
                .font(k.ty.caption())
                .color(k.c.text_muted),
        );
    }
    bar.child(el().grow(1.0)).child(
        text(format!("±{:.0}px window", s.sample_frac * 100.0))
            .font(k.ty.caption())
            .color(k.c.text_faint),
    )
}

fn copy_button(s: &State, get: fn(SampledColor) -> String, key: &'static str, k: &Kit) -> El {
    CopyButton::lazy(move |s: &mut State| s.color.map(get))
        .bind(&s.copies.colour, |st: &mut State| &mut st.copies.colour)
        .control_size(ControlSize::Small)
        .help("Copy")
        .build(k)
        .key(key)
}

fn hex_fmt(c: SampledColor) -> String {
    c.to_hex()
}
fn rgb_fmt(c: SampledColor) -> String {
    format!("rgb({}, {}, {})", c.rgb.r, c.rgb.g, c.rgb.b)
}
fn oklab_fmt(c: SampledColor) -> String {
    let (l, a, b) = c.to_oklab();
    format!("oklab({l:.4} {a:.4} {b:.4})")
}
fn oklch_fmt(c: SampledColor) -> String {
    let (l, c2, h) = c.to_oklch();
    format!("oklch({l:.4} {c2:.4} {h:.2})")
}
fn hsl_fmt(c: SampledColor) -> String {
    let hsl = c.to_hsl();
    format!("hsl({:.1} {:.1}% {:.1}%)", hsl.h, hsl.s, hsl.l)
}

fn readout_row(
    s: &State,
    k: &Kit,
    label: &'static str,
    value: &str,
    copy: fn(SampledColor) -> String,
    copy_key: &'static str,
) -> El {
    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            text(label)
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .w(52.0),
        )
        .child(text(value).font(k.ty.mono).color(k.c.text_base).truncate())
        .child(el().grow(1.0))
        .child(copy_button(s, copy, copy_key, k))
}

fn readouts(s: &State, k: &Kit) -> Vec<El> {
    let Some(c) = s.color else {
        return vec![text("no sample yet")
            .font(k.ty.caption())
            .color(k.c.text_faint)];
    };
    vec![
        readout_row(s, k, "HEX", &c.to_hex(), hex_fmt, "copy-hex"),
        readout_row(s, k, "RGB", &rgb_fmt(c), rgb_fmt, "copy-rgb"),
        readout_row(s, k, "OKLab", &oklab_fmt(c), oklab_fmt, "copy-oklab"),
        readout_row(s, k, "OKLCH", &oklch_fmt(c), oklch_fmt, "copy-oklch"),
        readout_row(s, k, "HSL", &hsl_fmt(c), hsl_fmt, "copy-hsl"),
    ]
}

fn sample_controls(s: &State, k: &Kit) -> Vec<El> {
    vec![
        text("Sampling").font(k.ty.body_medium).color(k.c.text_base),
        row()
            .w_full()
            .items_center()
            .gap(10.0)
            .child(
                col()
                    .gap(1.0)
                    .child(
                        text("Freeze reading")
                            .font(k.ty.small_medium)
                            .color(k.c.text_base),
                    )
                    .child(
                        text("hold the colour while you reposition")
                            .font(k.ty.caption())
                            .color(k.c.text_faint)
                            .truncate(),
                    )
                    .grow(1.0)
                    .flex_basis(0.0),
            )
            .child(
                Switch::new(s.frozen)
                    .label("Freeze reading")
                    .hide_label()
                    .on_toggle(|s: &mut State| {
                        s.frozen = !s.frozen;
                    })
                    .build(k)
                    .key("freeze"),
            ),
        el().h(4.0),
        Slider::new("sample-window", s.sample_frac)
            .range(0.01..=0.25)
            .step(0.005)
            .label("Sample window")
            .hide_label()
            .value_text(format!("{:.0}% of frame", s.sample_frac * 100.0))
            .width(240.0)
            .on_change(|s: &mut State, value, _done| {
                s.sample_frac = value;
            })
            .build(k)
            .key("sample-window-el"),
    ]
}

/// Everything the modal's Copy button puts on the clipboard.
fn error_report(reason: &str) -> String {
    format!(
        "Colors Vision — camera error\n\n{reason}\n\napp: colors-vision {}\nos: {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

/// Modal shown while [`CameraStatus::Failed`] is undismissed: the full reason
/// in mono, a copyable report, and (on macOS) the light-sensor fallback.
fn error_modal(s: &State, k: &Kit, layer: &mut Vec<El>) {
    let CameraStatus::Failed(reason) = &s.status else {
        return;
    };
    if s.error_dismissed {
        return;
    }
    let report = error_report(reason);
    let mut actions = row().w_full().gap(8.0).justify_end().child(
        CopyButton::new(report)
            .bind(&s.copies.error, |st: &mut State| &mut st.copies.error)
            .show_label(true)
            .label("Copy error")
            .copied_label("Copied")
            .control_size(ControlSize::Small)
            .help("Copy the full error report")
            .build(k)
            .key("copy-error"),
    );
    if sensor::supported() && !s.sensor_active() {
        actions = actions
            .child(
                Button::new("Calibrate white")
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut State| s.calibrate_white())
                    .build(k)
                    .key("modal-calibrate"),
            )
            .child(
                Button::new("Use light sensor")
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Small)
                    .on_press(|s: &mut State| s.start_sensor())
                    .build(k)
                    .key("modal-sensor"),
            );
    }
    actions = actions.child(
        Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .control_size(ControlSize::Small)
            .on_press(|s: &mut State| s.error_dismissed = true)
            .build(k)
            .key("close-error"),
    );
    Dialog::alert("camera-error", "Camera unavailable")
        .open(true)
        .width(560.0)
        .fit()
        .body_padded(true)
        .body_scrollable(true)
        .description("Colors Vision could not open a camera.")
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(
                    text(reason.clone())
                        .font(k.ty.mono)
                        .color(k.c.text_muted)
                        .w_full()
                        .min_w(0.0),
                )
                .child(
                    text(
                        "If a camera is connected, check System Settings → Privacy & \
                         Security → Camera and grant access to Colors Vision.",
                    )
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .w_full()
                    .min_w(0.0),
                )
                .child(
                    text(
                        "On macOS, \"Use light sensor\" measures without a camera: the \
                         screen flashes and the ambient light sensor reads the object's \
                         colour — hold it flat on the screen where it glows. If colours \
                         look off, \"Calibrate white\" measures a white object first.",
                    )
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .w_full()
                    .min_w(0.0),
                ),
        )
        .footer(actions)
        .on_close(|s: &mut State| s.error_dismissed = true)
        .build(k, layer);
}

pub fn view(s: &State, k: &Kit) -> El {
    let preview_column = col()
        .gap(10.0)
        .child(preview(s, k))
        .child(status_line(s, k))
        .grow(1.0)
        .flex_basis(0.0);

    let mut side = col().w(340.0).gap(10.0);
    if let Some(c) = s.color {
        side = side.child(
            el().w_full()
                .fill(k.c.layer_01)
                .border(1.0, k.c.border_muted)
                .radius(10.0)
                .padding(12.0)
                .gap(10.0)
                .child(
                    el().w_full()
                        .h(150.0)
                        .radius(8.0)
                        .fill(swatch_color(&c))
                        .border(1.0, k.c.border_muted)
                        .center()
                        .child(
                            col()
                                .gap(2.0)
                                .center()
                                .child(
                                    text(c.to_hex())
                                        .font(k.ty.body_medium)
                                        .color(preview_ink(&c)),
                                )
                                .child(
                                    text(format!("rgb({}, {}, {})", c.rgb.r, c.rgb.g, c.rgb.b))
                                        .font(k.ty.caption())
                                        .color(preview_ink(&c)),
                                ),
                        ),
                )
                .child(
                    text("point the reticle at an object")
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        );
    }
    side = side.child(
        el().w_full()
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0)
            .padding(12.0)
            .gap(8.0)
            .children(readouts(s, k)),
    );
    side = side.child(
        el().w_full()
            .fill(k.c.layer_01)
            .border(1.0, k.c.border_muted)
            .radius(10.0)
            .padding(12.0)
            .gap(8.0)
            .children(sample_controls(s, k)),
    );
    // The panel is taller than short windows — scroll it vertically instead
    // of clipping the readouts.
    let side = side.min_h(0.0).scroll(ScrollSpec::default());

    let mut layer = Vec::new();
    error_modal(s, k, &mut layer);
    rune_kit::root(
        col()
            .w_full()
            .h_full()
            .fill(k.c.page)
            .px(20.0)
            .py(16.0)
            .gap(14.0)
            // Clears the macOS traffic lights; harmless on other platforms.
            .child(el().h(14.0))
            .child(header(s, k))
            .child(
                row()
                    .w_full()
                    .gap(18.0)
                    .child(preview_column)
                    .child(side)
                    .grow(1.0)
                    .flex_basis(0.0),
            )
            .child(
                text("average sRGB inside the reticle · HEX/RGB/OKLab/OKLCH/HSL")
                    .font(k.ty.caption())
                    .color(k.c.text_faint),
            ),
        layer,
    )
}
