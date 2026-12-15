//! Core Speaker implementation.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use kjarni_models::models::kokoro::gpu::GpuDecoder;
use kjarni_models::models::kokoro::{KokoroModel, Noise, Voice};
use kjarni_models::tts::g2p::byt5::Byt5Fallback;
use kjarni_models::tts::g2p::overrides::{self, BadPronunciation, Reading};
use kjarni_models::tts::g2p::{EnglishG2p, Fallback, lexicon_file};
use kjarni_transformers::WgpuContext;
use kjarni_transformers::models::{ModelArchitecture, ModelType};

use crate::common::{KjarniDevice, KjarniError, ensure_model_downloaded};

use super::builder::SpeakerBuilder;
use super::text::{crossfade, pieces};
use super::types::{SpeakOptions, SpeakerError, SpeakerResult, Speech};

/// Samples two pieces of speech overlap by where they join: 10 ms.
const JOIN_SAMPLES: usize = 240;

/// byt5-g2p, loaded from its folder the first time a word needs it.
struct LazyByt5 {
    dir: PathBuf,
    british: bool,
    model: Mutex<Option<Byt5Fallback>>,
}

impl Fallback for LazyByt5 {
    fn phonemes(&self, word: &str) -> anyhow::Result<Option<String>> {
        let mut model = self
            .model
            .lock()
            .map_err(|_| anyhow::anyhow!("byt5-g2p poisoned"))?;
        if model.is_none() {
            *model = Some(Byt5Fallback::from_folder(&self.dir, self.british)?);
        }
        model.as_ref().expect("loaded").phonemes(word)
    }
}

/// Speaks text with Kokoro-82M: English text to phonemes, then speech.
pub struct Speaker {
    model: KokoroModel,
    /// The decoder's weights on the GPU, when built for one. The text
    /// encoder and the prosody predictor stay on the CPU: they are small and
    /// step through an LSTM, and the decoder is nearly all the time.
    gpu: Option<GpuDecoder>,
    model_name: String,
    lexicon: Option<PathBuf>,
    byt5: Option<PathBuf>,
    american: OnceLock<Arc<EnglishG2p>>,
    british: OnceLock<Arc<EnglishG2p>>,
    /// Words read as the user says, ahead of the dictionaries.
    words: Vec<(String, Reading)>,
    voice: String,
    speed: f32,
    seed: u64,
}

/// A G2P error as [`SpeakerError::Pronunciation`] when a pronunciation
/// caused it.
fn pronunciation(e: anyhow::Error) -> SpeakerError {
    match e.downcast_ref::<BadPronunciation>() {
        Some(bad) => SpeakerError::Pronunciation(bad.to_string()),
        None => SpeakerError::Synthesis(e),
    }
}

fn check_speed(speed: f32) -> SpeakerResult<f32> {
    if speed.is_finite() && speed > 0.0 {
        Ok(speed)
    } else {
        Err(SpeakerError::InvalidSpeed(speed))
    }
}

/// Whether a voice speaks British English: its name, or the first of
/// several mixed, starts with `b`. `a` is American; anything else is
/// another language.
fn dialect(voice: &str) -> SpeakerResult<bool> {
    match voice.trim().chars().next() {
        Some('a') => Ok(false),
        Some('b') => Ok(true),
        _ => Err(SpeakerError::UnsupportedLanguage(voice.to_string())),
    }
}

impl Speaker {
    /// A Speaker with default settings: `af_heart` at normal speed.
    pub async fn new(model: &str) -> SpeakerResult<Self> {
        SpeakerBuilder::new(model).build().await
    }

    /// Create a builder for custom configuration.
    pub fn builder(model: &str) -> SpeakerBuilder {
        SpeakerBuilder::new(model)
    }

    pub(crate) async fn from_builder(b: SpeakerBuilder) -> SpeakerResult<Self> {
        let speed = check_speed(b.speed)?;
        let cache = b.cache_dir.as_deref();
        let (dir, model_name) = match &b.model_path {
            Some(path) => (
                path.clone(),
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string()),
            ),
            None => {
                let model_type = ModelType::from_cli_name(&b.model)
                    .ok_or_else(|| SpeakerError::UnknownModel(unknown_model(&b.model)))?;
                if model_type.architecture() != ModelArchitecture::Kokoro {
                    return Err(SpeakerError::IncompatibleModel {
                        model: b.model.clone(),
                        reason: "it is not a text-to-speech model. Use kokoro-82m.".to_string(),
                    });
                }
                let dir =
                    ensure_model_downloaded(model_type, cache, b.download_policy, b.quiet).await?;
                (dir, model_type.cli_name().to_string())
            }
        };
        let byt5 = if b.fallback {
            Some(
                ensure_model_downloaded(ModelType::ByT5G2p, cache, b.download_policy, b.quiet)
                    .await?,
            )
        } else {
            None
        };
        let model = KokoroModel::from_folder(&dir).map_err(|source| KjarniError::LoadFailed {
            model: model_name.clone(),
            source,
        })?;
        let gpu = if b.device == KjarniDevice::Gpu {
            let context = WgpuContext::new()
                .await
                .map_err(|_| KjarniError::GpuUnavailable)?;
            let decoder =
                model
                    .gpu_decoder(&context)
                    .map_err(|source| KjarniError::LoadFailed {
                        model: model_name.clone(),
                        source,
                    })?;
            Some(decoder)
        } else {
            None
        };
        let lexicon = lexicon_file(&dir).ok().filter(|p| p.exists());
        let speaker = Self {
            model,
            gpu,
            model_name,
            lexicon,
            byt5,
            american: OnceLock::new(),
            british: OnceLock::new(),
            words: Vec::new(),
            voice: b.voice,
            speed,
            seed: b.seed,
        };
        let mut speaker = speaker;
        for path in &b.lexicons {
            speaker.load_lexicon(path)?;
        }
        for (word, how) in &b.words {
            speaker.pronounce(word, how)?;
        }
        // An unknown default voice fails here rather than at the first call.
        speaker
            .model
            .voice(&speaker.voice)
            .map_err(|_| speaker.unknown_voice(&speaker.voice))?;
        Ok(speaker)
    }

    fn unknown_voice(&self, voice: &str) -> SpeakerError {
        SpeakerError::UnknownVoice {
            voice: voice.to_string(),
            available: self.voices().join(", "),
        }
    }

    /// Whether the decoder runs on the GPU.
    pub fn is_gpu(&self) -> bool {
        self.gpu.is_some()
    }

    /// One piece of phonemes spoken: on the GPU when there is one, with the
    /// noise seeded by the piece's place so the same text gives the same audio.
    pub(super) fn synthesize(
        &self,
        phonemes: &str,
        voice: &Voice,
        speed: f32,
        piece: usize,
    ) -> SpeakerResult<Vec<f32>> {
        let noise = Noise::Seed(self.seed ^ piece as u64);
        let Some(gpu) = &self.gpu else {
            return Ok(self.model.synthesize(phonemes, voice, speed, noise)?.audio);
        };
        let ids = self.model.tokenize(phonemes)?;
        let style = voice.style(phonemes.chars().count());
        let prosody = self.model.predict(&ids, style, speed)?;
        // The readback drives the device itself, so this needs no runtime.
        Ok(futures::executor::block_on(
            self.model.decode_gpu(gpu, &prosody, style, noise),
        )?)
    }

    /// The registry name, or the name of the folder the model was loaded from.
    pub fn model_name(&self) -> &str {
        &self.model_name
    }

    /// Samples per second of the audio.
    pub fn sample_rate(&self) -> u32 {
        self.model.sample_rate()
    }

    /// The voices, by name: `af_heart`, `bm_george` and the rest.
    pub fn voices(&self) -> Vec<String> {
        self.model.voices().map(str::to_string).collect()
    }

    /// The voice a call without one speaks in.
    pub fn default_voice(&self) -> &str {
        &self.voice
    }

    fn g2p(&self, british: bool) -> SpeakerResult<Arc<EnglishG2p>> {
        let cell = if british {
            &self.british
        } else {
            &self.american
        };
        if let Some(g2p) = cell.get() {
            return Ok(g2p.clone());
        }
        let lexicon = self
            .lexicon
            .as_deref()
            .ok_or_else(|| SpeakerError::NoDictionaries(self.model_name.clone()))?;
        let fallback = self.byt5.as_ref().map(|dir| {
            Box::new(LazyByt5 {
                dir: dir.clone(),
                british,
                model: Mutex::new(None),
            }) as Box<dyn Fallback>
        });
        let mut g2p = EnglishG2p::from_file(lexicon, british, fallback)?;
        g2p.add_words(&self.words).map_err(pronunciation)?;
        let g2p = Arc::new(g2p);
        Ok(cell.get_or_init(|| g2p).clone())
    }

    /// Read `word` as `how` says, ahead of the built-in dictionaries:
    /// `/phonemes/`, such as `/kjˈɑɹni/`, or another spelling, such as
    /// `kyarnee`, read as that spelling is. It is found as dictionary words
    /// are, capitalised or not and with endings such as `'s`. Phonemes with
    /// a symbol Kokoro has no sound for are refused.
    ///
    /// Text can also give a pronunciation where a word is used, in misaki's
    /// markup: `[Kjarni](/kjˈɑɹni/)`, or `[read](+2)` for more stress.
    pub fn pronounce(&mut self, word: &str, how: &str) -> SpeakerResult<()> {
        self.add_words(vec![(word.to_string(), Reading::parse(how))])
    }

    /// [`Self::pronounce`] for each word in a dictionary file: one word per
    /// line, then `/phonemes/` or another spelling; `#` starts a comment.
    ///
    /// ```text
    /// Kjarni   /kjˈɑɹni/
    /// Nguyen   win
    /// ```
    pub fn load_lexicon(&mut self, path: impl AsRef<Path>) -> SpeakerResult<()> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| SpeakerError::Pronunciation(format!("reading {}: {e}", path.display())))?;
        let words = overrides::parse_dictionary(&text).map_err(|e| {
            SpeakerError::Pronunciation(format!("{}: {}", path.display(), pronunciation(e)))
        })?;
        self.add_words(words)
    }

    fn add_words(&mut self, words: Vec<(String, Reading)>) -> SpeakerResult<()> {
        for (word, reading) in &words {
            if word.is_empty() || word.contains(char::is_whitespace) {
                return Err(SpeakerError::Pronunciation(format!(
                    "\"{word}\" is not one word; a pronunciation is for a single word"
                )));
            }
            match reading {
                Reading::Phonemes(ps) => {
                    overrides::check_phonemes(word, ps).map_err(pronunciation)?
                }
                Reading::Spelling(s) if s.trim().is_empty() => {
                    return Err(SpeakerError::Pronunciation(format!(
                        "\"{word}\" needs /phonemes/ or a spelling to read it as"
                    )));
                }
                Reading::Spelling(_) => {}
            }
        }
        self.words.extend(words);
        // Built again, with the words, when next needed.
        self.american.take();
        self.british.take();
        Ok(())
    }

    pub(super) fn resolve(&self, options: &SpeakOptions) -> SpeakerResult<(String, Voice, f32)> {
        let name = options.voice.clone().unwrap_or_else(|| self.voice.clone());
        let voice = self
            .model
            .voice(&name)
            .map_err(|_| self.unknown_voice(&name))?;
        let speed = check_speed(options.speed.unwrap_or(self.speed))?;
        Ok((name, voice, speed))
    }

    /// The phonemes Kokoro reads for `text` in a voice's English: American
    /// for `a…` voices, British for `b…`.
    pub fn phonemes(&self, text: &str, voice: Option<&str>) -> SpeakerResult<String> {
        let british = dialect(voice.unwrap_or(&self.voice))?;
        let g2p = self.g2p(british)?;
        let mut out = Vec::new();
        // Paragraphs one at a time; within one, the G2P sees whole sentences.
        for paragraph in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let ps = g2p.phonemize(paragraph).map_err(pronunciation)?;
            if !ps.trim().is_empty() {
                out.push(ps.trim().to_string());
            }
        }
        Ok(out.join(" "))
    }

    /// `text` spoken in the default voice and speed.
    pub fn speak(&self, text: &str) -> SpeakerResult<Speech> {
        self.speak_with(text, &SpeakOptions::default())
    }

    /// `text` spoken with `options` in place of the defaults. Long text is
    /// spoken a few sentences at a time and joined.
    pub fn speak_with(&self, text: &str, options: &SpeakOptions) -> SpeakerResult<Speech> {
        let mut audio = Vec::new();
        for piece in self.stream_with(text, options)? {
            crossfade(&mut audio, &piece?.samples, JOIN_SAMPLES);
        }
        Ok(Speech {
            samples: audio,
            sample_rate: self.sample_rate(),
        })
    }

    /// Phonemes, as [`Self::phonemes`] gives them or in another language's
    /// symbols Kokoro knows, spoken in any voice.
    pub fn speak_phonemes(&self, phonemes: &str, options: &SpeakOptions) -> SpeakerResult<Speech> {
        let (_, voice, speed) = self.resolve(options)?;
        let mut audio = Vec::new();
        for (i, piece) in pieces(phonemes).iter().enumerate() {
            let out = self.synthesize(piece, &voice, speed, i)?;
            crossfade(&mut audio, &out, JOIN_SAMPLES);
        }
        if audio.is_empty() {
            return Err(SpeakerError::EmptyText);
        }
        Ok(Speech {
            samples: audio,
            sample_rate: self.sample_rate(),
        })
    }

    /// `text` spoken a few sentences at a time, each piece made when it is
    /// asked for, so playing can start before the rest is made.
    pub fn stream_with(
        &self,
        text: &str,
        options: &SpeakOptions,
    ) -> SpeakerResult<SpeechStream<'_>> {
        let (name, voice, speed) = self.resolve(options)?;
        let phonemes = self.phonemes(text, Some(&name))?;
        let pieces = pieces(&phonemes);
        if pieces.is_empty() {
            return Err(SpeakerError::EmptyText);
        }
        Ok(SpeechStream {
            speaker: self,
            voice,
            speed,
            pieces: pieces.into_iter().enumerate(),
        })
    }

    /// [`Self::stream_with`] in the default voice and speed.
    pub fn stream(&self, text: &str) -> SpeakerResult<SpeechStream<'_>> {
        self.stream_with(text, &SpeakOptions::default())
    }
}

/// Speech a piece at a time, from [`Speaker::stream`].
pub struct SpeechStream<'a> {
    speaker: &'a Speaker,
    voice: Voice,
    speed: f32,
    pieces: std::iter::Enumerate<std::vec::IntoIter<String>>,
}

impl Iterator for SpeechStream<'_> {
    type Item = SpeakerResult<Speech>;

    fn next(&mut self) -> Option<Self::Item> {
        let (i, piece) = self.pieces.next()?;
        let s = self.speaker;
        Some(
            s.synthesize(&piece, &self.voice, self.speed, i)
                .map(|samples| Speech {
                    samples,
                    sample_rate: s.sample_rate(),
                }),
        )
    }
}

fn unknown_model(name: &str) -> String {
    let similar = ModelType::find_similar(name);
    match similar.first() {
        Some((suggestion, _)) => format!("Unknown model '{name}'. Did you mean '{suggestion}'?"),
        None => format!("Unknown model '{name}'. Use kokoro-82m."),
    }
}
