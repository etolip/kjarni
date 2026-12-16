//! `kjarni listen`: speech to text from the microphone, word by word.

use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Result, anyhow};
use kjarni::transcriber::{LiveWord, Transcriber};

use super::mic::Microphone;

/// Past this many seconds behind the microphone, say once that the model is
/// not keeping up.
const LAG_WARNING_SECS: f32 = 3.0;

/// Run the listen command.
pub async fn run(
    model: &str,
    model_path: Option<&str>,
    language: Option<&str>,
    device: Option<&str>,
    gpu: bool,
    quiet: bool,
) -> Result<()> {
    let mut builder = Transcriber::builder(model);
    if let Some(path) = model_path {
        builder = builder.model_path(path);
    }
    builder = if gpu { builder.gpu() } else { builder.cpu() };
    if quiet {
        builder = builder.quiet();
    }
    if let Some(lang) = language {
        builder = builder.language(lang);
    }
    let transcriber = builder.build().await.map_err(|e| anyhow!("{e}"))?;

    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = stop.clone();
        tokio::spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                stop.store(true, Ordering::Relaxed);
            }
        });
    }
    let device = device.map(str::to_string);
    tokio::task::spawn_blocking(move || listen(&transcriber, device.as_deref(), &stop, quiet))
        .await
        .map_err(|e| anyhow!("{e}"))?
}

/// Captures and transcribes until `stop`, on this thread: some platforms'
/// audio streams must stay on the thread that opened them.
fn listen(
    transcriber: &Transcriber,
    device: Option<&str>,
    stop: &AtomicBool,
    quiet: bool,
) -> Result<()> {
    let mic = Microphone::open(device)?;
    let mut live = transcriber.live(mic.sample_rate())?;
    if !quiet {
        eprintln!(
            "Listening on {} ({} Hz) with {}. Press Ctrl-C to stop.",
            mic.name(),
            mic.sample_rate(),
            transcriber.model_name()
        );
    }
    let mut out = Printer {
        tentative: std::io::IsTerminal::is_terminal(&std::io::stdout()),
        ..Printer::default()
    };
    let mut warned = false;
    while !stop.load(Ordering::Relaxed) {
        let Some(samples) = mic.recv_timeout(Duration::from_millis(100))? else {
            continue;
        };
        out.print(&live.push(&samples)?)?;
        let behind = mic.captured_secs() - live.duration_secs();
        if !warned && behind > LAG_WARNING_SECS {
            warned = true;
            eprintln!(
                "\n[{behind:.0} s behind the microphone: this device is too slow for live \
                 speech with this model{}]",
                if transcriber.device() == kjarni::Device::Cpu {
                    "; try --gpu"
                } else {
                    ""
                }
            );
        }
    }
    drop(mic);
    out.print(&live.finish()?)?;
    out.end()
}

/// Writes words as they come, a sentence to a line. With `tentative`, the
/// words not yet final follow in grey and are rewritten by the next print.
#[derive(Default)]
struct Printer {
    mid_line: bool,
    tentative: bool,
    /// Whether grey words follow the cursor's saved place.
    shown: bool,
}

const SAVE_CURSOR: &str = "\x1b7";
const RESTORE_AND_CLEAR: &str = "\x1b8\x1b[J";
const GREY: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

impl Printer {
    fn print(&mut self, words: &[LiveWord]) -> Result<()> {
        let mut stdout = std::io::stdout().lock();
        self.write(&mut stdout, words)?;
        stdout.flush()?;
        Ok(())
    }

    fn write(&mut self, out: &mut impl Write, words: &[LiveWord]) -> Result<()> {
        if self.shown {
            write!(out, "{RESTORE_AND_CLEAR}")?;
            self.shown = false;
        }
        let finals = words.iter().filter(|w| w.is_final);
        // A word from the model can hold more than one, such as "crêpes. Pour".
        for word in finals.flat_map(|w| w.text.split_whitespace()) {
            if self.mid_line {
                write!(out, " ")?;
            }
            write!(out, "{word}")?;
            self.mid_line = true;
            if word.ends_with(['.', '?', '!']) {
                writeln!(out)?;
                self.mid_line = false;
            }
        }
        let tentative: Vec<&str> = words
            .iter()
            .filter(|w| !w.is_final)
            .map(|w| w.text.as_str())
            .collect();
        if self.tentative && !tentative.is_empty() {
            let gap = if self.mid_line { " " } else { "" };
            write!(
                out,
                "{SAVE_CURSOR}{GREY}{gap}{}{RESET}",
                tentative.join(" ")
            )?;
            self.shown = true;
        }
        Ok(())
    }

    fn end(&mut self) -> Result<()> {
        let mut stdout = std::io::stdout().lock();
        if self.shown {
            write!(stdout, "{RESTORE_AND_CLEAR}")?;
            self.shown = false;
        }
        if self.mid_line {
            writeln!(stdout)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(texts: &[&str]) -> Vec<LiveWord> {
        texts
            .iter()
            .map(|t| LiveWord {
                text: t.to_string(),
                start: 0.0,
                is_final: true,
            })
            .collect()
    }

    fn tentative(texts: &[&str]) -> Vec<LiveWord> {
        let mut w = words(texts);
        for w in &mut w {
            w.is_final = false;
        }
        w
    }

    /// Tentative words follow in grey on a terminal and are wiped by the next
    /// print; elsewhere only final words are written.
    #[test]
    fn printer_shows_tentative_words_until_the_next_print() {
        let first = tentative(&["Four", "score"]);
        let mut second = words(&["Four", "score"]);
        second.extend(tentative(&["and", "seven"]));
        let third = words(&["and", "seven."]);

        let mut printer = Printer {
            tentative: true,
            ..Printer::default()
        };
        let mut out = Vec::new();
        for push in [&first, &second, &third] {
            printer.write(&mut out, push).unwrap();
        }
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "\x1b7\x1b[2mFour score\x1b[0m\x1b8\x1b[JFour score\x1b7\x1b[2m and seven\x1b[0m\x1b8\x1b[J and seven.\n"
        );

        let mut printer = Printer::default();
        let mut out = Vec::new();
        for push in [&first, &second, &third] {
            printer.write(&mut out, push).unwrap();
        }
        assert_eq!(String::from_utf8(out).unwrap(), "Four score and seven.\n");
    }

    /// A sentence to a line, across pushes, including a sentence that ends
    /// inside one of the model's words.
    #[test]
    fn printer_puts_each_sentence_on_its_own_line() {
        let mut printer = Printer::default();
        let mut out = Vec::new();
        printer
            .write(&mut out, &words(&["Bonjour,", "nous"]))
            .unwrap();
        printer
            .write(
                &mut out,
                &words(&["allons", "préparer", "des", "crêpes. Pour"]),
            )
            .unwrap();
        printer.write(&mut out, &words(&["cela?", "Oui"])).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "Bonjour, nous allons préparer des crêpes.\nPour cela?\nOui"
        );
        assert!(printer.mid_line);
    }
}
