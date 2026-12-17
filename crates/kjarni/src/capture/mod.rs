//! Audio capture: the microphone, what the computer plays, or a file played
//! back as if it were a device, delivered as mono samples at a chosen rate.
//!
//! ```no_run
//! use std::time::Duration;
//! use kjarni::capture::{Capture, CaptureOptions, Read, Source};
//!
//! let capture = Capture::open(CaptureOptions::new(Source::Microphone).sample_rate(16_000))?;
//! loop {
//!     match capture.read(Duration::from_millis(100))? {
//!         Read::Samples(samples) => { /* 16 kHz mono f32 */ }
//!         Read::Nothing => {}
//!         Read::Ended => break,
//!     }
//! }
//! # anyhow::Ok(())
//! ```
//!
//! Each [`Capture`] is its own stream, so the microphone and system audio can
//! be open at once and kept as separate tracks.
//!
//! - Linux: microphones through ALSA (PipeWire and PulseAudio both serve
//!   ALSA's `default`); system audio through the PulseAudio monitor of the
//!   default output, which PipeWire serves too. Both libraries are loaded when
//!   a capture opens, so nothing extra is needed to build or start.
//! - Windows: WASAPI; system audio is loopback recording of an output device.
//! - macOS: CoreAudio; system audio is a process tap on an output device,
//!   which needs macOS 14.2 or newer and the user's permission.

mod file;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(target_os = "macos", target_os = "windows"))]
mod native;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};

use crate::transcriber::StreamResampler;

/// The rate samples are delivered at unless another is asked for.
pub const DEFAULT_SAMPLE_RATE: u32 = 16_000;

/// How much unread audio is kept, in seconds; older samples are dropped.
pub const MAX_UNREAD_SECS: u32 = 600;

/// Where the audio comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A microphone or other input.
    Microphone,
    /// What the computer plays, from an output device.
    SystemAudio,
    /// An audio file (WAV, MP3, FLAC, Ogg) played back at its own pace, as a
    /// device would deliver it. Needs no audio hardware.
    File(PathBuf),
}

/// How to open a [`Capture`].
#[derive(Debug, Clone)]
pub struct CaptureOptions {
    pub source: Source,
    /// The device, by name or part of it; `None` for the system's default.
    /// Ignored for [`Source::File`].
    pub device: Option<String>,
    /// The rate samples are delivered at, resampled from the device's.
    pub sample_rate: u32,
    /// Also write what is captured here, as 16-bit mono WAV at `sample_rate`.
    pub wav_path: Option<PathBuf>,
}

impl CaptureOptions {
    pub fn new(source: Source) -> Self {
        Self {
            source,
            device: None,
            sample_rate: DEFAULT_SAMPLE_RATE,
            wav_path: None,
        }
    }

    pub fn device(mut self, device: impl Into<String>) -> Self {
        self.device = Some(device.into());
        self
    }

    pub fn sample_rate(mut self, rate: u32) -> Self {
        self.sample_rate = rate;
        self
    }

    pub fn wav(mut self, path: impl Into<PathBuf>) -> Self {
        self.wav_path = Some(path.into());
        self
    }
}

/// An audio device that can be captured from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// The name to open it by.
    pub name: String,
    /// A longer description, when the system gives one.
    pub description: String,
    pub is_default: bool,
}

/// The devices `source` can be captured from.
pub fn devices(source: &Source) -> Result<Vec<Device>> {
    match source {
        Source::File(_) => Ok(Vec::new()),
        Source::Microphone => platform::devices(false),
        Source::SystemAudio => platform::devices(true),
    }
}

/// What a [`Capture::read`] found.
#[derive(Debug, Clone, PartialEq)]
pub enum Read {
    /// Mono samples at the capture's rate, everything since the last read.
    Samples(Vec<f32>),
    /// Nothing came before the timeout.
    Nothing,
    /// The source has finished (a file reached its end) and everything it
    /// gave has been read.
    Ended,
}

/// What a device thread hands on: samples at the device's rate, the end of a
/// file, or the error that stopped the device.
pub(crate) enum Event {
    Samples(Vec<f32>),
    Ended,
    Failed(String),
}

/// Takes each event from a device; false once nobody is listening.
pub(crate) type Sink = Box<dyn FnMut(Event) -> bool + Send>;

/// An open device: the platform's stream or thread, the rate it records at
/// and its name. Dropping it stops recording.
pub(crate) struct Opened {
    pub stream: Box<dyn Send>,
    pub rate: u32,
    pub name: String,
}

/// An open capture. Recording stops when it is stopped or dropped.
pub struct Capture {
    shared: Arc<Shared>,
    sample_rate: u32,
    device_name: String,
    /// Declared before `pump`: the device stops first, which ends the pump.
    stream: Option<Box<dyn Send>>,
    pump: Option<JoinHandle<Result<()>>>,
}

#[derive(Default)]
struct Queue {
    samples: VecDeque<f32>,
    /// Samples delivered, read or not.
    captured: u64,
    ended: bool,
    error: Option<String>,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    ready: Condvar,
}

impl Capture {
    /// Opens the source and starts recording. A WAV file that cannot be
    /// created fails with a [`WavError`].
    pub fn open(options: CaptureOptions) -> Result<Self> {
        let device = options.device.as_deref();
        let rate = options.sample_rate;
        Self::open_with(&options, |sink| match &options.source {
            Source::File(path) => file::open(path, sink),
            Source::Microphone => platform::open(false, device, rate, sink),
            Source::SystemAudio => platform::open(true, device, rate, sink),
        })
    }

    /// Starts recording from what `open` opens, which hands its events to
    /// the sink it is given.
    fn open_with(
        options: &CaptureOptions,
        open: impl FnOnce(Sink) -> Result<Opened>,
    ) -> Result<Self> {
        if options.sample_rate == 0 {
            return Err(anyhow!("the sample rate must be above zero"));
        }
        let mut wav = match &options.wav_path {
            Some(path) => Some(create_wav(path, options.sample_rate)?),
            None => None,
        };
        let (tx, rx) = std::sync::mpsc::channel::<Event>();
        let opened = open(sink(tx))?;
        let shared = Arc::new(Shared::default());
        let resampler = StreamResampler::new(opened.rate, options.sample_rate);
        let max_unread = (MAX_UNREAD_SECS as usize) * options.sample_rate as usize;
        let pump = {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name("kjarni-capture".into())
                .spawn(move || pump(rx, resampler, wav.take(), &shared, max_unread))?
        };
        Ok(Self {
            shared,
            sample_rate: options.sample_rate,
            device_name: opened.name,
            stream: Some(opened.stream),
            pump: Some(pump),
        })
    }

    /// The rate samples are delivered at.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// The name of the device being recorded, or the file's path.
    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    /// Seconds delivered so far, read or not.
    pub fn captured_secs(&self) -> f32 {
        let captured = self.shared.queue.lock().expect("capture queue").captured;
        (captured as f64 / self.sample_rate as f64) as f32
    }

    /// Everything captured since the last read, waiting up to `timeout` for
    /// something. Fails once the device has failed or gone away; samples it
    /// gave before that are read first.
    pub fn read(&self, timeout: Duration) -> Result<Read> {
        self.read_with(timeout, usize::MAX)
    }

    /// Like [`read`](Self::read), but takes at most `max` samples; the rest
    /// wait for the next read.
    pub fn read_with(&self, timeout: Duration, max: usize) -> Result<Read> {
        let deadline = Instant::now() + timeout;
        let mut queue = self.shared.queue.lock().expect("capture queue");
        loop {
            if !queue.samples.is_empty() && max > 0 {
                let n = queue.samples.len().min(max);
                return Ok(Read::Samples(queue.samples.drain(..n).collect()));
            }
            if let Some(error) = &queue.error {
                return Err(anyhow!("{error}"));
            }
            if queue.ended {
                return Ok(Read::Ended);
            }
            let now = Instant::now();
            if now >= deadline {
                return Ok(Read::Nothing);
            }
            queue = self
                .shared
                .ready
                .wait_timeout(queue, deadline - now)
                .expect("capture queue")
                .0;
        }
    }

    /// Stops recording and finishes the WAV file, if one is written; fails
    /// with a [`WavError`] if writing it did. Unread samples can still be read afterwards.
    pub fn stop(&mut self) -> Result<()> {
        self.stream.take();
        match self.pump.take() {
            Some(pump) => pump
                .join()
                .map_err(|_| anyhow!("the capture thread panicked"))?,
            None => Ok(()),
        }
    }
}

impl std::fmt::Debug for Capture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capture")
            .field("device_name", &self.device_name)
            .field("sample_rate", &self.sample_rate)
            .finish_non_exhaustive()
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn sink(tx: Sender<Event>) -> Sink {
    Box::new(move |event| tx.send(event).is_ok())
}

type Wav = hound::WavWriter<std::io::BufWriter<std::fs::File>>;

fn create_wav(path: &Path, rate: u32) -> Result<Wav> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    hound::WavWriter::create(path, spec)
        .map_err(|e| WavError(format!("could not create {}: {e}", path.display())).into())
}

/// Creating or writing the WAV file failed, as opposed to the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WavError(pub String);

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WavError {}

/// Resamples what the device gives, writes it to the WAV file and queues it,
/// until the device stops.
fn pump(
    rx: Receiver<Event>,
    mut resampler: StreamResampler,
    mut wav: Option<Wav>,
    shared: &Shared,
    max_unread: usize,
) -> Result<()> {
    let mut wav_error = None;
    let mut deliver = |samples: Vec<f32>, wav: &mut Option<Wav>| {
        if samples.is_empty() {
            return;
        }
        if let Some(writer) = wav.as_mut() {
            for &s in &samples {
                let s = (s.clamp(-1.0, 1.0) * i16::MAX as f32).round() as i16;
                if let Err(e) = writer.write_sample(s) {
                    wav_error = Some(WavError(format!("writing the WAV file failed: {e}")));
                    *wav = None;
                    break;
                }
            }
        }
        let mut queue = shared.queue.lock().expect("capture queue");
        queue.captured += samples.len() as u64;
        queue.samples.extend(samples);
        let over = queue.samples.len().saturating_sub(max_unread);
        queue.samples.drain(..over);
        drop(queue);
        shared.ready.notify_all();
    };
    let mut failed = None;
    for event in rx {
        match event {
            Event::Samples(samples) => deliver(resampler.push(&samples), &mut wav),
            Event::Ended => break,
            Event::Failed(error) => {
                failed = Some(error);
                break;
            }
        }
    }
    deliver(resampler.finish(), &mut wav);
    if let Some(writer) = wav.take()
        && let Err(e) = writer.finalize()
    {
        wav_error.get_or_insert(WavError(format!("finishing the WAV file failed: {e}")));
    }
    let mut queue = shared.queue.lock().expect("capture queue");
    // A file that reached its end, or a capture the caller stopped.
    match failed {
        Some(error) => queue.error = Some(error),
        None => queue.ended = true,
    }
    drop(queue);
    shared.ready.notify_all();
    match wav_error {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use native as platform;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod platform {
    use anyhow::{Result, anyhow};

    use super::{Device, Opened, Sink};

    pub fn devices(_system: bool) -> Result<Vec<Device>> {
        Ok(Vec::new())
    }

    pub fn open(_system: bool, _device: Option<&str>, _rate: u32, _sink: Sink) -> Result<Opened> {
        Err(anyhow!(
            "audio capture is supported on Linux, macOS and Windows"
        ))
    }
}

#[cfg(test)]
mod tests;
