//! Text to speech with Kokoro.

use anyhow::{Result, anyhow};
use kjarni::speaker::{SpeakOptions, Speaker};

pub struct SpeakArgs<'a> {
    pub input: &'a [String],
    pub output: Option<&'a str>,
    pub voice: &'a str,
    pub speed: f32,
    pub model: &'a str,
    pub model_path: Option<&'a str>,
    pub phonemes: bool,
    pub show_phonemes: bool,
    pub list_voices: bool,
    pub seed: u64,
    pub fallback: bool,
    pub lexicons: &'a [String],
    pub gpu: bool,
    pub quiet: bool,
}

pub async fn run(args: SpeakArgs<'_>) -> Result<()> {
    if let Some(path) = args.output {
        check_output(path)?;
    }
    let mut builder = match args.model_path {
        Some(path) => Speaker::builder("").model_path(path),
        None => Speaker::builder(args.model),
    };
    // Listing voices or speaking phonemes needs no dictionaries or byt5-g2p.
    let fallback = args.fallback && !args.phonemes && !args.list_voices;
    builder = builder
        .voice(args.voice)
        .speed(args.speed)
        .seed(args.seed)
        .fallback(fallback);
    for path in args.lexicons {
        builder = builder.lexicon(path);
    }
    builder = if args.gpu {
        builder.gpu()
    } else {
        builder.cpu()
    };
    if args.quiet {
        builder = builder.quiet();
    }
    let speaker = builder.build().await?;

    if args.list_voices {
        for voice in speaker.voices() {
            println!("{voice}");
        }
        return Ok(());
    }

    let text = crate::commands::util::resolve_inputs(args.input)?.join("\n");
    if text.trim().is_empty() {
        return Err(anyhow!("Nothing to speak: no text given."));
    }
    let options = SpeakOptions::default();

    if args.show_phonemes {
        println!("{}", speaker.phonemes(&text, None)?);
        return Ok(());
    }

    match args.output {
        Some(path) => {
            let speech = if args.phonemes {
                speaker.speak_phonemes(&text, &options)?
            } else {
                speaker.speak_with(&text, &options)?
            };
            let bytes = if path.to_ascii_lowercase().ends_with(".pcm") {
                speech.to_pcm16()
            } else {
                speech.to_wav()
            };
            std::fs::write(path, bytes)?;
            if !args.quiet {
                eprintln!("{:.1} s of speech written to {path}", speech.duration());
            }
        }
        None => {
            let mut player = crate::commands::play::Player::open(speaker.sample_rate())?;
            if args.phonemes {
                player.play(speaker.speak_phonemes(&text, &options)?.samples)?;
            } else {
                for piece in speaker.stream_with(&text, &options)? {
                    player.play(piece?.samples)?;
                }
            }
            player.finish()?;
        }
    }
    Ok(())
}

/// Audio is written as WAV, or as raw 16-bit PCM for `.pcm`.
fn check_output(path: &str) -> Result<()> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".wav") || lower.ends_with(".pcm") {
        Ok(())
    } else {
        Err(anyhow!(
            "Kjarni writes speech as .wav or .pcm (16-bit, 24 kHz, mono), not '{path}'. \
             MP3, Opus and FLAC come with kjarni-ai/kjarni#445."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_wav_and_pcm_only() {
        assert!(check_output("out.wav").is_ok());
        assert!(check_output("OUT.WAV").is_ok());
        assert!(check_output("raw.pcm").is_ok());
        let err = check_output("out.mp3").unwrap_err().to_string();
        assert!(err.contains("#445"), "{err}");
    }
}
