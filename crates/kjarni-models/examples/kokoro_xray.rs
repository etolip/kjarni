//! Go/no-go proof for the "X-ray of a voice" demo: speak one sentence, then
//! edit the predicted F0 and energy between `predict` and `decode` and write
//! each variant, all from the same seed so they differ only by the edit.
//!
//! ```text
//! cargo run --release -p kjarni-models --example kokoro_xray -- \
//!     ~/.cache/kjarni/kjarni-ai_Kokoro-82M af_heart "I never said she stole the money." /tmp/opencode/xray
//! ```

use std::path::Path;

use anyhow::{Context, Result};
use kjarni_models::models::kokoro::{KokoroModel, Noise, Prosody};
use kjarni_models::tts::g2p::{EnglishG2p, lexicon_file};

fn write_wav(path: &str, samples: &[f32], rate: u32) -> Result<()> {
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())
        .collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    std::fs::write(path, out).with_context(|| format!("writing {path}"))
}

/// Frame range (F0/energy index range, two values per frame) of each word.
fn word_ranges(phonemes: &str, durations: &[usize]) -> Vec<(String, usize, usize)> {
    // ids are [boundary] + one per phoneme char + [boundary]
    let mut starts = vec![0usize; durations.len() + 1];
    for (i, d) in durations.iter().enumerate() {
        starts[i + 1] = starts[i] + d;
    }
    let mut out = Vec::new();
    let mut tok = 1; // skip the leading boundary
    for word in phonemes.split(' ') {
        let n = word.chars().count();
        if n > 0 {
            out.push((word.to_string(), 2 * starts[tok], 2 * starts[tok + n]));
        }
        tok += n + 1; // the space is a token too
    }
    out
}

fn voiced_mean(f0: &[f32]) -> f32 {
    let v: Vec<f32> = f0.iter().copied().filter(|&x| x > 1.0).collect();
    v.iter().sum::<f32>() / v.len().max(1) as f32
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, voice_name, text, out] = args.as_slice() else {
        anyhow::bail!("usage: kokoro_xray <model folder> <voice> <text> <out dir>");
    };
    std::fs::create_dir_all(out)?;
    let model = KokoroModel::from_folder(Path::new(dir))?;
    let voice = model.voice(voice_name)?;
    let g2p = EnglishG2p::from_file(
        &lexicon_file(Path::new(dir))?,
        voice_name.starts_with('b'),
        None,
    )?;
    let phonemes = g2p.phonemize(text)?;
    println!("phonemes: {phonemes}");

    let ids = model.tokenize(&phonemes)?;
    let style = voice.style(phonemes.chars().count());
    let base = model.predict(&ids, style, 1.0)?;
    let words = word_ranges(&phonemes, &base.durations);
    let mean = voiced_mean(&base.f0);
    println!(
        "{} frames, mean voiced F0 {mean:.0} Hz",
        base.durations.iter().sum::<usize>()
    );
    for (w, a, b) in &words {
        let seg = &base.f0[*a..*b];
        let sec = |i: usize| {
            i as f32 / 2.0 * model.samples_per_frame() as f32 / model.sample_rate() as f32
        };
        println!(
            "  {w:<14} {:>3} frames  F0 {:>4.0} Hz  {:.3}s-{:.3}s",
            (b - a) / 2,
            voiced_mean(seg),
            sec(*a),
            sec(*b)
        );
    }

    let render = |name: &str, p: &Prosody| -> Result<()> {
        let audio = model.decode(p, style, Noise::Seed(7))?;
        write_wav(&format!("{out}/{name}.wav"), &audio, model.sample_rate())?;
        println!(
            "wrote {name}.wav ({:.2}s)",
            audio.len() as f32 / model.sample_rate() as f32
        );
        Ok(())
    };

    // How long decode alone takes: it is what an edit has to wait for.
    let t = std::time::Instant::now();
    let _ = model.decode(&base, style, Noise::Seed(7))?;
    println!("decode took {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    render("1_original", &base)?;

    // Flat pitch: every voiced frame at the mean.
    let mut p = base.clone();
    for x in p.f0.iter_mut().filter(|x| **x > 1.0) {
        *x = mean;
    }
    render("2_flat_pitch", &p)?;

    // Emphasis on a word: pitch and energy up on that word only.
    for (tag, target) in [
        ("3_emph_never", "nˈɛvəɹ"),
        ("4_emph_she", "ʃi"),
        ("5_emph_stole", "stˈOl"),
    ] {
        let mut p = base.clone();
        if let Some((_, a, b)) = words.iter().find(|(w, _, _)| w == target) {
            for x in p.f0[*a..*b].iter_mut().filter(|x| **x > 1.0) {
                *x *= 1.35;
            }
            for x in p.energy[*a..*b].iter_mut() {
                *x *= 1.4;
            }
            render(tag, &p)?;
        } else {
            println!(
                "skip {tag}: no word {target} (have {:?})",
                words.iter().map(|w| &w.0).collect::<Vec<_>>()
            );
        }
    }

    // Question: a pitch rise across the voiced frames of the last word.
    let mut p = base.clone();
    if let Some((_, a, b)) = words.last() {
        let voiced: Vec<usize> = (*a..*b).filter(|&i| base.f0[i] > 1.0).collect();
        let n = voiced.len().max(1) as f32;
        for (k, &i) in voiced.iter().enumerate() {
            p.f0[i] *= 1.0 + 0.6 * (k as f32 / n);
        }
    }
    render("6_question_rise", &p)?;

    // Monotone energy.
    let mut p = base.clone();
    let m = p.energy.iter().sum::<f32>() / p.energy.len() as f32;
    for x in p.energy.iter_mut() {
        *x = m;
    }
    render("7_flat_energy", &p)?;

    // Slow the word "never" by doubling its frames: durations, F0 and energy
    // must grow together, and so do the text rows' repeats (handled by align).
    let mut p = base.clone();
    if let Some(i) = words.iter().position(|(w, _, _)| w == "nˈɛvəɹ") {
        let first_tok = 1 + words[..i]
            .iter()
            .map(|(w, _, _)| w.chars().count() + 1)
            .sum::<usize>();
        let n = words[i].0.chars().count();
        let mut f0 = Vec::new();
        let mut en = Vec::new();
        let mut durs = Vec::new();
        let mut pos = 0;
        for (t, &d) in base.durations.iter().enumerate() {
            let seg = pos..pos + 2 * d;
            let stretch = t >= first_tok && t < first_tok + n;
            if stretch {
                let nd = d * 2;
                durs.push(nd);
                for k in 0..2 * nd {
                    f0.push(base.f0[seg.start + k * (2 * d) / (2 * nd)]);
                    en.push(base.energy[seg.start + k * (2 * d) / (2 * nd)]);
                }
            } else {
                durs.push(d);
                f0.extend_from_slice(&base.f0[seg.clone()]);
                en.extend_from_slice(&base.energy[seg.clone()]);
            }
            pos += 2 * d;
        }
        p.durations = durs;
        p.f0 = f0;
        p.energy = en;
        render("8_slow_never", &p)?;
    }
    Ok(())
}
