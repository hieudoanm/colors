//! Integration tests for `State`: camera-event draining, frame resampling,
//! freeze behaviour, and the `--no-camera` path — all without hardware.

use std::sync::mpsc;
use std::thread;

use colors_vision::camera::{CameraHandle, UiEvent};
use colors_vision::sensor::{self, math, Phase, Reading, SensorMsg, SensorRun, Xyz};
use colors_vision::state::{CameraStatus, State};
use rune::{Pixels, Tx};

fn handle_with(events: Vec<UiEvent>) -> CameraHandle {
    let (tx, rx) = mpsc::channel();
    for event in events {
        tx.send(event).unwrap();
    }
    CameraHandle {
        events: rx,
        thread: thread::spawn(|| {}),
    }
}

fn solid_frame(w: u32, h: u32, rgba: [u8; 4]) -> Pixels {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..w * h {
        buf.extend_from_slice(&rgba);
    }
    let px = Pixels::new();
    px.set(w, h, buf);
    px
}

#[test]
fn without_camera_is_disabled_and_idle() {
    let mut s = State::without_camera();
    assert!(matches!(s.status, CameraStatus::Disabled));
    assert_eq!(s.frame.size(), (0, 0));
    assert!(!s.poll(&mut Tx::default()));
    assert!(s.color.is_none());
}

#[test]
fn poll_samples_the_frame_centre() {
    let mut s = State::without_camera();
    s.frame = solid_frame(16, 16, [200, 100, 50, 255]);
    s.preview_size = [800.0, 500.0];
    assert!(s.poll(&mut Tx::default()));
    let c = s.color.expect("sampled colour");
    assert_eq!(c.rgb.r, 200);
    assert_eq!(c.rgb.g, 100);
    assert_eq!(c.rgb.b, 50);
    // Second poll with an unchanged frame reports no change.
    assert!(!s.poll(&mut Tx::default()));
}

#[test]
fn frozen_holds_the_reading() {
    let mut s = State::without_camera();
    s.frozen = true;
    s.frame = solid_frame(8, 8, [1, 2, 3, 255]);
    assert!(!s.poll(&mut Tx::default()));
    assert!(s.color.is_none());
}

#[test]
fn frozen_keeps_previous_colour_when_frame_changes() {
    let mut s = State::without_camera();
    s.frame = solid_frame(8, 8, [10, 20, 30, 255]);
    assert!(s.poll(&mut Tx::default()));
    let held = s.color;
    s.frozen = true;
    s.frame = solid_frame(8, 8, [200, 200, 200, 255]);
    assert!(!s.poll(&mut Tx::default()));
    assert_eq!(s.color, held);
}

#[test]
fn sample_fraction_changes_the_window() {
    let mut s = State::without_camera();
    // Half red, half blue; a tiny window reads only the centre pixels.
    let mut buf = vec![0u8; 16 * 16 * 4];
    for y in 0..16usize {
        for x in 0..16usize {
            let i = (y * 16 + x) * 4;
            if x < 8 {
                buf[i..i + 4].copy_from_slice(&[255, 0, 0, 255]);
            } else {
                buf[i..i + 4].copy_from_slice(&[0, 0, 255, 255]);
            }
        }
    }
    let px = Pixels::new();
    px.set(16, 16, buf);
    s.frame = px;
    s.sample_frac = 0.01; // ~1px window at centre → straddles the seam
    s.poll(&mut Tx::default());
    let narrow = s.color.unwrap();
    s.sample_frac = 0.25; // ~4px window → mostly red side at centre-left bias
    s.poll(&mut Tx::default());
    let wide = s.color.unwrap();
    assert_ne!(narrow.rgb, wide.rgb);
}

#[test]
fn ready_event_marks_camera_live() {
    let mut s = State::with_camera(handle_with(vec![UiEvent::Ready {
        width: 1280,
        height: 720,
    }]));
    assert!(s.poll(&mut Tx::default()));
    assert!(matches!(
        s.status,
        CameraStatus::Live {
            width: 1280,
            height: 720
        }
    ));
}

#[test]
fn failed_event_surfaces_the_reason() {
    let mut s = State::with_camera(handle_with(vec![UiEvent::Failed("no device".to_string())]));
    assert!(s.poll(&mut Tx::default()));
    match &s.status {
        CameraStatus::Failed(reason) => assert_eq!(reason, "no device"),
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn multiple_events_drain_in_order() {
    let mut s = State::with_camera(handle_with(vec![
        UiEvent::Failed("first".to_string()),
        UiEvent::Ready {
            width: 640,
            height: 480,
        },
    ]));
    s.poll(&mut Tx::default());
    // Last event wins — matches the drain loop's overwrite semantics.
    assert!(matches!(s.status, CameraStatus::Live { .. }));
}

#[test]
fn starting_status_requests_slow_ticks() {
    // with_camera leaves status = Starting; poll must not panic and should
    // schedule a wake (unobservable on Tx::default, but the path runs).
    let mut s = State::with_camera(handle_with(vec![]));
    assert!(matches!(s.status, CameraStatus::Starting));
    let _ = s.poll(&mut Tx::default());
    assert!(matches!(s.status, CameraStatus::Starting));
}

fn sensor_run_with(messages: Vec<SensorMsg>) -> SensorRun {
    let (tx, rx) = mpsc::channel();
    for msg in messages {
        tx.send(msg).unwrap();
    }
    SensorRun::from_events(rx)
}

/// Serialises tests that read/write the persisted white reference — on
/// macOS `reference_white()`/`set_reference_white()` hit real NSUserDefaults,
/// so parallel tests would race on the shared value.
static SENSOR_REF_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Pins the white reference to the shipped value for a deterministic gate.
fn pin_reference() {
    sensor::set_reference_white(math::REF_WHITE);
}

/// A scan reading whose delta is `d` (lit = delta, dark = 0).
fn reading(d: Xyz) -> Reading {
    Reading {
        lit: d,
        dark: Xyz::ZERO,
        delta: d,
    }
}

#[test]
fn sensor_run_tracks_phase_while_measuring() {
    let mut s = State::without_camera();
    s.inject_sensor(sensor_run_with(vec![
        SensorMsg::Phase(Phase::Light),
        SensorMsg::Phase(Phase::Room),
    ]));
    assert!(s.sensor_active());
    assert!(s.poll(&mut Tx::default()));
    assert_eq!(s.sensor_phase(), Some(Phase::Room));
    assert!(s.sensor_active());
    assert!(s.sensor_error.is_none());
}

#[test]
fn sensor_success_sets_the_colour() {
    let _guard = SENSOR_REF_LOCK.lock().unwrap();
    pin_reference();
    let mut s = State::without_camera();
    let d = math::REF_WHITE;
    s.inject_sensor(sensor_run_with(vec![SensorMsg::Done(Ok(reading(d)))]));
    assert!(s.poll(&mut Tx::default()));
    assert!(!s.sensor_active());
    assert_eq!(s.color, Some(math::to_color(d, sensor::reference_white())));
    assert!(s.sensor_error.is_none());
}

#[test]
fn sensor_weak_signal_reports_nothing_came_back() {
    let _guard = SENSOR_REF_LOCK.lock().unwrap();
    pin_reference();
    let mut s = State::without_camera();
    s.inject_sensor(sensor_run_with(vec![SensorMsg::Done(Ok(reading(
        Xyz::ZERO,
    )))]));
    assert!(s.poll(&mut Tx::default()));
    assert!(!s.sensor_active());
    assert!(s.color.is_none());
    assert_eq!(
        s.sensor_error
            .as_deref()
            .map(|e| e.contains("nothing came back")),
        Some(true)
    );
}

#[test]
fn sensor_calibration_saves_reference_without_a_colour() {
    let _guard = SENSOR_REF_LOCK.lock().unwrap();
    pin_reference();
    let mut s = State::without_camera();
    let d = Xyz {
        x: 12.0,
        y: 34.0,
        z: 56.0,
    };
    s.inject_sensor(sensor_run_with(vec![SensorMsg::Done(Ok(reading(d)))]));
    // calibrate_white after inject reuses the scripted run — no hardware.
    s.calibrate_white();
    assert!(s.poll(&mut Tx::default()));
    assert!(!s.sensor_active());
    assert!(!s.calibrating_white);
    assert!(s.color.is_none());
    assert!(s.sensor_notice.is_some());
    // Reference persistence is macOS-only (NSUserDefaults); elsewhere it is
    // always the shipped value.
    if cfg!(target_os = "macos") {
        assert_eq!(sensor::reference_white(), d);
    }
    // Restore the shipped value so the test doesn't leak state forward.
    pin_reference();
}

#[test]
fn sensor_failure_surfaces_the_reason() {
    let mut s = State::without_camera();
    s.inject_sensor(sensor_run_with(vec![SensorMsg::Done(Err(
        "no ambient light sensor".to_string(),
    ))]));
    assert!(s.poll(&mut Tx::default()));
    assert!(!s.sensor_active());
    assert_eq!(s.sensor_error.as_deref(), Some("no ambient light sensor"));
    assert!(s.color.is_none());
}

#[test]
fn sensor_error_clears_on_next_success() {
    let _guard = SENSOR_REF_LOCK.lock().unwrap();
    pin_reference();
    let mut s = State::without_camera();
    s.sensor_error = Some("old".to_string());
    s.inject_sensor(sensor_run_with(vec![SensorMsg::Done(Ok(reading(
        math::REF_WHITE,
    )))]));
    s.poll(&mut Tx::default());
    assert!(s.sensor_error.is_none());
}

#[test]
fn error_dismissal_resets_when_status_leaves_failed() {
    let mut s = State::with_camera(handle_with(vec![
        UiEvent::Failed("no device".to_string()),
        UiEvent::Ready {
            width: 640,
            height: 480,
        },
    ]));
    s.error_dismissed = true;
    s.poll(&mut Tx::default());
    assert!(!s.error_dismissed);
    assert!(matches!(s.status, CameraStatus::Live { .. }));
}
