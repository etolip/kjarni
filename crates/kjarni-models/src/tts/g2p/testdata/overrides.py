"""Writes what misaki makes of its own markup, and of words added to its
gold dictionary, in American and British English, for tests.rs.

    python overrides.py   # in this folder, with misaki[en] 0.9.4, spacy 3.8 and en_core_web_sm 3.8

No sentence here needs espeak-ng, so none is given.
"""
import json
from importlib.metadata import version

from misaki import en

MARKUP = [
    "[Misaki](/misˈɑki/) is a G2P engine designed for [Kokoro](/kˈOkəɹO/) models.",
    "I [read](+2) it yesterday.",
    "I [read](-1) it yesterday.",
    "This is [really](+2) good.",
    "This is [really](0.5) good.",
    "This is [really](-0.5) good.",
    "This is [really](-2) good.",
    "This is [really](0) good.",
    "It is [important](-1) to [listen](+1).",
    "Call [New York](/nˌu jˈɔɹk/) now.",
    "[Kjarni](/kjˈɑɹni/)'s engine runs locally.",
    "The year [1984](#a#) was cold.",
    "It costs [1984](#n#) dollars.",
    "Room [101](#r#) is down the hall.",
    "Plain text with [a link](https://example.com) in it.",
    "An [empty]() feature.",
    "Ask [Dr. Okafor](/dˈɑktəɹ oʊkˈɑfɔɹ/) about it.",
    "[Hello](/həlˈO/), [world](/wˈɜɹld/)!",
    "We [record](+2) the [record](-1).",
    "  [Leading](/lˈidɪŋ/) spaces are dropped.",
    "A [silent]() word and a [quiet](//) one.",
]

# Words put in misaki's gold dictionary, then sentences that use them.
WORDS = {
    "Kjarni": "kjˈɑɹni",
    "tomato": "təmˈɑtO",
    "Okafor": "Okˈɑfɔɹ",
}
WITH_WORDS = [
    "Kjarni runs on your own machine.",
    "Kjarni's engine is written in Rust.",
    "I grew tomatoes and one tomato.",
    "Ask Okafor and Okafor's team.",
]


def run(british):
    g = en.G2P(trf=False, british=british, fallback=None)
    markup = [g(t)[0] for t in MARKUP]
    for w, ps in WORDS.items():
        g.lexicon.golds[w] = ps
    words = [g(t)[0] for t in WITH_WORDS]
    return markup, words


us, us_words = run(False)
gb, gb_words = run(True)
out = {
    "misaki": version("misaki"),
    "spacy": version("spacy"),
    "markup": [{"text": t, "us": a, "gb": b} for t, a, b in zip(MARKUP, us, gb)],
    "words": WORDS,
    "with_words": [{"text": t, "us": a, "gb": b} for t, a, b in zip(WITH_WORDS, us_words, gb_words)],
}
with open("overrides.json", "w", encoding="utf-8") as f:
    json.dump(out, f, ensure_ascii=False, indent=1)
    f.write("\n")
