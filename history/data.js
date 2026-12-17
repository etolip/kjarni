window.BENCHMARK_DATA = {
  "lastUpdate": 1797496366932,
  "repoUrl": "https://github.com/kjarni-ai/kjarni",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "856712dc673b09350ae259ab0de12e5a211ed914",
          "message": "Update the benchmark action so custom results are accepted (#97)",
          "timestamp": "2026-11-03T08:54:18Z",
          "tree_id": "2b1168e3329b9601b90551c34b1a4a504e8c69ba",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/856712dc673b09350ae259ab0de12e5a211ed914"
        },
        "date": 1793697339491,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 482.89,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.28,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 442.25,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.898"
          },
          {
            "name": "macos-arm64 decode",
            "value": 6.36,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.790"
          },
          {
            "name": "windows-x64 embed",
            "value": 469.74,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.38,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cc6ba6229703ef5e89edc70fe37954f970233d4c",
          "message": "Add NEON kernels for quantized weights, RoPE and norms (#98)\n\n* Add NEON kernels for quantized weights, RoPE and norms\n\nQ8_0, Q4_K and Q6_K ran scalar on ARM. Adds those, a 4x3 f32 tile and\ncolumn-parallel batches, and gives f32 and bf16 four running sums. Fixes the\nbatched f32 paths leaving output unwritten without AVX2. Runs the library tests\non macOS in CI.\n\n* test",
          "timestamp": "2026-11-03T09:25:14Z",
          "tree_id": "2db2a3ecbd11d61678d94c1bd6c968538b83f817",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/cc6ba6229703ef5e89edc70fe37954f970233d4c"
        },
        "date": 1793698720417,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 691.35,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.010"
          },
          {
            "name": "linux-x64 decode",
            "value": 43.67,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.011"
          },
          {
            "name": "macos-arm64 embed",
            "value": 569.15,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 decode",
            "value": 45.25,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 4.594"
          },
          {
            "name": "windows-x64 embed",
            "value": 467.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.987"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.73,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.023"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6d2bb01c127f9a5be192886a2efd5ff8d32b06f7",
          "message": "Release/0.4.2 (#99)\n\n* Index greyscale JPEGs instead of skipping them\n\nThe JPEG decoder returns one channel for a single-component image even when\nRGB is requested, so black-and-white photos failed the size check and were\nleft out of the image index. Expands them to RGB, with a test on a real\ngreyscale JPEG.\n\n* Keep generating when a character spans several tokens\n\nA token that only starts a multi-byte character decoded to U+FFFD and was sent,\nand the next step skipped the model, so replies stopped at the first such\ncharacter. The unfinished character is now held back until it is complete, and\nthe model sees every token. Speculative decoding decodes the generated run as a\nwhole for the same reason.\n\n* Release 0.4.2\n\n* Format the multi-byte character test",
          "timestamp": "2026-11-03T12:53:25Z",
          "tree_id": "a52d8b6fca01e87166cdb0684ac9392f30b1083f",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/6d2bb01c127f9a5be192886a2efd5ff8d32b06f7"
        },
        "date": 1793712123768,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 386.5,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 21.65,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 401.65,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.11,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.971"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.11,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.013"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8809fdeffa58e4492025366e42f083d46e7d6636",
          "message": "Keep model download messages off stdout (#100)\n\nThe banner printed before a model download went to stdout and ignored\nquiet, so the first `kjarni similarity -q` on a machine printed the\nbanner ahead of the score, and library callers such as ImageIndex wrote\nit into the host program's stdout. It now goes to stderr and is skipped\nwhen quiet is set.",
          "timestamp": "2026-11-03T13:12:40Z",
          "tree_id": "ccef7f1bd1c3abd168ab6f9be284b080f336f32e",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/8809fdeffa58e4492025366e42f083d46e7d6636"
        },
        "date": 1793712623823,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 487.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.52,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 712.66,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.024"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.91,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 3.579"
          },
          {
            "name": "windows-x64 embed",
            "value": 741.97,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 0.987"
          },
          {
            "name": "windows-x64 decode",
            "value": 19.69,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8809fdeffa58e4492025366e42f083d46e7d6636",
          "message": "Keep model download messages off stdout (#100)\n\nThe banner printed before a model download went to stdout and ignored\nquiet, so the first `kjarni similarity -q` on a machine printed the\nbanner ahead of the score, and library callers such as ImageIndex wrote\nit into the host program's stdout. It now goes to stderr and is skipped\nwhen quiet is set.",
          "timestamp": "2026-11-03T13:12:40Z",
          "tree_id": "ccef7f1bd1c3abd168ab6f9be284b080f336f32e",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/8809fdeffa58e4492025366e42f083d46e7d6636"
        },
        "date": 1793713597840,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 481.98,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.46,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "macos-arm64 embed",
            "value": 407.9,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.56,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.989"
          },
          {
            "name": "windows-x64 embed",
            "value": 553.89,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 18.29,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b0ec58ffaadf1b7d9ddc964983b524b70f39d27",
          "message": "Release/0.4.3 (#101)\n\n* Decode MP3, FLAC and Ogg Vorbis for transcription\n\nThe docs, CLI help and every binding listed these formats, but the symphonia\nfeature they needed was an empty placeholder, so release builds failed on\nanything but WAV. Decodes them with symphonia, pure Rust like hound, and shares\nthe WAV path's mixdown and resampling. Tested against a WAV tone written in all\nfour formats: FLAC matches sample for sample, MP3 and Vorbis keep length, rate\nand pitch.\n\n* Print timestamps from kjarni transcribe without --no-stream\n\nStreamed tokens carry no times, so --timestamps was ignored unless streaming\nwas also turned off. The flag now waits for the full result. The --model-path\nhelp, two sentences run together, now says the flag is not supported yet.\n\n* Count documents written in indexing progress\n\nEmbedding progress was reported before each batch was embedded, so the last\nreport was the count before the final batch, and a small index printed\n\"Indexed 0 documents\". It is now reported after each batch is written.\n\n* Name a model the Python Reranker accepts in its docstring\n\n\"cross-encoder-minilm\" is rejected as an unknown model. Adds the first\nReranker test, which loads the documented model and pins its scores.\n\n* Load the library on Windows in the Go binding\n\npurego has Dlopen and Dlsym only on Unix, so the module did not compile for\nWindows. Windows now uses LoadLibrary and GetProcAddress.\n\n* Test the Go binding on Windows in CI\n\ngo-test ran only on Linux, which is how a Windows build failure shipped. Every\npush now vets the module for Windows, and build-windows runs the Go unit and\nintegration tests against the DLL it built. The Python job downloads the\nreranker model its new test needs.\n\n* Release 0.4.3",
          "timestamp": "2026-11-03T22:28:52Z",
          "tree_id": "be2820876e93b30cdc6e7e00131ead3a235ff659",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/3b0ec58ffaadf1b7d9ddc964983b524b70f39d27"
        },
        "date": 1793746297784,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 486.73,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.990"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.74,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.010"
          },
          {
            "name": "macos-arm64 embed",
            "value": 371.25,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.051"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.06,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.987"
          },
          {
            "name": "windows-x64 embed",
            "value": 535.31,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.985"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b0ec58ffaadf1b7d9ddc964983b524b70f39d27",
          "message": "Release/0.4.3 (#101)\n\n* Decode MP3, FLAC and Ogg Vorbis for transcription\n\nThe docs, CLI help and every binding listed these formats, but the symphonia\nfeature they needed was an empty placeholder, so release builds failed on\nanything but WAV. Decodes them with symphonia, pure Rust like hound, and shares\nthe WAV path's mixdown and resampling. Tested against a WAV tone written in all\nfour formats: FLAC matches sample for sample, MP3 and Vorbis keep length, rate\nand pitch.\n\n* Print timestamps from kjarni transcribe without --no-stream\n\nStreamed tokens carry no times, so --timestamps was ignored unless streaming\nwas also turned off. The flag now waits for the full result. The --model-path\nhelp, two sentences run together, now says the flag is not supported yet.\n\n* Count documents written in indexing progress\n\nEmbedding progress was reported before each batch was embedded, so the last\nreport was the count before the final batch, and a small index printed\n\"Indexed 0 documents\". It is now reported after each batch is written.\n\n* Name a model the Python Reranker accepts in its docstring\n\n\"cross-encoder-minilm\" is rejected as an unknown model. Adds the first\nReranker test, which loads the documented model and pins its scores.\n\n* Load the library on Windows in the Go binding\n\npurego has Dlopen and Dlsym only on Unix, so the module did not compile for\nWindows. Windows now uses LoadLibrary and GetProcAddress.\n\n* Test the Go binding on Windows in CI\n\ngo-test ran only on Linux, which is how a Windows build failure shipped. Every\npush now vets the module for Windows, and build-windows runs the Go unit and\nintegration tests against the DLL it built. The Python job downloads the\nreranker model its new test needs.\n\n* Release 0.4.3",
          "timestamp": "2026-11-03T22:28:52Z",
          "tree_id": "be2820876e93b30cdc6e7e00131ead3a235ff659",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/3b0ec58ffaadf1b7d9ddc964983b524b70f39d27"
        },
        "date": 1793746352717,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 666.4,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 41.21,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 362.48,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.984"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.16,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.943"
          },
          {
            "name": "windows-x64 embed",
            "value": 469.69,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.55,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.026"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4c8446a51171abc24ffd3afafc4979e2e9d7b130",
          "message": "0.4.4: search_images and folder index sync in MCP, Qwen BOS and GPT-2 CPU fi (#103)",
          "timestamp": "2026-11-04T10:32:59Z",
          "tree_id": "453b347c3f78198fc92f7dd3eac454b8acbcac6c",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/4c8446a51171abc24ffd3afafc4979e2e9d7b130"
        },
        "date": 1793789558073,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 484.72,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.6,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 649.27,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.084"
          },
          {
            "name": "macos-arm64 decode",
            "value": 44.56,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.032"
          },
          {
            "name": "windows-x64 embed",
            "value": 565.6,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 19.36,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.021"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8fa0d68a24cbfe189082adafbe3ff20534fbe62a",
          "message": "Release 0.4.4 (#104)",
          "timestamp": "2026-11-04T11:36:38Z",
          "tree_id": "d0fa8543f928ab04ae6714dc8af316b49336f12f",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/8fa0d68a24cbfe189082adafbe3ff20534fbe62a"
        },
        "date": 1793793496158,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 434.99,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 31.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 500.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.035"
          },
          {
            "name": "macos-arm64 decode",
            "value": 29.04,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.756"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.71,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.61,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8fa0d68a24cbfe189082adafbe3ff20534fbe62a",
          "message": "Release 0.4.4 (#104)",
          "timestamp": "2026-11-04T11:36:38Z",
          "tree_id": "d0fa8543f928ab04ae6714dc8af316b49336f12f",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/8fa0d68a24cbfe189082adafbe3ff20534fbe62a"
        },
        "date": 1793824590308,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.91,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 24.39,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 415.67,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.007"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.71,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.047"
          },
          {
            "name": "windows-x64 embed",
            "value": 945.12,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.010"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4ab39abd7f100f04cc9158a2498676ba9e126162",
          "message": "Fix/qwen test prompts (#105)",
          "timestamp": "2026-11-04T22:34:43Z",
          "tree_id": "2c3404189f37412a18a344e79f3dbca021bd1363",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/4ab39abd7f100f04cc9158a2498676ba9e126162"
        },
        "date": 1793833041575,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 482.34,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.59,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 592.92,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.968"
          },
          {
            "name": "macos-arm64 decode",
            "value": 46.15,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.087"
          },
          {
            "name": "windows-x64 embed",
            "value": 474.55,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.74,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "df0230e2b86a9ec607b93d748f9dbb852fee2785",
          "message": "Add named-entity recognition and load models without tokenizer.json (#106)",
          "timestamp": "2026-11-05T08:13:41Z",
          "tree_id": "58f4b610d6526664546a2b67dd3c2dd6d65b63ec",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/df0230e2b86a9ec607b93d748f9dbb852fee2785"
        },
        "date": 1793867449609,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 485.32,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.62,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "macos-arm64 embed",
            "value": 429.58,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.026"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.06,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.763"
          },
          {
            "name": "windows-x64 embed",
            "value": 553.53,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.987"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.14,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.981"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b60b812ba8bcab94fc9802da38b8b45cf63af64b",
          "message": "Chat with model folders and load SentencePiece tokenizers (#107)",
          "timestamp": "2026-11-05T08:53:14Z",
          "tree_id": "1b656fec6125a0716115d1a5a941dfbe22cac99e",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/b60b812ba8bcab94fc9802da38b8b45cf63af64b"
        },
        "date": 1793870249297,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "macos-arm64 embed",
            "value": 496.7,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.918"
          },
          {
            "name": "macos-arm64 decode",
            "value": 35.72,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.980"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.58,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.45,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.013"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "def987750c99792f7be7734f417457a0f20d42e8",
          "message": "Benchmark: count a 99-word decode as a full run (#109)",
          "timestamp": "2026-11-05T17:05:59Z",
          "tree_id": "08b3da1ea21ee8230f4e2ec990d310b02b91eb73",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/def987750c99792f7be7734f417457a0f20d42e8"
        },
        "date": 1793899630748,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 436.32,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 24.7,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 586.74,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 decode",
            "value": 37.8,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.013"
          },
          {
            "name": "windows-x64 embed",
            "value": 475.01,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.93,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "08f21f683d4d6cc4e52ba262d90ac33d92f26883",
          "message": "Load summarize, translate and transcribe models from folders; 0.5.0 (#108)",
          "timestamp": "2026-11-08T10:51:17Z",
          "tree_id": "8353a82923d0640f9bf522f0a70f218c43114553",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/08f21f683d4d6cc4e52ba262d90ac33d92f26883"
        },
        "date": 1794135845901,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.82,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.9,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 605.66,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 decode",
            "value": 38.73,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.965"
          },
          {
            "name": "windows-x64 embed",
            "value": 967.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.976"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.96,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.015"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6dc3dd5f2727418ab2b23681d9b771396e150d31",
          "message": "Split the ner module into a folder like the other tasks (#110)",
          "timestamp": "2026-11-08T14:59:42Z",
          "tree_id": "61b1d9c88d019b6913b478f69ae89bf44b059fa6",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/6dc3dd5f2727418ab2b23681d9b771396e150d31"
        },
        "date": 1794151006829,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 492.1,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.74,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 638.27,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.067"
          },
          {
            "name": "macos-arm64 decode",
            "value": 44.29,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.170"
          },
          {
            "name": "windows-x64 embed",
            "value": 557.1,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 28.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.007"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6dc3dd5f2727418ab2b23681d9b771396e150d31",
          "message": "Split the ner module into a folder like the other tasks (#110)",
          "timestamp": "2026-11-08T14:59:42Z",
          "tree_id": "61b1d9c88d019b6913b478f69ae89bf44b059fa6",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/6dc3dd5f2727418ab2b23681d9b771396e150d31"
        },
        "date": 1794707483434,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 434.37,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.085"
          },
          {
            "name": "macos-arm64 embed",
            "value": 544.95,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.039"
          },
          {
            "name": "macos-arm64 decode",
            "value": 40.68,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.256"
          },
          {
            "name": "windows-x64 embed",
            "value": 556.98,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 decode",
            "value": 28.4,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "973363112a1bcb0bfe88a93ec20295105d8e892d",
          "message": "Add zero-shot classification (#111)\n\nClassifier::zero_shot, zero_shot_with and zero_shot_batch pick among\nlabels given at run time with a natural-language-inference model, as\ntransformers' pipeline(\"zero-shot-classification\") does: each label goes\ninto a hypothesis (\"This example is {}.\"), and the scores are a softmax\nof the entailment logits across labels, or entailment against\ncontradiction per label with multi_label. SequenceClassifier gains\npredict_logits_pairs for the (text, hypothesis) pairs.\n\nThe registry gets minilm-zeroshot, cross-encoder/nli-MiniLM2-L6-H768\n(82M). On twelve product-review sentences it picked the right aspect for\neleven; xtremedistil-l6-h256-zeroshot (13M) got five.\n\nkjarni classify takes the candidates with --labels when the model is\nzero-shot, a registry zero-shot model or a folder with an entailment\nlabel, plus --hypothesis and --multi-label.\n\nScores are pinned to transformers 4.57 in float32 on the CPU.",
          "timestamp": "2026-11-15T13:12:21Z",
          "tree_id": "f024445dd7b5b804b5e36bf221c0d910abfbcdcd",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/973363112a1bcb0bfe88a93ec20295105d8e892d"
        },
        "date": 1794749656455,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.04,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.85,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 embed",
            "value": 463.64,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.95,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.081"
          },
          {
            "name": "windows-x64 embed",
            "value": 466.94,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.37,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26c464ce3867917261c1c5c1f851a4ff720c4657",
          "message": "Add kjarni serve, an OpenAI-compatible HTTP server; 0.5.1 (#112)\n\nChat, completions, embeddings, speech-to-text and the model list follow\nOpenAI's API, so its client libraries work by changing the base URL.\nReranking follows Cohere's and Jina's format; classification (including\nzero-shot), translation, summarization and entity recognition use Kjarni's\nown. Models load on their first request and stay loaded.\n\nThe Rust API gains what the server needed: Chat::render_messages and\nreply_prefix, Generator::count_tokens and max_new_tokens,\nEmbedder::count_tokens and Transcriber::with_settings.\n\nVersions move to 0.5.1, which also ships zero-shot classification.",
          "timestamp": "2026-11-15T16:12:59Z",
          "tree_id": "097a13aa8a9105c78779cf7acc836e08318ab04d",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/26c464ce3867917261c1c5c1f851a4ff720c4657"
        },
        "date": 1794760600202,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.02,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 25.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 370.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.906"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.8,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.724"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.15,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.84,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26c464ce3867917261c1c5c1f851a4ff720c4657",
          "message": "Add kjarni serve, an OpenAI-compatible HTTP server; 0.5.1 (#112)\n\nChat, completions, embeddings, speech-to-text and the model list follow\nOpenAI's API, so its client libraries work by changing the base URL.\nReranking follows Cohere's and Jina's format; classification (including\nzero-shot), translation, summarization and entity recognition use Kjarni's\nown. Models load on their first request and stay loaded.\n\nThe Rust API gains what the server needed: Chat::render_messages and\nreply_prefix, Generator::count_tokens and max_new_tokens,\nEmbedder::count_tokens and Transcriber::with_settings.\n\nVersions move to 0.5.1, which also ships zero-shot classification.",
          "timestamp": "2026-11-15T16:12:59Z",
          "tree_id": "097a13aa8a9105c78779cf7acc836e08318ab04d",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/26c464ce3867917261c1c5c1f851a4ff720c4657"
        },
        "date": 1794761792421,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 657.02,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.982"
          },
          {
            "name": "linux-x64 decode",
            "value": 24.13,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 398.61,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.959"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.26,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.267"
          },
          {
            "name": "windows-x64 embed",
            "value": 464.46,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.992"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.84,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "62fc5241e8e0fa1ac88d68f8c9a329311f3d3972",
          "message": "Add Qwen 3.5 (hybrid Gated DeltaNet) on the CPU (#114)\n\nQwen 3.5 interleaves three Gated DeltaNet layers with each gated\nfull-attention layer. This adds the architecture as qwen3_5, text only:\na multimodal checkpoint loads its decoder and skips the vision tower and\nMTP head.\n\n- Gated attention: sigmoid output gate, per-head q/k norm, partial\n  rotary (64 of 256 dims).\n- Gated DeltaNet: causal depthwise conv1d, l2-normalized q/k, gated\n  delta-rule recurrence, gated RMSNorm.\n- HybridCache: KV cache for attention layers plus conv window and\n  recurrent state per DeltaNet layer, with snapshots at each prefill end\n  and 16 tokens before it so the prefix cache can reuse them.\n- Cache::reusable_prefix lets a cache report how much of a prefix it can\n  keep; speculation refuses caches that cannot rewind.\n- Chat template matching transformers' rendering (non-thinking mode).\n- Registry: Qwen3.5-0.8B, 2B and 4B; folder detection for\n  Qwen3_5ForConditionalGeneration and Qwen3_5ForCausalLM; CLI and chat.\n\nTests: a tiny committed checkpoint checked against transformers (grouped\nvalue heads, untied head, text-only prefix), plus ignored parity tests\nfor 0.8B and 4B pinned to transformers 5.16.1 logits and greedy output.",
          "timestamp": "2026-11-15T20:04:52Z",
          "tree_id": "612ad7d8a235ae94b3ee66c9804fd3bc55032ad2",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/62fc5241e8e0fa1ac88d68f8c9a329311f3d3972"
        },
        "date": 1794774031423,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 437.54,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.38,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.982"
          },
          {
            "name": "macos-arm64 embed",
            "value": 501.5,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.142"
          },
          {
            "name": "macos-arm64 decode",
            "value": 33.56,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.972"
          },
          {
            "name": "windows-x64 embed",
            "value": 991.57,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.45,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.978"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7f4514fcbdd75336ab3f6df1ae57a62c2194ef7b",
          "message": "Load Qwen 3.5 from GGUF; add Q5_K; commit the tiny test checkpoint (#115)\n\n* Load Qwen 3.5 from GGUF; add Q5_K; commit the tiny test checkpoint\n\nQwen 3.5 GGUFs written by llama.cpp's converter now load, from the\nregistry with --gguf (unsloth's Q4_K_M for 0.8B, 2B and 4B) or with\n--model-path.\n\n- Name mapping for the Gated DeltaNet tensors (attn_qkv, attn_gate,\n  ssm_alpha, ssm_beta, ssm_conv1d, ssm_a, ssm_dt, ssm_norm, ssm_out) and\n  Qwen 3.5's post_attention_norm and q/k norms.\n- The converter's changes are undone where they matter: norms already\n  carry their +1, ssm_a is -exp(A_log), conv1d is 2-D, and value heads\n  are tiled, so head h reads key head h % num_key_heads.\n- Newer files that merge attn_qkv with attn_gate and ssm_beta with\n  ssm_alpha load through row slices of the merged tensor.\n- The config comes from qwen35.* metadata, including recurrent_layers,\n  and leaves out the multi-token-prediction block.\n\nQ5_K: block type, dequantization matching ggml, an integer dot product\nagainst Q8_K activations, and the matmul. Every Q4_K_M Qwen 3.5 file\nstores some tensors as Q5_K. A Q5_K tensor on the GPU is an error.\n\nGGUF loading: the tensor data start is taken from the end of the last\ntensor rather than the sum of sizes, which fell short whenever tensors\nwere padded.\n\nThe tiny Qwen 3.5 checkpoint's model.safetensors was ignored by\n*.safetensors, so CI could not load it; test fixtures are now excluded\nfrom that rule.\n\nTests: Q5_K dequantization pinned to gguf-py on a real block; tiny.gguf\n(make_gguf.py) against the transformers values, covering tiled heads,\nmerged tensors and recurrent_layers; ignored Q4_K_M tests on 0.8B and 4B\nagainst the f32 transformers greedy output.\n\n* Build Qwen 3.5's GGUF config on wasm, where GgufLoader is compiled out",
          "timestamp": "2026-11-15T22:23:21Z",
          "tree_id": "a62cbcdd9b5fbe745492ecb07cf8ab1ad5cee93d",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/7f4514fcbdd75336ab3f6df1ae57a62c2194ef7b"
        },
        "date": 1794782774267,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 634.26,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 26.06,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.007"
          },
          {
            "name": "macos-arm64 embed",
            "value": 376.57,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.32,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.946"
          },
          {
            "name": "windows-x64 embed",
            "value": 466.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.44,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.991"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9204e947962c00d7ce71ee230906c1534a113901",
          "message": "Add kjarni agent, tool calling, and faster K-quant kernels (#116)\n\n- kjarni agent: a terminal assistant with file, shell, web and memory\n  tools, approvals for writes/commands/network, saved sessions\n  (-c, --resume), one-shot -p, and summary folding past 16k tokens.\n  The agent is also a library module, kjarni::agent, with a Tool trait.\n- Tool calling: Qwen 3.5's template renders tools, calls and results as\n  transformers does; parse_tool_calls reads Qwen 3.5 XML and Qwen 2.5/3\n  JSON calls. Jinja templates that read `tools` receive them.\n- kjarni serve: /v1/chat/completions takes tools, tool_calls and tool\n  messages and returns tool_calls, streamed or not; tool_choice auto/none.\n- AVX2 Q5_K and Q6_K dot products and integer Q4_K accumulation, bit-exact\n  with the scalar code; a faster Gated DeltaNet recurrence.\n- GGUF K-quant token tables stay quantized: the 4B peaks at 4.0 GB, not 6.0.",
          "timestamp": "2026-11-16T08:21:29Z",
          "tree_id": "796af0b07f3565db3443de0aab7de7fd51a64ff6",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/9204e947962c00d7ce71ee230906c1534a113901"
        },
        "date": 1794818671576,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 443.92,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.77,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.454"
          },
          {
            "name": "macos-arm64 embed",
            "value": 659.69,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.056"
          },
          {
            "name": "macos-arm64 decode",
            "value": 44.54,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.976"
          },
          {
            "name": "windows-x64 embed",
            "value": 687.84,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 28.94,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.338"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d4e5a7ddf49a8584f258769ad3f48035528b5c3",
          "message": "Sort the Embeddings import in loaders/embeddings.rs (cargo fmt) (#117)",
          "timestamp": "2026-11-16T08:41:14Z",
          "tree_id": "5c2e37ed06e5a9e6f1f07a5474af1d75b1f14702",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/0d4e5a7ddf49a8584f258769ad3f48035528b5c3"
        },
        "date": 1794819747363,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 657.93,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.88,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 embed",
            "value": 559.86,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.927"
          },
          {
            "name": "macos-arm64 decode",
            "value": 38.14,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.930"
          },
          {
            "name": "windows-x64 embed",
            "value": 608.86,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.75,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "wsj040303@gmail.com",
            "name": "ledd",
            "username": "wsj040303"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d36729167163b0243831b770c144326e2eb96eea",
          "message": "Document index write-lock limits on network drives (#113)\n\n* docs: explain index write locks on network drives\n\n* docs: clarify cross-machine index locking\n\n---------\n\nCo-authored-by: wsj <279978307+wsj040303@users.noreply.github.com>",
          "timestamp": "2026-11-16T10:26:49Z",
          "tree_id": "0f49925f1a3c386ab545518b455062e6f2936ba3",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/d36729167163b0243831b770c144326e2eb96eea"
        },
        "date": 1794826387274,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 432.98,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.31,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 354.23,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.887"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.29,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.985"
          },
          {
            "name": "windows-x64 embed",
            "value": 469.13,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.41,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.979"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b3328a13d71a6219c11aab1076e7f39b204c295b",
          "message": "Tests/coverage (#118)\n\n* Add tests where coverage was thin; fix config overrides and a serve error\n\nCoverage over every test, ignored ones included, run single-threaded:\n84.2% of lines, 81.9% of production lines. Tests added where it was thin:\n\n- kjarni config: defaults, task settings, per-model overrides, load\n  settings, dtype parsing, loading files and the cache dir (was 0%).\n- agent tool helpers: default summary, argument parsing, access names.\n- agent on a real model: qwen3.5-0.8b reads a file and answers from it,\n  through Chat's AgentModel implementation (was 0%).\n- agent CLI slash commands: quit, clear, forget, sessions (was 0%).\n- serve: streamed /v1/completions (never tested), context overflow,\n  tool-call argument forms, tool and tool_choice validation.\n- ffi: cancel tokens and the reranker, with results matching the library\n  (both were 0%).\n\nFixes found while reading uncovered code:\n\n- [models.\"qwen3.5-4b\"] in kjarni.toml never matched; only the dashed\n  key did. Both forms now match.\n- A model's quantize_embeddings setting was parsed and ignored.\n- /v1/completions named `messages` instead of `prompt` on a context\n  overflow.\n\nRemoves streaming_prefill_matches_and_is_faster: its env switch is read\nonce per process, so it compared the streaming path with itself.\ndecoder_attention's own test compares the two paths.\n\n* Test Phi-3 and Mistral against transformers; fix LongRoPE past the trained context\n\n- Tiny random Phi-3 and Mistral checkpoints (about 460 KB each) with\n  what transformers computes on them, and the make.py that writes both.\n  A shared check compares every logit of a short prompt, the last logits\n  of a long one, and greedy continuations. Both model files were at 0%.\n- Phi-3.5 past 4,096 tokens: LongRoPE now uses its long factors for a\n  forward pass that reaches past the trained context, as transformers\n  decides per pass; Kjarni used the short factors at every length. Phi-3\n  keeps original_max_position_embeddings at the top level of config.json\n  and it was not passed to RoPE. The CPU switches; the GPU path still\n  uses the short factors.\n- FFI indexer and searcher through the C interface: create with progress\n  and cancellation, add, info, semantic, hybrid and keyword search,\n  delete, and null handling. Both files were at 0%.\n- CLI tests that run the kjarni binary: help, version, error messages,\n  model search and info, inspect on GGUF and safetensors, and generate on\n  the tiny Mistral, token for token what transformers gives.",
          "timestamp": "2026-11-16T12:36:48Z",
          "tree_id": "c4906194d9dbb34a7b6dd3f8def4c5c791fcfc23",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/b3328a13d71a6219c11aab1076e7f39b204c295b"
        },
        "date": 1794833518554,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 488.02,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 525.41,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.956"
          },
          {
            "name": "macos-arm64 decode",
            "value": 33.83,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.986"
          },
          {
            "name": "windows-x64 embed",
            "value": 1002.56,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 55.57,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.039"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "64af1b57868697a89a88d12bdb44b05e98b229d5",
          "message": "Qwen 3.5 mixture of experts, thinking mode, 9B and 27B (#119)\n\n- Qwen 3.5 MoE (qwen3.5-35b-a3b): top-k softmax router over the experts plus\n  a sigmoid-gated shared expert in every layer. Experts load from\n  transformers' per-expert or fused tensors and from llama.cpp's stacked\n  ffn_*_exps; a tiny Qwen3_5Moe checkpoint matches transformers to 1e-4 from\n  safetensors and GGUF, greedy output included.\n- One-token MoE decode hands every chosen expert's rows to the threads in one\n  dispatch, through LinearLayer::rows_into and the existing per-row kernels.\n- ModelWeights reads name[start:end] row ranges of stacked tensors.\n- Thinking mode: chat --think, ChatBuilder::thinking, Conversation::set_thinking;\n  serve takes enable_thinking / reasoning_effort and returns reasoning_content.\n- The DeltaNet convolution has a one-token path: Qwen3.5-0.8B decodes 28.8 ->\n  31.8 tok/s. qwen2.5-0.5b and llama3.2-1b unchanged (A/B against main).\n- qwen3.5-9b and qwen3.5-27b registry entries.\n- generate --gguf no longer downloads the safetensors.",
          "timestamp": "2026-11-16T16:09:07Z",
          "tree_id": "a88e3cfd0e88772b11c13f70252666de88e7ba6c",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/64af1b57868697a89a88d12bdb44b05e98b229d5"
        },
        "date": 1794846805487,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 437.04,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.14,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 691.99,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.064"
          },
          {
            "name": "macos-arm64 decode",
            "value": 35.85,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.979"
          },
          {
            "name": "windows-x64 embed",
            "value": 463.74,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.25,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.977"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1a59b6f36a30f845a3b1d6cf4e43fa0a10d5cc15",
          "message": "Load models straight from the Hugging Face Hub (#120)",
          "timestamp": "2026-11-16T19:28:58Z",
          "tree_id": "fdbad28652471caa7dd593f0589ccc40c8f0acdb",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/1a59b6f36a30f845a3b1d6cf4e43fa0a10d5cc15"
        },
        "date": 1794858503627,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 663.94,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.009"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.01,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.988"
          },
          {
            "name": "macos-arm64 embed",
            "value": 379.85,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.944"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.76,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.979"
          },
          {
            "name": "windows-x64 embed",
            "value": 558.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.27,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.009"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "89b05dea668f2cce858ed21bbbd1203e5960d27f",
          "message": "The agent searches documents by meaning; 0.6.0 (#121)\n\n* The agent searches documents by meaning; 0.6.0\n\nsearch_documents finds the passages in the working folder, or a folder\ninside it, that answer a question: hybrid search, reranked by\nminilm-l6-v2-cross-encoder. A folder is indexed on its first search and\nonly changed files are embedded after that; a folder inside an indexed\none is searched through that index. A folder with more than 10,000\ndocuments is refused with its largest subfolders, so the model narrows\nthe search instead of indexing a whole home folder.\n\nThe indexing moves from the MCP server into kjarni::folder_search, which\nsearch_folder and the agent now share; indexes live in folder-indexes in\nthe model cache.\n\nVersions move to 0.6.0.\n\n* Keep the agent's prompt cache after remember\n\nThe system prompt listed the newest memory facts at every step, so a\nremember call changed the top of the prompt and the next step prefilled\nthe whole conversation again. The facts are now read when a conversation\nstarts or is summarized; facts saved in between are already in the\nconversation. A forgotten fact still leaves the prompt at once.\n\nA list, remember and answer run with qwen3.5-4b on four cores went from\n271 s to 112 s. The prefix cache logs how many prompt tokens it reused,\nat debug level.\n\n* Print paths with display() in the folder_search example",
          "timestamp": "2026-11-16T21:18:54Z",
          "tree_id": "ca88dd2b8fa5af1cb117f2c0e8ca0b851d25e496",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/89b05dea668f2cce858ed21bbbd1203e5960d27f"
        },
        "date": 1794865115261,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.32,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 652.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 decode",
            "value": 42.85,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.878"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.25,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.017"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.014"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "89b05dea668f2cce858ed21bbbd1203e5960d27f",
          "message": "The agent searches documents by meaning; 0.6.0 (#121)\n\n* The agent searches documents by meaning; 0.6.0\n\nsearch_documents finds the passages in the working folder, or a folder\ninside it, that answer a question: hybrid search, reranked by\nminilm-l6-v2-cross-encoder. A folder is indexed on its first search and\nonly changed files are embedded after that; a folder inside an indexed\none is searched through that index. A folder with more than 10,000\ndocuments is refused with its largest subfolders, so the model narrows\nthe search instead of indexing a whole home folder.\n\nThe indexing moves from the MCP server into kjarni::folder_search, which\nsearch_folder and the agent now share; indexes live in folder-indexes in\nthe model cache.\n\nVersions move to 0.6.0.\n\n* Keep the agent's prompt cache after remember\n\nThe system prompt listed the newest memory facts at every step, so a\nremember call changed the top of the prompt and the next step prefilled\nthe whole conversation again. The facts are now read when a conversation\nstarts or is summarized; facts saved in between are already in the\nconversation. A forgotten fact still leaves the prompt at once.\n\nA list, remember and answer run with qwen3.5-4b on four cores went from\n271 s to 112 s. The prefix cache logs how many prompt tokens it reused,\nat debug level.\n\n* Print paths with display() in the folder_search example",
          "timestamp": "2026-11-16T21:18:54Z",
          "tree_id": "ca88dd2b8fa5af1cb117f2c0e8ca0b851d25e496",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/89b05dea668f2cce858ed21bbbd1203e5960d27f"
        },
        "date": 1794867561775,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.96,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.437"
          },
          {
            "name": "macos-arm64 embed",
            "value": 674.26,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.961"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.43,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.100"
          },
          {
            "name": "windows-x64 embed",
            "value": 526.95,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.51,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.348"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c6ae2f4ec2524b74325d98308fb0f5cbc7e1b0c9",
          "message": "Q5_K stays packed on the GPU (#122)\n\n* The agent reuses its prompt cache across messages\n\nQwen 3.5's template drops think blocks from turns before the last user\nmessage, so each new message changed the prompt from the previous reply on\nand the model re-read it. Conversation::set_preserve_thinking keeps those\nblocks; the agent sets it, chat keeps the model's own rendering.\n\n* The agent reads project notes from KJARNI.md or AGENTS.md\n\nFrom the working folder and each folder above it up to the repository\nroot, outermost first, at most 16 KB, into the system prompt.\n\n* Qwen 3.5 on the GPU\n\nThe dense models run on wgpu: the shared projections, norms and SwiGLU,\nand kernels for what only Qwen 3.5 has (per-head norm and partial rotary\non q and k, the output gate, the causal convolution, the delta rule and\nthe gated norm). GpuKVCache can carry recurrent states with snapshots,\nso prefix reuse works as on the CPU. The attention's scores, softmax and\noutput are now callable on their own as GpuRoPEAttention::attend, and\nits kernel helper is the public ComputeKernel. kjarni agent takes --gpu.\n\n* Q5_K stays packed on the GPU\n\nThe linear layer reads Q5_K blocks in the shader: a GEMV that does eight\nrows per workgroup like the Q4_K one, and tile loads for both GEMMs. The\n176-byte block is word-aligned, so it uploads as stored. Before, Q5_K\ntensors were expanded to BF16 on upload.",
          "timestamp": "2026-11-17T07:50:15Z",
          "tree_id": "6c51db7453f913d2d6e6eacf79863e6022af1c71",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/c6ae2f4ec2524b74325d98308fb0f5cbc7e1b0c9"
        },
        "date": 1794903172849,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 490.79,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.13,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 319.6,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.044"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.51,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 embed",
            "value": 475.76,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.94,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dd7b484570158d8f94510046861f301be8b076de",
          "message": "Feature/daemon (#123)",
          "timestamp": "2026-11-17T11:14:48Z",
          "tree_id": "718bc36c59d89cc6dd7c57d3b93541679ef584c3",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/dd7b484570158d8f94510046861f301be8b076de"
        },
        "date": 1794915505511,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 673.17,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.008"
          },
          {
            "name": "linux-x64 decode",
            "value": 63.32,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "macos-arm64 embed",
            "value": 710.51,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.036"
          },
          {
            "name": "macos-arm64 decode",
            "value": 40.69,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.073"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.35,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fac06530138eb0ae1262b0373857b5a396e426dd",
          "message": "Feature/web UI (#124)",
          "timestamp": "2026-11-17T12:44:35Z",
          "tree_id": "5777cf5c1d647db2cd5c26fb98721fd859f75c86",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/fac06530138eb0ae1262b0373857b5a396e426dd"
        },
        "date": 1794920890079,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 495.19,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.09,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.987"
          },
          {
            "name": "macos-arm64 embed",
            "value": 710.53,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.860"
          },
          {
            "name": "macos-arm64 decode",
            "value": 41.28,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.854"
          },
          {
            "name": "windows-x64 embed",
            "value": 463.53,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.989"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.44,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "87c1edad6c8aec4e89c1b6a712e0c0b6e6b5c475",
          "message": "Schedules and ntfy notifications in the daemon (#125)",
          "timestamp": "2026-11-17T18:53:42Z",
          "tree_id": "0046752d0c5eefcf6366029d23f5c3d86c9f9a3b",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/87c1edad6c8aec4e89c1b6a712e0c0b6e6b5c475"
        },
        "date": 1794943028406,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 494.94,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 480.36,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.110"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.41,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.659"
          },
          {
            "name": "windows-x64 embed",
            "value": 913.97,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.024"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.010"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "748159850042e2db1053e1fbafd70d6e69f60e93",
          "message": "Switch the daemon's model from the web UI, and a Memory page (#126)\n\n* Schedules and ntfy notifications in the daemon\n\nA schedule is a saved message the daemon sends itself at set times, daily\nat a time (optionally on chosen weekdays) or every so many minutes or\nhours. Each run is a new conversation. With nobody there to approve calls,\na schedule lists the tools that may run; any other call that needs\napproval is declined with a notice, and read-only tools always run. A run\nmissed while the computer was off happens once on the next check.\n\nWhen a run ends, the daemon can publish its reply to an ntfy topic the\nuser set, with an optional access token, linking back to the run's\nconversation. The token stays in the daemon; clients only see that one is\nset. Schedules and settings live in schedules.json in the daemon's folder,\nreadable by the user only.\n\nThe web UI gets a Schedules page: the list with next and last runs, a form\nfor making and editing schedules, and the notification settings with a\ntest button.\n\n* Declare rust-version 1.90; compare translation on the same model\n\nwgpu pulls in ordered-float 5.5, which needs Rust 1.90, so an older\ncompiler failed inside a dependency with no word about kjarni's own\nrequirement. Every crate now inherits rust-version = \"1.90\" from the\nworkspace; the workspace checks clean on 1.90.0.\n\nThe seq2seq benchmark gave PyTorch flan-t5-base while Kjarni's Translator,\nsince it began picking Opus-MT for English to German, ran a different\nmodel, so the timing and the same-output check compared two models.\nKjarni now names flan-t5-base; both engines give the same German again.\n\nThe README's Python example prints POSITIVE, as the label comes back.\n\n* Version 0.7.0\n\n* daemon run downloads its models with progress before loading\n\n`daemon install` fetched a missing model first, where the progress shows,\nbut `daemon run` left it to the loader, which downloads quietly, so a first\nrun sat at \"Loading qwen3.5-4b...\" for the whole download. Both now go\nthrough one step that downloads the chat model with progress and the memory\nmodel quietly, whichever the cache lacks.\n\n* Switch the daemon's model from the web UI, and a Memory page\n\nThe Settings page lists the Qwen 3.5 models the agent can run and switches\nbetween them while the daemon runs: it downloads the new model if needed,\nwaits for replies in progress, holds new messages and schedules, unloads the\nold model and loads the new one, falling back to the old one if the load\nfails. The choice is saved in settings.json in the daemon's folder and loaded\nat the next start unless --model is given; install saves its model there\ninstead of passing --model in the startup entry.\n\nThe Memory page lists, searches, adds and forgets memories through the\nexisting /api/memory routes.",
          "timestamp": "2026-11-17T20:02:12Z",
          "tree_id": "b3a07e1361ef23aa0323fb0a57122c5b5567f37c",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/748159850042e2db1053e1fbafd70d6e69f60e93"
        },
        "date": 1794947189609,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.93,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.31,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 embed",
            "value": 491.62,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.184"
          },
          {
            "name": "macos-arm64 decode",
            "value": 36.25,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.416"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.94,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.07,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "748159850042e2db1053e1fbafd70d6e69f60e93",
          "message": "Switch the daemon's model from the web UI, and a Memory page (#126)\n\n* Schedules and ntfy notifications in the daemon\n\nA schedule is a saved message the daemon sends itself at set times, daily\nat a time (optionally on chosen weekdays) or every so many minutes or\nhours. Each run is a new conversation. With nobody there to approve calls,\na schedule lists the tools that may run; any other call that needs\napproval is declined with a notice, and read-only tools always run. A run\nmissed while the computer was off happens once on the next check.\n\nWhen a run ends, the daemon can publish its reply to an ntfy topic the\nuser set, with an optional access token, linking back to the run's\nconversation. The token stays in the daemon; clients only see that one is\nset. Schedules and settings live in schedules.json in the daemon's folder,\nreadable by the user only.\n\nThe web UI gets a Schedules page: the list with next and last runs, a form\nfor making and editing schedules, and the notification settings with a\ntest button.\n\n* Declare rust-version 1.90; compare translation on the same model\n\nwgpu pulls in ordered-float 5.5, which needs Rust 1.90, so an older\ncompiler failed inside a dependency with no word about kjarni's own\nrequirement. Every crate now inherits rust-version = \"1.90\" from the\nworkspace; the workspace checks clean on 1.90.0.\n\nThe seq2seq benchmark gave PyTorch flan-t5-base while Kjarni's Translator,\nsince it began picking Opus-MT for English to German, ran a different\nmodel, so the timing and the same-output check compared two models.\nKjarni now names flan-t5-base; both engines give the same German again.\n\nThe README's Python example prints POSITIVE, as the label comes back.\n\n* Version 0.7.0\n\n* daemon run downloads its models with progress before loading\n\n`daemon install` fetched a missing model first, where the progress shows,\nbut `daemon run` left it to the loader, which downloads quietly, so a first\nrun sat at \"Loading qwen3.5-4b...\" for the whole download. Both now go\nthrough one step that downloads the chat model with progress and the memory\nmodel quietly, whichever the cache lacks.\n\n* Switch the daemon's model from the web UI, and a Memory page\n\nThe Settings page lists the Qwen 3.5 models the agent can run and switches\nbetween them while the daemon runs: it downloads the new model if needed,\nwaits for replies in progress, holds new messages and schedules, unloads the\nold model and loads the new one, falling back to the old one if the load\nfails. The choice is saved in settings.json in the daemon's folder and loaded\nat the next start unless --model is given; install saves its model there\ninstead of passing --model in the startup entry.\n\nThe Memory page lists, searches, adds and forgets memories through the\nexisting /api/memory routes.",
          "timestamp": "2026-11-17T20:02:12Z",
          "tree_id": "b3a07e1361ef23aa0323fb0a57122c5b5567f37c",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/748159850042e2db1053e1fbafd70d6e69f60e93"
        },
        "date": 1794956673729,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 650.59,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.11,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 452.28,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.874"
          },
          {
            "name": "macos-arm64 decode",
            "value": 28.91,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.953"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.86,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.97,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac9d447bfee0574533177a1df921f7840a0decdd",
          "message": "Decline with a reason, a changed-files panel, and transcribe and photo search for the agent (#127)\n\nDeclining a call can say what to do instead, which the model is told\n(Approval::DenyWith, the approval API's reason, a prompt after no in\nkjarni agent). Tools say which file they write and the agent reports the\ncontent before and after; the daemon keeps each conversation's changes\nbeside it and serves their diffs, shown in a panel in the web UI. The\nagent gains transcribe and search_images, sharing their code with the\nMCP server.",
          "timestamp": "2026-11-18T11:25:52Z",
          "tree_id": "e85f865dcfd82b4dd191841549c818b4e025374a",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/ac9d447bfee0574533177a1df921f7840a0decdd"
        },
        "date": 1795002546139,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 685.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 62.79,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.972"
          },
          {
            "name": "macos-arm64 embed",
            "value": 505.04,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.940"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.35,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.029"
          },
          {
            "name": "windows-x64 embed",
            "value": 575.27,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.73,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92553ec7500cb07e05e323dba3f396e782252f26",
          "message": "Messages sent mid-turn, device sign-in codes, and a context meter (#128)",
          "timestamp": "2026-11-18T16:59:12Z",
          "tree_id": "143846f20931df6ebb3962cc23f7118c100da5cc",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/92553ec7500cb07e05e323dba3f396e782252f26"
        },
        "date": 1795022613043,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.42,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.29,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 embed",
            "value": 434.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 29.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92553ec7500cb07e05e323dba3f396e782252f26",
          "message": "Messages sent mid-turn, device sign-in codes, and a context meter (#128)",
          "timestamp": "2026-11-18T16:59:12Z",
          "tree_id": "143846f20931df6ebb3962cc23f7118c100da5cc",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/92553ec7500cb07e05e323dba3f396e782252f26"
        },
        "date": 1795031579831,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.42,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.29,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 embed",
            "value": 567.91,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.901"
          },
          {
            "name": "macos-arm64 decode",
            "value": 43.06,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.985"
          },
          {
            "name": "windows-x64 embed",
            "value": 434.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 29.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5383560be3e90f1e67ed027f7f593a5148c3f3c9",
          "message": "Benchmark install size and cold start; (#129)",
          "timestamp": "2026-11-19T14:04:33Z",
          "tree_id": "f483554cb1dcc6d37cc9fe8e8eae20ab46ab5189",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/5383560be3e90f1e67ed027f7f593a5148c3f3c9"
        },
        "date": 1795098166913,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 526.1,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.93,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 embed",
            "value": 467.14,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.089"
          },
          {
            "name": "macos-arm64 decode",
            "value": 30.95,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.956"
          },
          {
            "name": "windows-x64 embed",
            "value": 974.35,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.027"
          },
          {
            "name": "windows-x64 decode",
            "value": 54.64,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5383560be3e90f1e67ed027f7f593a5148c3f3c9",
          "message": "Benchmark install size and cold start; (#129)",
          "timestamp": "2026-11-19T14:04:33Z",
          "tree_id": "f483554cb1dcc6d37cc9fe8e8eae20ab46ab5189",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/5383560be3e90f1e67ed027f7f593a5148c3f3c9"
        },
        "date": 1795115252618,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 491.49,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.14,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 438.82,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.7,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.942"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.84,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.017"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.24,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.995"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "54c3e66f09920d4608e7aa5cad29eb1feabc43d5",
          "message": "Attend to long GPU prompts in slices; end a turn whose model panics with an error (#131)",
          "timestamp": "2026-11-19T22:19:15Z",
          "tree_id": "d4edea072e81806f58d8da58640d141cd942510d",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/54c3e66f09920d4608e7aa5cad29eb1feabc43d5"
        },
        "date": 1795128239481,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 655.36,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.43,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 1058.33,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.016"
          },
          {
            "name": "macos-arm64 decode",
            "value": 58.38,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.951"
          },
          {
            "name": "windows-x64 embed",
            "value": 456.96,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.48,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fb8574885914c25b4213c7196711e4435c07e907",
          "message": "Prefill on the GPU 512 tokens at a time (#132)",
          "timestamp": "2026-11-20T09:13:28Z",
          "tree_id": "4ac75d323a51e7c665f6379846a4584b85222bb1",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/fb8574885914c25b4213c7196711e4435c07e907"
        },
        "date": 1795167361786,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 436.18,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.32,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 399.56,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.042"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.68,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.205"
          },
          {
            "name": "windows-x64 embed",
            "value": 553.84,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.7,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.021"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "79b09dece5517c49788cf4c537b500ba9b5d5822",
          "message": "Perf/gpu decode (#133)",
          "timestamp": "2026-11-22T15:53:25Z",
          "tree_id": "dd72b44078789c857e38121b7fff1d7c3fea9375",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/79b09dece5517c49788cf4c537b500ba9b5d5822"
        },
        "date": 1795364292335,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 672.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 63.01,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.030"
          },
          {
            "name": "macos-arm64 embed",
            "value": 321.18,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.911"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.23,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.970"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.97,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.61,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "821bbe6f8a5d6616a519e0cf82a3d602e2147cda",
          "message": "Transcribe the speech after a Whisper window that ends early (#134)\n\nWhisper can end a 30-second window before its audio does. On a LibriVox\nreading of the Gettysburg Address, whisper-small closed the first window\nafter the LibriVox notice and the transcript went straight from it to \"a new\nnation, conceived in liberty\", missing the title, the date and \"Four score\nand seven years ago our fathers brought forth on this continent\". Later in\nthe same recording \"in vain; that this nation, under God, shall have a new\nbirth of freedom; and that\" was missing the same way.\n\nopenai-whisper moves on from the last timestamp a window reached, so it\ndecodes that audio again. Kjarni decodes fixed windows in a batch, so a window\nthat stopped early lost its remainder. Now, when a window's transcript ends\nmore than a second before its audio and the rest is not silence, the rest is\ndecoded as a window of its own, up to four times. This applies to transcribe\nand to streaming with timestamps. Without timestamps a window is one segment\nthat spans it, so it never ends early.\n\nTranscripts of the JFK sample, the same with 8 s of trailing or 4 s of leading\nsilence, and the 55 s benchmark clip are unchanged.\n\nAdds a 40-second public-domain fixture and tests that fail without the change.",
          "timestamp": "2026-11-23T08:20:17Z",
          "tree_id": "dd72b44078789c857e38121b7fff1d7c3fea9375",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/821bbe6f8a5d6616a519e0cf82a3d602e2147cda"
        },
        "date": 1795423506732,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 437.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.7,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 embed",
            "value": 567.34,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.011"
          },
          {
            "name": "macos-arm64 decode",
            "value": 38.65,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.028"
          },
          {
            "name": "windows-x64 embed",
            "value": 689.16,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 decode",
            "value": 28.93,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c0af557e9edf3db6aa3752107fef2bb884a4299b",
          "message": "Perf/gpu fuse f16kv (#135)\n\n* GPU: run every kernel on the shared compute pass\n\nThe remaining kernels (add, RoPE, RMSNorm's neighbours in the FFN block,\nlayout ops, softmax, argmax and others) each opened a compute pass of\ntheir own, about 10 µs of GPU time apiece, several times per layer per\ntoken. They now record through gpu_profile!, which reuses the encoder's\nopen pass, or a profiled pass when the profiling feature is on.\n\n* GPU: fuse the residual add into RMSNorm; f16 KV cache over quantised weights\n\nEach decoder layer returns its residual and FFN output unsummed, and the\nnext layer's input norm adds them in the same kernel (RMSNorm's add_main\nentry), as does the post-attention norm. One add runs after the last\nlayer. The sum is computed as the add kernel computes it, so the output\nis bitwise unchanged.\n\nLlama-family and Qwen 3.5 decoders whose attention weights are quantised\nstore keys and values as f16 when the device has SHADER_F16, halving the\ncache and its reads. Float weights and KJARNI_GPU_EXACT=1 keep f32, so\nGPU output stays in step with the CPU there.",
          "timestamp": "2026-11-23T08:21:13Z",
          "tree_id": "80cdd84bba209007a4117d7a878b256dc671b44b",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/c0af557e9edf3db6aa3752107fef2bb884a4299b"
        },
        "date": 1795424972312,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 488.78,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.41,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.992"
          },
          {
            "name": "macos-arm64 embed",
            "value": 579.98,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.945"
          },
          {
            "name": "macos-arm64 decode",
            "value": 38.9,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.941"
          },
          {
            "name": "windows-x64 embed",
            "value": 536.54,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.79,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5ead611a57ffe9cd2ca4d55156b9436f06b98848",
          "message": "Perf/gpu prefill tc (#136)",
          "timestamp": "2026-11-23T09:18:47Z",
          "tree_id": "7aca81466849d13fce5556f9868f305950f2be04",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/5ead611a57ffe9cd2ca4d55156b9436f06b98848"
        },
        "date": 1795426539135,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 658.6,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.18,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.008"
          },
          {
            "name": "macos-arm64 embed",
            "value": 483.43,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.287"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.46,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.793"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.8,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.2,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.018"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5ead611a57ffe9cd2ca4d55156b9436f06b98848",
          "message": "Perf/gpu prefill tc (#136)",
          "timestamp": "2026-11-23T09:18:47Z",
          "tree_id": "7aca81466849d13fce5556f9868f305950f2be04",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/5ead611a57ffe9cd2ca4d55156b9436f06b98848"
        },
        "date": 1795441007738,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 571.53,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.021"
          },
          {
            "name": "linux-x64 decode",
            "value": 42.81,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 638.14,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.142"
          },
          {
            "name": "macos-arm64 decode",
            "value": 47.82,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.169"
          },
          {
            "name": "windows-x64 embed",
            "value": 555.54,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.19,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d979c28631eaa9999d8b54184093f82ddeb43815",
          "message": "GPU: allocate in 64 MB blocks so long prompts free their memory (#137)\n\ngpu-allocator frees a memory block only when every buffer in it is gone.\nA prompt's attention temporaries grow with its length, and the cache\nsnapshots created meanwhile outlive them, so with wgpu's default 256 MB\nblocks each snapshot pinned a block of freed temporaries. After an\n8192-token prompt on Qwen3.5-4B, 7.4 GB was reserved for 4.7 GB in use,\nand Qwen3.5-9B ran out of a 12 GB card at 8192 tokens.\n\nMemoryHints::MemoryUsage caps shared blocks at 64 MB and gives larger\nbuffers memory of their own: 5.2 GB reserved for the same 4.7 GB, and 9B\nruns 8192 tokens at an 11.0 GB peak. Prompt and generation speed on\nQwen2.5-0.5B, Llama 3.2 1B and Qwen3.5-4B are unchanged.",
          "timestamp": "2026-11-24T08:37:29Z",
          "tree_id": "7ccba9f2bdb435f922d1d9dea68e9780c8544e63",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/d979c28631eaa9999d8b54184093f82ddeb43815"
        },
        "date": 1795510482268,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 495.32,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.08,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 396.04,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.098"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.02,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.133"
          },
          {
            "name": "windows-x64 embed",
            "value": 976.04,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 53.27,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.035"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e84beb40fd60fbd8286dfdb537c21c7d5678a3ab",
          "message": "CLIP fixtures with transformers 5; skip CLIP parity tests without fix… (#139)\n\n* CLIP fixtures with transformers 5; skip CLIP parity tests without fixtures\n\ntransformers 5 returns a model output from get_image_features and\nget_text_features, so indexing it took the hidden states instead of the\nprojected embedding and every parity test failed against a 1-wide\nreference. test-everything.sh said the CLIP parity tests would skip\nwithout a torch Python, but exported a fixtures path that did not exist,\nwhich those tests treat as an error.\n\n* 0.8.2\n\n* Benchmarks: every engine at its best thread count and precision\n\nEach engine on the CPU is now run at its default thread count and at 8,\nand PyTorch in bf16 and f32 on the same safetensors, and the faster run is\nreported. Quantised models are compared only with llama.cpp. All results\nre-measured on one fresh boot; charts, BENCHMARKS.md and the README's\nbenchmark section regenerated from them. The README states the one-machine\nscope.\n\n* Benchmarks: report the fastest load of each engine's runs\n\nThe first run can include reading the model from disk, so the load time\nfrom the run with the fastest batch was sometimes a cold one. Loads\nre-timed warm, three times each, keeping the faster figure.",
          "timestamp": "2026-11-26T11:37:57Z",
          "tree_id": "3a18c06a06e6cbea034ea24d0d7d06bba246082a",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/e84beb40fd60fbd8286dfdb537c21c7d5678a3ab"
        },
        "date": 1795694226042,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 603.99,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 34.57,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.013"
          },
          {
            "name": "macos-arm64 embed",
            "value": 366.88,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.04,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.021"
          },
          {
            "name": "windows-x64 embed",
            "value": 903.96,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.020"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.09,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f141e29fc3fef8b078d6641ec44b2c60e6b711b3",
          "message": "Add CONTRIBUTING.md (#155)\n\nHow to build and test, what a pull request needs (a regression test, PyTorch parity, no speed regressions, the CI checks), and where to start.",
          "timestamp": "2026-11-26T11:42:29Z",
          "tree_id": "694b4148f69b315538d4810bdbdf950e22179f03",
          "url": "https://github.com/olafurjohannsson/kjarni/commit/f141e29fc3fef8b078d6641ec44b2c60e6b711b3"
        },
        "date": 1795694811487,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 657.3,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "linux-x64 decode",
            "value": 61.16,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.010"
          },
          {
            "name": "macos-arm64 embed",
            "value": 525.41,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.943"
          },
          {
            "name": "macos-arm64 decode",
            "value": 37.04,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.962"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.55,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.14,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c7ab4f1f8a3861ad42d221bad38415f9f76e67e2",
          "message": "Move to the kjarni-ai organisation (#156)\n\nRepository, package metadata, README and banner links, the Go module path\n(github.com/kjarni-ai/kjarni-go), and the Go and Obsidian sync targets. The\nwebsite stays on the personal account.",
          "timestamp": "2026-11-27T09:23:27Z",
          "tree_id": "65bbc85007a79b8393e374767b556124807c7118",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c7ab4f1f8a3861ad42d221bad38415f9f76e67e2"
        },
        "date": 1795772750526,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.04,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "macos-arm64 embed",
            "value": 395.9,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.934"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.32,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.068"
          },
          {
            "name": "windows-x64 embed",
            "value": 558.08,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.5,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.031"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5020b710b1481df768188f0e640ce554c86f464c",
          "message": "Add context7.json for Context7's documentation index (#157)",
          "timestamp": "2026-11-27T09:23:33Z",
          "tree_id": "1b573c66681a824d496ba591795f806d147ea701",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5020b710b1481df768188f0e640ce554c86f464c"
        },
        "date": 1795774072527,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 486.11,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.07,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 505,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.946"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.1,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.960"
          },
          {
            "name": "windows-x64 embed",
            "value": 989.22,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 56.28,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.102"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4c1c19ffa6615a30c68736dd4a09a8e105345d7",
          "message": "Thinking on and off for folder models, the daemon and the agent; daem… (#159)\n\n* Thinking on and off for folder models, the daemon and the agent; daemon --model-path\n\nA Jinja chat template is given enable_thinking, false unless the conversation\nasks for it, so a Qwen 3.5 model loaded from a folder answers instead of\nreasoning until it runs out of tokens.\n\nThe agent takes a thinking setting and shows front ends the <think> tag a\ntemplate opens in the prompt, so the reasoning is told from the answer while\nit streams. The daemon keeps the setting in settings.json, turned on and off\nfrom the web UI or with --think; `kjarni agent --think` shows the reasoning\ndimmed. `kjarni daemon run --model-path` loads a local file or folder.\n`kjarni chat` replies default to 4,096 tokens.\n\n* context7.json: claim the library",
          "timestamp": "2026-11-27T10:16:11Z",
          "tree_id": "327b7e0f338be4ec83fb57d98dbbe32964ea4e7a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e4c1c19ffa6615a30c68736dd4a09a8e105345d7"
        },
        "date": 1795775840721,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 639.76,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.07,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 387.72,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.917"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.73,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.897"
          },
          {
            "name": "windows-x64 embed",
            "value": 580.96,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.95,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.016"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3039b76b87659f672efb0d61c3c0c7858ae19612",
          "message": "Registry metadata: PyPI keywords and Beta status, more search terms (#160)\n\n* Registry metadata: PyPI keywords and Beta status, more NuGet, npm and crates.io search terms\n\n* glama.json: claim the MCP server on Glama",
          "timestamp": "2026-11-27T11:05:14Z",
          "tree_id": "604b17c3fc08110d606240247cd40202f2bd1cca",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3039b76b87659f672efb0d61c3c0c7858ae19612"
        },
        "date": 1795778658803,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 512.22,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.38,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 394.21,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.916"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.11,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.871"
          },
          {
            "name": "windows-x64 embed",
            "value": 1006.31,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 54.38,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.972"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3039b76b87659f672efb0d61c3c0c7858ae19612",
          "message": "Registry metadata: PyPI keywords and Beta status, more search terms (#160)\n\n* Registry metadata: PyPI keywords and Beta status, more NuGet, npm and crates.io search terms\n\n* glama.json: claim the MCP server on Glama",
          "timestamp": "2026-11-27T11:05:14Z",
          "tree_id": "604b17c3fc08110d606240247cd40202f2bd1cca",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3039b76b87659f672efb0d61c3c0c7858ae19612"
        },
        "date": 1795780467424,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 680.64,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 62.58,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 450.15,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.030"
          },
          {
            "name": "macos-arm64 decode",
            "value": 28.9,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.165"
          },
          {
            "name": "windows-x64 embed",
            "value": 466.87,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.98,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.989"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "wsj040303@gmail.com",
            "name": "ledd",
            "username": "wsj040303"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c49720392549529c6004ca4f10e08811e4cf7bf2",
          "message": "Keep document IDs stable across index rewrites (#138)\n\nA document's ID was its position, so removing a file or merging segments renumbered the documents after it, and an ID saved from an earlier search could point to a different document. IDs are now assigned once, stored per segment in ids.idx, and never reused. Indexes use format 3; older indexes are refused with a message to rebuild them.",
          "timestamp": "2026-11-28T09:54:48Z",
          "tree_id": "4e684d2c2537a1117561818d97a1fb6c48a86cb1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c49720392549529c6004ca4f10e08811e4cf7bf2"
        },
        "date": 1795860952389,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 492.76,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.45,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 embed",
            "value": 371.81,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.977"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.18,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.989"
          },
          {
            "name": "windows-x64 embed",
            "value": 570.82,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.41,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "isyan23ti@mahasiswa.pcr.ac.id",
            "name": "Muhammad Isyan Maulana",
            "username": "isyanpcr"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "65c09103baca7b278cd1949b9f9c9886ee0b1e07",
          "message": "feat(transcribe): add SRT and VTT subtitle output for CLI, server, and bindings (#184)\n\n* feat(transcribe): add SRT and VTT subtitle formatting for CLI, server, and bindings\n\n* refactor(ffi): expose subtitle formatting via C ABI and thin binding wrappers",
          "timestamp": "2026-11-28T13:44:39Z",
          "tree_id": "6b4651c194b2b8a8f62bc4a1338cdb8b5db85183",
          "url": "https://github.com/kjarni-ai/kjarni/commit/65c09103baca7b278cd1949b9f9c9886ee0b1e07"
        },
        "date": 1795874734709,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 438.53,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.37,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.013"
          },
          {
            "name": "macos-arm64 embed",
            "value": 481.71,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.921"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.13,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.716"
          },
          {
            "name": "windows-x64 embed",
            "value": 469.61,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.08,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e5f5ccc8706b4e2f147a035829df73100d116eaf",
          "message": "Download Llama models from kjarni-ai, without a token (#192)\n\n* Download Llama models from kjarni-ai, without a token\n\nllama3.2-1b-instruct, llama3.2-3b-instruct and llama3.1-8b-instruct came\nfrom Meta's gated repositories and failed with HTTP 401 without HF_TOKEN.\nThey now download from byte-identical copies in the kjarni-ai organisation,\nwhich carry Meta's licence, use policy and a NOTICE.\n\nEach model keeps the cache folder it already used, so existing downloads\nare reused instead of fetched again.\n\nkjarni chat no longer prints a \"> \" prompt and blank lines when its input\nis piped, so `echo ... | kjarni chat -q` prints only the reply.\n\n* Expect the kjarni-ai repo id for Llama 3.2 1B in the registry test",
          "timestamp": "2026-11-28T15:49:15Z",
          "tree_id": "f5878a18c3449d985e08c334bb9ffb26d193a312",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e5f5ccc8706b4e2f147a035829df73100d116eaf"
        },
        "date": 1795882325592,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 548.99,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 32.96,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 604.82,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.960"
          },
          {
            "name": "macos-arm64 decode",
            "value": 41.57,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.947"
          },
          {
            "name": "windows-x64 embed",
            "value": 466.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.19,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "101915083+bfs2021@users.noreply.github.com",
            "name": "zgy",
            "username": "bfs2021"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "72c44f0b434e6569cfbca6cd390b0bcac9705124",
          "message": "fix(transformers): drop the stale CPU-only note from the dense Qwen 3.5 descriptions (#194)\n\nThe Qwen 3.5 GPU decoder accepts every dense model and refuses only the\nmixture-of-experts 35B-A3B, so the five dense registry descriptions no\nlonger say CPU only for now. The 35B-A3B keeps its note.",
          "timestamp": "2026-11-28T15:57:24Z",
          "tree_id": "88d9822ef54e99bd719e273ab44ec6a35389126e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/72c44f0b434e6569cfbca6cd390b0bcac9705124"
        },
        "date": 1795883178192,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 438.84,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.06,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 530.06,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.038"
          },
          {
            "name": "macos-arm64 decode",
            "value": 31.28,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.877"
          },
          {
            "name": "windows-x64 embed",
            "value": 465.43,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.76,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.992"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "059b1ba521bbc173ead86dbad9c8c554c6807d4c",
          "message": "Constrain decoding to JSON schemas, grammars and forced tool calls (#195)",
          "timestamp": "2026-11-28T18:13:58Z",
          "tree_id": "c0a3095f56727b6be946f374e9e889fb3fdd307f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/059b1ba521bbc173ead86dbad9c8c554c6807d4c"
        },
        "date": 1795890661133,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 536.71,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.008"
          },
          {
            "name": "linux-x64 decode",
            "value": 31.88,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 468.23,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.906"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.74,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.896"
          },
          {
            "name": "windows-x64 embed",
            "value": 556.2,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.69,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9808c6eeca1d88ecb862ca07c551170f4d2269e1",
          "message": "Qwen3-ASR speech recognition (#197)\n\nqwen3-asr-0.6b and qwen3-asr-1.7b transcribe 30 languages and name the\none they hear, through Transcriber, the CLI and the server. Greedy\ntranscripts match transformers 5.24.1 word for word on the test clips.\n\nThe audio encoder is new; the decoder is dense Qwen 3, read by the\nQwen 3.5 model with the attention gate and norm offset off. Long audio\nis split at pauses; with timestamps each piece is a segment. CPU only.\n\nFixes #174",
          "timestamp": "2026-11-28T20:01:46Z",
          "tree_id": "06eedca4d2eaea71706bb0742cbf1f0f723b7727",
          "url": "https://github.com/kjarni-ai/kjarni/commit/9808c6eeca1d88ecb862ca07c551170f4d2269e1"
        },
        "date": 1795897441127,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 497.88,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.46,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 embed",
            "value": 560.24,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.063"
          },
          {
            "name": "macos-arm64 decode",
            "value": 29.88,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.979"
          },
          {
            "name": "windows-x64 embed",
            "value": 465.22,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.9,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.985"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4b4399face93e173079fdfd50bc95b9f496bc462",
          "message": "GPU: fused prompt attention and packed Q4_K embedding lookup (#214)\n\nPrompt attention on the GPU no longer writes the score matrix: a new kernel\n(rope_prefill.wgsl) takes a block of queries for every query head sharing a KV\nhead and walks the keys in tiles of 32 with a running softmax. The scores,\nsoftmax and values path stays for shapes the kernel does not take.\n\nQwen3.5 9B Q4_K_M on an RTX A2000 12 GB: 9,253 tokens reach the first token in\n43 s against 102 s, peak VRAM no longer grows with the prompt, and 17k, 33k and\n66k-token prompts that ran out of memory now run.\n\nThe embedding lookup reads Q4_K rows in place, so a Q4_K table stays packed on\nthe GPU: 0.57 GB against 2.0 GB as BF16 for Qwen3.5 9B, and the values are the\nCPU dequantise's exactly.\n\nTests: many-query attention against a CPU reference at head sizes 64, 128 and\n256 on both paths; lookup2's F32, BF16 and Q4_K tables against the CPU (its\ntests file was never compiled); a check that every source file under a crate's\nsrc is declared by a module. Removes the unused GpuLookup, a stale copy of the\nGPU classification head and an empty test file. The Qwen3.5 GPU profile can\ntime the last piece of a long prompt and pick its model.",
          "timestamp": "2026-11-29T01:36:10Z",
          "tree_id": "541eff804ba73a03392f5b56270ef3813c758995",
          "url": "https://github.com/kjarni-ai/kjarni/commit/4b4399face93e173079fdfd50bc95b9f496bc462"
        },
        "date": 1795917199849,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 483.02,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 1074.58,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 decode",
            "value": 65.6,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.115"
          },
          {
            "name": "windows-x64 embed",
            "value": 551.97,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.07,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5cbfc21127c586dc42b5c96cea285304b74777e1",
          "message": "GPU: prompt attention on tensor cores over an F16 KV cache (#218)\n\nA new kernel, rope_prefill_tc.wgsl, attends a block of 32 rows (queries under\nthe heads sharing a KV head) on 16 x 16 x 16 f16 cooperative matrices with f32\naccumulators, as llama.cpp's tensor-core path rounds them. The accumulators\ncannot be rescaled one element at a time, so the keys are walked twice: once\nfor each row's largest score and sum of exponentials, once to add the final\nweights times the values.\n\nIt runs only over an F16 KV store, which the decoders use for quantised weights\noutside exact mode, on a device with tensor cores and 41 KB of workgroup\nmemory. Float weights and KJARNI_GPU_EXACT=1 keep the f32 kernel.\n\nThe many-query attention test runs every path over F32 and F16 stores; the\ntensor-core one is held to 1e-3 of the reference (2.8e-4 at head size 256)\nand fails with either pass broken.",
          "timestamp": "2026-11-29T11:14:13Z",
          "tree_id": "5e01f8d809347b6418608a99ad0abac1b6f70b39",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5cbfc21127c586dc42b5c96cea285304b74777e1"
        },
        "date": 1795951867525,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 494.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.09,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "macos-arm64 embed",
            "value": 397.88,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.023"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.69,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.958"
          },
          {
            "name": "windows-x64 embed",
            "value": 551.37,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.28,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.011"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8eb1d0d2f05b8ff7113db046fa31dad3253d39a0",
          "message": "Fixes before 0.8.3: CLI papercuts, inspect, Go platform error, daemon --max-tokens, flaky agent test (#219)\n\n* Agent test: the same folder name on every run\n\nThe real-model agent test put a random temporary folder in the prompt, so the\ngreedy reply changed between runs and the model sometimes answered without\nreading the file. A fixed folder makes the prompt, and the reply, repeat: six\npasses in six runs, against roughly two failures in five before.\n\nFixes #217\n\n* CLI: a line after the reasoning, quiet on a closed pipe, a notice at the token limit\n\n- `kjarni chat --think` prints a blank line between the dimmed reasoning and\n  the answer, and prints reasoning that was cut off before its end.\n- A text command whose output pipe closes early (`kjarni transcribe a.wav |\n  head`) ends quietly instead of printing \"Broken pipe\". `serve`, `daemon`\n  and `mcp` keep running when a client goes away.\n- A chat reply that reaches --max-tokens ends with a notice on stderr.\n\nFixes #166\n\n* inspect: a folder without weights is not downloaded\n\n`kjarni inspect <model>` on a registry model whose folder holds only a config\nor tokenizer, as an unfinished download leaves it, printed an empty\nsafetensors entry and then failed. It now says the model is not downloaded and\nhow to download it, and a folder path without weights is an error naming the\nfolder.\n\nFixes #162\n\n* Go: name the platform when no library ships for it\n\nThe module chose its embedded library by OS alone, so on linux/arm64 it\nwrote out the x86-64 library and failed with the loader's error. It now\nchooses by OS and CPU, and on a platform it has no library for returns\n\"unsupported platform: linux/arm64\" at load time.\n\nFixes #165\n\n* daemon run --max-tokens\n\nThe daemon capped every reply at 4,096 tokens, with no way to raise it, and\nwith thinking on the reasoning could use most of that. `kjarni daemon run\n--max-tokens N` sets the cap for the chat model it starts with and every one\nit switches to, and the prefix cache grows with it.\n\nFixes #167\n\n* Indexer test: a file added again keeps one set of chunks\n\nAdding a file that is already indexed, unchanged, under another spelling of\nits path (./, sub/..), or through its folder leaves one set of its chunks.\n\nRefs #164\n\n* CHANGELOG: daemon --max-tokens, CLI and Go fixes",
          "timestamp": "2026-11-29T12:24:16Z",
          "tree_id": "f338e6f7c1186478cdd81df7cfa9f448d7252e4f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/8eb1d0d2f05b8ff7113db046fa31dad3253d39a0"
        },
        "date": 1795955801372,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 482.67,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 410.01,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.73,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.064"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.62,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.25,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4a64c584007b5c9ccc110f1283ae43575f4dc1d7",
          "message": "Release 0.8.3 (#222)",
          "timestamp": "2026-11-29T12:46:45Z",
          "tree_id": "12135b51069559d73dd93e2b3de7a47376f9171f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/4a64c584007b5c9ccc110f1283ae43575f4dc1d7"
        },
        "date": 1795957965411,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 676.2,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.982"
          },
          {
            "name": "linux-x64 decode",
            "value": 62.36,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 362.84,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.027"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.44,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.944"
          },
          {
            "name": "windows-x64 embed",
            "value": 931.06,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 52.02,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.028"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4a64c584007b5c9ccc110f1283ae43575f4dc1d7",
          "message": "Release 0.8.3 (#222)",
          "timestamp": "2026-11-29T12:46:45Z",
          "tree_id": "12135b51069559d73dd93e2b3de7a47376f9171f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/4a64c584007b5c9ccc110f1283ae43575f4dc1d7"
        },
        "date": 1795958335013,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 487.86,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.51,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 668.56,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.089"
          },
          {
            "name": "macos-arm64 decode",
            "value": 48.36,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.981"
          },
          {
            "name": "windows-x64 embed",
            "value": 1009.13,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.987"
          },
          {
            "name": "windows-x64 decode",
            "value": 54.9,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.988"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "64a3647f45665470e98b9ed7caa08748d4b2c29c",
          "message": "Bump moment and obsidian in /crates/kjarni-wasm/plugins/obsidian-kjarni-search (#227)\n\nBumps [moment](https://github.com/moment/moment) to 2.31.0 and updates ancestor dependency [obsidian](https://github.com/obsidianmd/obsidian-api). These dependencies need to be updated together.\n\n\nUpdates `moment` from 2.29.4 to 2.31.0\n- [Release notes](https://github.com/moment/moment/releases)\n- [Changelog](https://github.com/moment/moment/blob/develop/CHANGELOG.md)\n- [Commits](https://github.com/moment/moment/compare/2.29.4...2.31.0)\n\nUpdates `obsidian` from 1.12.0 to 1.14.4\n- [Changelog](https://github.com/obsidianmd/obsidian-api/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/obsidianmd/obsidian-api/commits)\n\n---\nupdated-dependencies:\n- dependency-name: moment\n  dependency-version: 2.31.0\n  dependency-type: indirect\n- dependency-name: obsidian\n  dependency-version: 1.14.4\n  dependency-type: direct:development\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-29T13:49:53Z",
          "tree_id": "0800931eb7ec0627033eb904ade5954f01b8c3b5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/64a3647f45665470e98b9ed7caa08748d4b2c29c"
        },
        "date": 1795961099062,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 516.17,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.74,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 403.2,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 decode",
            "value": 30.72,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.140"
          },
          {
            "name": "windows-x64 embed",
            "value": 984.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 53.94,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.016"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "280ac77ab934c2a21e62cd6cff9ea3737703da59",
          "message": "PR checks: a comment on contributors' PRs with what CONTRIBUTING asks for (#228)\n\nA workflow on pull_request_target reads each contributor's PR through the API\nand keeps one comment up to date: a test when library or binding code changes,\na CHANGELOG line under Unreleased, a linked issue past 500 changed lines, a\nnote on A/B numbers for kernel changes, and a welcome on a first PR. It stays\nquiet when there is nothing to say, and skips maintainers and bots. The\nworkflow and script run from main; the PR's code is never checked out or run.\n\nThe script's tests run in CI.",
          "timestamp": "2026-11-29T13:58:27Z",
          "tree_id": "649a61e9f1bbaeffa8e605bcc0d8c657c941fea5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/280ac77ab934c2a21e62cd6cff9ea3737703da59"
        },
        "date": 1795963435983,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 496.75,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.45,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 1008.86,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 decode",
            "value": 56.97,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.964"
          },
          {
            "name": "windows-x64 embed",
            "value": 901.18,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.09,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.009"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "df4f6a04de68ec167c42a2726ee51d1d4d11205b",
          "message": "MCP: list_indexes and forget_folder (#234)\n\nsearch_folder indexes a folder on its first search and keeps the index, but\nan agent couldn't see those indexes or remove one. list_indexes lists them\nwith the folder, passage count, size, model and last update, marking folders\nthat no longer exist; forget_folder deletes a folder's index, never its files,\nby its path even after the folder has moved.\n\nAn index's name is a hash of its folder's path, so the folder is now written\nbeside each index; an index from before that is listed as unrecorded. The\nlibrary side is FolderSearch::indexes and FolderSearch::forget.\n\nFixes #190",
          "timestamp": "2026-11-29T15:20:21Z",
          "tree_id": "14216aedd65dc92b06814831c916125940c19ed2",
          "url": "https://github.com/kjarni-ai/kjarni/commit/df4f6a04de68ec167c42a2726ee51d1d4d11205b"
        },
        "date": 1795966571018,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 388.28,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.989"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.94,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 665.53,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.071"
          },
          {
            "name": "macos-arm64 decode",
            "value": 43.56,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.885"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.31,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed109472b236b6a3f6864880068689725946b811",
          "message": "Qwen3-ASR: collapse repetition loops as the reference does (#235)\n\ntransformers' Qwen3-ASR processor, after Qwen's own implementation, cleans\neach transcript with _detect_and_fix_repetitions: a character repeated more\nthan 20 times in a row, or a phrase of up to 20 characters repeated 20 times\nor more, is kept once. Kjarni returned the raw greedy output, so on long or\nnoisy audio a loop the model fell into stayed in the transcript.\n\nThe port works on characters, as Python strings do, and its tests are pinned\nto what transformers 5.24.1's function returns on 14 inputs, including CJK,\nIcelandic and the thresholds' edges. The test clips' transcripts are\nunchanged.\n\nFixes #199",
          "timestamp": "2026-11-29T15:57:39Z",
          "tree_id": "62e04f92c04deaba370bb67ad12c9374b11775a5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/ed109472b236b6a3f6864880068689725946b811"
        },
        "date": 1795969168463,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 648.67,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 28.97,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 embed",
            "value": 388.7,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.020"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.6,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.015"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.15,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.74,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "31b3760b1caa199aeae08bd59413043d820010ec",
          "message": "Bump github.com/ebitengine/purego (#231)",
          "timestamp": "2026-11-29T18:49:14Z",
          "tree_id": "39ca0703446f40c23de694c1ee54d226f6689fd7",
          "url": "https://github.com/kjarni-ai/kjarni/commit/31b3760b1caa199aeae08bd59413043d820010ec"
        },
        "date": 1795979216241,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 439.02,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.91,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 517.66,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.354"
          },
          {
            "name": "macos-arm64 decode",
            "value": 33.06,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.127"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.65,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.32,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.989"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "800dbdc2bb1d8dbc58e6e429ce9b6ac7a4b0f77f",
          "message": "GPU decode attention: twice as fast at long context (#236)\n\nAttention for one new token walks chunks of several 32-key tiles with a\nrunning softmax, sized to keep about 256 workgroups, and issues four key\nor value loads before using them. About twice as fast at 8k to 32k keys;\nQwen3.5 9B at 32k decodes a token in 40 ms instead of 49 ms.\n\nFixes #223",
          "timestamp": "2026-11-29T21:14:33Z",
          "tree_id": "c150706d25add2d90a725a46e1e091989d36375f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/800dbdc2bb1d8dbc58e6e429ce9b6ac7a4b0f77f"
        },
        "date": 1795987901045,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 477.82,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 34.37,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 652.6,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.975"
          },
          {
            "name": "macos-arm64 decode",
            "value": 48.62,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.095"
          },
          {
            "name": "windows-x64 embed",
            "value": 545.91,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.99,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da56ab6c36ce1f61e21ae62e0f0d856d461f397f",
          "message": "A context size per model and device, and --context (#238)\n\nThe agent folded at 16,384 tokens everywhere. The context is now the\nsmallest of the model's limit, the KV cache that fits in free GPU memory\nand what the device can process again within 60 s (GPU) or 120 s (CPU),\nnever under 4,096 tokens, and is printed at start. --context N on agent,\nchat and daemon run sets it; chat leaves the oldest turns out of the\nprompt past it.\n\nFixes #168",
          "timestamp": "2026-11-29T23:48:46Z",
          "tree_id": "d19cc0d11926c752ee94d92198db9cd55fb83fd5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/da56ab6c36ce1f61e21ae62e0f0d856d461f397f"
        },
        "date": 1795997103703,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 516.39,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.68,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 532.83,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.867"
          },
          {
            "name": "macos-arm64 decode",
            "value": 41.09,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.22,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.78,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.012"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "wsj040303@gmail.com",
            "name": "ledd",
            "username": "wsj040303"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "69b51af046014d36fe939a2f1b26f8fda21770e3",
          "message": "fix: make allocation tracing opt-in (#158)\n\n* fix: make allocation tracing opt-in\n\n* fix: address alloc stats review feedback\n\n* test: assert tracked RAM usage grows in alloc-stats test\n\n* test: require alloc-stats feature for encoder_benchmark\n\n---------\n\nCo-authored-by: wsj <279978307+wsj040303@users.noreply.github.com>",
          "timestamp": "2026-11-30T11:14:43Z",
          "tree_id": "cfce0b8706f0f2a2410a4d7b4271fe2623e2b8c1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/69b51af046014d36fe939a2f1b26f8fda21770e3"
        },
        "date": 1796038753139,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.34,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.014"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.34,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.992"
          },
          {
            "name": "macos-arm64 embed",
            "value": 386.32,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.091"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.9,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.84,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.93,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c63355f7d4fe449ce51e33a9a40d93f8cffcf251",
          "message": "Registry downloads use HF_ENDPOINT (#243)\n\nModels named by their short name downloaded from huggingface.co even\nwith HF_ENDPOINT set, so the quickstart failed where huggingface.co is\nblocked and a mirror such as hf-mirror.com is used. Their huggingface.co\naddresses now go to HF_ENDPOINT, as Hub-address downloads already did.",
          "timestamp": "2026-11-30T12:37:18Z",
          "tree_id": "719642d34b35603ef18fcedf5cb3f44938885c8a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c63355f7d4fe449ce51e33a9a40d93f8cffcf251"
        },
        "date": 1796043859194,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 447.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.93,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 378.71,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.078"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.16,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.969"
          },
          {
            "name": "windows-x64 embed",
            "value": 555.92,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.47,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.011"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41e7886d58c3de48b8338229185495b31e3bf909",
          "message": "Quickstarts: browser page on 0.8 with visible errors, hello.cpp builds on GCC 12+, crate README on 0.8 (#248)\n\nThe browser quickstart imported kjarni-wasm 0.2 and showed an empty box when\na download failed. hello.cpp used <print>, which GCC 13 (Ubuntu 24.04's\ndefault) does not have; it now uses printf and builds with GCC 12, 13 and 14.\nThe crate README's dependency line said 0.2.",
          "timestamp": "2026-11-30T19:32:17Z",
          "tree_id": "bcaffb8076522c99a700078e725ff006bfadd1d5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/41e7886d58c3de48b8338229185495b31e3bf909"
        },
        "date": 1796068196833,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 683.22,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 403.39,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.822"
          },
          {
            "name": "macos-arm64 decode",
            "value": 30.44,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.162"
          },
          {
            "name": "windows-x64 embed",
            "value": 559.39,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.68,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.973"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5ef5a220295daa85778da1a954c4808dd54d938d",
          "message": "Load T5 configs with both FFN keys; count the start token in max_length (#250)",
          "timestamp": "2026-11-30T20:03:49Z",
          "tree_id": "5c480d17b59e133c76ff67db70a911a772bf72dd",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5ef5a220295daa85778da1a954c4808dd54d938d"
        },
        "date": 1796070286411,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 683.97,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.46,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 349.42,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.702"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.59,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.792"
          },
          {
            "name": "windows-x64 embed",
            "value": 534.59,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.990"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.35,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.031"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "79036394c8b67660ce391dfc188dde211e8fd305",
          "message": "Bump the npm group across 2 directories with 6 updates (#230)\n\nBumps the npm group with 5 updates in the /crates/kjarni-cli/web directory:\n\n| Package | From | To |\n| --- | --- | --- |\n| [dompurify](https://github.com/cure53/DOMPurify) | `3.4.17` | `3.5.0` |\n| [marked](https://github.com/markedjs/marked) | `18.1.2` | `18.3.0` |\n| [@sveltejs/vite-plugin-svelte](https://github.com/sveltejs/vite-plugin-svelte/tree/HEAD/packages/vite-plugin-svelte) | `5.1.1` | `7.3.2` |\n| [svelte](https://github.com/sveltejs/svelte/tree/HEAD/packages/svelte) | `5.57.3` | `5.59.2` |\n| [vite](https://github.com/vitejs/vite/tree/HEAD/packages/vite) | `6.4.5` | `8.4.0` |\n\nBumps the npm group with 1 update in the /crates/kjarni-wasm/ts directory: [typescript](https://github.com/microsoft/TypeScript).\n\n\nUpdates `dompurify` from 3.4.17 to 3.5.0\n- [Release notes](https://github.com/cure53/DOMPurify/releases)\n- [Commits](https://github.com/cure53/DOMPurify/compare/3.4.17...3.5.0)\n\nUpdates `marked` from 18.1.2 to 18.3.0\n- [Release notes](https://github.com/markedjs/marked/releases)\n- [Commits](https://github.com/markedjs/marked/compare/v18.1.2...v18.3.0)\n\nUpdates `@sveltejs/vite-plugin-svelte` from 5.1.1 to 7.3.2\n- [Release notes](https://github.com/sveltejs/vite-plugin-svelte/releases)\n- [Changelog](https://github.com/sveltejs/vite-plugin-svelte/blob/main/packages/vite-plugin-svelte/CHANGELOG.md)\n- [Commits](https://github.com/sveltejs/vite-plugin-svelte/commits/@sveltejs/vite-plugin-svelte@7.3.2/packages/vite-plugin-svelte)\n\nUpdates `svelte` from 5.57.3 to 5.59.2\n- [Release notes](https://github.com/sveltejs/svelte/releases)\n- [Changelog](https://github.com/sveltejs/svelte/blob/main/packages/svelte/CHANGELOG.md)\n- [Commits](https://github.com/sveltejs/svelte/commits/svelte@5.59.2/packages/svelte)\n\nUpdates `vite` from 6.4.5 to 8.4.0\n- [Release notes](https://github.com/vitejs/vite/releases)\n- [Changelog](https://github.com/vitejs/vite/blob/main/packages/vite/CHANGELOG.md)\n- [Commits](https://github.com/vitejs/vite/commits/v8.4.0/packages/vite)\n\nUpdates `typescript` from 5.9.3 to 7.0.2\n- [Release notes](https://github.com/microsoft/TypeScript/releases)\n- [Commits](https://github.com/microsoft/TypeScript/compare/v5.9.3...v7.0.2)\n\n---\nupdated-dependencies:\n- dependency-name: dompurify\n  dependency-version: 3.5.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: npm\n- dependency-name: marked\n  dependency-version: 18.3.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: npm\n- dependency-name: \"@sveltejs/vite-plugin-svelte\"\n  dependency-version: 7.3.2\n  dependency-type: direct:development\n  update-type: version-update:semver-major\n  dependency-group: npm\n- dependency-name: svelte\n  dependency-version: 5.59.2\n  dependency-type: direct:development\n  update-type: version-update:semver-minor\n  dependency-group: npm\n- dependency-name: vite\n  dependency-version: 8.4.0\n  dependency-type: direct:development\n  update-type: version-update:semver-major\n  dependency-group: npm\n- dependency-name: typescript\n  dependency-version: 7.0.2\n  dependency-type: direct:development\n  update-type: version-update:semver-major\n  dependency-group: npm\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-30T20:19:41Z",
          "tree_id": "e2425b04eaba72be1d9dc29d4c2256358334e80e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/79036394c8b67660ce391dfc188dde211e8fd305"
        },
        "date": 1796072836856,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 443.24,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.83,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 301.09,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.957"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.37,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.048"
          },
          {
            "name": "windows-x64 embed",
            "value": 547.5,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.986"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.03,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "876dc9c79bbd8f262088d50a093ee61508243f20",
          "message": "CI: Go version from go.mod; retry the wasm-pack install (#254)",
          "timestamp": "2026-11-30T21:54:17Z",
          "tree_id": "ffab15c0202a879ed317db6f83cd7264de6f072e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/876dc9c79bbd8f262088d50a093ee61508243f20"
        },
        "date": 1796077102516,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 499.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 375.63,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.806"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.79,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.35,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.59,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "wsj040303@gmail.com",
            "name": "ledd",
            "username": "wsj040303"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c75cb72bd33a12a6ed594d3aa37207a317c92a04",
          "message": "gpu-preflight-fix (#255)\n\nCo-authored-by: wsj <279978307+wsj040303@users.noreply.github.com>",
          "timestamp": "2026-11-30T23:18:34Z",
          "tree_id": "7e58a2d9035596e1f77d83ec7fd2226ef9511d5e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c75cb72bd33a12a6ed594d3aa37207a317c92a04"
        },
        "date": 1796081792984,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 709.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "linux-x64 decode",
            "value": 64.46,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.987"
          },
          {
            "name": "macos-arm64 embed",
            "value": 388.72,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.990"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.47,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 embed",
            "value": 979.91,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.018"
          },
          {
            "name": "windows-x64 decode",
            "value": 51.88,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.979"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1e730183cda7882fb5e0b9488af0388487a1d109",
          "message": "kjarni-wasm: start the worker when the wrapper is loaded from a CDN (#261)\n\nKjarni.load imported from jsDelivr, as the npm README shows, failed with\n\"Failed to construct 'Worker'\": the worker script is on the CDN's origin and\nbrowsers refuse cross-origin worker scripts. On that SecurityError the wrapper\nnow starts a module worker from a same-origin Blob that imports the script.\nThe new URL(...) form bundlers detect is kept for the first attempt.\n\ntests/browser/wrapper.mjs loads the wrapper from the page's origin and from a\nsecond origin with CORS, as a CDN serves it, and runs in the browser CI job.\nThe README's CDN examples pointed at 0.2; they now use 0.8.",
          "timestamp": "2026-11-30T23:37:14Z",
          "tree_id": "124fd2fa65f39397cc7dd05c270fa78014231e8d",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1e730183cda7882fb5e0b9488af0388487a1d109"
        },
        "date": 1796082527111,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 439.71,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 43.98,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 463.77,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.855"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.21,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.943"
          },
          {
            "name": "windows-x64 embed",
            "value": 1005.29,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.018"
          },
          {
            "name": "windows-x64 decode",
            "value": 51.43,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "348832990b9bb1a8b1d5a6dca8a99c6142e170ce",
          "message": "Remove the unused lru dependency and kjarni-wasm's stale lockfile (#252)\n\nkjarni-models and kjarni-wasm declared lru without using it. kjarni-wasm's\nown Cargo.lock predates it joining the workspace; cargo uses the root lock,\nso only Dependabot read it. Both carried lru 0.12.5, which GHSA-rhfx-m35p-ff5j\ncovers.",
          "timestamp": "2026-11-30T23:37:46Z",
          "tree_id": "680013ddd5e16089dccea63ced586b247db38e6f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/348832990b9bb1a8b1d5a6dca8a99c6142e170ce"
        },
        "date": 1796083711994,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.13,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.010"
          },
          {
            "name": "macos-arm64 embed",
            "value": 326.41,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 decode",
            "value": 16.97,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.720"
          },
          {
            "name": "windows-x64 embed",
            "value": 566.21,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.11,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.010"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "wsj040303@gmail.com",
            "name": "ledd",
            "username": "wsj040303"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a4d8d21957f9605f6272f643a6ab61e2bdba662e",
          "message": "Report total document chunks during embedding progress (#183)",
          "timestamp": "2026-12-01T10:19:22Z",
          "tree_id": "b274e0ef4be015f76ff147e58cd3ddd783cde7f9",
          "url": "https://github.com/kjarni-ai/kjarni/commit/a4d8d21957f9605f6272f643a6ab61e2bdba662e"
        },
        "date": 1796122176057,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 496.19,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.22,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.011"
          },
          {
            "name": "macos-arm64 embed",
            "value": 427.71,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.020"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.18,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.835"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.2,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.34,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bdca49ee0bc99583861a43cd3a843daf4e8d07c5",
          "message": "MCP: summarize tool (#264)",
          "timestamp": "2026-12-01T12:18:13Z",
          "tree_id": "6489dd517969d4b9416730c434e5290b1f8ff410",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bdca49ee0bc99583861a43cd3a843daf4e8d07c5"
        },
        "date": 1796128793810,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 496.38,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.02,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 450.21,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.915"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.02,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.689"
          },
          {
            "name": "windows-x64 embed",
            "value": 589.17,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.34,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0064984590853e4511805039e0a832e1cfa9f16b",
          "message": "README: Glama MCP directory badge (#267)",
          "timestamp": "2026-12-01T13:44:37Z",
          "tree_id": "2b1066a4e10ac25d8e06f6cda4e641c09c80cddd",
          "url": "https://github.com/kjarni-ai/kjarni/commit/0064984590853e4511805039e0a832e1cfa9f16b"
        },
        "date": 1796134135846,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 527.48,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.16,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 417.3,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.981"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.79,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.026"
          },
          {
            "name": "windows-x64 embed",
            "value": 946.74,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.980"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.37,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.021"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bc7c430e68a95789672fd53ebf1c6297ada4d07d",
          "message": "GPU: out-of-VRAM while loading is an error; VRAM preflight uses the loader's rule (#263)",
          "timestamp": "2026-12-01T18:05:58Z",
          "tree_id": "3003c3d1ffb487c19e6d7d22007939e3714c5aa7",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bc7c430e68a95789672fd53ebf1c6297ada4d07d"
        },
        "date": 1796149837618,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 697.92,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 61.93,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.974"
          },
          {
            "name": "macos-arm64 embed",
            "value": 371.26,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.946"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.53,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.016"
          },
          {
            "name": "windows-x64 embed",
            "value": 840.34,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.985"
          },
          {
            "name": "windows-x64 decode",
            "value": 40.63,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.976"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "distinct": true,
          "id": "6644c20bafc508bf23a41c2fe7c526b6cb6674b1",
          "message": "Release 0.8.4",
          "timestamp": "2026-12-01T18:06:54Z",
          "tree_id": "b0af1395f971670a5b151878c18747ec0db804b4",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6644c20bafc508bf23a41c2fe7c526b6cb6674b1"
        },
        "date": 1796150567870,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 712.79,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.049"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.9,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 496.65,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.149"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.18,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.901"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.65,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.81,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "distinct": true,
          "id": "6644c20bafc508bf23a41c2fe7c526b6cb6674b1",
          "message": "Release 0.8.4",
          "timestamp": "2026-12-01T18:06:54Z",
          "tree_id": "b0af1395f971670a5b151878c18747ec0db804b4",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6644c20bafc508bf23a41c2fe7c526b6cb6674b1"
        },
        "date": 1796150993236,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.63,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.96,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.010"
          },
          {
            "name": "windows-x64 embed",
            "value": 511.04,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.915"
          },
          {
            "name": "windows-x64 decode",
            "value": 36.72,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.955"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1de19c39b09087ddf7e92f95e275471534005379",
          "message": "Read PDFs: text extraction in the document loader (#268)",
          "timestamp": "2026-12-01T19:27:14Z",
          "tree_id": "c248a322833b4e551bb6ca10d5ef00897a77795a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1de19c39b09087ddf7e92f95e275471534005379"
        },
        "date": 1796154606953,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 500.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.04,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 embed",
            "value": 557.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.67,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5fc460b7507b56e06c56b9c8778d50bc36689a3b",
          "message": "CI: give the NuGet push 30 minutes (#270)",
          "timestamp": "2026-12-01T19:59:36Z",
          "tree_id": "8627adae78b51e135c1413fa1eb768efff1a4ce8",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5fc460b7507b56e06c56b9c8778d50bc36689a3b"
        },
        "date": 1796156337103,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.76,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.02,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.992"
          },
          {
            "name": "macos-arm64 embed",
            "value": 481.26,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.028"
          },
          {
            "name": "macos-arm64 decode",
            "value": 30.72,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.879"
          },
          {
            "name": "windows-x64 embed",
            "value": 510.72,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.057"
          },
          {
            "name": "windows-x64 decode",
            "value": 35.79,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.927"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "67aa43ca8c6c58f30080a3ea8457fcc5aafa5948",
          "message": "Summarizer: read a long text to the end instead of cutting it (#269)",
          "timestamp": "2026-12-01T20:45:42Z",
          "tree_id": "5a75264cf9b013c823d76006929099ee7cfd23c4",
          "url": "https://github.com/kjarni-ai/kjarni/commit/67aa43ca8c6c58f30080a3ea8457fcc5aafa5948"
        },
        "date": 1796159433318,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 445.3,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 433.88,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.951"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.88,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.23,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.85,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "66ca939794f839668817af437b5190ede0c80760",
          "message": "MCP: subtitles from transcribe, and write_subtitles (#271)\n\ntranscribe takes format text, srt or vtt. write_subtitles writes the subtitles\nnext to the audio and returns only the path; it is not read-only, and refuses\nto replace a file unless overwrite is true.\n\nCloses #189",
          "timestamp": "2026-12-01T22:52:43Z",
          "tree_id": "1a260e06eb73542aa93adaa9dfd01ab5614aabfc",
          "url": "https://github.com/kjarni-ai/kjarni/commit/66ca939794f839668817af437b5190ede0c80760"
        },
        "date": 1796166979977,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 500.94,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.9,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 631.89,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.052"
          },
          {
            "name": "macos-arm64 decode",
            "value": 40.94,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.074"
          },
          {
            "name": "windows-x64 embed",
            "value": 537.99,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.15,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.022"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8c6e515a737f4abe736d995f1a8543e6722f95c3",
          "message": "Run Qwen3-ASR on the GPU (#272)",
          "timestamp": "2026-12-02T08:10:35Z",
          "tree_id": "e5a2533c6eea36b538eac6e5a6656a3a625fbe4c",
          "url": "https://github.com/kjarni-ai/kjarni/commit/8c6e515a737f4abe736d995f1a8543e6722f95c3"
        },
        "date": 1796200174332,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.61,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.008"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.73,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 502.36,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.192"
          },
          {
            "name": "macos-arm64 decode",
            "value": 28.74,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.342"
          },
          {
            "name": "windows-x64 embed",
            "value": 548.61,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 36.55,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36afd72f47971bba0a4dd1b0c857482c93e60920",
          "message": "Kyutai streaming speech to text (kyutai-stt-1b-en-fr), CPU and GPU (#273)",
          "timestamp": "2026-12-02T09:35:45Z",
          "tree_id": "dd790ae28aafae66875171e45209544de516ca89",
          "url": "https://github.com/kjarni-ai/kjarni/commit/36afd72f47971bba0a4dd1b0c857482c93e60920"
        },
        "date": 1796206245270,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 684.11,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.984"
          },
          {
            "name": "linux-x64 decode",
            "value": 61.3,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.988"
          },
          {
            "name": "macos-arm64 embed",
            "value": 386.28,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.89,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.049"
          },
          {
            "name": "windows-x64 embed",
            "value": 966.17,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.010"
          },
          {
            "name": "windows-x64 decode",
            "value": 53.79,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.033"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "be48df006474ba47ced911e3a5d2ce9668899edf",
          "message": "Registry: Qwen3-ASR and Qwen 2.5 from the kjarni-ai organisation (#274)",
          "timestamp": "2026-12-02T10:51:56Z",
          "tree_id": "058294dd0bab25e9083191713a3889ede6dd379a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/be48df006474ba47ced911e3a5d2ce9668899edf"
        },
        "date": 1796209786091,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.08,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.89,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.008"
          },
          {
            "name": "macos-arm64 embed",
            "value": 335.39,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.035"
          },
          {
            "name": "macos-arm64 decode",
            "value": 16.68,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.919"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.26,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.63,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.986"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00902dc410e1a84b87145196a12a698d8f52608c",
          "message": "Release 0.8.5 (#281)",
          "timestamp": "2026-12-02T11:35:17Z",
          "tree_id": "a428223f51f81c7acd4de74cb411db8c81efda85",
          "url": "https://github.com/kjarni-ai/kjarni/commit/00902dc410e1a84b87145196a12a698d8f52608c"
        },
        "date": 1796212624567,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 528.59,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.99,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 374.34,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.915"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.26,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.829"
          },
          {
            "name": "windows-x64 embed",
            "value": 439.63,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          },
          {
            "name": "windows-x64 decode",
            "value": 29.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00902dc410e1a84b87145196a12a698d8f52608c",
          "message": "Release 0.8.5 (#281)",
          "timestamp": "2026-12-02T11:35:17Z",
          "tree_id": "a428223f51f81c7acd4de74cb411db8c81efda85",
          "url": "https://github.com/kjarni-ai/kjarni/commit/00902dc410e1a84b87145196a12a698d8f52608c"
        },
        "date": 1796212938580,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 558.42,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 31.55,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 494.84,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.088"
          },
          {
            "name": "macos-arm64 decode",
            "value": 29.33,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.089"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.91,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.47,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.989"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4ad8fa10e6c94538d0e14870634ddfcdb4d2a31a",
          "message": "Serve: accept decimal temperature, top_p, min_p and repetition_penalty (#282)",
          "timestamp": "2026-12-02T14:46:31Z",
          "tree_id": "4bd2652e07a618b774ddf0ddbcc72867086b1ee9",
          "url": "https://github.com/kjarni-ai/kjarni/commit/4ad8fa10e6c94538d0e14870634ddfcdb4d2a31a"
        },
        "date": 1796223997526,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 504.65,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.46,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 602.91,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.945"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.79,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.065"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.4,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.963"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e69f7f4282e7e0d6eb99cf9792ce3e2eee28613",
          "message": "Subtitles from a whole transcript in the C API (#284)",
          "timestamp": "2026-12-02T18:31:28Z",
          "tree_id": "9b27ae38d835c698bcab37432b869f96aa495b08",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3e69f7f4282e7e0d6eb99cf9792ce3e2eee28613"
        },
        "date": 1796237680162,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 499.61,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.75,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.992"
          },
          {
            "name": "macos-arm64 embed",
            "value": 631.83,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.100"
          },
          {
            "name": "macos-arm64 decode",
            "value": 37.48,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.985"
          },
          {
            "name": "windows-x64 embed",
            "value": 465.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.78,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d25abd9e76e31dc5b5291b141d85f8b2cc21a27e",
          "message": "GPU decoder: hold the logits staging buffer until it is read back (#287)",
          "timestamp": "2026-12-02T21:35:55Z",
          "tree_id": "b2db914c403744ea6c719a8ebad26f6e6ad2f5f1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/d25abd9e76e31dc5b5291b141d85f8b2cc21a27e"
        },
        "date": 1796249070187,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 502.25,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 embed",
            "value": 479.23,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.888"
          },
          {
            "name": "macos-arm64 decode",
            "value": 36.21,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.509"
          },
          {
            "name": "windows-x64 embed",
            "value": 552.52,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "967189791baf21e5cf3dbe01b4c788bd0144c4b7",
          "message": "Remove files from an index through the C API, Python, C# and C++ (#283)",
          "timestamp": "2026-12-02T21:40:18Z",
          "tree_id": "fe6c35df9ed13c8c8dda44410b1f921a5bebe953",
          "url": "https://github.com/kjarni-ai/kjarni/commit/967189791baf21e5cf3dbe01b4c788bd0144c4b7"
        },
        "date": 1796250683381,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 443.77,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.012"
          },
          {
            "name": "linux-x64 decode",
            "value": 34.86,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "macos-arm64 embed",
            "value": 438.28,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.031"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.95,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.126"
          },
          {
            "name": "windows-x64 embed",
            "value": 581.15,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 23.28,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.988"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a58f6c8f4617333015dcc84a2eb2d63aa5e4a140",
          "message": "Live speech to text from the microphone (kjarni listen) (#285)",
          "timestamp": "2026-12-02T22:16:10Z",
          "tree_id": "f31fca5cc7e2024886ee47e822a686e9f004774d",
          "url": "https://github.com/kjarni-ai/kjarni/commit/a58f6c8f4617333015dcc84a2eb2d63aa5e4a140"
        },
        "date": 1796251779606,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.64,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.66,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 456.28,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.990"
          },
          {
            "name": "macos-arm64 decode",
            "value": 33.19,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.036"
          },
          {
            "name": "windows-x64 embed",
            "value": 508.11,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 35.26,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.026"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3c3a581ced91db42b16ae2f2171138394d21510b",
          "message": "Audio: read M4A, MP4 and AAC (#297)\n\nsymphonia's aac and isomp4 decoders are switched on, and the extensions the\nloader reads live in one list, AUDIO_EXTENSIONS, which the transcriber's\nvalidation and the server's format check use instead of their own copies.\nThe server also recognises MP4 and ADTS audio from the first bytes.",
          "timestamp": "2026-12-03T07:13:33Z",
          "tree_id": "69cadb08d8cc8c2a4e49b24ceb75704f1f0d756f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3c3a581ced91db42b16ae2f2171138394d21510b"
        },
        "date": 1796283704438,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 438.56,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.76,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 embed",
            "value": 580.3,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 decode",
            "value": 37.15,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.076"
          },
          {
            "name": "windows-x64 embed",
            "value": 455.83,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.61,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.024"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8be848c245dc970c6df942bd379912a388b97c01",
          "message": "Many live Kyutai streams on one model (#298)\n\n* Many live Kyutai streams on one model\n\nKyutaiModel holds the weights, shared by any number of streams; each\nKyutaiStream keeps its own Mimi convolution states, attention windows and\ntext state. push_batch steps many streams together: Mimi's convolutions\nper stream in parallel, its transformer and the quantizer once over every\nstream's rows, and the language model once per frame for all of them.\n\nOn the GPU each layer keeps a window per slot, keys transposed so\nattention reads them coalesced, and a bf16 product kernel applies each\nweight row to every stream's row, summing a row in the same order\nwhatever the batch, so each stream gets exactly the words it gets alone.\nKyutaiOptions::max_streams sets the slots; a stream frees its slot when\ndropped. KyutaiStt keeps its API as one stream on its own model.\n\nCloses #288.\n\n* Live transcription over a WebSocket in kjarni serve (#299)\n\n/v1/audio/live takes mono 16-bit or float samples at any sample rate\nand sends each word as JSON as soon as it is heard; {\"type\":\"finish\"}\nends a session with the remaining words and \"done\".\n\nKyutai transcribers now share one model through a stepping thread:\nevery live session and file job is a stream of its own, stepped\ntogether in rounds of at most 160 ms of audio, so jobs no longer end\neach other and many clients share the GPU. TranscriberBuilder gains\nmax_streams; kjarni serve gains --live-streams (default 4).\n\nPart of #175.",
          "timestamp": "2026-12-03T07:35:21Z",
          "tree_id": "d94e29ed2415a731e32b34a33b22e14abef7b83f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/8be848c245dc970c6df942bd379912a388b97c01"
        },
        "date": 1796284970239,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 697.63,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.006"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.19,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.004"
          },
          {
            "name": "macos-arm64 embed",
            "value": 1004.34,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.046"
          },
          {
            "name": "macos-arm64 decode",
            "value": 53.85,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.045"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.61,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.12,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "166fc83461573440ca76ec1ae6a2512dd4924bbf",
          "message": "Whisper in the browser (#300)\n\nWasmTranscriber runs Whisper on the CPU in kjarni-wasm, from a .kjq: 16 kHz\nmono samples in, text, language and timed segments out, the transcript the\nnative library writes for the same weights. decode_audio_file reads WAV,\nMP3, FLAC and OGG Vorbis as the native library does, and\nexamples/transcribe.html transcribes a dropped file in a worker.\n\nThe encoder-decoder pipeline builds for wasm32, CPU-only and with wasm-gpu;\nits GPU parts stay native. WhisperModel::transcribe_samples is the whole\nrecording path the Transcriber used, now shared, and from_kjq loads from\nbytes. quantize_model.py gains --format f32, which packs a model unquantized.\n\nA quantized encoder with a hidden size of 512 or less no longer tries to\nfuse its Q, K and V into one f32 matrix, which panicked for whisper-tiny\nfrom a kjq8 file.\n\nCloses #177",
          "timestamp": "2026-12-03T08:04:21Z",
          "tree_id": "00ed22f8bde2f86f855f04336d7428030616282c",
          "url": "https://github.com/kjarni-ai/kjarni/commit/166fc83461573440ca76ec1ae6a2512dd4924bbf"
        },
        "date": 1796286335287,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 532.9,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.54,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 432.25,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.034"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.44,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.875"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.35,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.97,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d24ffff42aae2bf92cf85884b6067d3da43ca040",
          "message": "Go: RemoveFromIndex, and whole-transcript subtitles from the C API (#296)\n\nRemoveFromIndex calls kjarni_index_remove. Transcript.ToSRT and ToVTT call\nkjarni_transcription_srt and _vtt instead of keeping their own copy of the\nno-segments fallback. All three symbols are optional, so an older library\nstill loads and the functions say what is missing.",
          "timestamp": "2026-12-03T08:29:54Z",
          "tree_id": "08078962e3de5439e05fe5ba91f75c01aa1769e5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/d24ffff42aae2bf92cf85884b6067d3da43ca040"
        },
        "date": 1796288533022,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 597.05,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.980"
          },
          {
            "name": "linux-x64 decode",
            "value": 55.31,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.014"
          },
          {
            "name": "macos-arm64 embed",
            "value": 369.54,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.017"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.64,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.992"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.58,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.984"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e102df99c87bdae5d097e2d071efd8cf098737e",
          "message": "Speculative decoding for Qwen 3.5: prompt lookup and its own MTP head (#301)",
          "timestamp": "2026-12-03T08:38:14Z",
          "tree_id": "46403f9cca07728b870a9b9efda6810a4fa5aa45",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3e102df99c87bdae5d097e2d071efd8cf098737e"
        },
        "date": 1796289514717,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 648.64,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.988"
          },
          {
            "name": "linux-x64 decode",
            "value": 27.32,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 357.36,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.092"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.24,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.968"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.43,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.981"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.06,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bdcc8972c297640d1afbc0d05862235d1bab11ff",
          "message": "test-everything builds the Whisper fixture; --draft mtp names a GGUF as the reason (#302)",
          "timestamp": "2026-12-03T10:28:46Z",
          "tree_id": "6ed2ae354948847bf4560e6852077a45eb30c8f0",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bdcc8972c297640d1afbc0d05862235d1bab11ff"
        },
        "date": 1796295175558,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 440.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 43.14,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 376.52,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.046"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.03,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.983"
          },
          {
            "name": "windows-x64 embed",
            "value": 437.06,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 29.71,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.991"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41ef89b0c753b37b718bae860f54b2945e6dec06",
          "message": "Release 0.8.6 (#303)",
          "timestamp": "2026-12-03T10:29:05Z",
          "tree_id": "a4e40e1032bc3e1ab5acb026f7058b0eddfa83e2",
          "url": "https://github.com/kjarni-ai/kjarni/commit/41ef89b0c753b37b718bae860f54b2945e6dec06"
        },
        "date": 1796296487552,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 505.45,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.008"
          },
          {
            "name": "macos-arm64 embed",
            "value": 343.85,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.090"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.5,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.916"
          },
          {
            "name": "windows-x64 embed",
            "value": 559.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.62,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.960"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41ef89b0c753b37b718bae860f54b2945e6dec06",
          "message": "Release 0.8.6 (#303)",
          "timestamp": "2026-12-03T10:29:05Z",
          "tree_id": "a4e40e1032bc3e1ab5acb026f7058b0eddfa83e2",
          "url": "https://github.com/kjarni-ai/kjarni/commit/41ef89b0c753b37b718bae860f54b2945e6dec06"
        },
        "date": 1796302178123,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 675.07,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.991"
          },
          {
            "name": "linux-x64 decode",
            "value": 27.62,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 embed",
            "value": 898.93,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 decode",
            "value": 48.18,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.971"
          },
          {
            "name": "windows-x64 embed",
            "value": 591.34,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.48,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "pjtkfzdjmf@privaterelay.appleid.com",
            "name": "Sylan1024",
            "username": "ningsiyuan1024"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "37c33ef4d14b36507a9f7c39e78bb18a0b72abc7",
          "message": "Support ByT5 byte tokenization and non-square T5 attention (#242)\n\nCo-authored-by: ningsiyuan1024 <255516746+ningsiyuan1024@users.noreply.github.com>",
          "timestamp": "2026-12-03T21:27:06Z",
          "tree_id": "847f5069f4638b181d4f6f554af7daeab2018afa",
          "url": "https://github.com/kjarni-ai/kjarni/commit/37c33ef4d14b36507a9f7c39e78bb18a0b72abc7"
        },
        "date": 1796334388951,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 688.02,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.992"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.98,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.998"
          },
          {
            "name": "macos-arm64 embed",
            "value": 402.41,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.65,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.022"
          },
          {
            "name": "windows-x64 embed",
            "value": 554.08,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.05,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e63c42a2e0dc9abc32a322538ba37bc656268a08",
          "message": "Speaker diarization with Nemotron 3 Diarization (#304)",
          "timestamp": "2026-12-03T23:11:42Z",
          "tree_id": "e2766f650deaf56170640a5139c5a8d0fef547bc",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e63c42a2e0dc9abc32a322538ba37bc656268a08"
        },
        "date": 1796340491341,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 601.63,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.990"
          },
          {
            "name": "linux-x64 decode",
            "value": 55.07,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.036"
          },
          {
            "name": "macos-arm64 embed",
            "value": 411.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.044"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.02,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 embed",
            "value": 937.55,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.013"
          },
          {
            "name": "windows-x64 decode",
            "value": 48.75,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.936"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e9a467bcf27f838e650a5062209c93808b1e29d7",
          "message": "Speaker labels and their bindings onto main (#306, #307) (#308)",
          "timestamp": "2026-12-03T23:36:23Z",
          "tree_id": "b41b9bedb39fdfb934177877bc5c9f1a5c4de59f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e9a467bcf27f838e650a5062209c93808b1e29d7"
        },
        "date": 1796342424099,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 498.83,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.13,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 385.5,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.058"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.76,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.077"
          },
          {
            "name": "windows-x64 embed",
            "value": 951.15,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 51.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "88837de9943eea4bda3837e14cbb5ff7dd524b55",
          "message": "Progress and cancel for transcription, in Rust, C and every binding (#309)\n\nTranscribeControl carries a per-call progress callback and a cancel flag.\nWhisper checks the flag before each token and window, the diarizer before\neach chunk, and the call returns Cancelled. A new Diarizing stage reports\nthe diarizer's chunks. The C API adds transcribe_file_with and\ntranscribe_pcm_with, taking a progress function with plain arguments and a\ncancel token. C# gets TranscribeFileAsync with IProgress and a\nCancellationToken, Python on_progress and cancel, Go a context, and C++ a\nstop_token. An exception or panic in a handler cancels the work and is\nraised once the call returns.",
          "timestamp": "2026-12-04T07:33:43Z",
          "tree_id": "029900c30e502ba93f6dc0c5202d1355a807dcc1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/88837de9943eea4bda3837e14cbb5ff7dd524b55"
        },
        "date": 1796372566858,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 493.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.95,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 506.73,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.097"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.64,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.724"
          },
          {
            "name": "windows-x64 embed",
            "value": 555.49,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.988"
          },
          {
            "name": "windows-x64 decode",
            "value": 36.99,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.984"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6c5dcc99571900683e1874333f39d9ec71f6745e",
          "message": "Whisper: suppress non-speech tokens, and no GPU hang inside tokio (#313)\n\n* Whisper on a GPU no longer hangs inside a tokio task\n\nThe GPU decoder blocks on the inference pool's tokio lock once a token.\nInside a tokio task each take spends the task's cooperative budget,\nwhich block_on never returns to tokio, so after about 128 tokens the\nlock spun as pending for good: kjarni transcribe --gpu --timestamps\nnever finished two minutes of audio. The blocking calls now run\nunconstrained, as Qwen3-ASR's already do.\n\n* Whisper never picks a non-speech token\n\ntransformers applies each Whisper generation_config's suppress_tokens,\nthe symbols OpenAI's tokenizer calls non-speech, and its\nbegin_suppress_tokens; Kjarni applied neither. On the noise opening an\nAMI meeting turbo's likeliest first word is \" *\", and from it Kjarni\nwrote \"*Squeak*\" for 28 seconds where transformers wrote speech. The\nlist comes from the tokenizer as OpenAI's code builds it and matches\nthe generation configs of whisper-small and whisper-large-v3.",
          "timestamp": "2026-12-04T07:40:31Z",
          "tree_id": "01c4128fbd03eb0e74013550676820c8a8ea93d6",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6c5dcc99571900683e1874333f39d9ec71f6745e"
        },
        "date": 1796374176961,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 670.74,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "linux-x64 decode",
            "value": 59.3,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 637.93,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.038"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.5,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "windows-x64 embed",
            "value": 467.77,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.03,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c26ce55cde5be4eebcdea70dda2a4bd2f8eccff8",
          "message": "Release 0.8.7 (#317)",
          "timestamp": "2026-12-04T08:43:13Z",
          "tree_id": "56b1e007353c8467560b1667edc40f70b889a180",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c26ce55cde5be4eebcdea70dda2a4bd2f8eccff8"
        },
        "date": 1796375770881,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 448.8,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.12,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 487.84,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.132"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.43,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.199"
          },
          {
            "name": "windows-x64 embed",
            "value": 846.51,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.58,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.081"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0f888adbfc61cb12d0af63c168f87ba817d37e2c",
          "message": "The C++ reference lists constants (#318)",
          "timestamp": "2026-12-04T10:31:28Z",
          "tree_id": "a3afef2f2ad39adb122d7f0b4a478b765bff6c2e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/0f888adbfc61cb12d0af63c168f87ba817d37e2c"
        },
        "date": 1796382175527,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 658.62,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.991"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.1,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.019"
          },
          {
            "name": "macos-arm64 embed",
            "value": 419.35,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.928"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.84,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.058"
          },
          {
            "name": "windows-x64 embed",
            "value": 512.22,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 34.88,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.023"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0f888adbfc61cb12d0af63c168f87ba817d37e2c",
          "message": "The C++ reference lists constants (#318)",
          "timestamp": "2026-12-04T10:31:28Z",
          "tree_id": "a3afef2f2ad39adb122d7f0b4a478b765bff6c2e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/0f888adbfc61cb12d0af63c168f87ba817d37e2c"
        },
        "date": 1796382969859,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 680.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 58.94,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.954"
          },
          {
            "name": "macos-arm64 embed",
            "value": 562.2,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.990"
          },
          {
            "name": "macos-arm64 decode",
            "value": 41.14,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.102"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.93,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "57c34381aba4c4fd0ccfc4f033f5e7c9c36696e7",
          "message": "Transcriber: a prompt, a speaker limit, word probabilities, and Windows on ARM (#319)\n\n* Transcriber: a prompt, a speaker limit, and each word's probability\n\nA prompt gives the model names and terms to expect: Whisper reads it after\n<|startofprev|> before each window, as OpenAI's transcribe does with\ninitial_prompt and carry_initial_prompt; Qwen3-ASR reads it as its context.\nmax_speakers keeps the voices heard longest. Whisper's timed words carry the\nmean probability of their tokens. In Rust, C, C#, Python, Go, C++, the CLI and\nkjarni serve's prompt field.\n\n* Windows on ARM, and transcription on Windows in CI\n\nA native aarch64-pc-windows-msvc build with the ARM kernel tests and the smoke\ntest, shipped in the release, the NuGet package (win-arm64) and a win_arm64\nwheel. The C# transcriber and model tests run on Windows, x64 and ARM, against\nthe DLL each build ships.\n\n* Potential fix for pull request finding 'CodeQL / Workflow does not contain permissions'\n\nCo-authored-by: Copilot Autofix powered by AI <62310815+github-advanced-security[bot]@users.noreply.github.com>\n\n---------\n\nCo-authored-by: Copilot Autofix powered by AI <62310815+github-advanced-security[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-04T11:26:22Z",
          "tree_id": "5d00fd3b90a3dd199ec3eca4d2a2693d861db761",
          "url": "https://github.com/kjarni-ai/kjarni/commit/57c34381aba4c4fd0ccfc4f033f5e7c9c36696e7"
        },
        "date": 1796385050260,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 452.09,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.34,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 356.37,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.982"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.22,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.933"
          },
          {
            "name": "windows-x64 embed",
            "value": 626.28,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.94,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.989"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6202eeabd42db2f1cdb91e57bc45fb07987e763a",
          "message": "Server: speakers and word times from /v1/audio/transcriptions (#328)",
          "timestamp": "2026-12-04T14:29:36Z",
          "tree_id": "a5385d9e11f525f5f772b4231649671188e5e12a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6202eeabd42db2f1cdb91e57bc45fb07987e763a"
        },
        "date": 1796396589673,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 447.84,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "macos-arm64 embed",
            "value": 392.83,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.07,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.139"
          },
          {
            "name": "windows-x64 embed",
            "value": 476.34,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.69,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e12c5c77815fd130861c4dca8cf96c6fbd7db337",
          "message": "CLI: kjarni similarity takes every embedding model (#329)",
          "timestamp": "2026-12-04T18:52:24Z",
          "tree_id": "592ce5d04dd712d94a6f724385fd20f8445438bd",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e12c5c77815fd130861c4dca8cf96c6fbd7db337"
        },
        "date": 1796411763749,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.76,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.54,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.8,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.62,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.022"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "eece7e7dc7cc472b256627030088ba156ba2f18e",
          "message": "Tiny Llama, Qwen2 and GPT-2 checked against transformers, and on the GPU (#332)\n\nEach decoder gets a 2-layer random checkpoint with the script that wrote it\nand transformers 4.57's logits and greedy tokens, as Mistral, Phi-3 and\nQwen3.5 have. All six also run on the GPU.\n\nTwo bugs they found:\n- GpuRoPE had only LongRoPE's short tables, so Phi-3.5 on the GPU drifted\n  from transformers once a pass reached past 4,096 tokens.\n- GPT-2 checkpoints saved by transformers did not load: the tensors carry a\n  transformer. prefix and the context length is only in n_positions.",
          "timestamp": "2026-12-04T21:58:37Z",
          "tree_id": "877d8f07670247f44262cdc2160dd2db34c83bb1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/eece7e7dc7cc472b256627030088ba156ba2f18e"
        },
        "date": 1796422978669,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 682.78,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.57,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.988"
          },
          {
            "name": "macos-arm64 embed",
            "value": 417.62,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.027"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.52,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.947"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.4,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.78,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aeb9f3d177fc8cf1ac7798da03609be99a5c2f53",
          "message": "Download registry models from kjarni-ai (#331)",
          "timestamp": "2026-12-04T22:05:40Z",
          "tree_id": "1f8a490840c719f65fc57841b56e2c24dc8d19c3",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aeb9f3d177fc8cf1ac7798da03609be99a5c2f53"
        },
        "date": 1796423904683,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 445.85,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.92,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 957.92,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.156"
          },
          {
            "name": "macos-arm64 decode",
            "value": 47.47,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.142"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.29,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.3,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6614693dbdb79511456c64fb0228592a8f1c2173",
          "message": "Zero-shot classification from every binding (#330)\n\nLabels given to a Classifier built on a natural-language-inference model are\nthe labels to choose from, and classify runs zero-shot classification over\nthem. Go gets WithLabels and WithMultiLabel, C++ ClassifierOptions gets labels\nand multi_label.",
          "timestamp": "2026-12-05T12:04:39Z",
          "tree_id": "cd178ae3228bc3e441fd6645f2e0d6bef1eb4f12",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6614693dbdb79511456c64fb0228592a8f1c2173"
        },
        "date": 1796473940302,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 752.81,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 67.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 437.76,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.918"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.57,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.831"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.54,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.24,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ae38352ae01852e1385867f582df768b9ff74ac",
          "message": "Tiny encoders against transformers, GPU checks in CI (#334)",
          "timestamp": "2026-12-05T14:02:42Z",
          "tree_id": "a08815d919e9112afb5c6df25478d30ba86fd132",
          "url": "https://github.com/kjarni-ai/kjarni/commit/7ae38352ae01852e1385867f582df768b9ff74ac"
        },
        "date": 1796481161494,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 408.9,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.67,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 458.3,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.878"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.15,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.149"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.39,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.76,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aef0cbf2bff3256ebdfb6572606fb8dcd4cab620",
          "message": "Tiny BART, Marian and T5 against transformers (#337)",
          "timestamp": "2026-12-05T14:36:56Z",
          "tree_id": "5c4e6ee052259f2be6025b63c7e86c02fa48be46",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aef0cbf2bff3256ebdfb6572606fb8dcd4cab620"
        },
        "date": 1796482632148,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 398.15,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.96,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 427.73,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.883"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.58,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.846"
          },
          {
            "name": "windows-x64 embed",
            "value": 621.6,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.56,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.994"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c245a3049433e535277ecda0fe97a032746c3e7f",
          "message": "Every registry encoder and seq2seq model against PyTorch (#338)",
          "timestamp": "2026-12-05T16:20:47Z",
          "tree_id": "2c32eb571872e631edc6e9bc72e7d9210b5a4aa6",
          "url": "https://github.com/kjarni-ai/kjarni/commit/c245a3049433e535277ecda0fe97a032746c3e7f"
        },
        "date": 1796488781121,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 498.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.84,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 396.9,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.013"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.38,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.952"
          },
          {
            "name": "windows-x64 embed",
            "value": 558.93,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.56,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.995"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0e82216d211a59d6cd582d094b96e97c1e00f44c",
          "message": "Whisper out of GPU memory is an error; speech models against transformers (#344)",
          "timestamp": "2026-12-05T20:06:27Z",
          "tree_id": "efb4752c2a538a0762b9a4e07d9cdc0c6568d601",
          "url": "https://github.com/kjarni-ai/kjarni/commit/0e82216d211a59d6cd582d094b96e97c1e00f44c"
        },
        "date": 1796502600777,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 498.27,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.85,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 463.16,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.875"
          },
          {
            "name": "macos-arm64 decode",
            "value": 29.43,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.955"
          },
          {
            "name": "windows-x64 embed",
            "value": 551.87,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.017"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.92,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.991"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2d1b1532d866dbe3f36b7789633529b5369397cb",
          "message": "Release 0.8.8 (#320)",
          "timestamp": "2026-12-05T21:20:05Z",
          "tree_id": "a9ec23fa947d00d0fcb22bb20b595e457094f583",
          "url": "https://github.com/kjarni-ai/kjarni/commit/2d1b1532d866dbe3f36b7789633529b5369397cb"
        },
        "date": 1796506859811,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 503.05,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.05,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 495.5,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.024"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.22,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.797"
          },
          {
            "name": "windows-x64 embed",
            "value": 952.03,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.91,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2d1b1532d866dbe3f36b7789633529b5369397cb",
          "message": "Release 0.8.8 (#320)",
          "timestamp": "2026-12-05T21:20:05Z",
          "tree_id": "a9ec23fa947d00d0fcb22bb20b595e457094f583",
          "url": "https://github.com/kjarni-ai/kjarni/commit/2d1b1532d866dbe3f36b7789633529b5369397cb"
        },
        "date": 1796507048828,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 734.38,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 28.67,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 637.13,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.038"
          },
          {
            "name": "macos-arm64 decode",
            "value": 41.27,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "windows-x64 embed",
            "value": 463.86,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.44,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1b81dd4ebb90df85e95567be92d8542330fa2158",
          "message": "T5 on the GPU (#345)",
          "timestamp": "2026-12-05T22:50:36Z",
          "tree_id": "cbb603aa95100df6ac5cdd3382cf48fd06f351bb",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1b81dd4ebb90df85e95567be92d8542330fa2158"
        },
        "date": 1796512451497,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 492.16,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.34,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 397.68,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.969"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.73,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.158"
          },
          {
            "name": "windows-x64 embed",
            "value": 597.74,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.17,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "116796824+hedigrrr1@users.noreply.github.com",
            "name": "hedigrrr1",
            "username": "hedigrrr1"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "01e8bd827f26dd96d27c474ca64c49b76befac71",
          "message": "kjarni classify: resolve multiple texts, - stdin, and file paths (#367)",
          "timestamp": "2026-12-06T16:53:29Z",
          "tree_id": "cac4bc66d6ad64a769c3601a46a1181a5563cb34",
          "url": "https://github.com/kjarni-ai/kjarni/commit/01e8bd827f26dd96d27c474ca64c49b76befac71"
        },
        "date": 1796577621867,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 499.41,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.19,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 366.79,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.992"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.11,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.101"
          },
          {
            "name": "windows-x64 embed",
            "value": 461.52,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.988"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.48,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.965"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e7e6385dfb6ffa4a7958a222a9e9272fed951346",
          "message": "CLIP image indexing on the GPU (#346)\n\nClipVisionModel can run its transformer blocks on the GPU\n(from_dir_on_gpu, from_weights_on_gpu) through the GPU encoder BERT\nuses; the patch projection before them and the pooling and projection\nafter them stay on the CPU. The GPU encoder's embed_norm, which was\nunimplemented, now applies the embedding norm (CLIP's pre_layrnorm).\n\nImageIndex::load_on_gpu keeps the text tower on the CPU. On the GPU,\nadd_directory decodes and preprocesses across every core and embeds 32\nimages per pass rather than one per thread. `kjarni image index --gpu`.\n\nclip_vision_parity.rs checks the GPU tower against HuggingFace and a\nbatch against single images; clip_image_search.rs checks a folder\nindexed on the GPU against the CPU, with an unreadable file in it.",
          "timestamp": "2026-12-06T16:55:39Z",
          "tree_id": "1022e40c0817de3bcbce9ded86fdb45b4d5a72e1",
          "url": "https://github.com/kjarni-ai/kjarni/commit/e7e6385dfb6ffa4a7958a222a9e9272fed951346"
        },
        "date": 1796579191918,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 436.86,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.32,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 369.16,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.097"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.85,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.907"
          },
          {
            "name": "windows-x64 embed",
            "value": 475.71,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.55,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "57fd190f4e9e81677bb5864688509fb0c5e71031",
          "message": "Every registry decoder against PyTorch and llama.cpp; GGUF vocabulary size (#368)\n\nregistry_decoder_parity.rs checks every chat and text-generation model in\nthe registry through the generation path (prefill, then one token at a time\nwith the KV cache): token ids, the logits after the prompt and 32 greedy\ntokens, for two plain texts and a chat conversation. Against transformers\n5.25.1 in float32 (tests/parity/decoders.py) on the CPU and the GPU, and\nagainst llama.cpp on the same GGUF file (tests/parity/llamacpp.py), with a\nnear-tie rule for greedy differences.\n\nIt found that a GGUF's vocabulary size was read from a metadata key\nllama.cpp's converter does not write, so Mistral 7B v0.3's GGUF failed on\nits first token; the size now comes from the token embedding table. Load\nerrors now carry their cause, such as running out of GPU memory, instead of\nonly the tensor being loaded. Phi-3.5's GGUF does not load yet (#365).",
          "timestamp": "2026-12-06T17:47:41Z",
          "tree_id": "19397f5c598bdc50cad1d4371a2eb5efd4659363",
          "url": "https://github.com/kjarni-ai/kjarni/commit/57fd190f4e9e81677bb5864688509fb0c5e71031"
        },
        "date": 1796580832173,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 680.04,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 385.69,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.86,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.117"
          },
          {
            "name": "windows-x64 embed",
            "value": 441.03,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 29.22,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.980"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aab16e2d44e2f2482380bcdd7559047a20983dcf",
          "message": "Whisper keeps a word spoken in the last second of a recording (#375)\n\nThe leftover after a window's last timestamp was decoded again only when\nat least a second of it was left, so speech that ran to the end of a\nrecording, such as one cut off mid-sentence, lost its last words. At the\nend of the recording a quarter of a second is now enough, silence still\nskipped. The speech references gain a clip cut mid-sentence, checked\nagainst transformers on the CPU and the GPU.\n\nCloses #343",
          "timestamp": "2026-12-06T19:08:29Z",
          "tree_id": "a5e2dc96c52ac1b42164f56b9a8a02d856a04611",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aab16e2d44e2f2482380bcdd7559047a20983dcf"
        },
        "date": 1796585714773,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 676.78,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.006"
          },
          {
            "name": "linux-x64 decode",
            "value": 61.81,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 embed",
            "value": 813.81,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.962"
          },
          {
            "name": "macos-arm64 decode",
            "value": 39.32,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.890"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.37,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.8,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.016"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dadeb22dc0e11960751e232469c61e3ef8aedac8",
          "message": "A Whisper prompt goes before the first window only (#378)\n\nThe prompt went before every 30-second window, as OpenAI's\ncarry_initial_prompt does, and on a window it didn't fit Whisper could\ndrop a sentence. It now conditions only the first window, as\ntransformers' long-form decoding does, so later windows decode as they\nwould without one. TranscriberBuilder::carry_prompt and\nkjarni transcribe --carry-prompt keep the old behaviour.\n\nCloses #377",
          "timestamp": "2026-12-06T21:32:09Z",
          "tree_id": "abfde94dfb264168b102ea061c46ebf516ec504e",
          "url": "https://github.com/kjarni-ai/kjarni/commit/dadeb22dc0e11960751e232469c61e3ef8aedac8"
        },
        "date": 1796596279672,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 506.87,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.31,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 357.39,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.8,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.048"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.87,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.53,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "919ba24264bd31f35baa37be1a392b9ae5a73f27",
          "message": "Release 0.8.9 (#386)",
          "timestamp": "2026-12-06T22:00:23Z",
          "tree_id": "2f76162721996700aba61c477385fdeea3952402",
          "url": "https://github.com/kjarni-ai/kjarni/commit/919ba24264bd31f35baa37be1a392b9ae5a73f27"
        },
        "date": 1796602249863,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 447.39,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.85,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 400,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.01,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.961"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.83,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.56,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "919ba24264bd31f35baa37be1a392b9ae5a73f27",
          "message": "Release 0.8.9 (#386)",
          "timestamp": "2026-12-06T22:00:23Z",
          "tree_id": "2f76162721996700aba61c477385fdeea3952402",
          "url": "https://github.com/kjarni-ai/kjarni/commit/919ba24264bd31f35baa37be1a392b9ae5a73f27"
        },
        "date": 1796629505744,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 536.33,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.54,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 391.72,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.962"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.986"
          },
          {
            "name": "windows-x64 embed",
            "value": 928.68,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.991"
          },
          {
            "name": "windows-x64 decode",
            "value": 48.88,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.992"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "30df86e6bbf71e9d1ee233518f613a17146001cc",
          "message": "A cached chat turn on the CPU prefills only what is new, quickly (#335) (#387)\n\nWith the prefix cache, a later turn prefills a few tokens after a long\ncached prefix. Attention for fewer than 128 new tokens took the path that\ncopies the whole KV cache and expands it to every query head, so its cost\nfollowed the cache length: 20 new tokens after 397 cached spent more time in\nattention than all 417 at once. Multi-token passes now take the streaming\nkernel whenever the context, cached plus new, is 128 tokens or more.\n\nOn the GPU, prefill already starts where the cache stands, so prefix reuse\nwas right there; prefill_at now says so, checks that the cache holds\nstart_pos tokens, and refuses the legacy loop, as the CPU does.\n\nTests: generated token ids with and without the cache, on the CPU and the\nGPU, on a short context and a long one; and attention for a short prefill\nafter a cached prefix against a single pass over the whole prompt.",
          "timestamp": "2026-12-07T10:21:03Z",
          "tree_id": "3c39bd08f35ff780c560c8528cb46afe5c1c98d3",
          "url": "https://github.com/kjarni-ai/kjarni/commit/30df86e6bbf71e9d1ee233518f613a17146001cc"
        },
        "date": 1796640353953,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 501.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.11,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "macos-arm64 embed",
            "value": 455.25,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.979"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.81,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.044"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.66,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.78,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "147996890+sivajisj2@users.noreply.github.com",
            "name": "Sivaji Gadidala",
            "username": "sivajisj2"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aee0a9f62e1ea46921cd11a98e8d934f20658ec9",
          "message": "Accept .oga and .weba audio (#391) (#394)\n\n* fix(audio): accept oga and weba extensions\n\n* style: format audio extension list",
          "timestamp": "2026-12-07T14:43:49Z",
          "tree_id": "2b948b7bbd09a6d4fbe66cdfb05923ed00b9a097",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aee0a9f62e1ea46921cd11a98e8d934f20658ec9"
        },
        "date": 1796655874201,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 681.85,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.42,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 371.99,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.36,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.049"
          },
          {
            "name": "windows-x64 embed",
            "value": 555.75,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.12,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.983"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bb98e6228859c62363d511fc9bd955dc7c007c64",
          "message": "BF16 prefill: blocked kernel from 2 to 4095 rows (#385) (#399)\n\n* BF16 linear layers read each weight once for a few rows (#385)\n\nInputs of 2 to 255 rows go through a multi-row AVX2/NEON kernel that\nloads each BF16 weight row once and applies it to up to four input\nrows, instead of one pass over the weights per row or the tiled GEMM.\nPrefill of a short prompt on Qwen2.5-0.5B goes from 646 to 191 ms and\non Llama 3.2 1B from 1.05 to 0.40 s, with the same output. F32 and\nquantized paths are unchanged.\n\nAdds a kernel microbench (bf16_rows_bench) and an end-to-end A/B\nharness (linear_ab).\n\n* BF16 prompts: blocked kernel from 2 to 4095 rows\n\nThe multi-row kernel now takes row strides and can add to its output, and\na driver runs it over tiles of 64 input rows by up to 96 weight rows, with\nk in blocks of 1024 above 2048, so the slices it reads stay in L2. It\nreplaces both the multi-row driver, which re-read all the input for every\n48 weight rows, and the tiled GEMM up to 4095 rows; the tiled GEMM stays\nfrom 4096, where it is up to 10% faster on half the shapes measured.\n\nKernel throughput is about 900 GFLOP/s at every size from 2 to 4096 rows\non an i7-13700, against 140 to 900 for the tiled GEMM. A 400-word prompt\nprefills 22 to 32% faster than on main on Qwen2.5 0.5B and 1.5B, Llama\n3.2 1B and Qwen3.5 0.8B, with the same output.\n\nAdds prefill_gemm_bench, which times the tiled, blocked and f32 paths at\nprompt sizes.",
          "timestamp": "2026-12-07T18:58:14Z",
          "tree_id": "dccfe5c220e5e5f07c4277bdcadaecf2b1ebe546",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bb98e6228859c62363d511fc9bd955dc7c007c64"
        },
        "date": 1796671350838,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 684.6,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.95,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.05,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.32,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "82c3b45fc140bff9242be47301a83c020e137ac7",
          "message": "MoE: faster prefill (#257), --cpu-moe and --cpu-embeddings placement (#406)\n\n* MoE prefill: every expert's rows over its tokens in one dispatch\n\n* MoE placement: --gpu alone refuses a mixture of experts; --cpu-moe and --cpu-embeddings\n\n--cpu-moe keeps the routed experts in RAM with the rest on the GPU, as\nllama.cpp's flag does. --cpu-embeddings keeps the embedding table in RAM;\nQwen 3.5 now follows offload_embeddings, and GPU-side token ids are read\nback for the lookup. Both are load options, config file keys and flags on\ngenerate, chat, agent, serve and daemon run/install. The VRAM preflight\ncounts what each placement leaves on the GPU.",
          "timestamp": "2026-12-07T20:59:32Z",
          "tree_id": "455442151cb8faee410e8e1248947459e08797a2",
          "url": "https://github.com/kjarni-ai/kjarni/commit/82c3b45fc140bff9242be47301a83c020e137ac7"
        },
        "date": 1796678689278,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 679.65,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 28.55,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 313.12,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.875"
          },
          {
            "name": "macos-arm64 decode",
            "value": 18.68,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.870"
          },
          {
            "name": "windows-x64 embed",
            "value": 553.82,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.988"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.95,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.015"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fc942baac258dba63f26591a48fc993103924b55",
          "message": "Load the embedding table once, shared by the pipeline and the decoders and encoders (#408)",
          "timestamp": "2026-12-08T07:44:04Z",
          "tree_id": "c76a88a7c7f678f674367e6d8fc56e216bb569ed",
          "url": "https://github.com/kjarni-ai/kjarni/commit/fc942baac258dba63f26591a48fc993103924b55"
        },
        "date": 1796716830839,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 501.83,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.05,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 982.45,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.913"
          },
          {
            "name": "macos-arm64 decode",
            "value": 50.86,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.971"
          },
          {
            "name": "windows-x64 embed",
            "value": 939.5,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 50.71,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.966"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d3737a954446bb72db81a7ddc65b9e828bc4980a",
          "message": "Run a mixture of experts' experts on the GPU, all of them or past the first N layers (#409)",
          "timestamp": "2026-12-08T07:51:40Z",
          "tree_id": "2ac063c19b0df41008e3180f6c78479c7935ff83",
          "url": "https://github.com/kjarni-ai/kjarni/commit/d3737a954446bb72db81a7ddc65b9e828bc4980a"
        },
        "date": 1796718112853,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 701.37,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.7,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 477.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.889"
          },
          {
            "name": "macos-arm64 decode",
            "value": 28.94,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.822"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.41,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.27,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.006"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a2fb0e3e5eb6842ce44a8748954150ad35d8ee03",
          "message": "Qwen 3.5 vision on the CPU: encoder, image patches, M-RoPE (#201, part 1) (#410)",
          "timestamp": "2026-12-08T08:22:28Z",
          "tree_id": "afefd2c5fef0fdafec3a3afac4f73d66b1aff020",
          "url": "https://github.com/kjarni-ai/kjarni/commit/a2fb0e3e5eb6842ce44a8748954150ad35d8ee03"
        },
        "date": 1796719796831,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 442.78,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.67,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 443.81,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.074"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.05,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.105"
          },
          {
            "name": "windows-x64 embed",
            "value": 561.62,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.41,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f5a60b4ce8cfda14575f9b3c87daea594665d43e",
          "message": "Quantized prefill: dequantize weight blocks into cache and use the blocked kernel (#411)\n\nBelow 2048 rows, a quantized matmul on x86 with AVX2 and FMA works in tasks\nof weight rows by up to 256 input rows. Each dequantizes its weights' k slice\ninto an f32 buffer and multiplies it with an f32 version of the BF16 blocked\nrow kernel. Other targets and larger inputs keep the tiled faer path.",
          "timestamp": "2026-12-08T08:32:45Z",
          "tree_id": "4106c24cc011fa0ba6d194f588b0fc1f50aa786a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/f5a60b4ce8cfda14575f9b3c87daea594665d43e"
        },
        "date": 1796720901149,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 442.08,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 45,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.011"
          },
          {
            "name": "macos-arm64 embed",
            "value": 437.5,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.083"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.31,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.058"
          },
          {
            "name": "windows-x64 embed",
            "value": 957.32,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.986"
          },
          {
            "name": "windows-x64 decode",
            "value": 52.22,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a2805aa9306265d44cf7fb59d89a04e7e05adb45",
          "message": "Load Phi-3.5 from GGUF: fused projections, quantized row ranges, LongRoPE factors (#365) (#412)\n\n* Load Phi-3.5 from GGUF: fused projections, quantized row ranges, LongRoPE factors\n\nThe GGUF loader maps qkv_proj to attn_qkv and gate_up_proj to ffn_up. A row\nrange of a quantized tensor is a run of whole blocks, so the CPU factory and\nthe GPU upload read it through ModelWeights instead of refusing. The GGUF\nconfig reads LongRoPE's short and long factors from their tensors, the trained\ncontext, the attention factor and the token ids, and has no attention bias.\nTiny F32 and Q8_0 GGUF fixtures follow llama.cpp's converter.\n\n* Phi GGUF fixtures in their own folder\n\nkjarni inspect on a folder holding a GGUF reads the GGUF, so with the\nfixtures beside config.json the CLI test that inspects phi/testdata for\nPhi3ForCausalLM read tiny.gguf instead. They move to testdata/gguf with a\ncopy of the tokenizer, which loading a GGUF reads from beside it.",
          "timestamp": "2026-12-08T08:53:42Z",
          "tree_id": "1927d32b2fe046e08d971e4bd00f3fde252c2f97",
          "url": "https://github.com/kjarni-ai/kjarni/commit/a2805aa9306265d44cf7fb59d89a04e7e05adb45"
        },
        "date": 1796728137370,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 703.56,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.993"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.18,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.19,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "111d454415dfd35c1fa05467fd59ae00e89bbd6b",
          "message": "Search recordings by what is said in them (#417)",
          "timestamp": "2026-12-08T10:07:34Z",
          "tree_id": "e505f264713f5bd2972c78b9ed2914da6a35e23f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/111d454415dfd35c1fa05467fd59ae00e89bbd6b"
        },
        "date": 1796730426520,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 497.06,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 34.92,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.979"
          },
          {
            "name": "macos-arm64 embed",
            "value": 447.54,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.119"
          },
          {
            "name": "macos-arm64 decode",
            "value": 23.33,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.042"
          },
          {
            "name": "windows-x64 embed",
            "value": 459.72,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.73,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2e4857c8781d83c15890b36ef0d23299fc2e29d0",
          "message": "Release 0.9.0 (#416)",
          "timestamp": "2026-12-08T12:23:30Z",
          "tree_id": "ee815796d0d947f645c881d36645ebb935672f1c",
          "url": "https://github.com/kjarni-ai/kjarni/commit/2e4857c8781d83c15890b36ef0d23299fc2e29d0"
        },
        "date": 1796734063284,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 558.26,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 31.67,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 426.51,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.883"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.14,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.098"
          },
          {
            "name": "windows-x64 embed",
            "value": 474.19,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.38,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2e4857c8781d83c15890b36ef0d23299fc2e29d0",
          "message": "Release 0.9.0 (#416)",
          "timestamp": "2026-12-08T12:23:30Z",
          "tree_id": "ee815796d0d947f645c881d36645ebb935672f1c",
          "url": "https://github.com/kjarni-ai/kjarni/commit/2e4857c8781d83c15890b36ef0d23299fc2e29d0"
        },
        "date": 1796749930666,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 443.41,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 43.86,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "macos-arm64 embed",
            "value": 482.57,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.943"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.22,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.211"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.85,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.47,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "127f6920f9f75f45ec5d86d3027c69bb45bdcb1b",
          "message": "Seed the sampler so sampled output repeats (#425)",
          "timestamp": "2026-12-10T20:08:50Z",
          "tree_id": "cbaec4ae9466a0c09387fa6f48e7315df0811b4d",
          "url": "https://github.com/kjarni-ai/kjarni/commit/127f6920f9f75f45ec5d86d3027c69bb45bdcb1b"
        },
        "date": 1796934784202,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 661.56,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.78,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 embed",
            "value": 472.43,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bdb6082681b7a0fdc843fc07c3e9c64b07722ada",
          "message": "Experts and embeddings on the CPU from the C API and bindings (#426)",
          "timestamp": "2026-12-11T08:13:34Z",
          "tree_id": "9a7b5dbc15f3ed5fc6641f4ef854b9ad7610d384",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bdb6082681b7a0fdc843fc07c3e9c64b07722ada"
        },
        "date": 1796979318553,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 697.98,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 62.39,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.990"
          },
          {
            "name": "macos-arm64 embed",
            "value": 401.7,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.771"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.54,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.178"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.71,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.08,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4187d831efb04e22868c6fd2b0a908233a1d460d",
          "message": "Load .kjq files wherever a model folder loads (#427)",
          "timestamp": "2026-12-11T09:04:34Z",
          "tree_id": "779e772206dd91274246e505e8131b7858c2d877",
          "url": "https://github.com/kjarni-ai/kjarni/commit/4187d831efb04e22868c6fd2b0a908233a1d460d"
        },
        "date": 1796981649130,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 748.03,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 67.21,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 359.76,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.044"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.39,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.850"
          },
          {
            "name": "windows-x64 embed",
            "value": 561.59,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.43,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.034"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1bf1d79780b1034a1e92f1a569b062f8276b29ef",
          "message": "Steer constrained JSON to finish within the token budget (#428)\n\n* Steer constrained JSON to finish within the token budget (#422)\n\nIn the last quarter of the budget (4 to 32 tokens), ConstrainedOutput::\nmask_closing keeps, of the tokens the grammar allows, those that go\nfurthest towards finishing: strings closed, nesting closed and members\nfinished, less nesting opened, then the longer token. A JSON state\nfollowed through accepted tokens tells a closing quote from a brace\ninside a string. Lark grammars are masked as before.\n\nTests build a small byte-level JSON tokenizer and a \"model\" that always\nwants another digit: unsteered, the output runs past an 80-token budget\nunclosed; steered, it parses at every budget from 64 to 199, and closing\nmode from the first token still satisfies every required member.\n\n* Drop an unused test-only accessor that failed clippy",
          "timestamp": "2026-12-11T09:51:07Z",
          "tree_id": "6e36cb0fb4f06d890c0a5d5380ac4847cb4934e5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1bf1d79780b1034a1e92f1a569b062f8276b29ef"
        },
        "date": 1796985300002,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 495.97,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.95,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 1094.69,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.043"
          },
          {
            "name": "macos-arm64 decode",
            "value": 56.63,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 1.074"
          },
          {
            "name": "windows-x64 embed",
            "value": 608.05,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 25.55,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.021"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "krisnaparahita@gmail.com",
            "name": "krisna",
            "username": "krisnaparahita"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6d0a57996f38667a6de19c178f5c55314779d536",
          "message": "perf: map the f32 word-embedding table instead of copying it (#150) (#314)\n\n* perf: keep f32 word-embedding table in the mmapped safetensors instead of copying (#150)\n\nCPU lookups copy rows on demand from the mapping; tied output heads\nmaterialize a dense copy once. GPU path unchanged.\n\n* test: pin that an f32 embedding table is mapped, not copied (#150)\n\n---------\n\nCo-authored-by: Ólafur Aron Jóhannsson <olafurjohannss@gmail.com>",
          "timestamp": "2026-12-11T10:36:10Z",
          "tree_id": "aac97ae12ae56f3d0b9379910efd88f62a400172",
          "url": "https://github.com/kjarni-ai/kjarni/commit/6d0a57996f38667a6de19c178f5c55314779d536"
        },
        "date": 1796987323188,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 670.26,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.982"
          },
          {
            "name": "linux-x64 decode",
            "value": 26.65,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.982"
          },
          {
            "name": "macos-arm64 embed",
            "value": 502.92,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.166"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.68,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.868"
          },
          {
            "name": "windows-x64 embed",
            "value": 464.62,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.34,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "17850421f1c692be21cbc78bb285c57b6644b364",
          "message": "Sync for indexes in the C API and every binding; changelog for #314 (#433)\n\nkjarni_indexer_sync embeds new and changed files, drops files that are\ngone and leaves unchanged ones alone, as the Rust Indexer::sync does,\nwith an optional progress callback and cancel token. Sync in C#, sync in\nPython, Sync in Go and sync in C++ return the added, updated, removed\nand unchanged counts. Indexer::sync_with_callback shares one body with\nsync. The header only gains the function and KjarniSyncStats.\n\nPython: create and add with a cancel token but no progress callback\npassed None where ctypes needs a function pointer and failed; they pass\na null callback now.\n\nAlso the changelog entry #314 went in without.\n\nCloses #432",
          "timestamp": "2026-12-11T11:21:54Z",
          "tree_id": "ae929a53308a5b03fce86d5d40e614692ee96af3",
          "url": "https://github.com/kjarni-ai/kjarni/commit/17850421f1c692be21cbc78bb285c57b6644b364"
        },
        "date": 1796989604408,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 442.39,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.71,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 503.36,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.058"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.77,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.172"
          },
          {
            "name": "windows-x64 embed",
            "value": 473.21,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.84,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "xu2409324124@gmail.com",
            "name": "东云",
            "username": "2409324124"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c30983f452c5d64353c6cfac564f1343ccad0ce",
          "message": "MCP: extract_entities tool (#430)\n\n* MCP: add extract_entities tool for named-entity recognition\n\nAdds extract_entities to kjarni mcp with distilbert-ner: text or path\ninput, entity list plus type summary, character offsets, and chunking so\nlong documents are not silently truncated past the model limit.\n\nCloses #187.\n\n* MCP extract_entities: batch inference and token-based chunking\n\nAddress review on #430: run NER chunks in batches of 32, split unbroken\nruns by tokenizer spans without truncated counts, mark the model test\nignored so it downloads distilbert-ner when included, and fix the chunk\ncoverage unit test. Overlapping token windows reduce entities split on\nchunk edges.\n\n---------\n\nCo-authored-by: JIANZHOU <2409324124@users.noreply.github.com>",
          "timestamp": "2026-12-12T07:43:21Z",
          "tree_id": "88c5262fb785a85585a2e0d173e881da65437c39",
          "url": "https://github.com/kjarni-ai/kjarni/commit/9c30983f452c5d64353c6cfac564f1343ccad0ce"
        },
        "date": 1797062913854,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 437.46,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.991"
          },
          {
            "name": "macos-arm64 embed",
            "value": 404.79,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.76,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.043"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.54,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.008"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.65,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f30d4c41e52adddc248d2476b7b6a14687a327c7",
          "message": "Word to IPA with byt5-g2p from every binding and the CLI (#434)\n\nPronouncer gives byt5-g2p the prompt CharsiuG2P was trained on,\n`<eng-us>: barbecued`, and nothing else, and decodes greedily with a\nlength bound of four times the word's bytes plus 32, so the output is\ntransformers' greedy output. Before, generate refused the model and\nSummarizer put its task text in the prompt, which gave\nˈbɑɹbɪkˌjudəˌɹaɪz for barbecued instead of ˈbɑɹbɪkˌjud.\n\npronounce takes a word and a CharsiuG2P language code, with or without\nangle brackets; pronounce_batch takes many words in one language and\nruns them one by one, since the seq2seq path has no batched\ngeneration. The registry model must be byt5-g2p, and a folder a T5\nmodel with the ByT5 tokenizer.\n\nThe C API gains kjarni_pronouncer_new, _pronounce and\n_pronounce_batch, the batch returning a KjarniStringArray. C#, Python,\nGo and C++ wrap them; Go looks the symbols up as optional, so an older\nlibrary still loads. kjarni pronounce --lang eng-us takes several\nwords or stdin and writes text, json or jsonl.\n\nThe tests pin 16 words in 9 languages to transformers 4.57.3 greedy\noutput on the same checkpoint.\n\nFixes #393",
          "timestamp": "2026-12-12T10:51:37Z",
          "tree_id": "bd28c7ae51e63584c6289633043b63e92997c2f5",
          "url": "https://github.com/kjarni-ai/kjarni/commit/f30d4c41e52adddc248d2476b7b6a14687a327c7"
        },
        "date": 1797073881247,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 686.15,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.007"
          },
          {
            "name": "linux-x64 decode",
            "value": 61.01,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.009"
          },
          {
            "name": "macos-arm64 embed",
            "value": 503.85,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 decode",
            "value": 35.88,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.111"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.56,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3731f222ef6444fdba7593bfc02d322977463cd4",
          "message": "Kokoro-82M on the CPU, matching PyTorch (#435)",
          "timestamp": "2026-12-12T12:23:55Z",
          "tree_id": "aaa1d33706862732677ef85642e97a8111009ab6",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3731f222ef6444fdba7593bfc02d322977463cd4"
        },
        "date": 1797079410842,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 503.26,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.004"
          },
          {
            "name": "macos-arm64 embed",
            "value": 420.9,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.891"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.3,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.023"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.89,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.33,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26672d1c384ce76cc48d96532161913dff055c4e",
          "message": "Release 0.9.1 (#437)\n\n* STFT: the phase of a bin with no imaginary part is exactly π or 0\n\nThe DC and Nyquist bins and the first frame are set to a zero imaginary part, and their phase was left to atan2, which on macOS returns f32 π one unit in the last place short. The phase is now set from the sign of the real part, so it is the same on every platform.\n\n* Release 0.9.1",
          "timestamp": "2026-12-12T13:41:36Z",
          "tree_id": "0195504bbb0f515ed97290f60087ac0dea1ea3ae",
          "url": "https://github.com/kjarni-ai/kjarni/commit/26672d1c384ce76cc48d96532161913dff055c4e"
        },
        "date": 1797084113930,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 442.73,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.94,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 505.63,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.949"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.07,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.819"
          },
          {
            "name": "windows-x64 embed",
            "value": 701.77,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 1.017"
          },
          {
            "name": "windows-x64 decode",
            "value": 22.2,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 1.009"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26672d1c384ce76cc48d96532161913dff055c4e",
          "message": "Release 0.9.1 (#437)\n\n* STFT: the phase of a bin with no imaginary part is exactly π or 0\n\nThe DC and Nyquist bins and the first frame are set to a zero imaginary part, and their phase was left to atan2, which on macOS returns f32 π one unit in the last place short. The phase is now set from the sign of the real part, so it is the same on every platform.\n\n* Release 0.9.1",
          "timestamp": "2026-12-12T13:41:36Z",
          "tree_id": "0195504bbb0f515ed97290f60087ac0dea1ea3ae",
          "url": "https://github.com/kjarni-ai/kjarni/commit/26672d1c384ce76cc48d96532161913dff055c4e"
        },
        "date": 1797087043935,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 744.13,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 67.77,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.018"
          },
          {
            "name": "macos-arm64 embed",
            "value": 388.41,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.95,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 embed",
            "value": 468.17,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.28,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "12a5f0ccdfca4edf6d70b7f735aa44f662ebfb28",
          "message": "Text to speech: Speaker API, bindings, kjarni speak and /v1/audio/speech (#454)\n\n* Speaker: text to speech from Rust, the CLI and the C API (work in progress)\n\nkjarni::speaker::Speaker speaks English text with Kokoro-82M: misaki's\nG2P with byt5-g2p, loaded on first use, for unknown words; long text in\npieces of a few sentences, joined with a 10 ms crossfade; a stream of\npieces; phonemes in any voice; a seed for repeatable audio. WAV and raw\nPCM writing in kjarni-transformers::audio.\n\nkjarni speak plays the speech as it is made (ALSA loaded at run time on\nLinux, cpal on macOS and Windows) or writes -o out.wav, with --voice,\n--speed, --phonemes, --show-phonemes, --list-voices and --no-fallback.\n\nThe C API, Python and Go wrappers are written; C# is written but not\ncompiled; C++ is not started. Part of #397.\n\n* Speaker: /v1/audio/speech, every binding, docs (#397)\n\nC++ wrapper (Speaker, Speech, SpeakerOptions) and tests; the C# and Go\ntests run and the Python tests run too, all against the tiny test\nKokoro folder and, where downloaded, kokoro-82m.\n\nkjarni serve answers /v1/audio/speech, OpenAI's shape, wav or pcm for\nnow (others are #445), reusing a pooled Speaker as the other endpoints\ndo; --speak sets its default model.\n\nREADME with the new pitch and kjarni speak examples, a speak section\nin AGENTS.md and the Python binding's README, and a changelog entry.\n\nFixes #397.",
          "timestamp": "2026-12-13T10:45:27Z",
          "tree_id": "ee457a7a8a15711450313c6c8ef1bd73791e5e0f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/12a5f0ccdfca4edf6d70b7f735aa44f662ebfb28"
        },
        "date": 1797160646442,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 692.11,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.994"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.37,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 407.51,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.38,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "windows-x64 embed",
            "value": 557.46,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.55,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.019"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3fb3edd2b6516344349b378aaa324df6886154dd",
          "message": "Text to speech: Kokoro in CI, its own download tested (#453) (#455)\n\ncrates/kjarni-models/tests/kokoro.rs now loads kjarni-ai/Kokoro-82M\nthrough KokoroModel::from_registry, the download kjarni speak and the\nother bindings actually use, instead of fetching hexgrad's .pth and\n.pt voices by hand; it matches PyTorch exactly as before, confirming\nthe safetensors conversion is the same weights. The .pth path stays\ncovered on its own, on one case.\n\nkokoro-82m is downloaded in CI's test job, so the G2P comparison in\ntts::g2p::tests that needs lexicon_en.json runs for real there\ninstead of printing skipping:.\n\nThe README and HF card items in #453 were already done in #454.\n\nFixes #453.",
          "timestamp": "2026-12-13T11:10:42Z",
          "tree_id": "f2ed34585ce657cf49da820b598d1ef7b2689de8",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3fb3edd2b6516344349b378aaa324df6886154dd"
        },
        "date": 1797162324480,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 501.55,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 embed",
            "value": 423.89,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.940"
          },
          {
            "name": "macos-arm64 decode",
            "value": 32.01,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.230"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.48,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.11,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5509bade1473c16c87a2e99d0eeab361ddd3b724",
          "message": "Kokoro in the browser: WasmSpeaker with text input and editable prosody (#456)\n\n* WIP: kokoro in WASM\n\n* Kokoro in WASM: compile on native and wasm32, X-ray prosody-editing example\n\n* kjarni-wasm: WasmSpeaker text input, editable prosody (predict/decode), G2P on wasm32\n\n* Kokoro in WASM: tidy cfg-gated imports, changelog",
          "timestamp": "2026-12-13T21:06:44Z",
          "tree_id": "4817900049cc7098ba80d04f88879ad5ae978975",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5509bade1473c16c87a2e99d0eeab361ddd3b724"
        },
        "date": 1797197329460,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 660.82,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 59.52,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.993"
          },
          {
            "name": "macos-arm64 embed",
            "value": 443.64,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.157"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.28,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.967"
          },
          {
            "name": "windows-x64 embed",
            "value": 558.17,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.005"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.61,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.978"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1645532191536c0d0c6b040ce5d18351516306e5",
          "message": "Kokoro in the browser: the decoder's products on Kjarni's SIMD128 kernel (#458)",
          "timestamp": "2026-12-14T18:49:46Z",
          "tree_id": "aa2b3994e4e393f648e4425b8c992f43e491da62",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1645532191536c0d0c6b040ce5d18351516306e5"
        },
        "date": 1797275691075,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 672.86,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.998"
          },
          {
            "name": "linux-x64 decode",
            "value": 60.06,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.984"
          },
          {
            "name": "macos-arm64 embed",
            "value": 447.94,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.978"
          },
          {
            "name": "macos-arm64 decode",
            "value": 25.76,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.948"
          },
          {
            "name": "windows-x64 embed",
            "value": 562.1,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.7,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.987"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3527c17e47ac5a5cf909206913043b5767cb3708",
          "message": "Marian: compute position tables a checkpoint leaves out; beam search early-stop length (#457)",
          "timestamp": "2026-12-14T18:55:24Z",
          "tree_id": "ac832103a4c7ff3b5a25a4f3395c4e4ac209a4f3",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3527c17e47ac5a5cf909206913043b5767cb3708"
        },
        "date": 1797277110215,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 443.03,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.99,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 embed",
            "value": 953.85,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 51.93,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.054"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5cfae1ed331c19f6a72bfd2bb69918a26efe21cf",
          "message": "Kokoro decoder on the GPU, 16x faster in the browser (#462)\n\n* Kokoro's decoder on the GPU, natively and in the browser\n\nThe decoder from the first residual block to the vocoder's last\nconvolution runs on the GPU in one submission: convolutions as patches\ntimes weights (in row blocks past 64 MB), transposed convolutions as a\nproduct and an overlap-add, AdaIN as a two-pass mean and variance per\nchannel. The harmonic source and the STFTs stay on the CPU.\n\nKokoroModel::gpu_decoder and decode_gpu natively; WasmSpeaker.useGpu and\ndecodeAsync in the wasm-gpu build, falling back to the CPU without an\nadapter. 2.4 s of speech: 0.26 s in Chromium on WebGPU against 4.1 s on\nthe wasm CPU path, audio the CPU decoder's to 1e-5.\n\nThe tiny Kokoro test checks it against PyTorch and the CPU decoder, also\nwith the patches split. run-gpu.mjs checks it in the browser and takes\nKJARNI_WEBGPU=native to run on the machine's GPU; it passed\n--enable-features twice, which turned Vulkan off.\n\n* Destroy GPU buffers the pool lets go of\n\nIn the browser a dropped wgpu buffer is freed only when JavaScript's\ngarbage collector runs, so a model whose shapes change between calls\n(Kokoro, with every edit) ran WebGPU out of memory after a few calls.\nThe pool now destroys buffers nothing else holds once the frame that\nreleased them has been submitted.\n\n* Embedding sharing test: compare memory-mapped tables too",
          "timestamp": "2026-12-14T22:45:32Z",
          "tree_id": "e5afc99a16a6b7a3ea2795810ac2d7798b2f461f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/5cfae1ed331c19f6a72bfd2bb69918a26efe21cf"
        },
        "date": 1797290009985,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 688.3,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 1.005"
          },
          {
            "name": "linux-x64 decode",
            "value": 62.17,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V45 96-Core Processor; vs previous commit: 0.986"
          },
          {
            "name": "macos-arm64 embed",
            "value": 422.31,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.103"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.45,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.083"
          },
          {
            "name": "windows-x64 embed",
            "value": 474.75,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.24,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.990"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "62a9dea0bb8bef0ec1362d58107777bd4ce91358",
          "message": "kjarni speak --gpu decodes on the GPU (#466)\n\nSpeaker built for the GPU puts Kokoro's decoder there and keeps the\nprosody predictor on the CPU. Without a GPU, building fails with\nGpuUnavailable, as the other models do. Fixes #464.",
          "timestamp": "2026-12-15T08:27:21Z",
          "tree_id": "434f80983bb028846b205eb52aeaa7153b737c9b",
          "url": "https://github.com/kjarni-ai/kjarni/commit/62a9dea0bb8bef0ec1362d58107777bd4ce91358"
        },
        "date": 1797325042284,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 456.11,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.011"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.36,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "macos-arm64 embed",
            "value": 440.98,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.961"
          },
          {
            "name": "macos-arm64 decode",
            "value": 34.65,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.584"
          },
          {
            "name": "windows-x64 embed",
            "value": 550.98,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.981"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.35,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.997"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "80e6e817c94f86b4fc2612131ad52673344cb20b",
          "message": "byt5-g2p: prompt without </s>, as its authors do (#467)\n\nCharsiuG2P's authors tokenize the prompt with add_special_tokens=False.\nKjarni ended it with </s>, and the model then often added or changed a\nsound at the end (tomato: ˈtɑməˌtɔ, now toʊˈmɑtoʊ). The Pronouncer and\nKokoro's fallback now leave it out; other T5 models keep it.",
          "timestamp": "2026-12-15T10:18:15Z",
          "tree_id": "579ce04b1cd146b653d5a569b77ba063d02d1cec",
          "url": "https://github.com/kjarni-ai/kjarni/commit/80e6e817c94f86b4fc2612131ad52673344cb20b"
        },
        "date": 1797331472797,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 693.06,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 1.015"
          },
          {
            "name": "linux-x64 decode",
            "value": 27.75,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 1.001"
          },
          {
            "name": "macos-arm64 embed",
            "value": 430.49,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.994"
          },
          {
            "name": "macos-arm64 decode",
            "value": 27.95,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.988"
          },
          {
            "name": "windows-x64 embed",
            "value": 475.05,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.64,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.977"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "713d7af846438d38f03001043f6caa4fedd734d8",
          "message": "Kokoro in the browser reads words its dictionaries lack (#468)\n\nWasmSpeaker.missingWords lists the words misaki's dictionaries do not\nhave, and WasmSpeaker.loadFallback loads byt5-g2p from bytes to read\nthem, so a page downloads it only when a sentence needs it. The new\nregistry model byt5-g2p-tiny (CharsiuG2P's 8-layer ByT5, 29 MB) suits a\npage and also works with kjarni pronounce.\n\nT5 builds for wasm on the CPU. T5Model::byt5_from_bytes,\nByt5Fallback::from_bytes, Seq2SeqLoader::load_from_weights and\nbyt5_tokenizer_from_json load with no files on disk.\nEnglishG2p::phonemize_with takes the fallback per call.\n\nFixes #465.",
          "timestamp": "2026-12-15T10:44:54Z",
          "tree_id": "6d11b3e7ddfe860704f24403923c8ff8d3d9af14",
          "url": "https://github.com/kjarni-ai/kjarni/commit/713d7af846438d38f03001043f6caa4fedd734d8"
        },
        "date": 1797332813224,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 444.7,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.87,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.006"
          },
          {
            "name": "macos-arm64 embed",
            "value": 582.63,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.032"
          },
          {
            "name": "macos-arm64 decode",
            "value": 42.65,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.060"
          },
          {
            "name": "windows-x64 embed",
            "value": 549.16,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.17,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 0.985"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aef078a64c10303558f3e87b912fbdee02d8dd5e",
          "message": "Who speaks when, without a transcript (#469)",
          "timestamp": "2026-12-15T11:48:25Z",
          "tree_id": "1c105db7bc04b0f4eed21e33d0cf07648920237b",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aef078a64c10303558f3e87b912fbdee02d8dd5e"
        },
        "date": 1797336763308,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 501.14,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.96,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.989"
          },
          {
            "name": "macos-arm64 embed",
            "value": 379.96,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.005"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.84,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.975"
          },
          {
            "name": "windows-x64 embed",
            "value": 643.51,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 20.61,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 173 Stepping 1, GenuineIntel; vs previous commit: 1.002"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "73c0cc7602b85790187ab30f501b04cb18ee804b",
          "message": "Say a word the way you want it said (#470)\n\nText to speech reads misaki's markup where a word is used:\n[Kokoro](/kˈOkəɹO/) for phonemes, [read](+2) for stress, [1984](#a#)\nfor number flags, matching misaki 0.9.4 in American and British English.\n\nA dictionary file, one word per line then /phonemes/ or another\nspelling, goes ahead of the built-in dictionaries and is found as their\nwords are, with 's and other endings: kjarni speak --lexicon,\nSpeakerBuilder::lexicon and pronounce, Speaker::pronounce and\nload_lexicon, kjarni_speaker_pronounce and kjarni_speaker_load_lexicon\nin C, and the same in Python, C#, Go and C++.\n\nPhonemes with a symbol Kokoro has no sound for are refused with a\nmessage naming it.\n\nFixes #450.",
          "timestamp": "2026-12-15T12:37:41Z",
          "tree_id": "c0d1961dcf9efdee3b13be69c78c0fe724c0e48f",
          "url": "https://github.com/kjarni-ai/kjarni/commit/73c0cc7602b85790187ab30f501b04cb18ee804b"
        },
        "date": 1797340130713,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 504.9,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.002"
          },
          {
            "name": "linux-x64 decode",
            "value": 36,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 415.71,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.908"
          },
          {
            "name": "macos-arm64 decode",
            "value": 28.76,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.268"
          },
          {
            "name": "windows-x64 embed",
            "value": 470.39,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.03,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.021"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b08415ba45a8464542737648098cc36cc5c2e56a",
          "message": "Release 0.9.2 (#471)\n\n* Release 0.9.2\n\nA shorter README, with every example run on this release, and kjarni serve's help names speaker diarization.\n\n* README: platforms, trusting the binaries, MCP and server in a line each\n\nThe detail is on kjarni.ai: the models page with every original model, platforms with glibc 2.17, and the FAQ on attested release binaries. The browser and C++ rows link their guides. CONTRIBUTING gets the crate layout and the Rust version.",
          "timestamp": "2026-12-15T13:11:52Z",
          "tree_id": "6bd057f82a7f92f21e2e758a57d499a80dbb6e4b",
          "url": "https://github.com/kjarni-ai/kjarni/commit/b08415ba45a8464542737648098cc36cc5c2e56a"
        },
        "date": 1797341936700,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 569.38,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.003"
          },
          {
            "name": "linux-x64 decode",
            "value": 32.95,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.000"
          },
          {
            "name": "macos-arm64 embed",
            "value": 833.25,
            "unit": "sentences/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.915"
          },
          {
            "name": "macos-arm64 decode",
            "value": 42.39,
            "unit": "tokens/s",
            "extra": "CPU: Apple M2 Pro (Virtual); vs previous commit: 0.828"
          },
          {
            "name": "windows-x64 embed",
            "value": 591.06,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.000"
          },
          {
            "name": "windows-x64 decode",
            "value": 24.18,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.000"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bf538964a3f67d5953491549c58f0b5c697e1de8",
          "message": "Green main: speak's -v and the browser test's 404s (#472)\n\nkjarni speak gave --voice the short flag -v, which the global --verbose already has. Clap only checks that in debug builds, for the command being run, so it surfaced when speak_checks_its_lexicon ran speak in CI. --voice is long-only now, and every_command_parses runs clap's check over every command.\n\nThe browser harness fetched the dictionary and byt5-g2p-tiny to find out whether it had them, and where it did not, as in CI, the 404s were console errors that failed \"page loads without errors\". The runner now checks for the files and asks the page for them only when they are all there.",
          "timestamp": "2026-12-15T14:01:55Z",
          "tree_id": "19e109024b0c65612e5c09e8fe11b51a74247744",
          "url": "https://github.com/kjarni-ai/kjarni/commit/bf538964a3f67d5953491549c58f0b5c697e1de8"
        },
        "date": 1797344635065,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 667.79,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 1.009"
          },
          {
            "name": "linux-x64 decode",
            "value": 26.24,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.961"
          },
          {
            "name": "windows-x64 embed",
            "value": 561.74,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.993"
          },
          {
            "name": "windows-x64 decode",
            "value": 39.01,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.016"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6e276fda401d0c62d6b566dc800379db881faf8",
          "message": "Kokoro in 114 MB: f16 and int8 blocks in .kjq (#473)\n\n* Kokoro in 114 MB: f16 and int8 blocks in .kjq\n\nKJQ8 gains two ways to store a tensor: f16 (storage 2) and BlockQ8_0 over the flattened tensor, any rank (storage 3), both widened to f32 when unpacked. Existing KJQ1 and KJQ8 files read as before, and an unknown storage is refused by name.\n\nquantize_model.py --format kokoro writes Kokoro-82M as one file: the audio decoder's weight tensors in int8 blocks, everything else in f16. int8 before the decoder moves the predicted durations; the decoder's small tensors stay f16 because Snake's alpha divides, and an alpha that rounds to zero makes every sample NaN. On the real model it sounds the same as f32: 1.23 dB spectral difference against 1.20 between two random seeds, every sentence the same length. It also writes one file per voice.\n\nKokoroModel::from_bytes takes a .kjq and its config from inside it, from_folder takes kokoro-82m.kjq when there is no model.safetensors, and add_voices (WasmSpeaker.addVoices) adds voices after loading. The tiny Kokoro's model.kjq is checked against PyTorch: same durations, audio 24 dB above the difference.\n\n* Release a WebGPU build of the wasm engine too\n\nkjarni-wasm-gpu.tar.gz beside kjarni-wasm.tar.gz, built with wasm-gpu, so a page like the speech demo can use a released engine with Kokoro's decoder on the GPU. It builds on every run of the WASM job, so a pull request checks it. npm keeps the CPU build.",
          "timestamp": "2026-12-15T15:03:36Z",
          "tree_id": "a8900bf9b35237368a311e3c3ed9a6b169b7caad",
          "url": "https://github.com/kjarni-ai/kjarni/commit/b6e276fda401d0c62d6b566dc800379db881faf8"
        },
        "date": 1797348553185,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 636.74,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.993"
          },
          {
            "name": "linux-x64 decode",
            "value": 27.23,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6973P-C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 366.47,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.013"
          },
          {
            "name": "macos-arm64 decode",
            "value": 20.82,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.892"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.57,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.992"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.46,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6e276fda401d0c62d6b566dc800379db881faf8",
          "message": "Kokoro in 114 MB: f16 and int8 blocks in .kjq (#473)\n\n* Kokoro in 114 MB: f16 and int8 blocks in .kjq\n\nKJQ8 gains two ways to store a tensor: f16 (storage 2) and BlockQ8_0 over the flattened tensor, any rank (storage 3), both widened to f32 when unpacked. Existing KJQ1 and KJQ8 files read as before, and an unknown storage is refused by name.\n\nquantize_model.py --format kokoro writes Kokoro-82M as one file: the audio decoder's weight tensors in int8 blocks, everything else in f16. int8 before the decoder moves the predicted durations; the decoder's small tensors stay f16 because Snake's alpha divides, and an alpha that rounds to zero makes every sample NaN. On the real model it sounds the same as f32: 1.23 dB spectral difference against 1.20 between two random seeds, every sentence the same length. It also writes one file per voice.\n\nKokoroModel::from_bytes takes a .kjq and its config from inside it, from_folder takes kokoro-82m.kjq when there is no model.safetensors, and add_voices (WasmSpeaker.addVoices) adds voices after loading. The tiny Kokoro's model.kjq is checked against PyTorch: same durations, audio 24 dB above the difference.\n\n* Release a WebGPU build of the wasm engine too\n\nkjarni-wasm-gpu.tar.gz beside kjarni-wasm.tar.gz, built with wasm-gpu, so a page like the speech demo can use a released engine with Kokoro's decoder on the GPU. It builds on every run of the WASM job, so a pull request checks it. npm keeps the CPU build.",
          "timestamp": "2026-12-15T15:03:36Z",
          "tree_id": "a8900bf9b35237368a311e3c3ed9a6b169b7caad",
          "url": "https://github.com/kjarni-ai/kjarni/commit/b6e276fda401d0c62d6b566dc800379db881faf8"
        },
        "date": 1797351607106,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 532.15,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.83,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 embed",
            "value": 621.14,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.47,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.007"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6e276fda401d0c62d6b566dc800379db881faf8",
          "message": "Kokoro in 114 MB: f16 and int8 blocks in .kjq (#473)\n\n* Kokoro in 114 MB: f16 and int8 blocks in .kjq\n\nKJQ8 gains two ways to store a tensor: f16 (storage 2) and BlockQ8_0 over the flattened tensor, any rank (storage 3), both widened to f32 when unpacked. Existing KJQ1 and KJQ8 files read as before, and an unknown storage is refused by name.\n\nquantize_model.py --format kokoro writes Kokoro-82M as one file: the audio decoder's weight tensors in int8 blocks, everything else in f16. int8 before the decoder moves the predicted durations; the decoder's small tensors stay f16 because Snake's alpha divides, and an alpha that rounds to zero makes every sample NaN. On the real model it sounds the same as f32: 1.23 dB spectral difference against 1.20 between two random seeds, every sentence the same length. It also writes one file per voice.\n\nKokoroModel::from_bytes takes a .kjq and its config from inside it, from_folder takes kokoro-82m.kjq when there is no model.safetensors, and add_voices (WasmSpeaker.addVoices) adds voices after loading. The tiny Kokoro's model.kjq is checked against PyTorch: same durations, audio 24 dB above the difference.\n\n* Release a WebGPU build of the wasm engine too\n\nkjarni-wasm-gpu.tar.gz beside kjarni-wasm.tar.gz, built with wasm-gpu, so a page like the speech demo can use a released engine with Kokoro's decoder on the GPU. It builds on every run of the WASM job, so a pull request checks it. npm keeps the CPU build.",
          "timestamp": "2026-12-15T15:03:36Z",
          "tree_id": "a8900bf9b35237368a311e3c3ed9a6b169b7caad",
          "url": "https://github.com/kjarni-ai/kjarni/commit/b6e276fda401d0c62d6b566dc800379db881faf8"
        },
        "date": 1797353086550,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 532.15,
            "unit": "sentences/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 30.83,
            "unit": "tokens/s",
            "extra": "CPU: INTEL(R) XEON(R) PLATINUM 8573C; vs previous commit: 0.999"
          },
          {
            "name": "macos-arm64 embed",
            "value": 505.06,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.136"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.34,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.007"
          },
          {
            "name": "windows-x64 embed",
            "value": 621.14,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.47,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 207 Stepping 2, GenuineIntel; vs previous commit: 1.007"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3660bff6deb05047c2efdafe8121ca57a0bdfa6d",
          "message": "Seq2seq defaults from generation_config.json; Marian tokenizers split as MarianTokenizer (#475)",
          "timestamp": "2026-12-15T19:28:50Z",
          "tree_id": "d2624d5d44a1cc0b67c70982b06d1b9554600390",
          "url": "https://github.com/kjarni-ai/kjarni/commit/3660bff6deb05047c2efdafe8121ca57a0bdfa6d"
        },
        "date": 1797364126553,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 501.59,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.999"
          },
          {
            "name": "linux-x64 decode",
            "value": 35.71,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.987"
          },
          {
            "name": "macos-arm64 embed",
            "value": 398.22,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.007"
          },
          {
            "name": "macos-arm64 decode",
            "value": 22.92,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.051"
          },
          {
            "name": "windows-x64 embed",
            "value": 557.69,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.89,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f2540c7bbaac84f0a6290039271d9175583b608e",
          "message": "Live transcription with Whisper and Qwen3-ASR (#175) (#476)\n\n* Live transcription with Whisper and Qwen3-ASR (#175)\n\nTranscriber::live, kjarni listen and /v1/audio/live take any speech\nmodel. Whisper and Qwen3-ASR hear the speech since the last pause again\nas more arrives; a word is final once two passes agree on it, and every\nword is at a pause, where Whisper also decodes again from where it\nstopped. Long speech is cut at a final word, short of the next one.\nAn energy VAD skips silence and breaths.\n\nLiveWord gains is_final in Rust and every binding. In C the flag sits\nin the padding after start, so KjarniLiveWord keeps its layout;\ncheck_api_compat accepts a field that only fills padding. listen shows\ntentative words greyed on a terminal; serve sends them as a tentative\nmessage and final words as before.\n\n* Copy the regenerated kjarni.h to dist/include",
          "timestamp": "2026-12-16T13:18:04Z",
          "tree_id": "c1df9b5dbb236763111dfde24feeb4cc5134c761",
          "url": "https://github.com/kjarni-ai/kjarni/commit/f2540c7bbaac84f0a6290039271d9175583b608e"
        },
        "date": 1797428671212,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 503.84,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.996"
          },
          {
            "name": "linux-x64 decode",
            "value": 36.18,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 7763 64-Core Processor; vs previous commit: 0.995"
          },
          {
            "name": "macos-arm64 embed",
            "value": 415.98,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.865"
          },
          {
            "name": "macos-arm64 decode",
            "value": 26.97,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.014"
          },
          {
            "name": "windows-x64 embed",
            "value": 464.53,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.994"
          },
          {
            "name": "windows-x64 decode",
            "value": 26.78,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.001"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "91908696b42bf5c9878bd1bec0b78506fb2e945d",
          "message": "Faster Whisper on the GPU (#477) (#478)\n\nOne-token linear layers with f32 weights go to the wide kernel, which reads\neach weight row with the whole workgroup, instead of one thread per output.\nAttention matmuls with 64 or more rows and columns use a 64x64 register-tiled\nkernel. whisper-small, one 30 s window: encoder 421 -> 255 ms, decode about\n40 -> 13 ms per token. Adds a GPU profiling example for Whisper.",
          "timestamp": "2026-12-16T13:22:42Z",
          "tree_id": "db402a2544718c2c74dfad205dbeb088b830f836",
          "url": "https://github.com/kjarni-ai/kjarni/commit/91908696b42bf5c9878bd1bec0b78506fb2e945d"
        },
        "date": 1797430146150,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 441.16,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.992"
          },
          {
            "name": "linux-x64 decode",
            "value": 45.1,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 1.012"
          },
          {
            "name": "macos-arm64 embed",
            "value": 330.74,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.964"
          },
          {
            "name": "macos-arm64 decode",
            "value": 19.66,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.991"
          },
          {
            "name": "windows-x64 embed",
            "value": 524.96,
            "unit": "sentences/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.004"
          },
          {
            "name": "windows-x64 decode",
            "value": 23.85,
            "unit": "tokens/s",
            "extra": "CPU: Intel64 Family 6 Model 106 Stepping 6, GenuineIntel; vs previous commit: 1.009"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aa34aacff0dee32b1a568348b47e4491ff832dd2",
          "message": "Qwen3-ASR word times from Qwen3-ForcedAligner (#291) (#479)",
          "timestamp": "2026-12-16T17:15:48Z",
          "tree_id": "689a77f13d7fd4ee6b410b1d1002901c63c2361a",
          "url": "https://github.com/kjarni-ai/kjarni/commit/aa34aacff0dee32b1a568348b47e4491ff832dd2"
        },
        "date": 1797442660881,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 689.02,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.004"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.06,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.990"
          },
          {
            "name": "windows-x64 embed",
            "value": 565.82,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.027"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.11,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.980"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b139f53f7b62ef5ad98dc93c1569ceb161162a12",
          "message": "Speakers in live transcription (#322) (#480)",
          "timestamp": "2026-12-16T17:16:38Z",
          "tree_id": "088fda81c500d06a67995494f9fa644c22122338",
          "url": "https://github.com/kjarni-ai/kjarni/commit/b139f53f7b62ef5ad98dc93c1569ceb161162a12"
        },
        "date": 1797443894011,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 677.57,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.000"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.49,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.011"
          },
          {
            "name": "macos-arm64 embed",
            "value": 588.4,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.970"
          },
          {
            "name": "macos-arm64 decode",
            "value": 48.01,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.112"
          },
          {
            "name": "windows-x64 embed",
            "value": 563.62,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.003"
          },
          {
            "name": "windows-x64 decode",
            "value": 37.99,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.999"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c7a863c1ce69322ed7f8fa4a5c5d666b501cd2d",
          "message": "Audio capture in the library and every binding (#364) (#481)",
          "timestamp": "2026-12-16T22:04:45Z",
          "tree_id": "1e1fd52fa301a7d9b38a38234c65a9edc019a5ad",
          "url": "https://github.com/kjarni-ai/kjarni/commit/9c7a863c1ce69322ed7f8fa4a5c5d666b501cd2d"
        },
        "date": 1797459771734,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 403.05,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.82,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz; vs previous commit: 0.996"
          },
          {
            "name": "macos-arm64 embed",
            "value": 515.79,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.980"
          },
          {
            "name": "macos-arm64 decode",
            "value": 38.36,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.047"
          },
          {
            "name": "windows-x64 embed",
            "value": 967.19,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 0.978"
          },
          {
            "name": "windows-x64 decode",
            "value": 51.57,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 26 Model 2 Stepping 1, AuthenticAMD; vs previous commit: 1.019"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1d3e6ed139fd9ed2bd142da21c625d184d367266",
          "message": "Release 0.9.3 (#482)\n\nVersion 0.9.3 everywhere, and the README's capability table names live\nspeakers and system audio.",
          "timestamp": "2026-12-17T07:51:59Z",
          "tree_id": "f540722eeaea51c0d39138cb29618e4acaea5bd6",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1d3e6ed139fd9ed2bd142da21c625d184d367266"
        },
        "date": 1797496099784,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 686.85,
            "unit": "sentences/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 1.001"
          },
          {
            "name": "linux-x64 decode",
            "value": 29.99,
            "unit": "tokens/s",
            "extra": "CPU: Intel(R) Xeon(R) 6975P-C; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 407.38,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.965"
          },
          {
            "name": "macos-arm64 decode",
            "value": 24.41,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.996"
          },
          {
            "name": "windows-x64 embed",
            "value": 560.35,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 38.44,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 17 Stepping 1, AuthenticAMD; vs previous commit: 1.019"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "olafurjohannss@gmail.com",
            "name": "Ólafur Aron Jóhannsson",
            "username": "olafurjohannsson"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1d3e6ed139fd9ed2bd142da21c625d184d367266",
          "message": "Release 0.9.3 (#482)\n\nVersion 0.9.3 everywhere, and the README's capability table names live\nspeakers and system audio.",
          "timestamp": "2026-12-17T07:51:59Z",
          "tree_id": "f540722eeaea51c0d39138cb29618e4acaea5bd6",
          "url": "https://github.com/kjarni-ai/kjarni/commit/1d3e6ed139fd9ed2bd142da21c625d184d367266"
        },
        "date": 1797496365923,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "linux-x64 embed",
            "value": 441.19,
            "unit": "sentences/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "linux-x64 decode",
            "value": 44.67,
            "unit": "tokens/s",
            "extra": "CPU: AMD EPYC 9V74 80-Core Processor; vs previous commit: 0.997"
          },
          {
            "name": "macos-arm64 embed",
            "value": 399.77,
            "unit": "sentences/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 0.948"
          },
          {
            "name": "macos-arm64 decode",
            "value": 21.65,
            "unit": "tokens/s",
            "extra": "CPU: Apple M1 (Virtual); vs previous commit: 1.001"
          },
          {
            "name": "windows-x64 embed",
            "value": 471.42,
            "unit": "sentences/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 0.998"
          },
          {
            "name": "windows-x64 decode",
            "value": 27.19,
            "unit": "tokens/s",
            "extra": "CPU: AMD64 Family 25 Model 1 Stepping 1, AuthenticAMD; vs previous commit: 1.011"
          }
        ]
      }
    ]
  }
}