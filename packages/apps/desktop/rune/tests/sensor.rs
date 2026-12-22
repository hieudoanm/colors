//! Integration tests for the light-sensor fallback: the platform-free colour
//! math, the `SensorRun` message pump, and platform gating — no hardware.

use std::sync::mpsc;

use colors_vision::sensor::{self, math, Phase, Reading, SensorMsg, SensorRun, Xyz};

#[test]
fn supported_matches_platform() {
    assert_eq!(sensor::supported(), cfg!(target_os = "macos"));
}

#[test]
fn mean_averages_and_handles_empty() {
    assert_eq!(math::mean(&[]), Xyz::ZERO);
    assert_eq!(
        math::mean(&[Xyz {
            x: 2.0,
            y: 4.0,
            z: 6.0
        }]),
        Xyz {
            x: 2.0,
            y: 4.0,
            z: 6.0
        }
    );
    let m = math::mean(&[
        Xyz::ZERO,
        Xyz {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        },
    ]);
    assert_eq!(
        m,
        Xyz {
            x: 5.0,
            y: 10.0,
            z: 15.0
        }
    );
}

#[test]
fn xyz_to_rgb_maps_reference_white_to_display_white() {
    let (r, g, b) = math::xyz_to_rgb(math::REF_WHITE, math::REF_WHITE);
    for c in [r, g, b] {
        assert!((0.9..=1.0).contains(&c), "channel {c} out of range");
    }
}

#[test]
fn xyz_to_rgb_clamps_negative_and_overbright() {
    // A "colour" darker than the room in every channel clamps to black.
    let (r, g, b) = math::xyz_to_rgb(Xyz::ZERO, math::REF_WHITE);
    assert_eq!((r, g, b), (0.0, 0.0, 0.0));
    // Overbright input is normalised by the max channel, staying in gamut.
    let (r, g, b) = math::xyz_to_rgb(
        Xyz {
            x: math::REF_WHITE.x * 4.0,
            ..Xyz::ZERO
        },
        math::REF_WHITE,
    );
    for c in [r, g, b] {
        assert!((0.0..=1.0).contains(&c), "channel {c} out of range");
    }
}

#[test]
fn to_color_maps_reference_white_to_near_white() {
    let c = math::to_color(math::REF_WHITE, math::REF_WHITE);
    for ch in [c.rgb.r, c.rgb.g, c.rgb.b] {
        assert!(ch >= 230, "channel {ch} not near-white");
    }
}

#[test]
fn has_signal_gates_on_reference_luminance() {
    assert!(math::has_signal(math::REF_WHITE, math::REF_WHITE));
    assert!(!math::has_signal(Xyz::ZERO, math::REF_WHITE));
    let dim = Xyz {
        x: 0.0,
        y: math::REF_WHITE.y * 0.05,
        z: 0.0,
    };
    assert!(!math::has_signal(dim, math::REF_WHITE));
}

fn reading(d: Xyz) -> Reading {
    Reading {
        lit: d,
        dark: Xyz::ZERO,
        delta: d,
    }
}

fn scripted_run(messages: Vec<SensorMsg>) -> SensorRun {
    let (tx, rx) = mpsc::channel();
    for msg in messages {
        tx.send(msg).unwrap();
    }
    SensorRun::from_events(rx)
}

#[test]
fn run_reports_phases_then_result() {
    let mut run = scripted_run(vec![
        SensorMsg::Phase(Phase::Light),
        SensorMsg::Phase(Phase::Room),
        SensorMsg::Phase(Phase::Colour),
        SensorMsg::Phase(Phase::Done),
        SensorMsg::Done(Ok(reading(math::REF_WHITE))),
    ]);
    // First poll drains everything queued; phase ends at the last Phase msg.
    let result = run.poll().expect("done message");
    assert!(result.is_ok());
    assert_eq!(run.phase, Phase::Done);
    // Nothing left — subsequent polls are idle.
    assert!(run.poll().is_none());
}

#[test]
fn run_surfaces_failure_reason() {
    let mut run = scripted_run(vec![SensorMsg::Done(Err("no sensor".to_string()))]);
    let result = run.poll().expect("done message");
    assert_eq!(result.unwrap_err(), "no sensor");
}

#[test]
fn run_without_messages_is_idle() {
    let (tx, rx) = mpsc::channel::<SensorMsg>();
    drop(tx);
    let mut run = SensorRun::from_events(rx);
    assert!(run.poll().is_none());
    assert_eq!(run.phase, Phase::Light);
}

#[test]
fn flash_window_is_none_off_main_thread() {
    // Rust tests run on worker threads, where MainThreadMarker::new() is
    // None — so the AppKit overlay can never be created here.
    assert!(sensor::FlashWindow::new().is_none());
}
