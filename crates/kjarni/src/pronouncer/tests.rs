use super::*;

/// transformers 5.27.1 (torch 2.15.0) on kjarni-ai/g2p_multilingual_byT5_small_100 at
/// 7b8f0762: `<lang>: word` tokenized with `add_special_tokens=False`, as the
/// CharsiuG2P authors do, then `generate()` with `num_beams=1, do_sample=False,
/// max_length=512`, decoded with `skip_special_tokens=True`. None of these
/// reaches the length bound.
mod expected {
    pub const CASES: &[(&str, &str, &str)] = &[
        ("eng-us", "barbecued", "ˈbɑɹbɪkˌjud"),
        ("eng-us", "library", "ˈɫaɪbɹɛˌɹi"),
        ("eng-us", "pronunciation", "pɹoʊˌnənsiˈeɪʃən"),
        ("eng-us", "tomato", "toʊˈmɑtoʊ"),
        ("eng-uk", "tomato", "təmˈɑːtəʊ"),
        ("ice", "þjóðvegur", "θjouðvɛːɣʏr"),
        ("ice", "Reykjavík", "reiːcaviːk"),
        ("ice", "Eyjafjallajökull", "eiːjafjatlajœːkʏtl"),
        ("ger", "Straße", "ˈʃtɾɑːzə"),
        ("ger", "Eichhörnchen", "ˈaeçœɾnçən"),
        ("fra", "grenouille", "gʁənuj"),
        ("spa", "ferrocarril", "ferokaril"),
        ("dut", "gezellig", "ɣəzɛləx"),
        ("pol", "źdźbło", "ʑd͡ʑbwɔ"),
        ("rus", "здравствуйте", "zdrastvʊjtʲe"),
    ];

    /// The longest output of these, 64 bytes from 34.
    pub const LONG_WORD: (&str, &str) = (
        "supercalifragilisticexpialidocious",
        "ˌsupɝˌkæɫəˌfɹædʒəˌɫɪstɪˌsɛkspiəɫɪˈdoʊʃəs",
    );

    /// How many tokens transformers' output for `LONG_WORD` takes, the decoder's
    /// start token and the end token included, and for "a".
    pub const LONG_WORD_TOKENS: usize = 66;
    pub const A_TOKENS: usize = 7;
}

mod validation_tests {
    use crate::pronouncer::model::max_length;
    use crate::pronouncer::validation::*;
    use crate::pronouncer::{PronouncerError, available_models, is_pronunciation_model};
    use kjarni_transformers::models::{ModelArchitecture, ModelType};

    #[test]
    fn a_language_code_is_taken_with_or_without_angle_brackets() {
        assert_eq!(language_code("eng-us").unwrap(), "eng-us");
        assert_eq!(language_code("<eng-us>").unwrap(), "eng-us");
        assert_eq!(language_code(" <ice> ").unwrap(), "ice");
        assert_eq!(language_code("ENG-UK").unwrap(), "eng-uk");
    }

    #[test]
    fn an_empty_or_malformed_language_is_rejected() {
        for bad in [
            "",
            "  ",
            "<>",
            "< >",
            "eng us",
            "<eng-us>:",
            "<eng-us",
            "a<b",
        ] {
            assert!(
                matches!(language_code(bad), Err(PronouncerError::InvalidLanguage(_))),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn the_prompt_is_the_code_and_the_word_and_nothing_else() {
        assert_eq!(
            prompt("barbecued", "eng-us").unwrap(),
            "<eng-us>: barbecued"
        );
        assert_eq!(prompt(" þjóðvegur\n", "<ice>").unwrap(), "<ice>: þjóðvegur");
    }

    #[test]
    fn an_empty_word_is_rejected() {
        assert!(matches!(
            prompt("  ", "eng-us"),
            Err(PronouncerError::EmptyWord)
        ));
    }

    #[test]
    fn byt5_g2p_models_are_the_registry_pronunciation_models() {
        assert!(validate_for_pronunciation(ModelType::ByT5G2p).is_ok());
        assert!(validate_for_pronunciation(ModelType::ByT5G2pTiny).is_ok());
        assert!(is_pronunciation_model("byt5-g2p").is_ok());
        assert!(is_pronunciation_model("byt5-g2p-tiny").is_ok());
        assert_eq!(available_models(), ["byt5-g2p", "byt5-g2p-tiny"]);
    }

    #[test]
    fn other_models_are_rejected() {
        assert!(matches!(
            is_pronunciation_model("flan-t5-base"),
            Err(PronouncerError::IncompatibleModel { .. })
        ));
        assert!(matches!(
            is_pronunciation_model("no-such-model"),
            Err(PronouncerError::UnknownModel(_))
        ));
    }

    #[test]
    fn a_folder_needs_t5_with_the_byt5_tokenizer() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), r#"{"model_type": "t5"}"#).unwrap();
        assert!(validate_folder_for_pronunciation("x", dir.path(), ModelArchitecture::T5).is_err());
        std::fs::write(
            dir.path().join("tokenizer_config.json"),
            r#"{"tokenizer_class": "ByT5Tokenizer"}"#,
        )
        .unwrap();
        assert!(validate_folder_for_pronunciation("x", dir.path(), ModelArchitecture::T5).is_ok());
        assert!(
            validate_folder_for_pronunciation("x", dir.path(), ModelArchitecture::Bart).is_err()
        );
    }

    #[test]
    fn the_length_bound_covers_what_transformers_generates() {
        let (long, _) = super::expected::LONG_WORD;
        assert!(max_length(long) >= super::expected::LONG_WORD_TOKENS);
        assert!(max_length("a") >= super::expected::A_TOKENS);
        for (_, word, ipa) in super::expected::CASES {
            // Each output byte is a token, with the start and end tokens.
            assert!(max_length(word) >= ipa.len() + 2, "{word}");
        }
    }

    #[test]
    fn test_error_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<PronouncerError>();
    }
}

mod byt5_g2p_tests {
    use super::expected::*;
    use super::*;

    fn model_available() -> bool {
        crate::registry::is_model_downloaded(DEFAULT_MODEL).unwrap_or(false)
    }

    async fn load() -> Pronouncer {
        Pronouncer::builder(DEFAULT_MODEL)
            .cpu()
            .offline()
            .quiet()
            .build()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn matches_transformers_greedy() {
        if !model_available() {
            eprintln!("skipping: byt5-g2p is not downloaded");
            return;
        }
        let p = load().await;
        for &(language, word, ipa) in CASES {
            assert_eq!(p.pronounce(word, language).await.unwrap(), ipa, "{word}");
        }
        let (word, ipa) = LONG_WORD;
        assert_eq!(p.pronounce(word, "eng-us").await.unwrap(), ipa);
    }

    #[tokio::test]
    async fn a_batch_is_each_word_alone() {
        if !model_available() {
            eprintln!("skipping: byt5-g2p is not downloaded");
            return;
        }
        let p = load().await;
        let words = ["barbecued", "library", "pronunciation", "tomato"];
        let ipa = p.pronounce_batch(&words, "<eng-us>").await.unwrap();
        assert_eq!(
            ipa,
            ["ˈbɑɹbɪkˌjud", "ˈɫaɪbɹɛˌɹi", "pɹoʊˌnənsiˈeɪʃən", "toʊˈmɑtoʊ"]
        );
        assert!(p.pronounce_batch(&[], "eng-us").await.unwrap().is_empty());
        assert!(matches!(
            p.pronounce_batch(&["tomato", " "], "eng-us").await,
            Err(PronouncerError::EmptyWord)
        ));
    }

    #[tokio::test]
    async fn loads_from_a_folder() {
        if !model_available() {
            eprintln!("skipping: byt5-g2p is not downloaded");
            return;
        }
        let dir =
            ModelType::ByT5G2p.cache_dir(&kjarni_transformers::models::get_default_cache_dir());
        let p = Pronouncer::builder("")
            .model_path(dir)
            .cpu()
            .quiet()
            .build()
            .await
            .unwrap();
        assert!(p.model_type().is_none());
        assert_eq!(
            p.pronounce("þjóðvegur", "ice").await.unwrap(),
            "θjouðvɛːɣʏr"
        );
    }
}
