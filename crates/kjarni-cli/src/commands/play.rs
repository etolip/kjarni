//! Mono audio to the speakers, a piece at a time, so the first piece plays
//! while the next is made.
//!
//! On Linux, ALSA's library is loaded when playing starts, so the binary
//! needs no audio libraries to build or start; PipeWire and PulseAudio both
//! serve ALSA's `default` device. On macOS and Windows, `cpal` uses
//! CoreAudio and WASAPI.

use anyhow::Result;

/// Audio playing on the default output. [`Player::finish`] waits for the
/// last of it.
pub struct Player {
    inner: platform::Output,
}

impl Player {
    /// Opens the default output for mono audio at `sample_rate`.
    pub fn open(sample_rate: u32) -> Result<Self> {
        Ok(Self {
            inner: platform::Output::open(sample_rate)?,
        })
    }

    /// Queues samples to play after what is queued already.
    pub fn play(&mut self, samples: Vec<f32>) -> Result<()> {
        self.inner.play(samples)
    }

    /// Waits until everything queued has played.
    pub fn finish(self) -> Result<()> {
        self.inner.finish()
    }
}

/// `samples` at `from` Hz resampled to `to` Hz by linear interpolation:
/// enough for speech to a speaker.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let n = (samples.len() as u64 * to as u64 / from as u64) as usize;
    let step = from as f64 / to as f64;
    (0..n)
        .map(|i| {
            let x = i as f64 * step;
            let j = x as usize;
            let t = (x - j as f64) as f32;
            let a = samples[j.min(samples.len() - 1)];
            let b = samples[(j + 1).min(samples.len() - 1)];
            a + (b - a) * t
        })
        .collect()
}

#[cfg(target_os = "linux")]
mod platform {
    use std::ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::sync::mpsc::{Sender, channel};
    use std::thread::JoinHandle;

    use anyhow::{Result, anyhow};
    use libloading::Library;

    const STREAM_PLAYBACK: c_int = 0;
    const FORMAT_FLOAT_LE: c_int = 14;
    const ACCESS_RW_INTERLEAVED: c_int = 3;
    const LATENCY_US: c_uint = 100_000;

    type Pcm = *mut c_void;

    struct Alsa {
        open: unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int,
        set_params: unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
        writei: unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long,
        recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
        drain: unsafe extern "C" fn(Pcm) -> c_int,
        close: unsafe extern "C" fn(Pcm) -> c_int,
        strerror: unsafe extern "C" fn(c_int) -> *const c_char,
        _lib: Library,
    }

    impl Alsa {
        fn load() -> Result<Self> {
            // SAFETY: libasound is a plain C library with no initialisers
            // that depend on the loading program.
            let lib = unsafe { Library::new("libasound.so.2") }.map_err(|e| {
                anyhow!(
                    "could not load ALSA (libasound.so.2), which playing audio needs: {e}. \
                     Install it with your package manager, e.g. libasound2 or alsa-lib, \
                     or write a file with -o."
                )
            })?;
            // SAFETY: each symbol is ALSA's own, with the C signature given
            // in alsa/pcm.h and alsa/error.h.
            unsafe {
                Ok(Self {
                    open: *lib.get(b"snd_pcm_open\0")?,
                    set_params: *lib.get(b"snd_pcm_set_params\0")?,
                    writei: *lib.get(b"snd_pcm_writei\0")?,
                    recover: *lib.get(b"snd_pcm_recover\0")?,
                    drain: *lib.get(b"snd_pcm_drain\0")?,
                    close: *lib.get(b"snd_pcm_close\0")?,
                    strerror: *lib.get(b"snd_strerror\0")?,
                    _lib: lib,
                })
            }
        }

        fn error(&self, code: c_int) -> String {
            // SAFETY: snd_strerror returns a static string for any code.
            unsafe { CStr::from_ptr((self.strerror)(code)) }
                .to_string_lossy()
                .into_owned()
        }
    }

    /// The playing thread and the queue it plays from.
    pub struct Output {
        queue: Option<Sender<Vec<f32>>>,
        thread: Option<JoinHandle<Result<()>>>,
    }

    impl Output {
        pub fn open(rate: u32) -> Result<Self> {
            let (queue, pieces) = channel::<Vec<f32>>();
            let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<Result<()>>(1);
            // The device is opened, written and closed on one thread.
            let thread = std::thread::spawn(move || -> Result<()> {
                let alsa = match Alsa::load() {
                    Ok(alsa) => alsa,
                    Err(e) => {
                        let _ = ready_tx.send(Err(anyhow!("{e:#}")));
                        return Ok(());
                    }
                };
                let mut pcm: Pcm = std::ptr::null_mut();
                // SAFETY: pcm receives a handle on success; the name is a valid C string.
                let rc = unsafe { (alsa.open)(&mut pcm, c"default".as_ptr(), STREAM_PLAYBACK, 0) };
                if rc < 0 {
                    let _ = ready_tx.send(Err(anyhow!(
                        "could not open the speakers: {}",
                        alsa.error(rc)
                    )));
                    return Ok(());
                }
                // SAFETY: pcm is the open handle; ALSA resamples to the device
                // (soft_resample = 1).
                let rc = unsafe {
                    (alsa.set_params)(
                        pcm,
                        FORMAT_FLOAT_LE,
                        ACCESS_RW_INTERLEAVED,
                        1,
                        rate,
                        1,
                        LATENCY_US,
                    )
                };
                if rc < 0 {
                    let _ = ready_tx.send(Err(anyhow!(
                        "the speakers cannot play {rate} Hz mono: {}",
                        alsa.error(rc)
                    )));
                    // SAFETY: pcm is open and closed once.
                    unsafe { (alsa.close)(pcm) };
                    return Ok(());
                }
                let _ = ready_tx.send(Ok(()));
                let mut result = Ok(());
                'pieces: for piece in pieces {
                    let mut rest = &piece[..];
                    while !rest.is_empty() {
                        // SAFETY: rest holds rest.len() mono f32 frames.
                        let n = unsafe {
                            (alsa.writei)(pcm, rest.as_ptr().cast(), rest.len() as c_ulong)
                        };
                        if n < 0 {
                            // An underrun or a suspend: recover and carry on.
                            // SAFETY: pcm is open; n is the error ALSA returned.
                            if unsafe { (alsa.recover)(pcm, n as c_int, 1) } < 0 {
                                result =
                                    Err(anyhow!("playing stopped: {}", alsa.error(n as c_int)));
                                break 'pieces;
                            }
                            continue;
                        }
                        rest = &rest[n as usize..];
                    }
                }
                // SAFETY: pcm is open, drained and closed once.
                unsafe {
                    (alsa.drain)(pcm);
                    (alsa.close)(pcm);
                }
                result
            });
            match ready_rx.recv() {
                Ok(Ok(())) => Ok(Self {
                    queue: Some(queue),
                    thread: Some(thread),
                }),
                Ok(Err(e)) => {
                    let _ = thread.join();
                    Err(e)
                }
                Err(_) => {
                    let _ = thread.join();
                    Err(anyhow!("the audio thread stopped before opening"))
                }
            }
        }

        pub fn play(&mut self, samples: Vec<f32>) -> Result<()> {
            self.queue
                .as_ref()
                .expect("open until finished")
                .send(samples)
                .map_err(|_| anyhow!("playing stopped"))
        }

        pub fn finish(mut self) -> Result<()> {
            drop(self.queue.take());
            match self.thread.take().map(JoinHandle::join) {
                Some(Ok(result)) => result,
                Some(Err(_)) => Err(anyhow!("the audio thread panicked")),
                None => Ok(()),
            }
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod platform {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use anyhow::{Result, anyhow};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, Sample, SampleFormat, SizedSample};

    type Queue = Arc<Mutex<VecDeque<f32>>>;

    /// The open stream and the samples it has still to play.
    pub struct Output {
        _stream: cpal::Stream,
        queue: Queue,
        rate: u32,
        device_rate: u32,
    }

    impl Output {
        pub fn open(rate: u32) -> Result<Self> {
            let device = cpal::default_host()
                .default_output_device()
                .ok_or_else(|| anyhow!("no speakers found; write a file with -o"))?;
            let supported = device.default_output_config()?;
            let channels = supported.channels() as usize;
            let device_rate = supported.sample_rate();
            let config = supported.config();
            let queue: Queue = Arc::new(Mutex::new(VecDeque::new()));
            let stream = match supported.sample_format() {
                SampleFormat::F32 => build::<f32>(&device, config, channels, queue.clone())?,
                SampleFormat::I16 => build::<i16>(&device, config, channels, queue.clone())?,
                SampleFormat::I32 => build::<i32>(&device, config, channels, queue.clone())?,
                SampleFormat::U16 => build::<u16>(&device, config, channels, queue.clone())?,
                other => return Err(anyhow!("the speakers play {other}, which is not supported")),
            };
            stream.play()?;
            Ok(Self {
                _stream: stream,
                queue,
                rate,
                device_rate,
            })
        }

        pub fn play(&mut self, samples: Vec<f32>) -> Result<()> {
            let samples = super::resample(&samples, self.rate, self.device_rate);
            self.queue
                .lock()
                .map_err(|_| anyhow!("playing stopped"))?
                .extend(samples);
            Ok(())
        }

        pub fn finish(self) -> Result<()> {
            while !self
                .queue
                .lock()
                .map_err(|_| anyhow!("playing stopped"))?
                .is_empty()
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            // What the device has buffered already.
            std::thread::sleep(Duration::from_millis(200));
            Ok(())
        }
    }

    /// A stream that plays the queue's mono samples on every channel, and
    /// silence when it is empty.
    fn build<T>(
        device: &cpal::Device,
        config: cpal::StreamConfig,
        channels: usize,
        queue: Queue,
    ) -> Result<cpal::Stream>
    where
        T: SizedSample + FromSample<f32>,
    {
        let stream = device.build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _| {
                let mut queue = queue.lock().expect("queue");
                for frame in data.chunks_mut(channels.max(1)) {
                    let s = queue.pop_front().unwrap_or(0.0);
                    for out in frame.iter_mut() {
                        *out = T::from_sample(s);
                    }
                }
            },
            |e| eprintln!("\nSpeaker error: {e}"),
            None,
        )?;
        Ok(stream)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod platform {
    use anyhow::{Result, anyhow};

    pub struct Output;

    impl Output {
        pub fn open(_rate: u32) -> Result<Self> {
            Err(anyhow!(
                "playing audio is supported on Linux, macOS and Windows; write a file with -o"
            ))
        }

        pub fn play(&mut self, _samples: Vec<f32>) -> Result<()> {
            Ok(())
        }

        pub fn finish(self) -> Result<()> {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampling_keeps_the_length_in_time() {
        let samples: Vec<f32> = (0..2400).map(|i| (i as f32 / 100.0).sin()).collect();
        assert_eq!(resample(&samples, 24_000, 48_000).len(), 4800);
        assert_eq!(resample(&samples, 24_000, 44_100).len(), 4410);
        assert_eq!(resample(&samples, 24_000, 24_000), samples);
        let up = resample(&samples, 24_000, 48_000);
        assert!((up[200] - samples[100]).abs() < 1e-6);
    }
}
