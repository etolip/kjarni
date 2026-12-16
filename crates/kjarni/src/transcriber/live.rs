//! Transcribing audio as it arrives, such as from a microphone.

use std::sync::Arc;

use kjarni_models::models::kyutai_stt::{KyutaiWord, mimi::SAMPLE_RATE};

use super::kyutai_engine::{KyutaiEngine, KyutaiSession};
use super::windowed::{self, Heard, Windowed};

use super::types::{TranscriberError, TranscriberResult};

/// A word heard in a live transcription.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveWord {
    /// The word, with any punctuation the model wrote after it.
    pub text: String,
    /// When it was spoken, in seconds from the start of the session.
    pub start: f32,
    /// Whether the word stays as it is. A word that is not final may still
    /// change: each push gives the words not yet final again, as they now
    /// stand, in place of those the push before gave.
    pub is_final: bool,
}

impl From<KyutaiWord> for LiveWord {
    fn from(word: KyutaiWord) -> Self {
        Self {
            text: word.text,
            start: word.start as f32,
            is_final: true,
        }
    }
}

impl LiveWord {
    fn heard(word: Heard, is_final: bool) -> Self {
        Self {
            text: word.text,
            start: word.start,
            is_final,
        }
    }
}

/// A transcription fed audio as it arrives, from
/// [`Transcriber::live`](super::Transcriber::live).
///
/// Each [`push`](Self::push) returns the words the audio so far has
/// completed; [`finish`](Self::finish) returns the rest.
///
/// With Kyutai STT, which streams, every word is final when it is given,
/// about half a second behind the speech. Each session is a stream of its own
/// on the transcriber's model: sessions and other jobs on the same
/// transcriber run side by side, stepped together. On the GPU the model has
/// room for a set number of streams, [`TranscriberBuilder::max_streams`](super::TranscriberBuilder::max_streams);
/// starting a session when they are all in use is an error.
///
/// Whisper and Qwen3-ASR hear a whole piece of audio at a time, so the
/// session hears the speech since the last pause again each second. A push
/// gives the words that became final, then the words after them that are not
/// final yet ([`LiveWord::is_final`]); the next push gives those again, as
/// they then stand. At a pause every word becomes final. A push that hears
/// the audio again takes as long as the model needs for it, and silence is
/// not heard at all.
pub struct LiveTranscription {
    inner: Inner,
    resampler: StreamResampler,
    samples_in: u64,
    sample_rate: u32,
}

enum Inner {
    Kyutai(KyutaiSession),
    Windowed(Windowed),
}

impl LiveTranscription {
    pub(super) fn start(engine: &Arc<KyutaiEngine>, sample_rate: u32) -> TranscriberResult<Self> {
        if sample_rate == 0 {
            return Err(TranscriberError::InvalidConfig(
                "the sample rate must be more than 0".into(),
            ));
        }
        let stt = engine
            .session(false)
            .map_err(TranscriberError::TranscriptionFailed)?;
        Ok(Self {
            inner: Inner::Kyutai(stt),
            resampler: StreamResampler::new(sample_rate, SAMPLE_RATE as u32),
            samples_in: 0,
            sample_rate,
        })
    }

    pub(super) fn start_windowed(ear: windowed::Ear, sample_rate: u32) -> TranscriberResult<Self> {
        if sample_rate == 0 {
            return Err(TranscriberError::InvalidConfig(
                "the sample rate must be more than 0".into(),
            ));
        }
        Ok(Self {
            inner: Inner::Windowed(Windowed::new(ear)),
            resampler: StreamResampler::new(sample_rate, windowed::RATE),
            samples_in: 0,
            sample_rate,
        })
    }

    /// Adds mono samples at the session's sample rate, any number at a time,
    /// and returns the words they complete.
    pub fn push(&mut self, samples: &[f32]) -> TranscriberResult<Vec<LiveWord>> {
        self.samples_in += samples.len() as u64;
        let pcm = self.resampler.push(samples);
        match &mut self.inner {
            Inner::Kyutai(stt) => Self::words(stt.push(pcm)),
            Inner::Windowed(w) => {
                let update = w
                    .push(&pcm)
                    .map_err(TranscriberError::TranscriptionFailed)?;
                Ok(update
                    .finals
                    .into_iter()
                    .map(|h| LiveWord::heard(h, true))
                    .chain(
                        update
                            .tentative
                            .into_iter()
                            .map(|h| LiveWord::heard(h, false)),
                    )
                    .collect())
            }
        }
    }

    /// Ends the session: the words still to come after the last of the audio,
    /// all final.
    pub fn finish(mut self) -> TranscriberResult<Vec<LiveWord>> {
        let pcm = self.resampler.finish();
        match &mut self.inner {
            Inner::Kyutai(stt) => Self::words(stt.finish(pcm)),
            Inner::Windowed(w) => {
                let mut finals = w
                    .push(&pcm)
                    .map_err(TranscriberError::TranscriptionFailed)?
                    .finals;
                finals.extend(w.finish().map_err(TranscriberError::TranscriptionFailed)?);
                Ok(finals
                    .into_iter()
                    .map(|h| LiveWord::heard(h, true))
                    .collect())
            }
        }
    }

    /// Seconds of audio pushed so far.
    pub fn duration_secs(&self) -> f32 {
        (self.samples_in as f64 / self.sample_rate as f64) as f32
    }

    fn words(words: anyhow::Result<Vec<KyutaiWord>>) -> TranscriberResult<Vec<LiveWord>> {
        let words = words.map_err(TranscriberError::TranscriptionFailed)?;
        Ok(words.into_iter().map(LiveWord::from).collect())
    }
}

/// Linear resampling of a stream that arrives in pieces: the pieces together
/// give what resampling the whole would.
pub(super) struct StreamResampler {
    from: u64,
    to: u64,
    /// Input not yet used up, starting at input sample `base`.
    pending: Vec<f32>,
    base: u64,
    /// The next output sample to write.
    next: u64,
    total_in: u64,
}

impl StreamResampler {
    pub(super) fn new(from: u32, to: u32) -> Self {
        Self {
            from: from as u64,
            to: to as u64,
            pending: Vec::new(),
            base: 0,
            next: 0,
            total_in: 0,
        }
    }

    pub(super) fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if self.from == self.to {
            return input.to_vec();
        }
        self.total_in += input.len() as u64;
        self.pending.extend_from_slice(input);
        let available = self.base + self.pending.len() as u64;
        let mut out = Vec::new();
        loop {
            // Output sample `next` sits at input position next * from / to.
            let lo = self.next * self.from / self.to;
            if lo + 1 >= available {
                break;
            }
            out.push(self.sample(lo, lo + 1));
            self.next += 1;
        }
        let keep_from = (self.next * self.from / self.to).min(available);
        self.pending.drain(..(keep_from - self.base) as usize);
        self.base = keep_from;
        out
    }

    /// The last output samples, which have no input sample after them.
    pub(super) fn finish(&mut self) -> Vec<f32> {
        if self.from == self.to || self.total_in == 0 {
            return Vec::new();
        }
        let last = self.total_in - 1;
        let total_out = (self.total_in * self.to).div_ceil(self.from);
        let mut out = Vec::new();
        while self.next < total_out {
            let lo = (self.next * self.from / self.to).min(last);
            out.push(self.sample(lo, (lo + 1).min(last)));
            self.next += 1;
        }
        out
    }

    fn sample(&self, lo: u64, hi: u64) -> f32 {
        let a = self.pending[(lo - self.base) as usize];
        let b = self.pending[(hi - self.base) as usize];
        let frac = (self.next * self.from % self.to) as f32 / self.to as f32;
        a + (b - a) * frac
    }
}
