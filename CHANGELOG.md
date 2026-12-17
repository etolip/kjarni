# Changelog

## Unreleased

- **Silent document loading by default** (#483). `DocumentLoader` in
  `kjarni-rag` now logs file splitting and PDF reading at `debug` level
  instead of printing to stderr with `eprintln!`, so indexing from library
  code and bindings writes nothing to stderr under default settings once the
  model is cached.

## 0.9.3

- **Qwen3-ASR times its words** (#291). With word times or speakers, a
  Qwen3-ASR transcriber loads Qwen3-ForcedAligner 0.6B (on the CPU,
  downloaded on first use) and each segment carries its words with their
  start and end, as transformers' aligner gives them; the segment then runs
  from its first word to its last. Chinese, Cantonese, English, French,
  German, Italian, Portuguese, Russian and Spanish are timed; in other
  languages, Japanese and Korean among them, segments have no words as
  before. Speakers are then told apart word by word. `Aligner` and
  `Transcriber::with_aligner` share one aligner between transcribers, and
  `kjarni serve` loads it for the first Qwen3-ASR request that asks for
  word timestamps.

- **Live transcription with Whisper and Qwen3-ASR** (#175). `live()`,
  `kjarni listen` and `/v1/audio/live` take any speech model. These hear the
  speech since the last pause again each time more arrives; a word is final
  once two passes agree on it, and every word is at a pause. A push returns
  the newly final words, then the tentative ones, which replace the previous
  push's. `LiveWord` gains `is_final`, in every binding; Kyutai's words are
  always final. In C the flag sits in what was padding in `KjarniLiveWord`,
  so the struct keeps its size and layout. On the 40-second Gettysburg clip
  whisper-small's final words match the whole-file transcript; on one
  desktop they come about 3 seconds behind the speech on its GPU and 6 on
  its CPU, and Qwen3-ASR 0.6B's 2.5 seconds behind on the GPU.

- **Speakers in live transcription** (#322). With speakers on, `live()`,
  `kjarni listen --speakers` and `/v1/audio/live?speakers=true` give each
  word a speaker. The diarizer hears the audio as it arrives, in the model
  card's low-latency chunks (0.72 s, waiting for 0.32 s more), and its
  probabilities match transformers' streaming mode. A word stays not final
  until the diarizer has heard to its end, about a second, and its speaker
  then does not change, so Kyutai's words now come not final first. On the
  two-speaker test clip the live labels agree with the whole-file ones on 60
  of 61 words; on two AMI meetings Kyutai's live words get the right speaker
  86.2% and 92.4% of the time, against 89.1% and 92.8% from the whole file.
  The diarizer takes about a quarter of real time on the CPU. A turn of a word or two is not smoothed live, and
  `max_speakers` keeps the first speakers heard. In C the speaker is an
  `int8_t` in what was padding in `KjarniLiveWord`, -1 for none.

- **Audio capture in the library and every binding** (#364). `Capture`
  records the microphone, what the computer plays, or a file played back at
  its own pace (for tests with no audio hardware), and delivers mono samples
  at the rate asked for, optionally writing them to a WAV file as well. Each
  capture is its own stream, so a microphone and system audio can be
  recorded side by side as separate tracks. System audio is WASAPI loopback
  on Windows, a CoreAudio process tap on macOS 14.2 or newer, and the
  PulseAudio or PipeWire monitor of the default output on Linux, where ALSA
  and PulseAudio are loaded only when a capture opens. In C:
  `kjarni_capture_open`, `kjarni_capture_read` (pull, with a timeout),
  `kjarni_capture_stop`, `kjarni_audio_devices`, and a new error code,
  `KJARNI_ERROR_CODE_DEVICE_LOST`, for a device that cannot be opened or
  goes away. Python, C#, Go and C++ wrap it as `Capture`. `kjarni listen`
  records through it and gains `--system` and `--save FILE`.

- **Whisper on the GPU is faster** (#477). For whisper-small on an RTX A2000,
  one 30 s window encodes in 255 ms instead of 421, and each decoded token
  takes about 13 ms instead of 40. One-token linear layers with f32 weights
  now read memory the way the bf16 ones do, and large attention matmuls use
  a register-tiled kernel. Output is unchanged; other models run as before.

- **Text-to-text generation with no settings now does what transformers'
  `generate()` does** (#340): the settings in the model's
  `generation_config.json`, and transformers' own defaults for what it leaves
  out. For flan-t5 and ByT5 that is greedy decoding up to 20 tokens, where
  Kjarni used four beams up to 512, so `Seq2SeqGenerator` output for them
  changes. Pass `num_beams` and `max_length` for longer output. The
  summarizer and translator keep their task settings (a T5 summary still
  uses the model's summarization settings), so their output does not change.
- **Marian tokenizers split text as `MarianTokenizer` does** (#382). A
  character the source language's SentencePiece model lacks, such as `ñ` in
  English text, is now read the way SentencePiece reads it, instead of
  letting the target language's whole-word pieces in. The tokenizers of
  opus-mt-en-de, de-en, en-es and en-zh on Hugging Face are rebuilt; one case
  still differs, a run of two or more such characters that the vocabulary
  does not have, where `MarianTokenizer` gives `<unk>`.
- The parity references for the translation models gain sentences with words
  from another language, and the test checks the encoder's input ids against
  `MarianTokenizer`'s, and the #392 sentence.

## 0.9.2

- **Kokoro in 114 MB instead of 327.** `.kjq` (the `KJQ8` encoding) gains
  two ways to store a tensor: f16, and int8 blocks over a tensor of any
  shape, both widened to f32 when loaded. `quantize_model.py --format kokoro`
  writes Kokoro-82M with its audio decoder in int8 and the rest in f16; it
  sounds the same as the f32 model (the difference is about what two random
  seeds give) and predicts the same durations. Kokoro loads it from bytes in
  the browser or as `kokoro-82m.kjq` in a folder, and
  `WasmSpeaker.addVoices` adds voices after loading. The f32 download and
  everything that reads it are unchanged.

- **A WebGPU build of the WebAssembly engine on each release.**
  `kjarni-wasm-gpu.tar.gz` sits beside `kjarni-wasm.tar.gz`: the same
  bundle with `wasm-gpu`, so Kokoro's decoder and the encoders run on the GPU
  where the browser has one. npm keeps the CPU build.

- **`kjarni speak --voice` has no short form.** `-v` belonged to both
  `--voice` and the global `--verbose`; it is `--verbose` again.

- **A shorter README.** Five steps from install to your own code
  (transcription with speakers, speech, photo search, zero-shot labels and
  JSON-schema chat), each run on this release, then what it can do, how it
  is checked against PyTorch, and the engine. The longer guides are on
  kjarni.ai/docs.

- **Say a word the way you want it said.** Text to speech reads misaki's
  markup where a word is used: `[Kokoro](/kˈOkəɹO/)` for its phonemes,
  `[read](+2)` or `[really](-0.5)` for more or less stress, and
  `[1984](#a#)` for number flags, as misaki reads them (checked against
  misaki 0.9.4 in American and British English). A dictionary file, one word
  per line then `/phonemes/` or another spelling (`Kjarni /kjˈɑɹni/`,
  `Nguyen win`), goes ahead of the built-in dictionaries and is found as
  their words are, with `'s` and other endings: `kjarni speak --lexicon
  names.txt`, `SpeakerBuilder::lexicon` and `pronounce`, `Speaker::pronounce`
  and `load_lexicon`, `kjarni_speaker_pronounce` and
  `kjarni_speaker_load_lexicon` in C, and `pronounce` and `load_lexicon` (or
  `Pronounce` and `LoadLexicon`) in Python, C#, Go and C++. Phonemes with a
  symbol Kokoro has no sound for are refused with a message naming it, as
  the new `SpeakerError::Pronunciation`. Fixes #450.

- **Kokoro in the browser reads words its dictionaries lack.**
  `WasmSpeaker.missingWords(text)` lists them, and
  `WasmSpeaker.loadFallback(weights, config, tokenizerConfig)` loads byt5-g2p
  to read them, so a page downloads it only when a sentence needs it. The
  new `byt5-g2p-tiny` (CharsiuG2P's 8-layer ByT5, 29 MB) suits a page; in
  Chromium it reads "Kjarni" `kjˈɑɹni` and "Zyxtronics" `zˌɪkstɹˈɑnɪks`, as
  natively. It is also in the registry for `kjarni pronounce -m
  byt5-g2p-tiny`. T5 now builds for wasm on the CPU, and
  `T5Model::byt5_from_bytes` and `Byt5Fallback::from_bytes` load from
  bytes. Fixes #465.

- **Who speaks when, without a transcript.** `kjarni diarize meeting.wav`
  prints each speaker turn (`00:00:01.20 - 00:00:04.85  Speaker 1`), or JSON
  with `--format json` or RTTM, the format pyannote and the DIHARD scoring
  tools read, with `--format rttm`; `--max-speakers N` keeps the N voices
  heard longest. The same is `kjarni::Diarizer` (`Diarizer::builder()
  .build().await?.diarize_file(path)`, or `diarize_audio` for samples),
  `Diarizer` in Python and C#, `NewDiarizer` in Go, `kjarni::Diarizer` in
  C++, `kjarni_diarizer_*` in C, and `POST /v1/audio/diarizations` in
  `kjarni serve`, which takes the same upload as
  `/v1/audio/transcriptions`. The model is the one `--speakers` uses,
  Nemotron 3 Diarization, and its turns match transformers' to within a
  frame on the test recording. Fixes #463.

- **byt5-g2p is prompted as its authors prompt it.** `kjarni pronounce`,
  `Pronouncer` and Kokoro's reading of words its dictionaries lack ended the
  prompt with `</s>`, which CharsiuG2P's authors leave out
  (`add_special_tokens=False`). With it the model often added or changed a
  sound at the end: "tomato" was `ˈtɑməˌtɔ` and is now `toʊˈmɑtoʊ`, British
  "tomato" `tˈɒmɐtˌɒb` and now `təmˈɑːtəʊ`, Icelandic "þjóðvegur"
  `θjouðvɛːɣʏrt` and now `θjouðvɛːɣʏr`. The output is transformers' greedy
  output for the authors' prompt. Other T5 models still end the input with
  `</s>`, as transformers' tokenizer does by default;
  `EncoderDecoderLanguageModel::set_end_token_on_input` turns it off.
- **`kjarni speak --gpu` decodes on the GPU.** `Speaker` built for the GPU
  (`.gpu()` in Rust, `device="gpu"` in the bindings, `--gpu` for `speak` and
  `serve`) puts Kokoro's decoder there and keeps the prosody predictor on
  the CPU; without a GPU, building fails with `GpuUnavailable` as the other
  models do. On an RTX A2000, `kjarni speak` makes 17 s of speech in 3.0 s
  against 6.3 s on the CPU, loading included, with the same audio. Fixes
  #464.
- **Marian saved by a current transformers loads.** transformers computes
  Marian's sinusoidal position tables and no longer saves them, so a Marian
  fine-tuned or converted today failed with `tensor
  'model.encoder.embed_positions.weight' not found`. When a checkpoint has
  no tables Kjarni now builds them as transformers does (sin in the first
  half of each row, cos in the second); the Helsinki-NLP models, which have
  them, are unchanged. The tiny Marian test model is now saved the way
  transformers saves it, with real sinusoids (its generator had been
  randomizing them). Fixes #339.
- **Beam search stops when transformers does.** With `early_stopping` off,
  the check that the running beams cannot beat the finished ones used a
  length one too short, so a search could stop a step early and return a
  shorter, lower-scoring hypothesis than transformers. Found by the tiny
  Marian model once its tables were real.
- **Kokoro's decoder runs on the GPU, in the browser too.**
  `KokoroModel::gpu_decoder` puts the decoder's weights on a GPU and
  `decode_gpu` decodes there, everything from the first residual block to
  the vocoder's last convolution in one submission; the harmonic source and
  the STFTs stay on the CPU. In the wasm-gpu build `WasmSpeaker` has
  `useGpu()` and `decodeAsync()`, which falls back to the CPU when the
  browser has no WebGPU adapter. On an RTX A2000, 2.4 s of speech decodes in
  0.26 s in Chromium against 4.1 s on the CPU in wasm, and natively in 0.23 s
  against 1.4 s. The audio is the CPU decoder's to 1e-5. The tiny Kokoro
  checks it against PyTorch natively (on lavapipe in CI) and in the browser,
  and `run-gpu.mjs` takes `KJARNI_WEBGPU=native` to use the machine's GPU
  rather than SwiftShader.
- **GPU memory is freed straight away in the browser.** The GPU tensor pool
  destroys the buffers it lets go of, once the frame that used them has been
  submitted, rather than dropping them. In the browser a dropped wgpu buffer
  waits for JavaScript's garbage collector, so a model whose shapes change
  from call to call, as Kokoro's do with every edit, ran WebGPU out of memory
  after a few calls.
- **Kokoro decodes about three times faster in the browser.** The decoder's
  convolutions now use Kjarni's own SIMD128 matrix kernel in the wasm build,
  as the other browser models do; the general-purpose one they used ran at
  about a quarter of its speed there. 2.4 s of speech decodes in 5.1 s in
  Node instead of 16.9 s, and the audio is the same to -51 dB. Native builds
  are unchanged. The browser test now speaks with the tiny Kokoro and checks
  the audio against PyTorch's.

- **Kokoro in the browser.** `WasmSpeaker` in `kjarni-wasm` loads Kokoro-82M
  from bytes (`config.json`, `model.safetensors` and the voices file as
  `kjarni-ai/Kokoro-82M` ships them) and speaks English text: `load_lexicon`
  takes misaki's dictionaries (`lexicon_en.json`), `phonemize` and `speak`
  turn text into phonemes and audio, the same phonemes as native. `predict`
  and `decode` split speaking in two, so what Kokoro predicts can be edited
  between them: `WasmProsody` gives each token's duration, F0 and energy and
  the phoneme each token is, with `set_f0`, `set_energy` and `set_durations`
  (F0 and energy stretch with the durations). The same seed gives the same
  audio. Words the dictionaries lack are left out, as there is no byt5-g2p
  in the browser. Decoding is slow there for now, about 15 s for a short
  sentence against 0.5 s natively, so it suits "edit, then render" rather
  than live dragging. `kokoro_xray`, an example in `kjarni-models`, edits
  pitch, energy and durations on the CPU and writes a WAV for each (#456).

- **Text to speech.** `kjarni::speaker::Speaker` speaks English text with
  Kokoro-82M, in every binding and from the CLI. Long text is split into a
  few sentences at a time and joined with a short crossfade; a stream gives
  each piece as it is made so playing can start before the rest is ready.
  Unknown words fall back to `byt5-g2p`, loaded on first use. `kjarni speak`
  plays as it is made or writes `.wav` or raw 16-bit `.pcm` (other formats
  are #445), and `kjarni serve` answers `/v1/audio/speech`. Fixes #397.

## 0.9.1

- **English text to Kokoro's phonemes.** `EnglishG2p` (in `kjarni-models`,
  `tts::g2p`) is misaki, the G2P Kokoro was trained with, in Rust, American
  or British: its gold and silver dictionaries, its rules for stress,
  capitals, possessives and the `-s`, `-ed` and `-ing` endings, numbers,
  ordinals, years, decimals, currency and symbols read aloud, and heteronyms
  ("read", "lead", "live") by part of speech. Where misaki tags parts of
  speech with spaCy, a few rules do: what comes before a word ("to", a modal
  or pronoun before a verb, an article before a noun, "have" before a past
  participle), capitals and digits. Times, numeric dates, units after
  numbers ("3.5 kg") and abbreviations the dictionaries lack are written
  out first. A word no dictionary has goes to byt5-g2p, its IPA mapped onto
  Kokoro's symbols, where misaki asks espeak-ng. On 230 sentences, 98.1% of
  those misaki reads without espeak-ng come out exactly as misaki's in
  American English and 98.6% in British; on 60 more the rules were not
  tuned on, 94.8% (#395).

- **Kokoro-82M speaks, on the CPU, from Rust.** `KokoroModel` turns IPA
  phonemes and a voice into 24 kHz speech: PL-BERT (an ALBERT), the prosody
  predictor's LSTMs and the iSTFTNet decoder, with weight norm folded at load
  time. It loads hexgrad/Kokoro-82M's folder as it ships, the `.pth`
  checkpoint and the `.pt` voices, or the same weights as safetensors
  (`scripts/kokoro_safetensors.py`); voices mix as `"af_bella,af_sky"`.
  `predict` and `decode` split synthesis into durations, F0 and energy, and
  the audio from them, and the harmonic source's noise can be passed in or
  drawn from a seed. Against Kokoro's own PyTorch code on 5 sentences in an
  American and a British voice: every duration is the same, F0 is within
  2.2e-3 Hz, the decoder from PyTorch's prosody gives the same waveform to
  6e-6, and end to end the audio is 34 to 50 dB from PyTorch's, as PyTorch
  on one thread is from itself on many (35 to 59 dB). On an i7-13700 it
  speaks 66 seconds in 14, as fast as PyTorch on the same CPU.
  `kjarni speak`, the bindings and the GPU come later. The registry names it
  `kokoro-82m`, from kjarni-ai/Kokoro-82M on Hugging Face (#396).

- **Word to IPA from every binding and the CLI.** byt5-g2p, CharsiuG2P's
  grapheme-to-phoneme model for about 100 languages, now has a call of its
  own that gives it the `<eng-us>: barbecued` prompt it was trained on and
  nothing else, and decodes greedily: `Pronouncer` in Rust
  (`pronounce`, `pronounce_batch`), `kjarni_pronouncer_pronounce` and
  `kjarni_pronouncer_pronounce_batch` in the C API, `Pronouncer` in C#
  (`Pronounce`, `PronounceBatch`), Python (`pronounce`, `pronounce_batch`)
  and C++ (`pronounce`, with a span of words for many), `NewPronouncer` in
  Go (`Pronounce`, `PronounceBatch`), and `kjarni pronounce --lang eng-us
  barbecued` in the CLI, which takes several words and stdin and writes
  text, `json` or `jsonl`. The language is a CharsiuG2P code such as
  `eng-us`, `ice` or `ger`, with or without angle brackets. Until now
  `kjarni generate` refused the model and `Summarizer` put its task text in
  the prompt, which gave `ˈbɑɹbɪkˌjudəˌɹaɪz` for `barbecued` where the
  model's answer is `ˈbɑɹbɪkˌjud`. The output matches transformers' greedy
  output on 16 words in 9 languages (#393).

- **MCP: `extract_entities` tool.** `kjarni mcp` pulls people, organisations,
  places and other names out of English text or a text file with
  `distilbert-ner` (PER, ORG, LOC, MISC). Returns each entity with its type,
  span, score and character offsets, plus a summary grouped by type. Long
  inputs are split (including unbroken runs such as CJK or long URLs) and
  recognised in batches of 32 so nothing past the model's ~512-token limit is
  dropped and a long document does not run as one giant batch (#187).

- **Indexes stay in step with their folders from every binding.**
  `kjarni_indexer_sync` in the C API, `Sync` in C#, `sync` in Python, `Sync`
  in Go and `sync` in C++ embed new files and files whose size or
  modification time changed, remove the chunks of files that are gone, and
  leave unchanged files alone; they create the index when there is none and
  return how many files were added, updated, removed and left unchanged.
  Until now only Rust and the MCP folder search could do this: `add` embeds
  every file it is given again and keeps deleted files in the index. In
  Python, `create` and `add` with a `cancel_token` but no `on_progress` no
  longer fail with a ctypes `ArgumentError` (#432).

- **Encoders no longer copy their f32 word-embedding table into memory.** On
  the CPU the table stays mapped from the safetensors file and only the rows
  for the tokens in a pass are read, so a large-vocabulary model such as
  bge-m3 (250,002 x 1024, about 1 GB) no longer holds a second copy. Output is
  bit-identical; the GPU path and quantised weights are unchanged. Thanks to
  @krisnaparahita (#150, #314).

- **Constrained JSON finishes within the token budget.** Under sampling, an
  unbounded number or string could run until `max_new_tokens` and leave the
  JSON unclosed. In the last quarter of the budget (4 to 32 tokens) a JSON
  constraint now keeps only the allowed tokens that go furthest towards
  finishing: closing strings, arrays and objects, and finishing members.
  Lark grammars are unchanged. The server still reports
  `finish_reason: "length"` when the budget stops an output (#422).

- **`.kjq` files load outside the browser.** A `.kjq` file (config,
  tokenizer and int8 weights in one file, `all-MiniLM-L6-v2` in 23 MB instead
  of 88 MB) now loads wherever a model folder does: `--model-path` in the CLI,
  `model_path` in Rust, the C API and Python, `modelPath` in C# and
  `WithModelPath` in Go. It is unpacked once into the model cache. Native
  builds read KJQ1 files, the format for encoders and classifiers; a
  block-quantised decoder file (KJQ8) is refused with a reason, and loads only
  in the browser build for now. `crates/kjarni-wasm/scripts/quantize_model.py`
  makes one (#418).

- **Where a model's parts run, from the C API and the bindings.** A mixture
  of experts such as `qwen3.5-35b-a3b` can now run on a 12 GB GPU from
  Python, C#, Go and C++: `cpu_moe` keeps the routed experts in RAM and runs
  them on the CPU, `n_cpu_moe` does that for the first N layers only, and
  `cpu_embeddings` keeps the token embedding table in RAM. They are fields at
  the end of `KjarniChatConfig`, keyword arguments in Python, constructor
  parameters in C#, `WithCPUMoE`, `WithNCPUMoE` and `WithCPUEmbeddings` in Go,
  and `ChatOptions` fields in C++, the same choices as the CLI's
  `--cpu-moe`, `--n-cpu-moe` and `--cpu-embeddings` (#424).
- **Repeatable sampling.** A seed makes sampled output repeat: the same seed,
  prompt, model and device give the same tokens. `seed` in Rust
  (`GenerationConfig::seed`, `seed()` on the chat and generator builders),
  the C API (`seed` at the end of `KjarniGenerationConfig`; -1 draws a fresh
  seed), Python, C# (also `ChatOptions.Seed` through `IChatClient`), Go, C++,
  `kjarni generate --seed`, and OpenAI's `seed` field on the server's
  `/v1/chat/completions` and `/v1/completions`. Speculative decoding samples
  from the same seeded generator. The CPU and GPU may still differ from each
  other, since their logits differ slightly (#421).

## 0.9.0

- **Search recordings by what is said in them.** `kjarni index create` and
  `index add` take `--audio`, and `search_folder` (MCP) and `FolderSearch`
  read recordings by default: audio files, and the sound of video files (mp3,
  wav, m4a, ogg, opus, flac, mp4, mov, mkv, webm and the rest the transcriber
  reads), are transcribed with whisper-small and their transcripts indexed in
  passages of at most 30 seconds. A hit names its time, such as
  `standup.mp3 at 12:41`, in `kjarni search` and in `search_folder`'s answer.
  `--transcription-model` picks another model, such as `qwen3-asr-0.6b` for
  its 30 languages. A recording is transcribed again only when it changes.
  `IndexerBuilder::audio` and `transcription_model` in Rust (#224).

- **Managing the model cache from the bindings.** An app that downloads its
  models on first run can now also show what is on disk and clean up. C#
  `Models`, Python `kjarni.models`, Go and C++ `kjarni::models` gain the
  cache folder in use and a way to set it for the process (`KJARNI_CACHE_DIR`
  set from .NET does not reach native code on Linux and macOS), a model's
  folder, its bytes on disk, whether it holds an interrupted download, delete,
  and import from a folder, for a machine with no connection. Delete and
  import refuse a model loaded in the process, with the new error code
  `KJARNI_ERROR_CODE_MODEL_IN_USE`. Turning automatic downloads off makes a
  constructor fail at once with `KJARNI_ERROR_CODE_MODEL_NOT_DOWNLOADED`
  rather than fetch gigabytes with no progress shown; explicit downloads still
  work. The same functions are in `kjarni::registry` for Rust. A sharded
  checkpoint now counts as downloaded only with every shard its index lists
  (#363).

- **CI fails a pull request that breaks the C API, the Go binding or the .NET
  packages.**
  `scripts/check_api_compat.py` compares `kjarni.h` and the Go binding's
  exported functions and types with the latest release: a function removed or
  changed, a struct field removed, renamed, retyped or reordered, or an enum
  value removed or renumbered fails; additions pass, and a field added at the
  end of a struct is reported. The `Kjarni` and `Kjarni.Extensions.AI`
  packages go through .NET's package validation against the last release on
  NuGet. A deliberate break passes with the `breaking` label and a Breaking
  entry in this file (#388).

- **Large f32 layers are faster from 2 to 511 input rows.** An f32 linear
  layer of 4M weights or more (16 MB) now uses the blocked kernel from the
  quantized prefill, reading its weights as they are, instead of the
  column-parallel tile, which streamed all of the input for each band of
  outputs. At Llama 3.2 1B's MLP shapes that is 1.8 to 4.7 times faster at 2
  to 256 rows; bge-m3 embeds 8 texts in 210 ms instead of 253 ms. MiniLM and
  BERT-base widths keep the tile (#400).

- **Phi-3.5 loads from GGUF** (`phi3.5-mini-instruct` with `--gguf`), on the
  CPU and the GPU. The loader maps Phi-3's fused `attn_qkv` and `ffn_up`,
  splits them by row range in quantized blocks (any dtype, on both devices),
  and reads LongRoPE's factor lists, which llama.cpp stores as tensors, along
  with the token ids and trained context from the file. Against llama.cpp on
  the same file every greedy token matches up to a near tie (#365).

- **Quantized prompts are 1.4 to 3 times faster on the CPU.** A GGUF
  model's prompt of 16 rows or more dequantized whole tiles of each weight
  into RAM and multiplied them with faer, which was slow for a few rows and
  for narrow layers. Each task now dequantizes a block of weight rows, `k` in
  slices that stay in cache, and multiplies it by its input rows with the
  blocked kernel BF16 got in 0.8.9, below 2048 rows. Whole prompts on an
  i7-13700: Qwen2.5-0.5B Q4_K_M 40 words 625 to 200 ms, 400 words 1,040 to
  650 ms; Llama 3.2 1B 2,040 to 1,485 ms; Llama 3.2 3B 5,890 to 4,120 ms;
  Qwen3.5-2B 3,160 to 2,195 ms. Against llama.cpp the log-probabilities after
  each prompt are as close as before (#401).

- **Qwen 3.5 reads images, on the CPU, from Rust.** The vision encoder of a
  multimodal Qwen 3.5 checkpoint loads with `Qwen3_5Vision::load`, an image
  becomes patches with `ImageProcessorConfig::preprocess_rgb8` (PIL's bicubic
  resize, as transformers' processor), and `Qwen3_5Model::forward_with_images`
  runs a prompt whose `<|image_pad|>` runs take the images' rows, with
  M-RoPE's time, height and width positions; tokens decoded after it continue
  past the image's positions. Against transformers 5.16 in f32: the patches,
  the encoder and merger outputs and every prompt token's logits of a tiny
  random model with two images, and Qwen3.5-0.8B's reply to a drawn red
  circle, "A red circle." The `qwen3_5_vision` example asks a question about
  an image file. Chat templates, the CLI, the server, GGUF `mmproj` files and
  the GPU come later (#201).

- **A mixture of experts' experts run on the GPU, all or some of them.**
  `--gpu` alone puts the whole model on the GPU when it fits, router and
  experts included. `--n-cpu-moe N` (`n_cpu_moe` in the load config) keeps
  the routed experts of the first N layers in RAM and the rest on the GPU, as
  llama.cpp's flag of that name does, for a model that almost fits. When the
  model does not fit, the error names the smallest N that does, and
  `--cpu-moe`. With `--cpu-moe` the shared expert now runs on the GPU too.
  Qwen3.5-35B-A3B Q4_K_M on an i7-13700 with an RTX A2000 (12 GB), decode
  tokens/s: `--cpu-moe` 10.8 to 12.0; `--n-cpu-moe 32` 13.5,
  `--n-cpu-moe 27` 15.1, `--n-cpu-moe 24` 15.9. A 900-token prompt's first
  token: `--cpu-moe` 20.4 s, `--n-cpu-moe 27` 15.3 s. Same greedy output.

- **The embedding table is loaded once.** Decoders and encoders on the GPU
  held the token embedding table twice: once in the pipeline, for the CPU
  path and a tied LM head, and once more in the GPU decoder or encoder.
  They now share the pipeline's copy, as the seq2seq models already did.
  Peak GPU memory, i7-13700 with an RTX A2000: bge-m3 4,748 to 2,867 MiB,
  Llama 3.2 1B (bf16) 3,936 to 2,935, Qwen3.5-0.8B 2,657 to 1,897,
  Qwen2.5-0.5B 1,804 to 1,284, Qwen3.5-2B (GGUF) 3,178 to 2,878,
  Qwen3.5-35B-A3B with `--cpu-moe` 3,791 to 3,533. bge-m3 on the CPU drops
  from 3,377 to 2,453 MiB of RAM. Same output and speed. GPT-2 loads its own
  way and still keeps two copies (#407).

- **Qwen 3.5 mixture-of-experts models on the GPU, with the experts in RAM.**
  Qwen3.5-35B-A3B's Q4_K_M file is 20.5 GB, most of it routed experts, of
  which each token uses eight. With `--gpu --cpu-moe` (`cpu_moe` in the load
  config), attention, the Gated DeltaNet layers and the norms run on the GPU,
  and the router, the routed experts and the shared expert run on the CPU
  between them, as llama.cpp's `--cpu-moe` does. On an i7-13700 with an RTX
  A2000 (12 GB), decode goes from 6.2 to 13.0 tokens/s, in about 4 GB of GPU
  memory, with the same greedy output as on the CPU; llama.cpp's Vulkan
  backend with the experts on the CPU does 16.3. The GPU memory check counts
  what each placement leaves on the GPU (#203).

- **Mixture-of-experts prefill is two to three times faster.** An expert sees
  a handful of tokens of a short prompt, too few for a matrix multiply, and
  the experts ran one after another, each inside its own parallel loop. Each
  expert's rows now run over all its tokens, with every expert used in one
  parallel pass, as single-token decode already did. Qwen3.5-35B-A3B Q4_K_M,
  a 700-token prompt: first token on the CPU from 22–34 s to 13 s, with the
  experts on the CPU and the rest on the GPU from 23–27 s to 12 s (#257).

- **`--cpu-embeddings` keeps the embedding table in RAM** when the rest of the
  model runs on the GPU (`offload_embeddings` in the load config, which
  Qwen 3.5 now follows). Tokens are looked up on the CPU and their rows copied
  over, for almost no speed, with the same output. Qwen 3.5 models only for now; other models refuse the
  flag. Both flags are on `generate`, `chat`, `agent`, `serve` and
  `daemon run`/`install`, and in the config file per model (part of #202).

- **Telegram and browser audio extensions.** `.oga` uses the existing Ogg
  decoder, and `.weba` uses the WebM decoder, so voice notes and audio-only
  browser recordings can be transcribed by file path or from bytes.

- **A cached chat turn on the CPU prefills only what is new, quickly.** With
  the prefix cache, a later turn prefills a few tokens after a long cached
  prefix, and attention for fewer than 128 new tokens took the path that
  copies the whole KV cache and expands it to every query head, so 20 new
  tokens after 400 cached cost more attention time than all 417 at once.
  Multi-token passes now take the streaming kernel whenever the context
  (cached plus new) is 128 tokens or more. A cached turn of a three-turn
  conversation, median of 7: Qwen2.5-0.5B 1.17s to 0.81s, Llama 3.2 1B 2.15s
  to 1.62s; the same tokens, and uncached generation unchanged. On the GPU,
  `prefill_at` now checks that the cache stands where the caller says and
  refuses prefix reuse on the legacy loop, as the CPU does. Part of #335.

- **BF16 models on the CPU prefill prompts up to 4095 tokens faster.** From 2
  to 4095 input rows (a cached turn's new tokens, a prompt, a batch of short
  texts), a BF16 linear layer now works in blocks of input rows and weights
  that stay in cache, converting each block of weights once and multiplying it
  into four rows at a time, with AVX2 and NEON kernels. Before, fewer than 16
  rows re-read every weight once per row, and 16 or more converted the weights
  to f32 tiles for a general matrix multiply that reached a third to half of
  the f32 speed at these sizes. Time to first token, median of 4 processes of
  7 runs: a 30-word prompt on Qwen2.5-0.5B 622 to 183 ms, Llama 3.2 1B 1.04 to
  0.40 s, Qwen3.5-0.8B 522 to 230 ms; a 400-word prompt 22 to 32% faster on
  each of them and Qwen2.5-1.5B; 800 words 7 to 9% faster; 1500 words level to
  5% faster. Qwen3-ASR is 9% faster. Output is the same token for token. f32
  and quantised (GGUF) models are unchanged (#385).

## 0.8.9

- **Token counting in the bindings.** `Chat.CountTokens` in C#,
  `count_tokens` in Python and C++, `CountTokens` in Go, and
  `kjarni_chat_count_tokens` in the C API say how many tokens a text takes
  for the model, as a prompt is encoded for generation, so an application
  can cut a long text into parts that fit `ContextSize` (#371).

- **Metadata filters from every binding.** A search from Python, C#, Go or
  C++ can now require several metadata pairs, accept any of several groups,
  exclude values and match several source patterns, as Rust's
  `MetadataFilter` already could: `filter={"must": {...}, "should": [...],
  "must_not": {...}, "sources": [...]}` in Python, `SearchFilter` in C# and
  Go, `MetadataFilter` in C++. The C API takes it as JSON in the new
  `KjarniSearchOptions::filter_json`, combined with `source_pattern` and
  `filter_key`/`filter_value`; invalid JSON or an unknown key is
  `InvalidConfig` rather than a filter that lets everything through. Rust
  gains `MetadataFilter::from_json` and `should`. Closes #381.

- **Opus, WebM and Matroska audio.** `.opus` (Opus in Ogg), `.webm`,
  `.mkv` and `.mka` files are transcribed, as voice notes, browser and
  meeting recordings and screen recorders write them, with Opus, Vorbis or
  AAC audio; in a video file the audio track is found even when the picture
  is the first track. Opus is decoded in Rust (`symphonia-opus`, which
  matches libopus on the fixtures to 6e-5), so it works in the browser
  build too, and the encoder's lead-in is trimmed so timestamps start where
  the speech does. `kjarni serve` recognises WebM uploads without a file
  name. Audio decoding moves to Symphonia 0.6, which also trims Ogg
  Vorbis's end padding.

- **Translation between English and French, Spanish or Chinese.**
  `opus-mt-en-fr`, `opus-mt-fr-en`, `opus-mt-en-es`, `opus-mt-es-en`,
  `opus-mt-en-zh` and `opus-mt-zh-en` join the registry, under kjarni-ai on
  Hugging Face. With no model named, the translator picks the pair's own
  model (`Translator(from: "fr", to: "en")` loads `opus-mt-fr-en`), and the
  warning for a pair without one lists the pairs that have one. English to
  Chinese writes Mandarin in simplified characters for `zh`; `cmn_Hant`,
  `yue_Hans` and `yue_Hant` ask for traditional characters or Cantonese.
  Each matches transformers word for word on the CPU and the GPU, with its
  own beam search and greedy (`tests/parity`). Closes #90.

- **Marian models whose config sets `extra_pos_embeddings` translate
  correctly.** opus-mt-es-en, en-es and zh-en (and other Opus-MT exports)
  carry `"extra_pos_embeddings": 65001`, a key transformers' Marian never
  reads. Kjarni took it as BART's position offset, so every position fell
  past the sinusoidal table and the output was unrelated text. Marian now
  ignores it.

- **A Whisper prompt no longer makes later windows skip speech.** The
  prompt went before every 30-second window, as OpenAI's
  `carry_initial_prompt` does, and on a window it didn't fit Whisper could
  drop a sentence: on `gettysburg_40s.mp3` with whisper-large-v3-turbo,
  "a new nation, conceived in liberty and dedicated to the proposition that
  all men are created equal". It now goes before the first window only, as
  transformers' long-form decoding puts it, so later windows decode as they
  would without one. `TranscriberBuilder::carry_prompt` and
  `kjarni transcribe --carry-prompt` keep the old behaviour (#377).

- **Whisper keeps a word spoken in the last second of a recording.** When
  speech ran right up to the end, as in a recording cut off mid-sentence,
  Whisper's last words could be missing: the leftover after a window's last
  timestamp was decoded again only when at least a second of it was left.
  At the end of the recording, where no later window would hear it, a
  quarter of a second is now enough (silence is still skipped), as
  transformers and OpenAI's transcribe decode it. The speech references
  have a clip cut mid-sentence, checked on the CPU and the GPU.

- **Mistral 7B and other GGUF files with an unusual vocabulary size load
  correctly.** A GGUF's vocabulary size was read from a metadata key
  llama.cpp's converter does not write, so it fell back to a fixed number:
  Mistral 7B v0.3's GGUF (32768 tokens, not 32000) failed with a shape
  error on its first token, and Phi-3.5's fallback was wrong too. The size
  now comes from the token embedding table.

- **Every chat and text-generation model in the registry checked against
  PyTorch and llama.cpp.** `registry_decoder_parity.rs` compares, through
  the generation path (prefill, then one token at a time with the KV cache),
  the token ids, the logits after the prompt and 32 greedy tokens for two
  plain texts and one chat conversation. Against transformers 5.25.1 in
  float32 (`tests/parity/decoders.py`): every model up to 9B on the CPU,
  within 4e-5 of the logits with every greedy token the same, and those that
  fit on the GPU, within 1.4e-4. Against llama.cpp on the same GGUF file
  (`tests/parity/llamacpp.py`): every GGUF in the registry, the 27B and the
  35B-A3B mixture of experts included, with greedy tokens the same up to
  near ties, as llama.cpp rounds activations to 8 bits. Phi-3.5's GGUF does
  not load yet (#365). A registry decoder without references fails a test
  that runs in CI.

- **`kjarni classify` handles multiple positional texts, `-`, and file paths.**
  Positional arguments are no longer joined into a single string: each text is
  classified in order, `-` reads stdin one text per line, and paths to existing
  files are read one text per line (for both fixed-label and zero-shot models,
  and all output formats). `kjarni rerank` and `kjarni embed` now also accept
  `-` for stdin (and file paths in `rerank`).

- **T5 runs on the GPU.** flan-t5-base, flan-t5-large and byt5-g2p (so
  `Translator` with them, summarisation and grapheme-to-phoneme) ran on the
  CPU only, and asking for the GPU was an error. The GPU encoder and decoder
  now take T5's relative position bias, RMSNorm, unscaled attention, heads
  narrower than the model (ByT5) and its gated-GELU feed-forward, and the GPU
  decode step no longer applies the decoder's final norm a second time.
  `registry_parity.rs` checks all three against transformers on the GPU, and
  `tiny_seq2seq.rs` checks the tiny T5's logits, greedy and beam search there.

- **CLIP image indexing on the GPU.** `kjarni image index --gpu`, and
  `ImageIndex::load_on_gpu` / `ClipVisionModel::from_dir_on_gpu` in Rust,
  run the vision tower's transformer blocks on the GPU; decoding and
  preprocessing stay on every CPU core, and a folder goes through in batches
  of 32. On one machine (24 cores) 400 photos index in 4.4 s instead of 7.5 s.
  The vectors match HuggingFace's as closely as the CPU's do
  (`clip_vision_parity.rs`), and match the CPU's when a folder is indexed
  (`clip_image_search.rs`). Search embeds the query with the text tower on
  the CPU, as it is a few words. Not yet in the bindings or the MCP server.

## 0.8.8

- **Whisper on a full GPU returns an error instead of panicking.** A GPU
  that ran out of memory while transcribing, after the model had loaded,
  ended the process with a wgpu validation error. The out-of-memory error is
  now kept, the commands that fail because of it are not fatal, the next
  readback returns `out of GPU memory while running the model`, and a buffer
  that failed to allocate is not handed out again; the device works again
  once memory is freed. This holds for every model on the GPU.

- **Every speech model in the registry checked against its reference.**
  `registry_speech_parity.rs` transcribes, through `Transcriber`, the clips
  `crates/kjarni/tests/parity/speech.py` gave to transformers 5.25.1 for
  whisper-small, whisper-large-v3, whisper-large-v3-turbo and both Qwen3-ASR
  models, on the CPU and the GPU, and the text must be the same. Whisper is
  compared with timestamps on, as Kjarni always decodes it; where Whisper
  ends a window early, transformers stops there and Kjarni transcribes the
  rest, so transformers' text must be where Kjarni's begins. Kyutai STT
  and Nemotron Diarization stay checked against moshi and transformers in
  their own tests. A registry speech model without a reference fails a test
  that runs in CI.

- **Every encoder and seq2seq model in the registry checked against PyTorch,
  on the CPU and the GPU.** `crates/kjarni/tests/parity/make.py` records, for
  all 22 models, what sentence-transformers or transformers 4.57.3 computes from
  the same kjarni-ai repository; `registry_parity.rs` compares Kjarni's task API
  with it: embeddings, logits and scores, reranking, zero-shot, entities and
  generated text, on mixed lengths, several languages and a text over 512
  tokens. A registry model without a reference fails a test that runs in CI.

- **BART reads its forced first and last tokens from `generation_config.json`.**
  transformers saves the forced BOS token only there, and reads it from there
  first; Kjarni read only `config.json`, so a BART saved by a current
  transformers generated without it and every token after differed. A config
  without `bos_token_id` now loads, with transformers' default of 0.

- **T5 reads its relative-position buckets from the config.** The number of
  buckets and the maximum distance were fixed at 32 and 128, the values every
  registry T5 uses; a T5 with others failed or computed the wrong bias.

- **Tiny BART, Marian and T5 checked against transformers.** Logits at every
  position and one token at a time through the cache, greedy decoding, and beam
  search with and without no-repeat n-grams, minimum length and early stopping;
  BART and Marian also on the GPU, in CI through lavapipe.

- **Zero-shot classification from every binding.** Labels given to a
  `Classifier` with a zero-shot model such as `minilm-zeroshot` are now the
  labels to choose from, any number of them. Before, they renamed the model's
  three inference outputs, so Python and C# gave wrong answers with three labels
  and refused any other number. Go gains `WithLabels` and `WithMultiLabel`, and
  C++ `ClassifierOptions::labels` and `multi_label`.
- **RoBERTa and DistilBERT sentence encoders saved by sentence-transformers
  load.** A bare `RobertaModel` or `DistilBertModel` names its tensors without
  the `roberta.` or `distilbert.` prefix; Kjarni required it, so models such as
  all-distilroberta-v1 failed to load from a folder.

- **Tiny encoders checked against transformers on every `cargo test`.** BERT,
  RoBERTa, XLM-RoBERTa, DistilBERT and MPNet (every hidden state, mean and CLS
  pooling), a cross-encoder, RoBERTa and DistilBERT classifiers, and BERT and
  DistilBERT token classifiers, on mixed-length batches and one over 1,000
  tokens.

- **GPU checks in CI.** A new job runs every tiny model on the GPU code path
  through lavapipe, Mesa's Vulkan driver on the CPU. `CONTRIBUTING.md`
  describes the tiny models, the tolerances and how to add one.

- **`test-everything.sh` lists skipped tests.** A test that cannot run here
  prints `skipping:` and passes; the summary now lists those lines. The C# and
  C++ stages use the library just built, following `CARGO_TARGET_DIR`.
- **Models download from the kjarni-ai organization on Hugging Face.** Every
  registry model now comes from a kjarni-ai copy of its original, byte for
  byte, so a model keeps working if its upstream repository moves or
  disappears. Models already downloaded stay where they are and are not
  downloaded again.
- **Phi-3.5 on the GPU past 4,096 tokens.** A pass that reaches beyond the
  context Phi-3.5 was trained on uses LongRoPE's long factors, as transformers
  does. The CPU did; the GPU kept the short factors, so its logits drifted
  from transformers' once a conversation passed 4,096 tokens.
- **GPT-2 checkpoints saved by transformers load.** `save_pretrained` names
  the tensors `transformer.wte.weight` and so on and writes the context length
  only as `n_positions`; Kjarni read neither, so a fine-tuned GPT-2 would not
  load.
- **Tiny Llama, Qwen2 and GPT-2 checkpoints in the tests.** Each is checked
  against transformers on every `cargo test`: logits and greedy decoding
  through the KV cache, as Mistral, Phi-3 and Qwen3.5 already were. The same
  checks run on the GPU with `--include-ignored`.
- **`kjarni similarity` takes every embedding model.** It refused MPNet and
  NomicBERT models (`mpnet-base-v2`, `nomic-embed-text`) as "not an encoder";
  it now accepts the same models as `Embedder`, with the same scores.
- **Speakers and word times from `kjarni serve`.** `/v1/audio/transcriptions`
  takes `speakers` and `max_speakers`, and `timestamp_granularities[]=word`
  adds `words` to `verbose_json` as OpenAI's API does, with each word's speaker
  and probability. One speaker model serves every transcriber.
  `Transcriber::with_speakers` and `with_word_timestamps` set both for one job,
  and `Diarizer` loads the speaker model to share.
- **A prompt for names and terms.** `.prompt(text)` on the transcriber
  builder, `kjarni transcribe --prompt`, and `prompt` in every binding and in
  `kjarni serve`'s `/v1/audio/transcriptions` give the model text to expect,
  such as names spelled as they should be written. Whisper reads it after
  `<|startofprev|>` before each 30-second window, as OpenAI's transcribe does
  with `initial_prompt` and `carry_initial_prompt`; Qwen3-ASR reads it as its
  context.
- **At most this many speakers.** `.max_speakers(n)`, `--max-speakers` and
  `max_speakers` in the bindings keep the `n` voices heard longest, for a
  recording known to have that few; the words of the others go to whoever is
  heard nearest them.
- **How sure Whisper was of each word.** Timed words carry a `probability`,
  0 to 1: the mean probability of the word's tokens, as OpenAI's transcribe
  gives it. In C it is -1 where a model gives none, as Kyutai.
  `KjarniTranscriberConfig` gained `prompt` and `max_speakers`, so code that
  builds it by hand must be recompiled against the new header;
  `KjarniTranscriptionWord` keeps its size and layout.
- **Windows on ARM.** Releases ship `kjarni-aarch64-windows.zip`, built and
  tested on an ARM runner, and the NuGet package and Python wheels carry it
  for `win-arm64`. CI now transcribes through the C# binding on Windows, x64
  and ARM, with the DLL each build ships.

## 0.8.7

- **Who speaks when: NVIDIA's Nemotron 3 Diarization.** `nemotron-diarization`
  in the registry, and `NemotronDiarizer` in `kjarni-models`, give 16 kHz
  audio a probability per speaker every 10 ms and turn it into segments, for
  up to eight speakers numbered in the order they first speak. Its speaker
  cache carries each speaker from one 27-second chunk to the next, so a
  recording of any length keeps one label per person. The probabilities
  match transformers to 0.002 on a two-speaker test clip, and on four AMI
  meetings (93 minutes) the error rate and the share of words given the
  right speaker are the same as transformers' to a tenth of a percent.
  On a desktop CPU an hour of audio takes a minute or two.
- **Who said each word.** `.speakers(true)` on the transcriber builder, and
  `kjarni transcribe --speakers`, label each word and segment with its
  speaker, numbered from 0 in the order they are first heard, and split a
  segment where its speaker changes. The text output gives one paragraph per
  turn (`Speaker 1: ...`), SRT cues start with `Speaker 1: ` and WebVTT cues
  use its voice tag, `<v Speaker 1>`. On three AMI meetings 88 to 97% of
  Whisper's words get the right speaker, against 86 to 97% when each Whisper
  segment gets one speaker. On a desktop CPU it adds 20 to 25% to a
  transcription's time.
- **Whisper large-v3 turbo.** `whisper-large-v3-turbo` (or `turbo`) is
  large-v3's encoder with a 4-layer decoder: 1.6 GB instead of 3.1. On a
  test clip its text is transformers' word for word, on the CPU and the GPU,
  and its word times come from its own alignment heads. On one desktop it
  transcribed 14 minutes of a meeting, word times included, at 9.4 times
  real time on the GPU and 4 times on the CPU, against 6.9 for whisper-small
  on the CPU.
- **Fixed: Whisper wrote sound effects as words.** Kjarni let Whisper pick
  the symbols every `generation_config.json` suppresses (`*`, `[`, `♪` and
  some 80 more), and a blank or the end as the first token without
  timestamps. On the noise opening an AMI meeting, whisper-large-v3-turbo
  wrote "\*Squeak\*" over 28 seconds where transformers hears "The
  microphone is supposed to be to your right"; across the 14-minute meeting
  15 of its segments were "\*Squeak\*", and now none are. The list is found
  from the tokenizer as OpenAI's code finds it, and matches the
  generation configs of whisper-small and large-v3.
- **Fixed: Whisper on a GPU could hang inside async code.** Each decoded
  token takes the GPU pool's tokio lock; called from a tokio task, as
  `kjarni transcribe --gpu --timestamps` does, the task's cooperative budget
  ran out after about 128 tokens and the lock spun at 100% of a core for
  good. Two minutes of audio never finished; they now take 15 seconds.
- **Model downloads with progress, for a first-run screen.** C#
  `Models.DownloadAsync(name, progress, cancellationToken)`, with
  `Models.IsDownloaded` and `Models.DownloadBytes` for the bar's total;
  Python `kjarni.models.download(name, on_progress=..., cancel=...)`; Go
  `DownloadModel(ctx, name, onProgress)`; C++ `kjarni::models::download`; and
  `kjarni_model_download`, `kjarni_model_is_downloaded` and
  `kjarni_model_download_bytes` in C. Progress comes about every megabyte. A
  cancel keeps what arrived, and the next download resumes from it. In Rust,
  `registry::download_model_watched` takes a `DownloadWatch`.
- **Fixed: a model without a tokenizer never counted as downloaded.**
  `is_downloaded` asked every model for a tokenizer, so the diarizer showed as
  missing however often it was fetched.
- **Progress and cancel for transcription.** A long transcription can show
  where it is and be stopped. C# has
  `TranscribeFileAsync(path, progress, cancellationToken)`, Python
  `transcribe_file(path, on_progress=..., cancel=CancelToken())`, Go
  `TranscribeFileContext(ctx, path, onProgress)`, C++ `transcribe_file(path,
  on_progress, stop_token)`, and Rust `Transcriber::transcribe_file_with` with a
  `TranscribeControl`. The C API adds `kjarni_transcriber_transcribe_file_with`
  and `_pcm_with`. Progress names the stage (loading, encoding, decoding,
  stitching, finding speakers) and how far it is through it. A cancel stops
  Whisper within a token, about a quarter of a second, and the diarizer at its
  next chunk; the transcriber can be used again straight away. An exception or
  panic in a progress handler stops the work and is raised to the caller.
- **Speakers and word times in every binding.** C#
  (`new Transcriber(speakers: true)`), Python (`Transcriber(speakers=True)`),
  Go (`WithSpeakers(true)`), C++ (`.speakers = true`) and the C API
  (`KjarniTranscriberConfig.speakers`) give each segment and word a speaker,
  and `word_timestamps` gives segments their words. In C the transcript's
  `words` array lists every word with the index of its segment, and segments
  have `speaker`, -1 for none. Subtitles from the bindings name each cue's
  speaker. `KjarniTranscriptionSegment`, `KjarniTranscription` and
  `KjarniTranscriberConfig` gained fields, so code that builds them by hand
  must be recompiled against the new header.
- **Word timestamps for Whisper.** `.word_timestamps(true)` gives each
  segment its words, with a start and an end, the way OpenAI's transcribe
  finds them: from the cross-attention of the decoder heads that follow the
  audio, aligned to the tokens by dynamic time warping. On a test clip all 53
  words match transformers' token timestamps to the hundredth of a second.
  They take about 10% more time, on the CPU and the GPU alike: the GPU reads
  the heads' attention in one pass over each batch of windows, and lands
  within 0.015 s of transformers on the same clip. Kyutai's
  words come with their start times; Qwen3-ASR does not time its words.
- **ByT5 on the CPU.** `byt5-g2p` in the registry converts spelling to
  pronunciation (grapheme to phoneme) in about 100 languages, and a ByT5
  checkpoint loads from a model folder with its byte tokenizer. T5 attention
  whose heads add up to less than the model's width, as ByT5's do, works on
  the CPU; on the GPU it is refused with an error.

## 0.8.6

- **Qwen 3.5 drafts for itself.** Qwen 3.5 checkpoints carry a
  multi-token-prediction head, one extra layer trained to predict the token
  after next from the model's hidden state. `--draft mtp` on `kjarni
  generate` and `kjarni chat`, `.multi_token_prediction(n)` on the Rust
  generator and chat builders, and `SpeculationParams::multi_token_prediction`
  load it and use it for speculative decoding with no second model, on the
  CPU and the GPU. The output is the same as without it, greedy or sampled.
  On one machine's CPU it made Qwen3.5-4B 1.25 to 1.54 times faster at depth
  2 to 3; on 0.8B, where the 248k-word output layer is a third of the model,
  each draft costs too much to pay off. On the GPU it is not yet faster, like
  every speculative mode there: a pass over a few tokens costs nearly as much
  per token as one over a single token. A GGUF file has no head, so `--gguf`
  with `--draft mtp` is refused.
- **Speculative decoding on Qwen 3.5.** Prompt lookup and the head now work
  on Qwen 3.5's hybrid cache: a verify pass keeps the recurrent state after
  each of its last positions, so rejected tokens are cut back exactly, on the
  CPU and the GPU.
- **Go: remove files from an index, and subtitles from the C API.**
  `kjarni.RemoveFromIndex(indexPath, paths)` drops the chunks of the given
  files, or of every file under the given folders, without loading a model,
  as the other bindings do. `Transcript.ToSRT` and `ToVTT` call
  `kjarni_transcription_srt` and `_vtt`, so a transcript with no segments
  gets the same single cue in Go as in Python, C# and C++.
- **Whisper in the browser.** `kjarni-wasm` has `WasmTranscriber`: load a Whisper
  `.kjq`, then `transcribe(samples, language, translate, timestamps)` on 16 kHz
  mono samples, or `transcribe_with_progress` with a callback per 30-second
  window. It returns the text, the language and timed segments, and for the same
  weights it is the transcript the native library writes. `decode_audio_file`
  reads WAV, MP3, FLAC and OGG Vorbis into those samples. `quantize_model.py
  --format f32` packs a model unquantized; whisper-tiny and base run at 4x and
  2x real time in Chromium, and whisper-small, packed as `kjq8`, at half real
  time. `examples/transcribe.html` transcribes a dropped file in a worker. In
  Rust, `WhisperModel::transcribe_samples` does a whole recording the way the
  `Transcriber` does, and `WhisperModel::from_kjq` loads from a `.kjq`.
- **Fixed:** an encoder with quantized attention weights and a hidden size of
  512 or less, such as whisper-tiny from a `kjq8` file, panicked while loading.
- **Live transcription in `kjarni serve`.** `/v1/audio/live` is a WebSocket:
  the client sends mono 16-bit or float samples at any `sample_rate`, and
  each word comes back as JSON as soon as it is heard, with its start time;
  `{"type":"finish"}` ends it. Clients share one `kyutai-stt-1b-en-fr`,
  stepped together; `--live-streams N` (default 4) sets how many a GPU takes
  at once. On an RTX A2000, four clients speaking at once each get their
  words about 0.7 s after they are said, the same as one alone.
- **Kyutai jobs no longer interrupt each other.** Every live session and
  every file on a Kyutai transcriber is a stream of its own, stepped
  together with the rest, so a file transcribed during a live session no
  longer ends it. `TranscriberBuilder::max_streams` sets how many streams a
  GPU model has room for (default 1); a file waits for a free one, and a
  live session started when all are in use is an error.
- **Many live Kyutai streams on one model.** In Rust,
  `kjarni_models::models::kyutai_stt::KyutaiModel` is a loaded model shared
  by any number of streams: `stream()` starts one, and `push_batch` adds
  audio to many at once. Mimi's convolutions run per stream on the CPU's
  cores, its transformer and the language model once for all of them, so a
  step reads the weights once however many streams it carries. Each stream
  gets exactly the words and times it gets alone. On the GPU,
  `KyutaiOptions::max_streams` sets how many streams the model keeps room
  for, each about 200 MB of keys and values for `stt-1b-en_fr`; a stream
  gives its room back when dropped. `KyutaiStt` keeps its API, as one stream
  on its own model. The `kyutai_streams` example measures how many streams
  a machine keeps up with in real time.
- **M4A, MP4 and AAC audio.** Phone recordings and video files transcribe
  without converting them first: `.m4a`, `.mp4`, `.m4b` and `.mov` are read
  for their AAC audio, and `.aac` as a raw ADTS stream, in `Transcriber`,
  `kjarni transcribe`, `kjarni serve` (which also recognises them from their
  first bytes) and the bindings. AAC-LC only. The encoder's lead-in is not
  trimmed, so times from an AAC file run about 23 ms late.
- **Live speech to text from the microphone.** `kjarni listen` transcribes the
  microphone with `kyutai-stt-1b-en-fr`, printing each word about half a
  second after it is spoken and a sentence to a line, until Ctrl-C. `--gpu`,
  `--language` and `--device` work as elsewhere; on the CPU it says so if it
  falls behind the speech. On Linux it records through ALSA's `default`
  device, which PipeWire and PulseAudio serve, loading `libasound` only when
  it starts, so the binary still needs no audio libraries; on macOS and
  Windows it uses CoreAudio and WASAPI. In Rust, `Transcriber::live(rate)`
  returns a `LiveTranscription`: `push` mono samples at any rate, any number
  at a time, and get the words they complete, each with its start time; then
  `finish`. Whisper and Qwen3-ASR, which hear a whole piece before writing,
  are refused with a message naming the streaming model.
- **Live transcription in C, Python, C#, C++ and Go.** The host records the
  microphone and pushes samples; words come back as they are heard.
  `kjarni_transcriber_live` starts a session at the host's sample rate,
  `kjarni_live_push` and `kjarni_live_finish` return `KjarniLiveWords` (text
  and start time), freed with `kjarni_live_words_free`. Python
  `Transcriber.live(rate)` gives a `LiveTranscription` with `push` and
  `finish`, usable with `with`; C# `Transcriber.Live(rate)` with
  `Push(ReadOnlySpan<float>)`; C++ `Transcriber::live(rate)`; Go
  `Transcriber.Live(rate)`. A session keeps the model, so the transcriber can
  be closed first.
- **Remove files from an index through the bindings.** `kjarni_index_remove`
  in the C API, `Indexer.remove(index_path, paths)` in Python,
  `Indexer.Remove` in C# and `kjarni::Indexer::remove` in C++ drop the chunks
  of the given files, or of every file under the given folders, and return how
  many. The files need not still exist, and no model is loaded.
- **Parallel transcriptions on the GPU no longer crash.** Two transcriptions
  at once on one Qwen3-ASR or Whisper model on the GPU, such as two requests
  to `kjarni serve --gpu`, failed in wgpu: both copied their logits into one
  staging buffer while it was mapped. The buffer is now held from the copy
  until it is read back, so the jobs take turns at that point and each gets
  the transcript it would alone. On an RTX A2000, Qwen3-ASR-0.6B transcribes
  at the same 16 to 17 times real time with one job or eight.
- **Subtitles from a whole transcript in the C API.**
  `kjarni_transcription_srt` and `kjarni_transcription_vtt` take a
  `KjarniTranscription` and format it, making one cue from the whole text when
  it has no segments. `to_srt`/`to_vtt` on a transcript in Python, C# and C++
  call them instead of each keeping its own copy of that fallback, so the
  bindings can't drift apart. The segment-list functions stay.
- **`kjarni serve` takes decimal sampling values.** A chat or completion
  request with `temperature`, `top_p`, `min_p` or `repetition_penalty` set to
  a decimal such as `0.1` was refused with 400, "invalid type: map, expected
  f32"; only whole numbers got through. They are read as numbers now, with or
  without a schema.

## 0.8.5

- **Qwen3-ASR and Qwen 2.5 download from the kjarni-ai organisation.**
  `qwen3-asr-0.6b`, `qwen3-asr-1.7b`, `qwen2.5-0.5b-instruct` and
  `qwen2.5-1.5b-instruct` come from unchanged copies under
  huggingface.co/kjarni-ai, with cards showing each binding; the 2.5 models'
  GGUF sits beside the safetensors in one repo. Models already downloaded stay
  where they are and are not fetched again.
- **Kyutai streaming speech to text.** `kyutai-stt-1b-en-fr`, Kyutai's
  `stt-1b-en_fr`, hears English and French and writes each word half a second
  after it is spoken, with the time it started. Through `Transcriber`,
  `kjarni transcribe -m kyutai-stt-1b-en-fr`, `kjarni serve` and the bindings,
  on the CPU or the GPU. Mimi's encoder, its quantizer and Kyutai's language
  model are implemented as Kyutai's `moshi` runs them: on the Kennedy clip the
  transcript is moshi's word for word, every frame's semantic code is moshi's,
  and the first step's logits match. The model downloads from
  `kjarni-ai/stt-1b-en_fr`, Kyutai's files unchanged. Kyutai models that read
  Mimi's continuous latent, such as Miðeind's `kyutai-stt-1b-is-en`
  (Icelandic speech to English text), load from a folder with `model_path`,
  laid out as Kyutai's server reads it (`config-moshi-server.toml`); a folder
  with Kyutai's `config.json` loads the same way. `language` takes one of the
  languages the model's files name, and translation is refused.
- **Qwen3-ASR runs on the GPU.** `--gpu`, and `Device::Wgpu` in every
  binding, now load both the audio encoder and the decoder on the GPU instead
  of refusing. The transcripts are the CPU's on the test clips for 0.6B and
  1.7B. A 40-second clip with 0.6B takes 1.8 s instead of 11 s on the machine
  it was measured on.
- **MCP: subtitles.** `transcribe` takes `format`: `text` (the default), `srt`
  or `vtt`. A new `write_subtitles` tool writes the subtitles to a file, by
  default next to the audio as `.srt` or `.vtt`, and returns only the path, so a
  long recording costs nothing in the conversation. It refuses to replace an
  existing file unless `overwrite` is true.
- **Summarizing a long text reads all of it.** `Summarizer::summarize`, and so
  `kjarni summarize` and every binding, cut the input at the model's 1,024
  tokens without saying so. A longer text is now split at paragraphs, then
  sentences, and each part is summarised in order; the summaries are joined by
  blank lines. `summarize_parts` returns them as a list and `split_input` the
  parts. `stream` refuses a text it would have cut, with `InputTooLong`, and
  `kjarni summarize` streams each part in turn and says how many there are.
- **`kjarni summarize` and `kjarni translate` take their input positionally**,
  as the README showed (`kjarni summarize article.txt`); `-i` still works.
- **PDFs are read.** The indexer, `kjarni index`, the MCP `search_folder` and
  `summarize` tools, and the CLI commands that take a file, such as
  `kjarni summarize paper.pdf`, read the text layer of a PDF, page by page,
  with the pure-Rust `pdf-extract`. Each chunk records its page, and search
  results show it ("paper.pdf, page 12"). Words hyphenated across lines are
  joined and ligatures spelled out. A scanned PDF with no text layer, a
  password-protected one, or one whose fonts cannot be decoded is skipped with
  a message saying which. PDFs may be up to 100 MB, whatever the limit for
  text files. Native builds only; the WASM build is unchanged.

## 0.8.4

- **The CLI's VRAM check uses the loader's own rule.** It asked for the
  weights plus half again, which refused full-precision Qwen 3.5 4B on a 12 GB
  card where it loads and runs. It now asks for what the loader reserves
  (weights plus a fifth, plus its working memory); the context is sized to
  whatever is left.
- **Running out of VRAM while loading is an error.** wgpu ended the process on
  any device error, so a model too large for the GPU took the program with it.
  Out-of-memory during a weight upload now returns an error suggesting a
  quantized model or the CPU, and the GPU stays usable.
- **MCP: `summarize` tool.** `kjarni mcp` condenses a text or a text file
  locally with distilbart-cnn or bart-large-cnn. A text longer than the model
  reads is split at paragraph and sentence boundaries and summarised part by
  part, up to 16 parts, and the result says so. `Summarizer` gains
  `count_tokens` and `max_input_tokens`.
- **Indexing progress shows the document total.** Embedding progress now
  reports `current/total` instead of `current/0`.
- **kjarni-wasm loads from a CDN.** `Kjarni.load` imported from jsDelivr failed
  with "Failed to construct 'Worker'", because browsers refuse a worker script
  from another origin. The wrapper now starts it through a same-origin module
  that imports it. Bundled builds are unchanged.
- **T5 configs with both `feed_forward_proj` and `dense_act_fn` load.**
  transformers writes both keys when it saves a T5 model, and such configs
  failed with "duplicate field `feed_forward_proj`".
- **Seq2seq `max_length` counts the decoder start token**, as in transformers.
  Output that runs to the limit is one token shorter and matches transformers.
- **Registry downloads use `HF_ENDPOINT`.** Models named by their short name,
  such as `qwen3.5-4b` or `whisper-small`, download from a Hugging Face mirror
  when `HF_ENDPOINT` is set, for example `HF_ENDPOINT=https://hf-mirror.com`
  where huggingface.co is blocked. Models fetched by Hub address already did.
- **Allocation tracing is opt-in.** The tracing allocator is no longer
  installed by default; enable the `alloc-stats` feature for allocation counts.
- **A context size per model and device, and `--context`.** `kjarni agent`,
  `kjarni chat` and `kjarni daemon run` work within a context chosen from the
  model's limit, the KV cache that fits in free GPU memory, and how much the
  device can process again within a minute (two on the CPU); never under 4,096
  tokens. It is printed at start, for example 12,288 tokens for Qwen 3.5 9B on
  an RTX A2000 and 4,096 on the CPU, where the agent used 16,384 everywhere.
  `--context N` sets it, with a warning when it may not fit. `chat` leaves the
  oldest turns out of the prompt past it. In Rust: `ChatBuilder::context_tokens`,
  `Chat::context` and `kjarni::context`.
- **Faster decoding at long context on the GPU.** Attention for each new token
  splits the keys into fewer, longer chunks as the context grows and keeps
  more memory reads in flight, about twice as fast at 8k to 32k tokens. Qwen
  3.5 9B at 32k tokens generates a token in 40 ms instead of 49 ms.
- **MCP: `list_indexes` and `forget_folder`.** `kjarni mcp` lists the folders
  `search_folder` has indexed, with passages, size, model and last update, and
  deletes a folder's index (never its files), for example after a move.
  `FolderSearch::indexes` and `FolderSearch::forget` do the same in Rust.
- **Qwen3-ASR collapses loops.** When greedy decoding repeats a character or a
  short phrase 20 times or more, as it can on long or noisy audio, the
  transcript keeps one copy, as Qwen's reference implementation and
  transformers do.
- **Clearer MCP tool descriptions.** Each tool of `kjarni mcp` says what it
  returns and which tool to use instead, every parameter is described, and
  `classify` explains its six models.

## 0.8.3

- **Long prompts on the GPU.** Prompt attention no longer holds the full matrix
  of scores in GPU memory, so GPU memory no longer grows with the prompt, and
  prompts that ran out of memory before now run: Qwen 3.5 9B takes 66,000-token
  prompts on a 12 GB card. A Q4_K embedding table stays packed on the GPU, which
  saves 1.4 GB on Qwen 3.5 9B, and its rows are exactly those the CPU reads.
- **Prompt attention on tensor cores.** With quantised weights on a GPU with
  tensor cores, prompt attention runs on them over the F16 KV cache.
  `KJARNI_GPU_EXACT=1` and float weights keep the f32 kernel.
- **Qwen3-ASR speech recognition.** `qwen3-asr-0.6b` and `qwen3-asr-1.7b`
  transcribe 30 languages and name the one they hear, through `Transcriber`,
  `kjarni transcribe -m qwen3-asr-0.6b`, `kjarni serve` and the bindings. On the
  test clips the transcripts are word for word those of transformers. A long
  recording is heard in pieces of up to a minute, cut where it is quietest.
  The model does not time its words, so with timestamps on, the pieces are
  15 seconds at most and each is a segment. It transcribes but does not
  translate, and runs on the CPU only for now. Folders from the Hugging Face
  `-hf` repositories load with `model_path`. In Rust, `Qwen3_5Model` also reads
  the dense Qwen 3 decoder it is built on.
- **Document IDs stay the same when the index changes.** A document's ID used
  to be its position, so removing a file or merging segments renumbered the
  documents after it, and an ID saved from an earlier search could point to a
  different document. IDs are now assigned once and never reused. Indexes now
  use format 3; earlier indexes must be rebuilt.
- **Subtitle output (`srt` and `vtt`).** Added `--format srt` and `--format vtt` to
  `kjarni transcribe`, `segments_to_srt` / `segments_to_vtt` and `TranscriptionResult::to_srt`
  / `to_vtt` in Rust, `kjarni_transcription_to_srt` / `kjarni_transcription_to_vtt` in the
  C ABI, and thin SRT/VTT wrappers in the Python, C#, Go, and C++ bindings.
  Long segments are wrapped on word boundaries at 42 characters per line and at most
  2 lines per cue across CLI, HTTP (`/v1/audio/transcriptions`), and all language bindings.
- **Llama models download without a Hugging Face token.** `llama3.2-1b-instruct`,
  `llama3.2-3b-instruct` and `llama3.1-8b-instruct` came from Meta's gated
  repositories, so they failed with HTTP 401 unless you had accepted Meta's
  licence and set `HF_TOKEN`. They now download from copies in the kjarni-ai
  organisation on Hugging Face, with the same files and Meta's licence. A copy
  you already downloaded is used as it is.
- **Models download from the kjarni-ai organisation.** `bge-m3`, `toxic-bert`,
  `roberta-sentiment`, `bert-sentiment-multilingual` and `distilbart-cnn` download
  from kjarni-ai on Hugging Face, each with a model card, its original licence and
  credit. The files are unchanged, and models already downloaded stay where they
  are.
- **`kjarni chat` prints only the replies when input is piped.** With input from
  a pipe or a file it printed a `> ` prompt and a blank line around every reply,
  so `echo "..." | kjarni chat -q` output had to be cleaned up. It now prints
  each reply on its own line; typing in a terminal is unchanged.
- **JSON schemas and forced tool calls.** `kjarni serve` takes
  `response_format` `json_object` and `json_schema`, and `tool_choice`
  `required` or a named function. These were refused before, since nothing
  guaranteed the output. Now the logits are masked at every step so the model
  can only write text that matches: the JSON parses and follows its schema,
  and a forced call names the tool and has arguments of the declared types,
  in Qwen 3.5's XML or the JSON-in-`<tool_call>` format. A model that thinks
  first reasons freely and then writes the constrained part. In Rust, set
  `GenerationOverrides::constraint` to an `OutputConstraint` (a JSON schema,
  any JSON object, or a Lark grammar), and `tool_call_constraint` builds the
  one for a tool call. The grammar engine is
  [llguidance](https://github.com/guidance-ai/llguidance).

- **`kjarni daemon run --max-tokens`.** Sets the most tokens one reply may
  use, 4,096 by default, for the starting model and every model it switches to.
- **CLI fixes.** `kjarni chat --think` leaves a blank line between the
  reasoning and the answer; a reply that reaches `--max-tokens` ends with a
  notice; a command piped into `head` ends quietly instead of printing "Broken
  pipe". `kjarni inspect` on a model whose download didn't finish says it isn't
  downloaded instead of printing an empty listing.
- **Go: a clear error on platforms without a library.** On linux/arm64 and
  macOS the module returns "unsupported platform" when it loads, instead of
  failing to load the x86-64 library.

## 0.8.2

- **Longer prompts fit on the GPU.** Memory freed after a long prompt stayed
  reserved around the cache's smaller buffers, so a long prompt held gigabytes
  it no longer used: Qwen3.5-9B ran out of a 12 GB card at 8,192 tokens. It
  now runs that prompt with a peak of 11 GB, and smaller models use less GPU
  memory as well, at the same speed.
- **Kjarni moved to the kjarni-ai organisation on GitHub.** The Go module is
  now `github.com/kjarni-ai/kjarni-go`: change the import path to upgrade.
  Old links to `olafurjohannsson/kjarni` redirect.
- **Models from a folder answer instead of reasoning forever.** A model loaded
  with `--model-path` uses its own chat template, and Qwen's thinks unless told
  not to; Kjarni now tells it, so thinking is off unless asked for, as with
  registry models.
- **Thinking in the daemon and the agent.** The web UI's settings turn
  reasoning before answering on and off, and the reply shows it folded while
  it streams. `kjarni daemon run --think` and `kjarni agent --think` turn it on
  from the command line.
- **`kjarni daemon run --model-path`** runs a local GGUF or model folder.
- **`kjarni chat` replies run to 4,096 tokens** by default, up from 512.

## 0.8.1

- **Faster prompts on the GPU for quantised models.** Q4_K, Q5_K, Q6_K and
  Q8_0 models read the prompt on the GPU's tensor cores in f16, as llama.cpp
  does: on an RTX A2000, a 512-token prompt runs 1.8–1.9x faster (Qwen2.5-0.5B
  2576 tokens/s, Llama 3.2 1B 1313, Qwen3.5-4B 436) and a 4096-token one
  1.1–1.4x. Quantised models also keep their KV cache in f16 on the GPU.
  `KJARNI_GPU_EXACT=1` turns both off, for output that matches the CPU.
  Models with f32, f16 or bf16 weights are unchanged.
- **GPU memory is freed with the model.** A GPU context and the buffers it
  reused held on to each other, so dropping a model on the GPU kept its memory
  until the process exited.
- **Q5_K and Q6_K linear layers move to the GPU.** A Q5_K layer was refused
  and a Q6_K layer gave NaN when moved on its own.
- **wgpu 30.**
- **Long prompts on the GPU.** A prompt that added thousands of tokens at once,
  such as a large tool result in the agent, could stop the daemon with "Buffer
  binding exceeds max_storage_buffer_binding_size": the attention scores for
  the whole prompt did not fit in one buffer. They are now computed a slice of
  the prompt at a time, with the same result. A long prompt also goes to the
  GPU 512 tokens at a time, so it no longer stops with "timed out after
  30 s": 7,000 tokens on Qwen3.5-4B take about two minutes on an RTX A2000.
- **A failing model no longer leaves a conversation stuck.** If the model
  panics during a turn, the turn ends with an error saying why, and the
  conversation takes the next message.

## 0.8.0

- **Whisper no longer drops speech after a window that ends early.** When
  Whisper finished a 30-second window before its end, the speech after the
  last segment was skipped. That part is now transcribed again on its own,
  in files and in streaming, unless it is silence.
- **Send a message while Kjarni works.** It waits above the message box as
  "next step", and the agent reads it before its next step, after the results
  of the calls it made, so "only the first item" or "answer in Icelandic"
  steers a turn already running. A message that arrives as the answer is
  written gets an answer of its own in the same turn. Stopping the turn
  puts the unread messages back in the message box. In the API, a message
  sent mid-turn returns `{"queued": true}` instead of 409, with a `queued`
  event, then a `user` event when the agent reads it. In the library,
  `AgentEvents::interjections`.
- **Sign another device in with a code.** Settings has an "Other devices"
  section with the addresses the daemon answers to (such as its Tailscale
  name) and a button that shows an eight-digit code. Typed on the other
  device's sign-in page, it signs that browser in once, within two minutes;
  ten wrong codes cancel the pending ones. The token file still works. Also
  `POST /api/device-code`, and `POST /login` with `{"code"}`.
- **A context meter.** A small bar above the message box shows how full the
  conversation's context is; opened, it says how many tokens of how many,
  with a button to summarize the earlier messages now instead of waiting.
  Also `POST /api/conversations/{id}/compact`, a `context` event after each
  turn, and `context` in `GET /api/conversations/{id}`. In the library,
  `Agent::context_usage` and `Agent::compact`.
- **Decline a call and say what to do instead.** Declining in the web UI now
  asks "What should Kjarni do instead?"; the answer goes to the model with the
  decline, so "put it in notes/ instead" steers it rather than only stopping
  it. Leave it empty for a plain decline. `kjarni agent` asks the same after a
  "no". In the API, `POST .../approvals/{id}` takes an optional `reason` with
  `deny`, and the `approved` event carries it. In the library, a new
  `Approval::DenyWith(String)`; `Approval` is no longer `Copy`.
- **See every file a conversation changed.** A "files changed" button above
  the message box opens a panel with each file the conversation wrote or
  edited and its diff from before the conversation first touched it. The list
  is saved beside the conversation and deleted with it. Files changed by
  commands the agent ran are not listed. Also at
  `GET /api/conversations/{id}/changes`, with a `file_changed` event as each
  write lands. In the library, tools can say which file a call writes
  (`Tool::writes`), and `AgentEvents::file_changed` reports the content before
  and after.
- **The agent can transcribe recordings and find photos.** Two new tools,
  `transcribe` (Whisper, timestamped) and `search_images` (CLIP: "a receipt",
  "a dog on a beach"), the same as the MCP server's. Each loads its model on
  its first call and runs on the CPU.

## 0.7.0

The daemon, its web UI and schedules are a preview: they work and are tested,
but the API and the settings files may still change.

- **Kjarni declares the Rust it needs.** Every crate now says
  `rust-version = "1.90"`, the oldest Rust the GPU library builds with, so an
  older compiler gets a plain message naming the version instead of an error
  from a dependency.
- **Schedules in the daemon.** A schedule is a message the daemon sends
  itself at set times: every day at 07:30, on chosen weekdays, or every few
  minutes or hours. Each run is a new conversation in the web UI's list.
  Nobody is there to approve its calls, so a schedule says up front which
  actions it may take (open web pages, change files, run commands, update
  memory); anything else it tries is declined, and reading files and notes
  always works. A run missed while the computer was off happens once when
  the daemon is back. Make and edit them on the new Schedules page, or
  through `/api/schedules`.
- **Switch the daemon's model from the web UI.** The new Settings page lists
  the models the agent can run (the Qwen 3.5 sizes, from 0.8B to 35B-A3B),
  which are downloaded, and which one is running. Picking another downloads
  it if needed, waits for replies in progress to finish, unloads the old
  model and loads the new one, holding new messages and schedules until it
  is ready; if it will not load, the old one is loaded again. The choice is
  saved in the daemon's folder and loaded at the next start, unless
  `daemon run` is given `--model`. `daemon install` saves its model there
  too instead of putting `--model` in the startup entry. Also at
  `GET /api/models` and `PUT /api/models/current`.
- **A Memory page.** Everything Kjarni remembers, newest first, with a search
  once the list grows. Add a memory by hand, or forget one that is wrong.
- **Phone notifications through ntfy.** When a schedule finishes, the
  daemon can publish its reply to an ntfy topic you choose, on ntfy.sh or
  your own server, with an access token if it needs one. Tapping the
  notification opens the run. Set it up on the Schedules page, which can
  send a test.
- **The daemon's web UI.** `kjarni daemon open` now opens a chat page served
  by the daemon itself, built into the binary and working with no internet
  connection: conversations listed on the side, replies streamed in, each
  tool call shown as a step with its result folded under it, and calls that
  change files, run commands or go online waiting for Allow once, Always
  allow or Decline in the page. Edits show as the lines they take out and
  put in. It works on a phone as on a laptop. A browser on another device
  signs in with the daemon's token. The page sanitizes model output and
  sends a Content-Security-Policy that lets it load and talk to nothing but
  the daemon, and refuses to be framed by other sites.
- **`kjarni daemon run --allow-host <name>`** (and `install`). The daemon
  also answers to that name, over HTTP or HTTPS, so `tailscale serve` can
  put it on your tailnet while it still listens on 127.0.0.1 only. A request
  naming any other host is refused with the `--allow-host` that would allow
  it.
- **`kjarni daemon run`.** The agent as a background service with a local
  HTTP API: conversations, their events streamed as server-sent events (reply
  text, tool calls, results), approvals answered over HTTP, stopping a turn,
  and the agent's memory. The OpenAI-compatible endpoints of `kjarni serve`
  sit beside it on the same loaded model, taking turns with the agent. It
  listens on 127.0.0.1 only unless given `--listen`, and every request needs
  the token in its folder: as a bearer token, or as the cookie a browser gets
  from the one-time link `kjarni daemon open` opens. Requests naming another
  host or sent from another web origin are refused. `kjarni daemon status`
  shows what it runs. The agent works in `~/kjarni` unless given `--dir`.
- **`kjarni daemon install`.** Starts the daemon at every login, as the user,
  with no admin rights: a systemd user unit on Linux (kept running after
  logout with `loginctl enable-linger` unless `--no-linger`), a LaunchAgent
  on macOS, a logon task on Windows. Each restarts the daemon after a crash.
  Without `--model` it picks a Qwen 3.5 model for the machine from free GPU
  memory and system memory, and downloads it before starting. `start`,
  `stop`, `uninstall` (`--purge` also deletes the token, logs, memory and
  conversations) and `logs` (`-f` to follow) work the same on all three; the
  log is `logs/daemon.log` in the daemon's folder, rotated at 10 MB.
- **The agent answers a new message without re-reading the conversation.**
  Qwen 3.5's template drops the think blocks of earlier turns, which changed
  the prompt from the last reply on, so each new message re-read the previous
  exchange, tool output included. The agent now keeps those blocks
  (`Conversation::set_preserve_thinking`), and the second message of a
  conversation reuses the whole cached prompt. Chat renders as Qwen's own
  template does.
- **Qwen 3.5 on the GPU.** The dense models run on the GPU with `--gpu`, in
  `kjarni generate`, `chat` and now `agent`: gated attention, the Gated DeltaNet
  convolution and delta rule, and their recurrent state, with snapshots so a
  prompt that shares its start with the last one reuses the cache as it does on
  the CPU. `qwen3.5-4b` (Q4_K_M) on an RTX A2000 decodes about 29 tokens/s
  against 7.2 on four CPU cores, and prefills a 1,500-token prompt in 8.4 s against
  66 s; an agent session of two messages and a tool call took 22 s against
  75 s. The 0.8B matches transformers within 1e-3 and continues both reference
  prompts token for token. The mixture-of-experts models stay on the CPU.
- **Q5_K stays packed on the GPU.** The linear layer reads Q5_K blocks as
  stored, in decode and prefill, where it expanded them to BF16 before: Q4_K_M
  files use Q5_K for some tensors (Qwen 3.5's `attn_qkv` and `ssm_out`). For
  `qwen3.5-4b` that is about 1 GB less VRAM, decode 11% faster and loading
  9.6 s down to 6.8 s, measured back to back with the build before.
- **Project notes.** The agent reads `KJARNI.md`, or else `AGENTS.md`, from the
  folder it starts in and from each folder above it up to the repository root,
  into its instructions (up to 16 KB): how the project builds, tests and is
  laid out. `kjarni::agent::project_notes` finds them for other front ends.

## 0.6.0

- **Models straight from Hugging Face.** Anywhere a model name goes, a Hub
  repository works too: `kjarni chat --model Qwen/Qwen3.5-9B`, a
  `https://huggingface.co/...` link, a GGUF repository such as
  `unsloth/Qwen3.5-9B-GGUF` (Q4_K_M unless `:Q8_0` or a link to one file says
  otherwise), in every command, in `kjarni model download`, and in the library
  builders the bindings use. `kjarni serve` starts with one (`--chat org/name`),
  and a request may name any the server has downloaded, but never makes it
  download a new one. The files go into the
  model cache once; after that the folder loads with no network. A GGUF repository
  takes its tokenizer and config from the model its card names as `base_model`. The
  small files come first, so a repository that cannot work, such as an encoder
  given to `chat`, is turned down before gigabytes of weights download. `HF_TOKEN`
  is sent for gated and private repositories, and `HF_ENDPOINT` points at a mirror.
- `kjarni embed` and `kjarni classify` load `--model-path` whatever `--model`
  says; they turned away a `--model` missing from the registry first.
- **`kjarni agent`, an assistant in the terminal that uses tools.** It reads,
  searches, writes and edits files in the folder it is started in, runs commands,
  reads web pages, and remembers facts between conversations (`remember`,
  `recall`, `forget`; recalled by meaning with `minilm-l6-v2`, by words without
  it). Reading is never asked about; writing, running and going online ask first
  (yes, always, no), or never with `--yes`. Conversations are saved, and continue
  with `-c` or `--resume <id>`; `-p` answers one prompt and exits. When a
  conversation outgrows 16k tokens, its older part is folded into a summary the
  model writes. Defaults to `qwen3.5-4b` from GGUF. The same agent is a library
  module, `kjarni::agent`, with the `Tool` trait for adding tools of your own.
- **The agent searches documents by meaning.** `search_documents` finds the
  passages in the working folder, or a folder inside it, that answer a question,
  by meaning and keywords together, reranked by a cross-encoder
  (`minilm-l6-v2-cross-encoder`). A folder is indexed on its first search and only
  changed files are embedded after that; a folder inside an indexed one uses that
  index. A folder with more than 10,000 documents, such as a whole home folder, is
  refused with the subfolders that hold the most, so the model searches one of
  those. Text and code files are read, not PDF or Word.
- **The agent reuses its prompt cache after `remember`.** The system prompt lists
  the memory's facts as they were when the conversation started, so saving a fact
  no longer makes the model read the whole conversation again; a forgotten fact
  still leaves at once. A list, remember and answer run went from 271 s to 112 s
  on four cores with `qwen3.5-4b`.
- **`kjarni::folder_search`.** The folder search behind `search_documents` and the
  MCP server's `search_folder`, as a library module. The two share their indexes,
  now kept in `folder-indexes` in the model cache; the old `mcp-indexes` folder
  there is no longer read and can be deleted.
- **Tool calling.** Qwen 3.5's chat template renders tools, calls and tool results
  as transformers renders them, and `parse_tool_calls` reads calls back in both
  Qwen 3.5's XML form and the JSON form of Qwen 2.5 and 3. Jinja templates that
  read `tools` get them.
- **Tool calling in `kjarni serve`.** `/v1/chat/completions` takes `tools`,
  assistant messages with `tool_calls`, and `tool` messages, and answers with
  `tool_calls` and `finish_reason: "tool_calls"`, streamed or not. Streamed, the
  call markup never reaches the client's text. `tool_choice` takes `"auto"` and
  `"none"`; forcing a call is refused, since it can't be guaranteed yet.
- **Faster K-quant kernels.** AVX2 dot products for Q5_K and Q6_K weights, and
  integer accumulation for Q4_K, each bit for bit the same as the scalar code.
  With a faster Gated DeltaNet recurrence, a 2,300-token prompt to the 4B is
  read in 21.7s instead of 24.
- **Qwen 3.5.** Qwen's hybrid decoder, with a Gated DeltaNet layer (linear
  attention with a fixed-size recurrent state) in three layers of every four and
  gated attention in the fourth. The registry has `qwen3.5-0.8b`, `qwen3.5-2b` and
  `qwen3.5-4b`; any dense Qwen 3.5 folder from the Hugging Face Hub loads with
  `--model-path`, the multimodal checkpoints' text decoder included. Logits match
  transformers to within 3e-5 on Qwen3.5-0.8B, and greedy output matches token for
  token. Chat uses the model's non-thinking mode, as its own template does by
  default. `--prefix-cache` works: the recurrent state is kept at the end of each
  prompt and just before it, which is where the next turn's prompt diverges, so a
  second turn after a 2,200-token system prompt takes 1.9s instead of 7.8s on the
  0.8B. CPU only for now; the GPU, images and speculative decoding are not
  supported yet, and speculative decoding says so.
- **Qwen 3.5 from GGUF.** `--gguf` downloads unsloth's Q4_K_M for `qwen3.5-0.8b`,
  `qwen3.5-2b` and `qwen3.5-4b`, and any Qwen 3.5 GGUF written by llama.cpp's
  converter loads with `--model-path`, including the newer files that merge
  `attn_qkv` with `attn_gate` and `ssm_beta` with `ssm_alpha`, and those that keep
  the multi-token-prediction block. The 4B Q4_K_M continues a 272-token prompt
  token for token as the f32 transformers model does, and peaks at 4.0 GB of
  memory instead of 9.7: the token table stays in its K-quant format and each
  token's row is dequantized as it is looked up. On the 0.8B, loading and generating 100 tokens takes
  6.7s instead of 11.8.
- **Qwen 3.5 mixture of experts.** `qwen3.5-35b-a3b`, and any Qwen 3.5 MoE
  folder or GGUF with `--model-path`. In every layer a router picks 8 of 256
  small experts per token, and a gated shared expert always runs. Experts load
  from transformers' per-expert or fused tensors and from llama.cpp's stacked
  `ffn_*_exps` tensors; a tiny Qwen 3.5 MoE checkpoint matches transformers'
  logits to within 1e-4 and its greedy output token for token, from
  safetensors and from GGUF. The unsloth Q4_K_M (22 GB) decodes at 5.9 tok/s on
  an i7-13700 whose memory reads about 17 GB/s: each token reads about 2.6 GB
  of weights, so that is within 10% of what the memory allows. For one token,
  all the chosen experts' rows go to the threads in one dispatch. CPU only.
- `qwen3.5-9b` and `qwen3.5-27b` in the registry, from safetensors or unsloth's
  Q4_K_M with `--gguf`.
- **Thinking mode for Qwen 3.5.** Off by default, as before. `kjarni chat
  --think`, `ChatBuilder::thinking(true)` or `Conversation::set_thinking` turn it
  on; the chat prints the reasoning dimmed before the answer. `kjarni serve`
  takes vLLM's `chat_template_kwargs: {"enable_thinking": true}` or OpenAI's
  `reasoning_effort` (anything but `"none"` turns it on), and returns the
  reasoning apart from the answer in `reasoning_content`, streamed or not.
- Qwen 3.5 decodes faster: the DeltaNet's short convolution runs one token
  without a task per channel. Qwen3.5-0.8B from GGUF goes from 28.8 to 31.8
  tok/s on an i7-13700.
- `ModelWeights` reads `name[start:end]`, rows `start..end` of a stacked tensor
  (every dimension but the last counting as rows), borrowed from the file where
  it is mapped, so a layer can be built on one expert of a stacked tensor.
- **Q5_K weights.** Q4_K_M files store some tensors as Q5_K, so until now no Q4_K_M
  Qwen 3.5 file could load. CPU only; a Q5_K tensor on the GPU is an error that
  says so.
- `kjarni generate --gguf` no longer downloads the model's safetensors when they
  are not cached; it reads only the GGUF.
- GGUF files whose tensor sizes are not all multiples of 32 bytes load. The start
  of the tensor data was computed from the sum of the tensor sizes, which falls
  short by the padding between tensors.
- `Cache::reusable_prefix`, for a cache that can only be cut back to some
  lengths. `PrefixCache` uses it, so a model with a recurrent state reuses what it
  can rather than reading state from the wrong position.

- Per-model settings in `kjarni.toml` apply when the section names the model as
  it is written, `[models."qwen3.5-4b"]`; only the dashed form
  `[models.qwen3-5-4b]` matched before. A model's `quantize_embeddings` setting
  is applied; it was read and ignored.
- **Phi-3.5 past 4,096 tokens.** LongRoPE now switches to its long factors once a
  forward pass reaches past the context the model was trained on, as
  transformers does; Kjarni used the short factors at every length. The trained
  length sits at the top level of Phi-3's config and was not passed on. A tiny
  Phi-3 checkpoint now matches transformers logit for logit on both sides of the
  switch. The GPU path still uses the short factors.
- `/v1/completions` names `prompt`, not `messages`, when a prompt is longer than
  the model's context.

## 0.5.1

- **`kjarni serve`, an OpenAI-compatible HTTP server.** The OpenAI client libraries
  and the tools built on them work against Kjarni by changing the base URL.
  `/v1/chat/completions` (streamed or whole, with `stop`, `max_tokens`,
  `temperature`, `top_p` and token usage), `/v1/completions`, `/v1/embeddings`
  (floats or base64), `/v1/audio/transcriptions` and `/v1/audio/translations`
  (JSON, text, SRT and WebVTT) and `/v1/models` follow OpenAI's format;
  `/v1/rerank` follows Cohere's and Jina's; `/v1/classify` (including zero-shot
  with `"labels"`), `/v1/translate`, `/v1/summarize` and `/v1/ner` are Kjarni's own.
  Requests name a registry model or get the endpoint's default, set with flags such
  as `--chat`. Models load on their first request, or at start with `--preload`.
  `--api-key` (or `KJARNI_API_KEY`) guards the API, `--cors` lets web pages call it,
  and `--prefix-cache` reuses earlier turns of a conversation. Tool calling, JSON
  mode and log probabilities are refused with an error rather than ignored. The
  responses match Kjarni's library exactly, and through it transformers.
- New in the Rust API, for the server and anyone building one:
  `Chat::render_messages` and `Chat::reply_prefix`, `Generator::count_tokens` and
  `Generator::max_new_tokens`, `Embedder::count_tokens`, and
  `Transcriber::with_settings` for one job's language, task and timestamps without
  reloading the model.
- **Zero-shot classification.** Classify text into labels you choose at run time,
  with no training: `kjarni classify -m minilm-zeroshot --labels "sizing,shipping"`
  and `Classifier::zero_shot`, `zero_shot_with` and `zero_shot_batch` in Rust, with
  `ZeroShotOptions` for the hypothesis template (default `"This example is {}."`)
  and for judging each label on its own (`--multi-label`, `--hypothesis` in the
  CLI). Any natural-language-inference model works, from the registry or a folder
  with an entailment label. The new registry model `minilm-zeroshot` is
  `cross-encoder/nli-MiniLM2-L6-H768` (82M parameters). Scores match transformers
  4.57 `pipeline("zero-shot-classification")`.

## 0.5.0

- **Summarize, translate and transcribe with any model folder.** `--model-path` on
  `kjarni summarize`, `translate` and `transcribe`, `model_path(..)` on the Rust
  `Summarizer`, `Translator`, `Transcriber` and `Seq2SeqGenerator` builders,
  `model_path` in Python and in the C configs, `modelPath` in C# and `WithModelPath`
  in Go load a Hugging Face folder instead of a registry model. The family comes
  from `model_type` in `config.json`: BART and T5 summarize, Marian (the
  Helsinki-NLP `opus-mt` models) and T5 translate, and Whisper transcribes,
  including the English-only `.en` models. A folder of another family is refused by
  name. A Marian folder translates the languages its `tokenizer_config.json` names;
  one with several targets, such as `opus-mt-en-ROMANCE`, is given the target as its
  `>>fr<<` token, and a code the language table does not know, such as `fr_BE`, can
  be passed as is. Output matches transformers 4.57 for `opus-mt` en-de, de-en,
  en-ROMANCE, is-en and en-is, `distilbart-cnn-12-6`, `flan-t5-base` and Whisper
  tiny, base, small, tiny.en and base.en. `kjarni rerank --model-path` works too.

- **The Go module builds again.** `kjarni-go` v0.4.3 and v0.4.4 failed to compile on
  every platform with `openLibrary redeclared`: publishing copied the new
  `dl_unix.go` and `dl_windows.go` over the repository but left the old
  `lib_unix.go` and `lib_windows.go`. Publishing now mirrors the Go files, the
  examples and the libraries, and builds and tests the tree it pushes.

- **Weights load from `pytorch_model.bin`.** Many Hub models, all Helsinki-NLP
  translation models among them, ship only PyTorch's pickle format. Kjarni reads it
  directly, both the zip format of PyTorch 1.6 and later and the older legacy
  format, and sharded checkpoints with `pytorch_model.bin.index.json`. The pickle is
  read by a restricted unpickler that accepts only the few names a state dict uses,
  such as `collections.OrderedDict` and `torch._utils._rebuild_tensor_v2`, so a file
  cannot run code. Safetensors is still preferred when a folder has both.

- **Marian tokenizers load from `source.spm` and `vocab.json`.** Ids match
  `MarianTokenizer`, including the `>>xx<<` language tokens.

- **Attention with a bias on only some projections.** The fused query/key/value
  projection, used on the CPU for hidden sizes of 512 or less, dropped all three
  biases when one projection had none, and the decoder's fused key/value projection
  did the same. Whisper tiny and base, whose key projection has no bias, gave wrong
  text through it; their encoder output now matches PyTorch.

- **Icelandic is a known language for translation** (`is`, `icelandic`,
  `íslenska`).

- **Breaking, C API: `KjarniSummarizerConfig`, `KjarniTranslatorConfig` and
  `KjarniTranscriberConfig` end with a new `model_path` field.** Code that fills
  these from `kjarni_*_config_default()` only needs recompiling; bindings that
  declare the structs themselves must add the field.

- **Breaking: `model_type()` on `Summarizer`, `Translator` and `Seq2SeqGenerator`
  returns `Option<ModelType>`**, `None` for a model loaded from a folder.
  `Seq2SeqGeneratorBuilder::from_path` is now `model_path`. The `Summarizer` and
  `Translator` builders gain `with_load_config`.

- **Named-entity recognition.** `kjarni ner`, `kjarni::ner::EntityRecognizer` and
  `EntityRecognizer` in Python, C# and Go find people, places, organizations and other
  entities. The default model is `distilbert-ner`, for English; `--model-path` (or
  `model_path`) loads any `*ForTokenClassification` model, such as the Icelandic
  `vesteinn/IceBERT-ner` or the multilingual
  `Davlan/distilbert-base-multilingual-cased-ner-hrl`. Token labels match PyTorch, and
  entities match transformers' `pipeline("ner")` for each `aggregation_strategy`:
  `first` (the default, which keeps words whole), `simple`, `max` and `average`.
  Spans count characters in Rust, Python and C, UTF-16 units in C# and bytes in Go, so
  each language can slice its own string with them.

- **Python, C# and Go load models from a folder.** `Embedder`, `Classifier` and
  `Reranker` take `model_path` in Python, `modelPath` in C# and `WithModelPath` in Go,
  as the CLI's `--model-path` already did. In Python, `Classifier` no longer needs a
  model name when given a folder.

- **`WithCacheDir` works for the Go `Embedder`, `Classifier` and `Reranker`.** They
  did not pass it to the library, so models went to the default cache instead.

- **Models without `tokenizer.json` load.** Many models on the Hugging Face Hub ship
  only the files their Python tokenizer reads: `vocab.json` and `merges.txt` (GPT-2,
  RoBERTa, BART, Longformer) or `vocab.txt` (BERT, DistilBERT, ELECTRA, MPNet).
  Kjarni now builds the tokenizer transformers would build from them, with the same
  token ids, so a folder such as IceBERT, `unitary/toxic-bert` or
  `distilbert-base-uncased-finetuned-sst-2-english` works with `--model-path` and
  `from_pretrained` as downloaded. A folder that has `tokenizer.json` uses it
  exactly as before. Other tokenizers without one fail with a message saying how to
  save it, rather than guessing.

- **SentencePiece tokenizers load from their `.model` file.** XLM-RoBERTa, CamemBERT,
  T5 and mT5 (`sentencepiece.bpe.model`, `spiece.model`) and Llama 2 style models
  such as TinyLlama, Mistral and Phi-3 (`tokenizer.model`) work without
  `tokenizer.json`. The tokenizer is built as transformers 4.57 converts these files,
  following `legacy`, `add_prefix_space`, `add_bos_token` and `add_eos_token` in
  `tokenizer_config.json`, and gives the same ids and offsets. This covers models
  such as `intfloat/multilingual-e5-small`, `BAAI/bge-m3` and `google/flan-t5-base`.

- **XLM-RoBERTa and CamemBERT classifiers and NER models load.** They were read as
  BERT and failed with a missing `bert.embeddings` tensor. Models such as
  `Davlan/xlm-roberta-large-ner-hrl` now match PyTorch, and CamemBERT sentence
  encoders pool like RoBERTa ones.

- **Chat with any decoder model folder.** `kjarni chat --model-path`,
  `Chat::builder(..).model_path(..)`, `model_path` on the Python `Chat`, `modelPath`
  in C#, `WithModelPath` in Go and `model_path` in the C `KjarniChatConfig` load a
  Llama, Qwen2, Mistral, Phi-3 or GPT-2 folder from the Hugging Face Hub. The
  conversation is formatted by the folder's own Jinja `chat_template` (from
  `chat_template.jinja` or `tokenizer_config.json`), rendered as transformers
  renders it; a Kjarni download folder, which keeps no template file, uses the
  template of the registry model it holds. `kjarni generate --model-path` accepts
  such a folder too, as well as a `.gguf` file. A folder without a chat template, or
  of a model that does not generate text, is reported by name. In the C API the
  field was reserved and rejected; `model_name` may now be NULL when it is set.

- **Repetition penalty counts each token once.** A token seen several times was
  penalized once per occurrence; transformers penalizes it once. This changed the
  output of every model whose generation defaults set a penalty, such as Qwen 2.5.

- **Breaking: `Chat::model_type()` and `Generator::model_type()` return
  `Option<ModelType>`.** A model loaded from a folder has none.

- **Debug builds no longer print "Encoder buffers allocated" to stdout.** It is a
  debug log message now, so it no longer corrupts JSON output.

## 0.4.4

- **`kjarni mcp` finds photos by description.** The new `search_images` tool takes a
  folder and a description such as "a dog on a beach" and returns the best matching
  JPEG and PNG photos, with CLIP running locally. The first search of a folder embeds
  every photo, about 20 ms each on a desktop CPU, and later searches reuse those
  vectors until the folder changes. CLIP downloads on first use.

- **Folder search updates its index instead of rebuilding it.** `search_folder` in
  `kjarni mcp` embedded the whole folder again whenever any file changed. It now
  embeds only new and changed files and drops deleted ones. The library exposes this
  as `Indexer::sync`, which records each file's size and modification time per chunk.
  Indexes built by earlier versions have no such record and are re-embedded once.

- **Qwen prompts no longer start with a stray `<|endoftext|>`.** `GenerationConfig`
  defaults to adding a BOS token, and the CLI and the browser build on that default,
  so Qwen got one its tokenizer never adds, which changed its first logits. Whether a
  prompt starts with BOS is now the model's call: Llama and Mistral yes, Qwen, GPT-2
  and Phi no. `add_bos_token: false` still turns it off.

- **GPT-2 on the CPU matches HuggingFace.** The CPU prefill fed the last prompt token
  to the model twice, so CPU output differed from both transformers and Kjarni's own
  GPU path. Greedy gpt2 and distilgpt2 now match transformers token for token.

## 0.4.3

- **Transcription reads MP3, FLAC and Ogg Vorbis.** The documentation, the CLI help and
  the bindings all listed these formats, but releases decoded only WAV and failed on the
  rest with "requires the 'symphonia' feature". `TranscribeFile`, `transcribe_file`,
  `kjarni transcribe` and the MCP tool now decode them, at any sample rate, mono or stereo.

- **The Go module builds on Windows.** kjarni-go loaded its library through functions
  purego provides only on Linux and macOS, so `go build` failed on Windows with
  "undefined: purego.Dlsym". It now uses LoadLibrary there, and CI runs the Go tests
  on Windows against the DLL the module embeds.

- **`kjarni transcribe --timestamps` prints timestamps.** Without `--no-stream` the flag
  was ignored. It now waits for the full transcript and prints each segment with its
  start and end time.

- **`kjarni index create` reports how many documents it indexed.** The progress line
  counted documents before each batch was embedded, so a small index showed "Indexed 0
  documents". It now counts documents written, in the CLI and in progress callbacks
  from every binding.

- The Python `Reranker` docstring named a model, "cross-encoder-minilm", that the
  binding rejects; it now names the default, `minilm-l6-v2-cross-encoder`. The
  `--model-path` help for `kjarni transcribe` says plainly that it is not supported yet.

## 0.4.2

- **Chat replies no longer stop at accented letters and emoji.** A character the model
  writes as two or more byte tokens, such as the "Ó" in "Ólafur", ended the reply with
  "�", and nothing after it was generated. `Chat`, conversations, streaming, the CLI and
  the WebAssembly build were all affected. Speculative decoding printed such characters
  as "��"; it now prints them whole.

- **Image search indexes black-and-white JPEGs.** Greyscale JPEGs failed to decode and were
  skipped by `ImageIndex.AddDirectory` and `kjarni image`.

- **Faster on Apple Silicon and ARM Linux.** Quantized weights (Q8_0, Q4_K, Q6_K), RoPE and
  the norm layers have NEON kernels, where they ran as plain scalar code before. Decoding
  on the macOS CI runner went from 9.8 to 45.2 tokens per second. Embedding speed is
  unchanged.

## 0.4.1

- **`kjarni translate` uses a real translation model by default.** English to German and
  German to English now use Opus-MT, since the old default, `flan-t5-base`, returned
  questions and many other inputs unchanged. Other pairs still use `flan-t5-base` and print a
  warning on stderr. Choosing a model with `-m` works as before.

- **The bindings pick the same model.** A Python, C#, Go or C++ `Translator` with no model
  and default languages of English and German loads Opus-MT. It translates that pair only,
  so another pair on the same instance is now an error rather than a poor translation. With
  no default languages it still loads `flan-t5-base` and warns unless quiet.

- **`kjarni embed` returns unit-length vectors by default.** This matches the library
  bindings and sentence-transformers, so the same text gives the same vector from the CLI
  and from code. **Output changes for existing scripts**: pass `--no-normalize` to get the
  raw pooled vector. `--normalize` is still accepted.

- **`kjarni generate -m gpt2 --gpu` loads.** GPT-2 failed with "GPU device requires context"
  because its loader, unlike the other decoders', did not create one.

- **Each release is installed and run after publishing.** CI runs the website's install
  script on Linux, macOS and Windows, then checks the installed binary's embeddings,
  similarity, reranking, classification and translation against pinned values.

## 0.4.0

- **Long text translates completely.** Translation models end early when given several
  sentences at once, which left out most of a long text with no error. `Translator` and
  `kjarni translate` now translate each sentence on its own and keep the line breaks.
  A `max_length` setting applies to each sentence.

- **`kjarni search --format json` prints `[]` when nothing matches.** It printed nothing,
  which is not valid JSON. An unknown `--format` is an error in this case too.

- **Speculative decoding runs on the GPU, and is exact.** A draft model runs on the device
  it was loaded for, and the target checks a batch of tokens in one pass on the GPU too.
  Sampling now uses speculative sampling and follows the target's distribution, where
  it used to draft greedily and ignore temperature and top-k. Runs stop at `max_new_tokens`,
  and repetition penalties account for the proposed tokens, so greedy output equals plain
  decoding. The draft model continues from its cache instead of re-reading the whole text
  each round. `SpeculationParams::probabilistic` is removed, since the decoding strategy
  decides, and `DecoderGenerationBackend` gains a required `forward_batch` method. A draft
  model on the GPU can be slower than plain decoding, so measure before relying on one.

- **Faster GPU batches of 2 to 10 rows.** Linear layers read each weight once for all the
  rows. A batch of 5 through a 28-layer decoder takes about half the time it did.

- **Faster quantized decode on the GPU for most GGUF models.** Measured against the previous
  kernels on an RTX A2000, Llama 3.2 1B is about 14% faster and 3B up to 22%. Qwen 2.5 0.5B, whose
  file is mostly Q5_0 weights, is about 9% slower. On a release build, Llama 3.2 3B generates 46
  tokens a second and 1B 105, from a short prompt. Quantized batches of 2 to 10 rows use the same kernels, which makes speculation on a
  GGUF model up to 3.4x faster, though it remains slower than plain decoding on the GPU.

- **`--gguf --gpu` no longer refuses a model that fits.** With both formats cached, the VRAM
  check added them together, so `deepseek-r1-8b` asked for 23.4 GB when its GGUF needs 5.5 GB.

- **DeepSeek-R1 replies open with `<think>`.** The chat prompt supplies the tag, so replies
  showed only the closing `</think>`. `Chat` now returns the whole reply, streamed or not.

- **Prompt lookup.** `kjarni generate --prompt-lookup 3` and `.prompt_lookup(n)` propose tokens
  from earlier in the text, with no second model. This helps where the output repeats the
  input.

## 0.3.0

- **Index format 2, with correct updates.** Indexes from earlier versions must be
  rebuilt. Commits are atomic, a writer holds a lock, and small segments merge.
  `index add` and `Indexer::add` replace a file already in the index, and
  `index remove` and `Indexer::remove` take files and folders out.

- **Search fixes.** Source code and plain text are stored as written, and markdown
  cleanup keeps code and plain brackets. `chunk_overlap` takes effect. Keyword scores
  are comparable across segments, results are deterministic, and filters search the
  whole ranking. `force` and `Indexer::delete` refuse folders that are not indexes.
  Searching with a different model from the one that built the index is an error, and
  so is a threshold on hybrid search without a reranker.

- **`kjarni::Conversation` in `kjarni.hpp`.** `Chat::conversation()` starts a chat that
  remembers its turns, with `send`, `stream`, `clear` and `size`. C++ callers previously
  had to use the C API for this, because `Chat::send` and `Chat::stream` keep no history.

- **Opus-MT translation models.** `opus-mt-en-de` and `opus-mt-de-en` add the Marian
  architecture. Each is about 300 MB and translates one direction. On a set of 16
  sentences, the output matches transformers exactly on CPU and GPU. The GPU path now
  applies `final_logits_bias`, as the CPU path does, and the `swish` activation maps to
  SiLU instead of falling back to GELU.

## 0.2.9

### whisper-large-v3 works, and `--translate` asks for a translation

- **whisper-large-v3 failed to load**, with an unsupported dtype on the CPU and a
  panic on the GPU. Its weights are half precision only; they now load as f32, as
  they do in transformers. Other half-precision safetensors files load the same way.
- **Whisper's task and timestamp tokens were fixed numbers**, from whisper-small, and
  the translate one was wrong even there. `--translate` sent `<|startoflm|>`, which
  still came out in English but repeated itself and strayed from transformers. On
  large-v3, transcribing sent `<|translate|>` and streaming sent `<|nospeech|>`, which
  gave an empty result. They now come from each model's tokenizer, and translations
  of German speech match transformers on both models.
- **A panic while streaming a transcription looked like success**, with no text and
  exit code 0. It now reaches the caller as an error.
- **`kjarni index create` indexed hidden folders and build output**, unlike
  `search_folder`. It now skips the same folders. A file or folder named directly is
  always read.
- **`kjarni.hpp` failed to compile after `kjarni.h`**, the order the Qt search example
  used. It now compiles either way; image search is left out if `kjarni.h` came first
  without `KJARNI_IMAGE_IO`.

## 0.2.8

### Faster GPU generation, and Whisper on the GPU

- **Whisper runs on the GPU.** `Transcriber` with `device="gpu"` was an error. It
  now runs the encoder and decoder there, at 15.9x real time on an RTX A2000
  against 8.6x on an i7-13700's CPU, with the same transcript on the test clips.
- **Generation is about twice as fast on the GPU.** Llama 3.2 1B went from 32 to
  72 tokens a second after a 512-token prompt. Attention writes keys and values
  straight into the KV cache and reads them in place, which cuts each layer from
  over twenty dispatches to eight; readback blocks in the driver instead of polling
  on a sleep; a model without an attention bias no longer adds zeros.
- **Prompts in Qwen's Q4_K_M file are about 8x faster on the GPU**, from 186 to
  1,537 tokens a second. Q4_0 and Q5_0 tensors reach the GPU as Q8_0, which had no
  batched kernel: a long prompt dispatched one workgroup per output element.
- **Streaming with beam search returned garbage.** `kjarni translate` streams by
  default, and "The house is small." came back as "Das Haus ist klein.. aber Zimmer
  sind ...". Streaming now gives the same text as not streaming: with more than one
  beam, a token is sent once every hypothesis still able to win agrees on it, so
  text arrives in bursts and is never taken back.
- **`Indexer.exclude()` did nothing for most patterns, and hidden folders were
  indexed.** Patterns were compared with the full path, so `target` or `*.log` never
  matched. `search_folder` over MCP therefore indexed build output and could return
  passages from folders like `.aws` to the agent. Excluded and hidden folders are
  now skipped.
- **Short texts on the GPU are a little faster**: bge-m3 from 74 to 58 ms. Layer
  norm gives a few rows a workgroup each instead of one thread each. Batches are
  unchanged.

## 0.2.7

### GPU results match PyTorch

Every embedding model, classifier and the reranker now run against PyTorch on
both CPU and GPU in one test, logit by logit, and agree to within 6e-6 on each.
Several GPU paths were wrong before, some silently:

- **GPU classification from the bindings ran on the CPU.** `kjarni_classifier_new`
  started a fresh builder from the model name after setting the device and cache
  directory, dropping both. Python, C#, Go and C++ classifiers asked for the GPU
  and got the CPU, and ignored `cache_dir`.
- **RoBERTa, DistilRoBERTa and XLM-R (bge-m3) were wrong on the GPU.** The GPU
  encoder built its own embedding setup without the position offset, so position
  embeddings were read from row 0 instead of row 2. bge-m3 embeddings were at a
  cosine of 0.97 from the CPU's, and RoBERTa sentiment scores off by 0.05.
- **MPNet was wrong on the GPU.** Its relative position bias was never loaded on
  the GPU path (cosine 0.87).
- **nomic-embed-text panicked on the GPU**, with "FFN type mismatch": the GPU
  encoder always used the standard feed-forward kernel, and had no rotary
  positions either.
- **Large GPU batches panicked.** Kernels launched one workgroup per row or per
  256 elements in a single dimension, and WebGPU allows 65535: MiniLM failed at
  256 texts, bge-m3 at 128. Launches past the limit now spread over a 2D grid.
- **GPU decode ran out of memory as it generated.** The tensor pool kept a buffer
  for every size it had handed out, and attention's sizes change every token: a
  3B model gained about 70 MB of VRAM per token until the driver started paging.
- **`return_logits` did nothing.** The classifier accepted it and returned
  probabilities.
- **T5 and Whisper on the GPU abort no longer.** They have no GPU path yet and
  reached a `todo!()`, which took a calling process down with it. They now return
  an error saying they run on the CPU only.

### The GPU is faster than the CPU

Embedding, classification and prompt processing on the GPU were between 2 and 15
times slower than the CPU. On an RTX A2000, with the model loaded:

| | CPU | GPU in 0.2.6 | GPU now |
|---|---|---|---|
| MiniLM, 256 texts | 0.7 s | 2.4 s | 0.3 s |
| bge-m3, 256 texts | 13.8 s | 44 s (and wrong) | 5.2 s |
| Llama 3.2 1B, 1800-token prompt, first token with load, Q4_K_M | 7.7 s | 21.0 s | 6.0 s |
| Llama 3.2 3B decode, Q4_K_M / BF16 | | 14.0 / 11.7 tok/s | 24.1 / 18.5 tok/s |

- **Matrix multiplies are tiled.** Batched multiplies gave each thread one output
  and read both operands from global memory for every product, at about 150
  GFLOP/s. They now stage tiles in workgroup memory, 64x64 or 128x128 by row
  count, and reach 2 to 2.7 TFLOP/s. F32, BF16, Q4_K and Q6_K weights all use them;
  packed weights are dequantised as each tile loads.
- **The encoder feed-forward and batched SwiGLU use them.** Both had their own
  per-output kernels for batches.
- **Each layer reuses the previous layer's scratch buffers.** A forward pass was
  one allocation scope, so every layer's intermediates stayed allocated to the end:
  8.3 GB for bge-m3 at a few thousand tokens, enough to push the weights out of
  VRAM. It now holds 3.7 GB, and time grows linearly with the batch.
- **GGUF files load faster.** The embedding table was dequantised and uploaded
  twice, once by the decoder and once by the pipeline; it is now shared, and the
  dequantisation runs in parallel. Llama 3.2 1B loads in 3.2 s instead of 5.6.

### Documentation

- **Every public API has a doc comment** in C#, Go, Python and TypeScript, 101
  that had none.
- **The NuGet package ships its XML documentation**, so IDEs show it. Only
  `Kjarni.Extensions.AI` did.
- **`scripts/gen-reference.sh` generates the Python, .NET and JavaScript API
  references** as Markdown, and fails when a public item has no doc comment. CI
  runs it on every push and attaches the result to each release as
  `kjarni-reference.tar.gz`. Rust and Go are on docs.rs and pkg.go.dev.
- **One license everywhere.** NuGet, npm and the `kjarni-wasm` crate said MIT;
  every manifest now says MIT OR Apache-2.0, and `check-versions.sh` fails if one
  disagrees.
- Package descriptions on NuGet and PyPI list every task, the npm README's format
  guide link works, and the `Capability` type is exported from `kjarni-wasm`.

## 0.2.6

### Outputs match PyTorch

Every model was run against transformers on the same weight files. Embeddings,
classifiers, the reranker and CLIP now agree to within 1e-6; summaries,
translations and greedy chat replies are word for word the same. These were
wrong, most of them silently:

- **nomic-embed-text applied its activation to the wrong projection.** The gate
  and up weights of its gated MLP were swapped in every layer, so its embeddings
  were at a cosine of 0.14 from the model's own.
- **Llama 3 positions drifted with length.** The Llama 3 RoPE scaling blended
  the two divisors instead of the two frequencies across the middle band, so
  the error grew with every token. Llama 3.1 and 3.2 and the DeepSeek-R1 distill
  were affected; their logits were 100 times further from a float64 reference
  than PyTorch's.
- **Phi-3.5 attention was too flat.** LongRoPE scales cos and sin by
  `sqrt(1 + ln(32) / ln(4096))`, about 1.19, which the checkpoint leaves to be
  derived. Without it every attention logit was 1.42 times too small and replies
  differed from the first token.
- **bge-m3 is CLS-pooled**, as its sentence-transformers config says, not
  mean-pooled (cosine 0.65 before). `Embedder::embed_batch_flat` in Rust
  mean-pooled every model whatever its pooling.
- **Multi-label classifiers use a sigmoid per label.** RoBERTa configs dropped
  `problem_type`, so GoEmotions labels were softmaxed against each other and
  scores were off by up to 0.42.
- **RoBERTa, XLM-R and MPNet stop at 512 tokens**, not 514. Their position table
  starts at offset 2, and the last two tokens read past its end.
- **Trailing whitespace is no longer a token** for SentencePiece Unigram
  tokenizers (XLM-R, T5), matching transformers.
- **CLIP resizes with PIL's fixed-point arithmetic**, byte for byte, instead of
  floats that left a few pixels per image one level off.
- **Beam search scores the way transformers does**: log-softmax before the
  logit processors, and lengths counted from the decoder start token. It changed
  which distilbart summary won.
- **Chat templates match each model's own.** Llama 3.1 and 3.2 get their date
  header, DeepSeek-R1 its own format instead of Llama 3's, Mistral v0.3 no space
  before `[/INST]` and its system prompt in the last user turn, and no template
  invents a system prompt the model's does not.

### Benchmarks

- **The translation comparison now runs the same search on both sides.** PyTorch
  was given greedy decoding while Kjarni ran flan-t5's own four-beam settings, so
  the published "1.4 times PyTorch's time" compared different work. With the same
  settings the two produce the same German and take 989 and 947 ms.

### Faster batches for reranking, classification and embeddings

Measured on a batch of 64 texts against PyTorch and ONNX Runtime; the full method
and results are in [bench/BENCHMARKS.md](bench/BENCHMARKS.md).

- **Reranking and classification group inputs by length.** Both padded a whole batch
  to its longest member and used the encoder's allocating forward pass. They now
  use the same length-bucketed, buffered path as embeddings: reranking 64 documents
  went from 561 ms to 246 ms, faster than PyTorch's 273 ms.
- **Batch classification in the C API.** `kjarni_classifier_classify_batch` runs many
  texts through the model together, and every binding uses it: `classify_batch` in
  Python, `ClassifyBatch` in C# and Go, `classify(span)` in C++. 64 texts went from
  681 ms, one at a time, to 157 ms, against PyTorch's 223 ms.
- **Encoder buffers are reused across calls.** Each forward pass allocated and zeroed
  a couple of hundred megabytes of scratch space, 40 ms of a 260 ms MiniLM batch.
  Whisper and the BART and T5 encoders reuse them too.
- **faer 0.24.** Matrix multiplies on encoder shapes are 1.1 to 1.7 times faster.
- The embedding layer norm and the position and token-type additions run in
  parallel instead of on one thread.

### Prompts are processed more than ten times faster

A 500-token prompt took Qwen2.5 0.5B ten seconds before the first token; it now
takes about one. Prompt processing on the same GGUF files went from 41 to 615
tokens a second (llama.cpp: 611) on Qwen2.5 0.5B and from 20 to 282 on Llama 3.2
1B (llama.cpp: 424).

- **Prompts use the streaming attention path.** It was reserved for an all-ones
  mask, but Llama-family models pass a causal mask for a prompt, which asks for
  exactly what that path does. Every prompt took the path that materialises the
  full score tensor instead: 330 ms per layer on a 500-token prompt, against 14.
- **Quantized and BF16 weights are multiplied as tiles for prompts.** The
  per-row kernels, right for decoding one token, read and dequantized every
  weight once per prompt token. From 16 rows up, tiles are dequantized once and
  multiplied with faer.
- **Only the last position's logits are computed for a prompt**, the only ones
  used: on a 152k vocabulary, 70 GFLOP saved per 500-token prompt.

### Models hold one copy of their weights

Whisper-small went from 2.8 GB to 1.1 GB once loaded, distilbart-cnn from 3.5 GB
to 1.3 GB and CLIP from 1.3 GB to 0.65 GB: about the size of their weight files,
and less than the same models take in PyTorch. Three things held extra copies:

- **The mmap cache never let go.** It held every weight file mapped for the life
  of the process, after its weights had been copied out and even after the model
  was dropped. It holds weak references now.
- **`StdFeedForward` stored its matrices twice**, in public fields beside the
  layers that use them. In Whisper and BART the feed-forward is most of the model.
- **The token embedding table was loaded three times** for encoder-decoder
  models, by the encoder, the decoder and the pipeline. `ModelWeights` now hands
  out one shared copy (`get_shared_array2`).
- **Loading peaked at twice the model.** The mapped file stayed resident while
  its weights were copied out of it. Each tensor's pages are now released as soon
  as it is copied, so Whisper-small peaks at 1.28 GB instead of 2.97 GB.

A test loads Whisper-small and distilbart-cnn and checks each holds under 1.3
times its weight file once loaded, and peaks under 1.5 times while loading; they
are at 1.03 and 1.05.

### Whisper keeps every sentence on long audio

Audio was cut into fixed 30-second windows, wherever the 30 seconds fell. Whisper
drops an unfinished phrase at the end of a window and guesses at the fragment that
opens the next, so a sentence spanning a cut went missing. A cut could also send a
window into a loop to the 448-token limit: a 54-second recording took 30 seconds.

- **Windows are cut at pauses**: the latest clear pause in a window's last five
  seconds.
- **Whisper's timestamp rules** from OpenAI's decoder are applied, so segments carry
  real start and end times instead of one segment per 30-second window.
- **Text invented in a window's padding is dropped.** Past the end of the speech,
  Whisper carries on into the silence, continuing a phrase it expects. A segment
  that starts there, and `[BLANK_AUDIO]`, are discarded, and no segment opens in the
  window's last half-second.

Transcribing long audio takes about a third longer, from the timestamp tokens; it
is still faster than openai-whisper and than faster-whisper at full precision.

### Quantized chat in every language, and Qwen from GGUF

- **`quantized`** (C: `KjarniChatConfig.quantized`; `quantized=True` in Python and
  C#, `WithQuantized` in Go, `.quantized` in C++) loads a model's 4-bit GGUF weights:
  a fraction of the memory, and several times faster to generate on a CPU. Only the
  CLI could reach them before.
- **Qwen GGUF files load and generate correctly.** Three bugs stood in the way, each
  enough on its own: Q5_0 tensors, which Q4_K_M files use wherever a row is not a
  multiple of 256, were rejected; the Q/K row permutation llama.cpp applies only to
  Llama files was undone for every architecture; and the attention biases were never
  mapped to their GGUF names, so Qwen ran without them. Q5_0 and Q4_0 are now
  converted to Q8_0 at load, which is exact.
- `KjarniChatConfig.model_path` was ignored. It is now rejected with a message, until
  loading from a path is supported.

### Fixes

- `kjarni_embedder_encode_batch` always mean-pooled and normalised, ignoring the
  embedder's `normalize` setting, so a batch disagreed with encoding the same texts
  one at a time. It now uses the same path.
- `Classifier::classify_batch` applied sigmoid to probabilities instead of logits in
  multi-label mode, scored custom labels as zero, and dropped any text with nothing
  above the threshold, shifting every later result onto the wrong text. It now does
  exactly what classifying each text alone does.
- Four C API results freed their arrays with the wrong size: class results and string
  arrays as a single element, and collections whose capacity could exceed their
  length. All are boxed slices of exactly their length now.
- Releases publish `SHA256SUMS` and a signed build-provenance attestation for every
  shipped library (`gh attestation verify`).

## 0.2.5

### Every capability in every language

Speech to text, summarization, translation and image search were in the engine and
on the command line but not in the C ABI, so no binding could reach them. They are
now `kjarni_transcriber_*`, `kjarni_summarizer_*`, `kjarni_translator_*` and
`kjarni_image_index_*`, and every binding wraps all of them:

| Added | C++ | C# | Go | Python |
| ----- | :-: | :-: | :-: | :----: |
| Transcriber, Summarizer, Translator, ImageIndex | ✓ | ✓ | ✓ | ✓ |
| Indexer, Searcher | ✓ | | | |
| Chat (with streaming, history, conversations) | | | | ✓ |
| Chat with caller-held history | | | ✓ | |
| Indexer `Add`, `Recreate`, extensions, excludes, chunking | | | ✓ | |
| Search options and result metadata | | | ✓ | |

The same input now gives byte-identical output from C++, C#, Go and Python for
transcription, summaries, translation, image and hybrid search scores, and greedy
chat.

`image-io` is now a default feature of `kjarni-ffi`, so the published libraries
include image search; `--no-default-features` leaves it out, and each binding
reports that rather than failing to load. `kjarni_image_index_new` with a null model
directory now uses clip-vit-base-32, downloaded on first use.

### The Go binding leaked every result

C functions that take a struct by value, such as
`kjarni_float_array_free(KjarniFloatArray)`, were called through purego with a
pointer to the struct. That is the Windows x64 convention; on Linux the struct
travels in registers, so the free read the Go pointer as its data field and an
unrelated register as its length, found zero, and did nothing. Every embedding,
classification, rerank and search result leaked: about 28MB per 300 batches of 64
embeddings. A new test measures RSS across that loop.

### The Go binding panicked after about two thousand streamed replies

Each `Stream` call created a purego callback. purego never frees one and allows about
two thousand per process, so a long-running chat server panicked. All streams now
share one callback and are told apart by `user_data`.

### Smaller fixes

- Go: `Indexer.Create` with no inputs indexed out of range and panicked; it now
  returns an error. `Searcher.Search` requested the reranker on every query whether
  or not one was configured; it now uses the searcher's default.
- Go: `goString` copied byte by byte through two loops; it is one copy now.
- Python: the in-repo library path pointed at `crates/target/release`, one directory
  short, so a development checkout silently loaded whatever `libkjarni_ffi` was on
  the system path instead.
- Python: embeddings were copied out of the engine one float at a time through the
  interpreter; they are sliced in C now.
- Python now has a test suite, run in CI. The C++ job downloads the larger models
  and runs every capability; the C#, Go and Python jobs set `KJARNI_SKIP_HEAVY` and
  skip those, rather than each caching its own 3.5GB.

The browser build is unchanged: Whisper, the seq2seq models and CLIP are native only.

## 0.2.4

### `kjarni mcp`: Kjarni as tools for AI agents

`kjarni mcp` serves Kjarni to any MCP client (Claude Code, Cursor, Claude Desktop,
VS Code) as tools that run locally: `search_folder` (semantic and hybrid search over
a folder of documents or code, indexed on first use and kept up to date),
`transcribe`, `classify`, `rerank` and `similarity`. Models load once per session,
and indexes live in Kjarni's cache, never in the folders searched.

```bash
claude mcp add kjarni -- kjarni mcp
```

### Whisper is four times faster and detects the language

Three minutes of English went from 64 s to 16 s on CPU.

- **The mel spectrogram** computed a naive DFT per bin. It is now two matrix
  multiplies against cos/sin tables built once: 1.5 s to 15 ms per chunk, and 100
  times closer to HuggingFace's features (worst difference 1.7e-3 to 1.7e-5).
- **The convolutional front end** is im2col and a matmul instead of scalar loops,
  with Whisper's exact erf GELU in place of the tanh approximation. Encoder output
  against HuggingFace: worst difference 0.27 to 0.0025.
- **The encoder** runs the buffered path, about three times faster on 1,500
  positions.
- **Single-query attention** gets one task per head and reads the cache by rows,
  with bit-identical results: cross-attention 10.9 s to 4.9 s on three minutes.
- **Up to four chunks decode together**, sharing each read of the weights. The
  output is identical and decoding takes half the time.
- **The language is detected** from the first chunk. Auto-detect was a stub that
  always answered English.
- A greedy decode stuck repeating a phrase ends its chunk after four repeats.

### Faster CPU encoders, and multilingual-e5-small

- Embedding batches are grouped by token length, so each text is padded to its
  neighbours rather than to the longest in the call.
- Residual add and layer norm are fused and run in parallel across rows. GELU, the
  head transposes and the fused QKV split run in parallel too.
- Per 200-word chunk on a 24-thread i7-13700: multilingual-e5-small 72 to 41 ms,
  mpnet 272 to 148 ms, bge-m3 539 to 352 ms. Vectors match sentence-transformers to
  2e-7.
- **multilingual-e5-small** (intfloat, MIT, about 100 languages) joins the registry.
  Texts take a `query: ` or `passage: ` prefix.
- CLIP: `embed_image_tensors` embeds a batch of images about four times faster per
  image than one at a time, and the patch projection is one matmul (60 to 2 ms per
  image).

### Batched decoding masked the wrong tokens

The decoder multiplied the causal mask into the padding mask and passed the result
as `[batch, key]`. When the batch size equalled the prompt length, each sequence was
masked by a causal row, and the first saw only its first token. Self-attention
already applies the causal mask, so only a real `[batch, total_len]` padding mask
is passed now.

### Smaller fixes

- The indexer honours exclusions: a pattern such as `node_modules`,
  `node_modules/**` or `*.min.js` matches any component of a path, and an excluded
  or hidden directory is never entered, rather than walked and filtered file by
  file.
- `LinearLayer::matmul` with a few rows ran on one thread; it uses the same kernels
  as `matmul_noalloc` now. `matmul_noalloc` asserts its output shape, since its
  kernels write through raw pointers and a wrong-sized buffer was silent memory
  corruption.
- A Qt example, `crates/kjarni-ffi/examples/qt`, searches help articles from QML.

### Windows no longer needs the Visual C++ Redistributable

`kjarni_ffi.dll` and `kjarni.exe` imported `VCRUNTIME140.dll`, the Visual C++
Redistributable. Most machines have it; a clean install or a minimal VM does not, and
there the failure did not point at the cause: .NET reported
`DllNotFoundException: Unable to load DLL 'kjarni_ffi'` with the file sitting next to
the executable, because Windows reports a missing dependency of a DLL as the DLL itself
failing to load.

The C runtime is now linked statically for `x86_64-pc-windows-msvc`
(`.cargo/config.toml`). The binaries import only libraries that ship with Windows,
including the Universal CRT, which is part of Windows 10 and later. Release CI checks
the import table and fails if `VCRUNTIME` comes back.

### Indexing progress callbacks work under IL2CPP

`Indexer.Create` and `Indexer.Add` passed `onProgress` to native code as a lambda.
IL2CPP, Unity's ahead-of-time backend, can only hand native code a delegate to a static
method, so passing `onProgress` there threw. Progress now goes through one static
callback marked `[MonoPInvokeCallback]`, with the handler carried in `user_data`, the
same way chat streaming already worked. Nothing changes for callers.

### The netstandard2.1 package has no dependencies

`Kjarni` for netstandard2.1 depended on `System.Text.Json` 8.0.5, used in exactly one
place: reading the metadata attached to each search result. Unity cannot restore NuGet
dependencies, so that one call meant hand-installing `System.Text.Json` and its chain
(`System.Memory`, `System.Buffers`, `Microsoft.Bcl.AsyncInterfaces` and the rest)
before the package would load.

The metadata is always a flat object of string keys and string values, since the
native side serialises a `HashMap<String, String>`, so a small internal parser now
reads it instead. Both targets have no package dependencies, and using Kjarni from
Unity is two files: `Kjarni.dll` and the native library. `SearchResult.Metadata` is
unchanged.

## 0.2.3

### A panic in the engine no longer kills the host process

The workspace release profile set `panic = "abort"`. Cargo has no per-package panic
strategy, so that applied to `kjarni-ffi` as well — the cdylib that NuGet, the Go
module and the C header all load *into someone else's process*. Any panic reachable
through any of the 80 `extern "C"` entry points terminated that process: a .NET
service, a Go binary, a Qt application. No error code, no message, nothing the caller
could have handled. `kjarni-ffi/src` had 38 `unwrap`/`expect`/`panic!` sites of its
own, and everything the engine can panic on sits behind them.

`panic = "abort"` is gone from the profile, and the 66 fallible entry points now run
their bodies inside a `catch_unwind` barrier (`kjarni-ffi/src/panic.rs`). A panic
becomes the new `KJARNI_ERROR_CODE_PANIC` (11) with the entry point's name and the
panic message on `kjarni_last_error_message()`, which is what every other failure in
the C ABI already looks like. The remaining 14 entry points return compile-time
constants and are left unguarded, which the module documents; guarding
`kjarni_last_error_message` in particular would be circular.

This is a backstop, not a licence to panic — a panic reaching it is still a bug. It
only decides whether the caller gets to hear about it.

Building `kjarni-ffi` under `panic = "abort"` is now a compile error rather than a
silently defeated barrier, since `catch_unwind` cannot intercept an abort. That check
is what would have caught the original setting.

`KJARNI_ERROR_CODE_PANIC = 11` is additive — no existing code is renumbered — and is
mirrored in the C header, the C# `KjarniErrorCode`, Go's `ErrPanic`, and Python's
`PANIC`. The cost of the profile change is a larger binary and landing pads the
optimiser must keep.

### An error message with an interior nul is no longer discarded

`set_last_error` built its `CString` with `CString::new(msg).ok()`, which yields
`None` on an interior nul and cleared the stored message rather than replacing it, so
`kjarni_last_error_message()` returned NULL for an error that had just been reported.
It now truncates at the first nul and keeps the leading, most specific part. For an ordinary error that lost a diagnostic; for a caught panic it
would have lost the only evidence the panic happened.

## 0.1.4

### Encoders now truncate where sentence-transformers does

Encoder models read `max_seq_length` from `sentence_bert_config.json` when the model
ships one, falling back to `max_position_embeddings` as before. For
`all-MiniLM-L6-v2` that changes the default from 512 to **256**, and for
`all-mpnet-base-v2` from 512 to **384**.

This is a behaviour change for long inputs. Anything under the limit is unaffected,
but text above it now produces the same embedding the reference Python
implementation produces, where previously it did not. The default RAG chunk of 1000
characters measures at a median of 286 tokens on ordinary prose, so most indexed
chunks were in the affected range. **Rebuild indexes built with an earlier version**
if you index documents longer than 256 tokens.

Pass `ModelLoadConfig::max_sequence_length` to override.

### Asking for more positions than a model has is now an error

Requesting a sequence length above the model's position-embedding table used to
succeed. Tokens past the table received no position embedding at all and the encoder
returned a normal-looking vector that was quietly wrong. This is now refused at load
with a message naming the request and the ceiling. A length derived from a config
file is clamped with a warning instead, so a malformed config cannot make a model
unloadable.

### `.kjq` carries the tuned sequence length

`scripts/quantize_model.py` folds `max_seq_length` into the config it packs, and the
byte loader reads it back. Without this the browser had no way to learn the number,
since reading `sentence_bert_config.json` needs a filesystem, and WASM would have
truncated at 512 while every native binding truncated at 256. **Regenerate `.kjq`
files** built with an earlier version.

### Vector search is faster and its ordering is now defined

`VectorStore::search` keeps a bounded top-k rather than sorting every candidate and
truncating, hoists the query norm out of the inner loop, and runs in parallel above
2048 vectors. On 384-dimensional vectors, best of five on a 24-core machine:

| Vectors | Before | After |
| ------- | ------ | ----- |
| 10,000 | 2.6 ms | 0.2 ms |
| 100,000 | 24.9 ms | 4.9 ms |
| 1,000,000 | 255 ms | 56 ms |

Results are unchanged. Ties now break on ascending index, which makes the ordering
total: without that the parallel scan could return a different permutation of
equally-scoring documents between runs.

WASM keeps the serial path, since rayon there needs a threaded build.

### A TypeScript package for the browser, published to npm

`npm i kjarni-wasm` gets embeddings, classification, reranking and chat running
in a Web Worker, so loading a model or generating a reply never freezes the page.
Every method returns a promise, and chat is an async iterator.

```ts
const kjarni = await Kjarni.load({ encoder: "/models/minilm-l6-v2-q8.kjq" });
for await (const piece of kjarni.chat("Explain RAG")) out.textContent += piece;
```

The raw wasm-bindgen bundle is still in `kjarni-wasm.tar.gz` for anyone who
would rather drive it directly.

### Browser generation actually streams

`WasmChat` ran the whole decode loop to completion and only then drained the
channel the engine had been streaming into, so callers could show nothing until
the reply was finished. Polling the loop together with its own drain fixes that
on wasm's single thread, and the channel goes back to being a small buffer that
applies real back-pressure rather than one sized to hold an entire response.

`generate_stream` exposes it to JavaScript.

### The WASM bundle is now tested in a browser

Everything testing `kjarni-wasm` ran the Rust natively, which covers the engine
and misses the artifact entirely: a broken import, a bundle compiled from stale
sources, a binding that only fails through wasm-bindgen's glue. A new CI job
loads the built bundle in Chromium and checks it encodes text correctly.

This was not hypothetical. The live demo served a bundle containing neither
classification nor chat for days while every test stayed green.

### C++ is built and tested in CI

The C ABI header had never been compiled by CI, and shipped in every release archive
unverified. A new job regenerates `kjarni.h` with cbindgen and diffs it against the
committed copy, compiles it as C11 under `-Wall -Wextra -Werror`, and runs the C++
wrapper's 61 checks under AddressSanitizer and UndefinedBehaviorSanitizer.

### Other

- `kjarni-wasm`'s 18 binding tests now run in CI; they were excluded when the crate
  could not build natively.
- The `.kjq` test fixtures are exported in CI from cached weights. They previously
  looked for a sibling checkout that CI does not have, so they skipped and reported
  green while testing nothing.
- `quantize_model.py` tolerates an unreadable `sentence_bert_config.json` rather than
  aborting, which is what a truncated or redirected download leaves behind.
