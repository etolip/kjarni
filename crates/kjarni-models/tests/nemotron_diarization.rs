//! Nemotron 3 Diarization against transformers 5.25.1
//! (`Nemotron3DiarizationForAudioFrameClassification`, f32 on the CPU,
//! offline mode) on `two_speakers.flac`: Kennedy, then a LibriVox reader, then
//! Kennedy again. The 35 seconds span two chunks, so the speaker cache is
//! filled, compressed and read back. Streamed, against the processor's
//! `set_streaming_mode` and `is_streaming=True` chunks, the cache fills and
//! is compressed hundreds of times.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kjarni_models::models::nemotron_diarization::{NemotronDiarizer, StreamSettings};
use kjarni_transformers::audio::{AudioLoaderConfig, load_audio};
use kjarni_transformers::models::registry::ModelType;

fn samples(name: &str) -> Vec<f32> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kjarni/tests/fixtures")
        .join(name);
    let config = AudioLoaderConfig {
        target_sample_rate: 16_000,
        mono: true,
        normalize: false,
        max_duration_secs: None,
        target_duration_secs: None,
    };
    load_audio(path, &config).unwrap().samples
}

/// The model, loaded once for every test here. Tests run in parallel, and
/// each loading it would download it into the same folder at once.
async fn model() -> &'static Arc<NemotronDiarizer> {
    static MODEL: tokio::sync::OnceCell<Arc<NemotronDiarizer>> = tokio::sync::OnceCell::const_new();
    MODEL
        .get_or_init(|| async {
            Arc::new(
                NemotronDiarizer::from_registry(ModelType::NemotronDiarization, None, true)
                    .await
                    .expect("Nemotron 3 Diarization loads"),
            )
        })
        .await
}

#[tokio::test]
async fn speaker_probabilities_match_transformers() {
    let diarizer = model().await;
    let probs = diarizer
        .speaker_probabilities(&samples("two_speakers.flac"))
        .unwrap();
    assert_eq!(probs.dim(), (3500, 8));

    // `model(**processor(audio)).logits.sigmoid()` at these frames, speakers 0 to 2.
    let reference: [(usize, [f32; 3]); 9] = [
        (50, [0.99022, 0.00135, 0.00081]),
        (400, [0.99206, 0.00222, 0.00087]),
        (1000, [0.99101, 0.00299, 0.00103]),
        (1300, [0.00026, 0.99839, 0.00063]),
        (2000, [0.00026, 0.99841, 0.00061]),
        (2700, [0.0001, 0.8911, 0.00044]),
        (3050, [0.98385, 0.0143, 0.00354]),
        (3300, [0.98331, 0.01308, 0.00322]),
        (3499, [0.84791, 0.01852, 0.00849]),
    ];
    for (frame, want) in reference {
        for (speaker, w) in want.into_iter().enumerate() {
            let got = probs[[frame, speaker]];
            assert!(
                (got - w).abs() < 2e-3,
                "frame {frame}, speaker {speaker}: {got}, not {w}"
            );
        }
    }
    let sum = |s: usize| probs.column(s).sum();
    assert!((sum(0) - 1251.24).abs() < 1.0, "speaker 0 total {}", sum(0));
    assert!((sum(1) - 1512.46).abs() < 1.0, "speaker 1 total {}", sum(1));
}

#[tokio::test]
async fn kennedy_keeps_his_label_when_he_speaks_again() {
    let diarizer = model().await;
    let segments = diarizer.diarize(&samples("two_speakers.flac")).unwrap();
    let got: Vec<(usize, f32, f32)> = segments
        .iter()
        .map(|s| (s.speaker, s.start, s.end))
        .collect();
    // `processor.extract_speaker_dict(logits, attention_mask)`.
    let want = [
        (0, 0.32, 2.35),
        (0, 3.28, 4.77),
        (0, 5.36, 10.64),
        (1, 11.75, 13.40),
        (1, 15.34, 29.00),
        (0, 29.81, 31.84),
        (0, 32.79, 34.16),
        (0, 34.88, 35.00),
    ];
    assert_eq!(got.len(), want.len(), "{got:?}");
    for ((speaker, start, end), (ws, wstart, wend)) in got.into_iter().zip(want) {
        assert_eq!(speaker, ws);
        assert!((start - wstart).abs() < 0.015, "start {start} vs {wstart}");
        assert!((end - wend).abs() < 0.015, "end {end} vs {wend}");
    }
}

/// Streams `audio` in pieces of `piece` samples and returns every row given.
fn streamed(
    model: &Arc<NemotronDiarizer>,
    settings: StreamSettings,
    audio: &[f32],
    piece: usize,
) -> ndarray::Array2<f32> {
    let mut stream = model.stream(settings).unwrap();
    let mut rows = Vec::new();
    for samples in audio.chunks(piece) {
        rows.push(stream.push(samples).unwrap());
    }
    rows.push(stream.finish().unwrap());
    let views: Vec<_> = rows.iter().map(|r| r.view()).collect();
    ndarray::concatenate(ndarray::Axis(0), &views).unwrap()
}

/// Frames, with speakers 0 to 2, and the totals of speakers 0 and 1.
type Streamed = ([(usize, [f32; 3]); 8], [f32; 2]);

fn check_streamed(probs: &ndarray::Array2<f32>, (frames, totals): Streamed) {
    assert_eq!(probs.dim(), (3500, 8));
    for (frame, want) in frames {
        for (speaker, w) in want.into_iter().enumerate() {
            let got = probs[[frame, speaker]];
            assert!(
                (got - w).abs() < 5e-4,
                "frame {frame}, speaker {speaker}: {got}, not {w}"
            );
        }
    }
    for (speaker, want) in totals.into_iter().enumerate() {
        let got = probs.column(speaker).sum();
        assert!(
            (got - want).abs() < 0.05,
            "speaker {speaker} total {got}, not {want}"
        );
    }
}

// The processor's streaming loop from the model card, its
// `model(**inputs, speaker_cache=...).logits` joined and passed through a
// sigmoid. Frames 465 and 535 are where the stream is furthest from the
// whole-recording pass (0.64 and 0.50 for speaker 0 there).
const LOW_LATENCY: Streamed = (
    [
        (5, [0.14442, 0.00033679, 0.00011347]),
        (465, [0.052165, 0.00018687, 9.3716e-05]),
        (535, [0.10466, 0.00011678, 3.2103e-05]),
        (1000, [0.99069, 0.0066629, 0.0025255]),
        (1300, [4.6529e-05, 0.99701, 0.0011412]),
        (2700, [3.3137e-05, 0.846, 0.00023362]),
        (3050, [0.9962, 0.0016525, 0.00042653]),
        (3499, [0.90028, 0.0050087, 0.0026281]),
    ],
    [1205.23, 1509.16],
);

const ULTRA_LOW_LATENCY: Streamed = (
    [
        (5, [0.00069807, 0.00011573, 3.3954e-05]),
        (465, [0.39134, 0.0025762, 0.0010076]),
        (535, [0.098168, 0.00026972, 6.1849e-05]),
        (1000, [0.9922, 0.011595, 0.0041478]),
        (1300, [3.8332e-05, 0.99828, 0.00061917]),
        (2700, [0.00013001, 0.75349, 0.00052286]),
        (3050, [0.99584, 0.0018166, 0.00052499]),
        (3499, [0.90028, 0.0050087, 0.0026281]),
    ],
    [1228.14, 1497.40],
);

#[tokio::test]
async fn streamed_probabilities_match_transformers_streaming() {
    let model = model().await;
    let audio = samples("two_speakers.flac");
    let low = streamed(model, StreamSettings::LOW_LATENCY, &audio, 1237);
    check_streamed(&low, LOW_LATENCY);
    check_streamed(
        &streamed(model, StreamSettings::ULTRA_LOW_LATENCY, &audio, 4000),
        ULTRA_LOW_LATENCY,
    );
    // How the audio is cut into pushes changes nothing.
    assert_eq!(
        low,
        streamed(model, StreamSettings::LOW_LATENCY, &audio, 16_000)
    );
}
