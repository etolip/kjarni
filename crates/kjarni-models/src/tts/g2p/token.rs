//! Text to tokens with parts of speech, standing in for the spaCy model
//! misaki reads them from, and misaki's split of a token into the pieces
//! its dictionaries know.

use super::lexicon::{is_alpha, is_upper, lower};

/// A token, with what misaki records about it.
#[derive(Debug, Clone, Default)]
pub struct Token {
    pub text: String,
    /// A Penn Treebank tag.
    pub tag: String,
    /// What follows the token: empty or a space.
    pub whitespace: String,
    pub phonemes: Option<String>,
    /// The first piece of a word, rather than a piece after it.
    pub is_head: bool,
    /// Text to look up in place of `text`.
    pub alias: Option<String>,
    pub stress: Option<f32>,
    pub currency: Option<char>,
    pub num_flags: String,
    /// A space before the phonemes when pieces are merged back.
    pub prespace: bool,
    pub rating: Option<u8>,
}

impl Token {
    pub fn new(text: &str, tag: &str, whitespace: &str) -> Self {
        Self {
            text: text.to_string(),
            tag: tag.to_string(),
            whitespace: whitespace.to_string(),
            is_head: true,
            ..Default::default()
        }
    }
}

/// What the tokens after this one say about it, read right to left: whether
/// the next sound is a vowel (`None` before punctuation), and whether the
/// next word is "to".
#[derive(Debug, Clone, Copy, Default)]
pub struct TokenContext {
    pub future_vowel: Option<bool>,
    pub future_to: bool,
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '‘' | '’')
}

/// misaki's split of a token into pieces, the regular expression
/// `^['‘’]+|\p{Lu}(?=\p{Lu}\p{Ll})|(?:^-)?(?:\d?[,.]?\d)+|[-_]+|['‘’]{2,}|
/// \p{L}*?(?:['‘’]\p{L})*?\p{Ll}(?=\p{Lu})|\p{L}+(?:['‘’]\p{L})*|
/// [^-_\p{L}'‘’\d]|['‘’]+$` run with `findall`.
pub fn subtokenize(word: &str) -> Vec<String> {
    let c: Vec<char> = word.chars().collect();
    let n = c.len();
    let letter = |i: usize| i < n && c[i].is_alphabetic();
    let up = |i: usize| i < n && c[i].is_uppercase();
    let low = |i: usize| i < n && c[i].is_lowercase();
    let digit = |i: usize| i < n && c[i].is_ascii_digit();
    let apos = |i: usize| i < n && is_apostrophe(c[i]);
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let end = 'matched: {
            // ^['‘’]+
            if i == 0 && apos(0) {
                let mut j = 0;
                while apos(j) {
                    j += 1;
                }
                break 'matched Some(j);
            }
            // \p{Lu}(?=\p{Lu}\p{Ll})
            if up(i) && up(i + 1) && low(i + 2) {
                break 'matched Some(i + 1);
            }
            // (?:^-)?(?:\d?[,.]?\d)+
            {
                let mut j = i;
                if i == 0 && c[0] == '-' {
                    j += 1;
                }
                let mut matched = false;
                loop {
                    let sep = |k: usize| k < n && (c[k] == ',' || c[k] == '.');
                    let step = if digit(j) && sep(j + 1) && digit(j + 2) {
                        3
                    } else if (digit(j) || sep(j)) && digit(j + 1) {
                        2
                    } else if digit(j) {
                        1
                    } else {
                        0
                    };
                    if step == 0 {
                        break;
                    }
                    j += step;
                    matched = true;
                }
                if matched {
                    break 'matched Some(j);
                }
            }
            // [-_]+
            if c[i] == '-' || c[i] == '_' {
                let mut j = i;
                while j < n && (c[j] == '-' || c[j] == '_') {
                    j += 1;
                }
                break 'matched Some(j);
            }
            // ['‘’]{2,}
            if apos(i) && apos(i + 1) {
                let mut j = i;
                while apos(j) {
                    j += 1;
                }
                break 'matched Some(j);
            }
            // \p{L}*?(?:['‘’]\p{L})*?\p{Ll}(?=\p{Lu}): the shortest run of
            // letters, then apostrophe-letter pairs, ending in a lower-case
            // letter before an upper-case one.
            {
                let mut k = i;
                let mut pairs = false;
                loop {
                    if low(k) && up(k + 1) {
                        break 'matched Some(k + 1);
                    }
                    if !pairs && letter(k) {
                        k += 1;
                    } else if apos(k) && letter(k + 1) {
                        pairs = true;
                        k += 2;
                    } else {
                        break;
                    }
                }
            }
            // \p{L}+(?:['‘’]\p{L})*
            if letter(i) {
                let mut j = i;
                while letter(j) {
                    j += 1;
                }
                while apos(j) && letter(j + 1) {
                    j += 2;
                }
                break 'matched Some(j);
            }
            // [^-_\p{L}'‘’\d]
            if !(c[i] == '-' || c[i] == '_' || letter(i) || apos(i) || digit(i)) {
                break 'matched Some(i + 1);
            }
            // ['‘’]+$
            if apos(i) {
                let mut j = i;
                while apos(j) {
                    j += 1;
                }
                if j == n {
                    break 'matched Some(j);
                }
            }
            None
        };
        match end {
            Some(j) if j > i => {
                out.push(c[i..j].iter().collect());
                i = j;
            }
            _ => i += 1,
        }
    }
    out
}

const LEADING: &str = "\"“‘'([{«¿¡$£€#*<—–";
const TRAILING: &str = ".,!?:;\"”’')]}»—–…";

fn punct_tag(text: &str, leading: bool) -> &'static str {
    match text {
        "." | "!" | "?" => ".",
        "," => ",",
        "(" | "[" | "{" => "-LRB-",
        ")" | "]" | "}" => "-RRB-",
        "“" | "‘" | "«" => "``",
        "”" | "»" => "''",
        "\"" | "'" | "’" => {
            if leading {
                "``"
            } else {
                "''"
            }
        }
        "$" | "£" | "€" | "#" => "$",
        _ => ":",
    }
}

/// Punctuation misaki reads as such, alone in a chunk.
fn is_punctuation(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| LEADING.contains(c) || TRAILING.contains(c) || c == '-')
}

/// Splits leading and trailing punctuation off a whitespace-separated chunk,
/// as spaCy does: a full stop stays on an abbreviation (`U.S.`, `e.g.`) or a
/// word the dictionary spells with one (`Mr.`).
fn split_chunk(chunk: &str, known: &dyn Fn(&str) -> bool) -> Vec<(String, Option<&'static str>)> {
    let mut lead = Vec::new();
    let mut trail = Vec::new();
    let mut s = chunk;
    while let Some(c) = s.chars().next() {
        if s.chars().count() > 1 && LEADING.contains(c) && !(c == '\'' && known(s)) {
            let t = &s[..c.len_utf8()];
            lead.push((t.to_string(), Some(punct_tag(t, true))));
            s = &s[c.len_utf8()..];
        } else {
            break;
        }
    }
    loop {
        let Some(c) = s.chars().last() else { break };
        if s.chars().count() <= 1 || !TRAILING.contains(c) {
            break;
        }
        if c == '.' {
            if s.ends_with("...") && s.len() > 3 {
                let at = s.trim_end_matches('.').len();
                trail.push((s[at..].to_string(), Some(":")));
                s = &s[..at];
                continue;
            }
            let body = &s[..s.len() - 1];
            let dotted = body.contains('.') && body.chars().all(|c| c.is_alphabetic() || c == '.');
            if dotted || known(s) {
                break;
            }
        }
        if c == '\'' || c == '’' {
            // A possessive's apostrophe stays a piece of the word.
            let body = &s[..s.len() - c.len_utf8()];
            if body.ends_with(['s', 'S']) {
                trail.push((s[body.len()..].to_string(), Some("POS")));
                s = body;
                continue;
            }
        }
        let at = s.len() - c.len_utf8();
        let t = &s[at..];
        trail.push((t.to_string(), Some(punct_tag(t, false))));
        s = &s[..at];
    }
    let mut out = lead;
    if is_punctuation(s) {
        out.push((s.to_string(), Some(punct_tag(s, out.is_empty()))));
    } else if !s.is_empty() {
        out.push((s.to_string(), None));
    }
    out.extend(trail.into_iter().rev());
    out
}

const DETERMINERS: &[&str] = &[
    "the", "a", "an", "this", "these", "those", "every", "each", "some", "any", "no", "all",
    "both", "another", "either", "neither", "such", "what", "which", "whose",
];
const POSSESSIVES: &[&str] = &["my", "your", "his", "its", "our", "their", "her"];
const SUBJECTS_PLURAL: &[&str] = &["i", "you", "we", "they"];
const SUBJECTS_SINGULAR: &[&str] = &["he", "she", "it"];
const PRONOUNS: &[&str] = &[
    "i",
    "you",
    "he",
    "she",
    "it",
    "we",
    "they",
    "me",
    "him",
    "us",
    "them",
    "myself",
    "yourself",
    "himself",
    "herself",
    "itself",
    "ourselves",
    "themselves",
    "one",
];
const PREPOSITIONS: &[&str] = &[
    "in",
    "on",
    "at",
    "of",
    "for",
    "with",
    "from",
    "by",
    "about",
    "as",
    "into",
    "like",
    "through",
    "after",
    "over",
    "between",
    "against",
    "during",
    "without",
    "before",
    "under",
    "around",
    "among",
    "if",
    "because",
    "than",
    "while",
    "since",
    "until",
    "unless",
    "although",
    "though",
    "whether",
    "upon",
    "across",
    "behind",
    "beyond",
    "within",
    "toward",
    "towards",
    "via",
    "per",
    "onto",
    "throughout",
    "despite",
    "except",
    "beside",
    "besides",
    "near",
    "off",
    "up",
    "down",
    "out",
    "so",
];
const CONJUNCTIONS: &[&str] = &["and", "or", "but", "nor", "yet", "&"];
const MODALS: &[&str] = &[
    "will",
    "would",
    "can",
    "could",
    "shall",
    "should",
    "may",
    "might",
    "must",
    "'ll",
    "wo",
    "ca",
    "do",
    "does",
    "did",
    "don't",
    "doesn't",
    "didn't",
    "won't",
    "can't",
    "cannot",
    "couldn't",
    "wouldn't",
    "shouldn't",
    "mustn't",
    "let's",
    "please",
    "not",
    "n't",
    "never",
];
const HAVE: &[&str] = &[
    "have", "has", "had", "having", "'ve", "'d", "i've", "we've", "they've",
];
const BE: &[&str] = &[
    "is", "are", "was", "were", "be", "been", "being", "am", "'s", "'re", "'m", "isn't", "aren't",
    "wasn't", "weren't", "seemed", "seems", "looks", "looked", "felt", "feels", "became", "become",
    "remain", "remained",
];
const WH: &[&str] = &["who", "whom", "when", "where", "why", "how"];
const ADVERBS: &[&str] = &[
    "very",
    "also",
    "just",
    "here",
    "there",
    "now",
    "then",
    "always",
    "often",
    "already",
    "still",
    "again",
    "too",
    "only",
    "really",
    "even",
    "ever",
    "soon",
    "yesterday",
    "today",
    "tomorrow",
];

/// The class of a lower-case word the rules below know, or `None` for an
/// open-class word.
fn closed_tag(w: &str) -> Option<&'static str> {
    Some(if w == "to" {
        "TO"
    } else if w == "that" || DETERMINERS.contains(&w) {
        "DT"
    } else if POSSESSIVES.contains(&w) {
        if w == "her" { "PRP" } else { "PRP$" }
    } else if PRONOUNS.contains(&w) {
        "PRP"
    } else if PREPOSITIONS.contains(&w) {
        "IN"
    } else if CONJUNCTIONS.contains(&w) {
        "CC"
    } else if MODALS.contains(&w) {
        "MD"
    } else if HAVE.contains(&w) || BE.contains(&w) {
        "VBZ"
    } else if WH.contains(&w) {
        "WRB"
    } else if ADVERBS.contains(&w) || w.ends_with("ly") && w.len() > 4 {
        "RB"
    } else {
        return None;
    })
}

/// Splits text into tokens and tags them. Without spaCy's tagger the parts
/// of speech come from a few rules: what precedes a word ("to", a modal or a
/// pronoun before a verb, an article before a noun, "have" before a past
/// participle), capitals, and digits. `known` says whether the dictionary
/// spells a word, full stop and all.
pub fn tokenize(text: &str, known: &dyn Fn(&str) -> bool) -> Vec<Token> {
    tokenize_at(text, known, &[]).0
}

/// [`tokenize`] with a token also ending at each byte offset in `breaks`,
/// and each token's byte range in `text`.
pub fn tokenize_at(
    text: &str,
    known: &dyn Fn(&str) -> bool,
    breaks: &[usize],
) -> (Vec<Token>, Vec<std::ops::Range<usize>>) {
    let mut tokens: Vec<Token> = Vec::new();
    let mut spans: Vec<std::ops::Range<usize>> = Vec::new();
    let mut punct: Vec<bool> = Vec::new();
    let chunks: Vec<(usize, &str)> = text
        .split_whitespace()
        .map(|w| (w.as_ptr() as usize - text.as_ptr() as usize, w))
        .collect();
    for &(at, chunk) in &chunks {
        let followed = text[at + chunk.len()..].starts_with(char::is_whitespace);
        let mut cuts: Vec<usize> = breaks
            .iter()
            .filter(|&&b| b > at && b < at + chunk.len())
            .map(|&b| b - at)
            .collect();
        cuts.sort_unstable();
        cuts.dedup();
        cuts.push(chunk.len());
        let mut from = 0;
        for (k, &to) in cuts.iter().enumerate() {
            let pieces = split_chunk(&chunk[from..to], known);
            let last = pieces.len() - 1;
            let mut start = at + from;
            for (i, (piece, tag)) in pieces.into_iter().enumerate() {
                let ws = if k + 1 == cuts.len() && i == last && followed {
                    " "
                } else {
                    ""
                };
                punct.push(tag.is_some());
                spans.push(start..start + piece.len());
                start += piece.len();
                tokens.push(Token::new(&piece, tag.unwrap_or(""), ws));
            }
            from = to;
        }
    }

    let shouting = {
        let words: Vec<&Token> = tokens.iter().filter(|t| is_alpha(&t.text)).collect();
        !words.is_empty() && words.iter().all(|t| is_upper(&t.text))
    };
    let words: Vec<String> = tokens.iter().map(|t| lower(&t.text)).collect();
    let count = tokens.len();
    let is_word = |i: usize| -> bool { i < count && !punct[i] };
    let open = |i: usize| -> bool {
        is_word(i)
            && words[i].chars().next().is_some_and(char::is_alphabetic)
            && closed_tag(&words[i]).is_none()
    };
    let mut tags: Vec<Option<String>> = vec![None; count];
    for i in 0..count {
        if punct[i] {
            continue;
        }
        let text = tokens[i].text.clone();
        // A contraction is tagged by its first part: "that's" as "that".
        let full = words[i].as_str();
        let base = full.split(['\'', '’']).next().unwrap_or(full);
        let w = if closed_tag(full).is_some() || base.is_empty() {
            full
        } else {
            base
        };
        let prev = (i > 0 && !punct[i - 1]).then(|| words[i - 1].as_str());
        let prev_tag = if i > 0 { tags[i - 1].as_deref() } else { None };
        let next = words.get(i + 1).map(String::as_str);
        let starts_phrase = |n: &str| {
            PREPOSITIONS.contains(&n)
                || DETERMINERS.contains(&n)
                || POSSESSIVES.contains(&n)
                || PRONOUNS.contains(&n)
                || n == "to"
        };
        let next_starts_phrase = next.is_some_and(starts_phrase);
        let after_next_starts_phrase = words.get(i + 2).is_some_and(|n| starts_phrase(n));
        let determined = |k: usize| {
            k < i
                && (DETERMINERS.contains(&words[k].as_str())
                    || POSSESSIVES.contains(&words[k].as_str()))
        };
        let start =
            i == 0 || (punct[i - 1] && matches!(tokens[i - 1].tag.as_str(), "." | ":" | "``"));
        let tag: String = if text.starts_with(|c: char| c.is_ascii_digit())
            || (text.starts_with('-') && text[1..].starts_with(|c: char| c.is_ascii_digit()))
        {
            "CD".into()
        } else if full == "that" {
            let subject = next.is_some_and(|n| {
                SUBJECTS_PLURAL.contains(&n) || SUBJECTS_SINGULAR.contains(&n) || n == "the"
            });
            if subject { "IN" } else { "DT" }.into()
        } else if full == "her" {
            if open(i + 1) { "PRP$" } else { "PRP" }.into()
        } else if let Some(t) = closed_tag(w) {
            t.into()
        } else if (!shouting && text.chars().count() > 1 && is_alpha(&text) && is_upper(&text))
            || (!start && text.chars().next().is_some_and(char::is_uppercase))
        {
            "NNP".into()
        } else if let Some(prev) = prev {
            if prev == "to" || MODALS.contains(&prev) {
                "VB".into()
            } else if HAVE.contains(&prev) {
                "VBN".into()
            } else if BE.contains(&prev) {
                if w.ends_with("ed") || w.ends_with("en") {
                    "VBN"
                } else {
                    "JJ"
                }
                .into()
            } else if SUBJECTS_PLURAL.contains(&prev) {
                if w.ends_with("ed") { "VBD" } else { "VBP" }.into()
            } else if SUBJECTS_SINGULAR.contains(&prev) {
                if w.ends_with('s') { "VBZ" } else { "VBD" }.into()
            } else if DETERMINERS.contains(&prev) || POSSESSIVES.contains(&prev) {
                // An adjective comes between the article and its noun.
                let noun_next = open(i + 1)
                    && next.is_some_and(|n| !n.ends_with("ing"))
                    && !after_next_starts_phrase;
                if noun_next { "JJ" } else { "NN" }.into()
            } else if next_starts_phrase
                && (prev_tag == Some("NNP")
                    || prev_tag.is_some_and(|t| t.starts_with("NN")) && i >= 2 && determined(i - 2))
            {
                // After its subject, before its object: a verb.
                if w.ends_with('s') { "VBZ" } else { "VBD" }.into()
            } else if w.ends_with("ed") {
                "VBN".into()
            } else {
                "NN".into()
            }
        } else if start {
            // A sentence that starts with a verb before its object is an
            // order: "Close the window."
            let next = words.get(i + 1).map(String::as_str);
            if next.is_some_and(|n| {
                DETERMINERS.contains(&n) || POSSESSIVES.contains(&n) || PRONOUNS.contains(&n)
            }) {
                "VB".into()
            } else if text.chars().next().is_some_and(char::is_uppercase) && !known(w) {
                "NNP".into()
            } else {
                "NN".into()
            }
        } else {
            "NN".into()
        };
        tags[i] = Some(tag);
    }
    for (t, tag) in tokens.iter_mut().zip(tags) {
        if let Some(tag) = tag {
            t.tag = tag;
        }
    }
    (tokens, spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What misaki 0.9.4's `subtokenize` returns.
    #[test]
    fn subtokenize_matches_misakis_expression() {
        let cases: &[(&str, &[&str])] = &[
            ("hello", &["hello"]),
            ("iPhone", &["i", "Phone"]),
            ("McDonald", &["Mc", "Donald"]),
            ("HTMLParser", &["HTMLParser"]),
            ("PhD", &["Ph", "D"]),
            ("A380", &["A", "380"]),
            ("O'Neill", &["O'N", "eill"]),
            ("''quoted''", &["''", "quoted", "''"]),
            ("co.", &["co", "."]),
            ("don't", &["don't"]),
            ("cats'", &["cats", "'"]),
            ("'Merica", &["'", "Merica"]),
            ("1,234", &["1,234"]),
            ("3.14159", &["3.14159"]),
            ("-5", &["-5"]),
            ("1990s", &["1990", "s"]),
            ("B-52", &["B", "-", "52"]),
            ("well-known", &["well", "-", "known"]),
            ("10:30", &["10", ":", "30"]),
            ("3/4/2025", &["3", "/", "4", "/", "2025"]),
            ("U.S.", &["U", ".", "S", "."]),
            ("COVID-19", &["COVID", "-", "19"]),
            ("rock'n'roll", &["rock'n'r", "oll"]),
        ];
        for (word, want) in cases {
            assert_eq!(subtokenize(word), *want, "{word}");
        }
    }

    #[test]
    fn punctuation_splits_off_but_abbreviations_keep_their_stops() {
        let known = |w: &str| w == "Mr.";
        let toks = tokenize("Mr. Smith said, \"Hi!\" in the U.S. (really)...", &known);
        let texts: Vec<&str> = toks.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Mr.", "Smith", "said", ",", "\"", "Hi", "!", "\"", "in", "the", "U.S.", "(",
                "really", ")", "..."
            ]
        );
        let tags: Vec<&str> = toks.iter().map(|t| t.tag.as_str()).collect();
        assert_eq!(tags[3], ",");
        assert_eq!(tags[4], "``");
        assert_eq!(tags[7], "''");
        assert_eq!(tags[11], "-LRB-");
        assert_eq!(toks[2].whitespace, "");
        assert_eq!(toks[3].whitespace, " ");
    }

    #[test]
    fn simple_rules_tag_heteronyms() {
        let tag = |text: &str, word: &str| {
            tokenize(text, &|_| false)
                .into_iter()
                .find(|t| t.text == word)
                .unwrap()
                .tag
        };
        assert_eq!(tag("I want to read it.", "read"), "VB");
        assert_eq!(tag("He will present the award.", "present"), "VB");
        assert_eq!(tag("I bought her a present.", "present"), "NN");
        assert_eq!(tag("We watched a live concert.", "live"), "JJ");
        assert_eq!(tag("Close the window.", "Close"), "VB");
        assert_eq!(tag("She has read it.", "read"), "VBN");
        assert_eq!(tag("NASA launched it.", "NASA"), "NNP");
        assert_eq!(tag("The 747 landed.", "747"), "CD");
    }
}
