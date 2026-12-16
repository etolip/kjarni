// Tests for the C++ wrapper.
//
// `kjarni.hpp` is 576 lines of lifetime and pointer handling over a C ABI, and none
// of it was covered: the example demonstrates the API but asserts nothing, and CI
// never compiled C++ at all. A regenerated header could have broken every consumer
// silently.
//
// No test framework, on purpose. This directory is something people copy from, and a
// dependency on Catch2 or GoogleTest would be a worse first impression than a
// hundred lines of harness.
//
// Run under sanitizers to make the ownership assertions mean something:
//
//   cmake -B build -DCMAKE_BUILD_TYPE=Debug -DKJARNI_SANITIZE=ON
//   cmake --build build && ctest --test-dir build --output-on-failure

#include "kjarni.hpp"

#include <algorithm>
#include <cctype>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <chrono>
#include <filesystem>
#include <fstream>
#include <limits>
#include <optional>
#include <span>
#include <stdexcept>
#include <stop_token>
#include <string>
#include <type_traits>
#include <vector>

namespace {

int failures = 0;
int checks = 0;

void ok(bool condition, const char* what) {
    ++checks;
    if (condition) return;
    ++failures;
    std::fprintf(stderr, "  FAIL  %s\n", what);
}

void ok_near(float actual, float expected, float tol, const char* what) {
    ++checks;
    if (std::fabs(actual - expected) <= tol) return;
    ++failures;
    std::fprintf(stderr, "  FAIL  %s (got %.4f, expected %.4f ± %.4f)\n", what, actual,
                 expected, tol);
}

void section(const char* name) { std::fprintf(stderr, "%s\n", name); }

// ─── Compile-time contracts ──────────────────────────────────────
//
// The Qt wrapper stores these in std::optional and moves them out of the factory
// functions, so these are load-bearing rather than incidental. Copying any of them
// would double-free the underlying handle.

static_assert(std::is_move_constructible_v<kjarni::Embedder>);
static_assert(std::is_move_constructible_v<kjarni::Classifier>);
static_assert(std::is_move_constructible_v<kjarni::Reranker>);
static_assert(std::is_move_constructible_v<kjarni::Chat>);
static_assert(std::is_move_constructible_v<kjarni::Conversation>);
static_assert(std::is_move_constructible_v<kjarni::Embedding>);
static_assert(std::is_move_constructible_v<kjarni::Indexer>);
static_assert(std::is_move_constructible_v<kjarni::Searcher>);
static_assert(std::is_move_constructible_v<kjarni::Transcriber>);
static_assert(std::is_move_constructible_v<kjarni::LiveTranscription>);
static_assert(std::is_move_constructible_v<kjarni::Summarizer>);
static_assert(std::is_move_constructible_v<kjarni::Translator>);
static_assert(std::is_move_constructible_v<kjarni::Pronouncer>);
static_assert(std::is_move_constructible_v<kjarni::Diarizer>);
static_assert(std::is_move_constructible_v<kjarni::Speaker>);
static_assert(std::is_move_constructible_v<kjarni::Speech>);
static_assert(std::is_move_constructible_v<kjarni::ImageIndex>);

static_assert(!std::is_copy_constructible_v<kjarni::Embedder>);
static_assert(!std::is_copy_constructible_v<kjarni::Classifier>);
static_assert(!std::is_copy_constructible_v<kjarni::Reranker>);
static_assert(!std::is_copy_constructible_v<kjarni::Chat>);
static_assert(!std::is_copy_constructible_v<kjarni::Conversation>);
static_assert(!std::is_copy_constructible_v<kjarni::Embedding>);
static_assert(!std::is_copy_constructible_v<kjarni::Indexer>);
static_assert(!std::is_copy_constructible_v<kjarni::Searcher>);
static_assert(!std::is_copy_constructible_v<kjarni::Transcriber>);
static_assert(!std::is_copy_constructible_v<kjarni::LiveTranscription>);
static_assert(!std::is_copy_constructible_v<kjarni::Summarizer>);
static_assert(!std::is_copy_constructible_v<kjarni::Translator>);
static_assert(!std::is_copy_constructible_v<kjarni::Pronouncer>);
static_assert(!std::is_copy_constructible_v<kjarni::Diarizer>);
static_assert(!std::is_copy_constructible_v<kjarni::Speaker>);
static_assert(!std::is_copy_constructible_v<kjarni::Speech>);
static_assert(!std::is_copy_constructible_v<kjarni::ImageIndex>);

// A Result must not silently decay to bool in a condition where the value was meant.
static_assert(std::is_same_v<kjarni::Result<int>, std::expected<int, kjarni::Error>>);

// ─── Errors ──────────────────────────────────────────────────────

void test_errors() {
    section("errors");

    // A model that cannot exist: the failure must be a value, not a crash or an
    // empty success.
    auto bad = kjarni::Embedder::create({.model = "definitely-not-a-model-xyz"});
    ok(!bad.has_value(), "unknown model fails");
    ok(!bad.error().message().empty(), "error carries a message");
    ok(bad.error().code() != KJARNI_ERROR_CODE_OK, "error carries a non-ok code");

    // The C API keeps one global "last error" slot. The message must have been
    // captured when the failure happened, not read lazily afterwards, or a later
    // unrelated failure would overwrite it.
    const std::string first = bad.error().message();
    auto second_bad = kjarni::Classifier::create({.model = "also-not-real-abc"});
    ok(!second_bad.has_value(), "second failure also fails");
    ok(bad.error().message() == first, "earlier error message survives a later failure");
}

// ─── Embedder ────────────────────────────────────────────────────

void test_embedder() {
    section("embedder");

    auto embedder = kjarni::Embedder::create({.model = "minilm-l6-v2"});
    ok(embedder.has_value(), "embedder loads");
    if (!embedder) return;

    ok(embedder->dimensions() == 384, "MiniLM-L6-v2 reports 384 dimensions");

    auto vec = embedder->encode("Hello world");
    ok(vec.has_value(), "encode succeeds");
    if (!vec) return;

    ok(vec->size() == 384, "embedding has the model's dimension");

    // Golden values from Kjarni.Tests.EmbedderTests.Encode_FirstFiveValues. The
    // wrapper must forward the model's output untouched; if these drift, the C++
    // layer is transforming something it should not.
    ok_near(vec->values()[0], -0.03448f, 1e-3f, "first value matches the reference");
    ok_near(vec->values()[1], 0.03102f, 1e-3f, "second value matches the reference");
    ok_near(vec->values()[4], -0.03936f, 1e-3f, "fifth value matches the reference");

    // normalize defaults to true.
    float norm = 0.f;
    for (float v : vec->values()) norm += v * v;
    ok_near(std::sqrt(norm), 1.0f, 1e-3f, "embeddings are unit length by default");

    // The span borrows; to_vector copies. Both must see the same data.
    auto copied = vec->to_vector();
    ok(copied.size() == vec->size(), "to_vector preserves size");
    ok(copied[0] == vec->values()[0], "to_vector preserves contents");

    // Range-for over the embedding.
    std::size_t counted = 0;
    for (float v : *vec) { (void)v; ++counted; }
    ok(counted == 384, "embedding is iterable");
}

void test_embedder_batch() {
    section("embedder: batch");

    auto embedder = kjarni::Embedder::create({.model = "minilm-l6-v2"});
    if (!embedder) { ok(false, "embedder loads"); return; }

    const std::vector<std::string> texts{"cat", "dog", "quantum physics"};
    auto batch = embedder->encode(texts);
    ok(batch.has_value(), "batch encode succeeds");
    if (!batch) return;

    ok(batch->size() == 3, "one vector per input");
    ok((*batch)[0].size() == 384, "batch vectors have the model dimension");

    // Order is the contract: result[i] corresponds to texts[i]. Callers index into
    // their own arrays by position, so a reordering here would be silent corruption.
    for (std::size_t i = 0; i < texts.size(); ++i) {
        auto alone = embedder->encode(texts[i]);
        if (!alone) { ok(false, "single encode succeeds"); continue; }
        ok_near(kjarni::cosine((*batch)[i], alone->values()), 1.0f, 1e-3f,
                "batch position matches encoding that text alone");
    }

    // Empty input must not crash or misreport.
    auto empty = embedder->encode(std::vector<std::string>{});
    ok(empty.has_value(), "empty batch succeeds");
    if (empty) ok(empty->empty(), "empty batch returns nothing");
}

void test_similarity() {
    section("similarity");

    auto embedder = kjarni::Embedder::create({.model = "minilm-l6-v2"});
    if (!embedder) { ok(false, "embedder loads"); return; }

    auto query = embedder->encode("How do I get my money back?");
    auto related = embedder->encode("What is your refund policy?");
    auto unrelated = embedder->encode("The weather in Reykjavik is unpredictable.");
    if (!query || !related || !unrelated) { ok(false, "encodes succeed"); return; }

    const float hit = kjarni::cosine(*query, *related);
    const float miss = kjarni::cosine(*query, *unrelated);

    ok(hit > miss + 0.2f, "the refund sentence ranks well above the weather one");
    ok(kjarni::cosine(*query, *query) > 0.999f, "a vector is identical to itself");

    // Guards the argument order: kjarni_cosine_similarity takes one length, not one
    // per vector, and getting that wrong silently reads past the end.
    ok(std::fabs(kjarni::cosine(*query, *related) - kjarni::cosine(*related, *query)) < 1e-5f,
       "cosine is symmetric");
}

// ─── Classifier ──────────────────────────────────────────────────

void test_classifier() {
    section("classifier");

    auto classifier = kjarni::Classifier::create({.model = "distilbert-sentiment"});
    ok(classifier.has_value(), "classifier loads");
    if (!classifier) return;

    ok(classifier->num_labels() == 2, "sentiment model has two labels");

    auto labels = classifier->classify("This is absolutely wonderful.");
    ok(labels.has_value(), "classify succeeds");
    if (!labels) return;

    ok(labels->size() == 2, "every label is returned");
    ok(labels->front().name == "POSITIVE", "positive text classifies as POSITIVE");
    ok(labels->front().score > 0.9f, "with high confidence");

    // Sorted highest first, so front() is the prediction.
    ok(labels->front().score >= labels->back().score, "labels come back sorted");

    float total = 0.f;
    for (const auto& l : *labels) total += l.score;
    ok_near(total, 1.0f, 0.01f, "softmax scores sum to one");

    // A batch must give each text what classifying it alone gives.
    const std::vector<std::string> texts{"This is absolutely wonderful.", "Worst purchase of my life.",
                                         "It is fine I guess.",
                                         "Quick delivery, but the colour is not what the photos showed and setup took ages."};
    auto batch = classifier->classify(std::span<const std::string>{texts});
    ok(batch.has_value() && batch->size() == texts.size(), "a batch returns one result per text");
    if (batch) {
        bool same = true;
        for (std::size_t i = 0; i < texts.size() && i < batch->size(); ++i) {
            auto single = classifier->classify(texts[i]);
            same = same && single && single->size() == (*batch)[i].size() &&
                   single->front().name == (*batch)[i].front().name &&
                   std::fabs(single->front().score - (*batch)[i].front().score) < 1e-5f;
        }
        ok(same, "each batch result matches classifying that text alone");
    }
    auto none = classifier->classify(std::span<const std::string>{});
    ok(none.has_value() && none->empty(), "an empty batch returns nothing");

    auto top = classifier->top("Worst purchase of my life.");
    ok(top.has_value() && top->has_value(), "top returns a label");
    if (top && *top) ok((*top)->name == "NEGATIVE", "negative text classifies as NEGATIVE");
}

// ─── Reranker ────────────────────────────────────────────────────

void test_reranker() {
    section("reranker");

    auto reranker = kjarni::Reranker::create();
    ok(reranker.has_value(), "reranker loads");
    if (!reranker) return;

    const std::vector<std::string> docs{
        "Our office is open until 5pm on weekdays.",
        "To end your plan, go to Settings and choose Close account.",
        "Cancellation of orders is handled by the warehouse team.",
        "You can update your billing address at any time.",
    };

    auto ranked = reranker->rerank("how do I cancel my subscription", docs);
    ok(ranked.has_value(), "rerank succeeds");
    if (!ranked) return;

    ok(ranked->size() == docs.size(), "every document is scored");

    // The paraphrase, which shares no words with the query, must beat the decoy that
    // repeats both "cancel" and "subscription".
    ok(ranked->front().index == 1, "the paraphrase ranks first, not the keyword decoy");

    for (std::size_t i = 1; i < ranked->size(); ++i) {
        ok((*ranked)[i - 1].score >= (*ranked)[i].score, "results are sorted descending");
    }

    // index must point into the caller's array, which is how metadata is recovered.
    for (const auto& r : *ranked) {
        ok(r.index < docs.size(), "index is within the input range");
    }

    auto top2 = reranker->rerank("how do I cancel my subscription", docs, 2);
    ok(top2.has_value() && top2->size() == 2, "top-k limits the result count");
    if (top2 && !top2->empty()) {
        ok(top2->front().index == ranked->front().index, "top-k agrees with the full ranking");
    }

    // Scores are raw logits: negative is normal, and only order is meaningful.
    auto strong = reranker->score("capital of Iceland",
                                  "Reykjavik is the capital and largest city of Iceland.");
    auto weak = reranker->score("capital of Iceland", "Bananas are a good source of potassium.");
    ok(strong.has_value() && weak.has_value(), "pair scoring succeeds");
    if (strong && weak) ok(*strong > *weak, "a relevant pair outscores an irrelevant one");

    auto empty = reranker->rerank("query", std::vector<std::string>{});
    ok(empty.has_value(), "reranking nothing succeeds");
    if (empty) ok(empty->empty(), "reranking nothing returns nothing");
}

// ─── Ownership ───────────────────────────────────────────────────

void test_ownership() {
    section("ownership");

    // Repeated create/destroy: under ASan with leak detection this catches a handle
    // that is never freed, and a double free would abort here.
    for (int i = 0; i < 3; ++i) {
        auto e = kjarni::Embedder::create({.model = "minilm-l6-v2"});
        if (!e) { ok(false, "embedder loads in loop"); return; }
        auto v = e->encode("scope test");
        if (!v) { ok(false, "encode in loop"); return; }
    }
    ok(true, "repeated construction and destruction is clean");

    // Moving must transfer ownership exactly once: the moved-from object must not
    // free the handle the moved-to object now owns.
    auto original = kjarni::Embedder::create({.model = "minilm-l6-v2"});
    if (!original) { ok(false, "embedder loads"); return; }

    kjarni::Embedder moved = std::move(*original);
    auto after_move = moved.encode("still works after a move");
    ok(after_move.has_value(), "a moved-to embedder still works");

    // Same for the owned array type.
    auto vec = moved.encode("owned array");
    if (!vec) { ok(false, "encode succeeds"); return; }
    const float first = vec->values()[0];
    kjarni::Embedding relocated = std::move(*vec);
    ok(relocated.values()[0] == first, "a moved-to embedding keeps its data");

    // Storing in an optional, which is what the Qt wrapper does.
    std::optional<kjarni::Embedder> held;
    auto fresh = kjarni::Embedder::create({.model = "minilm-l6-v2"});
    if (fresh) held.emplace(std::move(*fresh));
    ok(held.has_value(), "an embedder can live in std::optional");
    if (held) ok(held->encode("in an optional").has_value(), "and still works there");
    held.reset();
    ok(!held.has_value(), "resetting the optional destroys it cleanly");
}

// ─── Fixtures ────────────────────────────────────────────────────

namespace fs = std::filesystem;

/// The repo root, found from this file so the tests run from any directory.
fs::path repo_root() { return fs::path{__FILE__}.parent_path() / "../../../.."; }

/// A scratch directory, emptied first and removed when it goes out of scope.
struct TempDir {
    fs::path path;
    explicit TempDir(const char* name) : path(fs::temp_directory_path() / name) {
        fs::remove_all(path);
        fs::create_directories(path);
    }
    ~TempDir() {
        std::error_code ec;
        fs::remove_all(path, ec);
    }
};

void write_file(const fs::path& p, const char* text) { std::ofstream{p} << text; }

bool contains(std::string haystack, std::string_view needle) {
    for (auto& c : haystack) c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    return haystack.find(needle) != std::string::npos;
}

// ─── Indexer and searcher ────────────────────────────────────────

void test_index_and_search() {
    section("indexer + searcher");

    TempDir docs{"kjarni_cpp_docs"};
    write_file(docs.path / "cats.txt", "Cats are small carnivorous mammals that purr and chase mice.");
    write_file(docs.path / "rust.md", "Rust is a systems programming language focused on memory safety.");
    write_file(docs.path / "bread.txt", "Sourdough bread is leavened with a starter of wild yeast.");
    write_file(docs.path / "skip.log", "This file has an extension that is not indexed.");
    const std::string index = (docs.path / "index").string();

    auto indexer = kjarni::Indexer::create({.extensions = {"txt", "md"}});
    if (!indexer) { ok(false, "indexer loads"); return; }

    const std::vector<std::string> inputs{docs.path.string()};
    auto stats = indexer->create_index(index, inputs);
    ok(stats.has_value(), "an index is built");
    if (!stats) return;
    ok(stats->documents_indexed == 3, "only the listed extensions are indexed");
    ok(stats->dimension == 384, "minilm vectors have 384 dimensions");

    auto again = indexer->create_index(index, inputs);
    ok(!again.has_value(), "building over an existing index fails without force");
    ok(indexer->create_index(index, inputs, /*force=*/true).has_value(), "force replaces it");

    write_file(docs.path / "tea.txt", "Green tea is brewed from unoxidised leaves of the tea plant.");
    const std::vector<std::string> extra{(docs.path / "tea.txt").string()};
    auto added = indexer->add(index, extra);
    ok(added.has_value() && *added >= 1, "a file can be added to an existing index");

    auto searcher = kjarni::Searcher::create();
    if (!searcher) { ok(false, "searcher loads"); return; }
    ok(!searcher->has_reranker(), "no reranker unless one is asked for");

    auto hits = searcher->search(index, "feline pets");
    ok(hits.has_value() && !hits->empty(), "a search returns hits");
    if (hits && !hits->empty()) ok(contains(hits->front().text, "cats"), "the cat document ranks first");
    if (hits && !hits->empty()) ok(contains(hits->front().metadata_json, "cats.txt"), "hits carry their source");

    auto semantic = searcher->search(index, "a drink made from leaves",
                                     {.mode = kjarni::SearchMode::semantic, .top_k = 1});
    ok(semantic.has_value() && semantic->size() == 1, "top_k limits the results");
    if (semantic && !semantic->empty()) ok(contains(semantic->front().text, "tea"), "an added document is found");

    auto keyword = searcher->search(index, "sourdough", {.mode = kjarni::SearchMode::keyword});
    ok(keyword.has_value() && !keyword->empty(), "keyword search finds an exact word");
    if (keyword && !keyword->empty()) ok(contains(keyword->front().text, "sourdough"), "and ranks it first");

    auto filtered = searcher->search(index, "programming", {.source_pattern = "*.md"});
    ok(filtered.has_value(), "a source pattern is accepted");
    if (filtered) {
        bool all_md = !filtered->empty();
        for (const auto& h : *filtered) all_md = all_md && contains(h.metadata_json, "rust.md");
        ok(all_md, "a source pattern keeps only matching files");
    }

    kjarni::SearchOptions either;
    either.filter.sources = {"cats.txt", "tea.txt"};
    auto pets_or_tea = searcher->search(index, "programming", either);
    ok(pets_or_tea.has_value() && !pets_or_tea->empty(), "a filter with several sources is accepted");
    if (pets_or_tea) {
        bool none_md = true;
        for (const auto& h : *pets_or_tea) none_md = none_md && !contains(h.metadata_json, "rust.md");
        ok(none_md, "a filter keeps only the sources it lists");
    }
    kjarni::SearchOptions excluded;
    excluded.filter.must = {{"chunk_index", "99"}};
    auto nothing = searcher->search(index, "cats", excluded);
    ok(nothing.has_value() && nothing->empty(), "a must pair no chunk has leaves nothing");

    kjarni::MetadataFilter quoting;
    quoting.must = {{"say \"hi\"", "a\\b\n"}};
    quoting.sources = {"*.md"};
    ok(quoting.to_json() ==
           R"({"must":{"say \"hi\"":"a\\b\n"},"should":[],"must_not":{},"sources":["*.md"]})",
       "the filter's JSON escapes quotes, backslashes and newlines");

    auto missing = searcher->search((docs.path / "nope").string(), "x");
    ok(!missing.has_value(), "searching a missing index fails");

    const std::vector<std::string> bread{(docs.path / "bread.txt").string()};
    auto removed = kjarni::Indexer::remove(index, bread);
    ok(removed.has_value() && *removed == 1, "a file's chunks can be removed");
    auto gone = searcher->search(index, "sourdough", {.mode = kjarni::SearchMode::keyword});
    ok(gone.has_value() && gone->empty(), "a removed file is no longer found");
    auto kept = searcher->search(index, "purr", {.mode = kjarni::SearchMode::keyword});
    ok(kept.has_value() && !kept->empty(), "the other files stay");
    auto twice = kjarni::Indexer::remove(index, bread);
    ok(twice.has_value() && *twice == 0, "removing it again removes nothing");
    ok(!kjarni::Indexer::remove((docs.path / "nope").string(), bread).has_value(),
       "removing from a missing index fails");
}

// ─── Transcriber ─────────────────────────────────────────────────

void test_index_sync() {
    section("indexer: sync");

    TempDir docs{"kjarni_cpp_sync_docs"};
    TempDir home{"kjarni_cpp_sync_index"};
    write_file(docs.path / "cats.txt", "Cats are small carnivorous mammals that purr and chase mice.");
    write_file(docs.path / "rust.md", "Rust is a systems programming language focused on memory safety.");
    write_file(docs.path / "bread.txt", "Sourdough bread is leavened with a starter of wild yeast.");
    const std::string index = (home.path / "index").string();

    auto indexer = kjarni::Indexer::create({.extensions = {"txt", "md"}});
    if (!indexer) { ok(false, "indexer loads"); return; }
    const std::vector<std::string> inputs{docs.path.string()};

    auto first = indexer->sync(index, inputs);
    ok(first && *first == kjarni::SyncStats{.files_added = 3, .chunks_added = 3}, "sync creates the index");
    auto again = indexer->sync(index, inputs);
    ok(again && *again == kjarni::SyncStats{.files_unchanged = 3}, "with nothing changed nothing is embedded");

    const auto cats = docs.path / "cats.txt";
    write_file(cats, "Cats sleep most of the day.");
    std::filesystem::last_write_time(cats, std::filesystem::last_write_time(cats) + std::chrono::minutes(1));
    std::filesystem::remove(docs.path / "bread.txt");
    auto changed = indexer->sync(index, inputs);
    ok(changed && *changed == kjarni::SyncStats{.files_updated = 1, .files_removed = 1,
                                                .files_unchanged = 1, .chunks_added = 1},
       "a changed file is embedded again and a deleted one removed");

    auto searcher = kjarni::Searcher::create();
    if (!searcher) { ok(false, "searcher loads"); return; }
    auto gone = searcher->search(index, "sourdough", {.mode = kjarni::SearchMode::keyword});
    ok(gone && gone->empty(), "the deleted file is no longer found");
    auto cat = searcher->search(index, "cats", {.mode = kjarni::SearchMode::keyword});
    ok(cat && cat->size() == 1 && cat->front().text == "Cats sleep most of the day.",
       "only the changed file's new text is found");
}

/// The fixture, a 16-bit mono WAV, as floats in -1..1, and its rate.
static std::pair<std::vector<float>, std::uint32_t> read_wav(const std::filesystem::path& path) {
    std::ifstream in(path, std::ios::binary);
    std::vector<char> bytes((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
    auto u32 = [&](std::size_t at) {
        std::uint32_t v = 0;
        std::memcpy(&v, bytes.data() + at, 4);
        return v;
    };
    std::uint32_t rate = 0;
    for (std::size_t pos = 12; pos + 8 <= bytes.size();) {
        const std::string id(bytes.data() + pos, 4);
        const std::uint32_t size = u32(pos + 4);
        if (id == "fmt ") rate = u32(pos + 12);
        if (id == "data") {
            std::vector<float> samples(size / 2);
            for (std::size_t i = 0; i < samples.size(); ++i) {
                std::int16_t v = 0;
                std::memcpy(&v, bytes.data() + pos + 8 + 2 * i, 2);
                samples[i] = static_cast<float>(v) / 32768.f;
            }
            return {samples, rate};
        }
        pos += 8 + size;
    }
    return {{}, 0};
}

void test_transcriber() {
    section("transcriber");

    auto t = kjarni::Transcriber::create({.language = "en"});
    if (!t) { ok(false, "whisper loads"); return; }

    const auto wav = repo_root() / "crates/kjarni/tests/fixtures/speech.wav";
    auto r = t->transcribe_file(wav.string());
    ok(r.has_value(), "a wav file is transcribed");
    if (r) {
        ok(!r->text.empty(), "the transcript has text");
        ok(r->language == "en", "the given language is reported");
        ok(r->duration_secs > 0.f, "the duration is reported");
        ok(!r->segments.empty(), "segments are returned");
        bool ordered = true;
        for (const auto& s : r->segments) ordered = ordered && s.end >= s.start;
        ok(ordered, "every segment ends after it starts");
        auto srt = kjarni::to_srt(*r);
        ok(srt && !srt->empty(), "transcript formats to SRT");
        auto vtt = kjarni::to_vtt(*r);
        ok(vtt && vtt->starts_with("WEBVTT\n\n"), "transcript formats to VTT");
    }

    // A second of silence at 8 kHz exercises resampling and must not fail.
    const std::vector<float> silence(8000, 0.f);
    ok(t->transcribe(silence, 8000).has_value(), "PCM at another sample rate is accepted");
    ok(!t->transcribe(silence, 0).has_value(), "a zero sample rate is rejected");
    ok(!t->transcribe_file("/no/such/file.wav").has_value(), "a missing file is an error");

    // Live: words come tentative, then final, the clip pushed 20 ms at a time.
    {
        auto [samples, rate] = read_wav(wav);
        auto live = t->live(rate);
        ok(live.has_value(), "Whisper runs live");
        if (live) {
            std::string finals;
            int tentative_pushes = 0;
            const std::size_t block = rate / 50;
            auto take = [&](const std::vector<kjarni::LiveWord>& words) {
                bool tentative = false;
                for (const auto& w : words) {
                    if (w.is_final) finals += (finals.empty() ? "" : " ") + w.text;
                    else tentative = true;
                }
                tentative_pushes += tentative;
            };
            for (std::size_t i = 0; i < samples.size(); i += block) {
                auto got = live->push(
                    std::span<const float>(samples).subspan(i, std::min(block, samples.size() - i)));
                if (got) take(*got);
            }
            if (auto rest = live->finish()) take(*rest);
            ok(finals == "And so, my fellow Americans. ask not. what your country can do for you. ask what you can do for your country.", "Whisper's final live words are its transcript");
            ok(tentative_pushes > 0, "Whisper's words come tentative first");
        }
    }

    // Whisper's words say how sure it was of each.
    auto timed = kjarni::Transcriber::create({.language = "en", .word_timestamps = true});
    if (timed) {
        auto w = timed->transcribe_file(wav.string());
        bool sure = w && !w->segments.empty();
        if (w) {
            for (const auto& s : w->segments)
                for (const auto& word : s.words)
                    sure = sure && word.probability && *word.probability >= 0.f && *word.probability <= 1.f;
        }
        ok(sure, "each word has a probability");
    }

    auto prompted = kjarni::Transcriber::create({.language = "en", .prompt = "Ask not."});
    ok(prompted.has_value(), "a prompt is accepted");
    auto limited = kjarni::Transcriber::create({.max_speakers = 2});
    ok(!limited && limited.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "a speaker limit without speakers is refused");
}

void test_models() {
    section("model cache");
    ok(!kjarni::models::is_downloaded("no-such-model").has_value(), "an unknown model is an error");
    auto bytes = kjarni::models::download_bytes(kjarni::models::speaker_model);
    ok(bytes && *bytes == 397'000'000, "the registry gives a model's size");
    auto have = kjarni::models::is_downloaded("whisper-small");
    if (have && *have) {
        int reports = 0;
        auto r = kjarni::models::download("whisper-small", [&](const kjarni::models::DownloadProgress&) { ++reports; });
        ok(r.has_value() && reports == 0, "a downloaded model is not fetched again");
    }
}

/// Points the process at a temporary cache, so main runs it last.
void test_model_cache() {
    section("managing the model cache");
    namespace fs = std::filesystem;
    const auto root = fs::temp_directory_path() / "kjarni-cpp-model-cache";
    fs::remove_all(root);
    const auto cache = root / "cache";
    const auto source = root / "source";
    fs::create_directories(cache);
    fs::create_directories(source);
    const std::string name = "minilm-l6-v2";

    ok(kjarni::models::set_cache_dir(cache.string()).has_value(), "the cache folder can be set");
    auto dir = kjarni::models::cache_dir();
    ok(dir && *dir == cache.string(), "the cache folder in use is the one set");
    auto folder = kjarni::models::folder(name);
    ok(folder && folder->starts_with(cache.string()), "a model's folder is in the cache");

    fs::create_directories(*folder);
    std::ofstream(fs::path(*folder) / "model.safetensors.part", std::ios::binary) << std::string(10, '\0');
    auto partial = kjarni::models::is_partial(name);
    auto bytes = kjarni::models::bytes_on_disk(name);
    ok(partial && *partial && bytes && *bytes == 10, "a partial download is seen and counted");
    auto removed = kjarni::models::remove(name);
    ok(removed && *removed && !fs::exists(*folder), "a model's folder can be deleted");

    kjarni::models::set_auto_download(false);
    auto e = kjarni::Embedder::create({.model = name, .quiet = true});
    kjarni::models::set_auto_download(true);
    ok(!e && e.error().code() == KJARNI_ERROR_CODE_MODEL_NOT_DOWNLOADED,
       "with downloads off a missing model fails at once");

    std::ofstream(source / "config.json") << "{}";
    auto refused = kjarni::models::import_folder(name, source.string());
    ok(!refused && refused.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "a folder without weights is not imported");
    const std::string header = R"({"w":{"dtype":"F32","shape":[1],"data_offsets":[0,4]}})";
    {
        std::ofstream w(source / "model.safetensors", std::ios::binary);
        const std::uint64_t n = header.size();
        const float one = 1.0f;
        w.write(reinterpret_cast<const char*>(&n), sizeof n);
        w << header;
        w.write(reinterpret_cast<const char*>(&one), sizeof one);
    }
    std::ofstream(source / "tokenizer.json") << "{}";
    ok(kjarni::models::import_folder(name, source.string()).has_value(), "a whole folder is imported");
    auto have = kjarni::models::is_downloaded(name);
    ok(have && *have, "an imported model is downloaded");
    removed = kjarni::models::remove(name);
    ok(removed && *removed, "an imported model can be deleted");

    ok(kjarni::models::set_cache_dir("").has_value(), "the cache folder can be reset");
    dir = kjarni::models::cache_dir();
    ok(dir && *dir != cache.string(), "the default cache is back");
    fs::remove_all(root);
}

void test_transcription_progress() {
    section("transcription progress");

    auto t = kjarni::Transcriber::create({.language = "en"});
    if (!t) { ok(false, "whisper loads"); return; }
    const auto wav = (repo_root() / "crates/kjarni/tests/fixtures/speech.wav").string();

    std::vector<KjarniTranscriptionStage> seen;
    auto r = t->transcribe_file(wav, [&](const kjarni::TranscriptionProgress& p) { seen.push_back(p.stage); });
    ok(r.has_value(), "a file is transcribed with a progress handler");
    ok(std::ranges::find(seen, KJARNI_TRANSCRIPTION_STAGE_DECODING) != seen.end(), "decoding is reported");
    ok(!seen.empty() && seen.back() == KJARNI_TRANSCRIPTION_STAGE_STITCHING, "stitching comes last");

    std::stop_source source;
    auto stopped = t->transcribe_file(
        wav,
        [&](const kjarni::TranscriptionProgress& p) {
            if (p.stage == KJARNI_TRANSCRIPTION_STAGE_DECODING) source.request_stop();
        },
        source.get_token());
    ok(!stopped && stopped.error().code() == KJARNI_ERROR_CODE_CANCELLED, "a stop request cancels it");

    bool rethrown = false;
    try {
        (void)t->transcribe_file(wav, [](const kjarni::TranscriptionProgress&) {
            throw std::runtime_error("from the handler");
        });
    } catch (const std::runtime_error& e) {
        rethrown = std::string_view{e.what()} == "from the handler";
    }
    ok(rethrown, "the handler's exception is rethrown");

    auto again = t->transcribe_file(wav);
    ok(again && r && again->text == r->text, "it transcribes again afterwards");
}

// Kyutai's model is 2.4 GB, more than CI's model cache can hold beside the
// others, so this runs when KJARNI_TEST_KYUTAI is set.
void test_live_transcription() {
    if (!std::getenv("KJARNI_TEST_KYUTAI")) return;
    section("live transcription");

    auto t = kjarni::Transcriber::create({.model = "kyutai-stt-1b-en-fr"});
    if (!t) { ok(false, "kyutai loads"); return; }
    auto [samples, rate] = read_wav(repo_root() / "crates/kjarni/tests/fixtures/speech.wav");
    ok(!samples.empty(), "the fixture is read");

    auto live = t->live(rate);
    if (!live) { ok(false, "a live session starts"); return; }
    std::vector<kjarni::LiveWord> words;
    int pushes_with_words = 0;
    bool pushed = true;
    const std::size_t block = rate / 50;
    for (std::size_t i = 0; i < samples.size(); i += block) {
        const auto n = std::min(block, samples.size() - i);
        auto got = live->push(std::span<const float>(samples).subspan(i, n));
        pushed = pushed && got.has_value();
        if (got && !got->empty()) {
            ++pushes_with_words;
            words.insert(words.end(), got->begin(), got->end());
        }
    }
    ok(pushed, "every push succeeds");
    auto rest = live->finish();
    ok(rest.has_value(), "the session finishes");
    if (rest) words.insert(words.end(), rest->begin(), rest->end());

    std::string text;
    for (const auto& w : words) text += (text.empty() ? "" : " ") + w.text;
    ok(text == "And so, my fellow Americans, ask not what your country can do for you. "
               "Ask what you can do for your country.",
       "pushed audio gives the reference transcript");
    ok(pushes_with_words > 5, "words arrive while the audio does");
    ok(!live->push(std::vector<float>(10, 0.f)).has_value(), "a finished session refuses pushes");
    ok(!t->live(0).has_value(), "a zero sample rate is rejected");

    // One voice with speakers: every final word is speaker 0, and words wait
    // as not final until the speaker model has heard them.
    auto heard = kjarni::Transcriber::create({.model = "kyutai-stt-1b-en-fr", .speakers = true});
    if (!heard) { ok(false, "kyutai loads with speakers"); return; }
    auto labelled = heard->live(rate);
    if (!labelled) { ok(false, "a live session with speakers starts"); return; }
    std::vector<kjarni::LiveWord> finals;
    int waiting = 0;
    auto take = [&](const std::vector<kjarni::LiveWord>& got) {
        for (const auto& w : got) {
            if (w.is_final) finals.push_back(w);
            else ++waiting;
        }
    };
    for (std::size_t i = 0; i < samples.size(); i += block) {
        const auto n = std::min(block, samples.size() - i);
        if (auto got = labelled->push(std::span<const float>(samples).subspan(i, n))) take(*got);
    }
    if (auto got = labelled->finish()) take(*got);
    std::string said;
    bool all_first = !finals.empty();
    for (const auto& w : finals) {
        said += (said.empty() ? "" : " ") + w.text;
        all_first = all_first && w.speaker == 0;
    }
    ok(said == text, "with speakers the final words are the same transcript");
    ok(all_first, "every final word is the one speaker's");
    ok(waiting > 0, "words wait as not final for their speaker");
}

void test_subtitles() {
    section("subtitles");

    auto empty_srt = kjarni::to_srt(std::vector<kjarni::Segment>{});
    ok(empty_srt && empty_srt->empty(), "empty segments produce empty SRT");
    auto empty_vtt = kjarni::to_vtt(std::vector<kjarni::Segment>{});
    ok(empty_vtt && *empty_vtt == "WEBVTT\n\n",
       "empty segments produce WEBVTT header");

    const std::vector<kjarni::Segment> short_segs{
        {0.0f, 1.5f, "  Hello there. "},
        {1.5f, 2.0f, "  \n\t  "},
        {61.25f, 3725.004f, " General\n\tKenobi. "},
    };
    auto short_srt = kjarni::to_srt(short_segs);
    ok(short_srt && *short_srt ==
           "1\n00:00:00,000 --> 00:00:01,500\nHello there.\n\n"
           "2\n00:01:01,250 --> 01:02:05,004\nGeneral Kenobi.\n\n",
       "short SRT skips whitespace-only segments without cue numbering gaps");
    auto short_vtt = kjarni::to_vtt(short_segs);
    ok(short_vtt && *short_vtt ==
           "WEBVTT\n\n"
           "00:00:00.000 --> 00:00:01.500\nHello there.\n\n"
           "00:01:01.250 --> 01:02:05.004\nGeneral Kenobi.\n\n",
       "short VTT has header and dot separator");

    kjarni::Segment asked{0.0f, 1.5f, " Ask not."};
    asked.speaker = 1;
    auto voiced_srt = kjarni::to_srt(std::vector<kjarni::Segment>{asked});
    ok(voiced_srt && *voiced_srt == "1\n00:00:00,000 --> 00:00:01,500\nSpeaker 2: Ask not.\n\n",
       "an SRT cue names its segment's speaker, from 1");
    auto voiced_vtt = kjarni::to_vtt(std::vector<kjarni::Segment>{asked});
    ok(voiced_vtt && *voiced_vtt ==
           "WEBVTT\n\n00:00:00.000 --> 00:00:01.500\n<v Speaker 2>Ask not.\n\n",
       "a VTT cue puts its speaker in a voice tag");

    const std::vector<kjarni::Segment> wrap_seg{
        {0.0f, 4.0f, "This is a moderately long subtitle line that should wrap onto two lines."},
    };
    auto wrap_srt = kjarni::to_srt(wrap_seg);
    ok(wrap_srt && *wrap_srt ==
           "1\n00:00:00,000 --> 00:00:04,000\n"
           "This is a moderately long subtitle line\n"
           "that should wrap onto two lines.\n\n",
       "wraps segment over 42 chars onto two lines");

    const std::vector<kjarni::Segment> long_seg{
        {10.0f, 20.0f,
         "Alpha bravo charlie delta echo foxtrot golf "
         "hotel india juliet kilo lima mike november "
         "oscar papa quebec."},
    };
    auto long_srt = kjarni::to_srt(long_seg);
    ok(long_srt && *long_srt ==
           "1\n00:00:10,000 --> 00:00:17,404\n"
           "Alpha bravo charlie delta echo foxtrot\n"
           "golf hotel india juliet kilo lima mike\n\n"
           "2\n00:00:17,404 --> 00:00:20,000\n"
           "november oscar papa quebec.\n\n",
       "splits very long segment into proportional cues");

    const std::string long_word = "supercalifragilisticexpialidociousandmorewords";
    const std::vector<kjarni::Segment> long_word_seg{
        {0.0f, 6.0f, "Prefix " + long_word + " suffix"},
    };
    auto long_word_srt = kjarni::to_srt(long_word_seg);
    ok(long_word_srt && *long_word_srt ==
           "1\n00:00:00,000 --> 00:00:05,390\nPrefix\n" + long_word + "\n\n"
           "2\n00:00:05,390 --> 00:00:06,000\nsuffix\n\n",
       "single word over 42 chars stays intact on its own line");

    const std::string icelandic = "Þórður sagði halló við alla í Reykjavík í";
    const std::vector<kjarni::Segment> unicode_seg{{0.0f, 3.0f, icelandic + " dag."}};
    auto unicode_srt = kjarni::to_srt(unicode_seg);
    ok(unicode_srt && *unicode_srt ==
           "1\n00:00:00,000 --> 00:00:03,000\n" + icelandic + "\ndag.\n\n",
       "counts Unicode scalar characters rather than UTF-8 bytes");

    const float nan_f = std::numeric_limits<float>::quiet_NaN();
    const float inf_f = std::numeric_limits<float>::infinity();
    const std::vector<kjarni::Segment> edge_segs{
        {0.0f, 0.9996f, "Rounding up."},
        {nan_f, inf_f, "Non-finite."},
        {-2.5f, -1.0f, "Negative."},
        {5.0f, 3.0f, "Reversed."},
    };
    auto edge_srt = kjarni::to_srt(edge_segs);
    ok(edge_srt && *edge_srt ==
           "1\n00:00:00,000 --> 00:00:01,000\nRounding up.\n\n"
           "2\n00:00:00,000 --> 00:00:00,000\nNon-finite.\n\n"
           "3\n00:00:00,000 --> 00:00:00,000\nNegative.\n\n"
           "4\n00:00:05,000 --> 00:00:05,000\nReversed.\n\n",
       "handles rounding, non-finite, negative, and reversed bounds");

    const std::vector<kjarni::Segment> arrow_seg{{0.0f, 2.0f, "From A --> B and x-->y"}};
    auto arrow_vtt = kjarni::to_vtt(arrow_seg);
    ok(arrow_vtt && *arrow_vtt ==
           "WEBVTT\n\n00:00:00.000 --> 00:00:02.000\nFrom A -- > B and x-- >y\n\n",
       "VTT escapes timing arrow in cue text");

    const kjarni::Transcript fallback{"  Just full text. ", "en", 4.5f, {}};
    auto fb_srt = kjarni::to_srt(fallback);
    ok(fb_srt && *fb_srt == "1\n00:00:00,000 --> 00:00:04,500\nJust full text.\n\n",
       "Transcript to_srt falls back to text when segments empty");
    auto fb_vtt = kjarni::to_vtt(fallback);
    ok(fb_vtt && *fb_vtt == "WEBVTT\n\n00:00:00.000 --> 00:00:04.500\nJust full text.\n\n",
       "Transcript to_vtt falls back to text when segments empty");
    const kjarni::Transcript empty{"   ", "en", 1.0f, {}};
    auto empty_tr_srt = kjarni::to_srt(empty);
    ok(empty_tr_srt && empty_tr_srt->empty(), "empty Transcript to_srt is empty");
    auto empty_tr_vtt = kjarni::to_vtt(empty);
    ok(empty_tr_vtt && *empty_tr_vtt == "WEBVTT\n\n", "empty Transcript to_vtt is WEBVTT header");
    for (const float bad : {std::numeric_limits<float>::quiet_NaN(),
                            std::numeric_limits<float>::infinity(), -2.f}) {
        const kjarni::Transcript t{"Hi.", "en", bad, {}};
        auto srt = kjarni::to_srt(t);
        ok(srt && *srt == "1\n00:00:00,000 --> 00:00:00,000\nHi.\n\n",
           "a non-finite or negative duration makes the fallback cue end at 0");
    }
    const kjarni::Transcript timed{"ignored", "en", 9.f, {{0.f, 1.f, "One."}}};
    auto timed_srt = kjarni::to_srt(timed);
    ok(timed_srt && *timed_srt == "1\n00:00:00,000 --> 00:00:01,000\nOne.\n\n",
       "a Transcript with segments uses them, not its text");
}

// ─── Summarizer and translator ───────────────────────────────────

void test_summarizer() {
    section("summarizer");

    auto s = kjarni::Summarizer::create();
    if (!s) { ok(false, "summarizer loads"); return; }

    const std::string article =
        "The city council voted on Tuesday to approve a new public library in the "
        "downtown district. The library will include a children's wing, a maker space "
        "with 3D printers, and a cafe. Construction is expected to begin next spring and "
        "take about eighteen months. Council members said the project would be funded "
        "through a combination of municipal bonds and private donations. Several "
        "residents spoke in favour of the plan at the meeting, citing the lack of quiet "
        "study spaces in the area. A small group opposed it, arguing the money would be "
        "better spent on road repairs. The mayor said the library would become a "
        "cornerstone of the community and help revitalise the downtown area, which has "
        "seen several businesses close over the past few years.";
    auto out = s->summarize(article);
    ok(out.has_value() && !out->empty(), "an article is summarized");
    if (out) ok(out->size() < article.size(), "the summary is shorter than the article");

    ok(!kjarni::Summarizer::create({.model = "no-such-model"}).has_value(), "an unknown model fails");
}

void test_translator() {
    section("translator");

    auto t = kjarni::Translator::create({.from = "en", .to = "de"});
    if (!t) { ok(false, "translator loads"); return; }

    auto out = t->translate("The house is small.");
    ok(out.has_value() && contains(*out, "haus"), "default languages translate en to de");

    auto explicit_langs = t->translate("The house is small.", "English", "German");
    ok(explicit_langs.has_value() && contains(*explicit_langs, "haus"), "languages can be named per call");

    auto bare = kjarni::Translator::create();
    if (bare) {
        auto err = bare->translate("hello");
        ok(!err.has_value() && err.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
           "no languages anywhere is an invalid config");
    }
}

// ─── Pronouncer ──────────────────────────────────────────────────

// Expected IPA is transformers' greedy output on the same checkpoint.
void test_pronouncer() {
    section("pronouncer");

    auto p = kjarni::Pronouncer::create();
    if (!p) { ok(false, "pronouncer loads"); return; }

    auto ipa = p->pronounce("barbecued", "eng-us");
    ok(ipa.has_value() && *ipa == "ˈbɑɹbɪkˌjud", "a word is pronounced as in transformers");

    const std::vector<std::string> words{"þjóðvegur", "Reykjavík"};
    auto all = p->pronounce(words, "<ice>");
    ok(all.has_value() && all->size() == 2, "a batch gives one pronunciation per word");
    if (all && all->size() == 2) {
        ok((*all)[0] == "θjouðvɛːɣʏr" && (*all)[1] == "reiːcaviːk", "in order, as each word alone");
    }

    auto none = p->pronounce(std::vector<std::string>{}, "ice");
    ok(none.has_value() && none->empty(), "an empty batch is empty");

    auto err = p->pronounce("barbecued", "");
    ok(!err.has_value() && err.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "an empty language is an invalid config");

    ok(!kjarni::Pronouncer::create({.model = "flan-t5-base"}).has_value(), "a model that is not g2p fails");
}

// ─── Diarizer ────────────────────────────────────────────────────

// Expected turns are transformers 5.25.1's extract_speaker_dict on
// two_speakers.flac: Kennedy, a LibriVox reader, then Kennedy again.
void test_diarizer() {
    section("diarizer");

    auto d = kjarni::Diarizer::create();
    if (!d) { ok(false, "diarizer loads"); return; }

    const kjarni::SpeakerTurn want[] = {
        {0.32f, 2.35f, 0},   {3.28f, 4.77f, 0},   {5.36f, 10.64f, 0}, {11.75f, 13.40f, 1},
        {15.34f, 29.00f, 1}, {29.81f, 31.84f, 0}, {32.79f, 34.16f, 0}, {34.88f, 35.00f, 0},
    };
    const auto flac = (repo_root() / "crates/kjarni/tests/fixtures/two_speakers.flac").string();
    auto got = d->diarize_file(flac);
    ok(got.has_value() && got->speakers == 2 && got->turns.size() == std::size(want),
       "two speakers in eight turns");
    if (got && got->turns.size() == std::size(want)) {
        bool same = true;
        for (std::size_t i = 0; i < std::size(want); ++i) {
            const auto& t = got->turns[i];
            same = same && t.speaker == want[i].speaker && std::abs(t.start - want[i].start) < 0.015f &&
                   std::abs(t.end - want[i].end) < 0.015f;
        }
        ok(same, "each turn within a frame of transformers'");
        const auto rttm = got->to_rttm("two_speakers");
        ok(rttm.find("SPEAKER two_speakers 1 11.750 1.650 <NA> <NA> speaker_2 <NA> <NA>\n") !=
               std::string::npos,
           "RTTM names speakers from 1");
    }

    const std::vector<float> silence(16000, 0.0f);
    auto quiet = d->diarize(silence, 16000);
    ok(quiet.has_value() && quiet->turns.empty() && quiet->speakers == 0, "silence has no speakers");

    auto missing = d->diarize_file("/no/such/file.wav");
    ok(!missing.has_value() && missing.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "a missing file is an invalid config");

    auto one = kjarni::Diarizer::create({.max_speakers = 1});
    if (!one) { ok(false, "a limited diarizer loads"); return; }
    auto single = one->diarize_file(flac);
    ok(single.has_value() && single->speakers == 1, "a limit of one names one speaker");
}

// ─── Speaker ─────────────────────────────────────────────────────

// The tiny random Kokoro kjarni-models tests with: voices `tiny_a` and
// `tiny_b`, and no dictionaries, so it speaks phonemes only.
kjarni::Speaker::Options tiny_speaker_opts() {
    return {.model_path = (repo_root() / "crates/kjarni-models/src/models/kokoro/testdata").string(),
            .voice = "tiny_a",
            .fallback = false,
            .quiet = true};
}

void test_speaker() {
    section("speaker");

    auto s = kjarni::Speaker::create(tiny_speaker_opts());
    if (!s) { ok(false, "speaker loads"); return; }
    ok(s->sample_rate() == 24'000, "sample rate is 24 kHz");

    auto first = s->speak_phonemes("həlˈO wˈɜɹld.");
    ok(first.has_value() && first->size() > 0, "phonemes are spoken");
    if (first) ok(first->sample_rate() == 24'000, "speech is at the speaker's sample rate");

    auto again = s->speak_phonemes("həlˈO wˈɜɹld.");
    ok(again.has_value() && first.has_value() &&
           std::ranges::equal(first->samples(), again->samples()),
       "the same phonemes give the same audio");

    auto quick = s->speak_phonemes("həlˈO wˈɜɹld.", {.speed = 2.0f});
    ok(quick.has_value() && first.has_value() && quick->size() < first->size(),
       "a higher speed gives shorter audio");

    auto other_voice = s->speak_phonemes("həlˈO wˈɜɹld.", {.voice = "tiny_b"});
    ok(other_voice.has_value() && first.has_value() &&
           !std::ranges::equal(first->samples(), other_voice->samples()),
       "another voice gives different audio");

    if (first) {
        auto wav = first->to_wav();
        ok(wav.has_value() && wav->size() == 44 + 2 * first->size(), "WAV bytes have the expected size");
        if (wav) ok(std::string(wav->begin(), wav->begin() + 4) == "RIFF", "WAV bytes start with RIFF");

        TempDir dir{"kjarni_cpp_speech"};
        const auto file = (dir.path / "hello.wav").string();
        auto written = first->write_wav(file);
        ok(written.has_value(), "a WAV file is written");
        if (written && wav) {
            std::ifstream in{file, std::ios::binary};
            std::vector<std::uint8_t> bytes{std::istreambuf_iterator<char>(in), {}};
            ok(bytes == *wav, "the file matches the in-memory WAV bytes");
        }
    }

    auto voices = s->voices();
    ok(voices.has_value() && *voices == std::vector<std::string>{"tiny_a", "tiny_b"},
       "voices lists both tiny voices");

    auto unknown_voice = s->speak_phonemes("ɐ", {.voice = "af_nobody"});
    ok(!unknown_voice.has_value() && unknown_voice.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "an unknown voice is an invalid config");

    auto nan_speed = s->speak_phonemes("ɐ", {.speed = std::numeric_limits<float>::quiet_NaN()});
    ok(!nan_speed.has_value() && nan_speed.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "a speed that is not a number is an invalid config");

    auto empty = s->speak_phonemes("  ");
    ok(!empty.has_value() && empty.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "blank phonemes are an invalid config");

    // tiny_a speaks no language Kjarni reads text in.
    auto text = s->speak("Hello.");
    ok(!text.has_value() && text.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "text in an unsupported language is an invalid config");

    auto phonemes_err = s->phonemes("Hello.");
    ok(!phonemes_err.has_value() && phonemes_err.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "phonemes for an unsupported language is an invalid config");

    // tiny_a speaks no language Kjarni reads text in, so streaming text fails
    // before the callback is ever called.
    auto never_called = s->stream("Hello.", [](std::span<const float>, std::uint32_t) {
        ok(false, "the callback is not called for an unsupported language");
        return true;
    });
    ok(!never_called.has_value() && never_called.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "streaming an unsupported language is an invalid config");

    ok(s->pronounce("Kjarni", "/kjˈɑɹni/").has_value(), "a word is given phonemes");
    auto unsayable = s->pronounce("Kjarni", "/kjˈɑɹnʏ/");
    ok(!unsayable.has_value() && unsayable.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "phonemes Kokoro cannot say are an invalid config");
    {
        TempDir dir{"kjarni_cpp_lexicon"};
        const auto file = (dir.path / "names.txt").string();
        std::ofstream{file} << "# names\nKjarni /kjˈɑɹni/\nNguyen win\n";
        ok(s->load_lexicon(file).has_value(), "a lexicon file loads");
        auto missing = s->load_lexicon((dir.path / "missing.txt").string());
        ok(!missing.has_value() && missing.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
           "a missing lexicon file is an invalid config");
    }
}

void test_speaker_streaming() {
    auto have = kjarni::models::is_downloaded("kokoro-82m");
    if (!have || !*have) {
        ok(true, "skipping: kokoro-82m is not downloaded");
        return;
    }
    section("speaker streaming");

    auto s = kjarni::Speaker::create({.quiet = true});
    if (!s) { ok(false, "speaker loads"); return; }

    std::string text = "The quick brown fox jumps over the lazy dog. ";
    for (int i = 0; i < 19; i++) text += text.substr(0, 46);

    std::vector<float> streamed;
    auto stopped = s->stream(text, [&](std::span<const float> samples, std::uint32_t) {
        streamed.insert(streamed.end(), samples.begin(), samples.end());
        return false;
    });
    ok(stopped.has_value(), "returning false from the callback stops without an error");
    ok(!streamed.empty(), "the callback saw a piece before stopping");

    std::stop_source source;
    source.request_stop();
    auto cancelled = s->stream(
        text, [](std::span<const float>, std::uint32_t) { return true; }, {}, source.get_token());
    ok(!cancelled.has_value() && cancelled.error().code() == KJARNI_ERROR_CODE_CANCELLED,
       "a cancelled stop token cancels the stream");
}

// ─── Image search ────────────────────────────────────────────────

void test_image_index() {
    section("image index");

    auto idx = kjarni::ImageIndex::create();
    if (!idx) { ok(false, "CLIP loads"); return; }
    ok(idx->size() == 0, "a new index is empty");

    const auto photos = repo_root() / "tests/fixtures/clip/photos";
    auto report = idx->add_directory(photos.string());
    ok(report.has_value() && report->added >= 4, "a directory of photos is indexed");
    if (report) ok(report->skipped == 0, "every photo decodes");

    const std::pair<const char*, const char*> cases[] = {
        {"a sandy beach under a blue sky", "beach_holiday"},
        {"a dense green forest with trees", "deep_forest"},
        {"a red car", "red_car"},
        {"a snowy mountain peak", "snowy_mountain"},
    };
    for (const auto& [query, expected] : cases) {
        auto hits = idx->search(query, 2);
        ok(hits.has_value() && hits->size() == 2, "top_k limits image hits");
        if (hits && !hits->empty()) ok(contains(hits->front().path, expected), query);
    }

    TempDir dir{"kjarni_cpp_images"};
    const std::string saved = (dir.path / "photos.idx").string();
    ok(idx->save(saved).has_value(), "the index saves");

    auto restored = kjarni::ImageIndex::create();
    if (!restored) { ok(false, "a second index loads"); return; }
    auto count = restored->load(saved);
    ok(count.has_value() && *count == idx->size(), "a saved index restores every vector");
    auto hits = restored->search("a red car", 1);
    ok(hits && !hits->empty() && contains(hits->front().path, "red_car"), "a restored index searches the same");

    ok(!idx->add("/no/such/photo.jpg").has_value(), "a missing photo is an error");
}

// ─── Chat ────────────────────────────────────────────────────────

void test_quantized_chat() {
    section("chat (quantized)");

    auto chat = kjarni::Chat::create({.model = "qwen2.5-0.5b-instruct", .quantized = true});
    if (!chat) { ok(false, "quantized qwen loads"); return; }

    auto reply = chat->send("What is the capital of France? Answer in one word.", kjarni::Generation::greedy(16));
    ok(reply.has_value(), "a quantized model replies");
    if (reply) ok(contains(*reply, "paris"), "and the reply is right");

    // transformers' tokenizer gives 5 ids for this text.
    auto tokens = chat->count_tokens("The capital of Iceland is");
    ok(tokens.has_value() && *tokens == 5, "tokens are counted as the tokenizer counts them");
}

// ─── Version ─────────────────────────────────────────────────────

void test_conversation() {
    section("conversation");

    auto chat = kjarni::Chat::create({.model = "qwen2.5-0.5b-instruct", .quantized = true});
    if (!chat) { ok(false, "quantized qwen loads"); return; }
    auto convo = chat->conversation();
    if (!convo) { ok(false, "conversation starts"); return; }
    const auto gen = kjarni::Generation::greedy(24);

    auto first = convo->send("The password is swordfish. Reply with OK.", gen);
    ok(first.has_value(), "first turn replies");
    ok(convo->size() == 2, "a turn adds the message and the reply");

    auto recalled = convo->send("What is the password? Answer in one word.", gen);
    ok(recalled && contains(*recalled, "swordfish"), "a later turn sees an earlier one");

    auto stateless = chat->send("What is the password? Answer in one word.", gen);
    ok(stateless && !contains(*stateless, "swordfish"), "Chat::send does not see the conversation");

    convo->clear();
    ok(convo->size() == 0, "clear forgets the turns");

    std::string text;
    int tokens = 0;
    auto stopped = convo->stream("Count from one to fifty.", gen, [&](std::string_view token) {
        text += token;
        return ++tokens < 3;
    });
    ok(stopped.has_value(), "stopping a stream is not an error");
    ok(tokens == 3, "returning false stops generation");
    ok(convo->size() == 2, "a stopped reply joins the history");
}

static_assert(sizeof(KjarniChatConfig) == 64);
static_assert(offsetof(KjarniChatConfig, cpu_moe) == 52);
static_assert(offsetof(KjarniChatConfig, n_cpu_moe) == 56);
static_assert(offsetof(KjarniChatConfig, cpu_embeddings) == 60);

void test_chat_placement_defaults() {
    section("chat placement");
    auto c = kjarni_chat_config_default();
    ok(c.cpu_moe == 0 && c.n_cpu_moe == 0 && c.cpu_embeddings == 0,
       "the C default keeps everything on the device");
    kjarni::ChatOptions opts;
    ok(!opts.cpu_moe && opts.n_cpu_moe == 0 && !opts.cpu_embeddings,
       "the C++ default keeps everything on the device");
}

void test_generation_seed() {
    section("generation seed");
    ok(kjarni_generation_config_default().seed == -1, "the C default draws a fresh seed");
    kjarni::Generation g;
    ok(g.to_c().seed == -1, "no seed set keeps -1");
    g.seed = 1234;
    ok(g.to_c().seed == 1234, "a seed reaches the C config");
}

void test_version() {
    section("version");
    ok(!kjarni::version().empty(), "version is reported");
}

}  // namespace

// With a zero-shot model, the labels are the ones to choose from. Scores are
// transformers 4.57's zero-shot pipeline with cross-encoder/nli-MiniLM2-L6-H768.
void test_zero_shot_labels() {
    section("zero-shot labels");

    auto classifier = kjarni::Classifier::create(
        {.model = "minilm-zeroshot", .labels = {"sizing", "shipping", "price", "quality"}});
    ok(classifier.has_value(), "zero-shot classifier loads with four labels");
    if (!classifier) return;

    auto labels = classifier->classify("Arrived two weeks late and the box was crushed.");
    ok(labels.has_value() && labels->size() == 4, "every given label is scored");
    if (!labels || labels->size() != 4) return;
    ok(labels->front().name == "shipping", "a late parcel is about shipping");
    ok_near(labels->front().score, 0.496644f, 1e-4f, "shipping scores as in transformers");
    ok((*labels)[3].name == "sizing", "sizing comes last");
}

void test_capture() {
    section("audio capture");
    namespace fs = std::filesystem;
    auto dir = fs::temp_directory_path() / "kjarni-cpp-capture";
    fs::create_directories(dir);
    // Half a second of a 440 Hz tone at a quarter of full scale, 16-bit mono WAV at 16 kHz.
    auto tone = dir / "tone.wav";
    {
        const std::uint32_t rate = 16000, n = 8000;
        std::ofstream f(tone, std::ios::binary);
        auto u32 = [&](std::uint32_t v) { f.write(reinterpret_cast<const char*>(&v), 4); };
        auto u16 = [&](std::uint16_t v) { f.write(reinterpret_cast<const char*>(&v), 2); };
        f.write("RIFF", 4); u32(36 + 2 * n); f.write("WAVEfmt ", 8); u32(16); u16(1); u16(1);
        u32(rate); u32(rate * 2); u16(2); u16(16); f.write("data", 4); u32(2 * n);
        for (std::uint32_t i = 0; i < n; ++i)
            u16(static_cast<std::uint16_t>(static_cast<std::int16_t>(
                std::lround(8192 * std::sin(2 * M_PI * 440 * i / rate)))));
    }
    auto wav = dir / "out.wav";
    auto capture = kjarni::Capture::open(
        {.source = kjarni::AudioSource::File, .device = tone.string(), .wav_path = wav.string()});
    if (!capture) { ok(false, "a file capture opens"); return; }
    ok(capture->sample_rate() == 16000, "samples come at 16 kHz by default");
    ok(capture->device_name() == tone.string(), "the device is the file");
    std::vector<float> got, buffer(300);
    bool ended = false;
    while (true) {
        auto n = capture->read(buffer, std::chrono::seconds(5));
        if (!n) { ok(false, "reads succeed"); break; }
        if (!*n) { ended = true; break; }
        got.insert(got.end(), buffer.begin(), buffer.begin() + static_cast<long>(**n));
    }
    ok(ended, "the file ends");
    ok(got.size() == 8000, "every sample comes");
    ok_near(got.empty() ? 0.f : *std::max_element(got.begin(), got.end()), 0.25f, 0.01f,
            "the tone's peak");
    ok(capture->stop().has_value(), "stop finishes the WAV file");
    ok(fs::file_size(wav) == 44 + 2 * 8000, "the WAV file holds what was captured");

    auto missing = kjarni::Capture::open(
        {.source = kjarni::AudioSource::File, .device = "/nonexistent/x.wav"});
    ok(!missing && missing.error().code() == KJARNI_ERROR_CODE_INVALID_CONFIG,
       "a missing file is a config error");
#ifdef __linux__
    auto mic = kjarni::Capture::open({.device = "no-such-microphone-anywhere"});
    ok(!mic && mic.error().code() == KJARNI_ERROR_CODE_DEVICE_LOST,
       "a microphone that does not exist is a lost device");
#endif
    auto devices = kjarni::audio_devices(kjarni::AudioSource::File);
    ok(devices && devices->empty(), "a file source lists no devices");
    fs::remove_all(dir);
}

int main() {
    test_errors();
    test_embedder();
    test_embedder_batch();
    test_similarity();
    test_classifier();
    test_zero_shot_labels();
    test_reranker();
    test_ownership();
    test_index_and_search();
    test_index_sync();
    test_transcriber();
    test_transcription_progress();
    test_models();
    test_live_transcription();
    test_capture();
    test_subtitles();
    test_summarizer();
    test_translator();
    test_pronouncer();
    test_diarizer();
    test_speaker();
    test_speaker_streaming();
    test_image_index();
    test_quantized_chat();
    test_conversation();
    test_chat_placement_defaults();
    test_generation_seed();
    test_version();
    test_model_cache();

    std::fprintf(stderr, "\n%d checks, %d failed\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
