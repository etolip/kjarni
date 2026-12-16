//! Qwen3-ForcedAligner's word times against transformers 5.16.1
//! (`Qwen3ASRForTokenClassification` with `prepare_forced_aligner_inputs`
//! and `decode_forced_alignment`, f32 on the CPU). The audio is as Kjarni
//! decodes it, so both sides read the same samples.

use std::path::{Path, PathBuf};

use kjarni_models::models::qwen3_asr::Qwen3ForcedAligner;
use kjarni_transformers::audio::{AudioLoaderConfig, load_audio};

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

/// The aligner's words (what it reads of each written word), start and end.
const KENNEDY: [(&str, f32, f32); 22] = [
    ("And", 0.32, 0.56),
    ("so", 0.64, 0.96),
    ("my", 0.96, 1.28),
    ("fellow", 1.36, 1.68),
    ("Americans", 1.68, 2.16),
    ("ask", 3.28, 3.68),
    ("not", 4.0, 4.32),
    ("what", 5.36, 5.6),
    ("your", 5.6, 5.92),
    ("country", 5.92, 6.4),
    ("can", 6.4, 6.64),
    ("do", 6.64, 6.88),
    ("for", 6.96, 7.04),
    ("you", 7.04, 7.52),
    ("ask", 8.16, 8.48),
    ("what", 8.64, 8.8),
    ("you", 8.8, 9.2),
    ("can", 9.2, 9.44),
    ("do", 9.44, 9.6),
    ("for", 9.68, 9.76),
    ("your", 9.76, 10.0),
    ("country", 10.08, 10.48),
];

const GETTYSBURG: [(&str, f32, f32); 67] = [
    ("This", 0.4, 0.64),
    ("is", 0.64, 0.8),
    ("a", 0.8, 0.8),
    ("Librevox", 0.8, 1.52),
    ("recording", 1.52, 2.16),
    ("All", 2.48, 2.72),
    ("Librevox", 2.72, 3.28),
    ("recordings", 3.36, 3.84),
    ("are", 3.84, 3.92),
    ("in", 3.92, 4.0),
    ("the", 4.0, 4.08),
    ("public", 4.08, 4.4),
    ("domain", 4.4, 5.04),
    ("For", 5.52, 5.76),
    ("more", 5.76, 6.08),
    ("information", 6.08, 6.88),
    ("or", 6.88, 7.04),
    ("to", 7.04, 7.12),
    ("volunteer", 7.12, 7.76),
    ("please", 7.76, 8.08),
    ("visit", 8.08, 8.48),
    ("librevoxorg", 8.48, 9.12),
    ("The", 13.12, 13.2),
    ("Gettysburg", 13.2, 13.92),
    ("Address", 13.92, 14.72),
    ("By", 15.44, 15.6),
    ("Abraham", 15.6, 16.32),
    ("Lincoln", 16.32, 16.8),
    ("November", 17.84, 18.24),
    ("nineteenth", 18.24, 19.04),
    ("Eighteen", 19.76, 20.32),
    ("sixty", 20.32, 20.8),
    ("three", 20.8, 21.36),
    ("Four", 23.28, 23.76),
    ("score", 23.76, 24.56),
    ("and", 24.56, 24.8),
    ("seven", 24.8, 25.28),
    ("years", 25.28, 25.68),
    ("ago", 25.68, 26.16),
    ("our", 26.24, 26.48),
    ("fathers", 26.48, 27.12),
    ("brought", 27.12, 27.44),
    ("forth", 27.44, 28.0),
    ("on", 28.0, 28.16),
    ("this", 28.16, 28.32),
    ("continent", 28.32, 28.96),
    ("a", 29.12, 29.2),
    ("new", 29.2, 29.6),
    ("nation", 29.6, 30.24),
    ("conceived", 30.72, 31.44),
    ("in", 31.44, 31.6),
    ("liberty", 31.6, 32.16),
    ("and", 32.64, 32.8),
    ("dedicated", 32.8, 33.52),
    ("to", 33.6, 33.76),
    ("the", 33.76, 33.84),
    ("proposition", 33.84, 34.8),
    ("that", 35.2, 35.36),
    ("all", 35.36, 35.76),
    ("men", 35.76, 36.08),
    ("are", 36.08, 36.24),
    ("created", 36.24, 36.8),
    ("equal", 36.88, 37.44),
    ("Now", 38.8, 39.36),
    ("we", 39.36, 39.6),
    ("are", 39.6, 39.76),
    ("in", 39.76, 40.0),
];

const KENNEDY_TEXT: &str = "And so, my fellow Americans, ask not what your country can do for you, ask what you can do for your country.";

/// Qwen3-ASR 0.6B's transcript of the clip, numbers and web address included.
const GETTYSBURG_TEXT: &str = "This is a Librevox recording. All Librevox recordings are in the public domain. For more information or to volunteer, please visit librevox.org. The Gettysburg Address. By Abraham Lincoln. November nineteenth. Eighteen sixty three. Four score and seven years ago, our fathers brought forth on this continent a new nation. conceived in liberty, and dedicated to the proposition that all men are created equal. Now we are in.";

fn check(aligner: &Qwen3ForcedAligner, clip: &str, text: &str, expected: &[(&str, f32, f32)]) {
    let words = aligner.align(&samples(clip), text).unwrap();
    assert_eq!(
        words.iter().map(|w| w.text.as_str()).collect::<String>(),
        text,
        "{clip}: the words joined are the transcript"
    );
    assert_eq!(words.len(), expected.len(), "{clip}");
    for (got, (read, start, end)) in words.iter().zip(expected) {
        let kept: String = got
            .text
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '\'')
            .collect();
        assert_eq!(&kept, read, "{clip}");
        assert!(
            (got.start - start).abs() < 1e-4 && (got.end - end).abs() < 1e-4,
            "{clip} {read:?}: {}..{} against {start}..{end}",
            got.start,
            got.end
        );
    }
}

#[tokio::test]
#[ignore = "requires model weights"]
async fn words_are_timed_as_transformers_times_them() {
    let aligner = Qwen3ForcedAligner::from_registry(None, true).await.unwrap();
    check(&aligner, "speech.wav", KENNEDY_TEXT, &KENNEDY);
    check(&aligner, "gettysburg_40s.mp3", GETTYSBURG_TEXT, &GETTYSBURG);
}
