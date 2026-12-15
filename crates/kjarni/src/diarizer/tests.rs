use super::*;

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// `processor.extract_speaker_dict(logits, attention_mask)` from
/// transformers 5.25.1 on `two_speakers.flac`: Kennedy, a LibriVox reader,
/// then Kennedy again. As (speaker, start, end).
const TWO_SPEAKERS: [(usize, f32, f32); 8] = [
    (0, 0.32, 2.35),
    (0, 3.28, 4.77),
    (0, 5.36, 10.64),
    (1, 11.75, 13.40),
    (1, 15.34, 29.00),
    (0, 29.81, 31.84),
    (0, 32.79, 34.16),
    (0, 34.88, 35.00),
];

fn turns(d: &Diarization) -> Vec<(usize, f32, f32)> {
    d.turns
        .iter()
        .map(|t| (t.speaker, t.start, t.end))
        .collect()
}

#[tokio::test]
#[ignore = "requires model weights"]
async fn a_file_is_diarized_as_transformers_does() {
    let diarizer = Diarizer::builder().quiet().build().await.unwrap();
    let got = diarizer.diarize_file(fixture("two_speakers.flac")).unwrap();
    assert_eq!(got.speakers, 2);
    assert!(
        (got.duration_secs - 35.0).abs() < 0.05,
        "{}",
        got.duration_secs
    );
    let got = turns(&got);
    assert_eq!(got.len(), TWO_SPEAKERS.len(), "{got:?}");
    // Within a frame, 10 ms.
    for ((speaker, start, end), (ws, wstart, wend)) in got.into_iter().zip(TWO_SPEAKERS) {
        assert_eq!(speaker, ws);
        assert!((start - wstart).abs() < 0.015, "start {start} vs {wstart}");
        assert!((end - wend).abs() < 0.015, "end {end} vs {wend}");
    }

    // The same samples at 48 kHz give the same speakers in the same order.
    let audio = load_audio(
        fixture("two_speakers.flac"),
        &AudioLoaderConfig {
            target_sample_rate: 48_000,
            mono: true,
            normalize: false,
            max_duration_secs: None,
            target_duration_secs: None,
        },
    )
    .unwrap();
    let resampled = diarizer.diarize_audio(&audio.samples, 48_000).unwrap();
    let speakers: Vec<usize> = resampled.turns.iter().map(|t| t.speaker).collect();
    assert_eq!(speakers, [0, 0, 0, 1, 1, 0, 0, 0]);

    // One speaker: the reader's turns are Kennedy's.
    let one = Diarizer::builder()
        .max_speakers(1)
        .quiet()
        .build()
        .await
        .unwrap()
        .diarize_file(fixture("two_speakers.flac"))
        .unwrap();
    assert_eq!(one.speakers, 1);
    assert!(one.turns.iter().all(|t| t.speaker == 0));
    let heard: f32 = one.turns.iter().map(|t| t.end - t.start).sum();
    let both: f32 = TWO_SPEAKERS.iter().map(|(_, s, e)| e - s).sum();
    assert!(heard >= both - 0.05, "{heard} of {both} s kept");
}

#[tokio::test]
#[ignore = "requires model weights"]
async fn a_shared_model_takes_a_limit_per_use() {
    let diarizer = Diarizer::builder().quiet().build().await.unwrap();
    let one = diarizer.with_max_speakers(Some(1)).unwrap();
    assert!(std::sync::Arc::ptr_eq(&one.model, &diarizer.model));
    assert_eq!(one.max_speakers(), Some(1));
    assert_eq!(
        one.diarize_file(fixture("two_speakers.flac"))
            .unwrap()
            .speakers,
        1
    );
    assert!(diarizer.with_max_speakers(Some(0)).is_err());
    assert_eq!(
        diarizer.with_max_speakers(None).unwrap().max_speakers(),
        None
    );
}

#[tokio::test]
async fn no_speakers_is_refused() {
    assert!(matches!(
        Diarizer::builder().max_speakers(0).build().await,
        Err(TranscriberError::InvalidConfig(_))
    ));
}

#[test]
fn speakers_are_numbered_in_the_order_they_are_heard() {
    // Model speaker 5 from 0.5 s to 1 s, speaker 2 from 0 s to 0.3 s and
    // again from 1.2 s.
    let probs = Array2::from_shape_fn((150, 8), |(f, s)| match (f, s) {
        (0..30, 2) | (120..150, 2) | (50..100, 5) => 0.9,
        _ => 0.01,
    });
    let d = diarization(&probs, 1.5);
    assert_eq!(d.speakers, 2);
    let got: Vec<(usize, u32, u32)> = d
        .turns
        .iter()
        .map(|t| {
            (
                t.speaker,
                (t.start * 100.0).round() as u32,
                (t.end * 100.0).round() as u32,
            )
        })
        .collect();
    assert_eq!(got, [(0, 0, 30), (1, 50, 100), (0, 120, 150)]);
}

#[test]
fn a_dropped_speaker_s_frames_go_to_the_nearest_kept_one() {
    // Speaker 0 to 1.5 s, speaker 6 for half a second, then speaker 4
    // from 2.5 s; speaker 6 is heard least and is dropped at a limit of 2.
    let probs = Array2::from_shape_fn((400, 8), |(f, s)| match (f, s) {
        (0..150, 0) | (150..200, 6) | (250..400, 4) => 0.9,
        _ => 0.01,
    });
    let folded = fold_speakers(probs.clone(), 2);
    assert!(folded.column(6).iter().all(|&p| p == 0.0));
    // Speaker 0 is heard at 1.49 s, nearer 1.5 to 2.0 s than speaker 4.
    let d = diarization(&folded, 4.0);
    let got: Vec<(usize, u32, u32)> = d
        .turns
        .iter()
        .map(|t| {
            (
                t.speaker,
                (t.start * 100.0).round() as u32,
                (t.end * 100.0).round() as u32,
            )
        })
        .collect();
    assert_eq!(got, [(0, 0, 200), (1, 250, 400)]);
    // At a limit of 3, the same turns.
    assert_eq!(
        diarization(&fold_speakers(probs.clone(), 3), 4.0),
        diarization(&probs, 4.0)
    );
}

/// RTTM's ten fields, as the scoring tools split them.
fn parse_rttm(text: &str) -> Vec<(String, f32, f32, String)> {
    text.lines()
        .map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(f.len(), 10, "{line}");
            assert_eq!(f[0], "SPEAKER");
            assert_eq!(f[2], "1");
            assert_eq!((f[5], f[6], f[8], f[9]), ("<NA>", "<NA>", "<NA>", "<NA>"));
            let start: f32 = f[3].parse().unwrap();
            let duration: f32 = f[4].parse().unwrap();
            (f[1].to_string(), start, start + duration, f[7].to_string())
        })
        .collect()
}

#[test]
fn rttm_round_trips_through_a_parser() {
    let d = Diarization {
        turns: vec![
            SpeakerTurn {
                start: 0.32,
                end: 2.35,
                speaker: 0,
            },
            SpeakerTurn {
                start: 11.75,
                end: 13.4,
                speaker: 1,
            },
        ],
        speakers: 2,
        duration_secs: 35.0,
    };
    let rttm = d.to_rttm("my meeting");
    assert_eq!(
        rttm,
        "SPEAKER my_meeting 1 0.320 2.030 <NA> <NA> speaker_1 <NA> <NA>\n\
         SPEAKER my_meeting 1 11.750 1.650 <NA> <NA> speaker_2 <NA> <NA>\n"
    );
    let parsed = parse_rttm(&rttm);
    for ((file, start, end, speaker), turn) in parsed.iter().zip(&d.turns) {
        assert_eq!(file, "my_meeting");
        assert!((start - turn.start).abs() < 1e-3);
        assert!((end - turn.end).abs() < 1e-3);
        assert_eq!(speaker, &format!("speaker_{}", turn.speaker + 1));
    }
    assert_eq!(Diarization::default().to_rttm("x"), "");
}
