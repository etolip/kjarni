//! byt5-g2p as the fallback for words the dictionaries lack: CharsiuG2P's
//! IPA, in the symbols Kokoro was trained on.

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use anyhow::Result;
use kjarni_transformers::common::{DecodingStrategy, GenerationConfig};
use kjarni_transformers::encoder_decoder::{EncoderDecoderGenerator, EncoderDecoderLanguageModel};
#[cfg(not(target_arch = "wasm32"))]
use kjarni_transformers::{
    common::HFGenerationConfig, models::ModelType, pipeline::Seq2SeqLoader, traits::Device,
};

use super::Fallback;
use super::lexicon::{PRIMARY, SECONDARY, is_vowel};
use crate::models::t5::model::T5Model;

const US_SYMBOLS: &str = "AIOWYbdfhijklmnpstuvwzæðŋɑɔəɛɜɡɪɹɾʃʊʌʒʤʧˈˌθᵊᵻʔ";
const GB_SYMBOLS: &str = "AIQWYabdfhijklmnpstuvwzðŋɑɒɔəɛɜɡɪɹʃʊʌʒʤʧˈˌːθᵊ";

/// CharsiuG2P's IPA in misaki's symbols. Diphthongs and affricates become
/// misaki's single letters (`aɪ` is `I`), r-coloured vowels its spelled-out
/// ones, and American and British vowels differ as in misaki; stress marks
/// move to just before the vowel they stress, where misaki has them.
pub fn ipa_to_misaki(ipa: &str, british: bool) -> String {
    let mut s = ipa
        .replace(['\u{361}', '\u{35c}', '.', '-'], "")
        .replace("ɫ", "l")
        .replace('g', "ɡ")
        .replace(['r', 'ɻ'], "ɹ")
        .replace("dʒ", "ʤ")
        .replace("tʃ", "ʧ")
        .replace("aɪ", "I")
        .replace("aʊ", "W")
        .replace("eɪ", "A")
        .replace("ɔɪ", "Y")
        .replace('ɚ', "əɹ")
        .replace('ɐ', "ə")
        .replace(['x', 'ç'], "k")
        .replace('ɬ', "l")
        .replace('ʲ', "")
        .replace('ʍ', "w")
        .replace('ɨ', "ᵻ")
        .replace('ʉ', "u");
    // An r-coloured vowel is "ɜɹ" (British "ɜː") where it is stressed and
    // "əɹ" ("ə") where it is not.
    let mut stressed = false;
    let mut coloured = String::with_capacity(s.len());
    for c in s.chars() {
        if c == PRIMARY || c == SECONDARY {
            stressed = true;
            coloured.push(c);
        } else if c == 'ɝ' {
            coloured.push_str(match (stressed, british) {
                (true, false) => "ɜɹ",
                (false, false) => "əɹ",
                (true, true) => "ɜː",
                (false, true) => "ə",
            });
            stressed = false;
        } else {
            if "aeiouyɑæɛɪɔʊʌəɜɒɐøœAIOQWY".contains(c) {
                stressed = false;
            }
            coloured.push(c);
        }
    }
    s = coloured;
    if british {
        s = s
            .replace("əʊ", "Q")
            .replace("oʊ", "Q")
            .replace("eə", "ɛː")
            .replace("iə", "ɪə")
            .replace('æ', "a")
            .replace('e', "ɛ")
            .replace('o', "ɔ");
    } else {
        s = s
            .replace("oʊ", "O")
            .replace("əʊ", "O")
            .replace('ɒ', "ɑ")
            .replace('ː', "")
            .replace('e', "ɛ")
            .replace('o', "ɔ")
            .replace('a', "æ");
    }
    let allowed = if british { GB_SYMBOLS } else { US_SYMBOLS };
    let chars: Vec<char> = s.chars().filter(|c| allowed.contains(*c)).collect();
    // A stress mark before its syllable's onset moves to its vowel.
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut pending: Option<char> = None;
    for c in chars {
        if c == PRIMARY || c == SECONDARY {
            pending = Some(c);
        } else {
            if is_vowel(c)
                && let Some(mark) = pending.take()
            {
                out.push(mark);
            }
            out.push(c);
        }
    }
    out.into_iter().collect()
}

/// byt5-g2p, asked for a word as `<eng-us>: word` and decoded greedily.
pub struct Byt5Fallback {
    generator: EncoderDecoderGenerator,
    config: GenerationConfig,
    british: bool,
}

impl Byt5Fallback {
    pub fn new(mut model: T5Model, british: bool) -> Result<Self> {
        // As the authors prompt it: `<eng-us>: word` with no `</s>` after.
        model.set_end_token_on_input(false);
        let mut config = model.get_generation_config_for_input("");
        config.strategy = DecodingStrategy::Greedy;
        config.no_repeat_ngram_size = 0;
        config.min_length = 0;
        config.repetition_penalty = 1.0;
        Ok(Self {
            generator: EncoderDecoderGenerator::new(Box::new(model))?,
            config,
            british,
        })
    }

    /// byt5-g2p from the bytes of its three files, on the CPU, as the browser
    /// loads it; see [`T5Model::byt5_from_bytes`].
    pub fn from_bytes(
        safetensors: &[u8],
        config_json: &str,
        tokenizer_config_json: &str,
        british: bool,
    ) -> Result<Self> {
        let model = T5Model::byt5_from_bytes(safetensors, config_json, tokenizer_config_json)?;
        Self::new(model, british)
    }

    /// byt5-g2p from a folder, such as its place in the cache, on the CPU.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_folder(dir: &std::path::Path, british: bool) -> Result<Self> {
        let model: T5Model = Seq2SeqLoader::load_from_pretrained(
            dir,
            Device::Cpu,
            None,
            None,
            HFGenerationConfig::load_or_default(dir),
        )?;
        Self::new(model, british)
    }

    /// byt5-g2p from the registry, downloaded on first use, on the CPU.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn from_registry(british: bool, cache_dir: Option<PathBuf>) -> Result<Self> {
        let model =
            T5Model::from_registry(ModelType::ByT5G2p, cache_dir, Device::Cpu, None, None).await?;
        Self::new(model, british)
    }

    /// Reads words as British English, or American.
    pub fn set_british(&mut self, british: bool) {
        self.british = british;
    }

    /// The IPA byt5-g2p writes for `word`, as CharsiuG2P writes it.
    pub async fn ipa(&self, word: &str) -> Result<String> {
        let language = if self.british { "eng-uk" } else { "eng-us" };
        let mut config = self.config.clone();
        // IPA runs to about twice a word's bytes; the bound leaves room.
        config.max_length = 32 + 4 * word.len();
        self.generator
            .generate(&format!("<{language}>: {word}"), Some(&config))
            .await
    }
}

impl Fallback for Byt5Fallback {
    fn phonemes(&self, word: &str) -> Result<Option<String>> {
        let ipa = pollster::block_on(self.ipa(word))?;
        let ps = ipa_to_misaki(&ipa, self.british);
        Ok((!ps.is_empty()).then_some(ps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// byt5-g2p's IPA for words misaki's dictionaries have, against them.
    #[test]
    fn charsiu_ipa_becomes_misakis_symbols() {
        let us = [
            ("ˈboʊt", "bˈOt"),
            ("ˈtaɪm", "tˈIm"),
            ("ˈnaʊ", "nˈW"),
            ("ˈbɔɪ", "bˈY"),
            ("ˈtʃɝtʃ", "ʧˈɜɹʧ"),
            ("ˈfɑðɝ", "fˈɑðəɹ"),
            ("ˈstɑɹt", "stˈɑɹt"),
            ("ˈkjʊɹ", "kjˈʊɹ"),
            ("ˈɹeɪkjəˌvik", "ɹˈAkjəvˌik"),
        ];
        for (ipa, want) in us {
            assert_eq!(ipa_to_misaki(ipa, false), want, "{ipa}");
        }
        let gb = [
            ("bˈəʊt", "bˈQt"),
            ("wˈɜːld", "wˈɜːld"),
            ("dʒˈʌdʒ", "ʤˈʌʤ"),
            ("bˈɑːθ", "bˈɑːθ"),
            ("lˈɒt", "lˈɒt"),
        ];
        for (ipa, want) in gb {
            assert_eq!(ipa_to_misaki(ipa, true), want, "{ipa}");
        }
    }
}
