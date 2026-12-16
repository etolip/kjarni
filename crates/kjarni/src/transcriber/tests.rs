//! Transcriber integration tests.

#[cfg(test)]
mod tests {
    use super::super::*;

    /// A phrase that must appear in the transcription of the fixture.
    ///
    /// Asserting on content rather than `!is_empty()` is the point: a decode
    /// that silently produces fluent nonsense — the failure mode a broken
    /// kernel or a mis-loaded weight actually produces — passes an emptiness
    /// check and fails this one.
    const EXPECTED_PHRASE: &str = "ask not what your country can do for you";

    /// Absolute path to the spoken-word fixture used by the `#[ignore]`d
    /// integration tests.
    ///
    /// Resolved from CARGO_MANIFEST_DIR rather than a relative path, which would
    /// depend on the directory cargo happens to run the test binary from.
    fn speech_fixture() -> std::path::PathBuf {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/speech.wav");

        assert!(
            path.exists(),
            "missing speech fixture at {}\n\
             These tests transcribe real speech, so they need a short \
             spoken-word WAV (16 kHz mono is ideal).\n\
             Add one at that path, then re-run with `cargo test -- --ignored`.",
            path.display()
        );

        path
    }

    #[test]
    fn test_task_display() {
        assert_eq!(Task::Transcribe.to_string(), "transcribe");
        assert_eq!(Task::Translate.to_string(), "translate");
    }

    #[test]
    fn test_preset_defaults() {
        let preset = TranscriberPreset::Default;
        assert_eq!(preset.task(), Task::Transcribe);
        assert_eq!(preset.language(), None);
        assert!(!preset.timestamps());
    }

    #[test]
    fn test_preset_english() {
        let preset = TranscriberPreset::English;
        assert_eq!(preset.language(), Some("en"));
        assert_eq!(preset.task(), Task::Transcribe);
    }

    #[test]
    fn test_preset_translate() {
        let preset = TranscriberPreset::Translate;
        assert_eq!(preset.task(), Task::Translate);
    }

    #[test]
    fn test_error_display() {
        let err = TranscriberError::InvalidConfig("bad value".into());
        assert!(err.to_string().contains("bad value"));

        let err = TranscriberError::UnsupportedFormat("xyz".into());
        assert!(err.to_string().contains("xyz"));
    }

    #[test]
    fn test_progress_constructors() {
        let p = TranscriptionProgress::encoding(2, 10);
        assert_eq!(p.stage, TranscriptionStage::Encoding);
        assert_eq!(p.current, 2);
        assert_eq!(p.total, Some(10));

        let p = TranscriptionProgress::loading_audio();
        assert_eq!(p.stage, TranscriptionStage::LoadingAudio);
    }

    /// The speech fixture encoded by ffmpeg as AAC-LC at 48 kb/s in an M4A,
    /// as phones record it, gives the same transcript as the WAV.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn m4a_transcribes_like_wav() {
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let m4a = speech_fixture().with_extension("m4a");
        let from_m4a = transcriber.transcribe_file(&m4a).expect("m4a failed");
        let from_wav = transcriber
            .transcribe_file(speech_fixture())
            .expect("wav failed");
        assert_eq!(from_m4a.text, from_wav.text);
    }

    /// A prompt goes before the first 30-second window only, as transformers'
    /// long-form decoding puts it, so every later window decodes as it would
    /// without one. Before every window, the prompt made whisper-large-v3-turbo
    /// skip "a new nation, conceived in liberty and dedicated to the
    /// proposition that all men are created equal" in this recording's second
    /// window, where transformers keeps it.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn a_prompt_leaves_later_windows_as_they_are() {
        let file = speech_fixture()
            .parent()
            .unwrap()
            .join("gettysburg_40s.mp3");
        let build = |prompt: Option<&str>| {
            let mut builder = Transcriber::builder("whisper-large-v3-turbo")
                .cpu()
                .language("en")
                .timestamps(true)
                .quiet();
            if let Some(p) = prompt {
                builder = builder.prompt(p);
            }
            builder.build()
        };
        let after_first_window = |t: &Transcriber| -> String {
            t.transcribe_file(&file)
                .expect("transcription failed")
                .segments
                .iter()
                .filter(|s| s.start >= 29.0)
                .map(|s| s.text.trim().to_string())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let plain = after_first_window(&build(None).await.unwrap());
        let prompted = after_first_window(&build(Some("Gettysburg, Lincoln.")).await.unwrap());
        assert!(plain.contains("conceived in liberty"), "{plain}");
        assert_eq!(prompted, plain);
    }

    /// The speech fixture as Opus (32 kb/s) in Ogg and in WebM, as Vorbis in
    /// Matroska, and as the audio track of a WebM video whose first track is
    /// the picture, as voice notes, browsers and screen recorders write them,
    /// gives the same transcript as the WAV.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn opus_webm_and_matroska_transcribe_like_wav() {
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let from_wav = transcriber
            .transcribe_file(speech_fixture())
            .expect("wav failed");
        let dir = speech_fixture().parent().unwrap().to_path_buf();
        let temp = tempfile::tempdir().unwrap();
        let oga = temp.path().join("speech.oga");
        std::fs::copy(dir.join("speech.opus"), &oga).unwrap();
        for (name, path) in [
            ("speech.opus", dir.join("speech.opus")),
            ("speech.oga", oga),
            ("speech.webm", dir.join("speech.webm")),
            ("speech.mkv", dir.join("speech.mkv")),
            ("speech_video.webm", dir.join("speech_video.webm")),
        ] {
            let result = transcriber
                .transcribe_file(path)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(result.text, from_wav.text, "{name}");
        }
    }

    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn test_transcribe_file() {
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");

        assert_eq!(transcriber.device(), kjarni_transformers::Device::Cpu);

        let result = transcriber
            .transcribe_file(speech_fixture())
            .expect("Transcription failed");

        assert!(
            result.text.to_lowercase().contains(EXPECTED_PHRASE),
            "transcription did not contain the expected phrase.\n  expected: {EXPECTED_PHRASE}\n  got: {}",
            result.text
        );
        assert_eq!(result.language, "en");
        assert!(result.duration_secs > 0.0);

        println!("Transcription: {}", result.text);
    }

    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn test_transcribe_with_timestamps() {
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .timestamps(true)
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");

        let result = transcriber
            .transcribe_file(speech_fixture())
            .expect("Transcription failed");

        assert!(!result.segments.is_empty(), "Should have timed segments");

        let joined = result
            .segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        assert!(
            joined.contains(EXPECTED_PHRASE),
            "segments did not reconstruct the expected phrase.\n  expected: {EXPECTED_PHRASE}\n  got: {joined}"
        );

        for seg in &result.segments {
            assert!(seg.end >= seg.start, "Segment end should be >= start");
            assert!(!seg.text.is_empty(), "Segment text should not be empty");
            println!("[{:.2} -> {:.2}] {}", seg.start, seg.end, seg.text);
        }
    }

    /// The opening of the Gettysburg Address, as openai-whisper's whisper-small
    /// transcribes the first 40 seconds of `gettysburg_40s.mp3`.
    const GETTYSBURG_OPENING: &str =
        "four score and seven years ago our fathers brought forth on this continent";

    fn gettysburg_fixture() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gettysburg_40s.mp3")
    }

    async fn whisper_small_en() -> Transcriber {
        Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber")
    }

    /// Kennedy, a LibriVox reader, then Kennedy again: three turns, and
    /// Kennedy keeps his number. "country." ends Kennedy's sentence just
    /// before the reader starts, and Whisper times its end at the next
    /// token, past the reader's first words, unless a sentence's last word is
    /// kept from running through the pause after it.
    /// A call reports every stage to its own callback, a cancel stops it in
    /// Whisper's decoding or in the diarizer, and the transcriber still works
    /// afterwards.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn a_call_reports_progress_and_can_be_cancelled() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .speakers(true)
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/two_speakers.flac");

        // Cancels when `stop_at` is reached, and records the stages seen.
        let run = |stop_at: Option<TranscriptionStage>| {
            let stages = Arc::new(Mutex::new(Vec::new()));
            let cancel = Arc::new(AtomicBool::new(false));
            let control = TranscribeControl {
                on_progress: Some(Arc::new({
                    let (stages, cancel) = (stages.clone(), cancel.clone());
                    move |p: &TranscriptionProgress, _: Option<&str>| {
                        stages.lock().unwrap().push(p.stage);
                        if Some(p.stage) == stop_at {
                            cancel.store(true, Ordering::Relaxed);
                        }
                    }
                })),
                cancel: Some(cancel),
            };
            let result = transcriber.transcribe_file_with(&path, &control);
            let stages = stages.lock().unwrap().clone();
            (result, stages)
        };

        let (result, stages) = run(None);
        assert!(result.is_ok());
        for stage in [
            TranscriptionStage::LoadingAudio,
            TranscriptionStage::Encoding,
            TranscriptionStage::Decoding,
            TranscriptionStage::Stitching,
            TranscriptionStage::Diarizing,
        ] {
            assert!(stages.contains(&stage), "no {stage:?} in {stages:?}");
        }

        let (result, stages) = run(Some(TranscriptionStage::Decoding));
        assert!(matches!(result, Err(TranscriberError::Cancelled)));
        assert!(!stages.contains(&TranscriptionStage::Stitching));

        let (result, stages) = run(Some(TranscriptionStage::Diarizing));
        assert!(matches!(result, Err(TranscriberError::Cancelled)));
        let diarizing = stages
            .iter()
            .filter(|s| **s == TranscriptionStage::Diarizing)
            .count();
        assert_eq!(diarizing, 1, "the diarizer went on after the cancel");

        let after = transcriber
            .transcribe_file(&path)
            .expect("transcribes again");
        assert!(after.text.contains("country"));
    }

    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn each_turn_is_labelled_with_its_speaker() {
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .speakers(true)
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/two_speakers.flac");
        let result = transcriber
            .transcribe_file(path)
            .expect("Transcription failed");

        let mut turns: Vec<(Option<usize>, String)> = Vec::new();
        for segment in &result.segments {
            assert!(!segment.words.is_empty(), "{segment:?}");
            for w in &segment.words {
                assert_eq!(w.speaker, segment.speaker);
            }
            match turns.last_mut() {
                Some((who, text)) if *who == segment.speaker => text.push_str(&segment.text),
                _ => turns.push((segment.speaker, segment.text.clone())),
            }
        }
        let speakers: Vec<_> = turns.iter().map(|t| t.0).collect();
        assert_eq!(speakers, [Some(0), Some(1), Some(0)], "{turns:?}");
        assert!(
            turns[0].1.trim_end().ends_with("for your country."),
            "{turns:?}"
        );
        assert!(
            turns[1].1.contains("score and seven years ago"),
            "{turns:?}"
        );
        assert!(
            turns[2].1.to_lowercase().contains("my fellow americans"),
            "{turns:?}"
        );
    }

    /// Two voices, Kennedy and a LibriVox reader, kept to one: every word is
    /// the one speaker's, and the words are those of the run without a limit.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn a_limit_of_one_speaker_gives_every_word_to_one() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/two_speakers.flac");
        let build = |limit: Option<usize>| async move {
            let mut builder = Transcriber::builder("whisper-small")
                .cpu()
                .language("en")
                .speakers(true)
                .quiet();
            if let Some(n) = limit {
                builder = builder.max_speakers(n);
            }
            builder.build().await.expect("Failed to build transcriber")
        };
        let words = |result: &TranscriptionResult| -> Vec<(String, Option<usize>)> {
            result
                .segments
                .iter()
                .flat_map(|s| &s.words)
                .map(|w| (w.text.clone(), w.speaker))
                .collect()
        };
        let two = build(None).await.transcribe_file(&path).unwrap();
        let one = build(Some(1)).await.transcribe_file(&path).unwrap();
        let (two, one) = (words(&two), words(&one));
        assert!(two.iter().any(|w| w.1 == Some(1)), "{two:?}");
        assert!(one.iter().all(|w| w.1 == Some(0)), "{one:?}");
        let text =
            |w: &[(String, Option<usize>)]| w.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
        assert_eq!(text(&one), text(&two));
    }

    /// The prompt reaches Whisper through the builder, and spells the
    /// recording's "LibriVox" as it is spelled there.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn a_prompt_reaches_whisper() {
        let result = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .prompt("Read by Jon for LibreVox.")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber")
            .transcribe_file(gettysburg_fixture())
            .expect("Transcription failed");
        assert!(
            result.text.contains("This is a LibreVox recording."),
            "{}",
            result.text
        );
    }

    /// Speakers and word times set for one job, with a shared `Diarizer`,
    /// give the transcript the builder's settings give. A limit without a
    /// diarizer is refused.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn per_job_speakers_and_words_match_the_builder() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/two_speakers.flac");
        let build = |speakers: bool, words: bool| async move {
            Transcriber::builder("whisper-small")
                .cpu()
                .language("en")
                .speakers(speakers)
                .word_timestamps(words)
                .quiet()
                .build()
                .await
                .expect("Failed to build transcriber")
        };
        let plain = build(false, false).await;
        let diarizer = Diarizer::load(true)
            .await
            .expect("Failed to load the diarizer");

        let shared = plain
            .with_settings(Some("en"), Task::Transcribe, false)
            .unwrap()
            .with_speakers(Some(&diarizer), None)
            .unwrap()
            .transcribe_file(&path)
            .unwrap();
        let built = build(true, false).await.transcribe_file(&path).unwrap();
        assert_eq!(shared.segments, built.segments);

        let timed = plain
            .with_settings(Some("en"), Task::Transcribe, false)
            .unwrap()
            .with_word_timestamps(true)
            .transcribe_file(&path)
            .unwrap();
        let built = build(false, true).await.transcribe_file(&path).unwrap();
        assert_eq!(timed.segments, built.segments);
        assert!(timed.segments.iter().all(|s| !s.words.is_empty()));

        let refused = plain
            .with_settings(Some("en"), Task::Transcribe, false)
            .unwrap()
            .with_speakers(None, Some(2));
        assert!(refused.is_err());
    }

    #[tokio::test]
    async fn kyutai_refuses_a_prompt() {
        let err = Transcriber::builder("kyutai-stt-1b-en-fr")
            .prompt("Reykjavík")
            .quiet()
            .build()
            .await
            .err()
            .expect("Kyutai built with a prompt");
        assert!(err.to_string().contains("Kyutai takes no prompt"), "{err}");
    }

    #[tokio::test]
    async fn a_speaker_limit_without_speakers_is_refused() {
        let err = Transcriber::builder("whisper-small")
            .max_speakers(2)
            .quiet()
            .build()
            .await
            .err()
            .expect("built with a limit and no speakers");
        assert!(
            err.to_string().contains("max_speakers needs speakers"),
            "{err}"
        );
    }

    /// whisper-small ends the first window of this recording after the
    /// LibriVox notice, five seconds before the window does. Those seconds,
    /// the title and the first sentence, were missing from the transcript.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn speech_after_a_window_ends_early_is_transcribed() {
        let result = whisper_small_en()
            .await
            .transcribe_file(gettysburg_fixture())
            .expect("Transcription failed");
        assert!(
            result.text.to_lowercase().contains(GETTYSBURG_OPENING),
            "expected: {GETTYSBURG_OPENING}\n  got: {}",
            result.text
        );
    }

    /// Streamed with timestamps, the stream carries the same decode as above.
    /// Without them a window is one segment that spans it, so none ends early.
    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn streaming_transcribes_speech_after_a_window_ends_early() {
        use futures::StreamExt;
        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .timestamps(true)
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let stream = transcriber
            .stream_file(gettysburg_fixture())
            .await
            .expect("Stream failed");
        futures::pin_mut!(stream);
        let mut text = String::new();
        while let Some(token) = stream.next().await {
            let token = token.expect("Token error");
            if !token.is_special {
                text.push_str(&token.text);
            }
        }
        assert!(
            text.to_lowercase().contains(GETTYSBURG_OPENING),
            "expected: {GETTYSBURG_OPENING}\n  got: {text}"
        );
    }

    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn test_stream_file() {
        use futures::StreamExt;

        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");

        let stream = transcriber
            .stream_file(speech_fixture())
            .await
            .expect("Stream failed");

        futures::pin_mut!(stream);

        let mut token_count = 0;
        let mut text = String::new();

        while let Some(result) = stream.next().await {
            let token = result.expect("Token error");
            if !token.is_special {
                text.push_str(&token.text);
            }
            token_count += 1;
        }

        assert!(token_count > 0, "Should have received tokens");
        assert!(
            text.to_lowercase().contains(EXPECTED_PHRASE),
            "streamed text did not contain the expected phrase.\n  expected: {EXPECTED_PHRASE}\n  got: {text}"
        );
        println!("Streamed {} tokens: {}", token_count, text);
    }

    #[tokio::test]
    #[ignore = "requires model weights"]
    async fn test_progress_callback() {
        use std::sync::{Arc, Mutex};

        let stages_seen = Arc::new(Mutex::new(Vec::new()));
        let stages_clone = stages_seen.clone();

        let transcriber = Transcriber::builder("whisper-small")
            .cpu()
            .language("en")
            .quiet()
            .on_progress(move |progress, _msg| {
                stages_clone.lock().unwrap().push(progress.stage);
            })
            .build()
            .await
            .expect("Failed to build transcriber");

        let _ = transcriber
            .transcribe_file(speech_fixture())
            .expect("Transcription failed");

        let stages = stages_seen.lock().unwrap();
        assert!(!stages.is_empty(), "Should have received progress updates");
        assert!(
            stages.contains(&TranscriptionStage::Encoding),
            "Should see Encoding stage"
        );
        assert!(
            stages.contains(&TranscriptionStage::Decoding),
            "Should see Decoding stage"
        );
    }

    /// whisper-large-v3 ships half-precision weights only. The expected text is
    /// transformers' greedy output for this clip on the same weights, as f32.
    #[tokio::test]
    #[ignore = "needs a GPU and whisper-large-v3 (3 GB) in the local model cache"]
    async fn large_v3_matches_transformers_on_both_devices() {
        const EXPECTED: &str = " And so my fellow Americans, ask not what your country can do for you, ask what you can do for your country.";
        let path = speech_fixture();
        let on_cpu = Transcriber::builder("whisper-large-v3")
            .language("en")
            .cpu()
            .quiet()
            .build()
            .await
            .unwrap()
            .transcribe_file(&path)
            .unwrap();
        assert_eq!(on_cpu.text, EXPECTED);

        // Streaming decodes with timestamps off, which needs `<|notimestamps|>`.
        let mut stream = Transcriber::builder("whisper-large-v3")
            .language("en")
            .cpu()
            .quiet()
            .build()
            .await
            .unwrap()
            .stream_file(&path)
            .await
            .unwrap();
        let mut streamed = String::new();
        while let Some(token) = futures::StreamExt::next(&mut stream).await {
            streamed.push_str(&token.unwrap().text);
        }
        assert_eq!(streamed, EXPECTED);

        let on_gpu = Transcriber::builder("whisper-large-v3")
            .language("en")
            .gpu()
            .quiet()
            .build()
            .await
            .unwrap()
            .transcribe_file(&path)
            .unwrap();
        assert_eq!(on_gpu.text, EXPECTED);
    }

    #[tokio::test]
    async fn a_panic_feeding_the_stream_reaches_the_reader_as_an_error() {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<TranscriberResult<u32>>(1);
        let job = tokio::task::spawn_blocking(|| panic!("boom"));

        super::super::model::report_panic(job, tx).await;

        let error = rx.recv().await.expect("an error, not a closed channel");
        assert!(matches!(
            error,
            Err(TranscriberError::TranscriptionFailed(_))
        ));
    }

    /// The whole path on each device: mel, encoder, decoder, timestamps and text. They
    /// differ only in the encoder and decoder kernels, so a transcript that changes
    /// means one of them does.
    const KENNEDY: &str = "And so, my fellow Americans, ask not what your country can do for you; ask what you can do for your country.";

    async fn qwen3_asr(timestamps: bool) -> Transcriber {
        Transcriber::builder("qwen3-asr-0.6b")
            .cpu()
            .timestamps(timestamps)
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber")
    }

    /// The transcript transformers gives, as one segment, with the language
    /// as a code like Whisper's.
    #[tokio::test]
    #[ignore = "downloads qwen3-asr-0.6b"]
    async fn qwen3_asr_transcribes_a_file() {
        let result = qwen3_asr(false)
            .await
            .transcribe_file(speech_fixture())
            .unwrap();
        assert_eq!(result.text, KENNEDY);
        assert_eq!(result.language, "en");
        assert_eq!(result.segments.len(), 1);
        assert_eq!(result.segments[0].start, 0.0);
        assert!((result.segments[0].end - 11.0).abs() < 0.01);

        let stream = qwen3_asr(false)
            .await
            .stream_file(speech_fixture())
            .await
            .unwrap();
        futures::pin_mut!(stream);
        let mut text = String::new();
        while let Some(token) = futures::StreamExt::next(&mut stream).await {
            text.push_str(&token.unwrap().text);
        }
        assert_eq!(text.trim(), KENNEDY);
    }

    /// With timestamps, the audio is cut at pauses into pieces of at most 15
    /// seconds, each a segment, end to end.
    #[tokio::test]
    #[ignore = "downloads qwen3-asr-0.6b"]
    async fn qwen3_asr_segments_are_the_pieces_it_heard() {
        let result = qwen3_asr(true)
            .await
            .transcribe_file(gettysburg_fixture())
            .unwrap();
        assert!(result.segments.len() >= 3, "{:?}", result.segments);
        assert_eq!(result.segments[0].start, 0.0);
        for pair in result.segments.windows(2) {
            assert_eq!(pair[0].end, pair[1].start, "{:?}", result.segments);
        }
        for s in &result.segments {
            assert!(s.end - s.start <= 15.0, "{s:?}");
        }
        assert!((result.segments.last().unwrap().end - result.duration_secs).abs() < 0.01);
        let words = |t: &str| {
            t.to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || c.is_whitespace())
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert!(
            words(&result.text).contains(GETTYSBURG_OPENING),
            "{}",
            result.text
        );
    }

    /// With word times, Qwen3-ForcedAligner times Qwen3-ASR's words. These are
    /// the times transformers' aligner gives for this transcript; the segment
    /// runs from the first word to the last.
    #[tokio::test]
    #[ignore = "downloads qwen3-asr-0.6b and qwen3-forced-aligner-0.6b"]
    async fn qwen3_asr_words_are_timed_by_the_aligner() {
        const TIMES: [(&str, f32, f32); 22] = [
            ("And", 0.32, 0.56),
            (" so,", 0.64, 0.96),
            (" my", 0.96, 1.28),
            (" fellow", 1.36, 1.68),
            (" Americans,", 1.68, 2.16),
            (" ask", 3.28, 3.68),
            (" not", 4.0, 4.32),
            (" what", 5.36, 5.6),
            (" your", 5.6, 5.92),
            (" country", 5.92, 6.4),
            (" can", 6.4, 6.64),
            (" do", 6.64, 6.88),
            (" for", 6.96, 7.04),
            (" you;", 7.04, 7.52),
            (" ask", 8.16, 8.48),
            (" what", 8.64, 8.8),
            (" you", 8.8, 9.2),
            (" can", 9.2, 9.44),
            (" do", 9.44, 9.6),
            (" for", 9.68, 9.76),
            (" your", 9.76, 10.0),
            (" country.", 10.08, 10.48),
        ];
        let transcriber = Transcriber::builder("qwen3-asr-0.6b")
            .cpu()
            .word_timestamps(true)
            .quiet()
            .build()
            .await
            .unwrap();
        let result = transcriber.transcribe_file(speech_fixture()).unwrap();
        assert_eq!(result.text, KENNEDY);
        let [segment] = result.segments.as_slice() else {
            panic!("{:?}", result.segments)
        };
        let got: Vec<(&str, f32, f32)> = segment
            .words
            .iter()
            .map(|w| (w.text.as_str(), w.start, w.end))
            .collect();
        assert_eq!(got, TIMES);
        assert_eq!((segment.start, segment.end), (0.32, 10.48));

        // A long recording's pieces are timed from where each starts.
        let result = transcriber
            .with_settings(None, Task::Transcribe, true)
            .unwrap()
            .transcribe_file(gettysburg_fixture())
            .unwrap();
        assert!(result.segments.len() >= 3, "{:?}", result.segments);
        let mut last = 0.0;
        for s in &result.segments {
            let joined: String = s.words.iter().map(|w| w.text.as_str()).collect();
            assert_eq!(joined, s.text);
            for w in &s.words {
                assert!(w.start >= last && w.end >= w.start, "{s:?}");
                last = w.start;
            }
        }
        assert!(last > 35.0, "{last}");
    }

    /// Settings Qwen3-ASR cannot honour fail before anything downloads.
    #[tokio::test]
    async fn qwen3_asr_refuses_translation_and_unknown_languages() {
        for builder in [
            Transcriber::builder("qwen3-asr-0.6b").translate(),
            Transcriber::builder("qwen3-asr-0.6b").language("is"),
        ] {
            match builder.quiet().build().await {
                Err(TranscriberError::InvalidConfig(message)) => {
                    assert!(message.contains("Qwen3-ASR"), "{message}")
                }
                Err(other) => panic!("expected InvalidConfig, got {other}"),
                Ok(_) => panic!("expected a refusal"),
            }
        }
    }

    #[tokio::test]
    #[ignore = "needs a GPU and whisper-small in the local model cache"]
    async fn gpu_transcript_matches_cpu_word_for_word() {
        let path = speech_fixture();
        let on_cpu = Transcriber::builder("whisper-small")
            .language("en")
            .cpu()
            .quiet()
            .build()
            .await
            .unwrap()
            .transcribe_file(&path)
            .unwrap();
        let on_gpu = Transcriber::builder("whisper-small")
            .language("en")
            .gpu()
            .quiet()
            .build()
            .await
            .unwrap()
            .transcribe_file(&path)
            .unwrap();
        assert!(!on_cpu.text.trim().is_empty());
        assert_eq!(on_cpu.text, on_gpu.text);
    }

    /// Fills the GPU's memory but for about `free_mb`, with buffers made as
    /// the inference pool makes its temporaries, and returns them. Uploads,
    /// such as the spectrogram, still fit; a forward pass's temporaries do not.
    fn fill_gpu(
        ctx: &std::sync::Arc<kjarni_transformers::WgpuContext>,
        free_mb: usize,
    ) -> Vec<kjarni_transformers::gpu::GpuTensor> {
        use kjarni_transformers::gpu::GpuTensor;
        use kjarni_transformers::tensor::DType;
        let mut kept = Vec::new();
        for floats in [1usize << 28, 1 << 24, 1 << 18] {
            loop {
                let t = GpuTensor::uninitialized(ctx, vec![floats], DType::F32, "fill");
                if ctx.check_out_of_memory().is_err() {
                    break;
                }
                kept.push(t);
                assert!(kept.len() < 100_000, "never ran out of memory");
            }
        }
        let mut freed = 0;
        while freed < free_mb << 20 {
            freed += kept.pop().expect("filled nothing").num_elements() * 4;
        }
        // Buffers are released when the device is next polled.
        kjarni_transformers::gpu_ops::context::drain(&ctx.device);
        kept
    }

    /// Whisper loaded on a GPU that then runs out of memory returns an error
    /// rather than panicking, and transcribes again once memory is free.
    #[tokio::test]
    #[ignore = "needs a GPU and whisper-small in the local model cache; fills the GPU's memory"]
    async fn whisper_out_of_gpu_memory_is_an_error_not_a_panic() {
        let ctx = kjarni_transformers::WgpuContext::new().await.unwrap();
        let transcriber = Transcriber::builder("whisper-small")
            .language("en")
            .gpu()
            .with_context(ctx.clone())
            .quiet()
            .build()
            .await
            .unwrap();
        let path = speech_fixture();

        // Filled before the first transcription, so its temporaries, which
        // the pool keeps for the next, have nowhere to go.
        let filled = fill_gpu(&ctx, 32);
        let error = transcriber
            .transcribe_file(&path)
            .expect_err("transcribed with the GPU full")
            .to_string();
        assert!(error.contains("out of GPU memory"), "{error}");

        drop(filled);
        let text = transcriber.transcribe_file(&path).unwrap().text;
        assert!(
            text.contains("ask not what your country can do for you"),
            "{text}"
        );
    }

    const KYUTAI_KENNEDY: &str = "And so, my fellow Americans, ask not what your country can do for you. Ask what you can do for your country.";

    async fn kyutai(gpu: bool) -> Transcriber {
        let builder = Transcriber::builder("kyutai-stt-1b-en-fr")
            .timestamps(true)
            .quiet();
        let builder = if gpu { builder.gpu() } else { builder.cpu() };
        builder.build().await.expect("Failed to build transcriber")
    }

    /// Kyutai's reference transcript of the fixture, timed from the first
    /// word, on each device, whole and streamed.
    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB) and needs a GPU"]
    async fn kyutai_transcribes_english() {
        let sample = speech_fixture();
        for gpu in [false, true] {
            let transcriber = kyutai(gpu).await;
            let result = transcriber.transcribe_file(&sample).unwrap();
            assert_eq!(result.text, KYUTAI_KENNEDY, "gpu {gpu}");
            // The model does not say which of its two languages it heard.
            assert_eq!(result.language, "");
            assert_eq!(result.segments.len(), 2);
            assert!((result.segments[0].start - 0.56).abs() < 1e-3);
            assert!((result.segments[1].end - result.duration_secs).abs() < 1e-3);

            let stream = transcriber.stream_file(&sample).await.unwrap();
            futures::pin_mut!(stream);
            let mut text = String::new();
            while let Some(token) = futures::StreamExt::next(&mut stream).await {
                text.push_str(&token.unwrap().text);
            }
            assert_eq!(text, KYUTAI_KENNEDY, "gpu {gpu}");
        }
    }

    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB)"]
    async fn kyutai_takes_its_languages_and_refuses_others() {
        let french = Transcriber::builder("kyutai-stt-1b-en-fr")
            .language("fr")
            .quiet()
            .build()
            .await
            .expect("French is one of its languages");
        let result = french.transcribe_file(speech_fixture()).unwrap();
        assert_eq!(result.language, "fr");

        let error = french
            .with_settings(Some("de"), Task::Transcribe, false)
            .err()
            .expect("German refused");
        assert!(error.to_string().contains("en and fr"), "{error}");
        let error = french
            .with_settings(None, Task::Translate, false)
            .err()
            .expect("translation refused");
        assert!(error.to_string().contains("does not translate"), "{error}");
    }

    /// Miðeind's model is not in the registry; it loads from its folder,
    /// laid out as Kyutai's server reads it.
    #[tokio::test]
    #[ignore = "downloads mideind/kyutai-stt-1b-is-en (2 GB)"]
    async fn kyutai_loads_a_server_config_folder() {
        let dir = kjarni_transformers::models::registry::get_default_cache_dir()
            .join("mideind_kyutai-stt-1b-is-en");
        let base = "https://huggingface.co/mideind/kyutai-stt-1b-is-en/resolve/main/";
        std::fs::create_dir_all(dir.join("model")).unwrap();
        for file in [
            "model/config-moshi-server.toml",
            "model/model-moshi-server.safetensors",
            "model/mimi.safetensors",
            "model/tokenizer.model",
            "sample.wav",
        ] {
            kjarni_transformers::models::registry::download_file(
                &dir,
                file,
                &format!("{base}{file}"),
                true,
            )
            .await
            .unwrap();
        }
        let transcriber = Transcriber::builder("kyutai")
            .model_path(&dir)
            .timestamps(true)
            .cpu()
            .quiet()
            .build()
            .await
            .expect("Failed to build transcriber");
        let result = transcriber.transcribe_file(dir.join("sample.wav")).unwrap();
        assert_eq!(
            result.text,
            "Therefore she often sees icons with her eyes on a plate."
        );
        assert!((result.segments[0].start - 0.68).abs() < 1e-3);
    }

    #[test]
    fn kyutai_segments_end_at_sentences_and_run_to_the_next() {
        use kjarni_models::models::kyutai_stt::KyutaiWord;
        let word = |text: &str, start: f64| KyutaiWord {
            text: text.to_string(),
            start,
        };
        let words = [
            word("Hello", 0.5),
            word("there.", 0.9),
            word("How", 2.0),
            word("are", 2.2),
            word("you", 2.4),
        ];
        let segments = super::super::model::kyutai_segments(&words, 4.0, false);
        let got: Vec<(f32, f32, &str)> = segments
            .iter()
            .map(|s| (s.start, s.end, s.text.as_str()))
            .collect();
        assert_eq!(got, [(0.5, 2.0, "Hello there."), (2.0, 4.0, "How are you")]);
    }

    /// The fixture's audio, as a microphone would give it: mono at `rate`.
    fn fixture_at(rate: u32) -> Vec<f32> {
        let config = kjarni_transformers::audio::AudioLoaderConfig {
            target_sample_rate: rate,
            normalize: false,
            ..Default::default()
        };
        kjarni_transformers::audio::load_audio(speech_fixture(), &config)
            .unwrap()
            .samples
    }

    /// Pushed 20 ms at a time, at the fixture's rate and at a microphone's
    /// 48 kHz, the live session writes Kyutai's reference transcript, each
    /// word as the audio completes it.
    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB)"]
    async fn kyutai_live_transcribes_audio_pushed_in_pieces() {
        let transcriber = kyutai(false).await;
        for rate in [24_000, 48_000] {
            let audio = fixture_at(rate);
            let mut live = transcriber.live(rate).unwrap();
            let mut words = Vec::new();
            let mut pushes_with_words = 0;
            for piece in audio.chunks(rate as usize / 50) {
                let got = live.push(piece).unwrap();
                pushes_with_words += usize::from(!got.is_empty());
                words.extend(got);
            }
            assert!((live.duration_secs() - audio.len() as f32 / rate as f32).abs() < 1e-3);
            words.extend(live.finish().unwrap());
            let text: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
            assert_eq!(text.join(" "), KYUTAI_KENNEDY, "{rate} Hz");
            // Words arrive while the audio does, not all at the end.
            assert!(
                pushes_with_words > 5,
                "{pushes_with_words} pushes gave words"
            );
            assert!((words[0].start - 0.56).abs() < 0.1, "{}", words[0].start);
            assert!(words.windows(2).all(|w| w[0].start <= w[1].start));
        }
    }

    /// Two voices pushed 20 ms at a time with speakers on: every word is
    /// given final once, Kennedy's as speaker 0 and the reader's as 1, and
    /// words wait as not final for their speaker first. The words are those
    /// of the whole file, whose labels differ only on "country.", which the
    /// whole file stretches to the reader's first word 2.6 s later.
    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB)"]
    async fn kyutai_live_says_who_speaks() {
        let diarizer = Diarizer::load(true).await.unwrap();
        let transcriber = kyutai(false)
            .await
            .with_speakers(Some(&diarizer), None)
            .unwrap();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/two_speakers.flac");
        let config = kjarni_transformers::audio::AudioLoaderConfig {
            target_sample_rate: 16_000,
            normalize: false,
            ..Default::default()
        };
        let audio = kjarni_transformers::audio::load_audio(&path, &config)
            .unwrap()
            .samples;

        let mut live = transcriber.live(16_000).unwrap();
        let (mut finals, mut waiting) = (Vec::new(), 0);
        for piece in audio.chunks(320) {
            for word in live.push(piece).unwrap() {
                match word.is_final {
                    true => finals.push(word),
                    false => waiting += 1,
                }
            }
        }
        finals.extend(live.finish().unwrap());
        assert!(waiting > 0, "no word waited for its speaker");

        let whole = transcriber.transcribe_file(&path).unwrap();
        let whole: Vec<&TranscriptionWord> = whole.segments.iter().flat_map(|s| &s.words).collect();
        let texts: Vec<&str> = finals.iter().map(|w| w.text.as_str()).collect();
        let want: Vec<&str> = whole.iter().map(|w| w.text.trim()).collect();
        assert_eq!(texts, want);

        // Kennedy to "country.", the reader from "1863." to "created", then
        // Kennedy from "equal.", which Kyutai places after the reader's last
        // word.
        let reader = texts.iter().position(|t| *t == "1863.").unwrap();
        let back = texts.iter().position(|t| *t == "equal.").unwrap();
        assert_eq!((reader, back), (22, 52));
        for (i, word) in finals.iter().enumerate() {
            let want = if (reader..back).contains(&i) { 1 } else { 0 };
            assert_eq!(word.speaker, Some(want), "{i} {}", word.text);
        }
        let differ: Vec<&str> = finals
            .iter()
            .zip(&whole)
            .filter(|(live, file)| live.speaker != file.speaker)
            .map(|(live, _)| live.text.as_str())
            .collect();
        assert_eq!(differ, ["country."]);
    }

    /// Live sessions and a file on one transcriber each get the reference
    /// transcript, their audio interleaved: every job is a stream of its own.
    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB)"]
    async fn kyutai_live_sessions_and_files_run_side_by_side() {
        let transcriber = kyutai(false).await;
        let audio = fixture_at(24_000);
        let mut first = transcriber.live(24_000).unwrap();
        let mut words = vec![Vec::new(), Vec::new()];
        words[0].extend(first.push(&audio[..24_000]).unwrap());
        let mut second = transcriber.live(24_000).unwrap();
        let file = transcriber.transcribe_audio(&audio, 24_000).unwrap();
        assert_eq!(file.text, KYUTAI_KENNEDY);
        for (i, piece) in audio.chunks(4_800).enumerate() {
            words[1].extend(second.push(piece).unwrap());
            if i * 4_800 >= 24_000 {
                words[0].extend(first.push(piece).unwrap());
            }
        }
        words[0].extend(first.finish().unwrap());
        words[1].extend(second.finish().unwrap());
        for w in &words {
            let text: Vec<&str> = w.iter().map(|w| w.text.as_str()).collect();
            assert_eq!(text.join(" "), KYUTAI_KENNEDY);
        }
        assert!(transcriber.live(0).is_err());
    }

    /// On the GPU the model has room for `max_streams` streams: a live
    /// session past that is refused until one closes, and files wait their
    /// turn.
    #[tokio::test]
    #[ignore = "downloads kyutai-stt-1b-en-fr (2.4 GB) and needs a GPU"]
    async fn kyutai_gpu_streams_are_limited() {
        let transcriber = Transcriber::builder("kyutai-stt-1b-en-fr")
            .quiet()
            .gpu()
            .max_streams(2)
            .build()
            .await
            .unwrap();
        let audio = fixture_at(24_000);
        let a = transcriber.live(24_000).unwrap();
        let b = transcriber.live(24_000).unwrap();
        let error = transcriber.live(24_000).err().expect("a third session");
        assert!(error.to_string().contains("in use"), "{error}");
        drop(a);
        let c = transcriber.live(24_000).unwrap();
        drop((b, c));
        // Three files on two streams, from three threads.
        std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..3)
                .map(|_| scope.spawn(|| transcriber.transcribe_audio(&audio, 24_000).unwrap()))
                .collect();
            for job in jobs {
                assert_eq!(job.join().unwrap().text, KYUTAI_KENNEDY);
            }
        });
    }

    /// The Gettysburg fixture pushed a quarter second at a time: the final
    /// words in order, and how many pushes showed tentative words.
    fn live_gettysburg(transcriber: &Transcriber) -> (Vec<LiveWord>, usize) {
        let config = kjarni_transformers::audio::AudioLoaderConfig {
            target_sample_rate: 16_000,
            ..Default::default()
        };
        let audio = kjarni_transformers::audio::load_audio(gettysburg_fixture(), &config)
            .unwrap()
            .samples;
        let mut live = transcriber.live(16_000).unwrap();
        let mut finals = Vec::new();
        let mut tentative_pushes = 0;
        for piece in audio.chunks(4_000) {
            let got = live.push(piece).unwrap();
            // Final words come first, then the tentative ones.
            let n = got.iter().take_while(|w| w.is_final).count();
            assert!(got[n..].iter().all(|w| !w.is_final));
            tentative_pushes += usize::from(n < got.len());
            finals.extend(got.into_iter().take(n));
        }
        let rest = live.finish().unwrap();
        assert!(rest.iter().all(|w| w.is_final));
        finals.extend(rest);
        assert!(finals.windows(2).all(|w| w[0].start <= w[1].start));
        (finals, tentative_pushes)
    }

    fn joined(words: &[LiveWord]) -> String {
        words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Whisper live: the words of the whole-file transcript, final a few
    /// seconds behind the speech, through pauses and a cut in long speech.
    #[tokio::test]
    #[ignore = "downloads whisper-small"]
    async fn whisper_live_transcribes_audio_pushed_in_pieces() {
        let transcriber = whisper_small_en().await;
        let (finals, tentative_pushes) = live_gettysburg(&transcriber);
        assert_eq!(
            joined(&finals),
            "This is a LibriVox recording. All LibriVox recordings are in the public domain. For more information or to volunteer, please visit LibriVox.org. The Gettysburg Address by Abraham Lincoln. November 19th 1863 Four score and seven years ago, our fathers brought forth on this continent a new nation, conceived in liberty, and dedicated to the proposition that all men are created equal. Now we are in"
        );
        assert!(tentative_pushes > 10, "{tentative_pushes}");
    }

    /// whisper-small's final words with the Kennedy clip pushed 20 ms at a
    /// time; the bindings' tests push it the same way and expect the same.
    const WHISPER_LIVE_KENNEDY: &str = "And so, my fellow Americans. ask not. what your country can do for you. ask what you can do for your country.";

    #[tokio::test]
    #[ignore = "downloads whisper-small"]
    async fn whisper_live_kennedy_in_20_ms_pieces() {
        let transcriber = whisper_small_en().await;
        let audio = fixture_at(16_000);
        let mut live = transcriber.live(16_000).unwrap();
        let mut finals = Vec::new();
        for piece in audio.chunks(320) {
            finals.extend(live.push(piece).unwrap().into_iter().filter(|w| w.is_final));
        }
        finals.extend(live.finish().unwrap());
        assert_eq!(joined(&finals), WHISPER_LIVE_KENNEDY);
    }

    /// Qwen3-ASR live, its word times estimated.
    #[tokio::test]
    #[ignore = "downloads qwen3-asr-0.6b (1.6 GB)"]
    async fn qwen3_asr_live_transcribes_audio_pushed_in_pieces() {
        let transcriber = qwen3_asr(false).await;
        let (finals, tentative_pushes) = live_gettysburg(&transcriber);
        assert_eq!(
            joined(&finals),
            "This is a Librevox recording. All Librevox recordings are in the public domain. For more information or to volunteer, please visit librevox.org. The Gettysburg Address. By Abraham Lincoln. November nineteenth. Eighteen sixty three. Four score and seven years ago, our fathers brought forth on this continent a new nation. conceived in liberty, and dedicated to the proposition that all men are created equal. Now we are in."
        );
        assert!(tentative_pushes > 10, "{tentative_pushes}");
    }

    /// Resampled in pieces of any size, a stream is what resampling it whole
    /// gives.
    #[test]
    fn stream_resampling_matches_resampling_the_whole() {
        let input: Vec<f32> = (0..10_007).map(|i| ((i as f32) * 0.013).sin()).collect();
        for (from, to) in [
            (48_000, 24_000),
            (44_100, 24_000),
            (16_000, 24_000),
            (24_000, 24_000),
        ] {
            let whole = super::super::model::resample_linear(&input, from, to);
            for piece in [1, 7, 160, 441, 4_096] {
                let mut resampler = super::super::live::StreamResampler::new(from, to);
                let mut streamed = Vec::new();
                for chunk in input.chunks(piece) {
                    streamed.extend(resampler.push(chunk));
                }
                streamed.extend(resampler.finish());
                assert_eq!(streamed.len(), whole.len(), "{from}->{to} by {piece}");
                let worst = streamed
                    .iter()
                    .zip(&whole)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f32::max);
                assert!(worst < 1e-5, "{from}->{to} by {piece}: {worst}");
            }
        }
        let mut resampler = super::super::live::StreamResampler::new(48_000, 24_000);
        assert!(resampler.push(&[]).is_empty());
        assert!(resampler.finish().is_empty());
    }

    /// Transcriptions running at once on one model on the GPU each finish
    /// with the transcript one alone gives. Two at once used to fail in wgpu,
    /// both copying their logits into one staging buffer while it was mapped.
    #[tokio::test]
    #[ignore = "downloads qwen3-asr-0.6b (1.6 GB) and needs a GPU"]
    async fn parallel_gpu_transcriptions_share_a_model() {
        let transcriber = std::sync::Arc::new(
            Transcriber::builder("qwen3-asr-0.6b")
                .gpu()
                .quiet()
                .build()
                .await
                .expect("Failed to build transcriber"),
        );
        let alone = transcriber.transcribe_file(speech_fixture()).unwrap().text;
        let jobs: Vec<_> = (0..4)
            .map(|_| {
                let transcriber = transcriber.clone();
                std::thread::spawn(move || {
                    (0..2)
                        .map(|_| transcriber.transcribe_file(speech_fixture()).unwrap().text)
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for job in jobs {
            for text in job.join().expect("a parallel transcription panicked") {
                assert_eq!(text, alone);
            }
        }
    }
}
