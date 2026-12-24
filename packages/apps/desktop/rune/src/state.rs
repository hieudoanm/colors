//! Application state: shared camera pixels, capture status, sampling config,
//! and the latest sampled colour.

use std::time::Duration;

use color::Color;
use rune::{Pixels, Tx};
use rune_kit::CopyButtonState;

use crate::camera::{self, UiEvent};
use crate::sample;
use crate::sensor::{self, math, Phase as SensorPhase, SensorRun};

#[derive(Debug)]
pub enum CameraStatus {
    Starting,
    Live { width: u32, height: u32 },
    Failed(String),
    Disabled,
}

/// Transient "copied" confirmation states for the copy buttons, polled each
/// frame so the check glyph fades on its own.
#[derive(Default)]
pub struct CopyStates {
    /// Shared by the five colour-format buttons (HEX/RGB/OKLab/OKLCH/HSL).
    pub colour: CopyButtonState,
    /// The modal's "Copy error" report button.
    pub error: CopyButtonState,
    /// Status-line sensor error copy button.
    pub sensor_error: CopyButtonState,
    /// Status-line sensor XYZ detail copy button.
    pub sensor_detail: CopyButtonState,
}

pub struct State {
    /// Latest camera frame, shared with the capture thread. Empty until the
    /// first decoded frame arrives.
    pub frame: Pixels,
    pub status: CameraStatus,
    camera: Option<camera::CameraHandle>,
    /// Laid-out preview element size `[w, h]` in window points, reported by
    /// `El::on_layout`. Zero until the first layout pass.
    pub preview_size: [f32; 2],
    /// Sampling window half-side as a fraction of the frame's smaller
    /// dimension (e.g. `0.05` = 5%).
    pub sample_frac: f32,
    /// When true the preview keeps updating but the sampled colour holds.
    pub frozen: bool,
    pub color: Option<Color>,
    /// Set once the user dismisses the camera-error modal; cleared when the
    /// status leaves [`CameraStatus::Failed`].
    pub error_dismissed: bool,
    /// Last light-sensor failure, shown under the camera status.
    pub sensor_error: Option<String>,
    /// Transient light-sensor success notice (e.g. white calibration saved).
    pub sensor_notice: Option<String>,
    /// Raw XYZ numbers behind the latest sensor result, for the status line
    /// and its copy button.
    pub sensor_detail: Option<String>,
    /// When true the next sensor result is stored as the white reference
    /// instead of being converted to a colour.
    pub calibrating_white: bool,
    pub copies: CopyStates,
    sensor: Option<SensorRun>,
    /// Light/dark override; `System` follows the OS appearance.
    pub theme: ThemeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> Self {
        let disabled = rune::extra_args().iter().any(|a| a == "--no-camera");
        Self::launch(!disabled)
    }

    /// App state without a camera — used by `--no-camera` and by tests.
    pub fn without_camera() -> Self {
        Self::launch(false)
    }

    /// App state fed by an already-spawned capture handle — used by tests to
    /// inject deterministic [`UiEvent`]s through a hand-built channel.
    pub fn with_camera(handle: camera::CameraHandle) -> Self {
        Self {
            frame: Pixels::new(),
            status: CameraStatus::Starting,
            camera: Some(handle),
            preview_size: [0.0, 0.0],
            sample_frac: 0.05,
            frozen: false,
            color: None,
            error_dismissed: false,
            sensor_error: None,
            sensor_notice: None,
            sensor_detail: None,
            calibrating_white: false,
            copies: CopyStates::default(),
            sensor: None,
            theme: ThemeMode::from_env(),
        }
    }

    fn launch(enabled: bool) -> Self {
        let frame = Pixels::new();
        if !enabled {
            return Self {
                frame,
                status: CameraStatus::Disabled,
                camera: None,
                preview_size: [0.0, 0.0],
                sample_frac: 0.05,
                frozen: false,
                color: None,
                error_dismissed: false,
                sensor_error: None,
                sensor_notice: None,
                sensor_detail: None,
                calibrating_white: false,
                copies: CopyStates::default(),
                sensor: None,
                theme: ThemeMode::from_env(),
            };
        }
        let handle = if std::env::var_os("COLORS_MOCK_CAMERA").is_some() {
            camera::spawn_mock(frame.clone())
        } else {
            camera::spawn(frame.clone())
        };
        Self {
            frame,
            ..Self::with_camera(handle)
        }
    }

    /// Drain capture-thread events; returns true when visible state changed.
    fn drain_events(&mut self) -> bool {
        let Some(cam) = &self.camera else {
            return false;
        };
        let mut changed = false;
        while let Ok(event) = cam.events.try_recv() {
            changed = true;
            match event {
                UiEvent::Ready { width, height } => {
                    self.status = CameraStatus::Live { width, height };
                    self.error_dismissed = false;
                }
                UiEvent::Failed(reason) => {
                    self.status = CameraStatus::Failed(reason);
                    self.error_dismissed = false;
                }
            }
        }
        changed
    }

    /// Drain light-sensor messages; applies flash phases on this (main)
    /// thread and returns the measurement result once it lands.
    fn drain_sensor(&mut self) -> bool {
        let Some(run) = &mut self.sensor else {
            return false;
        };
        let Some(result) = run.poll() else {
            return true; // still measuring — phase may have changed
        };
        self.sensor = None;
        let reference = sensor::reference_white();
        match result {
            Ok(reading) if self.calibrating_white => {
                self.calibrating_white = false;
                if reading.delta.y < 1.0 {
                    // A near-zero delta means the flash never reached the
                    // sensor — saving it would poison every later reading.
                    self.sensor_error = Some(format!(
                        "calibration read ~nothing (lit Y {:.1}, room Y {:.1}) — the \
                         screen flash isn't reaching the light sensor",
                        reading.lit.y, reading.dark.y,
                    ));
                } else {
                    sensor::set_reference_white(reading.delta);
                    self.sensor_notice = Some(
                        "white reference saved — hold something white to recalibrate".to_string(),
                    );
                    self.sensor_detail = Some(format!(
                        "white reference XYZ ({:.2}, {:.2}, {:.2})",
                        reading.delta.x, reading.delta.y, reading.delta.z,
                    ));
                    self.sensor_error = None;
                }
            }
            Ok(reading) if math::has_signal(reading.delta, reference) => {
                self.calibrating_white = false;
                self.color = Some(math::to_color(reading.delta, reference));
                self.sensor_error = None;
                self.sensor_notice = None;
                self.sensor_detail = Some(format!(
                    "XYZ delta ({:.2}, {:.2}, {:.2}) · lit ({:.2}, {:.2}, {:.2}) · room ({:.2}, {:.2}, {:.2})",
                    reading.delta.x, reading.delta.y, reading.delta.z,
                    reading.lit.x, reading.lit.y, reading.lit.z,
                    reading.dark.x, reading.dark.y, reading.dark.z,
                ));
            }
            Ok(reading) => {
                self.calibrating_white = false;
                self.sensor_detail = Some(format!(
                    "XYZ delta ({:.2}, {:.2}, {:.2}) · lit ({:.2}, {:.2}, {:.2}) · room ({:.2}, {:.2}, {:.2})",
                    reading.delta.x, reading.delta.y, reading.delta.z,
                    reading.lit.x, reading.lit.y, reading.lit.z,
                    reading.dark.x, reading.dark.y, reading.dark.z,
                ));
                let need = reference.y * 0.07;
                self.sensor_error = Some(if reading.delta.y < 1.0 {
                    format!(
                        "nothing came back — lit Y {:.1} vs room Y {:.1}: the screen \
                         flash isn't reaching the light sensor",
                        reading.lit.y, reading.dark.y,
                    )
                } else {
                    format!(
                        "nothing came back — delta Y {:.1} below {:.1} (lit {:.1}, room \
                         {:.1}, ref {:.1}); hold the object flatter and brighter, or \
                         Calibrate white",
                        reading.delta.y, need, reading.lit.y, reading.dark.y, reference.y,
                    )
                });
            }
            Err(reason) => {
                self.calibrating_white = false;
                self.sensor_error = Some(reason);
                self.sensor_detail = None;
            }
        }
        true
    }

    /// Start an ambient-light-sensor measurement (macOS fallback for a dead
    /// camera). No-op while one is already running.
    pub fn start_sensor(&mut self) {
        self.calibrating_white = false;
        self.sensor_error = None;
        self.sensor_notice = None;
        self.sensor_detail = None;
        if self.sensor.is_none() {
            self.sensor = Some(SensorRun::start());
        }
    }

    /// Start a white-reference calibration: hold something white against the
    /// screen and the measured delta becomes this device's reference, making
    /// colours accurate on screens dimmer than nocamera's HDR flash.
    pub fn calibrate_white(&mut self) {
        self.calibrating_white = true;
        self.sensor_error = None;
        self.sensor_notice = None;
        self.sensor_detail = None;
        if self.sensor.is_none() {
            self.sensor = Some(SensorRun::start());
        }
    }

    /// Whether a sensor measurement is currently running.
    pub fn sensor_active(&self) -> bool {
        self.sensor.is_some()
    }

    /// Current sensor phase for the status line, if measuring.
    pub fn sensor_phase(&self) -> Option<SensorPhase> {
        self.sensor.as_ref().map(|r| r.phase)
    }

    /// Installs a caller-built sensor run — test/embedding hook so the drain
    /// path can be exercised without hardware.
    #[doc(hidden)]
    pub fn inject_sensor(&mut self, run: SensorRun) {
        self.sensor = Some(run);
    }

    /// Resample the centre of the current frame unless frozen.
    fn resample(&mut self) -> bool {
        if self.frozen {
            return false;
        }
        // An empty frame (no camera / camera failed) leaves the current
        // reading alone — a light-sensor result must survive resampling.
        let Some(color) = self
            .frame
            .with_rgba(|w, h, rgba| sample::sample_color(w, h, rgba, self.sample_frac))
            .flatten()
        else {
            return false;
        };
        if self.color == Some(color) {
            return false;
        }
        self.color = Some(color);
        true
    }

    /// `AppSpec::poll` hook: drains camera events, resamples, and keeps a slow
    /// tick alive while the camera is still starting so failures surface even
    /// before the first frame.
    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let mut changed = self.drain_events();
        changed |= self.drain_sensor();
        changed |= self.resample();
        let now = tx.clock();
        for state in [
            &mut self.copies.colour,
            &mut self.copies.error,
            &mut self.copies.sensor_error,
            &mut self.copies.sensor_detail,
        ] {
            changed |= state.poll(now);
        }
        if matches!(self.status, CameraStatus::Starting) || self.sensor_active() {
            tx.wake_after(Duration::from_millis(50));
        }
        changed
    }
}
