//! Plays a recording into a live transcription as a microphone would, a
//! piece at a time, and reports how far behind the speech the final words
//! came and how they compare with transcribing the whole file.
//!
//! ```text
//! cargo run --release -p kjarni --example live_file -- whisper-small speech.wav [cpu|gpu] [piece-secs] [-v] [--fixed] [--lang=en]
//! ```
//!
//! Time is counted in audio. Each push takes all the audio that has arrived
//! by then, at least one piece, so a slow push means a bigger next one, as
//! with a microphone. `--fixed` pushes exactly one piece at a time instead,
//! as a test does, and `-v` prints every push.

use std::time::Instant;

use kjarni::transcriber::Transcriber;
use kjarni_transformers::audio::{AudioLoaderConfig, load_audio};

fn key(w: &str) -> String {
    w.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Word error rate of `hyp` against `reference`, both split at spaces.
fn wer(reference: &str, hyp: &str) -> f32 {
    let r: Vec<String> = reference
        .split_whitespace()
        .map(key)
        .filter(|w| !w.is_empty())
        .collect();
    let h: Vec<String> = hyp
        .split_whitespace()
        .map(key)
        .filter(|w| !w.is_empty())
        .collect();
    let mut prev: Vec<usize> = (0..=h.len()).collect();
    for (i, rw) in r.iter().enumerate() {
        let mut cur = vec![i + 1; h.len() + 1];
        for (j, hw) in h.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(rw != hw))
                .min(prev[j + 1] + 1)
                .min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[h.len()] as f32 / r.len().max(1) as f32
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let model = args.get(1).map_or("whisper-small", String::as_str);
    let file = args.get(2).expect("a recording");
    let gpu = args.get(3).is_some_and(|d| d == "gpu");
    let piece_secs: f32 = args
        .get(4)
        .filter(|a| !a.starts_with('-'))
        .map_or(0.25, |s| s.parse().unwrap());
    let verbose = args.iter().any(|a| a == "-v");
    // Pieces of exactly piece-secs whatever the clock, as a test pushes them.
    let fixed = args.iter().any(|a| a == "--fixed");

    let mut builder = Transcriber::builder(model).quiet();
    if let Some(lang) = args.iter().find_map(|a| a.strip_prefix("--lang=")) {
        builder = builder.language(lang);
    }
    builder = if gpu { builder.gpu() } else { builder.cpu() };
    let transcriber = builder.build().await?;
    let audio = load_audio(
        file,
        &AudioLoaderConfig {
            max_duration_secs: None,
            target_duration_secs: None,
            ..Default::default()
        },
    )?;
    let rate = audio.sample_rate;
    let samples = audio.samples;
    let length = samples.len() as f32 / rate as f32;

    let t0 = Instant::now();
    let whole = transcriber.transcribe_audio(&samples, rate)?;
    let whole_secs = t0.elapsed().as_secs_f32();
    let mut passes: Vec<f32> = Vec::new();

    let mut live = transcriber.live(rate)?;
    let piece = ((piece_secs * rate as f32) as usize).max(1);
    let secs = |n: usize| n as f32 / rate as f32;
    // The clock, in seconds of recording; pushes take real time on it.
    let mut now = 0f32;
    let mut pos = 0usize;
    let mut busy = 0f32;
    let mut finals: Vec<(String, f32, f32)> = Vec::new(); // text, start, when final
    let mut tentative_shown = 0usize;
    while pos < samples.len() {
        // Wait for the next piece, then take all the audio there is by now,
        // as a microphone buffer would hold it.
        now = now.max(secs((pos + piece).min(samples.len())));
        let upto = if fixed {
            (pos + piece).min(samples.len())
        } else {
            ((now * rate as f32) as usize).clamp(pos + 1, samples.len())
        };
        let t0 = Instant::now();
        let words = live.push(&samples[pos..upto])?;
        let took = t0.elapsed().as_secs_f32();
        pos = upto;
        busy += took;
        if took > 0.02 {
            passes.push(took);
        }
        now += took;
        if verbose && !words.is_empty() {
            let show: Vec<String> = words
                .iter()
                .map(|w| {
                    format!(
                        "{}{}@{:.2}",
                        if w.is_final { "" } else { "~" },
                        w.text,
                        w.start
                    )
                })
                .collect();
            println!("[{now:6.2}] {}", show.join(" "));
        }
        for w in &words {
            if w.is_final {
                finals.push((w.text.clone(), w.start, now));
            }
        }
        tentative_shown += words.iter().filter(|w| !w.is_final).count();
    }
    let t0 = Instant::now();
    let rest = live.finish()?;
    let took = t0.elapsed().as_secs_f32();
    busy += took;
    now += took;
    if verbose {
        println!(
            "[finish] {}",
            rest.iter()
                .map(|w| w.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    for w in rest {
        finals.push((w.text, w.start, now));
    }

    let text = finals
        .iter()
        .map(|f| f.0.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut delays: Vec<f32> = finals.iter().map(|f| f.2 - f.1).collect();
    delays.sort_by(f32::total_cmp);
    let pct = |p: f32| {
        delays
            .get(((delays.len() as f32 - 1.0) * p) as usize)
            .copied()
            .unwrap_or(0.0)
    };
    println!(
        "model {model} on {}, {length:.1} s of audio in {piece_secs} s pieces",
        if gpu { "GPU" } else { "CPU" }
    );
    println!("live : {text}");
    println!("whole: {}", whole.text.trim());
    println!(
        "words final {}, WER vs whole file {:.1}%, delay from word start to final: median {:.2} s, p90 {:.2} s, max {:.2} s",
        finals.len(),
        100.0 * wer(&whole.text, &text),
        pct(0.5),
        pct(0.9),
        pct(1.0),
    );
    println!(
        "compute {busy:.1} s for {length:.1} s of audio ({:.2}x real time), last word final {:.2} s after the end, tentative words shown {tentative_shown}",
        busy / length,
        now - length
    );
    passes.sort_by(f32::total_cmp);
    println!(
        "passes {}, each median {:.2} s, max {:.2} s; whole file once {whole_secs:.2} s",
        passes.len(),
        passes.get(passes.len() / 2).copied().unwrap_or(0.0),
        passes.last().copied().unwrap_or(0.0)
    );
    Ok(())
}
