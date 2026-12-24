//! Camera capture: a worker thread streams webcam frames into a shared
//! [`Pixels`] handle — `set` wakes the window, so the preview needs no
//! channel polling. Status transitions are reported over a channel.

use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

use nokhwa::pixel_format::{FormatDecoder, RgbAFormat};
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution};
use nokhwa::Camera;
use rune::Pixels;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;
/// Camera indices probed in order — covers machines where index 0 is a
/// virtual or disabled device.
const MAX_CAMERAS: u32 = 4;
/// Consecutive undecodable frames tolerated before the stream is declared
/// dead (~3 s at 30 fps).
const MAX_DECODE_FAILURES: u32 = 90;

/// Format requests tried per camera index, best first. `HighestResolution`
/// requires an *exact* resolution match, so common fallbacks come first and
/// `AbsoluteHighestResolution` (which respects the decoder's format list)
/// is the last resort.
fn requests() -> [RequestedFormatType; 3] {
    [
        RequestedFormatType::HighestResolution(Resolution::new(WIDTH, HEIGHT)),
        RequestedFormatType::HighestResolution(Resolution::new(640, 480)),
        RequestedFormatType::AbsoluteHighestResolution,
    ]
}

/// One-shot status transitions from the capture thread.
pub enum UiEvent {
    /// First frame decoded and published; carries the frame dimensions.
    Ready { width: u32, height: u32 },
    /// Camera could not be opened or the stream died.
    Failed(String),
}

pub struct CameraHandle {
    pub events: Receiver<UiEvent>,
    #[allow(dead_code)]
    pub thread: JoinHandle<()>,
}

/// Spawns the capture thread writing into `pixels`. Never blocks the caller;
/// failures arrive as [`UiEvent::Failed`].
pub fn spawn(pixels: Pixels) -> CameraHandle {
    let (tx, rx) = mpsc::channel();
    let thread = thread::spawn(move || run(pixels, tx));
    CameraHandle { events: rx, thread }
}

const MOCK_WIDTH: u32 = 960;
const MOCK_HEIGHT: u32 = 540;

/// Spawns a synthetic capture thread (`COLORS_MOCK_CAMERA=1`): deterministic
/// color-chart frames with a slowly orbiting highlight, for e2e/screenshots
/// where a real webcam feed must not appear.
pub fn spawn_mock(pixels: Pixels) -> CameraHandle {
    let (tx, rx) = mpsc::channel();
    let thread = thread::spawn(move || {
        let _ = tx.send(UiEvent::Ready {
            width: MOCK_WIDTH,
            height: MOCK_HEIGHT,
        });
        let mut frame = vec![0u8; (MOCK_WIDTH * MOCK_HEIGHT * 4) as usize];
        let mut tick = 0u32;
        loop {
            for y in 0..MOCK_HEIGHT {
                for x in 0..MOCK_WIDTH {
                    // Vertical hue ramp + horizontal lightness bands.
                    let hue = (x * 255 / MOCK_WIDTH) as f32 / 255.0;
                    let band = (y * 6 / MOCK_HEIGHT) as f32;
                    let (r, g, b) = hsv(hue, 0.75, 0.35 + band * 0.09);
                    // Orbiting highlight blob.
                    let cx = MOCK_WIDTH as f32 * (0.5 + 0.3 * (tick as f32 * 0.02).cos());
                    let cy = MOCK_HEIGHT as f32 * (0.5 + 0.25 * (tick as f32 * 0.02).sin());
                    let dx = x as f32 - cx;
                    let dy = y as f32 - cy;
                    let glow = (1.0 - (dx * dx + dy * dy).sqrt() / 140.0).max(0.0);
                    let i = ((y * MOCK_WIDTH + x) * 4) as usize;
                    frame[i] = (r * 255.0 + glow * 90.0).min(255.0) as u8;
                    frame[i + 1] = (g * 255.0 + glow * 90.0).min(255.0) as u8;
                    frame[i + 2] = (b * 255.0 + glow * 90.0).min(255.0) as u8;
                    frame[i + 3] = 255;
                }
            }
            pixels.set(MOCK_WIDTH, MOCK_HEIGHT, frame.clone());
            tick += 1;
            thread::sleep(std::time::Duration::from_millis(40));
        }
    });
    CameraHandle { events: rx, thread }
}

fn hsv(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let i = (h * 6.0) as u32 % 6;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// Opens and starts streaming on one camera index / format request.
fn try_open(index: u32, req: RequestedFormatType) -> Result<Camera, String> {
    let mut cam = Camera::new(
        CameraIndex::Index(index),
        RequestedFormat::new::<RgbAFormat>(req),
    )
    .map_err(|e| format!("camera {index} / {req}: {e}"))?;
    // `HighestResolution` ignores the decoder's format list when resolving —
    // reject pixel formats `decode_image::<RgbAFormat>` can't handle here so
    // we don't stream undecodable frames forever.
    let fourcc = cam.camera_format().format();
    if !RgbAFormat::FORMATS.contains(&fourcc) {
        return Err(format!(
            "camera {index} / {req}: undecodable pixel format {fourcc:?}"
        ));
    }
    cam.open_stream()
        .map_err(|e| format!("camera {index} / {req}: {e}"))?;
    Ok(cam)
}

/// First working (index, format) combination wins; every failure is collected
/// so the error message explains what was tried.
fn open_camera() -> Result<Camera, String> {
    let mut errors = Vec::new();
    for index in 0..MAX_CAMERAS {
        for req in requests() {
            match try_open(index, req) {
                Ok(cam) => return Ok(cam),
                Err(e) => errors.push(e),
            }
        }
    }
    let detail = errors.join("; ");
    let detail: String = detail.chars().take(1200).collect();
    Err(format!(
        "no usable camera found — tried {MAX_CAMERAS} indices × {} formats\n{detail}",
        requests().len()
    ))
}

fn run(pixels: Pixels, tx: mpsc::Sender<UiEvent>) {
    let mut cam = match open_camera() {
        Ok(cam) => cam,
        Err(e) => {
            let _ = tx.send(UiEvent::Failed(e));
            return;
        }
    };

    let mut announced = false;
    let mut decode_failures = 0u32;
    loop {
        let buf = match cam.frame() {
            Ok(buf) => buf,
            Err(e) => {
                let msg = if announced {
                    format!("camera stream stopped: {e}")
                } else {
                    format!("camera stream ended before first frame: {e}")
                };
                let _ = cam.stop_stream();
                let _ = tx.send(UiEvent::Failed(msg));
                return;
            }
        };
        match buf.decode_image::<RgbAFormat>() {
            Ok(img) => {
                decode_failures = 0;
                let (width, height) = img.dimensions();
                pixels.set(width, height, img.into_raw());
                if !announced {
                    announced = true;
                    let _ = tx.send(UiEvent::Ready { width, height });
                }
            }
            Err(_) => {
                decode_failures += 1;
                if decode_failures >= MAX_DECODE_FAILURES {
                    let _ = cam.stop_stream();
                    let _ = tx.send(UiEvent::Failed(
                        "camera produced only undecodable frames".to_string(),
                    ));
                    return;
                }
            }
        }
    }
}
