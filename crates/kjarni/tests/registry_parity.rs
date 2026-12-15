//! Every encoder and seq2seq model in the registry against PyTorch, through
//! the task API every binding calls, on the CPU and the GPU.
//!
//! `tests/parity/make.py` writes one reference per model from its kjarni-ai
//! repository with transformers 4.57.3 and sentence-transformers. The texts mix
//! lengths and languages, and the longest is over 512 tokens, so truncation is
//! checked too. What is compared:
//!
//! - embedders: the default embedding (the model's own pooling and
//!   normalisation) and the pooled vector unnormalised, each text alone and in
//!   one batch, within 1e-4;
//! - classifiers: logits within 1e-3, and the default scores, as transformers'
//!   pipeline gives them, within 1e-4;
//! - the reranker: each document's logit, within 1e-3;
//! - zero-shot: each label's score, single- and multi-label, within 1e-4;
//! - NER: each entity's label, text and span exactly and its score within
//!   1e-4, with `simple`, `first` and `max` aggregation;
//! - seq2seq: the output text exactly, with each side's default settings and
//!   greedy. Summarizers and translators use the task's settings, as
//!   transformers' pipelines do; text-to-text generation uses the model's
//!   `generation_config.json`, as `generate()` does.
//!
//! Embeddings are compared normalised, as Kjarni returns them by default, and
//! the pooled vector unnormalised; the test notes models whose
//! sentence-transformers output is not normalised.
//!
//! `every_registry_encoder_and_seq2seq_model_has_a_reference` runs everywhere;
//! a model added to the registry without a reference fails it. The rest are
//! `#[ignore]`d: they download every model, so they run in
//! `./test-everything.sh`. `KJARNI_PARITY_MODELS=bge-m3,toxic-bert` limits
//! them to those models.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kjarni::ner::{Aggregation, EntityRecognizer};
use kjarni::seq2seq::Seq2SeqGenerator;
use kjarni::{Classifier, Embedder, ModelTask, ModelType, Reranker, Summarizer, Translator};
use serde_json::Value;

/// The registry tasks this file covers.
const TASKS: [ModelTask; 7] = [
    ModelTask::Embedding,
    ModelTask::ReRanking,
    ModelTask::SentimentAnalysis,
    ModelTask::Classification,
    ModelTask::ZeroShotClassification,
    ModelTask::TokenClassification,
    ModelTask::Seq2Seq,
];

fn covered(model: &ModelType) -> bool {
    let task = model.info().task;
    TASKS.contains(&task) || task == ModelTask::Translation
}

fn reference_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity")
        .join(format!("{name}.json"))
}

fn reference(name: &str) -> Value {
    let text = std::fs::read_to_string(reference_path(name)).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn floats(v: &Value) -> Vec<f32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap() as f32)
        .collect()
}

fn strs(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect()
}

fn worst(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "length");
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Dev {
    Cpu,
    Gpu,
}

/// What one model's check found: the largest difference per quantity, and
/// any mismatch that is not a number.
#[derive(Default)]
struct Report {
    worst: BTreeMap<&'static str, (f32, f32)>,
    mismatches: Vec<String>,
    /// Differences in defaults rather than in what is computed.
    notes: Vec<String>,
}

impl Report {
    fn note(&mut self, what: String) {
        self.notes.push(what);
    }

    fn diff(&mut self, what: &'static str, diff: f32, tolerance: f32) {
        let entry = self.worst.entry(what).or_insert((0.0, tolerance));
        if diff > entry.0 || diff.is_nan() {
            entry.0 = diff;
        }
    }

    fn mismatch(&mut self, what: String) {
        self.mismatches.push(what);
    }

    fn failures(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .worst
            .iter()
            // a NaN difference fails too
            .filter(|(_, (d, tol))| d >= tol || d.is_nan())
            .map(|(what, (d, tol))| format!("{what} {d:.2e} (tolerance {tol:.0e})"))
            .collect();
        out.extend(self.mismatches.iter().cloned());
        out
    }

    fn summary(&self) -> String {
        self.worst
            .iter()
            .map(|(what, (d, _))| format!("{what} {d:.1e}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

async fn embedder(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    let texts: Vec<&str> = r["texts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["text"].as_str().unwrap())
        .collect();
    // Kjarni normalises by default; sentence-transformers only with a Normalize
    // module, which some models lack.
    if !r["modules"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m == "Normalize")
    {
        report.note("sentence-transformers leaves it unnormalised; Kjarni normalises".into());
    }
    for (normalized, key) in [(None, "normalized"), (Some(false), "pooled")] {
        let mut b = Embedder::builder(name).quiet(true);
        b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
        if let Some(n) = normalized {
            b = b.normalize(n);
        }
        let model = b.build().await.unwrap();
        let what = if key == "normalized" {
            "embedding"
        } else {
            "pooled, unnormalised"
        };
        let batch = model.embed_batch(&texts).await.unwrap();
        for (i, case) in r["texts"].as_array().unwrap().iter().enumerate() {
            let want = floats(&case[key]);
            let alone = model.embed(texts[i]).await.unwrap();
            report.diff(what, worst(&alone, &want), 1e-4);
            report.diff(what, worst(&batch[i], &want), 1e-4);
        }
    }
}

async fn classifier(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    for logits in [true, false] {
        let mut b = Classifier::builder(name).quiet(true).return_logits(logits);
        b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
        let model = b.build().await.unwrap();
        let labels = strs(&r["labels"]);
        for case in r["texts"].as_array().unwrap() {
            let got = model
                .classify(case["text"].as_str().unwrap())
                .await
                .unwrap();
            for (label, score) in &got.all_scores {
                let want = if logits {
                    let j = labels.iter().position(|l| l == label);
                    let Some(j) = j else {
                        report.mismatch(format!("unknown label {label}"));
                        continue;
                    };
                    case["logits"][j].as_f64().unwrap() as f32
                } else {
                    case["scores"][label].as_f64().unwrap_or(f64::NAN) as f32
                };
                let (what, tol) = if logits {
                    ("logits", 1e-3)
                } else {
                    ("scores", 1e-4)
                };
                report.diff(what, (score - want).abs(), tol);
            }
        }
    }
}

async fn reranker(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    let mut b = Reranker::builder(name).quiet(true);
    b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
    let model = b.build().await.unwrap();
    let docs = strs(&r["docs"]);
    let want = floats(&r["logits"]);
    let got = model
        .rerank(r["query"].as_str().unwrap(), &docs)
        .await
        .unwrap();
    for result in got {
        report.diff("logits", (result.score - want[result.index]).abs(), 1e-3);
    }
}

async fn zero_shot(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    let labels = strs(&r["labels"]);
    for (multi, key) in [(false, "single_label"), (true, "multi_label")] {
        let mut b = Classifier::builder(name).quiet(true).labels(labels.clone());
        b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
        if multi {
            b = b.multi_label();
        }
        let model = b.build().await.unwrap();
        for case in r["texts"].as_array().unwrap() {
            let got = model
                .classify(case["text"].as_str().unwrap())
                .await
                .unwrap();
            for (label, score) in &got.all_scores {
                let want = case[key][label].as_f64().unwrap_or(f64::NAN) as f32;
                report.diff(
                    if multi { "multi-label" } else { "single-label" },
                    (score - want).abs(),
                    1e-4,
                );
            }
        }
    }
}

async fn ner(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    for case in r["texts"].as_array().unwrap() {
        let aggregation = match case["aggregation"].as_str().unwrap() {
            "simple" => Aggregation::Simple,
            "first" => Aggregation::First,
            _ => Aggregation::Max,
        };
        let mut b = EntityRecognizer::builder(name)
            .quiet(true)
            .aggregation(aggregation);
        b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
        let model = b.build().await.unwrap();
        let text = case["text"].as_str().unwrap();
        let got = model.recognize(text).await.unwrap();
        let want = case["entities"].as_array().unwrap();
        let shape = |label: &str, text: &str, start: usize, end: usize| {
            format!("{label} {text:?} {start}..{end}")
        };
        let got_shape: Vec<String> = got
            .iter()
            .map(|e| shape(&e.label, &e.text, e.start, e.end))
            .collect();
        let want_shape: Vec<String> = want
            .iter()
            .map(|e| {
                let (s, t) = (
                    e["start"].as_u64().unwrap() as usize,
                    e["end"].as_u64().unwrap() as usize,
                );
                let span: String = text.chars().skip(s).take(t - s).collect();
                shape(e["label"].as_str().unwrap(), &span, s, t)
            })
            .collect();
        if got_shape != want_shape {
            report.mismatch(format!(
                "{:?} on {text:?}:\n      kjarni: {got_shape:?}\n      torch:  {want_shape:?}",
                case["aggregation"]
            ));
            continue;
        }
        for (g, w) in got.iter().zip(want) {
            report.diff(
                "entity scores",
                (g.score - w["score"].as_f64().unwrap() as f32).abs(),
                1e-4,
            );
        }
    }
}

/// The model's output for `text`, with its own generation settings or greedy.
async fn generate(
    name: &str,
    task: &str,
    text: &str,
    greedy: bool,
    dev: Dev,
) -> Result<String, String> {
    let err = |e: &dyn std::fmt::Display| format!("{e}");
    match task {
        "summarization" => {
            let mut b = Summarizer::builder(name).quiet();
            b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
            if greedy {
                b = b.greedy();
            }
            let m = b.build().await.map_err(|e| err(&e))?;
            m.summarize(text).await.map_err(|e| err(&e))
        }
        "translation" => {
            // opus-mt-<from>-<to>
            let mut langs = name.rsplitn(3, '-');
            let (to, from) = (langs.next().unwrap(), langs.next().unwrap());
            let mut b = Translator::builder(name).quiet();
            b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
            if greedy {
                b = b.greedy();
            }
            let m = b.build().await.map_err(|e| err(&e))?;
            m.translate(text, from, to).await.map_err(|e| err(&e))
        }
        _ => {
            let mut b = Seq2SeqGenerator::builder(name).quiet();
            b = if dev == Dev::Gpu { b.gpu() } else { b.cpu() };
            if greedy {
                b = b.greedy();
            }
            let m = b.build().await.map_err(|e| err(&e))?;
            m.generate(text).await.map_err(|e| err(&e))
        }
    }
}

/// Each text with the default settings and greedy. With no settings given,
/// a text-to-text model must do what `generate()` does with the model's
/// `generation_config.json`: for flan-t5 and ByT5 that is greedy, up to 20
/// tokens.
async fn seq2seq(name: &str, r: &Value, dev: Dev, report: &mut Report) {
    let task = r["task"].as_str().unwrap();
    if task == "translation" {
        translation_ids(name, r, report).await;
    }
    for case in r["texts"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        for (greedy, mode) in [(false, "default"), (true, "greedy")] {
            let want = case[mode].as_str().unwrap();
            match generate(name, task, text, greedy, dev).await {
                Ok(got) if got.trim() == want.trim() => {}
                Ok(got) => report.mismatch(format!(
                    "{mode} on {:?}:\n      kjarni: {got:?}\n      torch:  {want:?}",
                    short(text)
                )),
                Err(e) => report.mismatch(format!("{mode}: {e}")),
            }
        }
    }
}

/// The ids the encoder reads, against `MarianTokenizer`'s. A `tokenizer.json`
/// that lets the input use pieces only the target language has differs here
/// on text with a word from the other language, even where the translation
/// happens to come out the same.
async fn translation_ids(name: &str, r: &Value, report: &mut Report) {
    let m = match Translator::builder(name).quiet().cpu().build().await {
        Ok(m) => m,
        Err(e) => return report.mismatch(format!("ids: {e}")),
    };
    let tokenizer = m.generator().encoder_decoder().model.tokenizer();
    // Kjarni's "zh" is Mandarin in simplified characters, a tag before the text.
    let prefix = if name == "opus-mt-en-zh" {
        ">>cmn_Hans<< "
    } else {
        ""
    };
    for case in r["texts"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let want: Vec<u32> = case["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u32)
            .collect();
        let got = tokenizer.encode(format!("{prefix}{text}"), true).unwrap();
        if got.get_ids() != want.as_slice() {
            report.mismatch(format!(
                "ids for {:?}:\n      kjarni: {:?}\n      torch:  {want:?}",
                short(text),
                got.get_ids()
            ));
        }
    }
}

fn short(text: &str) -> String {
    let s: String = text.chars().take(50).collect();
    if s.len() < text.len() {
        format!("{s}...")
    } else {
        s
    }
}

async fn check_all(dev: Dev) {
    // `KJARNI_PARITY_MODELS=bge-m3,toxic-bert` checks only those.
    let only = std::env::var("KJARNI_PARITY_MODELS").ok();
    let mut failures = Vec::new();
    for model in ModelType::all().filter(covered) {
        let name = model.cli_name();
        if let Some(only) = &only
            && !only.split(',').any(|n| n.trim() == name)
        {
            continue;
        }
        let r = reference(name);
        let mut report = Report::default();
        let task = r["task"].as_str().unwrap();
        match task {
            "embedding" => embedder(name, &r, dev, &mut report).await,
            "classification" => classifier(name, &r, dev, &mut report).await,
            "reranking" => reranker(name, &r, dev, &mut report).await,
            "zero-shot" => zero_shot(name, &r, dev, &mut report).await,
            "ner" => ner(name, &r, dev, &mut report).await,
            _ => seq2seq(name, &r, dev, &mut report).await,
        }
        let bad = report.failures();
        let status = if bad.is_empty() { "ok" } else { "FAILED" };
        eprintln!("  {name:<28} {status:<6} {}", report.summary());
        for b in &bad {
            eprintln!("      {b}");
        }
        for n in &report.notes {
            eprintln!("      note: {n}");
        }
        if !bad.is_empty() {
            failures.push(format!("{name}: {}", bad.join("; ")));
        }
    }
    assert!(
        failures.is_empty(),
        "{dev:?}: {} model(s) differ from torch:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_registry_encoder_and_seq2seq_model_has_a_reference() {
    let missing: Vec<&str> = ModelType::all()
        .filter(covered)
        .map(|m| m.cli_name())
        .filter(|name| !reference_path(name).exists())
        .collect();
    assert!(
        missing.is_empty(),
        "no torch reference for {missing:?}: add each to MODELS in tests/parity/make.py and run it"
    );
}

#[tokio::test]
#[ignore = "downloads every encoder and seq2seq model; runs in test-everything.sh"]
async fn registry_models_match_torch_on_the_cpu() {
    check_all(Dev::Cpu).await;
}

#[tokio::test]
#[ignore = "downloads every encoder and seq2seq model and needs a GPU; runs in test-everything.sh"]
async fn registry_models_match_torch_on_the_gpu() {
    check_all(Dev::Gpu).await;
}
