use std::path::PathBuf;
use std::sync::Arc;

use kjarni_models::models::kyutai_stt::{KyutaiModel, KyutaiOptions};
use kjarni_models::models::qwen3_asr::Qwen3AsrModel;
use kjarni_models::models::whisper::WhisperModel;
use kjarni_transformers::models::base::ModelLoadConfig;
use kjarni_transformers::{Device, ModelArchitecture, ModelType, WgpuContext};

use super::kyutai_engine::KyutaiEngine;
use super::model::{Engine, ModelKind, Transcriber};
use super::types::{Task, TranscriberError, TranscriberResult, TranscriptionProgressCallback};
use super::validation;

pub struct TranscriberBuilder {
    model_id: String,
    model_type: Option<ModelType>,
    model_path: Option<PathBuf>,
    device: Device,
    context: Option<Arc<WgpuContext>>,
    language: Option<String>,
    task: Task,
    timestamps: bool,
    word_timestamps: bool,
    speakers: bool,
    max_speakers: Option<usize>,
    prompt: Option<String>,
    carry_prompt: bool,
    max_tokens_per_chunk: usize,
    quiet: bool,
    max_streams: usize,
    progress_callback: Option<TranscriptionProgressCallback>,
}

impl TranscriberBuilder {
    /// Create a new builder targeting the given model identifier.
    pub fn new(model: &str) -> Self {
        Self {
            model_id: model.to_string(),
            model_type: None,
            model_path: None,
            device: Device::Cpu,
            context: None,
            language: None,
            task: Task::Transcribe,
            timestamps: false,
            word_timestamps: false,
            speakers: false,
            max_speakers: None,
            prompt: None,
            carry_prompt: false,
            max_tokens_per_chunk: 448,
            quiet: false,
            max_streams: 1,
            progress_callback: None,
        }
    }

    /// Load a Whisper, Kyutai or Qwen3-ASR model from a local folder instead of
    /// the registry (ignoring the model name passed to [`Self::new`]). The
    /// folder's own config decides the model family: `config-moshi-server.toml`
    /// (in the folder or `model/`) or `config.json` with `"model_type": "stt"`
    /// loads Kyutai, `"whisper"` loads Whisper, and `"qwen3_asr"` loads
    /// Qwen3-ASR.
    pub fn model_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    /// Use CPU for inference (default).
    pub fn cpu(mut self) -> Self {
        self.device = Device::Cpu;
        self
    }

    /// Use GPU for inference.
    pub fn gpu(mut self) -> Self {
        self.device = Device::Wgpu;
        self
    }

    /// Provide a pre-existing GPU context (avoids creating a new one).
    pub fn with_context(mut self, ctx: Arc<WgpuContext>) -> Self {
        self.context = Some(ctx);
        self
    }

    /// Force a language
    pub fn language(mut self, lang: &str) -> Self {
        self.language = Some(lang.to_string());
        self
    }

    /// Set the task to translate
    pub fn translate(mut self) -> Self {
        self.task = Task::Translate;
        self
    }

    /// Set the task to **transcribe** (default).
    pub fn transcribe(mut self) -> Self {
        self.task = Task::Transcribe;
        self
    }

    /// Enable or disable timestamp segments.
    pub fn timestamps(mut self, enabled: bool) -> Self {
        self.timestamps = enabled;
        self
    }

    /// Time each word: segments then carry their words, each with a start
    /// and an end. Whisper times its words from the attention of its decoder,
    /// as OpenAI's own transcribe does, and gives each a probability. Kyutai
    /// hears each word's start, and a word ends where the next begins.
    /// Qwen3-ASR's words are timed by Qwen3-ForcedAligner (0.6B parameters,
    /// downloaded on first use, run on the CPU) in Chinese, Cantonese,
    /// English, French, German, Italian, Portuguese, Russian and Spanish; in
    /// other languages its segments have no words.
    pub fn word_timestamps(mut self, enabled: bool) -> Self {
        self.word_timestamps = enabled;
        self
    }

    /// Say who speaks: NVIDIA's Nemotron 3 Diarization, up to 8 voices, is
    /// loaded with the transcriber, and each word and segment gets a speaker
    /// number, 0 for the first voice heard. Turns on
    /// [`timestamps`](Self::timestamps) and
    /// [`word_timestamps`](Self::word_timestamps), and a segment is split
    /// where its speaker changes. Where words have no times, as with
    /// Qwen3-ASR in a language its aligner does not time, a whole segment
    /// gets the speaker heard most during it.
    pub fn speakers(mut self, enabled: bool) -> Self {
        self.speakers = enabled;
        self
    }

    /// At most `n` speakers, for a recording known to have that few: the
    /// diarizer can hear one voice as two, and the `n` voices heard longest
    /// are kept. The words of the others go to whoever is heard nearest to
    /// them in time. Needs [`speakers`](Self::speakers); the diarizer tells
    /// apart 8 voices at most, so `n` above 8 changes nothing.
    pub fn max_speakers(mut self, n: usize) -> Self {
        self.max_speakers = Some(n);
        self
    }

    /// Text the model should expect, such as the names, places and terms in a
    /// recording, spelled as they should be written. Whisper reads it as if it
    /// were said just before the recording, as transformers does, and its last
    /// 223 tokens are kept; text Whisper writes follows on from it. Qwen3-ASR
    /// reads it as its context. A prompt in the style of the transcript, such
    /// as "Dr. Okafor went over the Kubernetes rollout.", works better than a
    /// bare list. Kyutai takes no prompt.
    ///
    /// Whisper can skip speech that does not fit a prompt.
    pub fn prompt(mut self, text: &str) -> Self {
        self.prompt = Some(text.to_string()).filter(|t| !t.trim().is_empty());
        self
    }

    /// Whisper reads the prompt before every 30-second window rather than
    /// the first, as OpenAI's `initial_prompt` with `carry_initial_prompt`.
    /// Its terms then reach every window, but a window the prompt does not
    /// fit can lose a sentence or more.
    pub fn carry_prompt(mut self, on: bool) -> Self {
        self.carry_prompt = on;
        self
    }

    /// Maximum tokens per 30-second chunk (default: 448).
    pub fn max_tokens(mut self, n: usize) -> Self {
        self.max_tokens_per_chunk = n;
        self
    }

    /// How many streams a Kyutai model on the GPU has room for at once: live
    /// sessions and files, each its own stream, stepped together. Each takes
    /// about 200 MB of GPU memory for `kyutai-stt-1b-en-fr`. Default 1; a
    /// file waits for a free stream, a live session started when all are in
    /// use is an error. On the CPU there is no limit. Other models ignore it.
    pub fn max_streams(mut self, n: usize) -> Self {
        self.max_streams = n.max(1);
        self
    }

    /// Suppress progress output to stderr.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Register a progress callback.
    pub fn on_progress<F>(mut self, callback: F) -> Self
    where
        F: Fn(&super::types::TranscriptionProgress, Option<&str>) + Send + Sync + 'static,
    {
        self.progress_callback = Some(Box::new(callback));
        self
    }

    pub async fn build(mut self) -> TranscriberResult<Transcriber> {
        // A Hugging Face repository named as the model is fetched into the
        // cache and loaded as a folder.
        if let Some(dir) = crate::hub::builder_folder(
            &self.model_id,
            &self.model_path,
            &None,
            crate::common::DownloadPolicy::IfMissing,
            &None,
            self.quiet,
            None,
        )
        .await
        .map_err(TranscriberError::ModelLoadFailed)?
        {
            self.model_path = Some(dir);
        }
        let model_type = match &self.model_path {
            Some(_) => None,
            None => Some(
                self.model_type
                    .or_else(|| resolve_model_type(&self.model_id))
                    .ok_or_else(|| {
                        TranscriberError::InvalidConfig(format!(
                            "Unknown model: '{}'. Try 'whisper-small', 'whisper-large-v3-turbo', 'whisper-large-v3' or 'qwen3-asr-0.6b'.",
                            self.model_id
                        ))
                    })?,
            ),
        };
        let folder_kind = match &self.model_path {
            Some(path) => Some(check_speech_folder(path)?),
            None => None,
        };
        let kind = match (folder_kind, model_type) {
            (Some(kind), _) => kind,
            (None, Some(mt)) => match mt.architecture() {
                ModelArchitecture::Qwen3Asr => ModelKind::Qwen3Asr,
                ModelArchitecture::KyutaiStt => ModelKind::Kyutai,
                _ => ModelKind::Whisper,
            },
            (None, None) => ModelKind::Whisper,
        };
        let qwen = kind == ModelKind::Qwen3Asr;

        validation::validate_config(self.language.as_deref(), self.max_tokens_per_chunk)?;
        super::model::check_settings(kind, self.language.as_deref(), self.task)?;
        validation::validate_speakers(self.speakers, self.max_speakers)?;
        if self.prompt.is_some() && kind == ModelKind::Kyutai {
            return Err(TranscriberError::InvalidConfig(
                "Kyutai takes no prompt; use a Whisper or Qwen3-ASR model to give one".into(),
            ));
        }

        let context = if self.device == Device::Wgpu {
            if let Some(ctx) = self.context {
                Some(ctx)
            } else {
                Some(
                    WgpuContext::new()
                        .await
                        .map_err(|_| TranscriberError::GpuUnavailable)?,
                )
            }
        } else {
            None
        };

        let quiet_load = ModelLoadConfig {
            quiet: self.quiet,
            ..Default::default()
        };
        // On the CPU Kyutai's language model reads Q8_0 weights, which keeps
        // it ahead of real time; the GPU is faster with the file's bf16.
        let kyutai = KyutaiOptions {
            lm_dtype: context
                .is_none()
                .then_some(kjarni_transformers::tensor::DType::Q8_0),
            gpu: context.clone(),
            max_streams: self.max_streams,
        };
        let limit = context.is_some().then_some(self.max_streams);
        let kyutai_engine = |m: KyutaiModel| Engine::Kyutai(Arc::new(KyutaiEngine::new(m, limit)));
        let (model, model_name) = match (&self.model_path, model_type) {
            (Some(path), _) if kind == ModelKind::Kyutai => (
                KyutaiModel::from_folder_with(path, &kyutai).map(kyutai_engine),
                crate::common::folder_name(path),
            ),
            (None, Some(mt)) if kind == ModelKind::Kyutai => (
                KyutaiModel::from_registry(mt, None, &kyutai, self.quiet)
                    .await
                    .map(kyutai_engine),
                mt.cli_name().to_string(),
            ),
            (Some(path), _) if qwen => (
                Qwen3AsrModel::from_pretrained(path, self.device, context, Some(quiet_load))
                    .map(|m| Engine::Qwen3Asr(Arc::new(m))),
                crate::common::folder_name(path),
            ),
            (None, Some(mt)) if qwen => (
                Qwen3AsrModel::from_registry(mt, None, self.device, context, Some(quiet_load))
                    .await
                    .map(|m| Engine::Qwen3Asr(Arc::new(m))),
                mt.cli_name().to_string(),
            ),
            (Some(path), _) => (
                WhisperModel::from_pretrained(
                    path,
                    self.device,
                    context,
                    Default::default(),
                    kjarni_transformers::common::HFGenerationConfig::load_or_default(path),
                )
                .map(|m| Engine::Whisper(Arc::new(m))),
                crate::common::folder_name(path),
            ),
            (None, Some(mt)) => (
                WhisperModel::from_registry(mt, None, self.device, context, None)
                    .await
                    .map(|m| Engine::Whisper(Arc::new(m))),
                mt.cli_name().to_string(),
            ),
            (None, None) => unreachable!("a registry model was resolved above"),
        };
        let model = model.map_err(TranscriberError::ModelLoadFailed)?;
        model.check(self.language.as_deref(), self.task)?;
        let diarizer = if self.speakers {
            Some(super::speakers::Diarizer::load(self.quiet).await?.model)
        } else {
            None
        };
        let aligner = if qwen && (self.word_timestamps || self.speakers) {
            Some(super::Aligner::load(self.quiet).await?)
        } else {
            None
        };

        let carry_prompt = self.carry_prompt;
        Ok(Transcriber::new(
            model,
            model_name,
            self.language,
            self.task,
            self.timestamps || self.speakers,
            self.word_timestamps || self.speakers,
            diarizer,
            self.max_speakers,
            self.prompt,
            self.max_tokens_per_chunk,
            self.device,
            self.quiet,
            self.progress_callback,
        )
        .with_carry_prompt(carry_prompt)
        .with_aligner(aligner.as_ref()))
    }
}

/// A folder that is not a speech model is reported as such, rather than as
/// a tensor the loader could not find.
fn check_speech_folder(path: &std::path::Path) -> TranscriberResult<ModelKind> {
    // Kyutai's server config, which some Kyutai models ship in place of a
    // config.json.
    if path.join("model/config-moshi-server.toml").is_file()
        || path.join("config-moshi-server.toml").is_file()
    {
        return Ok(ModelKind::Kyutai);
    }
    let file = path.join("config.json");
    let text = std::fs::read_to_string(&file).map_err(|e| {
        TranscriberError::InvalidConfig(format!("cannot read {}: {e}", file.display()))
    })?;
    let config: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
        TranscriberError::InvalidConfig(format!("cannot parse {}: {e}", file.display()))
    })?;
    match config["model_type"].as_str() {
        Some("whisper") => Ok(ModelKind::Whisper),
        Some("qwen3_asr") => Ok(ModelKind::Qwen3Asr),
        Some("stt") => Ok(ModelKind::Kyutai),
        other => Err(TranscriberError::InvalidConfig(format!(
            "{} is not a Whisper, Qwen3-ASR or Kyutai model: its config.json has model_type {}",
            path.display(),
            other.map_or("missing".to_string(), |t| format!("'{t}'"))
        ))),
    }
}

fn resolve_model_type(id: &str) -> Option<ModelType> {
    match id.to_lowercase().as_str() {
        "whisper-small" | "whisper_small" | "small" => Some(ModelType::WhisperSmall),
        "whisper-large-v3" | "whisper_large_v3" | "large-v3" | "large" => {
            Some(ModelType::WhisperLargeV3)
        }
        "whisper-large-v3-turbo" | "whisper_large_v3_turbo" | "large-v3-turbo" | "turbo" => {
            Some(ModelType::WhisperLargeV3Turbo)
        }
        other => ModelType::from_cli_name(other).filter(|m| {
            matches!(
                m.architecture(),
                ModelArchitecture::Qwen3Asr | ModelArchitecture::KyutaiStt
            )
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whisper_names_and_their_short_forms_resolve() {
        for (names, model) in [
            (&["whisper-small", "small"][..], ModelType::WhisperSmall),
            (
                &["whisper-large-v3", "large-v3", "large"][..],
                ModelType::WhisperLargeV3,
            ),
            (
                &[
                    "whisper-large-v3-turbo",
                    "large-v3-turbo",
                    "turbo",
                    "Whisper-Large-V3-Turbo",
                ][..],
                ModelType::WhisperLargeV3Turbo,
            ),
        ] {
            for name in names {
                assert_eq!(resolve_model_type(name), Some(model), "{name}");
            }
        }
        assert_eq!(resolve_model_type("minilm-l6-v2"), None);
    }
}
