//! Word to IPA: pronunciation with a grapheme-to-phoneme model.
//!
//! byt5-g2p is CharsiuG2P's multilingual ByT5 model, which knows about 100
//! languages by their CharsiuG2P codes: `eng-us`, `eng-uk`, `ice`, `ger`,
//! `fra`, `spa` and so on. Decoding is greedy, so the output is what
//! transformers' `generate()` gives with one beam.
//!
//! # Quick Start
//!
//! ```ignore
//! use kjarni::pronouncer;
//!
//! // One-liner
//! let ipa = pronouncer::pronounce("barbecued", "eng-us").await?; // "ˈbɑɹbɪkˌjud"
//!
//! // Reusable instance
//! let p = Pronouncer::new("byt5-g2p").await?;
//! let ipa = p.pronounce("þjóðvegur", "ice").await?; // "θjouðvɛːɣʏr"
//! let all = p.pronounce_batch(&["tomato", "library"], "eng-us").await?;
//! ```

mod builder;
mod model;
mod types;
mod validation;

pub use builder::PronouncerBuilder;
use kjarni_transformers::models::ModelType;
pub use model::Pronouncer;
pub use types::{PronouncerError, PronouncerResult};
pub use validation::{get_pronunciation_models, language_code, prompt, validate_for_pronunciation};

/// The model a Pronouncer loads when none is named.
pub const DEFAULT_MODEL: &str = "byt5-g2p";

/// The pronunciation of `word` in IPA with the default model.
///
/// # Example
///
/// ```ignore
/// let ipa = kjarni::pronouncer::pronounce("barbecued", "eng-us").await?;
/// ```
pub async fn pronounce(word: &str, language: &str) -> PronouncerResult<String> {
    Pronouncer::new(DEFAULT_MODEL)
        .await?
        .pronounce(word, language)
        .await
}

/// List available pronunciation models.
pub fn available_models() -> Vec<&'static str> {
    validation::get_pronunciation_models()
}

/// Check if a model can be used for pronunciation.
pub fn is_pronunciation_model(model: &str) -> PronouncerResult<()> {
    let model_type = ModelType::from_cli_name(model)
        .ok_or_else(|| PronouncerError::UnknownModel(model.to_string()))?;
    validation::validate_for_pronunciation(model_type)
}

#[cfg(test)]
mod tests;
