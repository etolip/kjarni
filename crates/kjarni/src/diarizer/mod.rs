//! Who speaks when in a recording, without a transcript.
//!
//! ```ignore
//! use kjarni::diarizer::Diarizer;
//!
//! let diarizer = Diarizer::builder().max_speakers(2).build().await?;
//! for turn in diarizer.diarize_file("meeting.wav")?.turns {
//!     println!("{:.2} - {:.2}  Speaker {}", turn.start, turn.end, turn.speaker + 1);
//! }
//! ```
//!
//! The model is Nemotron 3 Diarization, the one
//! [`TranscriberBuilder::speakers`](crate::transcriber::TranscriberBuilder::speakers)
//! uses. It tells up to 8 voices apart.

use std::fmt::Write as _;
use std::path::Path;

use kjarni_transformers::audio::{AudioLoaderConfig, load_audio};
use ndarray::Array2;

pub use crate::transcriber::Diarizer;
use crate::transcriber::speakers::{ACTIVE, keep_speakers};
use crate::transcriber::{
    DIARIZER_SAMPLE_RATE, TranscriberError, TranscriberResult, failed_or_cancelled,
    resample_linear, validate_audio_path,
};

#[cfg(test)]
mod tests;

/// One stretch of speech by one speaker. Two speakers' turns overlap where
/// they talk at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeakerTurn {
    /// Seconds from the start of the recording.
    pub start: f32,
    pub end: f32,
    /// Speakers are numbered from 0 in the order they are first heard.
    pub speaker: usize,
}

/// Who speaks when in a recording.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diarization {
    /// Sorted by start time, then speaker.
    pub turns: Vec<SpeakerTurn>,
    /// How many speakers are heard.
    pub speakers: usize,
    /// The recording's length in seconds.
    pub duration_secs: f32,
}

impl Diarization {
    /// The turns as RTTM, the format NIST's scoring tools, pyannote and
    /// DIHARD read: one `SPEAKER` line a turn, `file_id` naming the
    /// recording, speakers as `speaker_1`, `speaker_2` and so on.
    pub fn to_rttm(&self, file_id: &str) -> String {
        // RTTM fields are separated by spaces, so a file id cannot hold one.
        let file_id: String = file_id
            .chars()
            .map(|c| if c.is_whitespace() { '_' } else { c })
            .collect();
        let mut out = String::new();
        for t in &self.turns {
            let _ = writeln!(
                out,
                "SPEAKER {file_id} 1 {:.3} {:.3} <NA> <NA> speaker_{} <NA> <NA>",
                t.start,
                t.end - t.start,
                t.speaker + 1
            );
        }
        out
    }
}

/// Builds a [`Diarizer`].
#[derive(Debug, Clone, Default)]
pub struct DiarizerBuilder {
    max_speakers: Option<usize>,
    quiet: bool,
}

impl DiarizerBuilder {
    /// Names at most `n` speakers, the ones heard longest. Speech the model
    /// gives to anyone else goes to whichever kept speaker is heard nearest
    /// it in time.
    pub fn max_speakers(mut self, n: usize) -> Self {
        self.max_speakers = Some(n);
        self
    }

    /// No download progress on stderr.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Loads the model, downloading it on first use.
    pub async fn build(self) -> TranscriberResult<Diarizer> {
        if self.max_speakers == Some(0) {
            return Err(TranscriberError::InvalidConfig(
                "max_speakers must be at least 1".into(),
            ));
        }
        let mut diarizer = Diarizer::load(self.quiet).await?;
        diarizer.max_speakers = self.max_speakers;
        Ok(diarizer)
    }
}

impl Diarizer {
    /// A builder for a diarizer of its own.
    pub fn builder() -> DiarizerBuilder {
        DiarizerBuilder::default()
    }

    /// The most speakers it names, if limited.
    pub fn max_speakers(&self) -> Option<usize> {
        self.max_speakers
    }

    /// This diarizer naming at most `n` speakers, or any number for `None`,
    /// sharing its model: one loaded model can serve requests with
    /// different limits.
    pub fn with_max_speakers(&self, n: Option<usize>) -> TranscriberResult<Diarizer> {
        if n == Some(0) {
            return Err(TranscriberError::InvalidConfig(
                "max_speakers must be at least 1".into(),
            ));
        }
        Ok(Diarizer {
            model: self.model.clone(),
            max_speakers: n,
        })
    }

    /// Who speaks when in an audio file (WAV, MP3, FLAC, OGG and the other
    /// formats the transcriber reads).
    pub fn diarize_file(&self, path: impl AsRef<Path>) -> TranscriberResult<Diarization> {
        let path = path.as_ref();
        validate_audio_path(path)?;
        let config = AudioLoaderConfig {
            target_sample_rate: DIARIZER_SAMPLE_RATE,
            mono: true,
            normalize: false,
            max_duration_secs: None,
            target_duration_secs: None,
        };
        let audio = load_audio(path, &config).map_err(TranscriberError::AudioLoadFailed)?;
        self.diarize_audio(&audio.samples, audio.sample_rate)
    }

    /// Who speaks when in mono samples at `sample_rate`.
    pub fn diarize_audio(
        &self,
        samples: &[f32],
        sample_rate: u32,
    ) -> TranscriberResult<Diarization> {
        if sample_rate == 0 {
            return Err(TranscriberError::InvalidConfig(
                "sample_rate must be above 0".into(),
            ));
        }
        let audio = if sample_rate == DIARIZER_SAMPLE_RATE {
            std::borrow::Cow::Borrowed(samples)
        } else {
            std::borrow::Cow::Owned(resample_linear(samples, sample_rate, DIARIZER_SAMPLE_RATE))
        };
        let probs = self
            .model
            .speaker_probabilities(&audio)
            .map_err(failed_or_cancelled)?;
        let probs = match self.max_speakers {
            Some(n) => fold_speakers(probs, n),
            None => probs,
        };
        Ok(diarization(
            &probs,
            samples.len() as f32 / sample_rate as f32,
        ))
    }
}

/// `probs` with only the `n` speakers heard longest. A frame where only a
/// dropped speaker is heard goes to the kept speaker heard in the nearest
/// frame, at the dropped speaker's probability.
fn fold_speakers(probs: Array2<f32>, n: usize) -> Array2<f32> {
    let mut kept = keep_speakers(probs.clone(), n);
    let frames = kept.nrows();
    let loudest = |m: &Array2<f32>, f: usize| {
        m.row(f)
            .iter()
            .enumerate()
            .filter(|(_, p)| **p > ACTIVE)
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
    };
    let orphans: Vec<(usize, f32)> = (0..frames)
        .filter(|&f| loudest(&kept, f).is_none())
        .filter_map(|f| {
            let p = probs
                .row(f)
                .iter()
                .copied()
                .filter(|&p| p > ACTIVE)
                .fold(None, |m: Option<f32>, p| Some(m.map_or(p, |m| m.max(p))))?;
            Some((f, p))
        })
        .collect();
    let mut moves = Vec::with_capacity(orphans.len());
    for (f, p) in orphans {
        let nearest = (1..frames).find_map(|d| {
            let before = f.checked_sub(d).and_then(|b| loudest(&kept, b));
            let after = (f + d < frames).then(|| loudest(&kept, f + d)).flatten();
            before.or(after)
        });
        if let Some(s) = nearest {
            moves.push((f, s, p));
        }
    }
    for (f, s, p) in moves {
        kept[[f, s]] = p;
    }
    kept
}

/// The turns in `probs`, `[frames, speakers]` at 100 frames a second,
/// speakers renumbered in the order they are first heard.
fn diarization(probs: &Array2<f32>, duration_secs: f32) -> Diarization {
    let segments = kjarni_models::models::nemotron_diarization::segments(&probs.view(), ACTIVE);
    let mut order: Vec<usize> = Vec::new();
    let mut turns: Vec<SpeakerTurn> = segments
        .into_iter()
        .map(|s| {
            let speaker = order
                .iter()
                .position(|&o| o == s.speaker)
                .unwrap_or_else(|| {
                    order.push(s.speaker);
                    order.len() - 1
                });
            SpeakerTurn {
                start: s.start,
                end: s.end,
                speaker,
            }
        })
        .collect();
    turns.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.speaker.cmp(&b.speaker)));
    Diarization {
        turns,
        speakers: order.len(),
        duration_secs,
    }
}
