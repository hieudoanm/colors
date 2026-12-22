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
