//! A file played back as a device would deliver it: 20 ms pieces at the pace
//! they would be recorded.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use kjarni_transformers::audio::{AudioLoaderConfig, load_audio};

use super::{Event, Opened, Sink};

/// The rate the file is decoded to before it is resampled for the caller.
const RATE: u32 = 48_000;
/// 20 ms pieces.
const PIECE: usize = RATE as usize / 50;

/// The playback thread; dropping it stops it.
pub(super) struct Player {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub(super) fn open(path: &Path, mut sink: Sink) -> Result<Opened> {
    let config = AudioLoaderConfig {
        target_sample_rate: RATE,
        mono: true,
        normalize: false,
        max_duration_secs: None,
        target_duration_secs: None,
    };
    let audio =
        load_audio(path, &config).map_err(|e| anyhow!("could not read {}: {e}", path.display()))?;
    let samples = audio.samples;
    let stop = Arc::new(AtomicBool::new(false));
    let thread_stop = stop.clone();
    let thread = std::thread::Builder::new()
        .name("kjarni-capture-file".into())
        .spawn(move || {
            let start = Instant::now();
            for (i, piece) in samples.chunks(PIECE).enumerate() {
                // Piece i is complete (i + 1) * 20 ms after the start.
                let due = start + Duration::from_millis(20 * (i as u64 + 1));
                while let Some(wait) = due.checked_duration_since(Instant::now()) {
                    if thread_stop.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(wait.min(Duration::from_millis(10)));
                }
                if thread_stop.load(Ordering::Relaxed) || !sink(Event::Samples(piece.to_vec())) {
                    return;
                }
            }
            sink(Event::Ended);
        })?;
    Ok(Opened {
        stream: Box::new(Player {
            stop,
            thread: Some(thread),
        }),
        rate: RATE,
        name: path.display().to_string(),
    })
}
