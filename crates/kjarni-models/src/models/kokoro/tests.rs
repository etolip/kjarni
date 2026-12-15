//! The tiny random Kokoro in `testdata`, which `make.py` describes, against
//! what Kokoro's PyTorch code computed with it.

use std::path::PathBuf;

use super::{KokoroModel, Noise, Prosody};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/models/kokoro/testdata")
}

fn floats(v: &serde_json::Value) -> Vec<f32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap() as f32)
        .collect()
}

fn worst(got: &[f32], want: &[f32]) -> f32 {
    assert_eq!(got.len(), want.len());
    got.iter()
        .zip(want)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f32::max)
}

#[test]
fn tiny_kokoro_matches_pytorch() {
    let model = KokoroModel::from_folder(&dir()).unwrap();
    assert_eq!(model.voices().collect::<Vec<_>>(), ["tiny_a", "tiny_b"]);
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir().join("expected.json")).unwrap())
            .unwrap();
    for case in expected["cases"].as_array().unwrap() {
        let phonemes = case["phonemes"].as_str().unwrap();
        let voice = model.voice(case["voice"].as_str().unwrap()).unwrap();
        let speed = case["speed"].as_f64().unwrap() as f32;
        let seed = case["seed"].as_u64().unwrap();
        let out = model
            .synthesize(phonemes, &voice, speed, Noise::Seed(seed))
            .unwrap();
        let ids: Vec<u32> = serde_json::from_value(case["ids"].clone()).unwrap();
        let durations: Vec<usize> = serde_json::from_value(case["durations"].clone()).unwrap();
        assert_eq!(out.ids, ids, "{phonemes}");
        assert_eq!(out.durations, durations, "{phonemes}");
        let (f0, energy, audio) = (
            floats(&case["f0"]),
            floats(&case["energy"]),
            floats(&case["audio"]),
        );
        let f0_off = worst(&out.f0, &f0);
        assert!(f0_off < 1e-4, "{phonemes}: F0 off by {f0_off}");

        // From PyTorch's prosody, the decoder's audio matches to 1e-4.
        let style = voice.style(phonemes.chars().count());
        let prosody = Prosody {
            durations,
            f0,
            energy,
            ..model.predict(&ids, style, speed).unwrap()
        };
        let decoded = model.decode(&prosody, style, Noise::Seed(seed)).unwrap();
        let decoded_off = worst(&decoded, &audio);
        assert!(
            decoded_off < 1e-4,
            "{phonemes}: decoded audio off by {decoded_off}"
        );

        // End to end, F0's last digits move the harmonics' phase, and the
        // vocoder reads the phase of their spectrum: within 1e-4 of the peak.
        let peak = audio.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let off = worst(&out.audio, &audio);
        assert!(
            off < 1e-4 * peak,
            "{phonemes}: audio off by {off}, peak {peak}"
        );
    }
}

/// The noise can be given rather than drawn, in the shape the durations
/// call for.
#[test]
fn tiny_kokoro_takes_noise_as_given() {
    let model = KokoroModel::from_folder(&dir()).unwrap();
    let voice = model.voice("tiny_a").unwrap();
    let phonemes = "həlˈO wˈɜɹld.";
    let ids = model.tokenize(phonemes).unwrap();
    let style = voice.style(phonemes.chars().count());
    let prosody = model.predict(&ids, style, 1.0).unwrap();
    let shape = model.noise_shape(&prosody.durations);
    assert_eq!(shape.1, 9);
    let drawn = super::gaussian_noise(3, shape.0 * shape.1);
    let given = ndarray::Array2::from_shape_vec(shape, drawn).unwrap();
    let a = model.decode(&prosody, style, Noise::Seed(3)).unwrap();
    let b = model.decode(&prosody, style, Noise::Given(given)).unwrap();
    assert_eq!(a, b);
    let wrong = ndarray::Array2::zeros((shape.0 - 1, shape.1));
    assert!(model.decode(&prosody, style, Noise::Given(wrong)).is_err());
}

/// The GPU decoder from PyTorch's prosody: the same audio as PyTorch's and
/// the CPU decoder's, to float rounding.
#[tokio::test]
#[ignore = "GPU required"]
async fn tiny_kokoro_gpu_decoder_matches_pytorch() {
    let context = kjarni_transformers::WgpuContext::new().await.unwrap();
    let model = KokoroModel::from_folder(&dir()).unwrap();
    let gpu = model.gpu_decoder(&context).unwrap();
    // Patches a few rows at a time, as long speech takes them.
    let mut split = model.gpu_decoder(&context).unwrap();
    split.set_patch_floats(1000);
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir().join("expected.json")).unwrap())
            .unwrap();
    for case in expected["cases"].as_array().unwrap() {
        let phonemes = case["phonemes"].as_str().unwrap();
        let voice = model.voice(case["voice"].as_str().unwrap()).unwrap();
        let speed = case["speed"].as_f64().unwrap() as f32;
        let seed = case["seed"].as_u64().unwrap();
        let ids: Vec<u32> = serde_json::from_value(case["ids"].clone()).unwrap();
        let durations: Vec<usize> = serde_json::from_value(case["durations"].clone()).unwrap();
        let style = voice.style(phonemes.chars().count());
        let prosody = Prosody {
            durations,
            f0: floats(&case["f0"]),
            energy: floats(&case["energy"]),
            ..model.predict(&ids, style, speed).unwrap()
        };
        let audio = floats(&case["audio"]);
        let peak = audio.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let on_gpu = model
            .decode_gpu(&gpu, &prosody, style, Noise::Seed(seed))
            .await
            .unwrap();
        let on_cpu = model.decode(&prosody, style, Noise::Seed(seed)).unwrap();
        let in_parts = model
            .decode_gpu(&split, &prosody, style, Noise::Seed(seed))
            .await
            .unwrap();
        let off = worst(&on_gpu, &audio);
        let off_cpu = worst(&on_gpu, &on_cpu);
        let off_parts = worst(&in_parts, &audio);
        println!(
            "{phonemes}: GPU off PyTorch by {off:.2e}, off CPU by {off_cpu:.2e}, \
             in parts {off_parts:.2e}, peak {peak:.3}"
        );
        assert!(off < 1e-5, "{phonemes}: GPU audio off by {off}");
        assert!(
            off_cpu < 1e-5,
            "{phonemes}: GPU and CPU audio differ by {off_cpu}"
        );
        assert!(
            off_parts < 1e-5,
            "{phonemes}: GPU audio in parts off by {off_parts}"
        );
    }
}

/// `model.kjq` is the tiny Kokoro as `quantize_model.py --format kokoro`
/// writes it: f16, with the decoder's weights block-quantised to int8. It
/// predicts the same durations as PyTorch, and its audio is 24 dB above the
/// difference from PyTorch's: what int8 in the decoder costs, and far from the
/// NaN an alpha quantised to zero gives.
#[test]
fn tiny_kokoro_kjq_speaks_as_pytorch_does() {
    let kjq = std::fs::read(dir().join("model.kjq")).unwrap();
    let voices = std::fs::read(dir().join("voices.safetensors")).unwrap();
    let model = KokoroModel::from_bytes("", &kjq, &voices).unwrap();
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir().join("expected.json")).unwrap())
            .unwrap();
    let mut checked = 0;
    for case in expected["cases"].as_array().unwrap() {
        // tiny_b is a .pt file beside the folder; the voices file has tiny_a.
        let Ok(voice) = model.voice(case["voice"].as_str().unwrap()) else {
            continue;
        };
        let phonemes = case["phonemes"].as_str().unwrap();
        let speed = case["speed"].as_f64().unwrap() as f32;
        let seed = case["seed"].as_u64().unwrap();
        let out = model
            .synthesize(phonemes, &voice, speed, Noise::Seed(seed))
            .unwrap();
        let durations: Vec<usize> = serde_json::from_value(case["durations"].clone()).unwrap();
        assert_eq!(out.durations, durations, "{phonemes}");
        let audio = floats(&case["audio"]);
        let signal: f32 = audio.iter().map(|v| v * v).sum();
        let noise: f32 = out
            .audio
            .iter()
            .zip(&audio)
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        let snr = 10.0 * (signal / noise).log10();
        assert!(
            snr > 20.0,
            "{phonemes}: {snr} dB from PyTorch's audio, 24.1 expected"
        );
        checked += 1;
    }
    assert_eq!(checked, 1);
}

/// A voice added after loading speaks as it would have from the start.
#[test]
fn tiny_kokoro_adds_voices_after_loading() {
    let weights = std::fs::read(dir().join("model.safetensors")).unwrap();
    let config = std::fs::read_to_string(dir().join("config.json")).unwrap();
    let voices = std::fs::read(dir().join("voices.safetensors")).unwrap();
    let mut model = KokoroModel::from_bytes(&config, &weights, &voices).unwrap();
    assert!(model.voice("copy").is_err());

    // tiny_a's pack again, under another name, as a one-voice file.
    let st = safetensors::SafeTensors::deserialize(&voices).unwrap();
    let pack = st.tensor("tiny_a").unwrap();
    let file = safetensors::serialize(
        [(
            "copy",
            safetensors::tensor::TensorView::new(pack.dtype(), pack.shape().to_vec(), pack.data())
                .unwrap(),
        )],
        &None,
    )
    .unwrap();
    model.add_voices(&file).unwrap();

    assert_eq!(model.voices().collect::<Vec<_>>(), ["copy", "tiny_a"]);
    let phonemes = "həlˈO wˈɜɹld.";
    let a = model.voice("tiny_a").unwrap();
    let b = model.voice("copy").unwrap();
    let say = |v| {
        model
            .synthesize(phonemes, v, 1.0, Noise::Seed(1))
            .unwrap()
            .audio
    };
    assert_eq!(say(&a), say(&b));
}
