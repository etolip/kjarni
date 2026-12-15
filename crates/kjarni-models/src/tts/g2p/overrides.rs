//! Pronunciations given with the text, in misaki's markup, and a user's own
//! dictionary of words.
//!
//! `[Kokoro](/kˈOkəɹO/)` reads a word as the phonemes between the slashes,
//! `[read](+2)` or `[really](-0.5)` raises or lowers its stress, and
//! `[1984](#a#)` passes number flags. A link that is none of these, such as
//! `[a link](https://example.com)`, is read as its text.

use std::ops::Range;

use anyhow::Result;

/// A pronunciation that cannot be used: a symbol Kokoro has no sound for, or
/// a dictionary entry that is not a word and how to read it.
#[derive(Debug, Clone, PartialEq)]
pub struct BadPronunciation(pub String);

impl std::fmt::Display for BadPronunciation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BadPronunciation {}

macro_rules! bad {
    ($($arg:tt)*) => {
        return Err(BadPronunciation(format!($($arg)*)).into())
    };
}

/// What a link in the markup asks of the words it covers.
#[derive(Debug, Clone, PartialEq)]
pub enum Feature {
    Stress(f32),
    Phonemes(String),
    NumFlags(String),
}

/// Text with the markup taken out: each link's text with what it asks.
#[derive(Debug, Clone, PartialEq)]
pub struct Marked {
    /// Plain text before each link, then the link's text, in order; `rest`
    /// follows the last link.
    pub parts: Vec<(String, String, Feature)>,
    pub rest: String,
}

/// misaki's reading of a link's target: a whole number or ±0.5 as stress,
/// `/…/` as phonemes, `#…#` as number flags.
fn feature(f: &str) -> Option<Feature> {
    let digits = f.strip_prefix(['-', '+']).unwrap_or(f);
    if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        return f
            .trim_start_matches('+')
            .parse::<i64>()
            .ok()
            .map(|n| Feature::Stress(n as f32));
    }
    match f {
        "0.5" | "+0.5" => return Some(Feature::Stress(0.5)),
        "-0.5" => return Some(Feature::Stress(-0.5)),
        _ => {}
    }
    if f.chars().count() > 1 && f.starts_with('/') && f.ends_with('/') {
        let ps = f[1..].trim_end_matches('/').trim_start_matches('/');
        return Some(Feature::Phonemes(ps.to_string()));
    }
    if f.chars().count() > 1 && f.starts_with('#') && f.ends_with('#') {
        let flags = f[1..].trim_end_matches('#').trim_start_matches('#');
        return Some(Feature::NumFlags(flags.to_string()));
    }
    None
}

/// The first `[text](target)` at or after `from`, as misaki's
/// `\[([^\]]+)\]\(([^\)]*)\)` finds it: the link's byte range, its text and
/// its target.
fn next_link(s: &str, from: usize) -> Option<(Range<usize>, &str, &str)> {
    let mut i = from;
    while let Some(off) = s[i..].find('[') {
        let open = i + off;
        let inner = open + 1;
        if let Some(close) = s[inner..].find(']').map(|c| inner + c)
            && close > inner
            && s[close + 1..].starts_with('(')
            && let Some(end) = s[close + 2..].find(')').map(|e| close + 2 + e)
        {
            return Some((open..end + 1, &s[inner..close], &s[close + 2..end]));
        }
        i = inner;
    }
    None
}

/// `text` without its markup, or `None` when it has no links. A link that
/// asks for nothing is left as its text.
pub fn parse(text: &str) -> Option<Marked> {
    let text = text.trim_start();
    let mut parts = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    let mut any = false;
    while let Some((range, inner, target)) = next_link(text, at) {
        any = true;
        plain.push_str(&text[at..range.start]);
        match feature(target) {
            Some(f) => parts.push((std::mem::take(&mut plain), inner.to_string(), f)),
            None => plain.push_str(inner),
        }
        at = range.end;
    }
    if !any {
        return None;
    }
    plain.push_str(&text[at..]);
    Some(Marked { parts, rest: plain })
}

/// Every symbol Kokoro-82M has a sound for, its config's `vocab`.
pub const KOKORO_VOCAB: &str = " !\"(),.:;?AIOQSTWYabcdefhijklmnopqrstuvwxyzæçðøŋœɐɑɒɔɕɖəɚɛɜɟɡɣɤɥɨɪɯɰɲɳɴɸɹɻɽɾʁʂʃʈʊʋʌʎʒʔʝʣʤʥʦʧʨʰʲˈˌː̃βθχᵊᵝᵻ—“”…→↓↗↘ꭧ";

/// An error naming the first character of `phonemes` Kokoro has no sound
/// for.
pub fn check_phonemes(word: &str, phonemes: &str) -> Result<()> {
    if let Some(c) = phonemes.chars().find(|&c| !KOKORO_VOCAB.contains(c)) {
        bad!(
            "the phonemes for \"{word}\" use '{c}', which Kokoro has no sound for; \
             it reads misaki's phonemes, such as /kˈOkəɹO/"
        );
    }
    Ok(())
}

/// How a user's dictionary says to read a word: as phonemes, or as another
/// spelling.
#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    Phonemes(String),
    Spelling(String),
}

impl Reading {
    /// `/phonemes/` as phonemes, anything else as a spelling.
    pub fn parse(value: &str) -> Reading {
        let v = value.trim();
        match v.strip_prefix('/').and_then(|p| p.strip_suffix('/')) {
            Some(ps) if v.len() > 1 => Reading::Phonemes(ps.to_string()),
            _ => Reading::Spelling(v.to_string()),
        }
    }
}

/// A dictionary file: one word per line, then its reading, `/phonemes/` or
/// another spelling. A line starting with `#` and an empty line are skipped.
///
/// ```text
/// # names
/// Kjarni   /kjˈɑɹni/
/// Nguyen   win
/// ```
pub fn parse_dictionary(text: &str) -> Result<Vec<(String, Reading)>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((word, value)) = line.split_once(char::is_whitespace) else {
            bad!(
                "line {}: \"{line}\" needs a word and how to read it, such as \"Kjarni /kjˈɑɹni/\"",
                n + 1
            );
        };
        let value = value.trim();
        if value.is_empty() {
            bad!("line {}: \"{word}\" has no reading", n + 1);
        }
        out.push((word.to_string(), Reading::parse(value)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_read_as_misaki_reads_them() {
        let m =
            parse("  [Kokoro](/kˈOkəɹO/) is [really](-0.5) [1984](#a#), [a link](https://x.y).")
                .unwrap();
        assert_eq!(
            m.parts,
            vec![
                (
                    "".into(),
                    "Kokoro".into(),
                    Feature::Phonemes("kˈOkəɹO".into())
                ),
                (" is ".into(), "really".into(), Feature::Stress(-0.5)),
                (" ".into(), "1984".into(), Feature::NumFlags("a".into())),
            ]
        );
        assert_eq!(m.rest, ", a link.");
        assert_eq!(feature("+2"), Some(Feature::Stress(2.0)));
        assert_eq!(feature("-1"), Some(Feature::Stress(-1.0)));
        assert_eq!(feature("0"), Some(Feature::Stress(0.0)));
        assert_eq!(feature("//"), Some(Feature::Phonemes(String::new())));
        assert_eq!(feature("1.5"), None);
        assert_eq!(feature(""), None);
        assert_eq!(parse("no links [here] or (here)"), None);
        let only = parse("[only](https://x.y) a link").unwrap();
        assert!(only.parts.is_empty());
        assert_eq!(only.rest, "only a link");
        // misaki's pattern allows `[` inside a link's text.
        assert_eq!(parse("[[a](+1)").unwrap().parts[0].1, "[a");
    }

    #[test]
    fn a_dictionary_file_is_words_and_readings() {
        let d = parse_dictionary("# names\n\nKjarni   /kjˈɑɹni/\nNguyen\twin\n").unwrap();
        assert_eq!(
            d,
            vec![
                ("Kjarni".into(), Reading::Phonemes("kjˈɑɹni".into())),
                ("Nguyen".into(), Reading::Spelling("win".into())),
            ]
        );
        let err = parse_dictionary("ok /ˈOkA/\nlonely\n")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("line 2:"), "{err}");
    }
}
