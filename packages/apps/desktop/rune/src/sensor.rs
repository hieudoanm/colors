//! Ambient-light-sensor fallback (the "nocamera" technique): on macOS the
//! True Tone light sensor next to the camera can read the colour of an object
//! held against the screen — no camera permission needed. The screen flashes
//! white → black → white through a borderless overlay window; the difference
//! between the lit and dark sensor readings isolates the object's colour.
//!
//! The sensor is read through IOKit's private HID event API (the same calls
//! brightness utilities use) and the screen is flashed with a private
//! DisplayServices brightness boost. Everything is `cfg`-gated to macOS;
//! other platforms get a stub that reports unsupported.

use std::sync::mpsc::{self, Receiver};
use std::thread;

/// A CIE XYZ tristimulus reading in the sensor's own units — the "bounced"
/// light delta between the lit and dark phases, before colour conversion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xyz {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Xyz {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
}

/// One completed white/black/white scan: the mean lit and room readings plus
/// their clamped per-channel difference — everything needed to convert a
/// colour or explain why nothing came back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// Mean XYZ while the screen flashed white (both white phases).
    pub lit: Xyz,
    /// Mean XYZ while the screen was black (room light only).
    pub dark: Xyz,
    /// `lit - dark`, clamped ≥ 0 per channel — the object's bounced light.
    pub delta: Xyz,
}

/// What the fullscreen flash overlay should display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flash {
    Hidden,
    White,
    Black,
}

/// Progress phases reported while a measurement runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Screen is lit — the object is being illuminated.
    Light,
    /// Screen is black — the room's own light is being measured.
    Room,
    /// Screen lit again — second object reading.
    Colour,
    /// Measurement over — hide the overlay.
    Done,
}

/// Messages from the measurement thread.
pub enum SensorMsg {
    Phase(Phase),
    /// The completed scan — colour conversion happens in the caller against
    /// the current [`reference_white`].
    Done(Result<Reading, String>),
}

/// Whether this platform can attempt a light-sensor measurement.
pub fn supported() -> bool {
    cfg!(target_os = "macos")
}

/// A borderless fullscreen overlay used to flash the screen. Must only be
/// created and driven on the main thread (AppKit requirement).
pub struct FlashWindow {
    #[cfg(target_os = "macos")]
    inner: platform::FlashWindow,
    #[cfg(not(target_os = "macos"))]
    _private: (),
}

impl FlashWindow {
    /// Creates the overlay, or `None` off-macOS / off the main thread.
    pub fn new() -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            platform::FlashWindow::new().map(|inner| Self { inner })
        }
        #[cfg(not(target_os = "macos"))]
        {
            None
        }
    }

    /// Shows the overlay in `color`, or hides it for [`Flash::Hidden`].
    pub fn set(&self, color: Flash) {
        #[cfg(target_os = "macos")]
        self.inner.set(color);
        #[cfg(not(target_os = "macos"))]
        let _ = color;
    }
}

/// Spawns a measurement on a worker thread. Phase messages let the caller
/// drive [`FlashWindow`] on the main thread; [`SensorMsg::Done`] carries the
/// scan [`Reading`] or the failure reason.
pub fn measure() -> Receiver<SensorMsg> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        #[cfg(target_os = "macos")]
        let result = platform::measure(|p| {
            let _ = tx.send(SensorMsg::Phase(p));
        });
        #[cfg(not(target_os = "macos"))]
        let result: Result<Reading, String> = Err("light sensor requires macOS".to_string());
        let _ = tx.send(SensorMsg::Phase(Phase::Done));
        let _ = tx.send(SensorMsg::Done(result));
    });
    rx
}

/// The white reference this Mac's measurements normalize against: a stored
/// per-device calibration when present (nocamera's `W` flow), else the
/// shipped M5-Max value.
pub fn reference_white() -> Xyz {
    #[cfg(target_os = "macos")]
    {
        platform::load_reference()
    }
    #[cfg(not(target_os = "macos"))]
    {
        math::REF_WHITE
    }
}

/// Stores a measured white object's XYZ delta as this device's reference —
/// the calibration step that makes SDR flashes accurate.
pub fn set_reference_white(xyz: Xyz) {
    #[cfg(target_os = "macos")]
    platform::save_reference(xyz);
    #[cfg(not(target_os = "macos"))]
    let _ = xyz;
}

/// Pure colour math for the sensor path — kept platform-free so it stays
/// unit-testable. Ported from os6/nocamera.
#[doc(hidden)]
pub mod math {
    use color::{Color, Rgb};

    use super::Xyz;

    /// Shipped reference white: nocamera's M5-Max measurement was
    /// (641.7, 674.2, 712.8) against its Metal HDR flash (~16× SDR white).
    /// Our flash is plain SDR white, so the same near-neutral chromaticity
    /// is scaled down to a typical SDR white-object delta (Y ≈ 40). Real
    /// deltas vary with room light and screen — calibrate per-device with
    /// [`super::set_reference_white`] for accurate colours.
    pub const REF_WHITE: Xyz = Xyz {
        x: 38.1,
        y: 40.0,
        z: 42.3,
    };

    fn gam(v: f64) -> f64 {
        let c = v.clamp(0.0, 1.0);
        if c <= 0.0031308 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    }

    /// Bounced-light XYZ delta → gamma sRGB, normalised so `reference` maps
    /// to display white and overbright input is capped at white.
    pub fn xyz_to_rgb(d: Xyz, reference: Xyz) -> (f64, f64, f64) {
        let mut x = d.x / reference.x * 0.9505;
        let mut y = d.y / reference.y;
        let mut z = d.z / reference.z * 1.089;
        let top = (x / 0.9505).max(y).max(z / 1.089);
        if top > 1.0 {
            x /= top;
            y /= top;
            z /= top;
        }
        (
            gam(3.2406 * x - 1.5372 * y - 0.4986 * z),
            gam(-0.9689 * x + 1.8758 * y + 0.0415 * z),
            gam(0.0557 * x - 0.2040 * y + 1.0570 * z),
        )
    }

    /// XYZ delta → display [`Color`], channels clamped to 0–255.
    pub fn to_color(d: Xyz, reference: Xyz) -> Color {
        let (r, g, b) = xyz_to_rgb(d, reference);
        Color::from_rgb(Rgb {
            r: (r * 255.0).round().clamp(0.0, 255.0) as i32,
            g: (g * 255.0).round().clamp(0.0, 255.0) as i32,
            b: (b * 255.0).round().clamp(0.0, 255.0) as i32,
        })
    }

    /// Whether the delta is strong enough to be a real object rather than
    /// sensor noise — nocamera's 7%-of-reference-Y gate plus a small
    /// absolute floor so a near-zero reference can't admit pure noise.
    pub fn has_signal(d: Xyz, reference: Xyz) -> bool {
        d.y >= reference.y * 0.07 && d.y >= 2.0
    }

    /// Mean of XYZ samples; empty input yields zero.
    pub fn mean(samples: &[Xyz]) -> Xyz {
        let n = samples.len().max(1) as f64;
        Xyz {
            x: samples.iter().map(|v| v.x).sum::<f64>() / n,
            y: samples.iter().map(|v| v.y).sum::<f64>() / n,
            z: samples.iter().map(|v| v.z).sum::<f64>() / n,
        }
    }
}

/// A running measurement owned by the UI state. [`SensorRun::poll`] must be
/// called on the main thread — it drives the AppKit flash overlay there.
pub struct SensorRun {
    events: Receiver<SensorMsg>,
    flash: Option<FlashWindow>,
    /// Latest phase, for the status line.
    pub phase: Phase,
}

impl SensorRun {
    /// Starts a measurement on a worker thread.
    pub fn start() -> Self {
        Self::from_events(measure())
    }

    /// Wraps an existing message channel — used by tests and embedders that
    /// drive the protocol themselves.
    pub fn from_events(events: Receiver<SensorMsg>) -> Self {
        Self {
            events,
            flash: None,
            phase: Phase::Light,
        }
    }

    /// Drains pending messages, applying flash phases. Returns the final
    /// result once [`SensorMsg::Done`] arrives.
    pub fn poll(&mut self) -> Option<Result<Reading, String>> {
        let mut result = None;
        while let Ok(msg) = self.events.try_recv() {
            match msg {
                SensorMsg::Phase(phase) => {
                    self.phase = phase;
                    let flash = match phase {
                        Phase::Light | Phase::Colour => Flash::White,
                        Phase::Room => Flash::Black,
                        Phase::Done => Flash::Hidden,
                    };
                    if self.flash.is_none() && phase != Phase::Done {
                        self.flash = FlashWindow::new();
                    }
                    if let Some(win) = &self.flash {
                        win.set(flash);
                    }
                }
                SensorMsg::Done(res) => result = Some(res),
            }
        }
        result
    }
}

// ---------------------------------------------------------------------------
// Measurement protocol (ported from os6/nocamera):
//   white 550 ms → sample last 200 ms   (object lit by the screen)
//   black 450 ms → sample last 200 ms   (room light only)
//   white 450 ms → sample last 200 ms   (object lit again)
//   bounced = mean(white₁, white₂) − black, clamped ≥ 0 per channel
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::c_void;
    use std::ptr;
    use std::thread;
    use std::time::{Duration, Instant};

    use objc2::rc::Retained;
    use objc2::{MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSBackingStoreType, NSColor, NSScreen, NSScreenSaverWindowLevel, NSWindow,
        NSWindowAnimationBehavior, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use objc2_foundation::{NSNumber, NSString, NSUserDefaults};

    use super::math;
    use super::{Flash, Phase, Reading, Xyz};

    // -- IOKit HID ambient light sensor (private API, read-only) -------------

    type CFTypeRef = *const c_void;
    type CFStringRef = *const c_void;
    type CFNumberRef = *const c_void;
    type CFArrayRef = *const c_void;

    const ALS_EVENT: i64 = 12; // kIOHIDEventTypeAmbientLightSensor
    const K_CF_STRING_UTF8: u32 = 0x0800_0100;
    const K_CF_NUMBER_SINT32: i32 = 3;

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOHIDEventSystemClientCreate(allocator: *const c_void) -> *mut c_void;
        fn IOHIDEventSystemClientCopyServices(client: *mut c_void) -> CFArrayRef;
        fn IOHIDServiceClientCopyEvent(
            service: *mut c_void,
            event_type: i64,
            options: i32,
            timestamp: i64,
        ) -> *mut c_void;
        fn IOHIDEventGetFloatValue(event: *const c_void, field: i32) -> f64;
        fn IOHIDServiceClientSetProperty(
            service: *mut c_void,
            key: CFStringRef,
            value: *const c_void,
        ) -> bool;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(array: CFArrayRef) -> isize;
        fn CFArrayGetValueAtIndex(array: CFArrayRef, index: isize) -> *const c_void;
        fn CFRelease(cf: CFTypeRef);
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const i8,
            encoding: u32,
        ) -> CFStringRef;
        fn CFNumberCreate(alloc: *const c_void, the_type: i32, value: *const c_void)
            -> CFNumberRef;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayIsBuiltin(display: u32) -> u32;
    }

    #[link(name = "DisplayServices", kind = "framework")]
    extern "C" {
        // Modern signature: out-param + status code (same as open.pad's FFI).
        fn DisplayServicesGetBrightness(display: u32, brightness: *mut f32) -> i32;
        fn DisplayServicesSetBrightness(display: u32, value: f32) -> i32;
    }

    /// HID event field for ALS channel `i` (7/8/9 = CIE X/Y/Z).
    const fn als_field(i: i32) -> i32 {
        ((ALS_EVENT as i32) << 16) | i
    }

    struct Sensor {
        service: *mut c_void,
        client: *mut c_void,
        array: CFArrayRef,
    }

    // The service pointer is owned by `array`/`client`, which outlive every
    // use on this worker thread.
    unsafe impl Send for Sensor {}

    impl Drop for Sensor {
        fn drop(&mut self) {
            unsafe {
                CFRelease(self.array);
                CFRelease(self.client as CFTypeRef);
            }
        }
    }

    unsafe fn read_xyz(service: *mut c_void) -> Option<Xyz> {
        let event = IOHIDServiceClientCopyEvent(service, ALS_EVENT, 0, 0);
        if event.is_null() {
            return None;
        }
        let v = Xyz {
            x: IOHIDEventGetFloatValue(event, als_field(7)),
            y: IOHIDEventGetFloatValue(event, als_field(8)),
            z: IOHIDEventGetFloatValue(event, als_field(9)),
        };
        CFRelease(event as CFTypeRef);
        Some(v)
    }

    /// Finds the ambient light sensor, preferring one already reporting
    /// colour (a True Tone sensor reads zero in the dark until lit).
    unsafe fn find_sensor() -> Result<Sensor, String> {
        let client = IOHIDEventSystemClientCreate(ptr::null());
        if client.is_null() {
            return Err("IOHIDEventSystemClientCreate failed".to_string());
        }
        let array = IOHIDEventSystemClientCopyServices(client);
        if array.is_null() {
            CFRelease(client as CFTypeRef);
            return Err("IOHIDEventSystemClientCopyServices failed".to_string());
        }

        // Ask for a 20 ms report interval like nocamera does; best-effort.
        let key =
            CFStringCreateWithCString(ptr::null(), c"ReportInterval".as_ptr(), K_CF_STRING_UTF8);
        let mut interval_value = 20_000i32;
        let interval = CFNumberCreate(
            ptr::null(),
            K_CF_NUMBER_SINT32,
            &mut interval_value as *mut i32 as *const c_void,
        );

        let count = CFArrayGetCount(array);
        let mut services: Vec<*mut c_void> = Vec::new();
        for i in 0..count {
            let s = CFArrayGetValueAtIndex(array, i) as *mut c_void;
            if s.is_null() {
                continue;
            }
            if !key.is_null() && !interval.is_null() {
                IOHIDServiceClientSetProperty(s, key, interval);
            }
            let probe = IOHIDServiceClientCopyEvent(s, ALS_EVENT, 0, 0);
            if !probe.is_null() {
                CFRelease(probe as CFTypeRef);
                services.push(s);
            }
        }
        CFRelease(key as CFTypeRef);
        CFRelease(interval as CFTypeRef);

        // In a dark room the sensor reads zero until the screen lights up, so
        // retry briefly for a non-zero XYZ reading before settling.
        let mut found = None;
        'retry: for _ in 0..15 {
            for &s in &services {
                if let Some(v) = read_xyz(s) {
                    if v.x + v.y + v.z > 0.0 {
                        found = Some(s);
                        break 'retry;
                    }
                }
            }
            thread::sleep(Duration::from_millis(40));
        }
        let service = found.or_else(|| services.first().copied());
        debug_log(&format!(
            "find_sensor candidates={} chosen={}",
            services.len(),
            service.is_some()
        ));
        match service {
            Some(service) => Ok(Sensor {
                service,
                client,
                array,
            }),
            None => {
                CFRelease(array);
                CFRelease(client as CFTypeRef);
                Err(
                    "no ambient light sensor found — this needs a MacBook with True Tone \
                     (MacBook Pro 2018+, MacBook Air 2019+)"
                        .to_string(),
                )
            }
        }
    }

    // -- Colour math lives in `super::math` (platform-free, unit-tested) ------

    /// Sample XYZ for `ms` milliseconds, one read per ~20 ms report tick.
    unsafe fn sample_for(sensor: &Sensor, ms: u64) -> Vec<Xyz> {
        let deadline = Instant::now() + Duration::from_millis(ms);
        let mut out = Vec::new();
        while Instant::now() < deadline {
            if let Some(v) = read_xyz(sensor.service) {
                out.push(v);
            }
            thread::sleep(Duration::from_millis(20));
        }
        out
    }

    /// Appends one diagnostic line per scan phase to a temp log — lets a
    /// failed measurement be inspected after the fact (`$TMPDIR/
    /// colors-vision-sensor.log`).
    fn debug_log(line: &str) {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::temp_dir().join("colors-vision-sensor.log"))
        {
            let _ = writeln!(f, "{} {}", chrono_free_timestamp(), line);
        }
    }

    /// Seconds since an arbitrary epoch — no chrono dependency needed.
    fn chrono_free_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// (phase, settle ms, sample ms) — the last `sample` ms of each step are
    /// read, letting the sensor settle after each brightness change.
    const STEPS: [(Phase, u64, u64); 3] = [
        (Phase::Light, 350, 200),
        (Phase::Room, 250, 200),
        (Phase::Colour, 250, 200),
    ];

    /// Runs the white/black/white scan and returns the lit/room/delta XYZ
    /// readings — colour conversion and the signal gate happen in the caller
    /// against the device's reference white. `on_phase` fires on this worker
    /// thread — callers must only forward it over a channel.
    pub fn measure(on_phase: impl Fn(Phase) + Send) -> Result<Reading, String> {
        unsafe {
            let sensor = find_sensor()?;
            let display = CGMainDisplayID();
            let mut previous = 0.5f32;
            // Non-fatal if the query is refused — we just won't restore it.
            let has_previous =
                DisplayServicesGetBrightness(display, &mut previous) == 0 && previous.is_finite();
            // Max brightness gives the screen the most light to bounce; the
            // user's setting is restored afterwards. Non-fatal if refused.
            DisplayServicesSetBrightness(display, 1.0);

            let mut whites: Vec<Xyz> = Vec::new();
            let mut room: Vec<Xyz> = Vec::new();
            let mut result = Ok(());
            for (i, (phase, settle, sample)) in STEPS.iter().enumerate() {
                on_phase(*phase);
                thread::sleep(Duration::from_millis(*settle));
                let samples = sample_for(&sensor, *sample);
                if samples.is_empty() {
                    result = Err("light sensor stopped reporting".to_string());
                    break;
                }
                let mean = math::mean(&samples);
                debug_log(&format!(
                    "phase {:?} n={} mean=({:.2},{:.2},{:.2}) first=({:.2},{:.2},{:.2}) last=({:.2},{:.2},{:.2})",
                    phase,
                    samples.len(),
                    mean.x, mean.y, mean.z,
                    samples[0].x, samples[0].y, samples[0].z,
                    samples[samples.len() - 1].x,
                    samples[samples.len() - 1].y,
                    samples[samples.len() - 1].z,
                ));
                match i {
                    0 | 2 => whites.push(mean),
                    _ => room.push(mean),
                }
            }
            on_phase(Phase::Done);

            if has_previous {
                DisplayServicesSetBrightness(display, previous);
            }
            drop(sensor);

            result?;
            let lit = math::mean(&whites);
            let dark = room[0];
            let reading = Reading {
                lit,
                dark,
                delta: Xyz {
                    x: (lit.x - dark.x).max(0.0),
                    y: (lit.y - dark.y).max(0.0),
                    z: (lit.z - dark.z).max(0.0),
                },
            };
            debug_log(&format!(
                "done lit=({:.2},{:.2},{:.2}) dark=({:.2},{:.2},{:.2}) delta=({:.2},{:.2},{:.2})",
                lit.x,
                lit.y,
                lit.z,
                dark.x,
                dark.y,
                dark.z,
                reading.delta.x,
                reading.delta.y,
                reading.delta.z,
            ));
            Ok(reading)
        }
    }

    // -- Per-device white reference (NSUserDefaults, like nocamera's `W`) -----

    const REF_KEY: &str = "ColorsVisionReferenceWhite";

    /// Loads the stored white reference as "x,y,z", falling back to the
    /// shipped value when absent or malformed.
    pub fn load_reference() -> Xyz {
        let defaults = NSUserDefaults::standardUserDefaults();
        let key = NSString::from_str(REF_KEY);
        let Some(raw) = defaults
            .objectForKey(key.as_ref())
            .and_then(|v| v.downcast_ref::<NSString>().map(|s| s.to_string()))
        else {
            return math::REF_WHITE;
        };
        let parts: Vec<f64> = raw
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect();
        if parts.len() == 3 {
            Xyz {
                x: parts[0],
                y: parts[1],
                z: parts[2],
            }
        } else {
            math::REF_WHITE
        }
    }

    /// Persists a measured white delta as "x,y,z".
    pub fn save_reference(xyz: Xyz) {
        let value = NSString::from_str(&format!("{},{},{}", xyz.x, xyz.y, xyz.z));
        let key = NSString::from_str(REF_KEY);
        // SAFETY: called on a worker thread; NSUserDefaults is thread-safe.
        unsafe {
            NSUserDefaults::standardUserDefaults().setObject_forKey(Some(&value), key.as_ref());
        }
    }

    // -- Flash overlay window --------------------------------------------------

    /// Borderless, screen-saver-level, click-through window covering the
    /// built-in display. Created once and reused across measurements.
    pub struct FlashWindow {
        win: Retained<NSWindow>,
    }

    impl FlashWindow {
        pub fn new() -> Option<Self> {
            let mtm = MainThreadMarker::new()?;
            let screen = builtin_screen(mtm).or_else(|| NSScreen::mainScreen(mtm))?;
            let frame = screen.frame();
            // SAFETY: standard NSWindow init on the main thread; the class
            // cluster is MainThreadOnly and `mtm` proves we're on it.
            let win = unsafe {
                NSWindow::initWithContentRect_styleMask_backing_defer(
                    NSWindow::alloc(mtm),
                    frame,
                    NSWindowStyleMask::Borderless,
                    NSBackingStoreType::Buffered,
                    false,
                )
            };
            win.setLevel(NSScreenSaverWindowLevel);
            win.setOpaque(true);
            win.setHasShadow(false);
            win.setIgnoresMouseEvents(true);
            win.setAnimationBehavior(NSWindowAnimationBehavior::None);
            win.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle
                    | NSWindowCollectionBehavior::FullScreenNone,
            );
            // SAFETY: main thread, window still owned by `self`.
            unsafe { win.setReleasedWhenClosed(false) };
            Some(Self { win })
        }

        /// White or black fullscreen flash; hidden for [`Flash::Hidden`].
        pub fn set(&self, color: Flash) {
            match color {
                Flash::Hidden => self.win.orderOut(None),
                Flash::White | Flash::Black => {
                    let (r, g, b) = match color {
                        Flash::White => (1.0, 1.0, 1.0),
                        _ => (0.0, 0.0, 0.0),
                    };
                    let c = NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0);
                    self.win.setBackgroundColor(Some(&c));
                    self.win.orderFrontRegardless();
                }
            }
        }
    }

    /// The built-in display — the ALS sensor lives next to its camera, so the
    /// flash must cover that screen, not an external monitor.
    fn builtin_screen(mtm: MainThreadMarker) -> Option<Retained<NSScreen>> {
        let screens = NSScreen::screens(mtm);
        let key = NSString::from_str("NSScreenNumber");
        screens
            .iter()
            .find(|screen| {
                let desc = screen.deviceDescription();
                let Some(num) = desc
                    .objectForKey(key.as_ref())
                    .and_then(|v| v.downcast_ref::<NSNumber>().map(|n| n.unsignedIntValue()))
                else {
                    return false;
                };
                // SAFETY: CGDisplayIsBuiltin is a pure query.
                unsafe { CGDisplayIsBuiltin(num) != 0 }
            })
            .or_else(|| NSScreen::mainScreen(mtm))
    }
}
