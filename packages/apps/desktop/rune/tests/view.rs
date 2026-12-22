//! Integration tests for the Rune view tree and theme helpers: every branch
//! of `view()` must build an `El` without a running app.

use std::sync::mpsc;

use color::{Color as Sampled, Rgb};
use colors_vision::sensor::{Phase, SensorMsg, SensorRun};
use colors_vision::state::{CameraStatus, State};
use colors_vision::{theme, view};
use rune::{Color, Pixels, Tx};
use rune_kit::Kit;

fn kit(dark: bool) -> Kit {
    theme::linear_kit(dark)
}

fn state_with_color() -> State {
    let mut s = State::without_camera();
    s.color = Some(Sampled::from_rgb(Rgb {
        r: 90,
        g: 140,
        b: 220,
    }));
    s
}

fn frame(w: u32, h: u32) -> Pixels {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    for i in 0..w * h {
        buf.extend_from_slice(&[i as u8 % 255, 128, 64, 255]);
    }
    let px = Pixels::new();
    px.set(w, h, buf);
    px
}

#[test]
fn theme_helpers_return_colors() {
    for c in [
        theme::accent(),
        theme::success(),
        theme::warning(),
        theme::danger(),
    ] {
        assert!(c.a > 0.0);
    }
    let faded = theme::with_alpha(Color::WHITE, 0.5);
    assert_eq!(faded.a, 0.5);
    assert_eq!(faded.r, 1.0);
}

#[test]
fn kits_build_for_both_modes() {
    let _dark = kit(true);
    let _light = kit(false);
}

#[test]
fn view_renders_waiting_state() {
    let s = State::without_camera();
    for dark in [true, false] {
        let el = view::view(&s, &kit(dark));
        let _ = el; // El construction is the assertion: it must not panic.
    }
}

#[test]
fn view_renders_all_statuses() {
    for status in [
        CameraStatus::Starting,
        CameraStatus::Live {
            width: 1280,
            height: 720,
        },
        CameraStatus::Failed("denied".to_string()),
        CameraStatus::Disabled,
    ] {
        let mut s = State::without_camera();
        s.status = status;
        let _ = view::view(&s, &kit(true));
    }
}

#[test]
fn view_renders_sampled_readouts() {
    let mut s = state_with_color();
    s.preview_size = [760.0, 480.0];
    s.frame = frame(64, 48);
    for dark in [true, false] {
        let _ = view::view(&s, &kit(dark));
    }
}

#[test]
fn view_renders_frozen_and_controls() {
    let mut s = state_with_color();
    s.frozen = true;
    s.sample_frac = 0.2;
    let _ = view::view(&s, &kit(true));
}

#[test]
fn view_renders_without_preview_size() {
    // preview_size still [0,0] → placeholder branch even with a frame present.
    let mut s = state_with_color();
    s.frame = frame(32, 32);
    let _ = view::view(&s, &kit(true));
}

#[test]
fn view_renders_dismissed_error() {
    let mut s = State::without_camera();
    s.status = CameraStatus::Failed("denied".to_string());
    s.error_dismissed = true;
    for dark in [true, false] {
        let _ = view::view(&s, &kit(dark));
    }
}

#[test]
fn view_renders_sensor_progress_and_error() {
    let mut s = State::without_camera();
    s.status = CameraStatus::Failed("no device".to_string());
    // A running measurement shows its phase in the status line.
    let (tx, rx) = mpsc::channel();
    tx.send(SensorMsg::Phase(Phase::Colour)).unwrap();
    s.inject_sensor(SensorRun::from_events(rx));
    let _ = s.poll(&mut Tx::default());
    let _ = view::view(&s, &kit(true));
    // A finished failure shows the sensor error text.
    let (tx, rx) = mpsc::channel();
    tx.send(SensorMsg::Done(Err("no als".to_string()))).unwrap();
    s.inject_sensor(SensorRun::from_events(rx));
    let _ = s.poll(&mut Tx::default());
    let _ = view::view(&s, &kit(true));
}
