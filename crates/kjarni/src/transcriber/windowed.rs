//! Live transcription with models that hear a whole piece of audio at a time,
//! Whisper and Qwen3-ASR.
//!
//! The session keeps the audio since the last pause and hears it again each
//! time [`STEP_SECS`] more has arrived. A word is final once two passes in a
//! row agree on it, up to it; the words after are tentative. At a pause, one
//! more pass makes every word final and the next speech starts afresh. Speech
//! with no pause is cut at the end of a final word once it runs past
//! [`TRIM_SECS`]. Silence is not heard at all.

use std::sync::Arc;

use anyhow::Result;
use kjarni_models::models::qwen3_asr::{AsrOptions, Qwen3AsrModel};
use kjarni_models::models::whisper::{
    AudioChunk, WHISPER_CHUNK_SAMPLES, WHISPER_SAMPLE_RATE, WhisperModel, WhisperTranscriberConfig,
};
use kjarni_transformers::audio::compute_mel_spectrogram;

/// The rate the audio is heard at.
pub(super) const RATE: u32 = WHISPER_SAMPLE_RATE;
/// New audio that starts another pass.
const STEP_SECS: f32 = 1.0;
/// Silence after speech that ends a piece: every word in it becomes final.
const PAUSE_SECS: f32 = 0.6;
/// Speech without a pause is cut at a final word once it is this long.
const TRIM_SECS: f32 = 15.0;
/// Past this, with no final word to cut at, the words before the last
/// [`FORCE_KEEP_SECS`] are made final anyway. Whisper hears at most 30 s.
const MAX_SECS: f32 = 28.0;
const FORCE_KEEP_SECS: f32 = 5.0;
/// Audio kept before speech starts, so its first sound is not clipped.
const LEAD_SECS: f32 = 0.3;
/// A cut moves to the quietest point this close to a word's end, short of
/// the next word.
const SNAP_SECS: f32 = 0.3;
/// At a pause the piece is heard up to this long after its last speech;
/// the start of whatever follows is left for the next piece.
const TAIL_SECS: f32 = 0.3;
/// A piece with less speech than this is a breath or a knock, and not heard.
const MIN_PIECE_SPEECH_SECS: f32 = 0.25;
/// The language heard in the first pass over this much audio holds for the
/// session; shorter passes each detect it.
const SURE_OF_LANGUAGE_SECS: f32 = 3.0;

/// A word as a pass heard it: seconds from the start of the session.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Heard {
    pub text: String,
    pub start: f32,
    pub end: f32,
}

/// What a push gives: words newly final, then the words that may change.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Update {
    pub finals: Vec<Heard>,
    pub tentative: Vec<Heard>,
}

/// The model and how it is asked.
pub(super) enum Ear {
    Whisper {
        model: Arc<WhisperModel>,
        config: WhisperTranscriberConfig,
    },
    Qwen {
        model: Arc<Qwen3AsrModel>,
        options: AsrOptions,
    },
    /// Hears what a test says it hears, given the samples, their offset and
    /// whether the pass is the last over them.
    #[cfg(test)]
    Script(Box<dyn FnMut(&[f32], f32, bool) -> Vec<Heard> + Send>),
}

impl Ear {
    /// The words in `samples`, which start `offset` seconds into the session.
    /// `last` is the last pass over these samples, whose words all become
    /// final.
    fn hear(&mut self, samples: &[f32], offset: f32, last: bool) -> Result<Vec<Heard>> {
        match self {
            Ear::Whisper { model, config } => {
                // One window, decoded once: words the decoder stops short of
                // are heard again on the next pass. On the last pass they
                // are decoded again from where it stopped, as in a file.
                let n = samples.len().min(WHISPER_CHUNK_SAMPLES);
                let mut window = samples[..n].to_vec();
                window.resize(WHISPER_CHUNK_SAMPLES, 0.0);
                let end = n as f32 / RATE as f32;
                let chunk = AudioChunk {
                    samples: window,
                    start_secs: 0.0,
                    duration_secs: end,
                };
                let mel = compute_mel_spectrogram(&chunk.samples, &model.expected_mel_config())?;
                let encoded = model.encode_mel(&mel)?;
                let mut pass = config.clone();
                if config.language.is_none() {
                    let language = model.detect_language(&encoded)?;
                    if end >= SURE_OF_LANGUAGE_SECS {
                        config.language = Some(language.clone());
                    }
                    pass.language = Some(language);
                }
                pass.timestamps = true;
                pass.word_timestamps = true;
                // Each piece is heard alone, as each window of a file is: the
                // final text before it is not put in the prompt, which can
                // make Whisper leave out a word it heard.
                let mut out = model.decode_chunk(&encoded, &pass, &chunk, None)?;
                if last {
                    pass.prompt = None;
                    model.transcribe_rest(&chunk.samples[..n], &pass, &chunk, &mut out, None)?;
                }
                let mut words: Vec<Heard> = Vec::new();
                for w in out
                    .segments
                    .into_iter()
                    // Text in the padding after the audio is invented.
                    .filter(|s| s.start < end && s.text.trim() != "[BLANK_AUDIO]")
                    .flat_map(|s| s.words)
                    .filter(|w| !w.text.trim().is_empty() && w.start < end)
                {
                    let text = w.text.trim();
                    let end = offset + w.end.min(end);
                    match words.last_mut() {
                        // A piece with no space before it belongs to the
                        // word before, as in "LibriVox.org", except in
                        // scripts written without spaces.
                        Some(last)
                            if !w.text.starts_with(char::is_whitespace)
                                && !text.chars().any(unspaced)
                                && !last.text.chars().any(unspaced) =>
                        {
                            last.text.push_str(text);
                            last.end = end;
                        }
                        _ => words.push(Heard {
                            text: text.to_string(),
                            start: offset + w.start,
                            end,
                        }),
                    }
                }
                Ok(words)
            }
            Ear::Qwen { model, options } => {
                let out = model.transcribe(samples, options)?;
                if options.language.is_none()
                    && samples.len() as f32 >= SURE_OF_LANGUAGE_SECS * RATE as f32
                {
                    options.language = out.language.clone();
                }
                let (from, to) = speech_span(samples).unwrap_or((0, samples.len()));
                Ok(spread(
                    &split_words(&out.text),
                    offset + from as f32 / RATE as f32,
                    offset + to as f32 / RATE as f32,
                ))
            }
            #[cfg(test)]
            Ear::Script(f) => Ok(f(samples, offset, last)),
        }
    }

    /// Whether word times come from the model rather than an estimate.
    fn timed(&self) -> bool {
        !matches!(self, Ear::Qwen { .. })
    }
}

/// Words of a transcript: split at spaces, and each character on its own in
/// scripts written without them.
pub(super) fn split_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for token in text.split_whitespace() {
        if !token.chars().any(unspaced) {
            words.push(token.to_string());
            continue;
        }
        let first = words.len();
        let mut run = String::new();
        for c in token.chars() {
            if unspaced(c) {
                if !run.is_empty() {
                    words.push(std::mem::take(&mut run));
                }
                words.push(c.to_string());
            } else if run.is_empty() && !c.is_alphanumeric() && words.len() > first {
                // Punctuation after a character stays with it.
                words.last_mut().unwrap().push(c);
            } else {
                run.push(c);
            }
        }
        if !run.is_empty() {
            words.push(run);
        }
    }
    words
}

/// Chinese, Japanese and Korean characters, and Thai.
fn unspaced(c: char) -> bool {
    matches!(c as u32,
        0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x0E00..=0x0E7F)
}

/// Words spread over `[start, end]` by their length: Qwen3-ASR does not time
/// its words, so this is where they most likely fall.
pub(super) fn spread(words: &[String], start: f32, end: f32) -> Vec<Heard> {
    let total: usize = words.iter().map(|w| w.chars().count().max(1)).sum();
    let span = (end - start).max(0.0);
    let mut at = 0usize;
    words
        .iter()
        .map(|w| {
            let n = w.chars().count().max(1);
            let a = start + span * at as f32 / total as f32;
            at += n;
            Heard {
                text: w.clone(),
                start: a,
                end: start + span * at as f32 / total as f32,
            }
        })
        .collect()
}

/// A word as compared between passes: lowercase, letters and digits only.
fn key(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// How many words at the start of two passes agree.
pub(super) fn agreed(a: &[Heard], b: &[Heard]) -> usize {
    a.iter()
        .zip(b)
        .take_while(|(x, y)| key(&x.text) == key(&y.text))
        .count()
}

/// How far a word heard again may move between passes: in seconds where
/// words are timed, in words where they are not.
const DRIFT_SECS: f32 = 1.0;
const MAX_SHIFT_WORDS: usize = 3;

/// How many words at the start of `heard` repeat the final words in `done`.
///
/// The last final words are looked for in `heard` by text, near where they
/// were: for timed words, near the last one's start; for untimed ones,
/// ending near the `expect`th word. Without a match, timed words are skipped
/// up to the start of the last final word, and untimed ones up to `expect`.
pub(super) fn skip_done(done: &[Heard], heard: &[Heard], timed: bool, expect: usize) -> usize {
    let Some(last) = done.last() else {
        return 0;
    };
    for k in (1..=done.len().min(3)).rev() {
        let tail: Vec<String> = done[done.len() - k..]
            .iter()
            .map(|w| key(&w.text))
            .collect();
        let near = |end: usize| {
            if timed {
                (heard[end - 1].start - last.start).abs() <= DRIFT_SECS
            } else {
                // Three words in a row are matched anywhere; fewer, near.
                k == 3 || end.abs_diff(expect) <= MAX_SHIFT_WORDS
            }
        };
        let matches = (k..=heard.len()).filter(|&end| {
            near(end)
                && heard[end - k..end]
                    .iter()
                    .zip(&tail)
                    .all(|(w, t)| key(&w.text) == *t)
        });
        // The match nearest where the last final word was.
        let found = if timed {
            matches.min_by(|&a, &b| {
                let d = |end: usize| (heard[end - 1].start - last.start).abs();
                d(a).total_cmp(&d(b))
            })
        } else {
            matches.min_by_key(|&end| end.abs_diff(expect))
        };
        if let Some(end) = found {
            return end;
        }
    }
    if timed {
        return heard
            .iter()
            .take_while(|w| w.start <= last.start + 0.1)
            .count();
    }
    if expect == 0 {
        return 0;
    }
    // By letters: the heard words that spell what is final, which also
    // holds where a pass splits words differently ("librevox" then
    // "librevox.org."). A word only partly final is kept as new.
    let target: usize = done.iter().map(|w| key(&w.text).chars().count()).sum();
    let mut spelled = 0;
    for (i, w) in heard.iter().enumerate() {
        let next = spelled + key(&w.text).chars().count();
        if next > target {
            return i;
        }
        spelled = next;
    }
    heard.len()
}

/// Loudness, frame by frame, to tell speech from silence.
const FRAME: usize = 480; // 30 ms
/// A frame is speech when it is this much louder than the quiet so far
/// (about 12 dB) and above an absolute floor.
const SPEECH_OVER_FLOOR: f32 = 4.0;
const MIN_SPEECH_RMS: f32 = 0.004;
/// Speech needs this many loud frames in a row, so a click is not speech.
const MIN_SPEECH_FRAMES: usize = 3;

/// Tells speech from silence by loudness against the quietest recent level.
#[derive(Debug, Clone)]
pub(super) struct Vad {
    floor: f32,
    run: usize,
    partial: Vec<f32>,
}

impl Default for Vad {
    fn default() -> Self {
        Self {
            floor: MIN_SPEECH_RMS / SPEECH_OVER_FLOOR,
            run: 0,
            partial: Vec::new(),
        }
    }
}

impl Vad {
    /// For each whole frame completed by `samples`, whether it is speech.
    pub(super) fn frames(&mut self, samples: &[f32]) -> Vec<bool> {
        self.partial.extend_from_slice(samples);
        let whole = self.partial.len() / FRAME * FRAME;
        let mut out = Vec::with_capacity(whole / FRAME);
        for frame in self.partial[..whole].chunks(FRAME) {
            let rms = (frame.iter().map(|x| x * x).sum::<f32>() / FRAME as f32).sqrt();
            // The floor follows quiet quickly and loud slowly.
            self.floor = if rms < self.floor {
                rms.max(1e-5)
            } else {
                self.floor * 1.002
            };
            let loud = rms > (self.floor * SPEECH_OVER_FLOOR).max(MIN_SPEECH_RMS);
            self.run = if loud { self.run + 1 } else { 0 };
            out.push(self.run >= MIN_SPEECH_FRAMES);
        }
        self.partial.drain(..whole);
        out
    }
}

/// The first and last sample of speech in `samples`, by loudness alone.
fn speech_span(samples: &[f32]) -> Option<(usize, usize)> {
    let flags = Vad::default().frames(samples);
    let first = flags.iter().position(|&s| s)?;
    let last = flags.iter().rposition(|&s| s)?;
    let lead = MIN_SPEECH_FRAMES - 1;
    Some((
        first.saturating_sub(lead) * FRAME,
        ((last + 1) * FRAME).min(samples.len()),
    ))
}

/// The quietest point of `samples[lo..hi]`, in 10 ms steps; `hi` when the
/// range is shorter than a step.
fn quietest_in(samples: &[f32], lo: usize, hi: usize) -> usize {
    let hi = hi.min(samples.len());
    let step = 160; // 10 ms
    let mut best = (f32::MAX, hi);
    let mut i = lo;
    while i + step <= hi {
        let e: f32 = samples[i..i + step].iter().map(|x| x * x).sum();
        if e < best.0 {
            best = (e, i + step / 2);
        }
        i += step;
    }
    best.1
}

/// Where to cut after a word ending at sample `at`: the quietest point near
/// it, short of the next word, which starts at `next`.
fn cut_point(samples: &[f32], at: usize, next: usize) -> usize {
    let snap = (SNAP_SECS * RATE as f32) as usize;
    quietest_in(
        samples,
        at.saturating_sub(snap),
        (at + snap).min(next.max(at)),
    )
}

/// A live session on Whisper or Qwen3-ASR, fed 16 kHz mono audio.
pub(super) struct Windowed {
    ear: Ear,
    vad: Vad,
    /// Audio since the start of the current piece.
    buf: Vec<f32>,
    /// Where `buf` starts, in samples from the start of the session.
    buf_at: u64,
    /// Whether `buf` holds speech.
    speech: bool,
    /// Silence at the end of `buf`, in frames.
    quiet_frames: usize,
    /// Speech frames in `buf`.
    speech_frames: usize,
    /// Where the last speech frame ends, in samples from the start of the
    /// session.
    speech_end: u64,
    /// Samples the speech detector has judged.
    judged: u64,
    /// Samples since the last pass.
    fresh: usize,
    /// The words of the current piece made final, in order.
    done: Vec<Heard>,
    /// The last final words before a cut, which the next pass may hear
    /// again at its start.
    before_cut: Vec<Heard>,
    /// The words after `done` that the last pass heard.
    last: Vec<Heard>,
    /// Where the last final word given starts.
    final_start: f32,
}

impl Windowed {
    pub(super) fn new(ear: Ear) -> Self {
        Self {
            ear,
            vad: Vad::default(),
            buf: Vec::new(),
            buf_at: 0,
            speech: false,
            quiet_frames: 0,
            speech_frames: 0,
            speech_end: 0,
            judged: 0,
            fresh: 0,
            done: Vec::new(),
            before_cut: Vec::new(),
            last: Vec::new(),
            final_start: 0.0,
        }
    }

    fn secs(samples: usize) -> f32 {
        samples as f32 / RATE as f32
    }

    fn offset(&self) -> f32 {
        self.buf_at as f32 / RATE as f32
    }

    pub(super) fn push(&mut self, samples: &[f32]) -> Result<Update> {
        let mut update = self.take(samples)?;
        self.in_order(&mut update.finals);
        Ok(update)
    }

    /// Final words start no earlier than the final word before them, which
    /// estimated times would not always keep to.
    fn in_order(&mut self, words: &mut [Heard]) {
        for w in words {
            w.start = w.start.max(self.final_start);
            w.end = w.end.max(w.start);
            self.final_start = w.start;
        }
    }

    fn take(&mut self, samples: &[f32]) -> Result<Update> {
        self.buf.extend_from_slice(samples);
        self.fresh += samples.len();
        for speech in self.vad.frames(samples) {
            self.judged += FRAME as u64;
            if speech {
                self.speech = true;
                self.quiet_frames = 0;
                self.speech_frames += 1;
                self.speech_end = self.judged;
            } else {
                self.quiet_frames += 1;
            }
        }
        if !self.speech {
            // Nothing said yet: keep only a little lead-in.
            let keep = (LEAD_SECS * RATE as f32) as usize;
            if self.buf.len() > keep {
                let drop = self.buf.len() - keep;
                self.buf.drain(..drop);
                self.buf_at += drop as u64;
            }
            self.fresh = 0;
            self.speech_frames = 0;
            return Ok(Update::default());
        }
        if Self::secs(self.quiet_frames * FRAME) >= PAUSE_SECS {
            return self.end_piece();
        }
        if Self::secs(self.fresh) < STEP_SECS {
            return Ok(self.unchanged());
        }
        self.fresh = 0;
        let heard = self.hear_buf()?;
        let fresh = self.after_done(heard);
        let n = agreed(&self.last, &fresh);
        let finals: Vec<Heard> = fresh[..n].to_vec();
        self.done.extend(finals.iter().cloned());
        self.last = fresh[n..].to_vec();
        let mut update = Update {
            finals,
            tentative: self.last.clone(),
        };
        self.trim(&mut update);
        Ok(update)
    }

    /// The rest: every word still to come is final.
    pub(super) fn finish(&mut self) -> Result<Vec<Heard>> {
        if !self.speech {
            return Ok(Vec::new());
        }
        let mut finals = self.end_piece()?.finals;
        self.in_order(&mut finals);
        Ok(finals)
    }

    fn unchanged(&self) -> Update {
        Update {
            finals: Vec::new(),
            tentative: self.last.clone(),
        }
    }

    fn hear_buf(&mut self) -> Result<Vec<Heard>> {
        let offset = self.offset();
        self.ear.hear(&self.buf, offset, false)
    }

    /// The words of a pass after those already final in this piece.
    fn after_done(&self, heard: Vec<Heard>) -> Vec<Heard> {
        let skip = if self.done.is_empty() {
            skip_done(&self.before_cut, &heard, self.ear.timed(), 0)
        } else {
            skip_done(&self.done, &heard, self.ear.timed(), self.done.len())
        };
        heard.into_iter().skip(skip).collect()
    }

    /// Hears the piece once more, up to just after its last speech, makes
    /// all of it final and starts afresh.
    fn end_piece(&mut self) -> Result<Update> {
        let mut finals = Vec::new();
        if Self::secs(self.speech_frames * FRAME) >= MIN_PIECE_SPEECH_SECS {
            let tail = (TAIL_SECS * RATE as f32) as u64;
            let upto = (self.speech_end + tail).saturating_sub(self.buf_at) as usize;
            let upto = upto.clamp(1, self.buf.len());
            let offset = self.offset();
            let heard = self.ear.hear(&self.buf[..upto], offset, true)?;
            finals = self.after_done(heard);
        }
        let keep = (LEAD_SECS * RATE as f32) as usize;
        let drop = self.buf.len().saturating_sub(keep);
        self.buf.drain(..drop);
        self.buf_at += drop as u64;
        self.speech = false;
        self.quiet_frames = 0;
        self.speech_frames = 0;
        self.fresh = 0;
        self.done.clear();
        self.before_cut.clear();
        self.last.clear();
        Ok(Update {
            finals,
            tentative: Vec::new(),
        })
    }

    /// Long speech with no pause: cut the piece at the end of a final word.
    fn trim(&mut self, update: &mut Update) {
        let len = Self::secs(self.buf.len());
        if len < TRIM_SECS {
            return;
        }
        let mut cut_at = self.done.last().map(|w| w.end);
        if cut_at.is_none() && len >= MAX_SECS {
            // Nothing agreed for a long time: take what is heard well before
            // the end as final.
            let limit = self.offset() + len - FORCE_KEEP_SECS;
            let n = self.last.iter().take_while(|w| w.end <= limit).count();
            if n > 0 {
                let forced: Vec<Heard> = self.last.drain(..n).collect();
                cut_at = forced.last().map(|w| w.end);
                self.done.extend(forced.iter().cloned());
                update.finals.extend(forced);
                update.tentative = self.last.clone();
            }
        }
        let Some(end) = cut_at else {
            return;
        };
        // The cut stays before the next word heard.
        let sample = |t: f32| ((t - self.offset()) * RATE as f32).max(0.0) as usize;
        let at = sample(end);
        let next = self.last.first().map_or(usize::MAX, |w| sample(w.start));
        let at = cut_point(&self.buf, at, next);
        if at == 0 {
            return;
        }
        let done = std::mem::take(&mut self.done);
        self.before_cut = done[done.len().saturating_sub(3)..].to_vec();
        self.buf.drain(..at);
        self.buf_at += at as u64;
        // The words after the cut are heard again from the new start.
        self.last.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(text: &str, start: f32, end: f32) -> Heard {
        Heard {
            text: text.into(),
            start,
            end,
        }
    }

    #[test]
    fn passes_agree_up_to_the_first_word_that_differs() {
        let a = [h("The", 0.0, 0.2), h("cat", 0.2, 0.5), h("sat", 0.5, 0.8)];
        let b = [
            h("the", 0.0, 0.2),
            h("cat,", 0.2, 0.5),
            h("sap", 0.5, 0.8),
            h("on", 0.8, 1.0),
        ];
        assert_eq!(agreed(&a, &b), 2);
        assert_eq!(agreed(&a, &[]), 0);
    }

    #[test]
    fn words_split_at_spaces_and_at_each_unspaced_character() {
        assert_eq!(split_words("Hello, world."), ["Hello,", "world."]);
        assert_eq!(split_words("会议提前。"), ["会", "议", "提", "前。"]);
        assert_eq!(split_words("GPU会议"), ["GPU", "会", "议"]);
    }

    #[test]
    fn words_are_spread_by_length() {
        let w = spread(&["ab".into(), "abcd".into(), "ab".into()], 1.0, 3.0);
        let times: Vec<(f32, f32)> = w.iter().map(|w| (w.start, w.end)).collect();
        assert_eq!(times, [(1.0, 1.5), (1.5, 2.5), (2.5, 3.0)]);
    }

    fn tone(secs: f32, amp: f32) -> Vec<f32> {
        (0..(secs * RATE as f32) as usize)
            .map(|i| amp * (i as f32 * 0.07).sin())
            .collect()
    }

    #[test]
    fn speech_is_loud_frames_in_a_row_over_the_quiet() {
        let mut vad = Vad::default();
        assert!(vad.frames(&vec![0.0005; 16_000]).iter().all(|s| !s));
        let flags = vad.frames(&tone(0.3, 0.1));
        // Ten frames: the first two make the run, the rest are speech.
        assert_eq!(flags.len(), 10);
        assert_eq!(flags.iter().filter(|&&s| s).count(), 8);
        // A single loud frame is a click, not speech.
        let mut click = vec![0.0005; 480 * 4];
        click.extend(tone(0.03, 0.2));
        click.extend(vec![0.0005; 480 * 4]);
        assert!(Vad::default().frames(&click).iter().all(|s| !s));
    }

    #[test]
    fn the_speech_span_starts_at_the_run_and_ends_after_the_last_loud_frame() {
        let mut audio = vec![0.0; 4800];
        audio.extend(tone(0.48, 0.1));
        audio.extend(vec![0.0; 4800]);
        assert_eq!(speech_span(&audio), Some((4800, 4800 + 7680)));
        assert_eq!(speech_span(&[0.0; 4800]), None);
    }

    #[test]
    fn a_cut_moves_to_the_quietest_point_in_its_range() {
        let mut audio = tone(1.0, 0.1);
        for x in &mut audio[8000..8160] {
            *x = 0.0;
        }
        let at = quietest_in(&audio, 2200, 11_800);
        assert!((8000..8160).contains(&at), "{at}");
        // The silence is past the range: the cut stays inside it.
        let near = quietest_in(&audio, 1200, 2800);
        assert!((1200..=2800).contains(&near), "{near}");
        // Too short a range to measure: its end.
        assert_eq!(quietest_in(&audio, 5000, 5100), 5100);
    }

    #[test]
    fn a_cut_after_a_word_stays_short_of_the_next_word() {
        let mut audio = tone(1.0, 0.1);
        for x in &mut audio[9600..9760] {
            *x = 0.0;
        }
        // The silence is 0.1 s after the word's end, within reach.
        assert!((9600..9760).contains(&cut_point(&audio, 8000, usize::MAX)));
        // The next word starts before it: the cut stays before that start.
        let at = cut_point(&audio, 8000, 8800);
        assert!((3200..=8800).contains(&at), "{at}");
    }

    #[test]
    fn final_words_heard_again_are_found_by_text_though_their_times_move() {
        // The last final word was timed to end late; the next pass times it
        // shorter, and the word after starts before that late end.
        let done = [h("to", 33.73, 33.85), h("the", 33.85, 34.90)];
        let heard = [
            h("to", 33.74, 33.86),
            h("the", 33.86, 34.28),
            h("proposition", 34.28, 35.30),
        ];
        assert_eq!(skip_done(&done, &heard, true, 2), 2);
        // No word matches: skipped up to the last final word's start.
        let other = [
            h("two", 33.74, 33.86),
            h("thee", 33.86, 34.28),
            h("prop", 34.28, 35.3),
        ];
        assert_eq!(skip_done(&done, &other, true, 2), 2);
        assert_eq!(skip_done(&[], &heard, true, 0), 0);
        // The whole pass heard later: found by text, not by time.
        let later: Vec<Heard> = heard
            .iter()
            .map(|w| h(&w.text, w.start + 0.3, w.end + 0.3))
            .collect();
        assert_eq!(skip_done(&done, &later, true, 2), 2);
    }

    #[test]
    fn untimed_words_are_matched_near_their_place_or_by_letters() {
        let w = |t: &str| h(t, 0.0, 0.0);
        // After a cut the last final words open the next pass.
        let before_cut = [w("the"), w("proposition"), w("that")];
        let heard = [w("proposition"), w("that"), w("all"), w("men")];
        assert_eq!(skip_done(&before_cut, &heard, false, 0), 2);
        // A word split differently: the one only partly final stays new.
        let done = [w("please"), w("visit"), w("librevox")];
        let heard = [w("please"), w("visit"), w("librevox.org.")];
        assert_eq!(skip_done(&done, &heard, false, 3), 2);
        // A short match far from its place is not taken: the six letters
        // final are the first six words.
        let done = [w("a"), w("b"), w("that")];
        let heard = [
            w("x"),
            w("y"),
            w("z"),
            w("p"),
            w("q"),
            w("r"),
            w("s"),
            w("that"),
        ];
        assert_eq!(skip_done(&done, &heard, false, 3), 6);
    }

    /// How much audio each pass heard, and whether it was the last pass
    /// over it.
    type Passes = Arc<std::sync::Mutex<Vec<(usize, bool)>>>;

    /// A session whose ear records its passes and hears `words` every time.
    fn scripted(words: &'static [&'static str]) -> (Windowed, Passes) {
        let lens = Passes::default();
        let seen = lens.clone();
        let ear = Ear::Script(Box::new(move |samples, offset, last| {
            seen.lock().unwrap().push((samples.len(), last));
            words
                .iter()
                .enumerate()
                .map(|(i, t)| h(t, offset + 0.1 * i as f32, offset + 0.1 * (i + 1) as f32))
                .collect()
        }));
        (Windowed::new(ear), lens)
    }

    fn feed(session: &mut Windowed, audio: &[f32]) -> Vec<Heard> {
        let mut finals = Vec::new();
        for piece in audio.chunks(1600) {
            finals.extend(session.push(piece).unwrap().finals);
        }
        finals
    }

    #[test]
    fn a_breath_is_not_heard() {
        let (mut session, lens) = scripted(&["Thank", "you."]);
        let mut audio = vec![0.0; 16_000];
        audio.extend(tone(0.15, 0.1));
        audio.extend(vec![0.0; 16_000]);
        assert_eq!(feed(&mut session, &audio), []);
        assert!(lens.lock().unwrap().is_empty());
    }

    #[test]
    fn a_pause_hears_the_piece_up_to_just_after_its_speech() {
        let (mut session, lens) = scripted(&["hello"]);
        let mut audio = vec![0.0; 16_000];
        audio.extend(tone(0.6, 0.1));
        audio.extend(vec![0.0; 16_000]);
        let finals = feed(&mut session, &audio);
        assert_eq!(
            finals.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(),
            ["hello"]
        );
        // Passes while it is spoken, then the last, over the lead-in,
        // speech and tail: the silence after is not heard.
        let lens = lens.lock().unwrap();
        let (n, last) = *lens.last().unwrap();
        assert!(last);
        assert!(lens.len() > 1 && lens[..lens.len() - 1].iter().all(|&(_, last)| !last));
        let heard = n as f32 / RATE as f32;
        let expected = LEAD_SECS + 0.6 + TAIL_SECS;
        assert!((heard - expected).abs() < 0.05, "{heard} vs {expected}");
    }

    #[test]
    fn final_words_keep_their_order_in_time() {
        let (mut session, _) = scripted(&[]);
        let mut first = vec![h("a", 1.0, 1.2), h("b", 1.5, 1.7)];
        session.in_order(&mut first);
        // An estimate moved the next word before the last one.
        let mut next = vec![h("c", 1.4, 1.45), h("d", 1.9, 2.0)];
        session.in_order(&mut next);
        let times: Vec<(f32, f32)> = first
            .iter()
            .chain(&next)
            .map(|w| (w.start, w.end))
            .collect();
        assert_eq!(times, [(1.0, 1.2), (1.5, 1.7), (1.5, 1.5), (1.9, 2.0)]);
    }
}
