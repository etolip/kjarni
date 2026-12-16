//! Speech-to-text transcription powered by Whisper.
//!
//! # Quick Start
//!
//! ```ignore
//! use kjarni::transcriber::Transcriber;
//!
//! let transcriber = Transcriber::builder("whisper-small")
//!     .language("en")
//!     .build()
//!     .await?;
//!
//! let result = transcriber.transcribe_file("audio.wav")?;
//! println!("{}", result.text);
//! ```

mod aligner;
mod builder;
mod kyutai_engine;
mod live;
mod model;
mod presets;
pub(crate) mod speakers;
mod subtitle;
mod types;
mod validation;
mod windowed;

#[cfg(test)]
mod tests;

// Re-exports
pub use aligner::Aligner;
pub use builder::TranscriberBuilder;
/// File extensions the transcriber reads.
pub use kjarni_transformers::audio::AUDIO_EXTENSIONS;
pub(crate) use live::StreamResampler;
pub use live::{LiveTranscription, LiveWord};
pub use model::Transcriber;
pub(crate) use model::{DIARIZER_SAMPLE_RATE, failed_or_cancelled, resample_linear};
pub use presets::TranscriberPreset;
pub use speakers::Diarizer;
pub use subtitle::{DEFAULT_MAX_LINE_CHARS, DEFAULT_MAX_LINES, segments_to_srt, segments_to_vtt};
pub use types::{
    Task, TranscribeControl, TranscribedToken, TranscriberError, TranscriberResult,
    TranscriptionProgress, TranscriptionProgressCallback, TranscriptionResult,
    TranscriptionSegment, TranscriptionStage, TranscriptionWord,
};
pub(crate) use validation::validate_audio_path;
