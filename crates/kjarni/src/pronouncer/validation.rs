//! Model, language and word validation for pronunciation.

use std::path::Path;

use kjarni_transformers::models::{ModelArchitecture, ModelType};

use super::types::{PronouncerError, PronouncerResult};

/// Validate that a model can be used for pronunciation: a grapheme-to-phoneme
/// model, which in the registry is byt5-g2p or byt5-g2p-tiny.
pub fn validate_for_pronunciation(model_type: ModelType) -> PronouncerResult<()> {
    match model_type {
        ModelType::ByT5G2p | ModelType::ByT5G2pTiny => Ok(()),
        other => Err(PronouncerError::IncompatibleModel {
            model: other.cli_name().to_string(),
            reason: "it is not a grapheme-to-phoneme model. Use byt5-g2p.".to_string(),
        }),
    }
}

/// Check that a model loaded from a folder can pronounce: a T5 model with the
/// ByT5 byte tokenizer, as CharsiuG2P's checkpoints are.
pub fn validate_folder_for_pronunciation(
    name: &str,
    path: &Path,
    architecture: ModelArchitecture,
) -> PronouncerResult<()> {
    let byt5 = kjarni_transformers::tokenizer::from_dir::uses_byt5(path).unwrap_or(false);
    if architecture == ModelArchitecture::T5 && byt5 {
        return Ok(());
    }
    Err(PronouncerError::IncompatibleModel {
        model: name.to_string(),
        reason: "pronunciation loads a ByT5 grapheme-to-phoneme model: model_type t5 in \
                 config.json and ByT5Tokenizer as its tokenizer class."
            .to_string(),
    })
}

/// The language code in `language`, with or without angle brackets:
/// `eng-us` and `<eng-us>` both give `eng-us`. Codes are lowercase.
pub fn language_code(language: &str) -> PronouncerResult<String> {
    let trimmed = language.trim();
    let code = trimmed
        .strip_prefix('<')
        .and_then(|c| c.strip_suffix('>'))
        .unwrap_or(trimmed)
        .trim();
    let valid = !code.is_empty()
        && !code
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '<' | '>' | ':'));
    if valid {
        Ok(code.to_ascii_lowercase())
    } else {
        Err(PronouncerError::InvalidLanguage(language.to_string()))
    }
}

/// The model's input for `word` in `language`, as CharsiuG2P was trained on:
/// `<eng-us>: barbecued`.
pub fn prompt(word: &str, language: &str) -> PronouncerResult<String> {
    let code = language_code(language)?;
    let word = word.trim();
    if word.is_empty() {
        return Err(PronouncerError::EmptyWord);
    }
    Ok(format!("<{code}>: {word}"))
}

/// Get all available pronunciation models.
pub fn get_pronunciation_models() -> Vec<&'static str> {
    ModelType::all()
        .filter(|m| validate_for_pronunciation(*m).is_ok())
        .map(|m| m.cli_name())
        .collect()
}
