//! Word to IPA with a grapheme-to-phoneme model.

use anyhow::{Result, anyhow};
use kjarni::pronouncer::{Pronouncer, language_code};
use serde_json::json;

pub async fn run(
    input: &[String],
    language: &str,
    model: &str,
    model_path: Option<&str>,
    format: &str,
    gpu: bool,
    quiet: bool,
) -> Result<()> {
    // Fail on an unknown model or language here, before anything loads.
    if model_path.is_none() {
        let _ = crate::commands::util::resolve_model(model, Some("seq2seq"))?;
    }
    let language = language_code(language)?;
    check_format(format)?;

    let resolved = crate::commands::util::resolve_inputs(input)?;
    let words = split_words(&resolved);
    if words.is_empty() {
        return Err(anyhow!("No words provided."));
    }

    let mut builder = match model_path {
        // The folder's config says what the model is.
        Some(path) => Pronouncer::builder("").model_path(path),
        None => Pronouncer::builder(model),
    };
    builder = if gpu { builder.gpu() } else { builder.cpu() };
    if quiet {
        builder = builder.quiet();
    }
    let pronouncer = builder.build().await?;
    let ipa = pronouncer.pronounce_batch(&words, &language).await?;

    print!("{}", format_results(&words, &ipa, &language, format)?);
    Ok(())
}

/// Each argument or line may hold several words, and each is pronounced on its own.
fn split_words(inputs: &[String]) -> Vec<&str> {
    inputs.iter().flat_map(|s| s.split_whitespace()).collect()
}

fn check_format(format: &str) -> Result<()> {
    match format {
        "text" | "json" | "jsonl" => Ok(()),
        other => Err(anyhow!(
            "Unknown format '{other}'. Use text, json or jsonl."
        )),
    }
}

fn format_results(words: &[&str], ipa: &[String], language: &str, format: &str) -> Result<String> {
    check_format(format)?;
    let item = |(w, i): (&&str, &String)| json!({"word": w, "language": language, "ipa": i});
    let mut out = String::new();
    match format {
        "json" => {
            let items: Vec<_> = words.iter().zip(ipa).map(item).collect();
            let value = if items.len() == 1 {
                items.into_iter().next().unwrap()
            } else {
                serde_json::Value::Array(items)
            };
            out.push_str(&serde_json::to_string_pretty(&value)?);
            out.push('\n');
        }
        "jsonl" => {
            for pair in words.iter().zip(ipa) {
                out.push_str(&serde_json::to_string(&item(pair))?);
                out.push('\n');
            }
        }
        _ => {
            // One word is its pronunciation alone; several each go beside their word.
            for (w, i) in words.iter().zip(ipa) {
                if words.len() > 1 {
                    out.push_str(w);
                    out.push('\t');
                }
                out.push_str(i);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_split_on_whitespace() {
        let inputs = ["tomato".to_string(), "  library  barbecued\t".to_string()];
        assert_eq!(split_words(&inputs), ["tomato", "library", "barbecued"]);
    }

    #[test]
    fn text_of_one_word_is_its_ipa_alone() {
        let out = format_results(&["barbecued"], &["ˈbɑɹbɪkˌjud".into()], "eng-us", "text");
        assert_eq!(out.unwrap(), "ˈbɑɹbɪkˌjud\n");
    }

    #[test]
    fn text_of_several_words_puts_each_beside_its_word() {
        let ipa = ["toʊˈmɑtoʊ".to_string(), "ˈɫaɪbɹɛˌɹi".to_string()];
        let out = format_results(&["tomato", "library"], &ipa, "eng-us", "text").unwrap();
        assert_eq!(out, "tomato\ttoʊˈmɑtoʊ\nlibrary\tˈɫaɪbɹɛˌɹi\n");
    }

    #[test]
    fn json_of_one_word_is_an_object_and_jsonl_a_line_each() {
        let ipa = ["θjouðvɛːɣʏr".to_string()];
        let out = format_results(&["þjóðvegur"], &ipa, "ice", "json").unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            v,
            json!({"word": "þjóðvegur", "language": "ice", "ipa": "θjouðvɛːɣʏr"})
        );

        let ipa = ["a".to_string(), "b".to_string()];
        let out = format_results(&["x", "y"], &ipa, "ice", "jsonl").unwrap();
        let lines: Vec<serde_json::Value> = out
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1]["word"], "y");
    }

    #[test]
    fn an_unknown_format_is_an_error() {
        assert!(format_results(&["a"], &["a".into()], "ice", "csv").is_err());
    }
}
