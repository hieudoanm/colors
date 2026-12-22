//! Application state: shared camera pixels, capture status, sampling config,
//! and the latest sampled colour.

use std::time::Duration;

use color::Color;
use rune::{Pixels, Tx};

use crate::camera::{self, UiEvent};
use crate::sample;

#[derive(Debug)]
pub enum CameraStatus {
    Starting,
    Live { width: u32, height: u32 },
    Failed(String),
    Disabled,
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
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> Self {
        let disabled = std::env::args().any(|a| a == "--no-camera");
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
            };
        }
        Self {
            frame: frame.clone(),
            ..Self::with_camera(camera::spawn(frame))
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
                }
                UiEvent::Failed(reason) => {
                    self.status = CameraStatus::Failed(reason);
                }
            }
        }
        changed
    }

    /// Resample the centre of the current frame unless frozen.
    fn resample(&mut self) -> bool {
        if self.frozen {
            return false;
        }
        let color = self
            .frame
            .with_rgba(|w, h, rgba| sample::sample_color(w, h, rgba, self.sample_frac))
            .flatten();
        if color == self.color {
            return false;
        }
        self.color = color;
        true
    }

    /// `AppSpec::poll` hook: drains camera events, resamples, and keeps a slow
    /// tick alive while the camera is still starting so failures surface even
    /// before the first frame.
    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        let mut changed = self.drain_events();
        changed |= self.resample();
        if matches!(self.status, CameraStatus::Starting) {
            tx.wake_after(Duration::from_millis(100));
        }
        changed
    }
}
