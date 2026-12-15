use std::path::PathBuf;

use super::DEFAULT_MODEL;
use super::model::Speaker;
use super::types::{SpeakOptions, SpeakerError};

/// The tiny random Kokoro kjarni-models tests with, which has no
/// dictionaries: enough to speak phonemes without a download.
fn tiny() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kjarni-models/src/models/kokoro/testdata")
}

async fn tiny_speaker() -> Speaker {
    Speaker::builder("")
        .model_path(tiny())
        .voice("tiny_a")
        .fallback(false)
        .quiet()
        .build()
        .await
        .unwrap()
}

#[tokio::test]
async fn a_model_that_does_not_speak_is_refused_before_any_download() {
    let err = Speaker::builder("minilm-l6-v2")
        .offline()
        .build()
        .await
        .err()
        .unwrap();
    assert!(
        matches!(err, SpeakerError::IncompatibleModel { .. }),
        "{err}"
    );
    let err = Speaker::builder("kokoro-83m")
        .offline()
        .build()
        .await
        .err()
        .unwrap();
    assert!(err.to_string().contains("kokoro-82m"), "{err}");
}

#[tokio::test]
async fn phonemes_speak_in_any_voice_from_a_folder() {
    let speaker = tiny_speaker().await;
    assert_eq!(speaker.voices(), ["tiny_a", "tiny_b"]);
    let speech = speaker
        .speak_phonemes("həlˈO wˈɜɹld.", &SpeakOptions::default())
        .unwrap();
    assert_eq!(speech.sample_rate, 24_000);
    assert!(speech.duration() > 0.0);
    assert_eq!(speech.to_wav().len(), 44 + 2 * speech.samples.len());

    // The same seed gives the same audio; a faster speed, shorter audio.
    let again = speaker
        .speak_phonemes("həlˈO wˈɜɹld.", &SpeakOptions::default())
        .unwrap();
    assert_eq!(speech, again);
    let fast = SpeakOptions {
        speed: Some(2.0),
        ..Default::default()
    };
    assert!(
        speaker
            .speak_phonemes("həlˈO wˈɜɹld.", &fast)
            .unwrap()
            .samples
            .len()
            < speech.samples.len()
    );

    let other = SpeakOptions {
        voice: Some("tiny_b".into()),
        ..Default::default()
    };
    assert_ne!(
        speaker.speak_phonemes("həlˈO wˈɜɹld.", &other).unwrap(),
        speech
    );
}

#[tokio::test]
async fn bad_voices_speeds_and_text_are_errors() {
    let speaker = tiny_speaker().await;
    let voice = SpeakOptions {
        voice: Some("af_nobody".into()),
        ..Default::default()
    };
    let err = speaker.speak_phonemes("ɐ", &voice).unwrap_err();
    assert!(
        matches!(err, SpeakerError::UnknownVoice { .. }) && err.to_string().contains("tiny_a"),
        "{err}"
    );
    for speed in [0.0, -1.0, f32::NAN] {
        let options = SpeakOptions {
            speed: Some(speed),
            ..Default::default()
        };
        assert!(matches!(
            speaker.speak_phonemes("ɐ", &options),
            Err(SpeakerError::InvalidSpeed(_))
        ));
    }
    assert!(matches!(
        speaker.speak_phonemes("  ", &SpeakOptions::default()),
        Err(SpeakerError::EmptyText)
    ));
    // Text needs a voice in a language Kjarni reads, and the dictionaries.
    assert!(matches!(
        speaker.speak("Hello."),
        Err(SpeakerError::UnsupportedLanguage(_))
    ));
    let american = SpeakOptions {
        voice: Some("af_heart".into()),
        ..Default::default()
    };
    assert!(speaker.speak_with("Hello.", &american).is_err());

    let err = Speaker::builder("")
        .model_path(tiny())
        .voice("af_nobody")
        .fallback(false)
        .quiet()
        .build()
        .await
        .err()
        .unwrap();
    assert!(matches!(err, SpeakerError::UnknownVoice { .. }), "{err}");
}

mod kokoro_82m {
    use super::*;

    fn available() -> bool {
        crate::registry::is_model_downloaded(DEFAULT_MODEL).unwrap_or(false)
    }

    async fn load() -> Speaker {
        Speaker::builder(DEFAULT_MODEL)
            .fallback(false)
            .offline()
            .quiet()
            .build()
            .await
            .unwrap()
    }

    /// Kokoro is not in misaki's dictionaries; tomato is, as `təmˈATO`.
    #[tokio::test]
    async fn words_are_read_as_the_user_says() {
        if !available() {
            eprintln!("skipping: kokoro-82m is not downloaded");
            return;
        }
        let dir = std::env::temp_dir().join(format!("kjarni-lexicon-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("names.txt");
        std::fs::write(
            &file,
            "# names\nKokoro  /kˈOkəɹO/\nNguyen  win\ntomato /təmˈɑtO/\n",
        )
        .unwrap();
        let mut speaker = Speaker::builder(DEFAULT_MODEL)
            .fallback(false)
            .offline()
            .quiet()
            .lexicon(&file)
            .pronounce("Kjarni", "/kjˈɑɹni/")
            .build()
            .await
            .unwrap();
        std::fs::remove_file(&file).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        let text = "Kokoro's voice reads Kjarni and Nguyen.";
        assert_eq!(
            speaker.phonemes(text, None).unwrap(),
            "kˈOkəɹOz vˈYs ɹˈidz kjˈɑɹni ænd wˈɪn."
        );
        let built_in = load().await;
        assert_eq!(built_in.phonemes("tomato", None).unwrap(), "təmˈATO");
        assert_eq!(built_in.phonemes("Kokoro", None).unwrap(), "");
        assert_eq!(speaker.phonemes("tomato", None).unwrap(), "təmˈɑtO");
        // Added after the first use, and in a British voice too.
        speaker.pronounce("Kokoro", "/kəkˈɔːɹəʊ/").unwrap();
        assert_eq!(
            speaker.phonemes("Kokoro.", Some("bf_emma")).unwrap(),
            "kəkˈɔːɹəʊ."
        );
        // The markup, where a word is used, as misaki 0.9.4 reads it.
        assert_eq!(
            speaker
                .phonemes("I [read](+2) about [Kokoro](/kˈOkəɹO/).", None)
                .unwrap(),
            "ˌI ɹˈɛd əbˈWt kˈOkəɹO."
        );

        for (word, how, says) in [
            ("Kjarni", "/kjˈɑɹnʏ/", "'ʏ'"),
            ("New York", "/nu jɔɹk/", "single word"),
            ("Kjarni", "", "needs /phonemes/"),
        ] {
            let err = speaker.pronounce(word, how).unwrap_err();
            assert!(
                matches!(&err, SpeakerError::Pronunciation(m) if m.contains(says)),
                "{err}"
            );
        }
        let err = speaker.phonemes("[Kjarni](/kjˈɑɹnʏ/)", None).unwrap_err();
        assert!(matches!(err, SpeakerError::Pronunciation(_)), "{err}");
        let err = speaker.load_lexicon(dir.join("missing.txt")).unwrap_err();
        assert!(matches!(err, SpeakerError::Pronunciation(_)), "{err}");
    }

    #[tokio::test]
    async fn speaks_english_in_american_and_british_voices() {
        if !available() {
            eprintln!("skipping: kokoro-82m is not downloaded");
            return;
        }
        let speaker = load().await;
        assert_eq!(speaker.voices().len(), 54);
        assert_eq!(speaker.default_voice(), "af_heart");
        assert_eq!(
            speaker.phonemes("Hello world.", None).unwrap(),
            "həlˈO wˈɜɹld."
        );
        assert_eq!(
            speaker.phonemes("Hello world.", Some("bm_george")).unwrap(),
            "həlˈQ wˈɜːld."
        );
        let speech = speaker.speak("Hello world.").unwrap();
        assert!(
            (1.0..3.0).contains(&speech.duration()),
            "{}",
            speech.duration()
        );
        let british = SpeakOptions {
            voice: Some("bm_george".into()),
            ..Default::default()
        };
        assert_ne!(
            speaker.speak_with("Hello world.", &british).unwrap(),
            speech
        );
        // A voice in another language speaks phonemes, not English text.
        let spanish = SpeakOptions {
            voice: Some("ef_dora".into()),
            ..Default::default()
        };
        assert!(matches!(
            speaker.speak_with("Hola.", &spanish),
            Err(SpeakerError::UnsupportedLanguage(_))
        ));
        assert!(
            speaker
                .speak_phonemes("ˈola.", &spanish)
                .unwrap()
                .duration()
                > 0.0
        );
    }

    #[tokio::test]
    async fn long_text_is_spoken_in_pieces() {
        if !available() {
            eprintln!("skipping: kokoro-82m is not downloaded");
            return;
        }
        let speaker = load().await;
        let text = "The quick brown fox jumps over the lazy dog. ".repeat(20);
        let pieces: Vec<_> = speaker.stream(&text).unwrap().map(Result::unwrap).collect();
        assert!(pieces.len() > 1, "{} pieces", pieces.len());
        let whole = speaker.speak(&text).unwrap();
        let total: usize = pieces.iter().map(|p| p.samples.len()).sum();
        // Each join overlaps by 10 ms.
        assert_eq!(whole.samples.len(), total - 240 * (pieces.len() - 1));
    }
}

/// On the GPU only the decoder moves; each piece of a longer text gets the
/// noise it has on the CPU, so the audio is the CPU's to rounding. The CPU
/// path is the one checked against PyTorch.
#[tokio::test]
#[ignore = "GPU required"]
async fn tiny_speaker_on_the_gpu_speaks_as_on_the_cpu() {
    let cpu = tiny_speaker().await;
    let gpu = Speaker::builder("")
        .model_path(tiny())
        .voice("tiny_a")
        .fallback(false)
        .gpu()
        .quiet()
        .build()
        .await
        .unwrap();
    assert!(gpu.is_gpu() && !cpu.is_gpu());

    let (_, voice, speed) = cpu.resolve(&SpeakOptions::default()).unwrap();
    let phonemes = "həlˈO wˈɜɹld.";
    let mut first = Vec::new();
    // Each piece of a longer text has its own noise.
    for piece in 0..3 {
        let a = cpu.synthesize(phonemes, &voice, speed, piece).unwrap();
        let b = gpu.synthesize(phonemes, &voice, speed, piece).unwrap();
        assert_eq!(a.len(), b.len());
        let peak = a.iter().fold(0f32, |m, x| m.max(x.abs()));
        let off = a
            .iter()
            .zip(&b)
            .fold(0f32, |m, (x, y)| m.max((x - y).abs()));
        assert!(peak > 0.0);
        assert!(
            off < 1e-5,
            "piece {piece}: GPU differs from CPU by {off} (peak {peak})"
        );
        if piece == 0 {
            first = a;
        } else {
            assert_ne!(a, first, "piece {piece} has the first piece's noise");
        }
    }

    let spoken = gpu
        .speak_phonemes(phonemes, &SpeakOptions::default())
        .unwrap();
    assert_eq!(spoken.samples.len(), first.len());
}
