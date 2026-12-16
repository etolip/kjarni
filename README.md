<p align="center">
  <a href="https://kjarni.ai"><img src="https://raw.githubusercontent.com/kjarni-ai/kjarni/main/assets/kjarni-banner.png" alt="Kjarni" width="520"></a>
</p>

<h3 align="center">Run transformer models inside your program, in any language. Same output as PyTorch.</h3>

<p align="center">
  <a href="https://pypi.org/project/kjarni/"><img alt="PyPI" src="https://img.shields.io/pypi/v/kjarni?logo=pypi&logoColor=white&label=PyPI"></a>
  <a href="https://www.nuget.org/packages/Kjarni"><img alt="NuGet" src="https://img.shields.io/nuget/v/Kjarni?logo=nuget&label=NuGet"></a>
  <a href="https://crates.io/crates/kjarni"><img alt="crates.io" src="https://img.shields.io/crates/v/kjarni?logo=rust&label=crates.io"></a>
  <a href="https://pkg.go.dev/github.com/kjarni-ai/kjarni-go"><img alt="Go" src="https://pkg.go.dev/badge/github.com/kjarni-ai/kjarni-go.svg"></a>
  <a href="https://www.npmjs.com/package/kjarni-wasm"><img alt="npm" src="https://img.shields.io/npm/v/kjarni-wasm?logo=npm&label=npm"></a>
  <a href="https://github.com/kjarni-ai/kjarni/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/kjarni-ai/kjarni/actions/workflows/ci.yml/badge.svg"></a>
  <a href="#license"><img alt="License" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue"></a>
</p>

<p align="center">
  <a href="https://kjarni.ai/docs/"><b>Docs</b></a> ·
  <a href="#quickstart"><b>Quickstart</b></a> ·
  <a href="#what-it-can-do"><b>Capabilities</b></a> ·
  <a href="#same-output-as-pytorch"><b>Parity</b></a> ·
  <a href="#its-own-engine"><b>Engine</b></a> ·
  <a href="https://kjarni.ai/demo/"><b>Browser demo</b></a>
</p>

Kjarni is an inference engine written in Rust. It runs language, speech and vision models on your own machine (transcription, speakers, text to speech, embeddings, search, classification, translation, summarization and chat), from Python, C#, Go, C++, Rust, the command line or the browser.

It is one native library of about 28 MB. There's no Python runtime, no PyTorch, no ONNX export and no server to run. It is not a wrapper around llama.cpp, ONNX Runtime or LibTorch: the kernels, GPU shaders, tokenizers and model code are its own, and every model is tested against PyTorch.

## Quickstart

### 1. Install

```bash
curl -fsSL https://kjarni.ai/install.sh | sh     # Windows: irm https://kjarni.ai/install.ps1 | iex
```

### 2. Transcribe a recording, with who said what

```console
$ curl -fsSLO https://raw.githubusercontent.com/kjarni-ai/kjarni/main/crates/kjarni/tests/fixtures/two_speakers.flac
$ kjarni transcribe --speakers -t -m whisper-large-v3-turbo two_speakers.flac
[00:00.000 --> 00:10.400] Speaker 1: And so, my fellow Americans, ask not what your country can do for you, ask what you can do for your country.
[00:12.160 --> 00:13.040] Speaker 2: 1863
[00:13.040 --> 00:22.100] Speaker 2: Four score and seven years ago, our fathers brought forth on this continent a new nation,
[00:22.760 --> 00:29.000] Speaker 2: conceived in liberty and dedicated to the proposition that all men are created equal.
[00:29.460 --> 00:35.000] Speaker 1: And so my fellow Americans, ask not what
```

`kjarni diarize` gives just the speaker turns, as text, JSON or RTTM.

### 3. Make it talk

```bash
kjarni speak "Hello from Kjarni." -o hello.wav
kjarni speak --voice bm_george "Say [Kjarni](/kjˈɑɹni/) the way I want it said."   # plays aloud
```

American and British voices. Words can be given their pronunciation inline, or from a file with `--lexicon`.

### 4. Find photos by describing them

```console
$ kjarni image index ~/Pictures -o photos.json
$ kjarni image search photos.json "something to celebrate with" -k 3

  Results for something to celebrate with

    1. ./birthday_cake_candles.jpg
       ████████████████████  0.2519
    2. ./beach_holiday.png
       ████████████████░░░░  0.2027
    3. ./deep_forest.png
       ███████████████░░░░░  0.1892
```

Models download on first use and are cached. After that, everything works offline.

### 5. Put it in your own code

Sort text into labels you make up, with no training:

```python
from kjarni import Classifier

triage = Classifier("minilm-zeroshot", labels=["billing", "something is broken", "feature request", "praise"])
print(triage.classify("The export button crashes the app on Windows"))   # something is broken (91.9%)
print(triage.classify("I was charged twice this month"))                 # billing (85.8%)
```

Or run `kjarni serve --chat qwen3.5-2b` and get chat answers that always match your JSON schema, from any OpenAI client:

```python
from openai import OpenAI

client = OpenAI(base_url="http://127.0.0.1:8080/v1", api_key="unused")
reply = client.chat.completions.create(
    model="qwen3.5-2b",
    messages=[{"role": "user", "content": "Invoice 2291 from Acme, 1,250 EUR, due 30 January"}],
    response_format={"type": "json_schema", "json_schema": {"name": "invoice", "schema": {
        "type": "object",
        "properties": {"number": {"type": "string"}, "vendor": {"type": "string"},
                       "amount": {"type": "number"}, "currency": {"type": "string"},
                       "due": {"type": "string"}},
        "required": ["number", "vendor", "amount", "currency", "due"],
        "additionalProperties": False}}},
)
print(reply.choices[0].message.content)
# {"number": "2291", "vendor": "Acme", "amount": 1250, "currency": "EUR", "due": "30 January"}
```

<details>
<summary><b>The same classifier from C#, Go, C++ and Rust</b></summary>

```csharp
using var triage = new Classifier("minilm-zeroshot", labels: new[] { "billing", "something is broken", "feature request", "praise" });
Console.WriteLine(triage.Classify("I was charged twice this month").Label);   // billing
```

```go
c, _ := kjarni.NewClassifier("minilm-zeroshot", kjarni.WithLabels("billing", "something is broken", "feature request", "praise"))
defer c.Close()
r, _ := c.Classify("I was charged twice this month")
fmt.Println(r.Label) // billing
```

```cpp
#include "kjarni.hpp"

auto triage = kjarni::Classifier::create({.model = "minilm-zeroshot",
                                          .labels = {"billing", "something is broken", "feature request", "praise"}});
std::cout << (*triage->classify("I was charged twice this month"))[0].name;  // billing
```

```rust
let triage = kjarni::Classifier::builder("minilm-zeroshot")
    .labels(vec!["billing", "something is broken", "feature request", "praise"])
    .build()
    .await?;
println!("{}", triage.classify("I was charged twice this month").await?.label); // billing
```

In the browser, `kjarni-wasm` loads model files you serve and runs them in a Web Worker: [its guide](crates/kjarni-wasm/ts/README.md), and [`quickstart.html`](crates/kjarni-wasm/examples/quickstart.html), which runs with nothing installed.
</details>

| Language | Install |
| --- | --- |
| Python | `pip install kjarni` |
| C# / .NET | `dotnet add package Kjarni` |
| Go | `go get github.com/kjarni-ai/kjarni-go@latest` |
| Rust | `cargo add kjarni` |
| C / C++ | header and library from [Releases](https://github.com/kjarni-ai/kjarni/releases); [C++ guide](crates/kjarni-ffi/examples/cpp/README.md) |
| Browser | `npm i kjarni-wasm` |
| CLI | `install.sh` above, or [Releases](https://github.com/kjarni-ai/kjarni/releases) |

More on each: [kjarni.ai/docs/languages](https://kjarni.ai/docs/languages/).

Runs on Linux (x64 and ARM64), Windows x64 and macOS ARM64; Linux needs only glibc 2.17 ([platforms](https://kjarni.ai/docs/hardware/#platforms)). Release libraries are built by CI from the tagged commit, with `SHA256SUMS` and signed provenance you can check with `gh attestation verify` ([how](https://kjarni.ai/docs/faq/#can-i-trust-the-prebuilt-libraries)). Kjarni collects no telemetry.

## What it can do

Every native binding goes through the same C ABI, so the same input gives the same output in all of them.

| Capability | Models | Rust · C# · Go · Python · C++ · CLI | Browser |
| --- | --- | :-: | :-: |
| **Speech to text**, with word times, SRT/VTT subtitles, and live from the microphone or what the computer plays | Whisper (small to large-v3-turbo), Qwen3-ASR, Kyutai STT | ✓ | ✓ Whisper |
| **Who spoke when** (speaker diarization), with a transcript, live, or on its own | Nemotron 3 Diarization | ✓ | |
| **Text to speech**, American and British voices, your own pronunciations | Kokoro-82M | ✓ | ✓ |
| **Pronunciation**: a word to IPA, about 100 languages | CharsiuG2P ByT5 | ✓ | |
| **Embeddings and similarity** | MiniLM, MPNet, nomic-embed, BGE-M3, multilingual E5 | ✓ | ✓ |
| **Semantic and hybrid search** (BM25 + vectors), no vector database | any embedder + cross-encoder | ✓ | ✓ |
| **Reranking** | MS MARCO cross-encoder | ✓ | ✓ |
| **Classification**: sentiment, emotion, toxicity, zero-shot labels | BERT, RoBERTa, DistilBERT families | ✓ | ✓ fixed labels |
| **Named entities** | DistilBERT-NER | ✓ (not C++) | |
| **Translation** | Marian (opus-mt), T5 | ✓ | |
| **Summarization** | BART, DistilBART | ✓ | |
| **Chat and generation**, streaming, tool calls, JSON schema | Llama 3.x, Qwen 2.5, Qwen 3.5, Mistral, Phi-3.5, DeepSeek-R1 distill, GGUF Q4_K/Q6_K/Q8_0 | ✓ | ✓ |
| **Image search by description** | CLIP | ✓ | |

Models are named (`whisper-small`, `kokoro-82m`, `bge-m3`) and download on first use. Any Hugging Face folder in a supported architecture loads with `--model-path`. The full list, with each original Hugging Face model: `kjarni model list`, or [kjarni.ai/docs/models](https://kjarni.ai/docs/models/).

**As a server.** `kjarni serve` speaks OpenAI's API (chat, completions, embeddings, audio transcriptions and speech) plus rerank, classify, translate, summarize, entity and diarization endpoints, so OpenAI's client libraries work by changing the base URL. It listens on 127.0.0.1 only; `--host 0.0.0.0 --api-key KEY` opens it to other machines. [Endpoints →](https://kjarni.ai/docs/server/)

**For AI agents.** `kjarni mcp` gives Claude Code, Cursor and other MCP clients local tools: search a folder (documents, PDFs, code, recordings), find photos by description, transcribe, summarize, classify and rerank. Nothing leaves the machine. `claude mcp add kjarni -- kjarni mcp` adds it to Claude Code; [other clients →](https://kjarni.ai/docs/mcp/)

## Same output as PyTorch

Every model Kjarni ships is checked against the reference implementation, in CI and in a nightly run over the real weights:

- **Encoders and seq2seq models** (every embedder, classifier, reranker, translator, summarizer and G2P model in the registry) are compared to PyTorch/transformers on the CPU and the GPU.
- **Embeddings** agree to within 1e-6 on the CPU and 2.2e-6 on the GPU. Rerank scores, class probabilities and CLIP agree to within 5e-6.
- **Summaries, translations and greedy chat replies** come out word for word the same as PyTorch on the CPU.
- **Speech:** Whisper's transcript is the same on the CPU and GPU. Kokoro's audio matches its PyTorch code, and diarization matches transformers' speaker segments to within a frame.
- **Quantised GGUF models** are compared with llama.cpp on the same file, the reference for that format.

## Its own engine

Kjarni does not wrap ONNX Runtime, LibTorch or llama.cpp, and it is not a fork of any of them. The runtime is its own, written in Rust:

- **CPU:** hand-tuned SIMD kernels (AVX2/FMA on x86, NEON on ARM), a BF16 path, and quantised matrix kernels for GGUF's Q4_K, Q6_K and Q8_0.
- **GPU:** its own WGSL compute shaders on WebGPU: Vulkan, DX12 and Metal, on NVIDIA, AMD, Intel and Apple, with no CUDA to install. The same shaders run in the browser.
- **Browser:** the engine compiles to WebAssembly (SIMD on the CPU, WebGPU where there is one).
- **Models:** each architecture's code is its own (BERT, T5, BART, Marian, Whisper, Qwen3-ASR, Kyutai, Kokoro, Nemotron diarization, Llama, Qwen, Mistral, Phi, CLIP), with its own tokenizers, audio front ends and samplers.
- **Files:** safetensors and GGUF, read memory-mapped from disk. One shared library that needs only the system C libraries.

## Speed and size

The main advantage is overhead: Kjarni installs in 28 MB, starts in a tenth of a second and needs no Python. Speed is competitive with PyTorch on the CPU. On the GPU it trails the CUDA engines, and runs on hardware they don't.

| | Kjarni | PyTorch + sentence-transformers | ONNX Runtime + tokenizers |
| --- | --: | --: | --: |
| Installed size (pip) | **28 MB** | 1.4 GB (CPU) · 6.0 GB (default) | 191 MB |
| Start to first embedding | **91 ms** | 2.8 s | |
| Whisper small, CPU | 10.7× real time | 10.6× (openai-whisper) | |

Measured on one Linux machine (i7-13700, RTX A2000). Every number, chart and method: [bench/BENCHMARKS.md](bench/BENCHMARKS.md).

## Documentation

| Guide | What it covers |
| --- | --- |
| [Install](https://kjarni.ai/docs/install/) | Every package, the CLI, platforms |
| [Languages](https://kjarni.ai/docs/languages/) | Python, C#, Go, C++, Rust and the browser |
| [Command line](https://kjarni.ai/docs/cli/) | Every `kjarni` command |
| [Server](https://kjarni.ai/docs/server/) | The OpenAI-compatible API |
| [MCP](https://kjarni.ai/docs/mcp/) | Local tools for AI agents |
| [Models](https://kjarni.ai/docs/models/) | Every model, its size, and loading your own |
| [Hardware](https://kjarni.ai/docs/hardware/) | CPUs, GPUs, memory |
| [Offline](https://kjarni.ai/docs/offline/) | Air-gapped installs and pre-downloaded models |
| [FAQ](https://kjarni.ai/docs/faq/) | Common questions |
| [C API reference](https://kjarni.ai/reference/) | Every function in `kjarni.h` |
| [Blog](https://kjarni.ai/blog/) | Walk-throughs: speech to text, diarization, search, local chat and more |
| [Building from source](CONTRIBUTING.md) | Workspace layout, tests, contributing |

## Community

Feedback is the most useful contribution: what worked, what broke, what's missing. Open an [issue](https://github.com/kjarni-ai/kjarni/issues) or a [discussion](https://github.com/kjarni-ai/kjarni/discussions). PRs are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

<sub>The name is Icelandic [ˈkʰjartnɪ]. It means "core."</sub>

## License

MIT or Apache-2.0, at your option, including commercial and on-premise use.
