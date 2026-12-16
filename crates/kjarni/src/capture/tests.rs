use std::path::Path;
use std::time::{Duration, Instant};

use super::*;

/// One second of a 440 Hz tone at 48 kHz, quarter scale, written as a float
/// WAV so playback gives back exactly these samples.
fn tone(dir: &Path) -> (PathBuf, Vec<f32>) {
    let samples: Vec<f32> = (0..48_000)
        .map(|i| 0.25 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48_000.0).sin())
        .collect();
    let path = dir.join("tone.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48_000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for &s in &samples {
        writer.write_sample(s).unwrap();
    }
    writer.finalize().unwrap();
    (path, samples)
}

/// Everything a capture gives until it ends.
fn read_all(capture: &Capture) -> Result<Vec<f32>> {
    let mut all = Vec::new();
    loop {
        match capture.read(Duration::from_secs(5))? {
            Read::Samples(s) => all.extend(s),
            Read::Nothing => panic!("the capture went quiet without ending"),
            Read::Ended => return Ok(all),
        }
    }
}

#[test]
fn a_file_plays_back_its_samples_at_its_own_pace() {
    let dir = tempfile::tempdir().unwrap();
    let (path, samples) = tone(dir.path());
    let started = Instant::now();
    let capture =
        Capture::open(CaptureOptions::new(Source::File(path.clone())).sample_rate(48_000)).unwrap();
    assert_eq!(capture.sample_rate(), 48_000);
    assert_eq!(capture.device_name(), path.display().to_string());
    let got = read_all(&capture).unwrap();
    let took = started.elapsed();
    assert_eq!(got, samples, "the file's samples, unchanged");
    assert!(
        took >= Duration::from_millis(950),
        "a second of audio took {took:?}"
    );
    assert!((capture.captured_secs() - 1.0).abs() < 1e-6);
}

#[test]
fn samples_come_resampled_to_the_rate_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let (path, samples) = tone(dir.path());
    let capture = Capture::open(CaptureOptions::new(Source::File(path))).unwrap();
    assert_eq!(capture.sample_rate(), DEFAULT_SAMPLE_RATE);
    let got = read_all(&capture).unwrap();
    // 48 kHz to 16 kHz keeps every third sample.
    let expected: Vec<f32> = samples.iter().step_by(3).copied().collect();
    assert_eq!(got.len(), 16_000);
    assert_eq!(got, expected);
    assert!(
        (got[1000] - 0.25 * (2.0 * std::f32::consts::PI * 440.0 * 3000.0 / 48_000.0).sin()).abs()
            < 1e-7
    );
}

#[test]
fn what_is_captured_is_written_to_the_wav_file() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = tone(dir.path());
    let wav = dir.path().join("captured.wav");
    let mut capture = Capture::open(
        CaptureOptions::new(Source::File(path))
            .sample_rate(24_000)
            .wav(&wav),
    )
    .unwrap();
    let got = read_all(&capture).unwrap();
    capture.stop().unwrap();
    let mut reader = hound::WavReader::open(&wav).unwrap();
    let spec = reader.spec();
    assert_eq!(
        (spec.channels, spec.sample_rate, spec.bits_per_sample),
        (1, 24_000, 16)
    );
    let written: Vec<i16> = reader.samples::<i16>().map(|s| s.unwrap()).collect();
    let expected: Vec<i16> = got
        .iter()
        .map(|s| (s * i16::MAX as f32).round() as i16)
        .collect();
    assert_eq!(written, expected);
    // The tone peaks at a quarter of full scale.
    assert_eq!(written.iter().max(), Some(&8192));
}

#[test]
fn a_read_takes_at_most_what_it_is_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let (path, samples) = tone(dir.path());
    let capture =
        Capture::open(CaptureOptions::new(Source::File(path)).sample_rate(48_000)).unwrap();
    let mut got = Vec::new();
    loop {
        match capture.read_with(Duration::from_secs(5), 100).unwrap() {
            Read::Samples(s) => {
                assert!(s.len() <= 100);
                got.extend(s);
            }
            Read::Nothing => panic!("went quiet"),
            Read::Ended => break,
        }
    }
    assert_eq!(got, samples);
}

#[test]
fn a_stopped_capture_keeps_what_it_had_and_then_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (path, samples) = tone(dir.path());
    let mut capture =
        Capture::open(CaptureOptions::new(Source::File(path)).sample_rate(48_000)).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    capture.stop().unwrap();
    let got = read_all(&capture).unwrap();
    assert!(
        !got.is_empty() && got.len() < samples.len() / 2,
        "{}",
        got.len()
    );
    assert_eq!(got, samples[..got.len()]);
    assert_eq!(capture.read(Duration::ZERO).unwrap(), Read::Ended);
}

#[test]
fn nothing_comes_back_as_nothing_after_the_timeout() {
    let options = CaptureOptions::new(Source::Microphone);
    let capture = Capture::open_with(&options, |sink| Ok(fake(sink, Vec::new()))).unwrap();
    let started = Instant::now();
    assert_eq!(
        capture.read(Duration::from_millis(50)).unwrap(),
        Read::Nothing
    );
    assert!(started.elapsed() >= Duration::from_millis(50));
}

/// A device that gives `events` and then stays open, silent.
fn fake(mut sink: Sink, events: Vec<Event>) -> Opened {
    for event in events {
        sink(event);
    }
    Opened {
        stream: Box::new(sink),
        rate: 16_000,
        name: "fake".into(),
    }
}

#[test]
fn a_device_that_goes_away_fails_the_read_after_its_samples() {
    let options = CaptureOptions::new(Source::Microphone);
    let capture = Capture::open_with(&options, |sink| {
        Ok(fake(
            sink,
            vec![
                Event::Samples(vec![0.5; 320]),
                Event::Failed("the microphone was unplugged".into()),
            ],
        ))
    })
    .unwrap();
    assert_eq!(capture.device_name(), "fake");
    assert_eq!(
        capture.read(Duration::from_secs(5)).unwrap(),
        Read::Samples(vec![0.5; 320])
    );
    let error = capture.read(Duration::from_secs(5)).unwrap_err();
    assert_eq!(error.to_string(), "the microphone was unplugged");
    // It stays failed.
    assert!(capture.read(Duration::ZERO).is_err());
}

#[test]
fn unread_audio_past_the_limit_drops_the_oldest() {
    let options = CaptureOptions::new(Source::Microphone);
    let max = MAX_UNREAD_SECS as usize * 16_000;
    let capture = Capture::open_with(&options, |sink| {
        Ok(fake(
            sink,
            vec![
                Event::Samples(vec![0.1; max]),
                Event::Samples(vec![0.2; 1000]),
            ],
        ))
    })
    .unwrap();
    // Wait until both pieces are queued.
    let deadline = Instant::now() + Duration::from_secs(5);
    while capture.captured_secs() < MAX_UNREAD_SECS as f32 + 0.06 {
        assert!(Instant::now() < deadline, "the pieces never arrived");
        std::thread::sleep(Duration::from_millis(5));
    }
    let Read::Samples(got) = capture.read(Duration::ZERO).unwrap() else {
        panic!("expected samples")
    };
    assert_eq!(got.len(), max);
    assert_eq!(got[max - 1000 - 1], 0.1);
    assert_eq!(got[max - 1000], 0.2);
}

#[test]
fn a_zero_rate_or_a_missing_file_is_refused() {
    let zero = Capture::open(CaptureOptions::new(Source::File("x.wav".into())).sample_rate(0));
    assert!(zero.unwrap_err().to_string().contains("above zero"));
    let missing = Capture::open(CaptureOptions::new(Source::File(
        "/nonexistent/x.wav".into(),
    )));
    assert!(missing.unwrap_err().to_string().contains("could not read"));
    assert!(devices(&Source::File("x.wav".into())).unwrap().is_empty());
}
