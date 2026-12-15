//! ByT5 loaded from its files' bytes, as the browser loads it, against the
//! same files loaded from a folder. The weights are the tiny random T5's,
//! whose 203 tokens hold ByT5's ids for ASCII (a byte's id is the byte plus
//! 3); `tests/tiny/byt5/tokenizer_config.json` is byt5-g2p's.

use std::path::{Path, PathBuf};

use kjarni_models::models::t5::model::T5Model;
use kjarni_transformers::common::{DecodingStrategy, HFGenerationConfig};
use kjarni_transformers::encoder_decoder::{EncoderDecoderGenerator, EncoderDecoderLanguageModel};
use kjarni_transformers::pipeline::Seq2SeqLoader;
use kjarni_transformers::tokenizer::from_dir::{byt5_tokenizer_from_json, load_tokenizer};
use kjarni_transformers::traits::Device;

fn tiny() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/tiny")
}

/// `model.safetensors`, `config.json` and `tokenizer_config.json`, and a
/// folder holding the same three.
fn files() -> anyhow::Result<(Vec<u8>, String, String, tempfile::TempDir)> {
    let weights = std::fs::read(tiny().join("t5/model.safetensors"))?;
    // byt5-g2p names its tokenizer in config.json, as older ByT5
    // checkpoints do; its tokenizer_config.json does not.
    let mut config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(tiny().join("t5/config.json"))?)?;
    config["tokenizer_class"] = "ByT5Tokenizer".into();
    let config = config.to_string();
    let tokenizer = std::fs::read_to_string(tiny().join("byt5/tokenizer_config.json"))?;
    let dir = tempfile::tempdir()?;
    std::fs::write(dir.path().join("model.safetensors"), &weights)?;
    std::fs::write(dir.path().join("config.json"), &config)?;
    std::fs::write(dir.path().join("tokenizer_config.json"), &tokenizer)?;
    Ok((weights, config, tokenizer, dir))
}

#[test]
fn the_byt5_tokenizer_from_json_is_the_one_from_the_folder() -> anyhow::Result<()> {
    let (_, config, tokenizer, dir) = files()?;
    let from_json = byt5_tokenizer_from_json(&tokenizer, &config)?;
    let from_dir = load_tokenizer(dir.path())?;
    for text in ["<eng-us>: hi", "<ice>: þjóðvegur", "<extra_id_0> a</s>", ""] {
        for special in [true, false] {
            assert_eq!(
                from_json.encode(text, special).unwrap().get_ids(),
                from_dir.encode(text, special).unwrap().get_ids(),
                "{text:?}, special tokens {special}"
            );
        }
    }
    // A T5 that does not read bytes is refused.
    let plain_t5 = std::fs::read_to_string(tiny().join("t5/config.json"))?;
    assert!(byt5_tokenizer_from_json("{}", &plain_t5).is_err());
    Ok(())
}

#[tokio::test]
async fn byt5_from_bytes_is_byt5_from_a_folder() -> anyhow::Result<()> {
    let (weights, config, tokenizer, dir) = files()?;
    let mut from_dir: T5Model = Seq2SeqLoader::load_from_pretrained(
        dir.path(),
        Device::Cpu,
        None,
        None,
        HFGenerationConfig::load_or_default(dir.path()),
    )?;
    let mut from_bytes = T5Model::byt5_from_bytes(&weights, &config, &tokenizer)?;

    let prompt = "<eng-us>: hi";
    for end in [true, false] {
        from_dir.set_end_token_on_input(end);
        from_bytes.set_end_token_on_input(end);
        let want: Vec<u32> = prompt
            .bytes()
            .map(|b| u32::from(b) + 3)
            .chain(end.then_some(1))
            .collect();
        assert_eq!(from_dir.encode_input(prompt)?, want, "end token {end}");
        assert_eq!(from_bytes.encode_input(prompt)?, want, "end token {end}");
    }

    let mut config = from_dir.get_generation_config_for_input(prompt);
    config.strategy = DecodingStrategy::Greedy;
    config.max_length = 12;
    config.min_length = 12;
    config.no_repeat_ngram_size = 0;
    config.repetition_penalty = 1.0;
    let a = EncoderDecoderGenerator::new(Box::new(from_dir))?
        .generate(prompt, Some(&config))
        .await?;
    let b = EncoderDecoderGenerator::new(Box::new(from_bytes))?
        .generate(prompt, Some(&config))
        .await?;
    assert!(!a.is_empty());
    assert_eq!(a, b);
    Ok(())
}
