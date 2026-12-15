//! Core Pronouncer implementation.

use kjarni_transformers::models::ModelType;
use kjarni_transformers::traits::Device;

use crate::common::folder_name;
use crate::seq2seq::{
    Seq2SeqGenerator, Seq2SeqGeneratorBuilder, Seq2SeqOverrides, folder_architecture,
};

use super::builder::PronouncerBuilder;
use super::types::{PronouncerError, PronouncerResult};
use super::validation::{prompt, validate_folder_for_pronunciation, validate_for_pronunciation};

/// Turns a word into its pronunciation in IPA with a grapheme-to-phoneme model.
pub struct Pronouncer {
    /// Underlying seq2seq generator.
    generator: Seq2SeqGenerator,
}

impl Pronouncer {
    /// Create a Pronouncer with default settings.
    pub async fn new(model: &str) -> PronouncerResult<Self> {
        PronouncerBuilder::new(model).build().await
    }

    /// Create a builder for custom configuration.
    pub fn builder(model: &str) -> PronouncerBuilder {
        PronouncerBuilder::new(model)
    }

    /// Internal: construct from builder.
    pub(crate) async fn from_builder(mut builder: PronouncerBuilder) -> PronouncerResult<Self> {
        // A Hugging Face repository named as the model is fetched into the
        // cache and loaded as a folder.
        if let Some(dir) = crate::hub::builder_folder(
            &builder.model,
            &builder.model_path,
            &builder.cache_dir,
            builder.download_policy,
            &builder.load_config,
            builder.quiet,
            None,
        )
        .await
        .map_err(|source| crate::seq2seq::Seq2SeqError::DownloadFailed {
            model: builder.model.clone(),
            source,
        })? {
            builder.model_path = Some(dir);
        }
        match &builder.model_path {
            Some(path) => {
                let architecture = folder_architecture(path)?;
                validate_folder_for_pronunciation(&folder_name(path), path, architecture)?;
            }
            None => {
                let model_type = ModelType::from_cli_name(&builder.model)
                    .ok_or_else(|| PronouncerError::UnknownModel(builder.model.clone()))?;
                validate_for_pronunciation(model_type)?;
            }
        }

        // Greedy, as transformers' generate() with one beam; the length is set
        // per word.
        let overrides = Seq2SeqOverrides {
            num_beams: Some(1),
            do_sample: Some(false),
            min_length: Some(0),
            no_repeat_ngram_size: Some(0),
            repetition_penalty: Some(1.0),
            ..Default::default()
        };

        let mut gen_builder = Seq2SeqGeneratorBuilder::new(&builder.model)
            .device(builder.device)
            .download_policy(builder.download_policy)
            .with_overrides(overrides);
        // The authors prompt with `<eng-us>: word` and no `</s>` after it;
        // with one, the model often adds a sound at the end ("Whisper"
        // becomes `ˈwɪspɝz`).
        gen_builder.end_token_on_input = false;

        if let Some(path) = builder.model_path {
            gen_builder = gen_builder.model_path(path);
        }

        if builder.quiet {
            gen_builder = gen_builder.quiet();
        }

        if let Some(cache_dir) = builder.cache_dir {
            gen_builder = gen_builder.cache_dir(cache_dir);
        }

        if let Some(context) = builder.context {
            gen_builder = gen_builder.with_context(context);
        }

        if let Some(load_config) = builder.load_config {
            gen_builder.load_config = Some(load_config);
        }

        let generator = gen_builder.build().await?;

        Ok(Self { generator })
    }

    /// The pronunciation of `word` in IPA. `language` is a CharsiuG2P language
    /// code, such as `eng-us`, `eng-uk`, `ice` or `ger`, with or without angle
    /// brackets; the model is given `<eng-us>: word` and nothing else.
    pub async fn pronounce(&self, word: &str, language: &str) -> PronouncerResult<String> {
        let prompt = prompt(word, language)?;
        let overrides = Seq2SeqOverrides {
            max_length: Some(max_length(word.trim())),
            ..Default::default()
        };
        Ok(self
            .generator
            .generate_with_config(&prompt, &overrides)
            .await?)
    }

    /// The pronunciation of each word, in order, all in `language`. Each is the
    /// same as [`Self::pronounce`] gives for that word.
    pub async fn pronounce_batch(
        &self,
        words: &[&str],
        language: &str,
    ) -> PronouncerResult<Vec<String>> {
        // Every word is checked before any is run.
        for word in words {
            prompt(word, language)?;
        }
        let mut out = Vec::with_capacity(words.len());
        for word in words {
            out.push(self.pronounce(word, language).await?);
        }
        Ok(out)
    }

    /// The registry model, or `None` for a model loaded from a folder.
    pub fn model_type(&self) -> Option<ModelType> {
        self.generator.model_type()
    }

    /// The registry name, or the name of the folder the model was loaded from.
    pub fn model_name(&self) -> &str {
        self.generator.model_name()
    }

    /// Get the device the model is running on.
    pub fn device(&self) -> Device {
        self.generator.device()
    }

    /// Get a reference to the underlying generator.
    pub fn generator(&self) -> &Seq2SeqGenerator {
        &self.generator
    }
}

/// The most tokens to generate for `word`, the decoder's start token included.
/// ByT5 reads and writes bytes, and IPA takes up to about twice a word's bytes
/// (64 for the 34 of "supercalifragilisticexpialidocious"); four times plus 32
/// leaves room for a short word's stress marks and long vowels, and still stops
/// a run that does not end.
pub(crate) fn max_length(word: &str) -> usize {
    32 + 4 * word.len()
}

impl std::fmt::Debug for Pronouncer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pronouncer")
            .field("model", &self.generator.model_name())
            .field("device", &self.generator.device())
            .finish()
    }
}
