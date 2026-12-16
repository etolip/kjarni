//! Word times for Qwen3-ASR, from Qwen3-ForcedAligner.

use std::sync::Arc;

use kjarni_models::models::qwen3_asr::{AlignedWord, Qwen3ForcedAligner, aligns};

use super::types::TranscriptionWord;
use super::{TranscriberError, TranscriberResult};

/// Qwen3-ForcedAligner, which times the words of Qwen3-ASR's transcripts in
/// Chinese, Cantonese, English, French, German, Italian, Portuguese, Russian
/// and Spanish. A transcriber built with word times or speakers loads it
/// itself; one loaded here can be shared by any number of transcribers
/// through [`Transcriber::with_aligner`](super::Transcriber::with_aligner).
#[derive(Clone)]
pub struct Aligner {
    pub(crate) model: Arc<Qwen3ForcedAligner>,
}

impl Aligner {
    /// Loads the aligner, downloading it on first use. It runs on the CPU.
    pub async fn load(quiet: bool) -> TranscriberResult<Self> {
        Qwen3ForcedAligner::from_registry(None, quiet)
            .await
            .map(|m| Self { model: Arc::new(m) })
            .map_err(TranscriberError::ModelLoadFailed)
    }
}

/// The words of `text`, heard in `samples` from `offset` seconds, timed by
/// `aligner`; `None` in a language it does not time.
pub(super) fn time_words(
    aligner: &Qwen3ForcedAligner,
    samples: &[f32],
    text: &str,
    language: Option<&str>,
    offset: f32,
) -> TranscriberResult<Option<Vec<TranscriptionWord>>> {
    if !language.is_some_and(aligns) {
        return Ok(None);
    }
    let words = aligner
        .align(samples, text)
        .map_err(TranscriberError::TranscriptionFailed)?;
    Ok(Some(
        words
            .into_iter()
            .map(|AlignedWord { text, start, end }| TranscriptionWord {
                text,
                start: offset + start,
                end: offset + end,
                speaker: None,
                probability: None,
            })
            .collect(),
    ))
}
