//! English text to the phonemes Kokoro reads: misaki's G2P, which Kokoro
//! was trained with, in Rust.
//!
//! Text is split into tokens and tagged (by a few rules, where misaki uses
//! spaCy's tagger); each word is looked up in misaki's gold dictionary, then
//! its silver one, with misaki's rules for capitals, stress, possessives and
//! the `-s`, `-ed` and `-ing` suffixes; numbers, currency and symbols are
//! read aloud. A word no dictionary has goes to a [`Fallback`], where misaki
//! asks espeak-ng; [`byt5::Byt5Fallback`] asks byt5-g2p.

pub mod byt5;
pub mod lexicon;
pub mod normalize;
pub mod numbers;
pub mod overrides;
pub mod token;

#[cfg(test)]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
use anyhow::Context;
use anyhow::Result;

use lexicon::{CONSONANTS, Dictionaries, Lexicon, PRIMARY, apply_stress, is_vowel, stress_weight};
use overrides::{Feature, Reading};
use token::{Token, TokenContext, subtokenize, tokenize_at};

const PUNCTS: &str = ";:,.!?—…\"“”";
const NON_QUOTE_PUNCTS: &str = ";:,.!?—…";
/// Pieces of a word that are not read: apostrophes, hyphens, stops, slashes.
const SUBTOKEN_JUNKS: &str = "',-._‘’/";
/// What misaki puts for a piece without phonemes when it joins pieces.
const UNK: &str = "❓";
const PUNCT_TAGS: [&str; 11] = [
    ".", ",", "-LRB-", "-RRB-", "``", "\"\"", "''", ":", "$", "#", "NFP",
];

/// Phonemes for a word the dictionaries lack.
pub trait Fallback: Send + Sync {
    /// Kokoro's phonemes for `word`, or `None`.
    fn phonemes(&self, word: &str) -> Result<Option<String>>;
}

/// A word: one token, or pieces with no space between them, looked up
/// together where the dictionary has them together.
enum Word {
    One(Token),
    Pieces(Vec<Token>),
}

fn all_junk(text: &str) -> bool {
    text.chars().all(|c| SUBTOKEN_JUNKS.contains(c))
}

/// Tokens joined back into one, as misaki's `merge_tokens`; with `unk`, the
/// phonemes too, a token without them read as `unk`.
fn merge(tokens: &[Token], unk: Option<&str>) -> Token {
    let last = tokens.last().expect("tokens to merge");
    let text: String = tokens[..tokens.len() - 1]
        .iter()
        .map(|t| format!("{}{}", t.text, t.whitespace))
        .chain(std::iter::once(last.text.clone()))
        .collect();
    let weight = |t: &Token| -> usize {
        t.text
            .chars()
            .map(|c| {
                if c.to_lowercase().eq(std::iter::once(c)) {
                    1
                } else {
                    2
                }
            })
            .sum()
    };
    let mut tagged = &tokens[0];
    for t in &tokens[1..] {
        if weight(t) > weight(tagged) {
            tagged = t;
        }
    }
    let phonemes = unk.map(|unk| {
        let mut ps = String::new();
        for t in tokens {
            if t.prespace
                && !ps.is_empty()
                && !ps.ends_with(char::is_whitespace)
                && t.phonemes.as_deref().is_some_and(|p| !p.is_empty())
            {
                ps.push(' ');
            }
            ps.push_str(t.phonemes.as_deref().unwrap_or(unk));
        }
        ps
    });
    let stresses: Vec<f32> = tokens.iter().filter_map(|t| t.stress).collect();
    let stress = match stresses.as_slice() {
        [first, rest @ ..] if rest.iter().all(|s| s == first) => Some(*first),
        _ => None,
    };
    let mut flags: Vec<char> = tokens.iter().flat_map(|t| t.num_flags.chars()).collect();
    flags.sort();
    flags.dedup();
    Token {
        text,
        tag: tagged.tag.clone(),
        whitespace: last.whitespace.clone(),
        phonemes,
        is_head: tokens[0].is_head,
        alias: None,
        stress,
        currency: tokens.iter().filter_map(|t| t.currency).max(),
        num_flags: flags.into_iter().collect(),
        prespace: tokens[0].prespace,
        rating: None,
    }
}

/// Each token that is not the head of a word joined to the one before it,
/// as misaki's `fold_left`.
fn fold_left(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    for tk in tokens {
        match out.pop() {
            Some(prev) if !tk.is_head => out.push(merge(&[prev, tk], Some(UNK))),
            Some(prev) => {
                out.push(prev);
                out.push(tk);
            }
            None => out.push(tk),
        }
    }
    out
}

/// misaki's `retokenize`: each token split into pieces; currency symbols
/// read with the number after them; punctuation given its symbol; pieces
/// with nothing between them grouped as one word.
fn retokenize(tokens: Vec<Token>) -> Vec<Word> {
    let tags: Vec<String> = tokens.iter().map(|t| t.tag.clone()).collect();
    let count = tokens.len();
    let mut words: Vec<Word> = Vec::new();
    let mut currency: Option<char> = None;
    for (i, token) in tokens.into_iter().enumerate() {
        let mut pieces: Vec<Token> = if token.alias.is_none() && token.phonemes.is_none() {
            subtokenize(&token.text)
                .into_iter()
                .map(|t| Token {
                    text: t,
                    tag: token.tag.clone(),
                    whitespace: String::new(),
                    is_head: true,
                    num_flags: token.num_flags.clone(),
                    stress: token.stress,
                    ..Default::default()
                })
                .collect()
        } else {
            vec![token.clone()]
        };
        let Some(last) = pieces.last_mut() else {
            continue;
        };
        last.whitespace = token.whitespace.clone();
        let n = pieces.len();
        for j in 0..n {
            let (before, rest) = pieces.split_at_mut(j);
            let (tk, after) = rest.split_first_mut().expect("piece");
            if tk.alias.is_some() || tk.phonemes.is_some() {
            } else if tk.tag == "$"
                && let Some(c) = lexicon::CURRENCIES
                    .iter()
                    .map(|(c, _, _)| *c)
                    .find(|c| tk.text == c.to_string())
            {
                currency = Some(c);
                tk.phonemes = Some(String::new());
                tk.rating = Some(4);
            } else if tk.tag == ":" && (tk.text == "-" || tk.text == "–") {
                tk.phonemes = Some("—".to_string());
                tk.rating = Some(3);
            } else if PUNCT_TAGS.contains(&tk.tag.as_str())
                && !tk
                    .text
                    .chars()
                    .all(|c| c.to_ascii_lowercase().is_ascii_lowercase())
            {
                tk.phonemes = Some(match tk.tag.as_str() {
                    "-LRB-" => "(".to_string(),
                    "-RRB-" => ")".to_string(),
                    "``" => "“".to_string(),
                    "\"\"" | "''" => "”".to_string(),
                    _ => tk.text.chars().filter(|c| PUNCTS.contains(*c)).collect(),
                });
                tk.rating = Some(4);
            } else if currency.is_some() {
                if tk.tag != "CD" {
                    currency = None;
                } else if j + 1 == n && (i + 1 == count || tags[i + 1] != "CD") {
                    tk.currency = currency;
                }
            } else if j > 0
                && j + 1 < n
                && tk.text == "2"
                && before[j - 1]
                    .text
                    .chars()
                    .last()
                    .is_some_and(char::is_alphabetic)
                && after[0]
                    .text
                    .chars()
                    .next()
                    .is_some_and(char::is_alphabetic)
            {
                tk.alias = Some("to".to_string());
            }
        }
        for mut tk in pieces {
            if tk.alias.is_some() || tk.phonemes.is_some() {
                words.push(Word::One(tk));
            } else if let Some(Word::Pieces(group)) = words.last_mut()
                && group.last().is_some_and(|t| t.whitespace.is_empty())
            {
                tk.is_head = false;
                group.push(tk);
            } else if tk.whitespace.is_empty() {
                words.push(Word::Pieces(vec![tk]));
            } else {
                words.push(Word::One(tk));
            }
        }
    }
    words
        .into_iter()
        .map(|w| match w {
            Word::Pieces(mut g) if g.len() == 1 => Word::One(g.remove(0)),
            w => w,
        })
        .collect()
}

fn token_context(ctx: TokenContext, ps: Option<&str>, token: &Token) -> TokenContext {
    let mut vowel = ctx.future_vowel;
    if let Some(ps) = ps.filter(|p| !p.is_empty())
        && let Some(c) = ps
            .chars()
            .find(|&c| is_vowel(c) || CONSONANTS.contains(c) || NON_QUOTE_PUNCTS.contains(c))
    {
        vowel = if NON_QUOTE_PUNCTS.contains(c) {
            None
        } else {
            Some(is_vowel(c))
        };
    }
    let future_to = token.text == "to"
        || token.text == "To"
        || (token.text == "TO" && (token.tag == "TO" || token.tag == "IN"));
    TokenContext {
        future_vowel: vowel,
        future_to,
    }
}

/// Pieces looked up apart: punctuation at the end read as itself, junk as
/// nothing, and, for a compound, one stress where several pieces had it.
fn resolve(tokens: &mut [Token]) {
    let last = tokens.len() - 1;
    let text: String = tokens[..last]
        .iter()
        .map(|t| format!("{}{}", t.text, t.whitespace))
        .chain(std::iter::once(tokens[last].text.clone()))
        .collect();
    let classes: std::collections::BTreeSet<u8> = text
        .chars()
        .filter(|c| !SUBTOKEN_JUNKS.contains(*c))
        .map(|c| {
            if c.is_alphabetic() {
                0
            } else if c.is_ascii_digit() {
                1
            } else {
                2
            }
        })
        .collect();
    let prespace = text.contains(' ') || text.contains('/') || classes.len() > 1;
    for (i, tk) in tokens.iter_mut().enumerate() {
        if tk.phonemes.is_none() {
            if i == last
                && tk.text.chars().count() == 1
                && NON_QUOTE_PUNCTS.contains(tk.text.as_str())
            {
                tk.phonemes = Some(tk.text.clone());
            } else if all_junk(&tk.text) {
                tk.phonemes = Some(String::new());
            }
        } else if i > 0 {
            tk.prespace = prespace;
        }
    }
    if prespace {
        return;
    }
    let mut indices: Vec<(bool, usize, usize)> = tokens
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let p = t.phonemes.as_deref().filter(|p| !p.is_empty())?;
            Some((p.contains(PRIMARY), stress_weight(p), i))
        })
        .collect();
    let demote = |t: &mut Token| {
        t.phonemes = t.phonemes.as_deref().map(|p| apply_stress(p, Some(-0.5)));
    };
    if indices.len() == 2 && tokens[indices[0].2].text.chars().count() == 1 {
        let i = indices[1].2;
        demote(&mut tokens[i]);
        return;
    }
    let stressed = indices.iter().filter(|(b, _, _)| *b).count();
    if indices.len() < 2 || stressed <= indices.len().div_ceil(2) {
        return;
    }
    indices.sort();
    let half = indices.len() / 2;
    for &(_, _, i) in &indices[..half] {
        demote(&mut tokens[i]);
    }
}

/// English text to Kokoro's phonemes.
pub struct EnglishG2p {
    lexicon: Lexicon,
    fallback: Option<Box<dyn Fallback>>,
}

impl EnglishG2p {
    /// American English, or British with `british`.
    pub fn new(
        dictionaries: Dictionaries,
        british: bool,
        fallback: Option<Box<dyn Fallback>>,
    ) -> Self {
        Self {
            lexicon: Lexicon::new(dictionaries, british),
            fallback,
        }
    }

    /// From misaki's four dictionaries as one JSON string, as the browser has
    /// them.
    pub fn from_json(
        json: &str,
        british: bool,
        fallback: Option<Box<dyn Fallback>>,
    ) -> Result<Self> {
        Ok(Self::new(Dictionaries::from_json(json)?, british, fallback))
    }

    /// From the JSON file of misaki's four dictionaries.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_file(
        path: &Path,
        british: bool,
        fallback: Option<Box<dyn Fallback>>,
    ) -> Result<Self> {
        let json =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Ok(Self::new(
            Dictionaries::from_json(&json)?,
            british,
            fallback,
        ))
    }

    pub fn british(&self) -> bool {
        self.lexicon.british()
    }

    /// Words read as given, ahead of misaki's dictionaries: as phonemes, or
    /// as another spelling is read. Each is found as the dictionaries' words
    /// are, capitalised or not and with endings such as `'s` and `-ing`.
    pub fn add_words(&mut self, words: &[(String, Reading)]) -> Result<()> {
        for (word, reading) in words {
            if word.is_empty() || word.contains(char::is_whitespace) {
                return Err(overrides::BadPronunciation(format!(
                    "\"{word}\" is not one word; a dictionary entry is a single word"
                ))
                .into());
            }
            let ps = match reading {
                Reading::Phonemes(ps) => ps.clone(),
                Reading::Spelling(spelling) => {
                    let ps = self.phonemize_with(spelling, None)?;
                    let ps = ps.trim_end_matches(|c: char| ".!?,;: ".contains(c)).trim();
                    if ps.is_empty() {
                        return Err(overrides::BadPronunciation(format!(
                            "\"{spelling}\", given for \"{word}\", has no words to read"
                        ))
                        .into());
                    }
                    ps.to_string()
                }
            };
            overrides::check_phonemes(word, &ps)?;
            self.lexicon.insert(word, &ps);
        }
        Ok(())
    }

    /// Kokoro's phonemes for `text`. A word neither the dictionaries nor the
    /// fallback can read is left out.
    pub fn phonemize(&self, text: &str) -> Result<String> {
        self.phonemize_with(text, self.fallback.as_deref())
    }

    /// The tokens of text with markup, each link's words given what it
    /// asks, as misaki's `tokenize` aligns its features to spaCy's tokens.
    fn marked_tokens(&self, marked: &overrides::Marked) -> Result<Vec<Token>> {
        let lexicon = &self.lexicon;
        let known = |w: &str| lexicon.in_gold(w);
        let normalized = |plain: &str| -> String {
            let n = normalize::normalize(plain, lexicon.british(), &known);
            let mut out = String::new();
            if plain.starts_with(char::is_whitespace) {
                out.push(' ');
            }
            out.push_str(&n);
            if plain.ends_with(char::is_whitespace) && !n.is_empty() {
                out.push(' ');
            }
            out
        };
        let mut text = String::new();
        let mut links: Vec<(std::ops::Range<usize>, &Feature)> = Vec::new();
        for (plain, inner, feature) in &marked.parts {
            text.push_str(&normalized(plain));
            if let Feature::Phonemes(ps) = feature {
                overrides::check_phonemes(inner, ps)?;
            }
            links.push((text.len()..text.len() + inner.len(), feature));
            text.push_str(inner);
        }
        text.push_str(&normalized(&marked.rest));
        let breaks: Vec<usize> = links.iter().flat_map(|(r, _)| [r.start, r.end]).collect();
        let (mut tokens, spans) = tokenize_at(&text, &known, &breaks);
        for (range, feature) in &links {
            let covered = spans
                .iter()
                .enumerate()
                .filter(|(_, s)| s.start < range.end && range.start < s.end)
                .map(|(i, _)| i);
            for (n, i) in covered.enumerate() {
                let tk = &mut tokens[i];
                match feature {
                    Feature::Stress(s) => tk.stress = Some(*s),
                    Feature::Phonemes(ps) => {
                        tk.is_head = n == 0;
                        tk.phonemes = Some(if n == 0 { ps.clone() } else { String::new() });
                        tk.rating = Some(5);
                    }
                    Feature::NumFlags(f) => tk.num_flags = f.clone(),
                }
            }
        }
        Ok(fold_left(tokens))
    }

    /// [`Self::phonemize`] with `fallback` for the words the dictionaries
    /// lack, in place of the one given at construction. With one, a word
    /// the dictionaries have only in pieces goes to it whole, as the native
    /// G2P sends it to byt5-g2p; without, its pieces are read. A page can
    /// pass a fallback that only notes the words it is asked for, to learn
    /// whether a model for them is worth downloading.
    pub fn phonemize_with(&self, text: &str, fallback: Option<&dyn Fallback>) -> Result<String> {
        let fall_back = |word: &str| match fallback {
            Some(f) => f.phonemes(word),
            None => Ok(None),
        };
        let has_fallback = fallback.is_some();
        let lexicon = &self.lexicon;
        let known = |w: &str| lexicon.in_gold(w);
        let marked = overrides::parse(text);
        let tokens = match marked {
            Some(m) if !m.parts.is_empty() => self.marked_tokens(&m)?,
            _ => {
                let plain = marked.as_ref().map_or(text, |m| m.rest.as_str());
                let text = normalize::normalize(plain, lexicon.british(), &known);
                tokenize_at(&text, &known, &[]).0
            }
        };
        let mut words = retokenize(tokens);
        let mut ctx = TokenContext::default();
        for word in words.iter_mut().rev() {
            match word {
                Word::One(w) => {
                    if w.phonemes.is_none()
                        && let Some((ps, rating)) = lexicon.phonemes(w, &ctx)
                    {
                        w.phonemes = Some(ps);
                        w.rating = Some(rating);
                    }
                    if w.phonemes.is_none() {
                        w.phonemes = fall_back(&w.text)?;
                    }
                    ctx = token_context(ctx, w.phonemes.as_deref(), w);
                }
                Word::Pieces(w) => {
                    let (mut left, mut right) = (0, w.len());
                    let mut fallback = false;
                    while left < right {
                        let found = if w[left..right]
                            .iter()
                            .any(|t| t.alias.is_some() || t.phonemes.is_some())
                        {
                            None
                        } else {
                            let tk = merge(&w[left..right], None);
                            lexicon.phonemes(&tk, &ctx).map(|f| (f, tk))
                        };
                        if let Some(((ps, rating), tk)) = found {
                            ctx = token_context(ctx, Some(&ps), &tk);
                            w[left].phonemes = Some(ps);
                            w[left].rating = Some(rating);
                            for x in &mut w[left + 1..right] {
                                x.phonemes = Some(String::new());
                            }
                            right = left;
                            left = 0;
                        } else if left + 1 < right {
                            left += 1;
                        } else {
                            right -= 1;
                            let tk = &mut w[right];
                            if tk.phonemes.is_none() {
                                if all_junk(&tk.text) {
                                    tk.phonemes = Some(String::new());
                                } else if has_fallback {
                                    fallback = true;
                                    break;
                                }
                            }
                            left = 0;
                        }
                    }
                    if fallback {
                        let text = merge(w, None).text;
                        w[0].phonemes = fall_back(&text)?;
                        for x in &mut w[1..] {
                            x.phonemes = Some(String::new());
                        }
                    } else {
                        resolve(w);
                    }
                }
            }
        }
        let mut out = String::new();
        for word in words {
            let tk = match word {
                Word::One(t) => t,
                Word::Pieces(g) => merge(&g, Some("")),
            };
            let ps = tk
                .phonemes
                .unwrap_or_default()
                .replace('ɾ', "T")
                .replace('ʔ', "t");
            out.push_str(&ps);
            out.push_str(&tk.whitespace);
        }
        Ok(out)
    }
}

/// Where Kokoro's English dictionaries are beside its weights: the file
/// `lexicon_name` in config.json names, or `lexicon_en.json`.
#[cfg(not(target_arch = "wasm32"))]
pub fn lexicon_file(model_dir: &Path) -> Result<std::path::PathBuf> {
    // A folder with `kokoro-82m.kjq` keeps its config inside that file.
    if !model_dir.join("config.json").exists() {
        return Ok(model_dir.join(DEFAULT_LEXICON));
    }
    let config: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(model_dir.join("config.json"))
            .with_context(|| format!("reading {}/config.json", model_dir.display()))?,
    )?;
    let name = config
        .get("lexicon_name")
        .and_then(|v| v.as_str())
        .unwrap_or(DEFAULT_LEXICON);
    Ok(model_dir.join(name))
}

pub const DEFAULT_LEXICON: &str = "lexicon_en.json";
