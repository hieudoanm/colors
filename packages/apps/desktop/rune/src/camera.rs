//! Camera capture: a worker thread streams webcam frames into a shared
//! [`Pixels`] handle — `set` wakes the window, so the preview needs no
//! channel polling. Status transitions are reported over a channel.

use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};

use nokhwa::pixel_format::RgbAFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution};
use nokhwa::Camera;
use rune::Pixels;

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 720;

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

fn run(pixels: Pixels, tx: mpsc::Sender<UiEvent>) {
    let mut cam = match Camera::new(
        CameraIndex::Index(0),
        RequestedFormat::new::<RgbAFormat>(RequestedFormatType::HighestResolution(
            Resolution::new(WIDTH, HEIGHT),
        )),
    ) {
        Ok(cam) => cam,
        Err(e) => {
            let _ = tx.send(UiEvent::Failed(format!("failed to open camera: {e}")));
            return;
        }
    };
    if let Err(e) = cam.open_stream() {
        let _ = tx.send(UiEvent::Failed(format!(
            "failed to start camera stream: {e}"
        )));
        return;
    }

    let mut announced = false;
    while let Ok(buf) = cam.frame() {
        let Ok(img) = buf.decode_image::<RgbAFormat>() else {
            continue;
        };
        let (width, height) = img.dimensions();
        pixels.set(width, height, img.into_raw());
        if !announced {
            announced = true;
            let _ = tx.send(UiEvent::Ready { width, height });
        }
    }
    let _ = cam.stop_stream();
    if !announced {
        let _ = tx.send(UiEvent::Failed(
            "camera stream ended before first frame".to_string(),
        ));
    }
}
