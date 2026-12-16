//! macOS and Windows capture through cpal. System audio is an input stream
//! on an output device, which cpal records with WASAPI loopback on Windows
//! and a CoreAudio process tap on macOS (14.2 or newer).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use anyhow::{Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, Sample, SampleFormat, SizedSample};

use super::{Device, Event, Opened, Sink};

fn name_of(device: &cpal::Device) -> Option<String> {
    device.description().ok().map(|d| d.name().to_string())
}

pub(super) fn devices(system: bool) -> Result<Vec<Device>> {
    let host = cpal::default_host();
    let (default, all) = if system {
        (host.default_output_device(), host.output_devices()?)
    } else {
        (host.default_input_device(), host.input_devices()?)
    };
    let default = default.as_ref().and_then(name_of);
    Ok(all
        .filter_map(|d| {
            let description = d.description().ok()?;
            let name = description.name().to_string();
            Some(Device {
                is_default: default.as_deref() == Some(name.as_str()),
                description: description.to_string(),
                name,
            })
        })
        .collect())
}

fn find(system: bool, wanted: Option<&str>) -> Result<cpal::Device> {
    let host = cpal::default_host();
    let what = if system { "output" } else { "microphone" };
    match wanted {
        None if system => host
            .default_output_device()
            .ok_or_else(|| anyhow!("no output device found")),
        None => host
            .default_input_device()
            .ok_or_else(|| anyhow!("no microphone found")),
        Some(wanted) => {
            let wanted_lower = wanted.to_lowercase();
            let mut all = if system {
                host.output_devices()?
            } else {
                host.input_devices()?
            };
            all.find(|d| name_of(d).is_some_and(|n| n.to_lowercase().contains(&wanted_lower)))
                .ok_or_else(|| anyhow!("no {what} named '{wanted}'"))
        }
    }
}

/// The thread that owns the stream; dropping it stops recording.
struct Capture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Opens the stream on a thread of its own and keeps it there: some
/// platforms' streams must stay on the thread that made them.
pub(super) fn open(system: bool, wanted: Option<&str>, _rate: u32, sink: Sink) -> Result<Opened> {
    let wanted = wanted.map(str::to_string);
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<Result<(u32, String)>>(1);
    let thread = std::thread::Builder::new()
        .name("kjarni-capture-device".into())
        .spawn(move || {
            let stream = match start(system, wanted.as_deref(), sink) {
                Ok((stream, rate, name)) => {
                    let _ = ready_tx.send(Ok((rate, name)));
                    stream
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };
            while !thread_stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(20));
            }
            drop(stream);
        })?;
    let (rate, name) = match ready_rx.recv() {
        Ok(Ok(opened)) => opened,
        Ok(Err(e)) => {
            let _ = thread.join();
            return Err(e);
        }
        Err(_) => {
            let _ = thread.join();
            return Err(anyhow!("the capture thread stopped before opening"));
        }
    };
    Ok(Opened {
        stream: Box::new(Capture {
            stop,
            thread: Some(thread),
        }),
        rate,
        name,
    })
}

fn start(system: bool, wanted: Option<&str>, sink: Sink) -> Result<(cpal::Stream, u32, String)> {
    let device = find(system, wanted)?;
    let name = name_of(&device).unwrap_or_else(|| "the default device".into());
    let supported = if system {
        device.default_output_config()?
    } else {
        device.default_input_config()?
    };
    let channels = supported.channels() as usize;
    let rate = supported.sample_rate();
    let config = supported.config();
    let sink = Arc::new(Mutex::new(sink));
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build::<f32>(&device, config, channels, sink)?,
        SampleFormat::I16 => build::<i16>(&device, config, channels, sink)?,
        SampleFormat::I32 => build::<i32>(&device, config, channels, sink)?,
        SampleFormat::U16 => build::<u16>(&device, config, channels, sink)?,
        other => return Err(anyhow!("'{name}' records {other}, which is not supported")),
    };
    stream.play()?;
    Ok((stream, rate, name))
}

/// A stream that averages each frame's channels to mono.
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    channels: usize,
    sink: Arc<Mutex<Sink>>,
) -> Result<cpal::Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let errors = sink.clone();
    let stream = device.build_input_stream::<T, _, _>(
        config,
        move |data: &[T], _| {
            let mono = data
                .chunks(channels.max(1))
                .map(|frame| {
                    frame.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / frame.len() as f32
                })
                .collect();
            if let Ok(mut sink) = sink.lock() {
                sink(Event::Samples(mono));
            }
        },
        move |e| {
            // Glitches and rerouting leave the stream running.
            if matches!(
                e.kind(),
                ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
            ) {
                return;
            }
            if let Ok(mut sink) = errors.lock() {
                sink(Event::Failed(format!("the audio device stopped: {e}")));
            }
        },
        None,
    )?;
    Ok(stream)
}
