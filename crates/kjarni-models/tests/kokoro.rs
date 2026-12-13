//! Kokoro-82M against Kokoro's own PyTorch code: the references in
//! `crates/kjarni/tests/parity/kokoro-82m.json`, written by `tts.py` there
//! with kokoro 0.9.4 in float32 on the CPU, and the same noise.
//!
//! The weights are the download Kjarni ships, `kjarni-ai/Kokoro-82M`, a
//! safetensors conversion of the `.pth` checkpoint the references name at
//! its commit; `loads_hexgrads_pth_checkpoint` below covers that `.pth`
//! path directly, on a single case.

use std::path::{Path, PathBuf};

use kjarni_models::models::kokoro::{KokoroModel, Noise, Prosody};
use kjarni_transformers::models::ModelType;
use kjarni_transformers::models::registry::{download_file, get_default_cache_dir};
use serde::Deserialize;
use tokio::sync::OnceCell;

#[derive(Deserialize)]
struct Reference {
    source: Source,
    speed: f32,
    audio_stride: usize,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Source {
    repo: String,
    commit: String,
    checkpoint: String,
}

#[derive(Deserialize)]
struct Case {
    voice: String,
    phonemes: String,
    seed: u64,
    ids: Vec<u32>,
    durations: Vec<usize>,
    f0: Vec<f32>,
    energy: Vec<f32>,
    samples: usize,
    audio: Vec<f32>,
    one_thread: OneThread,
}

/// How far PyTorch on one thread is from its own reference.
#[derive(Deserialize)]
struct OneThread {
    f0_max_difference: f32,
    audio_snr_db: f64,
}

fn reference() -> Reference {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kjarni/tests/parity/kokoro-82m.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

static MODEL: OnceCell<KokoroModel> = OnceCell::const_new();

/// The download Kjarni ships, `kjarni-ai/Kokoro-82M`.
async fn model() -> &'static KokoroModel {
    MODEL
        .get_or_init(|| async {
            KokoroModel::from_registry(ModelType::Kokoro82M, None, true)
                .await
                .unwrap()
        })
        .await
}

/// hexgrad's `.pth` checkpoint loads and speaks, at the references' commit so
/// the download is pinned; not checked against PyTorch here, which the
/// safetensors tests below already do for the same weights.
#[tokio::test]
#[ignore = "downloads hexgrad/Kokoro-82M (355 MB)"]
async fn loads_hexgrads_pth_checkpoint() {
    let r = reference();
    let case = &r.cases[0];
    let dir: PathBuf = get_default_cache_dir().join("hexgrad_Kokoro-82M");
    std::fs::create_dir_all(dir.join("voices")).unwrap();
    let base = format!(
        "https://huggingface.co/{}/resolve/{}/",
        r.source.repo, r.source.commit
    );
    for file in ["config.json".to_string(), r.source.checkpoint.clone()] {
        download_file(&dir, &file, &format!("{base}{file}"), true)
            .await
            .unwrap();
    }
    let voice = format!("voices/{}.pt", case.voice);
    download_file(&dir, &voice, &format!("{base}{voice}"), true)
        .await
        .unwrap();

    let model = KokoroModel::from_folder(&dir).unwrap();
    let voice = model.voice(&case.voice).unwrap();
    let out = model
        .synthesize(&case.phonemes, &voice, r.speed, Noise::Seed(case.seed))
        .unwrap();
    assert_eq!(out.audio.len(), case.samples);
}

fn every(audio: &[f32], stride: usize) -> Vec<f32> {
    audio.iter().step_by(stride).copied().collect()
}

/// The largest difference, and the signal-to-error ratio in dB.
fn compare(got: &[f32], want: &[f32]) -> (f32, f64) {
    assert_eq!(got.len(), want.len());
    let worst = got
        .iter()
        .zip(want)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max);
    let error: f64 = got
        .iter()
        .zip(want)
        .map(|(a, b)| ((a - b) as f64).powi(2))
        .sum();
    let signal: f64 = want.iter().map(|&b| (b as f64).powi(2)).sum();
    (worst, 10.0 * (signal / error).log10())
}

#[tokio::test]
#[ignore = "downloads hexgrad/Kokoro-82M (355 MB)"]
async fn tokens_durations_and_f0_match_pytorch() {
    let model = model().await;
    let r = reference();
    for case in &r.cases {
        let voice = model.voice(&case.voice).unwrap();
        let ids = model.tokenize(&case.phonemes).unwrap();
        assert_eq!(ids, case.ids, "{}", case.phonemes);
        let style = voice.style(case.phonemes.chars().count());
        let prosody = model.predict(&ids, style, r.speed).unwrap();
        assert_eq!(prosody.durations, case.durations, "{}", case.phonemes);
        // F0 runs to a few hundred Hz. PyTorch on one thread is up to 2.2e-3
        // Hz from its own reference.
        let (f0, _) = compare(&prosody.f0, &case.f0);
        let (energy, _) = compare(&prosody.energy, &case.energy);
        println!(
            "{} {}: f0 within {f0:e} (PyTorch on one thread {:e}), energy {energy:e}",
            case.voice, case.seed, case.one_thread.f0_max_difference
        );
        assert!(f0 < 5e-3, "f0 off by {f0} for {}", case.phonemes);
        assert!(
            energy < 1e-4,
            "energy off by {energy} for {}",
            case.phonemes
        );
    }
}

/// The decoder alone, from PyTorch's durations, F0 and energy, and the same
/// noise: the waveform matches to 1e-4. End to end it differs more, as
/// below.
#[tokio::test]
#[ignore = "downloads hexgrad/Kokoro-82M (355 MB)"]
async fn the_decoder_matches_pytorch_from_its_prosody() {
    let model = model().await;
    let r = reference();
    for case in &r.cases {
        let voice = model.voice(&case.voice).unwrap();
        let style = voice.style(case.phonemes.chars().count());
        let ours = model.predict(&case.ids, style, r.speed).unwrap();
        let prosody = Prosody {
            durations: case.durations.clone(),
            f0: case.f0.clone(),
            energy: case.energy.clone(),
            text: ours.text,
        };
        let audio = model
            .decode(&prosody, style, Noise::Seed(case.seed))
            .unwrap();
        assert_eq!(audio.len(), case.samples);
        let (worst, snr) = compare(&every(&audio, r.audio_stride), &case.audio);
        println!(
            "{} {}: decoder within {worst:e}, {snr:.1} dB",
            case.voice, case.seed
        );
        assert!(worst < 1e-4, "off by {worst} for {}", case.phonemes);
    }
}

/// End to end, F0's last digits move the phase of the harmonic source, and
/// the vocoder reads the phase of that source's spectrum, which swings
/// widely where the spectrum is near zero. PyTorch itself, on one thread
/// rather than all of them, is 35 to 59 dB from its own reference.
#[tokio::test]
#[ignore = "downloads hexgrad/Kokoro-82M (355 MB)"]
async fn speech_matches_pytorch() {
    let model = model().await;
    let r = reference();
    let mut seconds = 0.0;
    let mut spoken = 0.0;
    for case in &r.cases {
        let voice = model.voice(&case.voice).unwrap();
        let start = std::time::Instant::now();
        let out = model
            .synthesize(&case.phonemes, &voice, r.speed, Noise::Seed(case.seed))
            .unwrap();
        seconds += start.elapsed().as_secs_f64();
        spoken += out.audio.len() as f64 / model.sample_rate() as f64;
        assert_eq!(out.durations, case.durations);
        assert_eq!(out.audio.len(), case.samples);
        let (worst, snr) = compare(&every(&out.audio, r.audio_stride), &case.audio);
        println!(
            "{} {}: audio within {worst:e}, {snr:.1} dB (PyTorch on one thread {:.1} dB)",
            case.voice, case.seed, case.one_thread.audio_snr_db
        );
        assert!(snr > 30.0, "{snr:.1} dB from PyTorch for {}", case.phonemes);
    }
    println!(
        "{spoken:.1} s of speech in {seconds:.1} s: real-time factor {:.3}",
        seconds / spoken
    );
}
