//! Who says each word: the diarizer's speaker probabilities, 100 frames a
//! second, summed over the time a word was spoken.

use std::collections::VecDeque;
use std::sync::Arc;

use kjarni_models::models::nemotron_diarization::{
    DiarizationStream, NemotronDiarizer, StreamSettings,
};
use kjarni_transformers::models::registry::ModelType;
use ndarray::{Array2, s};

use super::live::{LiveWord, StreamResampler};
use super::model::DIARIZER_SAMPLE_RATE;
use super::types::{TranscriptionResult, TranscriptionSegment, TranscriptionWord};
use super::{TranscriberError, TranscriberResult};

/// The speaker model, Nemotron 3 Diarization: who speaks when, on its own
/// with [`Diarizer::diarize_file`] (see [`crate::diarizer`]), or shared by
/// any number of transcribers through
/// [`Transcriber::with_speakers`](super::Transcriber::with_speakers).
#[derive(Clone)]
pub struct Diarizer {
    pub(crate) model: Arc<NemotronDiarizer>,
    /// The most speakers [`Diarizer::diarize_file`] names. A transcriber
    /// takes its own limit.
    pub(crate) max_speakers: Option<usize>,
}

impl Diarizer {
    /// Loads the speaker model, downloading it on first use.
    pub async fn load(quiet: bool) -> TranscriberResult<Self> {
        NemotronDiarizer::from_registry(ModelType::NemotronDiarization, None, quiet)
            .await
            .map(|d| Self {
                model: Arc::new(d),
                max_speakers: None,
            })
            .map_err(TranscriberError::ModelLoadFailed)
    }
}

/// Seconds per frame of the diarizer's probabilities.
const FRAME_SECONDS: f32 = 0.01;

/// A speaker is heard in a frame where their probability is above this, as
/// the diarizer's own segments are cut.
pub(crate) const ACTIVE: f32 = 0.5;

/// The speaker heard from `start` to `end` seconds: the one active in the
/// most of those frames, weighted by probability. A span with no one active,
/// such as a pause Whisper counts into a word, takes the nearest frame where
/// someone is. `None` when no one is active anywhere.
fn speaker_between(probs: &Array2<f32>, start: f32, end: f32) -> Option<usize> {
    let frames = probs.nrows();
    let first = ((start / FRAME_SECONDS).floor().max(0.0) as usize).min(frames);
    let last = ((end / FRAME_SECONDS).ceil().max(0.0) as usize)
        .max(first + 1)
        .min(frames);
    let mut totals = vec![0f32; probs.ncols()];
    for row in probs.slice(s![first..last, ..]).rows() {
        for (t, &p) in totals.iter_mut().zip(row) {
            if p > ACTIVE {
                *t += p;
            }
        }
    }
    let best = totals
        .iter()
        .enumerate()
        .filter(|(_, t)| **t > 0.0)
        .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0)))
        .map(|(i, _)| i);
    best.or_else(|| nearest_active(probs, first, last))
}

/// The speaker most likely in the frame nearest to `first..last` where
/// anyone is active.
fn nearest_active(probs: &Array2<f32>, first: usize, last: usize) -> Option<usize> {
    let frames = probs.nrows();
    let loudest = |f: usize| {
        let row = probs.row(f);
        row.iter()
            .enumerate()
            .filter(|(_, p)| **p > ACTIVE)
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
    };
    (1..=frames).find_map(|d| {
        let before = first.checked_sub(d).and_then(loudest);
        let after = (last + d - 1 < frames)
            .then(|| loudest(last + d - 1))
            .flatten();
        before.or(after)
    })
}

/// Turns shorter than this many words, with the same speaker on both sides,
/// are that speaker's. On three AMI meetings this raised the share of words
/// given the right speaker by 0.3 to 0.9 points; 2 and 4 did no better.
const MIN_TURN_WORDS: usize = 3;

/// Gives a turn of fewer than [`MIN_TURN_WORDS`] words to the speaker before
/// and after it, when that is one speaker: a word or two heard as someone
/// else in the middle of a sentence is far more often the diarizer's
/// mistake than an interjection.
fn smooth_short_turns(words: &mut [&mut TranscriptionWord]) {
    // Each turn as (speaker, first word, word after its last).
    let mut turns: Vec<(Option<usize>, usize, usize)> = Vec::new();
    for i in 0..words.len() {
        let speaker = words[i].speaker;
        match turns.last_mut() {
            Some(turn) if turn.0 == speaker => turn.2 = i + 1,
            _ => turns.push((speaker, i, i + 1)),
        }
        // A short turn is settled once the turn after it has begun.
        while turns.len() >= 3 {
            let n = turns.len();
            let (before, middle, after) = (turns[n - 3], turns[n - 2], turns[n - 1]);
            if before.0 != after.0 || middle.2 - middle.1 >= MIN_TURN_WORDS {
                break;
            }
            for w in &mut words[middle.1..middle.2] {
                w.speaker = before.0;
            }
            turns.truncate(n - 3);
            turns.push((before.0, before.1, after.2));
        }
    }
}

/// `probs` with only the `n` speakers heard longest, the time each is
/// active weighted by probability. The others' columns are cleared, so their
/// words go to whoever is heard nearest them, as a pause does.
pub(crate) fn keep_speakers(mut probs: Array2<f32>, n: usize) -> Array2<f32> {
    let heard: Vec<f32> = probs
        .columns()
        .into_iter()
        .map(|c| c.iter().filter(|&&p| p > ACTIVE).sum())
        .collect();
    let mut order: Vec<usize> = (0..heard.len()).collect();
    order.sort_by(|&a, &b| heard[b].total_cmp(&heard[a]).then(a.cmp(&b)));
    for &dropped in order.iter().skip(n) {
        probs.column_mut(dropped).fill(0.0);
    }
    probs
}

/// Labels `result` with speakers from `probs`, `[frames, speakers]` at 100
/// frames a second: each word, and each segment without words, gets the
/// speaker most likely heard while it was spoken, and a turn of a word or
/// two inside another speaker's goes to that speaker. A segment whose words
/// change speaker is split where they change. Speakers are numbered in the
/// order they are first heard.
pub(super) fn label_speakers(result: &mut TranscriptionResult, probs: &Array2<f32>) {
    for segment in &mut result.segments {
        for word in &mut segment.words {
            word.speaker = speaker_between(probs, word.start, word.end);
        }
    }
    let mut words: Vec<&mut TranscriptionWord> = result
        .segments
        .iter_mut()
        .flat_map(|s| s.words.iter_mut())
        .collect();
    smooth_short_turns(&mut words);

    let mut segments = Vec::with_capacity(result.segments.len());
    for segment in std::mem::take(&mut result.segments) {
        if segment.words.is_empty() {
            let speaker = speaker_between(probs, segment.start, segment.end);
            segments.push(TranscriptionSegment { speaker, ..segment });
            continue;
        }
        let mut runs: Vec<Vec<TranscriptionWord>> = Vec::new();
        for word in segment.words {
            match runs.last_mut() {
                Some(run) if run[0].speaker == word.speaker => run.push(word),
                _ => runs.push(vec![word]),
            }
        }
        let count = runs.len();
        // Text that does not open with a space, as Kyutai's, does not after a split.
        let spaced = segment.text.starts_with(' ');
        for (i, run) in runs.into_iter().enumerate() {
            // The segment's own bounds where it is not split.
            let start = if i == 0 { segment.start } else { run[0].start };
            let end = if i + 1 == count {
                segment.end
            } else {
                run[run.len() - 1].end
            };
            segments.push(TranscriptionSegment {
                start,
                end,
                text: {
                    let text: String = run.iter().map(|w| w.text.as_str()).collect();
                    if spaced {
                        text
                    } else {
                        text.trim_start().to_string()
                    }
                },
                speaker: run[0].speaker,
                words: run,
            });
        }
    }

    // Numbered in order of appearance.
    let mut order: Vec<usize> = Vec::new();
    let mut renumber = |speaker: &mut Option<usize>| {
        if let Some(s) = speaker {
            let index = order.iter().position(|o| o == s).unwrap_or_else(|| {
                order.push(*s);
                order.len() - 1
            });
            *s = index;
        }
    };
    for segment in &mut segments {
        let first = segment.words.first().map(|w| w.speaker);
        for word in &mut segment.words {
            renumber(&mut word.speaker);
        }
        segment.speaker = match first {
            Some(_) => segment.words[0].speaker,
            None => {
                renumber(&mut segment.speaker);
                segment.speaker
            }
        };
    }
    result.segments = segments;
}

/// The longest a live word is taken to last when the word after it has not
/// been heard yet, in seconds. A word is labelled once the diarizer has heard
/// to its end, so this bounds how long the last word before a pause waits.
const LIVE_WORD_SECS: f32 = 0.8;

/// Seconds of speaker probabilities a live session keeps; the words it still
/// holds are far more recent.
const LIVE_KEEP_SECS: f32 = 60.0;

/// The chunk sizes live sessions diarize with: the model card's "low
/// latency" setting, each chunk waiting for 1.04 s of audio.
pub(crate) const LIVE_DIARIZATION: StreamSettings = StreamSettings::LOW_LATENCY;

/// A live word, with its end when the model gave one.
pub(super) struct Timed {
    pub word: LiveWord,
    pub end: Option<f32>,
}

/// Who says each word of a live session: the diarizer streamed the same
/// audio, and a word is labelled once it has been heard to the word's end.
/// Until then the word is not final, even when the transcriber has settled
/// it. A label once given does not change: the diarizer's probabilities for
/// audio it has heard are final.
pub(super) struct LiveSpeakers {
    stream: Option<DiarizationStream>,
    resampler: StreamResampler,
    /// Speaker probabilities from 10 ms frame `base` on.
    probs: Array2<f32>,
    base: usize,
    max_speakers: Option<usize>,
    /// Words the transcriber has settled that are not labelled yet.
    held: VecDeque<Timed>,
    /// The diarizer's speakers in the order the session's words first name
    /// them; a word's speaker is its place here.
    order: Vec<usize>,
}

impl LiveSpeakers {
    pub(super) fn new(
        model: &Arc<NemotronDiarizer>,
        sample_rate: u32,
        max_speakers: Option<usize>,
    ) -> TranscriberResult<Self> {
        let stream = model
            .stream(LIVE_DIARIZATION)
            .map_err(TranscriberError::TranscriptionFailed)?;
        Ok(Self {
            stream: Some(stream),
            resampler: StreamResampler::new(sample_rate, DIARIZER_SAMPLE_RATE),
            probs: Array2::zeros((0, model.max_speakers())),
            base: 0,
            max_speakers,
            held: VecDeque::new(),
            order: Vec::new(),
        })
    }

    /// A session that has heard `probs` and hears nothing more.
    #[cfg(test)]
    fn heard(probs: Array2<f32>, max_speakers: Option<usize>) -> Self {
        let mut speakers = Self {
            stream: None,
            resampler: StreamResampler::new(DIARIZER_SAMPLE_RATE, DIARIZER_SAMPLE_RATE),
            probs: Array2::zeros((0, probs.ncols())),
            base: 0,
            max_speakers,
            held: VecDeque::new(),
            order: Vec::new(),
        };
        speakers.append(probs);
        speakers
    }

    /// Diarizes `samples`, at the session's sample rate.
    pub(super) fn hear(&mut self, samples: &[f32]) -> TranscriberResult<()> {
        let pcm = self.resampler.push(samples);
        let Some(stream) = self.stream.as_mut() else {
            return Ok(());
        };
        let rows = stream
            .push(&pcm)
            .map_err(TranscriberError::TranscriptionFailed)?;
        self.append(rows);
        Ok(())
    }

    /// Diarizes the last of the audio.
    pub(super) fn finish(&mut self) -> TranscriberResult<()> {
        let pcm = self.resampler.finish();
        let Some(mut stream) = self.stream.take() else {
            return Ok(());
        };
        let mut rows = stream
            .push(&pcm)
            .map_err(TranscriberError::TranscriptionFailed)?;
        self.append(std::mem::take(&mut rows));
        let rows = stream
            .finish()
            .map_err(TranscriberError::TranscriptionFailed)?;
        self.append(rows);
        Ok(())
    }

    fn append(&mut self, mut rows: Array2<f32>) {
        if rows.nrows() == 0 {
            return;
        }
        if let Some(n) = self.max_speakers {
            // Speakers are numbered as the diarizer first hears them, so these
            // are the first `n` heard; the others' words go to whoever is
            // heard nearest them, as a pause does.
            let n = n.min(rows.ncols());
            rows.slice_mut(s![.., n..]).fill(0.0);
        }
        self.probs = ndarray::concatenate(ndarray::Axis(0), &[self.probs.view(), rows.view()])
            .expect("same width");
        let keep = (LIVE_KEEP_SECS / FRAME_SECONDS) as usize;
        if self.probs.nrows() > 2 * keep {
            let drop = self.probs.nrows() - keep;
            self.probs = self.probs.slice(s![drop.., ..]).to_owned();
            self.base += drop;
        }
    }

    /// Seconds of audio diarized so far.
    fn heard_secs(&self) -> f32 {
        (self.base + self.probs.nrows()) as f32 * FRAME_SECONDS
    }

    /// The speaker of a word from `start` to `end` seconds, numbered in the
    /// order the session's words first name them.
    fn speaker(&mut self, start: f32, end: f32) -> Option<usize> {
        let offset = self.base as f32 * FRAME_SECONDS;
        let speaker = speaker_between(&self.probs, start - offset, end - offset)?;
        Some(
            self.order
                .iter()
                .position(|&s| s == speaker)
                .unwrap_or_else(|| {
                    self.order.push(speaker);
                    self.order.len() - 1
                }),
        )
    }

    /// The words to give for a push: the held words heard to their end,
    /// final and labelled, then the rest, not final, labelled when heard to
    /// their end. `settled` are the words the transcriber settled with this
    /// push, `tentative` those it may still change. When `finished`, every
    /// word is labelled.
    pub(super) fn label(
        &mut self,
        settled: Vec<Timed>,
        tentative: Vec<Timed>,
        finished: bool,
    ) -> Vec<LiveWord> {
        self.held.extend(settled);
        let heard = if finished {
            f32::INFINITY
        } else {
            self.heard_secs()
        };
        let mut out = Vec::new();
        while let Some(first) = self.held.front() {
            let next = self.held.get(1).or(tentative.first());
            let end = word_end(first, next.map(|w| w.word.start));
            if end > heard {
                break;
            }
            let mut word = self.held.pop_front().expect("a first word").word;
            word.speaker = self.speaker(word.start, end);
            word.is_final = true;
            out.push(word);
        }
        let pending: Vec<(LiveWord, f32)> = {
            let words: Vec<&Timed> = self.held.iter().chain(&tentative).collect();
            words
                .iter()
                .enumerate()
                .map(|(i, timed)| {
                    let next = words.get(i + 1).map(|w| w.word.start);
                    (timed.word.clone(), word_end(timed, next))
                })
                .collect()
        };
        for (mut word, end) in pending {
            word.is_final = false;
            word.speaker = match end <= heard {
                true => self.speaker(word.start, end),
                false => None,
            };
            out.push(word);
        }
        out
    }
}

/// Where a live word ends: where the model said, or else where the next word
/// starts, but no later than [`LIVE_WORD_SECS`] after it began.
fn word_end(word: &Timed, next_start: Option<f32>) -> f32 {
    let start = word.word.start;
    let end = word.end.unwrap_or_else(|| {
        next_start
            .unwrap_or(f32::INFINITY)
            .min(start + LIVE_WORD_SECS)
    });
    end.max(start + FRAME_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f32, end: f32) -> TranscriptionWord {
        TranscriptionWord {
            text: text.into(),
            start,
            end,
            speaker: None,
            probability: None,
        }
    }

    /// Two seconds: speaker 3 for the first, speaker 5 for the second.
    fn two_voices() -> Array2<f32> {
        Array2::from_shape_fn((200, 8), |(f, s)| match (f < 100, s) {
            (true, 3) | (false, 5) => 0.9,
            _ => 0.01,
        })
    }

    fn live(text: &str, start: f32, end: Option<f32>) -> Timed {
        Timed {
            word: LiveWord {
                text: text.into(),
                start,
                is_final: true,
                speaker: None,
            },
            end,
        }
    }

    fn given(words: &[LiveWord]) -> Vec<(&str, bool, Option<usize>)> {
        words
            .iter()
            .map(|w| (w.text.as_str(), w.is_final, w.speaker))
            .collect()
    }

    /// A settled word waits, not final, until the diarizer has heard to its
    /// end: the next word's start, or 0.8 s after its own when no word
    /// follows yet. Speakers are numbered as the words first name them.
    #[test]
    fn a_live_word_is_final_once_heard_to_its_end() {
        // Speaker 3 for the first second, 5 for the second.
        let mut speakers = LiveSpeakers::heard(two_voices().slice(s![..150, ..]).to_owned(), None);
        let words = speakers.label(
            vec![
                live("Ask", 0.2, None),
                live("not", 0.5, None),
                live("Four", 1.1, None),
            ],
            Vec::new(),
            false,
        );
        // "Ask" ends where "not" starts, and "not" where "Four" does, both
        // within the 1.5 s heard. "Four" has no word after it, so it ends at
        // 1.9 s.
        assert_eq!(
            given(&words),
            [
                ("Ask", true, Some(0)),
                ("not", true, Some(0)),
                ("Four", false, None)
            ]
        );
        speakers.append(two_voices().slice(s![150.., ..]).to_owned());
        let words = speakers.label(Vec::new(), Vec::new(), false);
        assert_eq!(given(&words), [("Four", true, Some(1))]);
        assert!(speakers.label(Vec::new(), Vec::new(), false).is_empty());
    }

    /// Words the model may still change get a speaker once heard to their
    /// end, and stay not final; a word with its own end time ends there.
    #[test]
    fn tentative_words_are_labelled_once_heard() {
        let mut speakers = LiveSpeakers::heard(two_voices(), None);
        let words = speakers.label(
            Vec::new(),
            vec![live("score", 1.2, Some(1.5)), live("and", 1.8, Some(2.3))],
            false,
        );
        assert_eq!(
            given(&words),
            [("score", false, Some(0)), ("and", false, None)]
        );
        // Finishing labels every word held, final.
        let words = speakers.label(vec![live("seven", 1.9, None)], Vec::new(), true);
        assert_eq!(given(&words), [("seven", true, Some(0))]);
    }

    /// With a limit, only the speakers the diarizer heard first are named;
    /// the others' words go to whoever is heard nearest them.
    #[test]
    fn a_live_speaker_limit_keeps_the_first_heard() {
        let mut speakers = LiveSpeakers::heard(two_voices(), Some(4));
        let words = speakers.label(
            vec![live("Ask", 0.2, Some(0.6)), live("Four", 1.2, Some(1.6))],
            Vec::new(),
            false,
        );
        assert_eq!(
            given(&words),
            [("Ask", true, Some(0)), ("Four", true, Some(0))]
        );
    }

    #[test]
    fn a_speaker_limit_keeps_the_voices_heard_longest() {
        // Four seconds: speaker 2 for 1.5 s, speaker 6 for 0.5 s, speaker 4
        // for 2 s.
        let probs = Array2::from_shape_fn((400, 8), |(f, s)| match (f, s) {
            (0..150, 2) | (150..200, 6) | (200..400, 4) => 0.9,
            _ => 0.01,
        });
        let kept = keep_speakers(probs.clone(), 2);
        assert!(kept.column(6).iter().all(|&p| p == 0.0));
        assert_eq!(kept.column(2), probs.column(2));
        assert_eq!(kept.column(4), probs.column(4));
        // A limit at or above the voices heard keeps them all.
        let all = keep_speakers(probs.clone(), 3);
        for heard in [2, 4, 6] {
            assert_eq!(all.column(heard), probs.column(heard));
        }
    }

    #[test]
    fn the_words_of_a_dropped_voice_go_to_the_voice_nearest_them() {
        // Speaker 2 to 1.5 s, a half second heard as speaker 6, then speaker
        // 4: the half second is most likely speaker 2 heard as someone else.
        let probs = Array2::from_shape_fn((400, 8), |(f, s)| match (f, s) {
            (0..150, 2) | (150..200, 6) | (200..400, 4) => 0.9,
            _ => 0.01,
        });
        let words = vec![
            word(" One", 0.2, 0.6),
            word(" two", 0.7, 1.2),
            word(" three", 1.3, 1.45),
            word(" four", 1.55, 1.9),
            word(" Five", 2.5, 3.0),
        ];
        let transcript = || TranscriptionResult {
            text: words.iter().map(|w| w.text.as_str()).collect(),
            segments: vec![TranscriptionSegment {
                start: 0.0,
                end: 4.0,
                text: words.iter().map(|w| w.text.as_str()).collect(),
                words: words.clone(),
                speaker: None,
            }],
            language: "en".into(),
            duration_secs: 4.0,
        };
        let speakers = |result: &TranscriptionResult| -> Vec<usize> {
            result
                .segments
                .iter()
                .flat_map(|s| &s.words)
                .map(|w| w.speaker.unwrap())
                .collect()
        };

        let mut all = transcript();
        label_speakers(&mut all, &probs);
        assert_eq!(speakers(&all), [0, 0, 0, 1, 2]);

        let mut two = transcript();
        label_speakers(&mut two, &keep_speakers(probs, 2));
        assert_eq!(speakers(&two), [0, 0, 0, 0, 1]);
    }

    #[test]
    fn a_segment_is_split_where_the_speaker_changes() {
        let mut result = TranscriptionResult {
            text: " Hello there. Hi.".into(),
            segments: vec![TranscriptionSegment {
                start: 0.0,
                end: 2.0,
                text: " Hello there. Hi.".into(),
                words: vec![
                    word(" Hello", 0.1, 0.5),
                    word(" there.", 0.5, 0.95),
                    word(" Hi.", 1.2, 1.6),
                ],
                speaker: None,
            }],
            language: "en".into(),
            duration_secs: 2.0,
        };
        label_speakers(&mut result, &two_voices());
        let got: Vec<_> = result
            .segments
            .iter()
            .map(|s| (s.start, s.end, s.text.as_str(), s.speaker))
            .collect();
        // Speakers 3 and 5 renumbered in order of appearance.
        assert_eq!(
            got,
            vec![
                (0.0, 0.95, " Hello there.", Some(0)),
                (1.2, 2.0, " Hi.", Some(1)),
            ]
        );
        assert_eq!(result.segments[1].words[0].speaker, Some(1));
    }

    #[test]
    fn a_segment_without_words_takes_the_speaker_of_its_span() {
        let mut result = TranscriptionResult {
            text: String::new(),
            segments: vec![
                TranscriptionSegment {
                    start: 1.0,
                    end: 2.0,
                    text: " Later.".into(),
                    ..Default::default()
                },
                TranscriptionSegment {
                    start: 0.0,
                    end: 0.8,
                    text: " First.".into(),
                    ..Default::default()
                },
            ],
            language: "en".into(),
            duration_secs: 2.0,
        };
        label_speakers(&mut result, &two_voices());
        assert_eq!(result.segments[0].speaker, Some(0));
        assert_eq!(result.segments[1].speaker, Some(1));
    }

    #[test]
    fn a_word_shorter_than_a_frame_still_has_a_speaker() {
        assert_eq!(speaker_between(&two_voices(), 1.5, 1.5), Some(5));
        // Past the end: the last voice heard.
        assert_eq!(speaker_between(&two_voices(), 3.0, 3.5), Some(5));
    }

    #[test]
    fn a_pause_counted_into_a_word_does_not_decide_its_speaker() {
        // Speaker 0 to 1.0 s, a pause to 2.0 s in which speaker 1 is
        // slightly more likely, then speaker 1.
        let probs = Array2::from_shape_fn((300, 2), |(f, s)| match (f / 100, s) {
            (0, 0) | (2, 1) => 0.95,
            (1, 1) => 0.3,
            (1, 0) => 0.05,
            _ => 0.01,
        });
        // A word said from 0.7 s, whose end Whisper puts at the next word.
        assert_eq!(speaker_between(&probs, 0.7, 2.0), Some(0));
        // Wholly in the pause: the nearest voice.
        assert_eq!(speaker_between(&probs, 1.1, 1.3), Some(0));
        assert_eq!(speaker_between(&probs, 1.7, 1.9), Some(1));
        assert_eq!(speaker_between(&Array2::zeros((10, 2)), 0.0, 0.05), None);
    }

    #[test]
    fn a_word_or_two_inside_another_turn_is_that_speaker_s() {
        let mut words: Vec<TranscriptionWord> = [0, 0, 1, 0, 0, 1, 1, 1, 0, 2, 2, 2]
            .iter()
            .map(|&s| TranscriptionWord {
                speaker: Some(s),
                ..word(" w", 0.0, 0.1)
            })
            .collect();
        let mut refs: Vec<&mut TranscriptionWord> = words.iter_mut().collect();
        smooth_short_turns(&mut refs);
        let got: Vec<_> = words.iter().map(|w| w.speaker.unwrap()).collect();
        // The lone 1 joins 0's turn; three 1s are a turn; the 0 between 1
        // and 2 has different speakers on each side and stays.
        assert_eq!(got, [0, 0, 0, 0, 0, 1, 1, 1, 0, 2, 2, 2]);
    }
}
