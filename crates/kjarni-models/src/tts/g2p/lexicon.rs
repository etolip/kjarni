//! misaki's English lexicon: its gold and silver dictionaries, the stress
//! rules and the suffix rules that stretch them, and numbers read aloud.

use std::collections::HashMap;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::numbers;
use super::token::{Token, TokenContext};

pub const PRIMARY: char = 'ˈ';
pub const SECONDARY: char = 'ˌ';
pub const VOWELS: &str = "AIOQWYaiuæɑɒɔəɛɜɪʊʌᵻ";
pub const CONSONANTS: &str = "bdfhjklmnpstvwzðŋɡɹɾʃʒʤʧθ";
const US_TAUS: &str = "AIOWYiuæɑəɛɪɹʊʌ";
const DIPHTHONGS: &str = "AIOQWYʤʧ";

pub fn is_vowel(c: char) -> bool {
    VOWELS.contains(c)
}

/// How heavily a word's phonemes weigh when stress moves between the parts
/// of a compound.
pub fn stress_weight(ps: &str) -> usize {
    ps.chars()
        .map(|c| if DIPHTHONGS.contains(c) { 2 } else { 1 })
        .sum()
}

pub fn lower(s: &str) -> String {
    s.to_lowercase()
}

pub fn upper(s: &str) -> String {
    s.to_uppercase()
}

pub fn is_lower(s: &str) -> bool {
    s == lower(s)
}

pub fn is_upper(s: &str) -> bool {
    s == upper(s)
}

/// Python's `str.capitalize`.
pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first
            .to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

/// Python's `str.isalpha`.
pub fn is_alpha(s: &str) -> bool {
    !s.is_empty() && s.chars().all(char::is_alphabetic)
}

pub fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// The characters dictionary words are spelled with: `'`, `-` and ASCII
/// letters.
fn lexicon_char(c: char) -> bool {
    c == '\'' || c == '-' || c.is_ascii_alphabetic()
}

/// A stress mark moved to just before the vowel it stresses.
fn restress(ps: &str) -> String {
    let chars: Vec<char> = ps.chars().collect();
    let mut keyed: Vec<(f64, char)> = chars
        .iter()
        .enumerate()
        .map(|(i, &c)| (i as f64, c))
        .collect();
    for (i, &c) in chars.iter().enumerate() {
        if (c == PRIMARY || c == SECONDARY)
            && let Some(j) = chars[i..].iter().position(|&v| is_vowel(v))
        {
            keyed[i].0 = (i + j) as f64 - 0.5;
        }
    }
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    keyed.into_iter().map(|(_, c)| c).collect()
}

/// misaki's `apply_stress`: `stress` below -1 removes stress, -1 (or 0 with
/// a primary stress) demotes it to secondary, 0 to 1 adds secondary stress
/// where there is none, 1 and up promotes secondary to primary, and above 1
/// adds primary stress where there is none.
pub fn apply_stress(ps: &str, stress: Option<f32>) -> String {
    let Some(stress) = stress else {
        return ps.to_string();
    };
    let has = |c: char| ps.contains(c);
    let no_stress = !has(PRIMARY) && !has(SECONDARY);
    if stress < -1.0 {
        ps.replace([PRIMARY, SECONDARY], "")
    } else if stress == -1.0 || ((stress == 0.0 || stress == -0.5) && has(PRIMARY)) {
        ps.replace(SECONDARY, "")
            .replace(PRIMARY, &SECONDARY.to_string())
    } else if (stress == 0.0 || stress == 0.5 || stress == 1.0) && no_stress {
        if !ps.chars().any(is_vowel) {
            return ps.to_string();
        }
        restress(&format!("{SECONDARY}{ps}"))
    } else if stress >= 1.0 && !has(PRIMARY) && has(SECONDARY) {
        ps.replace(SECONDARY, &PRIMARY.to_string())
    } else if stress > 1.0 && no_stress {
        if !ps.chars().any(is_vowel) {
            return ps.to_string();
        }
        restress(&format!("{PRIMARY}{ps}"))
    } else {
        ps.to_string()
    }
}

/// A dictionary entry: phonemes, or phonemes by part of speech for a word
/// that sounds different as a noun and a verb, with `DEFAULT` among them.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Plain(String),
    Tagged(HashMap<String, Option<String>>),
}

/// misaki's four dictionaries, as one JSON file of `us_gold`, `us_silver`,
/// `gb_gold` and `gb_silver`.
#[derive(Deserialize)]
pub struct Dictionaries {
    pub us_gold: HashMap<String, Entry>,
    pub us_silver: HashMap<String, Entry>,
    pub gb_gold: HashMap<String, Entry>,
    pub gb_silver: HashMap<String, Entry>,
}

impl Dictionaries {
    pub fn from_json(json: &str) -> Result<Self> {
        serde_json::from_str(json).context("parsing the English dictionaries")
    }
}

pub const CURRENCIES: [(char, &str, &str); 3] = [
    ('$', "dollar", "cent"),
    ('£', "pound", "pence"),
    ('€', "euro", "cent"),
];

fn currency_units(c: char) -> Option<(&'static str, &'static str)> {
    CURRENCIES
        .iter()
        .find(|(s, _, _)| *s == c)
        .map(|(_, a, b)| (*a, *b))
}

const ORDINALS: [&str; 4] = ["st", "nd", "rd", "th"];

fn symbol_word(word: &str) -> Option<&'static str> {
    match word {
        "%" => Some("percent"),
        "&" => Some("and"),
        "+" => Some("plus"),
        "@" => Some("at"),
        _ => None,
    }
}

/// The part of speech a dictionary keys heteronyms by.
pub fn parent_tag(tag: &str) -> &str {
    if tag.starts_with("VB") {
        "VERB"
    } else if tag.starts_with("NN") {
        "NOUN"
    } else if tag.starts_with("ADV") || tag.starts_with("RB") {
        "ADV"
    } else if tag.starts_with("ADJ") || tag.starts_with("JJ") {
        "ADJ"
    } else {
        tag
    }
}

type Found = Option<(String, u8)>;

pub struct Lexicon {
    british: bool,
    golds: HashMap<String, Entry>,
    silvers: HashMap<String, Entry>,
}

/// Each word also under its capitalised or lower-case form, where the
/// dictionary lacks it.
fn grow(d: HashMap<String, Entry>) -> HashMap<String, Entry> {
    let mut grown: HashMap<String, Entry> = HashMap::new();
    for (k, v) in &d {
        if k.chars().count() < 2 {
            continue;
        }
        if is_lower(k) {
            let c = capitalize(k);
            if *k != c {
                grown.insert(c, v.clone());
            }
        } else if *k == capitalize(&lower(k)) {
            grown.insert(lower(k), v.clone());
        }
    }
    grown.extend(d);
    grown
}

impl Lexicon {
    pub fn new(dictionaries: Dictionaries, british: bool) -> Self {
        let (golds, silvers) = if british {
            (dictionaries.gb_gold, dictionaries.gb_silver)
        } else {
            (dictionaries.us_gold, dictionaries.us_silver)
        };
        Self {
            british,
            golds: grow(golds),
            silvers: grow(silvers),
        }
    }

    pub fn british(&self) -> bool {
        self.british
    }

    /// `word` read as `phonemes`, ahead of the dictionaries, under its
    /// capitalised or lower-case form too as the dictionaries have theirs.
    pub fn insert(&mut self, word: &str, phonemes: &str) {
        let entry = Entry::Plain(phonemes.to_string());
        if word.chars().count() > 1 {
            if is_lower(word) {
                self.golds.insert(capitalize(word), entry.clone());
            } else if word == capitalize(&lower(word)) {
                self.golds.insert(lower(word), entry.clone());
            }
        }
        self.golds.insert(word.to_string(), entry);
    }

    pub fn in_gold(&self, word: &str) -> bool {
        self.golds.contains_key(word)
    }

    fn gold(&self, word: &str) -> String {
        match &self.golds[word] {
            Entry::Plain(s) => s.clone(),
            Entry::Tagged(m) => m["DEFAULT"].clone().unwrap_or_default(),
        }
    }

    fn gold_tagged(&self, word: &str, tag: &str) -> String {
        match &self.golds[word] {
            Entry::Tagged(m) => m[tag].clone().unwrap_or_default(),
            Entry::Plain(s) => s.clone(),
        }
    }

    /// A word spelled out letter by letter, as an initialism.
    fn get_nnp(&self, word: &str) -> Found {
        let mut ps = String::new();
        for c in word.chars().filter(|c| c.is_alphabetic()) {
            let letter: String = c.to_uppercase().collect();
            match self.golds.get(&letter) {
                Some(Entry::Plain(p)) => ps.push_str(p),
                _ => return None,
            }
        }
        let ps = apply_stress(&ps, Some(0.0));
        let ps = match ps.rfind(SECONDARY) {
            Some(i) => format!("{}{PRIMARY}{}", &ps[..i], &ps[i + SECONDARY.len_utf8()..]),
            None => ps,
        };
        Some((ps, 3))
    }

    fn special_case(
        &self,
        word: &str,
        tag: &str,
        stress: Option<f32>,
        ctx: &TokenContext,
    ) -> Found {
        if tag == "ADD" && (word == "." || word == "/") {
            return self.lookup(
                if word == "." { "dot" } else { "slash" },
                None,
                Some(-0.5),
                Some(ctx),
            );
        }
        if let Some(w) = symbol_word(word) {
            return self.lookup(w, None, None, Some(ctx));
        }
        let trimmed = word.trim_matches('.');
        if trimmed.contains('.')
            && is_alpha(&word.replace('.', ""))
            && word
                .split('.')
                .map(|p| p.chars().count())
                .max()
                .unwrap_or(0)
                < 3
        {
            return self.get_nnp(word);
        }
        match word {
            "a" | "A" => {
                return Some((if tag == "DT" { "ɐ" } else { "ˈA" }.to_string(), 4));
            }
            "am" | "Am" | "AM" => {
                if tag.starts_with("NN") {
                    return self.get_nnp(word);
                } else if ctx.future_vowel.is_none()
                    || word != "am"
                    || stress.is_some_and(|s| s > 0.0)
                {
                    return Some((self.gold("am"), 4));
                }
                return Some(("ɐm".to_string(), 4));
            }
            "an" | "An" | "AN" => {
                if word == "AN" && tag.starts_with("NN") {
                    return self.get_nnp(word);
                }
                return Some(("ɐn".to_string(), 4));
            }
            "I" if tag == "PRP" => return Some((format!("{SECONDARY}I"), 4)),
            "by" | "By" | "BY" if parent_tag(tag) == "ADV" => {
                return Some(("bˈI".to_string(), 4));
            }
            _ => {}
        }
        if word == "to" || word == "To" || (word == "TO" && (tag == "TO" || tag == "IN")) {
            let ps = match ctx.future_vowel {
                None => self.gold("to"),
                Some(false) => "tə".to_string(),
                Some(true) => "tʊ".to_string(),
            };
            return Some((ps, 4));
        }
        if word == "in" || word == "In" || (word == "IN" && tag != "NNP") {
            let stress = if ctx.future_vowel.is_none() || tag != "IN" {
                "ˈ"
            } else {
                ""
            };
            return Some((format!("{stress}ɪn"), 4));
        }
        if word == "the" || word == "The" || (word == "THE" && tag == "DT") {
            return Some((
                if ctx.future_vowel == Some(true) {
                    "ði"
                } else {
                    "ðə"
                }
                .to_string(),
                4,
            ));
        }
        if tag == "IN" && (lower(word) == "vs" || lower(word) == "vs.") {
            return self.lookup("versus", None, None, Some(ctx));
        }
        if word == "used" || word == "Used" || word == "USED" {
            if (tag == "VBD" || tag == "JJ") && ctx.future_to {
                return Some((self.gold_tagged("used", "VBD"), 4));
            }
            return Some((self.gold_tagged("used", "DEFAULT"), 4));
        }
        None
    }

    fn is_known(&self, word: &str) -> bool {
        if self.golds.contains_key(word)
            || symbol_word(word).is_some()
            || self.silvers.contains_key(word)
        {
            return true;
        }
        if !is_alpha(word) || !word.chars().all(lexicon_char) {
            return false;
        }
        if word.chars().count() == 1 {
            return true;
        }
        if is_upper(word) && self.golds.contains_key(&lower(word)) {
            return true;
        }
        let rest: String = word.chars().skip(1).collect();
        rest == upper(&rest)
    }

    pub fn lookup(
        &self,
        word: &str,
        tag: Option<&str>,
        stress: Option<f32>,
        ctx: Option<&TokenContext>,
    ) -> Found {
        let mut word = word.to_string();
        let mut is_nnp = false;
        if is_upper(&word) && !self.golds.contains_key(&word) {
            word = lower(&word);
            is_nnp = tag == Some("NNP");
        }
        let (mut entry, mut rating) = (self.golds.get(&word), 4);
        if entry.is_none() && !is_nnp {
            entry = self.silvers.get(&word);
            rating = 3;
        }
        let ps: Option<String> = match entry {
            None => None,
            Some(Entry::Plain(s)) => Some(s.clone()),
            Some(Entry::Tagged(m)) => {
                let key = if ctx.is_some_and(|c| c.future_vowel.is_none()) && m.contains_key("None")
                {
                    "None".to_string()
                } else {
                    let tag = tag.unwrap_or("");
                    if m.contains_key(tag) {
                        tag.to_string()
                    } else {
                        parent_tag(tag).to_string()
                    }
                };
                match m.get(&key) {
                    Some(v) => v.clone(),
                    None => m.get("DEFAULT").cloned().flatten(),
                }
            }
        };
        match ps {
            Some(p) if !is_nnp || p.contains(PRIMARY) => Some((apply_stress(&p, stress), rating)),
            // Spelled out, or nothing: misaki drops the entry it found too.
            _ => self.get_nnp(&word),
        }
    }

    fn suffix_s(&self, stem: &str) -> Option<String> {
        let last = stem.chars().last()?;
        Some(if "ptkfθ".contains(last) {
            format!("{stem}s")
        } else if "szʃʒʧʤ".contains(last) {
            format!("{stem}{}z", if self.british { 'ɪ' } else { 'ᵻ' })
        } else {
            format!("{stem}z")
        })
    }

    fn stem_s(
        &self,
        word: &str,
        tag: Option<&str>,
        stress: Option<f32>,
        ctx: Option<&TokenContext>,
    ) -> Found {
        let n = word.chars().count();
        if n < 3 || !word.ends_with('s') {
            return None;
        }
        let cut = |k: usize| -> String { word.chars().take(n - k).collect() };
        let stem = if !word.ends_with("ss") && self.is_known(&cut(1)) {
            cut(1)
        } else if (word.ends_with("'s")
            || (n > 4 && word.ends_with("es") && !word.ends_with("ies")))
            && self.is_known(&cut(2))
        {
            cut(2)
        } else if n > 4 && word.ends_with("ies") && self.is_known(&format!("{}y", cut(3))) {
            format!("{}y", cut(3))
        } else {
            return None;
        };
        let (ps, rating) = self.lookup(&stem, tag, stress, ctx)?;
        Some((self.suffix_s(&ps)?, rating))
    }

    fn suffix_ed(&self, stem: &str) -> Option<String> {
        let chars: Vec<char> = stem.chars().collect();
        let last = *chars.last()?;
        let schwa = if self.british { 'ɪ' } else { 'ᵻ' };
        Some(if "pkfθʃsʧ".contains(last) {
            format!("{stem}t")
        } else if last == 'd' {
            format!("{stem}{schwa}d")
        } else if last != 't' {
            format!("{stem}d")
        } else if self.british || chars.len() < 2 {
            format!("{stem}ɪd")
        } else if US_TAUS.contains(chars[chars.len() - 2]) {
            format!("{}ɾᵻd", chars[..chars.len() - 1].iter().collect::<String>())
        } else {
            format!("{stem}ᵻd")
        })
    }

    fn stem_ed(
        &self,
        word: &str,
        tag: Option<&str>,
        stress: Option<f32>,
        ctx: Option<&TokenContext>,
    ) -> Found {
        let n = word.chars().count();
        if n < 4 || !word.ends_with('d') {
            return None;
        }
        let cut = |k: usize| -> String { word.chars().take(n - k).collect() };
        let stem = if !word.ends_with("dd") && self.is_known(&cut(1)) {
            cut(1)
        } else if n > 4 && word.ends_with("ed") && !word.ends_with("eed") && self.is_known(&cut(2))
        {
            cut(2)
        } else {
            return None;
        };
        let (ps, rating) = self.lookup(&stem, tag, stress, ctx)?;
        Some((self.suffix_ed(&ps)?, rating))
    }

    fn suffix_ing(&self, stem: &str) -> Option<String> {
        let chars: Vec<char> = stem.chars().collect();
        let last = *chars.last()?;
        if self.british {
            if "əː".contains(last) {
                return None;
            }
        } else if chars.len() > 1 && last == 't' && US_TAUS.contains(chars[chars.len() - 2]) {
            return Some(format!(
                "{}ɾɪŋ",
                chars[..chars.len() - 1].iter().collect::<String>()
            ));
        }
        Some(format!("{stem}ɪŋ"))
    }

    fn stem_ing(
        &self,
        word: &str,
        tag: Option<&str>,
        stress: Option<f32>,
        ctx: Option<&TokenContext>,
    ) -> Found {
        let chars: Vec<char> = word.chars().collect();
        let n = chars.len();
        if n < 5 || !word.ends_with("ing") {
            return None;
        }
        let cut = |k: usize| -> String { chars[..n - k].iter().collect() };
        let doubled = n > 5 && {
            let (a, b) = (chars[n - 5], chars[n - 4]);
            (a == b && "bcdgklmnprstvxz".contains(a)) || word.ends_with("cking")
        };
        let stem = if n > 5 && self.is_known(&cut(3)) {
            cut(3)
        } else if self.is_known(&format!("{}e", cut(3))) {
            format!("{}e", cut(3))
        } else if doubled && self.is_known(&cut(4)) {
            cut(4)
        } else {
            return None;
        };
        let (ps, rating) = self.lookup(&stem, tag, stress, ctx)?;
        Some((self.suffix_ing(&ps)?, rating))
    }

    fn get_word(&self, word: &str, tag: &str, stress: Option<f32>, ctx: &TokenContext) -> Found {
        if let Some(found) = self.special_case(word, tag, stress, ctx) {
            return Some(found);
        }
        let mut word = word.to_string();
        let wl = lower(&word);
        let rest: String = word.chars().skip(1).collect();
        if word.chars().count() > 1
            && is_alpha(&word.replace('\'', ""))
            && word != wl
            && (tag != "NNP" || word.chars().count() > 7)
            && !self.golds.contains_key(&word)
            && !self.silvers.contains_key(&word)
            && (word == upper(&word) || rest == lower(&rest))
            && (self.golds.contains_key(&wl)
                || self.silvers.contains_key(&wl)
                || self.stem_s(&wl, Some(tag), stress, Some(ctx)).is_some()
                || self.stem_ed(&wl, Some(tag), stress, Some(ctx)).is_some()
                || self.stem_ing(&wl, Some(tag), stress, Some(ctx)).is_some())
        {
            word = wl;
        }
        let tag = Some(tag);
        if self.is_known(&word) {
            return self.lookup(&word, tag, stress, Some(ctx));
        }
        if let Some(stem) = word.strip_suffix("s'")
            && self.is_known(&format!("{stem}'s"))
        {
            return self.lookup(&format!("{stem}'s"), tag, stress, Some(ctx));
        }
        if let Some(stem) = word.strip_suffix('\'')
            && self.is_known(stem)
        {
            return self.lookup(stem, tag, stress, Some(ctx));
        }
        if let Some(found) = self.stem_s(&word, tag, stress, Some(ctx)) {
            return Some(found);
        }
        if let Some(found) = self.stem_ed(&word, tag, stress, Some(ctx)) {
            return Some(found);
        }
        self.stem_ing(&word, tag, Some(stress.unwrap_or(0.5)), Some(ctx))
    }

    fn is_currency(word: &str) -> bool {
        match word.split_once('.') {
            None => true,
            Some((_, cents)) => !cents.contains('.') && cents.chars().count() < 3,
        }
    }

    fn is_number(word: &str, is_head: bool) -> bool {
        if !word.chars().any(|c| c.is_ascii_digit()) {
            return false;
        }
        let mut w = word;
        for s in ["ing", "'d", "ed", "'s", "st", "nd", "rd", "th", "s"] {
            if let Some(stripped) = w.strip_suffix(s) {
                w = stripped;
                break;
            }
        }
        w.chars().enumerate().all(|(i, c)| {
            c.is_ascii_digit() || c == ',' || c == '.' || (is_head && i == 0 && c == '-')
        })
    }

    /// The words of `num`, or of a numeral's text, each looked up.
    fn extend_num(&self, result: &mut Vec<(String, u8)>, words: &str, first: bool, flags: &str) {
        let splits: Vec<&str> = words
            .split(|c: char| !c.is_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        for (i, w) in splits.iter().enumerate() {
            if *w != "and" || flags.contains('&') {
                if first && i == 0 && splits.len() > 1 && *w == "one" && flags.contains('a') {
                    result.push(("ə".to_string(), 4));
                } else if let Some(found) =
                    self.lookup(w, None, if *w == "point" { Some(-2.0) } else { None }, None)
                {
                    result.push(found);
                }
            } else if flags.contains('n')
                && let Some(last) = result.last_mut()
            {
                last.0.push_str("ən");
            }
        }
    }

    fn get_number(&self, word: &str, currency: Option<char>, is_head: bool, flags: &str) -> Found {
        let start = word
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_lowercase() || *c == '\'')
            .last()
            .map(|(i, _)| i);
        let (mut word, suffix) = match start {
            Some(i) => (&word[..i], Some(&word[i..])),
            None => (word, None),
        };
        let mut result: Vec<(String, u8)> = Vec::new();
        if let Some(rest) = word.strip_prefix('-') {
            result.extend(self.lookup("minus", None, None, None));
            word = rest;
        }
        let digit = |n: &str| numbers::cardinal(n.parse::<i128>().unwrap_or(0));
        let is_ordinal = suffix.is_some_and(|s| ORDINALS.contains(&s));
        if is_digits(word) && is_ordinal {
            self.extend_num(
                &mut result,
                &numbers::ordinal(word.parse().ok()?),
                true,
                flags,
            );
        } else if result.is_empty()
            && word.chars().count() == 4
            && currency.and_then(currency_units).is_none()
            && is_digits(word)
        {
            self.extend_num(&mut result, &numbers::year(word.parse().ok()?), true, flags);
        } else if !is_head && !word.contains('.') {
            let num = word.replace(',', "");
            if num.starts_with('0') || num.chars().count() > 3 {
                for d in num.chars() {
                    self.extend_num(&mut result, &digit(&d.to_string()), false, flags);
                }
            } else if num.chars().count() == 3 && !num.ends_with("00") {
                let d: Vec<char> = num.chars().collect();
                self.extend_num(&mut result, &digit(&d[0].to_string()), true, flags);
                if d[1] == '0' {
                    result.extend(self.lookup("O", None, Some(-2.0), None));
                    self.extend_num(&mut result, &digit(&d[2].to_string()), false, flags);
                } else {
                    self.extend_num(&mut result, &digit(&num[1..]), false, flags);
                }
            } else {
                self.extend_num(&mut result, &digit(&num), true, flags);
            }
        } else if word.matches('.').count() > 1 || !is_head {
            let mut first = true;
            for num in word.replace(',', "").split('.') {
                if num.is_empty() {
                } else if num.starts_with('0')
                    || (num.chars().count() != 2 && num.chars().skip(1).any(|c| c != '0'))
                {
                    for d in num.chars() {
                        self.extend_num(&mut result, &digit(&d.to_string()), false, flags);
                    }
                } else {
                    self.extend_num(&mut result, &digit(num), first, flags);
                }
                first = false;
            }
        } else if let Some((unit, cents)) = currency
            .and_then(currency_units)
            .filter(|_| Self::is_currency(word))
        {
            let plain = word.replace(',', "");
            let mut pairs: Vec<(i128, &str)> = plain
                .split('.')
                .zip([unit, cents])
                .map(|(n, u)| (n.parse().unwrap_or(0), u))
                .collect();
            if pairs.len() > 1 {
                if pairs[1].0 == 0 {
                    pairs.truncate(1);
                } else if pairs[0].0 == 0 {
                    pairs.remove(0);
                }
            }
            for (i, (num, unit)) in pairs.into_iter().enumerate() {
                if i > 0 {
                    result.extend(self.lookup("and", None, None, None));
                }
                self.extend_num(&mut result, &numbers::cardinal(num), i == 0, flags);
                if num.abs() != 1 && unit != "pence" {
                    result.extend(self.stem_s(&format!("{unit}s"), None, None, None));
                } else {
                    result.extend(self.lookup(unit, None, None, None));
                }
            }
        } else {
            let words = if is_digits(word) {
                numbers::cardinal(word.parse().ok()?)
            } else if !word.contains('.') {
                let n: u64 = word.replace(',', "").parse().ok()?;
                if is_ordinal {
                    numbers::ordinal(n)
                } else {
                    numbers::cardinal(n as i128)
                }
            } else {
                let plain = word.replace(',', "");
                if let Some(digits) = plain.strip_prefix('.') {
                    let mut w = vec!["point".to_string()];
                    w.extend(digits.chars().map(|d| digit(&d.to_string())));
                    w.join(" ")
                } else {
                    numbers::decimal(&plain)?
                }
            };
            self.extend_num(&mut result, &words, true, flags);
        }
        if result.is_empty() {
            return None;
        }
        let rating = result.iter().map(|(_, r)| *r).min()?;
        let ps = result
            .into_iter()
            .map(|(p, _)| p)
            .collect::<Vec<_>>()
            .join(" ");
        let ps = match suffix {
            Some("s" | "'s") => self.suffix_s(&ps)?,
            Some("ed" | "'d") => self.suffix_ed(&ps)?,
            Some("ing") => self.suffix_ing(&ps)?,
            _ => ps,
        };
        Some((ps, rating))
    }

    fn append_currency(&self, ps: String, currency: Option<char>) -> String {
        let Some((unit, _)) = currency.and_then(currency_units) else {
            return ps;
        };
        match self.stem_s(&format!("{unit}s"), None, None, None) {
            Some((c, _)) => format!("{ps} {c}"),
            None => ps,
        }
    }

    /// A token's phonemes and how sure the lexicon is of them, or `None`.
    pub fn phonemes(&self, tk: &Token, ctx: &TokenContext) -> Found {
        let word = tk
            .alias
            .as_deref()
            .unwrap_or(&tk.text)
            .replace(['‘', '’'], "'");
        let stress = if word == lower(&word) {
            None
        } else if word == upper(&word) {
            Some(2.0)
        } else {
            Some(0.5)
        };
        if let Some((ps, rating)) = self.get_word(&word, &tk.tag, stress, ctx) {
            return Some((
                apply_stress(&self.append_currency(ps, tk.currency), tk.stress),
                rating,
            ));
        }
        if Self::is_number(&word, tk.is_head) {
            let (ps, rating) = self.get_number(&word, tk.currency, tk.is_head, &tk.num_flags)?;
            return Some((apply_stress(&ps, tk.stress), rating));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stress_moves_to_the_vowel() {
        assert_eq!(apply_stress("hi", Some(0.5)), "hˌi");
        assert_eq!(apply_stress("həlˈO", Some(-1.0)), "həlˌO");
        assert_eq!(apply_stress("pˈYnt", Some(-2.0)), "pYnt");
        assert_eq!(apply_stress("nasa", Some(2.0)), "nˈasa");
        assert_eq!(apply_stress("ˌAˌɛm", Some(1.0)), "ˈAˈɛm");
        assert_eq!(apply_stress("st", Some(2.0)), "st");
    }

    #[test]
    fn python_string_tests() {
        assert_eq!(capitalize("hELLO"), "Hello");
        assert!(is_alpha("Reykjavík") && !is_alpha("U.S.") && !is_alpha(""));
        assert!(is_upper("NASA") && is_upper("123") && !is_upper("Nasa"));
    }
}
