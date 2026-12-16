//! Diarizing audio as it arrives, chunk by chunk, as transformers'
//! `Nemotron3DiarizationProcessor` streams it.
//!
//! A chunk runs once its frames and look-ahead have arrived. Its speaker
//! probabilities are then given and never change: later audio only moves
//! the speaker cache that the chunks after it read. Streaming uses the
//! cache sizes of the config's `streaming_config`, smaller chunks than a
//! whole recording, and no look-back, so its probabilities differ a little
//! from [`NemotronDiarizer::speaker_probabilities`] on the same audio.

use std::sync::Arc;

use anyhow::Result;
use kjarni_transformers::audio::{NEMO_HOP, NEMO_N_FFT, NEMO_PREEMPHASIS, nemo_log_mel_frames};
use ndarray::{Array2, Axis, concatenate};

use super::cache::SpeakerCache;
use super::model::NemotronDiarizer;

/// Chunk and look-ahead sizes of a stream, in encoder frames of 80 ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSettings {
    /// Encoder frames each step scores.
    pub chunk_length: usize,
    /// Encoder frames after a chunk that it waits for and attends to.
    pub right_context: usize,
}

impl StreamSettings {
    /// The model card's "low latency" setting: 1.04 s of audio buffered.
    pub const LOW_LATENCY: Self = Self {
        chunk_length: 9,
        right_context: 4,
    };
    /// The model card's "very low latency" setting: 0.64 s.
    pub const VERY_LOW_LATENCY: Self = Self {
        chunk_length: 6,
        right_context: 2,
    };
    /// The model card's "ultra low latency" setting: 0.32 s.
    pub const ULTRA_LOW_LATENCY: Self = Self {
        chunk_length: 3,
        right_context: 1,
    };

    /// Seconds of audio a chunk waits for, itself and its look-ahead, not
    /// counting the time to run it.
    pub fn latency_secs(&self, subsampling_factor: usize) -> f32 {
        ((self.chunk_length + self.right_context) * subsampling_factor * NEMO_HOP) as f32
            / super::SAMPLE_RATE as f32
    }
}

/// A diarization fed 16 kHz mono audio as it arrives, from
/// [`NemotronDiarizer::stream`].
pub struct DiarizationStream {
    model: Arc<NemotronDiarizer>,
    settings: StreamSettings,
    cache: SpeakerCache,
    /// Audio from sample `base` on; earlier samples are no longer needed.
    samples: Vec<f32>,
    base: usize,
    /// Samples pushed so far.
    total: usize,
    /// The first log-mel frame of the next chunk, which is also the number of
    /// 10 ms frames given so far.
    next_frame: usize,
}

impl NemotronDiarizer {
    /// Starts diarizing audio as it arrives.
    pub fn stream(self: &Arc<Self>, settings: StreamSettings) -> Result<DiarizationStream> {
        anyhow::ensure!(
            settings.chunk_length > 0,
            "a stream's chunks need at least one frame"
        );
        let s = &self.config().streaming_config;
        Ok(DiarizationStream {
            cache: self.speaker_cache(s.fifo_length, s.speaker_cache_update_period),
            model: Arc::clone(self),
            settings,
            samples: Vec::new(),
            base: 0,
            total: 0,
            next_frame: 0,
        })
    }
}

impl DiarizationStream {
    /// The stream's chunk sizes.
    pub fn settings(&self) -> StreamSettings {
        self.settings
    }

    /// Seconds of audio whose speaker probabilities have been given.
    pub fn done_secs(&self) -> f32 {
        (self.next_frame * NEMO_HOP) as f32 / super::SAMPLE_RATE as f32
    }

    /// Adds samples and returns the speaker probabilities of the chunks they
    /// complete: `[frames, speakers]`, one row per 10 ms, following on from
    /// the rows given before.
    pub fn push(&mut self, samples: &[f32]) -> Result<Array2<f32>> {
        self.samples.extend_from_slice(samples);
        self.total += samples.len();
        let factor = self.factor();
        let window = (self.settings.chunk_length + self.settings.right_context) * factor;
        let mut out = Vec::new();
        // A frame's window reaches 200 samples past its centre; the samples
        // past that up to the transform's edge have zero weight.
        while self.total >= (self.next_frame + window - 1) * NEMO_HOP + 200 {
            let features = self.features(self.next_frame, window)?;
            let embeds = self.model.embed(&features.view())?;
            let valid = vec![true; embeds.nrows()];
            out.push(self.model.chunk(
                &mut self.cache,
                embeds.view(),
                &valid,
                0,
                self.settings.chunk_length,
            )?);
            self.next_frame += self.settings.chunk_length * factor;
            self.forget();
        }
        self.rows(out)
    }

    /// Ends the stream: the speaker probabilities of the audio after the last
    /// chunk, scored as one chunk with no look-ahead.
    pub fn finish(mut self) -> Result<Array2<f32>> {
        let frames = (self.total / NEMO_HOP).saturating_sub(self.next_frame);
        if frames == 0 {
            return self.rows(Vec::new());
        }
        let factor = self.factor();
        let features = self.features(self.next_frame, frames)?;
        let embeds = self.model.embed(&features.view())?;
        let groups = embeds.nrows();
        let valid: Vec<bool> = (0..groups).map(|g| g * factor < frames).collect();
        let logits = self
            .model
            .chunk(&mut self.cache, embeds.view(), &valid, 0, groups)?;
        let logits = logits.slice(ndarray::s![..frames, ..]).to_owned();
        self.next_frame += frames;
        self.rows(vec![logits])
    }

    fn factor(&self) -> usize {
        self.model.config().audio_config.subsampling_factor
    }

    /// Log-mel frames `first..first + count`, as one pass over all the audio
    /// would give them: the audio pre-emphasized, zero before its start and
    /// after its end.
    fn features(&self, first: usize, count: usize) -> Result<Array2<f32>> {
        let len = (count - 1) * NEMO_HOP + NEMO_N_FFT;
        let origin = (first * NEMO_HOP) as isize - (NEMO_N_FFT / 2) as isize;
        let at = |i: isize| -> f32 {
            if i < 0 || i as usize >= self.total {
                return 0.0;
            }
            self.samples[i as usize - self.base]
        };
        let padded: Vec<f32> = (0..len as isize)
            .map(|j| {
                let i = origin + j;
                match i {
                    0 => at(0),
                    _ if i > 0 && (i as usize) < self.total => at(i) - NEMO_PREEMPHASIS * at(i - 1),
                    _ => 0.0,
                }
            })
            .collect();
        nemo_log_mel_frames(
            &padded,
            count,
            self.model.config().audio_config.num_mel_bins,
        )
    }

    /// Drops the samples no later frame reads: those before the next chunk's
    /// first window, less the one sample its pre-emphasis looks back to.
    fn forget(&mut self) {
        let keep = (self.next_frame * NEMO_HOP).saturating_sub(NEMO_N_FFT / 2 + 1);
        if keep > self.base {
            self.samples.drain(..keep - self.base);
            self.base = keep;
        }
    }

    fn rows(&self, logits: Vec<Array2<f32>>) -> Result<Array2<f32>> {
        if logits.is_empty() {
            return Ok(Array2::zeros((0, self.model.max_speakers())));
        }
        let views: Vec<_> = logits.iter().map(|l| l.view()).collect();
        Ok(concatenate(Axis(0), &views)?.mapv(|x| 1.0 / (1.0 + (-x).exp())))
    }
}
