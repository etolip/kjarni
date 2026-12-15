"""Writes what PyTorch computes for every encoder and seq2seq model in Kjarni's
registry, for tests/registry_parity.rs. One JSON file per model, named by its
registry name.

    python make.py                 # every model
    python make.py bge-m3 toxic-bert

Needs torch, transformers 4.57.3, sentence-transformers and huggingface_hub
(and einops, for nomic-embed-text's own model code). Each model comes from the
kjarni-ai repository Kjarni downloads it from; the file records the commit and
the weights' SHA-256.

What is recorded, by task:

- embedding: sentence-transformers' output (the model's own pooling and, if it
  has one, its Normalize module), the pooled vector before normalising, and
  that vector normalised, for each text alone;
- classification and sentiment: the logits, and the scores of transformers'
  text-classification pipeline with `top_k=None`;
- reranking: the logits for each (query, document) pair;
- zero-shot: the zero-shot pipeline's labels and scores, single- and
  multi-label;
- token classification: the token pipeline's entities with `simple`,
  `first` and `max` aggregation;
- seq2seq and translation: `generate()` with the model's own generation
  config, and greedy (one beam, no sampling) with the rest of it unchanged,
  and the settings those resolved to.

The texts mix lengths and languages, and the last is over 512 tokens, so each
model also truncates it.
"""
import hashlib
import json
import os
import sys

import torch
from huggingface_hub import HfApi, snapshot_download
from transformers import (AutoModelForSeq2SeqLM, AutoModelForSequenceClassification,
                          AutoTokenizer, pipeline)

HERE = os.path.dirname(os.path.abspath(__file__))

LONG = " ".join(
    ["Iceland is a Nordic island country in the North Atlantic Ocean.",
     "It has a population of about four hundred thousand people,",
     "most of whom live in and around the capital, Reykjavík.",
     "The island is volcanically and geologically active,",
     "and its interior is a plateau of sand fields, mountains and glaciers."] * 22)

TEXTS = [
    "The quick brown fox jumps over the lazy dog.",
    "I absolutely loved this film, the acting was superb!",
    "This is the worst service I have ever experienced. Never again.",
    "Reykjavík er höfuðborg Íslands og stærsta borg landsins.",
    "Das Wetter ist heute sehr schön, wir gehen in den Park.",
    LONG,
]

QUERY = "What is the capital of Iceland?"
DOCS = ["Reykjavík is the capital and largest city of Iceland.",
        "The quick brown fox jumps over the lazy dog.",
        "Iceland's capital has about 140,000 inhabitants.",
        LONG]

ZERO_SHOT_LABELS = ["politics", "sports", "technology", "travel"]
ZERO_SHOT_TEXTS = ["The parliament voted on the new budget today.",
                   "The new phone has a faster chip and a better camera.",
                   "We spent two weeks hiking in the Icelandic highlands."]

NER_TEXTS = ["Barack Obama was born in Hawaii and worked in Washington for the United Nations.",
             "Ólafur works at Microsoft in Reykjavík.",
             "Angela Merkel met Emmanuel Macron in Paris on Monday."]

ARTICLE = (
    "The city council approved a plan on Tuesday to build a new public library in the "
    "town centre. The building, which will cost about 40 million dollars, is expected to "
    "open in three years. Supporters say the library will give students a quiet place to "
    "study and offer free internet to residents who cannot afford it at home. Critics "
    "argued that the money would be better spent on repairing roads and schools. The "
    "mayor said the library would be paid for partly by a grant from the state and "
    "partly by a small increase in property taxes. Construction is set to begin next "
    "spring, and the council will hold public meetings to discuss the design.")

# Registry name -> (kjarni-ai repository, task, inputs).
MODELS = {
    "minilm-l6-v2": ("kjarni-ai/all-MiniLM-L6-v2", "embedding"),
    "mpnet-base-v2": ("kjarni-ai/all-mpnet-base-v2", "embedding"),
    "distilbert-base": ("kjarni-ai/distilbert-base-cased-distilled-squad", "embedding"),
    "nomic-embed-text": ("kjarni-ai/nomic-embed-text-v1.5", "embedding"),
    "bge-m3": ("kjarni-ai/bge-m3", "embedding"),
    "multilingual-e5-small": ("kjarni-ai/multilingual-e5-small", "embedding"),
    "minilm-l6-v2-cross-encoder": ("kjarni-ai/ms-marco-MiniLM-L6-v2", "reranking"),
    "distilbert-sentiment": ("kjarni-ai/distilbert-base-uncased-finetuned-sst-2-english", "classification"),
    "roberta-sentiment": ("kjarni-ai/twitter-roberta-base-sentiment-latest", "classification"),
    "bert-sentiment-multilingual": ("kjarni-ai/bert-base-multilingual-uncased-sentiment", "classification"),
    "roberta-emotions": ("kjarni-ai/roberta-base-go_emotions", "classification"),
    "distilroberta-emotion": ("kjarni-ai/emotion-english-distilroberta-base", "classification"),
    "toxic-bert": ("kjarni-ai/toxic-bert", "classification"),
    "minilm-zeroshot": ("kjarni-ai/nli-MiniLM2-L6-H768", "zero-shot"),
    "distilbert-ner": ("kjarni-ai/distilbert-NER", "ner"),
    "bart-large-cnn": ("kjarni-ai/bart-large-cnn", "summarization"),
    "distilbart-cnn": ("kjarni-ai/distilbart-cnn-12-6", "summarization"),
    "opus-mt-en-de": ("kjarni-ai/opus-mt-en-de", "translation"),
    "opus-mt-de-en": ("kjarni-ai/opus-mt-de-en", "translation"),
    "opus-mt-en-fr": ("kjarni-ai/opus-mt-en-fr", "translation"),
    "opus-mt-fr-en": ("kjarni-ai/opus-mt-fr-en", "translation"),
    "opus-mt-en-es": ("kjarni-ai/opus-mt-en-es", "translation"),
    "opus-mt-es-en": ("kjarni-ai/opus-mt-es-en", "translation"),
    "opus-mt-en-zh": ("kjarni-ai/opus-mt-en-zh", "translation"),
    "opus-mt-zh-en": ("kjarni-ai/opus-mt-zh-en", "translation"),
    "flan-t5-base": ("kjarni-ai/flan-t5-base", "text2text"),
    "flan-t5-large": ("kjarni-ai/flan-t5-large", "text2text"),
    "byt5-g2p": ("kjarni-ai/g2p_multilingual_byT5_small_100", "text2text"),
    "byt5-g2p-tiny": ("kjarni-ai/g2p_multilingual_byT5_tiny_8_layers_100", "text2text"),
}

SEQ2SEQ_INPUTS = {
    "summarization": [ARTICLE],
    # A word from another language makes a tokenizer.json that lets the input
    # use target-only pieces differ from MarianTokenizer.
    "translation-en": ["The weather is beautiful today.", "Where is the train station?",
                       "Kjarni runs language models on your own computer.",
                       "The meeting is moved to Thursday at ten.",
                       "Äpfel and naïve café prices in the montaña rose 10%."],
    "translation-de": ["Das Wetter ist heute schön.", "Wo ist der Bahnhof?",
                       "Ich habe gestern ein gutes Buch gelesen.",
                       "Das Meeting ist this weekend in the mountains."],
    "translation-fr": ["Il fait très beau aujourd'hui.", "Où est la gare ?",
                       "J'ai lu un bon livre hier."],
    "translation-es": ["Hoy hace un tiempo precioso.", "¿Dónde está la estación de tren?",
                       "Ayer leí un buen libro."],
    "translation-zh": ["今天天气很好。", "火车站在哪里？", "我昨天读了一本好书。"],
    "flan": ["Translate English to German: How old are you?",
             "Answer the question: What is the capital of France?",
             "summarize: " + ARTICLE],
    "byt5": ["<eng-us>: barbecued", "<eng-us>: library", "<ice>: Reykjavík"],
}


def r(values):
    """Floats rounded to 6 decimals."""
    return [round(float(v), 6) for v in values]


def fetch(repo):
    path = snapshot_download(repo, allow_patterns=[
        "*.json", "*.safetensors", "*.txt", "*.model", "*.spm", "1_Pooling/*", "*.py"])
    sha = HfApi().model_info(repo).sha
    with open(os.path.join(path, "model.safetensors"), "rb") as f:
        weights = hashlib.sha256(f.read()).hexdigest()
    return path, {"repo": repo, "commit": sha, "weights_sha256": weights}


def embedding(path):
    from sentence_transformers import SentenceTransformer
    model = SentenceTransformer(path, device="cpu", trust_remote_code=True)
    model.eval()
    out = []
    for text in TEXTS:
        features = model.tokenize([text])
        tokens = int(features["attention_mask"].sum())
        with torch.no_grad():
            for module in model:
                if type(module).__name__ == "Normalize":
                    # the pooled vector before the Normalize module
                    pooled = features["sentence_embedding"][0].clone()
                features = module(features)
        embedding = features["sentence_embedding"][0]
        if not any(type(m).__name__ == "Normalize" for m in model):
            pooled = embedding
        out.append({"text": text, "tokens": tokens, "embedding": r(embedding),
                    "pooled": r(pooled),
                    "normalized": r(torch.nn.functional.normalize(pooled, dim=0))})
    names = [type(m).__name__ for m in model]
    return {"modules": names, "max_seq_length": model.max_seq_length, "texts": out}


def max_tokens(tok, config):
    """The tokenizer's limit, or where the model's positions run out when the
    tokenizer sets none (RoBERTa's positions start after the padding index)."""
    if tok.model_max_length < 100_000:
        return tok.model_max_length
    offset = config.pad_token_id + 1 if config.model_type in ("roberta", "xlm-roberta") else 0
    return config.max_position_embeddings - offset


def classification(path):
    tok = AutoTokenizer.from_pretrained(path)
    model = AutoModelForSequenceClassification.from_pretrained(path).eval()
    pipe = pipeline("text-classification", model=model, tokenizer=tok, top_k=None,
                    device="cpu")
    limit = max_tokens(tok, model.config)
    out = []
    for text in TEXTS:
        enc = tok(text, return_tensors="pt", truncation=True, max_length=limit)
        with torch.no_grad():
            logits = model(**enc).logits[0]
        scores = pipe(text, truncation=True, max_length=limit)
        if scores and isinstance(scores[0], list):
            scores = scores[0]
        out.append({"text": text, "logits": r(logits),
                    "scores": {s["label"]: round(float(s["score"]), 6) for s in scores}})
    labels = [model.config.id2label[i] for i in range(model.config.num_labels)]
    return {"labels": labels, "problem_type": model.config.problem_type, "texts": out}


def reranking(path):
    tok = AutoTokenizer.from_pretrained(path)
    model = AutoModelForSequenceClassification.from_pretrained(path).eval()
    enc = tok([QUERY] * len(DOCS), DOCS, return_tensors="pt", padding=True, truncation=True,
              max_length=max_tokens(tok, model.config))
    with torch.no_grad():
        logits = model(**enc).logits[:, 0]
    return {"query": QUERY, "docs": DOCS, "logits": r(logits)}


def zero_shot(path):
    pipe = pipeline("zero-shot-classification", model=path, device="cpu")
    out = []
    for text in ZERO_SHOT_TEXTS:
        case = {"text": text}
        for multi in (False, True):
            res = pipe(text, candidate_labels=ZERO_SHOT_LABELS, multi_label=multi)
            case["multi_label" if multi else "single_label"] = {
                label: round(float(score), 6) for label, score in zip(res["labels"], res["scores"])}
        out.append(case)
    return {"labels": ZERO_SHOT_LABELS, "texts": out}


def ner(path):
    out = []
    for strategy in ("simple", "first", "max"):
        pipe = pipeline("token-classification", model=path, aggregation_strategy=strategy,
                        device="cpu")
        for text in NER_TEXTS:
            ents = pipe(text)
            out.append({"text": text, "aggregation": strategy, "entities": [{
                "label": e.get("entity_group", e.get("entity")), "word": e["word"],
                "start": int(e["start"]), "end": int(e["end"]),
                "score": round(float(e["score"]), 6)} for e in ents]})
    return {"texts": out}


def seq2seq(path, inputs, prefix=""):
    """`prefix` goes before each text, as Kjarni adds a target-language token
    such as `>>cmn_Hans<<`; the recorded text is without it."""
    tok = AutoTokenizer.from_pretrained(path)
    model = AutoModelForSeq2SeqLM.from_pretrained(path).eval()
    out = []
    for text in inputs:
        enc = tok(prefix + text, return_tensors="pt", truncation=True)
        case = {"text": text, "ids": enc.input_ids[0].tolist()}
        for mode, kw in (("default", {}), ("greedy", {"num_beams": 1, "do_sample": False})):
            with torch.no_grad():
                gen = model.generate(**enc, **kw)
            case[mode] = tok.decode(gen[0], skip_special_tokens=True)
        out.append(case)
    gc = model.generation_config
    settings = {"num_beams": gc.num_beams or 1, "max_length": gc.max_length,
                "min_length": gc.min_length or 0,
                "no_repeat_ngram_size": gc.no_repeat_ngram_size or 0,
                "length_penalty": gc.length_penalty, "early_stopping": gc.early_stopping is True,
                "repetition_penalty": gc.repetition_penalty or 1.0}
    return {"generation_config": gc.to_diff_dict(), "settings": settings, "texts": out}


def main():
    names = sys.argv[1:] or list(MODELS)
    for name in names:
        repo, task = MODELS[name]
        path, source = fetch(repo)
        if task == "embedding":
            result = embedding(path)
        elif task == "classification":
            result = classification(path)
        elif task == "reranking":
            result = reranking(path)
        elif task == "zero-shot":
            result = zero_shot(path)
        elif task == "ner":
            result = ner(path)
        elif task == "summarization":
            result = seq2seq(path, SEQ2SEQ_INPUTS["summarization"])
        elif task == "translation":
            lang = name.split("-")[2]
            # opus-mt-en-zh writes several Chinese languages; Kjarni's "zh" is
            # Mandarin in simplified characters.
            prefix = ">>cmn_Hans<< " if name == "opus-mt-en-zh" else ""
            result = seq2seq(path, SEQ2SEQ_INPUTS[f"translation-{lang}"], prefix)
        else:
            result = seq2seq(path, SEQ2SEQ_INPUTS["byt5" if "byt5" in name else "flan"])
        import transformers
        doc = {"model": name, "task": task, **source,
               "transformers": transformers.__version__, "torch": torch.__version__, **result}
        with open(os.path.join(HERE, f"{name}.json"), "w") as f:
            json.dump(doc, f, ensure_ascii=False, indent=0)
        print(name, "done")


if __name__ == "__main__":
    main()
