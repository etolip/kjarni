//! Qwen3-ASR: the audio encoder's output takes the place of the
//! `<|audio_pad|>` tokens in a ChatML prompt, and a dense Qwen 3 decoder
//! writes `language <Name><asr_text>` followed by the transcript.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, ensure};
use kjarni_transformers::models::registry::{
    ModelArchitecture, ModelType, WeightsFormat, download_model_files, get_default_cache_dir,
};
use kjarni_transformers::{
    Device, LanguageModel, WgpuContext, audio::whisper_log_mel_unpadded,
    decoder::traits::DecoderLanguageModel, models::base::ModelLoadConfig, weights::ModelWeights,
};
use ndarray::{Array2, Axis, s};
use tokenizers::Tokenizer;

use super::config::Qwen3AsrConfig;
use super::encoder::AudioEncoder;
use crate::models::qwen3_5::Qwen3_5Model;

/// Clips shorter than this many samples are padded with silence, as the
/// reference feature extractor does.
const MIN_SAMPLES: usize = 8000;

/// The languages Qwen3-ASR was trained to name, by ISO code. A forced
/// language is written with these names.
pub const LANGUAGES: [(&str, &str); 30] = [
    ("ar", "Arabic"),
    ("yue", "Cantonese"),
    ("zh", "Chinese"),
    ("cs", "Czech"),
    ("da", "Danish"),
    ("nl", "Dutch"),
    ("en", "English"),
    ("fil", "Filipino"),
    ("fi", "Finnish"),
    ("fr", "French"),
    ("de", "German"),
    ("el", "Greek"),
    ("hi", "Hindi"),
    ("hu", "Hungarian"),
    ("id", "Indonesian"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("mk", "Macedonian"),
    ("ms", "Malay"),
    ("fa", "Persian"),
    ("pl", "Polish"),
    ("pt", "Portuguese"),
    ("ro", "Romanian"),
    ("ru", "Russian"),
    ("es", "Spanish"),
    ("sv", "Swedish"),
    ("th", "Thai"),
    ("tr", "Turkish"),
    ("vi", "Vietnamese"),
];

/// The name Qwen3-ASR uses for `language`, given as a code (`en`) or a name
/// (`english`), or `None` when it is not one of its languages.
pub fn language_name(language: &str) -> Option<&'static str> {
    let l = language.trim();
    LANGUAGES
        .iter()
        .find(|(code, name)| code.eq_ignore_ascii_case(l) || name.eq_ignore_ascii_case(l))
        .map(|(_, name)| *name)
}

#[derive(Debug, Clone, Default)]
pub struct AsrOptions {
    /// Transcribe as this language instead of detecting it: a code or a name
    /// from [`LANGUAGES`].
    pub language: Option<String>,
    /// Words or background the model should expect, such as names and terms,
    /// given to it as the system prompt.
    pub context: Option<String>,
    /// The most tokens to write. By default, enough for fast speech.
    pub max_new_tokens: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AsrOutput {
    /// The language the model named, or the forced one.
    pub language: Option<String>,
    pub text: String,
}

/// The audio encoder on the device the model was loaded on.
enum Encoder {
    Cpu(Box<AudioEncoder>),
    #[cfg(not(target_arch = "wasm32"))]
    Gpu(Box<super::gpu_encoder::GpuAudioEncoder>),
}

pub struct Qwen3AsrModel {
    decoder: Qwen3_5Model,
    encoder: Encoder,
    config: Qwen3AsrConfig,
    /// Runs the decoder when it was loaded on the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    gpu: Option<kjarni_transformers::gpu::GpuDecoderBackend>,
}

impl Qwen3AsrModel {
    /// Loads a Qwen3-ASR checkpoint in transformers' format from a folder.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_pretrained(
        path: &Path,
        device: Device,
        context: Option<Arc<WgpuContext>>,
        load_config: Option<ModelLoadConfig>,
    ) -> Result<Self> {
        let gpu = if device.is_gpu() {
            let context = context
                .clone()
                .ok_or_else(|| anyhow!("Qwen3-ASR on the GPU needs a GPU context"))?;
            Some(kjarni_transformers::gpu::GpuDecoderBackend::new(context)?)
        } else {
            None
        };
        let weights = ModelWeights::new(path)?;
        let config = Qwen3AsrConfig::from_json(weights.config_json())?;
        let encoder = match &context {
            Some(context) if device.is_gpu() => Encoder::Gpu(Box::new(
                super::gpu_encoder::GpuAudioEncoder::load(context, &weights, config.audio.clone())
                    .context("loading the audio encoder")?,
            )),
            _ => Encoder::Cpu(Box::new(
                AudioEncoder::load(&weights, config.audio.clone())
                    .context("loading the audio encoder")?,
            )),
        };
        let decoder = Qwen3_5Model::from_pretrained(path, device, context, load_config, None)
            .context("loading the text decoder")?;
        Ok(Self {
            decoder,
            encoder,
            config,
            gpu,
        })
    }

    /// Downloads `model_type` into the cache if it is not there yet, then
    /// loads it.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn from_registry(
        model_type: ModelType,
        cache_dir: Option<PathBuf>,
        device: Device,
        context: Option<Arc<WgpuContext>>,
        load_config: Option<ModelLoadConfig>,
    ) -> Result<Self> {
        ensure!(
            model_type.architecture() == ModelArchitecture::Qwen3Asr,
            "{} is not a Qwen3-ASR model",
            model_type.cli_name()
        );
        let cache_dir = cache_dir.unwrap_or_else(get_default_cache_dir);
        let model_dir = model_type.cache_dir(&cache_dir);
        let quiet = load_config.as_ref().is_some_and(|c| c.quiet);
        download_model_files(
            &model_dir,
            &model_type.info().paths,
            WeightsFormat::SafeTensors,
            quiet,
        )
        .await?;
        Self::from_pretrained(&model_dir, device, context, load_config)
    }

    pub fn tokenizer(&self) -> &Tokenizer {
        self.decoder.tokenizer()
    }

    pub fn config(&self) -> &Qwen3AsrConfig {
        &self.config
    }

    /// Transcribes 16 kHz mono `samples`.
    pub fn transcribe(&self, samples: &[f32], options: &AsrOptions) -> Result<AsrOutput> {
        self.transcribe_with(samples, options, |_| true)
    }

    /// Transcribes 16 kHz mono `samples`, handing each new piece of the
    /// transcript to `on_text` as it is written; returning `false` from it
    /// stops the transcription there.
    pub fn transcribe_with(
        &self,
        samples: &[f32],
        options: &AsrOptions,
        mut on_text: impl FnMut(&str) -> bool,
    ) -> Result<AsrOutput> {
        let forced = forced_language(options)?;
        let audio_embeds = self.encode(samples)?;
        let (ids, audio_start) = self.prompt(audio_embeds.nrows(), options)?;

        let seconds = samples.len() as f32 / 16_000.0;
        let max_new = options
            .max_new_tokens
            .unwrap_or(64 + (seconds * 10.0) as usize);
        let tokenizer = self.tokenizer();
        let asr_text = tokenizer.token_to_id("<asr_text>");
        // Where the transcript starts in what is generated: right away when the
        // language is forced, after the `language X<asr_text>` header otherwise.
        let mut transcript_from = forced.map(|_| 0);
        let mut generated: Vec<u32> = Vec::new();
        let mut sent = 0;
        self.generate(&ids, audio_start, &audio_embeds, max_new, |id| {
            generated.push(id);
            let Some(from) = transcript_from else {
                if Some(id) == asr_text {
                    transcript_from = Some(generated.len());
                }
                return true;
            };
            // Decoded whole each time, so a character split across tokens
            // is only sent once all of it has arrived.
            let Ok(text) = tokenizer.decode(&generated[from..], true) else {
                return true;
            };
            if text.len() > sent && !text.ends_with('\u{FFFD}') {
                let more = on_text(&text[sent..]);
                sent = text.len();
                return more;
            }
            true
        })?;
        let raw = tokenizer
            .decode(&generated, true)
            .map_err(|e| anyhow!("decoding the transcript: {e}"))?;
        // A loop greedy decoding fell into, collapsed as the reference does.
        // The pieces already handed to `on_text` are as generated.
        let raw = super::repetition::fix_repetitions(&raw);
        let mut out = match forced {
            Some(l) => AsrOutput {
                language: Some(l.to_string()),
                text: raw.trim().to_string(),
            },
            None => parse_output(&raw),
        };
        out.text = out.text.trim().to_string();
        Ok(out)
    }

    /// The audio as the decoder takes it, `[audio tokens, hidden]`: one row
    /// per `<|audio_pad|>` in the prompt.
    pub fn encode(&self, samples: &[f32]) -> Result<Array2<f32>> {
        let mut audio = samples.to_vec();
        if audio.len() < MIN_SAMPLES {
            audio.resize(MIN_SAMPLES, 0.0);
        }
        let mel = whisper_log_mel_unpadded(&audio, self.config.audio.num_mel_bins)?;
        match &self.encoder {
            Encoder::Cpu(encoder) => encoder.forward(&mel.view()),
            // Unconstrained for the reason `generate` gives.
            #[cfg(not(target_arch = "wasm32"))]
            Encoder::Gpu(encoder) => {
                pollster::block_on(tokio::task::unconstrained(encoder.forward(&mel.view())))
            }
        }
    }

    /// The prompt for `n_audio` audio tokens, and where they start in it:
    /// ChatML with `options.context` as the system turn, the audio as the
    /// user turn, and the forced language's header opening the reply.
    pub fn prompt(&self, n_audio: usize, options: &AsrOptions) -> Result<(Vec<u32>, usize)> {
        let forced = forced_language(options)?;
        let tokenizer = self.tokenizer();
        let encode = |text: &str| -> Result<Vec<u32>> {
            Ok(tokenizer
                .encode(text, false)
                .map_err(|e| anyhow!("tokenizing the prompt: {e}"))?
                .get_ids()
                .to_vec())
        };
        let before = format!(
            "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n<|audio_start|>",
            options.context.as_deref().unwrap_or("")
        );
        let after = format!(
            "<|audio_end|><|im_end|>\n<|im_start|>assistant\n{}",
            forced
                .map(|l| format!("language {l}<asr_text>"))
                .unwrap_or_default()
        );
        let mut ids = encode(&before)?;
        let audio_start = ids.len();
        ids.extend(std::iter::repeat_n(self.config.audio_token_id, n_audio));
        ids.extend(encode(&after)?);
        Ok((ids, audio_start))
    }

    /// Greedy decoding from `ids`, whose `audio_start..` rows take `audio`.
    fn generate(
        &self,
        ids: &[u32],
        audio_start: usize,
        audio: &Array2<f32>,
        max_new: usize,
        on_token: impl FnMut(u32) -> bool,
    ) -> Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(gpu) = &self.gpu {
            // Unconstrained: the loop takes the GPU pool's tokio lock once per
            // token. Called from inside a tokio task, each take spends that
            // task's cooperative budget, which `block_on` never gives back to
            // tokio to refill, and once it is spent the lock spins as pending.
            return pollster::block_on(tokio::task::unconstrained(self.generate_gpu(
                gpu,
                ids,
                audio_start,
                audio,
                max_new,
                on_token,
            )));
        }
        self.generate_cpu(ids, audio_start, audio, max_new, on_token)
    }

    /// [`Self::generate`] on the GPU: the prompt goes in three parts, the
    /// tokens before the audio, the audio rows in place of their embeddings,
    /// and the tokens after, each starting where the cache left off.
    #[cfg(not(target_arch = "wasm32"))]
    async fn generate_gpu(
        &self,
        gpu: &kjarni_transformers::gpu::GpuDecoderBackend,
        ids: &[u32],
        audio_start: usize,
        audio: &Array2<f32>,
        max_new: usize,
        mut on_token: impl FnMut(u32) -> bool,
    ) -> Result<()> {
        use kjarni_transformers::decoder::traits::DecoderGenerationBackend;

        let model: &dyn DecoderLanguageModel = &self.decoder;
        let stops = self.decoder.stop_token_ids();
        let mut cache = self.decoder.new_cache(1, ids.len() + max_new, 0)?;
        let audio_end = audio_start + audio.nrows();
        let tokens = |range: std::ops::Range<usize>| {
            Array2::from_shape_vec((1, range.len()), ids[range].to_vec())
        };

        gpu.prefill(model, &tokens(0..audio_start)?, cache.as_mut())
            .await?;
        gpu.prefill_hidden(model, audio.view().insert_axis(Axis(0)), cache.as_mut())
            .await?;
        let mut logits = gpu
            .prefill(model, &tokens(audio_end..ids.len())?, cache.as_mut())
            .await?;

        let mut token = gpu.new_decode_token()?;
        let mut position = ids.len();
        for _ in 0..max_new {
            let next = argmax(logits.iter().copied());
            if stops.contains(&next) || !on_token(next) {
                break;
            }
            gpu.update_decode_token(&mut token, next)?;
            position += 1;
            logits = gpu
                .decode_one(model, &token, position, cache.as_mut())
                .await?;
        }
        Ok(())
    }

    fn generate_cpu(
        &self,
        ids: &[u32],
        audio_start: usize,
        audio: &Array2<f32>,
        max_new: usize,
        mut on_token: impl FnMut(u32) -> bool,
    ) -> Result<()> {
        let ops = self
            .decoder
            .decoder_cpu_ops()
            .ok_or_else(|| anyhow!("the decoder has no CPU path"))?;
        let stops = self.decoder.stop_token_ids();
        let mut cache = self.decoder.new_cache(1, ids.len() + max_new, 0)?;

        let tokens = Array2::from_shape_vec((1, ids.len()), ids.to_vec())?;
        let mut hidden = ops.embed(&tokens, 0)?;
        hidden
            .slice_mut(s![0, audio_start..audio_start + audio.nrows(), ..])
            .assign(audio);
        let mask = ops.get_attention_mask(ids.len(), 0)?;
        let out = ops
            .decoder()
            .forward(&hidden, &mask, 0, Some(cache.as_mut()))?;
        let mut last = out.slice(s![.., -1.., ..]).to_owned();

        let mut position = ids.len();
        for _ in 0..max_new {
            let logits = ops.project_to_logits(&last)?;
            let row = logits.index_axis(Axis(0), 0);
            let row = row.index_axis(Axis(0), 0);
            let next = argmax(row.iter().copied());
            if stops.contains(&next) {
                break;
            }
            if !on_token(next) {
                break;
            }
            let token = Array2::from_elem((1, 1), next);
            let embedded = ops.embed(&token, position)?;
            let mask = ops.get_attention_mask(1, position)?;
            last = ops
                .decoder()
                .forward(&embedded, &mask, position, Some(cache.as_mut()))?;
            position += 1;
        }
        Ok(())
    }
}

impl Qwen3AsrModel {
    /// One pass over `ids`, whose `audio_start..` rows take `audio`, and the
    /// head's choice at each of `rows`: for a classifier head such as
    /// Qwen3-ForcedAligner's, the class predicted at that position. On the CPU.
    pub fn classify_rows(
        &self,
        ids: &[u32],
        audio_start: usize,
        audio: &Array2<f32>,
        rows: &[usize],
    ) -> Result<Vec<u32>> {
        let ops = self
            .decoder
            .decoder_cpu_ops()
            .ok_or_else(|| anyhow!("the decoder has no CPU path"))?;
        let tokens = Array2::from_shape_vec((1, ids.len()), ids.to_vec())?;
        let mut hidden = ops.embed(&tokens, 0)?;
        hidden
            .slice_mut(s![0, audio_start..audio_start + audio.nrows(), ..])
            .assign(audio);
        let mask = ops.get_attention_mask(ids.len(), 0)?;
        let out = ops
            .decoder()
            .forward(&hidden, &mask, 0, None)
            .context("the decoder")?;
        let picked = out.select(Axis(1), rows);
        let logits = ops.project_to_logits(&picked).context("the head")?;
        Ok(logits
            .index_axis(Axis(0), 0)
            .outer_iter()
            .map(|row| argmax(row.iter().copied()))
            .collect())
    }
}

/// The index of the largest value, the first of equal ones.
fn argmax(values: impl Iterator<Item = f32>) -> u32 {
    values
        .enumerate()
        .fold((0usize, f32::NEG_INFINITY), |best, (i, x)| {
            if x > best.1 { (i, x) } else { best }
        })
        .0 as u32
}

fn forced_language(options: &AsrOptions) -> Result<Option<&'static str>> {
    options
        .language
        .as_deref()
        .map(|l| {
            language_name(l).ok_or_else(|| anyhow!("Qwen3-ASR does not know the language '{l}'"))
        })
        .transpose()
}

/// Splits `language <Name><asr_text>text` into its parts, as transformers'
/// `Qwen3ASRProcessor.parse_output` does; `language None` means no speech.
pub fn parse_output(raw: &str) -> AsrOutput {
    let text = raw.trim();
    let Some((header, transcript)) = text.split_once("<asr_text>") else {
        return AsrOutput {
            language: None,
            text: text.to_string(),
        };
    };
    let first = header.lines().map(str::trim).find(|l| !l.is_empty());
    let language = first
        .map(|l| match l.get(..9) {
            Some(p) if p.eq_ignore_ascii_case("language ") => l[9..].trim(),
            _ => l,
        })
        .filter(|l| !l.is_empty() && !l.eq_ignore_ascii_case("none"))
        .map(str::to_string);
    AsrOutput {
        language,
        text: transcript.trim().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_splits_into_language_and_text() {
        assert_eq!(
            parse_output("language English<asr_text>Ask not."),
            AsrOutput {
                language: Some("English".into()),
                text: "Ask not.".into()
            }
        );
        assert_eq!(
            parse_output("language None<asr_text>"),
            AsrOutput {
                language: None,
                text: String::new()
            }
        );
        assert_eq!(
            parse_output("  Plain words. "),
            AsrOutput {
                language: None,
                text: "Plain words.".into()
            }
        );
    }

    #[test]
    fn languages_resolve_by_code_or_name() {
        assert_eq!(language_name("en"), Some("English"));
        assert_eq!(language_name("ENGLISH"), Some("English"));
        assert_eq!(language_name("yue"), Some("Cantonese"));
        assert_eq!(language_name("is"), None);
    }
}
