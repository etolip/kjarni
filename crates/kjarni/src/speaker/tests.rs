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
