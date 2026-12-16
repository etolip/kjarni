//! Qwen3-ForcedAligner: when each word of a known transcript is spoken.
//!
//! The aligner is Qwen3-ASR's network with a classifier in place of the
//! vocabulary head. It reads the audio, then the transcript's words, each
//! followed by two `<timestamp>` tokens, and at each `<timestamp>` it names a
//! class: the word's start, then its end, in steps of
//! `timestamp_segment_time` milliseconds. One pass gives every word's times.
//!
//! Words are split as transformers' `Qwen3ASRProcessor` splits them for the
//! aligner, and times are repaired as its `decode_forced_alignment` repairs
//! them. Japanese and Korean, which it splits with dictionary tokenizers, are
//! not aligned here.

#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

#[cfg(not(target_arch = "wasm32"))]
use super::model::Qwen3AsrModel;

/// The languages the aligner was trained on, by the names Qwen3-ASR gives
/// them, less Japanese and Korean.
pub const ALIGNER_LANGUAGES: [&str; 9] = [
    "Chinese",
    "English",
    "Cantonese",
    "French",
    "German",
    "Italian",
    "Portuguese",
    "Russian",
    "Spanish",
];

/// Whether the aligner times words in `language`, a name as Qwen3-ASR gives it.
pub fn aligns(language: &str) -> bool {
    ALIGNER_LANGUAGES
        .iter()
        .any(|l| l.eq_ignore_ascii_case(language))
}

/// A word of the transcript and when it is spoken.
#[derive(Debug, Clone, PartialEq)]
pub struct AlignedWord {
    /// The word as written in the transcript, with the space before it (none
    /// for the first) and its punctuation, so the words joined are the text.
    pub text: String,
    /// Start in seconds.
    pub start: f32,
    /// End in seconds.
    pub end: f32,
}

/// A CJK ideograph, which the aligner times on its own.
fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x4E00..=0x9FFF
        | 0x3400..=0x4DBF
        | 0x20000..=0x2A6DF
        | 0x2A700..=0x2B73F
        | 0x2B740..=0x2B81F
        | 0x2B820..=0x2CEAF
        | 0xF900..=0xFAFF
        | 0x2F800..=0x2FA1F)
}

/// A character the aligner reads: a letter, a number or an apostrophe.
/// Punctuation and combining marks are dropped.
fn is_kept(c: char) -> bool {
    c == '\''
        || is_cjk(c)
        || matches!(
            c.general_category_group(),
            GeneralCategoryGroup::Letter | GeneralCategoryGroup::Number
        )
}

/// A word as the aligner reads it, and where it sits in the transcript.
#[derive(Debug, Clone, PartialEq)]
pub struct AlignerWord {
    /// The kept characters, as the aligner is given them.
    pub text: String,
    /// The byte range of the transcript this word is written in: from the end
    /// of the word before (or the start) to the end of this one, so the
    /// ranges cover the transcript.
    pub span: std::ops::Range<usize>,
}

/// Splits `text` into the words the aligner times: each CJK ideograph alone,
/// other runs of kept characters between spaces and ideographs together.
/// Punctuation joins the word it is written against, the one before it when
/// there is one.
pub fn split_words(text: &str) -> Vec<AlignerWord> {
    // The aligner's words, each with the range from its first kept character
    // to just after its last. Punctuation inside a word is skipped, not a
    // break: "U.S." is one word, "US".
    let mut words: Vec<AlignerWord> = Vec::new();
    let mut current: Option<AlignerWord> = None;
    for (at, c) in text.char_indices() {
        let next = at + c.len_utf8();
        if is_cjk(c) {
            words.extend(current.take());
            words.push(AlignerWord {
                text: c.to_string(),
                span: at..next,
            });
        } else if c.is_whitespace() {
            words.extend(current.take());
        } else if is_kept(c) {
            match &mut current {
                Some(word) => {
                    word.text.push(c);
                    word.span.end = next;
                }
                None => {
                    current = Some(AlignerWord {
                        text: c.to_string(),
                        span: at..next,
                    })
                }
            }
        }
    }
    words.extend(current);

    // Widen the ranges to cover the text: a word takes the punctuation right
    // after it, up to a space or the next word; what follows a space goes
    // with the next word; the last word runs to the end.
    let n = words.len();
    let mut start = 0;
    for (i, word) in words.iter_mut().enumerate() {
        let mut end = word.span.end;
        if i + 1 == n {
            end = text.len();
        } else {
            for c in text[end..].chars() {
                if c.is_whitespace() || is_kept(c) {
                    break;
                }
                end += c.len_utf8();
            }
        }
        word.span = start..end;
        start = end;
    }
    words
}

/// Makes the predicted times run forward, as transformers'
/// `_fix_timestamps` does: the longest run that never goes back stays, a gap
/// of one or two out-of-order times takes its nearer neighbour's, and a longer
/// gap is spread evenly between its neighbours.
pub fn fix_timestamps(raw: &[f32]) -> Vec<i64> {
    let n = raw.len();
    if n == 0 {
        return Vec::new();
    }
    // The longest non-decreasing subsequence, first found on ties.
    let mut dp = vec![1usize; n];
    let mut parent = vec![usize::MAX; n];
    for i in 1..n {
        for j in 0..i {
            if raw[j] <= raw[i] && dp[j] + 1 > dp[i] {
                dp[i] = dp[j] + 1;
                parent[i] = j;
            }
        }
    }
    let best = dp.iter().copied().max().unwrap_or(1);
    let mut idx = dp.iter().position(|&d| d == best).unwrap_or(0);
    let mut normal = vec![false; n];
    loop {
        normal[idx] = true;
        if parent[idx] == usize::MAX {
            break;
        }
        idx = parent[idx];
    }

    let mut result: Vec<f64> = raw.iter().map(|&x| x as f64).collect();
    let mut i = 0;
    while i < n {
        if normal[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && !normal[j] {
            j += 1;
        }
        let left = (0..i).rev().find(|&k| normal[k]).map(|k| result[k]);
        let right = (j..n).find(|&k| normal[k]).map(|k| result[k]);
        let count = j - i;
        for (k, value) in result.iter_mut().enumerate().take(j).skip(i) {
            *value = match (left, right) {
                (Some(l), Some(r)) if count <= 2 => {
                    if k + 1 - i <= j - k {
                        l
                    } else {
                        r
                    }
                }
                (Some(l), Some(r)) => {
                    let step = (r - l) / (count + 1) as f64;
                    l + step * (k - i + 1) as f64
                }
                (Some(l), None) => l,
                (None, Some(r)) => r,
                (None, None) => *value,
            };
        }
        i = j;
    }
    // Python's int(): toward zero.
    result.iter().map(|&x| x.trunc() as i64).collect()
}

/// Pairs each word with its two repaired times, `segment_ms` per class, in
/// seconds.
pub fn word_times(
    text: &str,
    words: &[AlignerWord],
    classes: &[u32],
    segment_ms: f32,
) -> Result<Vec<AlignedWord>> {
    if classes.len() != words.len() * 2 {
        return Err(anyhow!(
            "the aligner gave {} times for {} words",
            classes.len(),
            words.len()
        ));
    }
    let raw: Vec<f32> = classes.iter().map(|&c| c as f32 * segment_ms).collect();
    let fixed = fix_timestamps(&raw);
    let secs = |ms: i64| ms as f32 / 1000.0;
    Ok(words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let written = &text[w.span.clone()];
            AlignedWord {
                text: if i == 0 {
                    written.trim_start().to_string()
                } else {
                    written.to_string()
                },
                start: secs(fixed[2 * i]),
                end: secs(fixed[2 * i + 1]),
            }
        })
        .collect())
}

/// Qwen3-ForcedAligner, loaded to time the words of transcripts.
#[cfg(not(target_arch = "wasm32"))]
pub struct Qwen3ForcedAligner {
    model: Qwen3AsrModel,
    timestamp_token_id: u32,
    segment_ms: f32,
    audio_start_id: u32,
    audio_end_id: u32,
}

#[cfg(not(target_arch = "wasm32"))]
impl Qwen3ForcedAligner {
    /// Loads the aligner from a folder in transformers' format, on the CPU.
    pub fn from_pretrained(
        path: &Path,
        load_config: Option<kjarni_transformers::models::base::ModelLoadConfig>,
    ) -> Result<Self> {
        use anyhow::Context;
        let config: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(path.join("config.json")).context("reading config.json")?,
        )?;
        let timestamp_token_id = config
            .get("timestamp_token_id")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| anyhow!("not a forced aligner: config.json has no timestamp_token_id"))?
            as u32;
        let segment_ms = config
            .get("timestamp_segment_time")
            .and_then(|v| v.as_f64())
            .unwrap_or(80.0) as f32;
        let model = Qwen3AsrModel::from_pretrained(
            path,
            kjarni_transformers::Device::Cpu,
            None,
            load_config,
        )?;
        let id = |token: &str| {
            model
                .tokenizer()
                .token_to_id(token)
                .ok_or_else(|| anyhow!("the tokenizer has no {token}"))
        };
        let (audio_start_id, audio_end_id) = (id("<|audio_start|>")?, id("<|audio_end|>")?);
        Ok(Self {
            model,
            timestamp_token_id,
            segment_ms,
            audio_start_id,
            audio_end_id,
        })
    }

    /// Downloads the aligner into the cache if it is not there yet, then loads it.
    pub async fn from_registry(cache_dir: Option<PathBuf>, quiet: bool) -> Result<Self> {
        use kjarni_transformers::models::ModelType;
        use kjarni_transformers::models::registry::{
            WeightsFormat, download_model_files, get_default_cache_dir,
        };
        let model_type = ModelType::Qwen3ForcedAligner0_6B;
        let cache_dir = cache_dir.unwrap_or_else(get_default_cache_dir);
        let model_dir = model_type.cache_dir(&cache_dir);
        download_model_files(
            &model_dir,
            &model_type.info().paths,
            WeightsFormat::SafeTensors,
            quiet,
        )
        .await?;
        let load = kjarni_transformers::models::base::ModelLoadConfig {
            quiet,
            ..Default::default()
        };
        Self::from_pretrained(&model_dir, Some(load))
    }

    /// The token ids the aligner reads for `words` after `n_audio` audio
    /// rows, and where the audio rows and the `<timestamp>`s are in them.
    pub fn prompt(
        &self,
        n_audio: usize,
        words: &[AlignerWord],
    ) -> Result<(Vec<u32>, usize, Vec<usize>)> {
        let tokenizer = self.model.tokenizer();
        let mut ids = vec![self.audio_start_id];
        let audio_start = ids.len();
        ids.extend(std::iter::repeat_n(
            self.model.config().audio_token_id,
            n_audio,
        ));
        ids.push(self.audio_end_id);
        let mut stamps = Vec::with_capacity(words.len() * 2);
        for word in words {
            let encoding = tokenizer
                .encode(word.text.as_str(), false)
                .map_err(|e| anyhow!("tokenizing '{}': {e}", word.text))?;
            ids.extend_from_slice(encoding.get_ids());
            for _ in 0..2 {
                stamps.push(ids.len());
                ids.push(self.timestamp_token_id);
            }
        }
        Ok((ids, audio_start, stamps))
    }

    /// When each word of `text` is spoken in 16 kHz mono `samples`, in
    /// seconds from their start.
    pub fn align(&self, samples: &[f32], text: &str) -> Result<Vec<AlignedWord>> {
        let words = split_words(text);
        if words.is_empty() {
            return Ok(Vec::new());
        }
        use anyhow::Context;
        let audio = self.model.encode(samples).context("encoding the audio")?;
        let (ids, audio_start, stamps) = self.prompt(audio.nrows(), &words)?;
        let classes = self
            .model
            .classify_rows(&ids, audio_start, &audio, &stamps)
            .context("reading the times")?;
        word_times(text, &words, &classes, self.segment_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_split_as_the_reference_splits_them() {
        let words =
            |t: &str| -> Vec<String> { split_words(t).into_iter().map(|w| w.text).collect() };
        assert_eq!(
            words("And so, my fellow Americans, ask not."),
            ["And", "so", "my", "fellow", "Americans", "ask", "not"]
        );
        assert_eq!(words("don't U.S. 1,000"), ["don't", "US", "1000"]);
        assert_eq!(words("我们 go中文"), ["我", "们", "go", "中", "文"]);
        assert_eq!(words(" — !"), Vec::<String>::new());
    }

    /// Pinned to transformers' `_fix_timestamps` on the same inputs.
    #[test]
    fn times_are_repaired_as_the_reference_repairs_them() {
        let cases: [(&[f32], &[i64]); 8] = [
            (&[80., 160., 40., 240., 320.], &[80, 160, 160, 240, 320]),
            (
                &[80., 160., 40., 30., 320., 400.],
                &[80, 160, 160, 320, 320, 400],
            ),
            (
                &[80., 480., 400., 320., 240., 160., 640.],
                &[80, 480, 512, 544, 576, 608, 640],
            ),
            (&[400., 80., 160., 240.], &[80, 80, 160, 240]),
            (
                &[80., 160., 240., 40., 0., 0.],
                &[80, 160, 240, 240, 240, 240],
            ),
            (&[0., 0., 0.], &[0, 0, 0]),
            (&[160., 80.], &[160, 160]),
            (
                &[80., 960., 160., 240., 320., 400.],
                &[80, 80, 160, 240, 320, 400],
            ),
        ];
        for (raw, fixed) in cases {
            assert_eq!(fix_timestamps(raw), fixed, "{raw:?}");
        }
    }

    #[test]
    fn spans_cover_the_text_with_punctuation_on_its_word() {
        let text = "\"Hello,\" she said — fine.";
        let words = split_words(text);
        let written: Vec<&str> = words.iter().map(|w| &text[w.span.clone()]).collect();
        assert_eq!(written, ["\"Hello,\"", " she", " said", " — fine."]);
        assert_eq!(written.concat(), text);
    }
}
