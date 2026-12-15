//! Builder pattern for Speaker configuration.

use std::path::PathBuf;

use crate::common::{DownloadPolicy, KjarniDevice};

use super::model::Speaker;
use super::types::SpeakerResult;

/// Builder for configuring a Speaker.
///
/// # Example
///
/// ```ignore
/// use kjarni::speaker::Speaker;
///
/// let speaker = Speaker::builder("kokoro-82m").voice("bm_george").speed(1.1).build().await?;
/// ```
pub struct SpeakerBuilder {
    pub(crate) model: String,
    pub(crate) model_path: Option<PathBuf>,
    pub(crate) voice: String,
    pub(crate) speed: f32,
    pub(crate) seed: u64,
    pub(crate) fallback: bool,
    pub(crate) device: KjarniDevice,
    pub(crate) cache_dir: Option<PathBuf>,
    pub(crate) download_policy: DownloadPolicy,
    pub(crate) quiet: bool,
    pub(crate) lexicons: Vec<PathBuf>,
    pub(crate) words: Vec<(String, String)>,
}

impl SpeakerBuilder {
    /// Create a new builder for the specified model.
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            model_path: None,
            voice: super::DEFAULT_VOICE.to_string(),
            speed: 1.0,
            seed: 0,
            fallback: true,
            device: KjarniDevice::Cpu,
            cache_dir: None,
            download_policy: DownloadPolicy::default(),
            quiet: false,
            lexicons: Vec::new(),
            words: Vec::new(),
        }
    }

    /// Read the words in a dictionary file as it says, ahead of the built-in
    /// dictionaries: one word per line, then `/phonemes/` or another
    /// spelling. See [`Speaker::load_lexicon`].
    pub fn lexicon(mut self, path: impl Into<PathBuf>) -> Self {
        self.lexicons.push(path.into());
        self
    }

    /// Read `word` as `how` says: `/phonemes/`, such as `/kjˈɑɹni/`, or
    /// another spelling, such as `kyarnee`. See [`Speaker::pronounce`].
    pub fn pronounce(mut self, word: impl Into<String>, how: impl Into<String>) -> Self {
        self.words.push((word.into(), how.into()));
        self
    }

    /// Load Kokoro from a folder instead of the registry: hexgrad/Kokoro-82M
    /// as it ships (`.pth` and `voices/*.pt`), or kjarni-ai/Kokoro-82M's
    /// layout. Text needs the English dictionaries (`lexicon_en.json`), which
    /// only the latter has; phonemes do not.
    pub fn model_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    /// The voice to speak in unless a call names another: `af_heart` by
    /// default. Voices starting with `a` speak American English and `b`
    /// British; several separated by commas are mixed.
    pub fn voice(mut self, voice: impl Into<String>) -> Self {
        self.voice = voice.into();
        self
    }

    /// How fast to speak unless a call says otherwise: above 1 is faster.
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// The seed of the noise the voice is made from. The same seed, text and
    /// voice give the same audio.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    /// Whether words the dictionaries lack, names mostly, are read by
    /// byt5-g2p (1.2 GB, downloaded with the model). On by default; off,
    /// such words are left out.
    pub fn fallback(mut self, fallback: bool) -> Self {
        self.fallback = fallback;
        self
    }

    /// Set the device. On the GPU, the decoder (nearly all of the time) runs
    /// there and the prosody predictor stays on the CPU.
    pub fn device(mut self, device: KjarniDevice) -> Self {
        self.device = device;
        self
    }

    /// Use CPU for inference.
    pub fn cpu(self) -> Self {
        self.device(KjarniDevice::Cpu)
    }

    /// Decode on the GPU. Building fails with `GpuUnavailable` when there is
    /// none.
    pub fn gpu(self) -> Self {
        self.device(KjarniDevice::Gpu)
    }

    /// Set the cache directory.
    pub fn cache_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.cache_dir = Some(path.into());
        self
    }

    /// Set the download policy.
    pub fn download_policy(mut self, policy: DownloadPolicy) -> Self {
        self.download_policy = policy;
        self
    }

    /// Never download models automatically.
    pub fn offline(mut self) -> Self {
        self.download_policy = DownloadPolicy::Never;
        self
    }

    /// Suppress informational output.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Build the Speaker.
    pub async fn build(self) -> SpeakerResult<Speaker> {
        Speaker::from_builder(self).await
    }
}
