"""Writes tiny random BART, Marian and T5 checkpoints and what transformers
computes with them, for tests/tiny_seq2seq.rs. Each folder holds a 2-layer
checkpoint, its tokenizer.json and expected.json.

    python seq2seq.py   # in this folder, with torch, transformers 4.57 and tokenizers

For each input, expected.json holds:

- `logits`: the decoder's logits at every position, teacher-forced on
  `decoder_ids` (the greedy output), so encoder, cross-attention and every
  decoder position are compared without depending on generation;
- `greedy`: greedy tokens, each the argmax of a full forward pass, with the
  smallest top-2 margin seen, so a near-tie is visible;
- `beam`: `generate()` with each of BEAMS, which also exercises
  no_repeat_ngram_size, min_length, length_penalty and early stopping.

The long input is about 70 tokens, past the 64-token mark where attention
kernels change path.
"""
import json
import os
import random

import torch
from tokenizers import Tokenizer, models, pre_tokenizers, processors
from transformers import (BartConfig, BartForConditionalGeneration, MarianConfig,
                          MarianMTModel, T5Config, T5ForConditionalGeneration)

WORDS = [f"w{i}" for i in range(200)]
random.seed(1)
INPUTS = ["w1 w2 w3", "w10 w20 w30 w40 w50 w60 w70 w80",
          " ".join(random.choice(WORDS) for _ in range(70))]
MAX_LENGTH = 16
BEAMS = [
    dict(num_beams=4, length_penalty=2.0, no_repeat_ngram_size=3, min_length=6,
         early_stopping=True),
    dict(num_beams=3, length_penalty=1.0, no_repeat_ngram_size=0, min_length=0,
         early_stopping=False),
]


def tokenizer(special, template, unk):
    vocab = {t: i for i, t in enumerate(special + WORDS)}
    tok = Tokenizer(models.WordLevel(vocab, unk_token=unk))
    tok.pre_tokenizer = pre_tokenizers.WhitespaceSplit()
    tok.post_processor = processors.TemplateProcessing(
        single=template, special_tokens=[(t, vocab[t]) for t in special if t in template])
    tok.add_special_tokens(special)
    return tok, len(vocab)


def randomize(model, std=0.2):
    torch.manual_seed(0)
    with torch.no_grad():
        for name, p in model.named_parameters():
            if "layer_norm" in name or "layernorm" in name:
                p.uniform_(0.5, 1.5) if name.endswith("weight") else p.normal_(0.0, 0.1)
            elif "final_logits_bias" in name:
                continue
            elif "embed_positions" in name and isinstance(model, MarianMTModel):
                continue  # sinusoidal: computed, not learned
            else:
                p.normal_(0.0, std)
        if hasattr(model, "final_logits_bias"):
            model.final_logits_bias.normal_(0.0, 0.5)
    return model.eval()


def r(t):
    """A tensor as nested lists, rounded to 6 decimals."""
    return torch.round(t, decimals=6).tolist()


def greedy(model, ids, start):
    """Greedy tokens, each the argmax of a full forward pass, and the smallest
    top-2 margin among them."""
    dec = [start]
    margin = float("inf")
    eos = model.config.eos_token_id
    with torch.no_grad():
        while len(dec) < MAX_LENGTH:
            logits = model(input_ids=ids, decoder_input_ids=torch.tensor([dec])).logits[0, -1]
            gc = model.generation_config
            for bad in gc.bad_words_ids or []:
                logits[bad[0]] = float("-inf")
            # what generate() forces: the first token, and the last at max_length
            if len(dec) == 1 and gc.forced_bos_token_id is not None:
                dec.append(gc.forced_bos_token_id)
                continue
            if len(dec) == MAX_LENGTH - 1 and gc.forced_eos_token_id is not None:
                dec.append(gc.forced_eos_token_id)
                break
            top = logits.topk(2)
            margin = min(margin, float(top.values[0] - top.values[1]))
            dec.append(int(top.indices[0]))
            if dec[-1] == eos:
                break
    return dec, margin


def expected(model, tok, start):
    out = []
    for text in INPUTS:
        enc = tok.encode(text)
        ids = torch.tensor([enc.ids])
        dec, margin = greedy(model, ids, start)
        with torch.no_grad():
            logits = model(input_ids=ids, decoder_input_ids=torch.tensor([dec])).logits[0]
        beams = []
        for params in BEAMS:
            with torch.no_grad():
                gen = model.generate(ids, max_length=MAX_LENGTH, do_sample=False, **params)
            beams.append({"params": params, "ids": gen[0].tolist(),
                          "text": tok.decode(gen[0].tolist(), skip_special_tokens=True)})
        out.append({
            "text": text,
            "ids": enc.ids,
            "decoder_ids": dec,
            "logits": r(logits),
            "greedy": tok.decode(dec, skip_special_tokens=True),
            "greedy_margin": round(margin, 6),
            "beam": beams,
        })
    return {"max_length": MAX_LENGTH, "inputs": out}


def save(folder, model, tok, start):
    os.makedirs(folder, exist_ok=True)
    model.save_pretrained(folder, safe_serialization=True)
    tok.save(os.path.join(folder, "tokenizer.json"))
    with open(os.path.join(folder, "expected.json"), "w") as f:
        json.dump(expected(model, tok, start), f)


SIZE = dict(d_model=64, encoder_layers=2, decoder_layers=2, encoder_attention_heads=4,
            decoder_attention_heads=4, encoder_ffn_dim=128, decoder_ffn_dim=128,
            max_position_embeddings=128)


def main():
    # BART: <s> text </s>, learned positions, an embedding LayerNorm.
    tok, n = tokenizer(["<s>", "<pad>", "</s>", "<unk>"], "<s> $A </s>", "<unk>")
    config = BartConfig(vocab_size=n, pad_token_id=1, bos_token_id=0, eos_token_id=2,
                        decoder_start_token_id=2, forced_eos_token_id=2,
                        forced_bos_token_id=0, scale_embedding=False, **SIZE)
    save("bart", randomize(BartForConditionalGeneration(config)), tok, 2)

    # Marian: text </s>, sinusoidal positions, scaled embeddings, swish, a
    # final logits bias, decoding starts from <pad> and never emits it.
    tok, n = tokenizer(["</s>", "<unk>", "<pad>"], "$A </s>", "<unk>")
    config = MarianConfig(vocab_size=n, decoder_vocab_size=n, pad_token_id=2, eos_token_id=0,
                          decoder_start_token_id=2, forced_eos_token_id=0,
                          bad_words_ids=[[2]], scale_embedding=True, share_encoder_decoder_embeddings=True,
                          **SIZE)
    model = randomize(MarianMTModel(config))
    model.generation_config.bad_words_ids = [[2]]
    save("marian", model, tok, 2)

    # T5 v1.1 (as Flan-T5 and ByT5): relative position buckets, RMS norm,
    # gated GELU, untied output head.
    tok, n = tokenizer(["<pad>", "</s>", "<unk>"], "$A </s>", "<unk>")
    config = T5Config(vocab_size=n, d_model=64, d_kv=16, d_ff=128, num_layers=2,
                      num_decoder_layers=2, num_heads=4, feed_forward_proj="gated-gelu",
                      tie_word_embeddings=False, pad_token_id=0, eos_token_id=1,
                      decoder_start_token_id=0, relative_attention_num_buckets=8,
                      relative_attention_max_distance=20)
    # T5 scales no attention scores, so trained checkpoints fold the 1/sqrt(d)
    # into their weights; at std 0.2 the scores saturate and transformers' own
    # float32 is 2e-4 from float64, too loose for the tolerance.
    save("t5", randomize(T5ForConditionalGeneration(config), std=0.1), tok, 0)


if __name__ == "__main__":
    main()
