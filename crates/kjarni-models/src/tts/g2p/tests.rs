//! Against misaki itself on 230 sentences in `testdata/misaki.json`, which
//! `testdata/make.py` writes, and 60 more the tagging rules were not tuned
//! on.

use std::path::PathBuf;

use kjarni_transformers::models::ModelType;
use kjarni_transformers::models::registry::get_default_cache_dir;
use serde::Deserialize;

use super::byt5::Byt5Fallback;
use super::overrides::Reading;
use super::{EnglishG2p, Fallback, lexicon_file};

#[derive(Deserialize)]
struct Reference {
    sentences: Vec<Sentence>,
    held_out: Vec<Sentence>,
}

#[derive(Deserialize)]
struct Sentence {
    text: String,
    us: String,
    gb: String,
    us_fallback: Vec<String>,
    gb_fallback: Vec<String>,
}

fn reference() -> Reference {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/tts/g2p/testdata/misaki.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Kokoro's dictionaries, beside its weights in the cache, or `None` with a
/// `skipping:` line.
fn dictionaries() -> Option<PathBuf> {
    let dir = ModelType::Kokoro82M.cache_dir(&get_default_cache_dir());
    let path = lexicon_file(&dir).ok().filter(|p| p.exists());
    if path.is_none() {
        eprintln!(
            "skipping: Kokoro's English dictionaries are not in {}; \
             scripts/kokoro_safetensors.py writes them",
            dir.display()
        );
    }
    path
}

/// The share of sentences that come out exactly as misaki's, overall and
/// where misaki needed no fallback, and every one that does not.
fn compare(g2p: &EnglishG2p, british: bool, sentences: &[Sentence], set: &str) -> (f64, f64) {
    let (mut same, mut same_known, mut known) = (0, 0, 0);
    let dialect = if british { "gb" } else { "us" };
    for s in sentences {
        let (want, fallback) = if british {
            (&s.gb, &s.gb_fallback)
        } else {
            (&s.us, &s.us_fallback)
        };
        let got = g2p.phonemize(&s.text).unwrap();
        let equal = got == *want;
        same += equal as usize;
        if fallback.is_empty() {
            known += 1;
            same_known += equal as usize;
        }
        if !equal {
            println!(
                "{dialect} {:?}\n   kjarni: {got}\n   misaki: {want}",
                s.text
            );
            if !fallback.is_empty() {
                println!("   (misaki asked espeak-ng for {fallback:?})");
            }
        }
    }
    let n = sentences.len();
    println!(
        "{dialect}, {set}: {same} of {n} sentences the same ({:.1}%); {same_known} of {known} where misaki used no fallback ({:.1}%)",
        100.0 * same as f64 / n as f64,
        100.0 * same_known as f64 / known as f64
    );
    (same as f64 / n as f64, same_known as f64 / known as f64)
}

/// Without a fallback, every word misaki's dictionaries read is read the
/// same; a word only espeak-ng or byt5-g2p could read is left out.
#[test]
fn sentences_match_misaki_without_a_fallback() {
    let Some(path) = dictionaries() else { return };
    let r = reference();
    for british in [false, true] {
        let g2p = EnglishG2p::from_file(&path, british, None).unwrap();
        let (_, known) = compare(&g2p, british, &r.sentences, "tuned on");
        assert!(known > 0.95, "{:.1}% of sentences match", known * 100.0);
        let (_, known) = compare(&g2p, british, &r.held_out, "held out");
        assert!(
            known > 0.8,
            "{:.1}% of held-out sentences match",
            known * 100.0
        );
    }
}

/// With byt5-g2p for the words the dictionaries lack.
#[tokio::test]
#[ignore = "downloads byt5-g2p (1.2 GB)"]
async fn sentences_match_misaki_with_byt5_g2p() {
    let Some(path) = dictionaries() else { return };
    let r = reference();
    for british in [false, true] {
        let fallback = Byt5Fallback::from_registry(british, None).await.unwrap();
        let g2p = EnglishG2p::from_file(&path, british, Some(Box::new(fallback))).unwrap();
        compare(&g2p, british, &r.sentences, "tuned on");
        compare(&g2p, british, &r.held_out, "held out");
    }
}

/// byt5-g2p's words, mapped onto Kokoro's symbols, for the names misaki
/// sends to espeak-ng. transformers gives `ˈkjɑɹni` and `ˈɹeɪkjəvik` for
/// `<eng-us>: Kjarni` and `<eng-us>: Reykjavík` without `</s>`.
#[tokio::test]
#[ignore = "downloads byt5-g2p (1.2 GB)"]
async fn byt5_g2p_reads_unknown_words() {
    let fallback = Byt5Fallback::from_registry(false, None).await.unwrap();
    for (word, want) in [("Kjarni", "kjˈɑɹni"), ("Reykjavík", "ɹˈAkjəvik")] {
        assert_eq!(
            fallback.phonemes(word).unwrap().as_deref(),
            Some(want),
            "{word}"
        );
    }
}

#[derive(Deserialize)]
struct Overrides {
    markup: Vec<Pair>,
    words: std::collections::BTreeMap<String, String>,
    with_words: Vec<Pair>,
}

#[derive(Deserialize)]
struct Pair {
    text: String,
    us: String,
    gb: String,
}

/// misaki's markup and gold-dictionary words, from `testdata/overrides.py`.
fn overrides() -> Overrides {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/tts/g2p/testdata/overrides.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn mismatches(g2p: &EnglishG2p, british: bool, pairs: &[Pair]) -> Vec<String> {
    pairs
        .iter()
        .filter_map(|p| {
            let want = if british { &p.gb } else { &p.us };
            let got = g2p.phonemize(&p.text).unwrap();
            (got != *want).then(|| format!("{:?}\n   kjarni: {got}\n   misaki: {want}", p.text))
        })
        .collect()
}

#[test]
fn markup_is_read_as_misaki_reads_it() {
    let Some(path) = dictionaries() else { return };
    let r = overrides();
    for british in [false, true] {
        let g2p = EnglishG2p::from_file(&path, british, None).unwrap();
        let wrong = mismatches(&g2p, british, &r.markup);
        assert!(wrong.is_empty(), "british {british}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn added_words_are_read_as_misaki_reads_its_own() {
    let Some(path) = dictionaries() else { return };
    let r = overrides();
    let words: Vec<(String, Reading)> = r
        .words
        .iter()
        .map(|(w, ps)| (w.clone(), Reading::Phonemes(ps.clone())))
        .collect();
    for british in [false, true] {
        let mut g2p = EnglishG2p::from_file(&path, british, None).unwrap();
        g2p.add_words(&words).unwrap();
        let wrong = mismatches(&g2p, british, &r.with_words);
        assert!(wrong.is_empty(), "british {british}:\n{}", wrong.join("\n"));
    }
}

#[test]
fn a_spelling_is_read_as_that_spelling_is() {
    let Some(path) = dictionaries() else { return };
    let mut g2p = EnglishG2p::from_file(&path, false, None).unwrap();
    let win = g2p.phonemize("win").unwrap();
    assert_eq!(win, "wˈɪn");
    g2p.add_words(&[("Nguyen".into(), Reading::parse("win"))])
        .unwrap();
    assert_eq!(g2p.phonemize("Nguyen").unwrap(), win);
    assert_eq!(g2p.phonemize("nguyen").unwrap(), win);
}

#[test]
fn the_symbols_checked_are_kokoro_s_vocabulary() {
    let dir = ModelType::Kokoro82M.cache_dir(&get_default_cache_dir());
    let Ok(config) = std::fs::read_to_string(dir.join("config.json")) else {
        eprintln!("skipping: no Kokoro config.json in {}", dir.display());
        return;
    };
    let config: serde_json::Value = serde_json::from_str(&config).unwrap();
    let mut vocab: Vec<&str> = config["vocab"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    vocab.sort();
    let mut ours: Vec<String> = super::overrides::KOKORO_VOCAB
        .chars()
        .map(String::from)
        .collect();
    ours.sort();
    assert_eq!(ours, vocab);
}

#[test]
fn phonemes_kokoro_cannot_say_are_refused() {
    let Some(path) = dictionaries() else { return };
    let mut g2p = EnglishG2p::from_file(&path, false, None).unwrap();
    let err = g2p
        .add_words(&[("Kjarni".into(), Reading::parse("/kjˈarnʏ/"))])
        .unwrap_err()
        .to_string();
    assert!(err.contains("'ʏ'") && err.contains("Kjarni"), "{err}");
    let err = g2p
        .phonemize("[Kjarni](/kjˈarnʏ/)")
        .unwrap_err()
        .to_string();
    assert!(err.contains("'ʏ'"), "{err}");
    let err = g2p
        .add_words(&[("New York".into(), Reading::parse("/nu jɔɹk/"))])
        .unwrap_err()
        .to_string();
    assert!(err.contains("single word"), "{err}");
}
