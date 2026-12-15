//! Types for text to speech.

use std::path::Path;

use thiserror::Error;

use crate::common::KjarniError;

/// Errors that can occur during text to speech.
#[derive(Debug, Error)]
pub enum SpeakerError {
    /// Unknown model name.
    #[error("{0}")]
    UnknownModel(String),

    /// Model incompatible with text to speech.
    #[error("Model '{model}' incompatible for text to speech: {reason}")]
    IncompatibleModel { model: String, reason: String },

    /// A voice the model does not have.
    #[error("No voice '{voice}'. Voices: {available}")]
    UnknownVoice { voice: String, available: String },

    /// A voice in a language Kjarni cannot turn text into phonemes for yet.
    #[error(
        "Voice '{0}' speaks a language Kjarni cannot read text in yet; American (a…) and British (b…) English voices can. Give it phonemes instead."
    )]
    UnsupportedLanguage(String),

    /// A speed of zero, below, or not a number.
    #[error("Speed must be above 0, not {0}")]
    InvalidSpeed(f32),

    /// Nothing to say.
    #[error("Nothing to speak: the text is empty.")]
    EmptyText,

    /// A model folder without the English dictionaries.
    #[error(
        "No English dictionaries in {0}; text needs them, phonemes do not. The kokoro-82m download has them."
    )]
    NoDictionaries(String),

    /// A pronunciation that cannot be used: phonemes with a symbol Kokoro
    /// has no sound for, or a dictionary line that is not a word and how to
    /// read it.
    #[error("{0}")]
    Pronunciation(String),

    /// Loading, downloading or running the model failed.
    #[error(transparent)]
    Kjarni(#[from] KjarniError),

    /// Synthesis failed.
    #[error("{0:#}")]
    Synthesis(#[from] anyhow::Error),

    /// Writing audio failed.
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

/// Result type for text to speech operations.
pub type SpeakerResult<T> = Result<T, SpeakerError>;

/// Mono audio.
#[derive(Debug, Clone, PartialEq)]
pub struct Speech {
    /// Samples in [-1, 1].
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl Speech {
    /// Length in seconds.
    pub fn duration(&self) -> f32 {
        self.samples.len() as f32 / self.sample_rate as f32
    }

    /// A 16-bit PCM WAV file.
    pub fn to_wav(&self) -> Vec<u8> {
        kjarni_transformers::audio::wav_bytes(&self.samples, self.sample_rate)
    }

    /// 16-bit little-endian PCM samples with no header, as OpenAI's `pcm`.
    pub fn to_pcm16(&self) -> Vec<u8> {
        kjarni_transformers::audio::pcm16_bytes(&self.samples)
    }

    /// Writes a 16-bit PCM WAV file.
    pub fn write_wav(&self, path: impl AsRef<Path>) -> SpeakerResult<()> {
        Ok(std::fs::write(path, self.to_wav())?)
    }
}

/// What one call may set differently from the speaker's defaults.
#[derive(Debug, Clone, Default)]
pub struct SpeakOptions {
    /// A voice, such as `af_heart`; several separated by commas are mixed.
    pub voice: Option<String>,
    /// Above 1 speaks faster.
    pub speed: Option<f32>,
}
