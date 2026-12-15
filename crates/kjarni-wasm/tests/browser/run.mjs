// Loads the built WASM bundle in a real browser and checks it works.
//
// Everything else that tests kjarni-wasm runs the Rust natively. That covers the
// engine and misses the artifact: a broken import, a bundle built from stale
// sources, a binding that throws only under wasm-bindgen's glue. All of those
// ship green today, which is how the live site served a bundle without
// classification or chat for days.
//
//   KJARNI_KJQ_DIR=/tmp/kjq node run.mjs
//
// Needs `crates/kjarni-wasm/pkg` to exist (wasm-pack build --target web) and a
// directory of .kjq fixtures.

import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { join, extname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const here = fileURLToPath(new URL(".", import.meta.url));
const pkgDir = process.env.KJARNI_PKG_DIR ?? join(here, "../../pkg");
const modelDir = process.env.KJARNI_KJQ_DIR;
const kokoroDir = join(here, "../../../kjarni-models/src/models/kokoro/testdata");
// Kokoro's English dictionaries and byt5-g2p-tiny, where `kjarni model
// download kokoro` and `kjarni model download byt5-g2p-tiny` put them. The
// fallback check is skipped without them.
const cache = join(process.env.HOME ?? "", ".cache/kjarni");
const lexiconDir = process.env.KJARNI_KOKORO_DIR ?? join(cache, "kjarni-ai_Kokoro-82M");
const g2pDir = process.env.KJARNI_G2P_DIR ?? join(cache, "kjarni-ai_g2p_multilingual_byT5_tiny_8_layers_100");
// The page only asks for these when they are all here: a 404 is a console
// error, and the page must load without any.
const haveFallback = existsSync(join(lexiconDir, "lexicon_en.json")) &&
  ["model.safetensors", "config.json", "tokenizer_config.json"].every((f) => existsSync(join(g2pDir, f)));

if (!modelDir) {
  console.error("KJARNI_KJQ_DIR must point at a directory of .kjq fixtures.");
  console.error("Build one with scripts/quantize_model.py; see tests/browser/README.md.");
  process.exit(2);
}

// instantiateStreaming refuses anything that is not application/wasm, and the
// module graph will not load without the right JS type either.
const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".kjq": "application/octet-stream",
  ".json": "application/json",
};

const server = createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");
  let file;
  if (url.pathname.startsWith("/pkg/")) file = join(pkgDir, basename(url.pathname));
  else if (url.pathname.startsWith("/models/")) file = join(modelDir, basename(url.pathname));
  else if (url.pathname.startsWith("/kokoro/")) file = join(kokoroDir, basename(url.pathname));
  else if (url.pathname === "/lexicon/lexicon_en.json") file = join(lexiconDir, "lexicon_en.json");
  else if (url.pathname.startsWith("/g2p/")) file = join(g2pDir, basename(url.pathname));
  else file = join(here, "harness.html");

  try {
    const body = await readFile(file);
    res.writeHead(200, { "content-type": MIME[extname(file)] ?? "application/octet-stream" });
    res.end(body);
  } catch (e) {
    res.writeHead(404).end(String(e));
  }
});

await new Promise((r) => server.listen(0, "127.0.0.1", r));
const port = server.address().port;

let failures = 0;
const check = (ok, what, detail = "") => {
  if (ok) {
    console.log(`  ok    ${what}`);
  } else {
    failures++;
    console.log(`  FAIL  ${what}${detail ? `  (${detail})` : ""}`);
  }
};

const browser = await chromium.launch();
const page = await browser.newPage();

// A page error would otherwise surface as an unexplained timeout.
const pageErrors = [];
page.on("pageerror", (e) => pageErrors.push(e.message));
page.on("console", (m) => m.type() === "error" && pageErrors.push(m.text()));

try {
  await page.goto(`http://127.0.0.1:${port}/harness.html${haveFallback ? "?fallback" : ""}`);
  const result = await page.evaluate(() => window.__run());

  check(pageErrors.length === 0, "page loads without errors", pageErrors.join("; "));
  check(result.missing.length === 0, "every expected class is exported", `missing: ${result.missing}`);
  check(result.kokoro.length > 0, "the tiny Kokoro has a case to speak");
  for (const k of result.kokoro) {
    // The bound the native test uses for the same comparison, end to end.
    check(k.off < 1e-4 * k.peak, `tiny Kokoro speaks "${k.phonemes}" as PyTorch does`,
      `off by ${k.off}, peak ${k.peak}`);
  }
  if (result.fallback) {
    const f = result.fallback;
    check(
      f.missing.join(",") === "Kjarni,Zyxtronics",
      "missingWords lists the words the dictionary lacks",
      `got ${f.missing}`,
    );
    check(f.none.length === 0, "missingWords is empty when the dictionary has every word", `got ${f.none}`);
    // What the native test pins for the same text and files.
    check(
      f.with === "ˌI ˈæskt kjˈɑɹni əbˈWt zˌɪkstɹˈɑnɪks.",
      "byt5-g2p-tiny reads them as it does natively",
      `got ${f.with}`,
    );
  } else {
    console.log("  skip  byt5-g2p-tiny fallback (no lexicon_en.json or byt5-g2p-tiny in the cache)");
  }
  check(result.dim === 384, "MiniLM returns 384 dimensions", `got ${result.dim}`);
  check(result.related > 0.7, "doctor ~ physician", `cosine ${result.related.toFixed(4)}`);
  check(result.unrelated < 0.4, "doctor !~ banana", `cosine ${result.unrelated.toFixed(4)}`);
  check(
    result.related > result.unrelated + 0.2,
    "the related pair ranks well above the unrelated one",
    `${result.related.toFixed(4)} vs ${result.unrelated.toFixed(4)}`,
  );
} catch (e) {
  failures++;
  console.log(`  FAIL  harness threw: ${e.message}`);
  if (pageErrors.length) console.log(`        page errors: ${pageErrors.join("; ")}`);
} finally {
  await browser.close();
  server.close();
}

console.log(`\n${failures === 0 ? "all checks passed" : `${failures} failed`}`);
process.exit(failures === 0 ? 0 : 1);
