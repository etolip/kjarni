// Kjarni for C++23.
//
// A header-only wrapper over `kjarni.h`. Nothing here allocates on its own account:
// every handle is a `std::unique_ptr` with the matching C deleter, and every array
// the C API hands back is owned by a move-only RAII type. Leaking or double-freeing
// takes deliberate effort.
//
// Errors are values. Fallible calls return `std::expected<T, kjarni::Error>` rather
// than throwing, so a caller decides whether a missing model is exceptional. Nothing
// in this header throws except `std::bad_alloc`.
//
//   #include "kjarni.hpp"
//
//   auto embedder = kjarni::Embedder::create({.model = "minilm-l6-v2"});
//   if (!embedder) return std::println("{}", embedder.error().message()), 1;
//
//   auto vec = embedder->encode("semantic search, locally");
//   std::println("{} dimensions", vec->size());
//
// Requires C++23 for std::expected. For C++20, swap std::expected for a
// std::variant or exceptions; everything else here is C++20.

#ifndef KJARNI_HPP
#define KJARNI_HPP

// Image search is part of the library's default build. Define KJARNI_NO_IMAGE_IO
// when linking a library built with --no-default-features, which leaves it out.
// A kjarni.h included before this file, without KJARNI_IMAGE_IO, has already left out
// the declarations the image wrapper needs, so the wrapper is left out too.
#if defined(KJARNI_FFI_H) && !defined(KJARNI_IMAGE_IO) && !defined(KJARNI_NO_IMAGE_IO)
#define KJARNI_NO_IMAGE_IO
#endif
#if !defined(KJARNI_NO_IMAGE_IO) && !defined(KJARNI_IMAGE_IO)
#define KJARNI_IMAGE_IO
#endif

#include "kjarni.h"

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstddef>
#include <exception>
#include <expected>
#include <functional>
#include <memory>
#include <optional>
#include <span>
#include <stop_token>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace kjarni {

// ─── Errors ──────────────────────────────────────────────────────

/// A failed call, carrying the library's own diagnostic text.
///
/// The message is captured at construction rather than read lazily: the C API keeps
/// one global "last error", so reading it later would report whatever failed most
/// recently instead of what failed here.
class Error {
public:
    explicit Error(KjarniErrorCode code)
        : code_(code), message_(capture()) {}

    /// The error code.
    [[nodiscard]] KjarniErrorCode code() const noexcept { return code_; }
    /// A description of the failure, captured from the library when the error was created.
    [[nodiscard]] const std::string& message() const noexcept { return message_; }

private:
    static std::string capture() {
        const char* msg = kjarni_last_error_message();
        return msg ? std::string(msg) : std::string("no detail available");
    }

    KjarniErrorCode code_;
    std::string message_;
};

/// The result of any fallible Kjarni call.
template <typename T>
using Result = std::expected<T, Error>;

namespace detail {

/// Turns a C status code into a `Result`, running `produce` only on success.
template <typename F>
auto check(KjarniErrorCode code, F&& produce) -> Result<decltype(produce())> {
    if (code != KJARNI_ERROR_CODE_OK) return std::unexpected(Error{code});
    return std::forward<F>(produce)();
}

inline std::expected<void, Error> check(KjarniErrorCode code) {
    if (code != KJARNI_ERROR_CODE_OK) return std::unexpected(Error{code});
    return {};
}

/// `const char*` array backing a `std::span<const std::string>`, for the C calls
/// that take one.
class CStrings {
public:
    explicit CStrings(std::span<const std::string> items) {
        ptrs_.reserve(items.size());
        for (const auto& s : items) ptrs_.push_back(s.c_str());
    }
    [[nodiscard]] const char* const* data() const noexcept { return ptrs_.data(); }
    [[nodiscard]] std::size_t size() const noexcept { return ptrs_.size(); }

private:
    std::vector<const char*> ptrs_;
};

/// Deleter pairing a C handle with its free function, so `unique_ptr` needs no
/// custom class per type.
template <auto Fn>
struct Deleter {
    template <typename T>
    void operator()(T* p) const noexcept {
        if (p) Fn(p);
    }
};

template <typename T, auto Fn>
using Handle = std::unique_ptr<T, Deleter<Fn>>;

/// Owns one of the C API's array structs and frees it with `Fn`.
///
/// Move-only: two copies would each free the same buffer.
template <typename Owned, auto Fn>
class Owning {
public:
    Owning() = default;
    explicit Owning(Owned raw) noexcept : raw_(raw) {}

    ~Owning() { reset(); }

    Owning(const Owning&) = delete;
    Owning& operator=(const Owning&) = delete;

    Owning(Owning&& other) noexcept : raw_(std::exchange(other.raw_, Owned{})) {}
    Owning& operator=(Owning&& other) noexcept {
        if (this != &other) {
            reset();
            raw_ = std::exchange(other.raw_, Owned{});
        }
        return *this;
    }

    [[nodiscard]] const Owned& raw() const noexcept { return raw_; }
    Owned* out() noexcept { return &raw_; }

private:
    void reset() noexcept {
        Fn(raw_);
        raw_ = Owned{};
    }

    Owned raw_{};
};

/// Adopts a `char*` the C API allocated and returns an owning string.
inline std::string adopt(char* raw) {
    if (!raw) return {};
    std::string s{raw};
    kjarni_string_free(raw);
    return s;
}

/// Joins items with commas, for the C config fields that take a list that way.
inline std::string join(std::span<const std::string> items) {
    std::string out;
    for (const auto& item : items) {
        if (!out.empty()) out += ',';
        out += item;
    }
    return out;
}

/// Null for an empty string: the C API reads null as "use the default".
inline const char* or_null(const std::string& s) noexcept { return s.empty() ? nullptr : s.c_str(); }

/// `s` as a JSON string literal.
inline std::string json_string(std::string_view s) {
    std::string out = "\"";
    for (char c : s) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default:
                if (static_cast<unsigned char>(c) < 0x20) {
                    const char* hex = "0123456789abcdef";
                    out += "\\u00";
                    out += hex[(c >> 4) & 0xf];
                    out += hex[c & 0xf];
                } else {
                    out += c;
                }
        }
    }
    return out + "\"";
}

inline std::string json_pairs(const std::vector<std::pair<std::string, std::string>>& pairs) {
    std::string out = "{";
    for (std::size_t i = 0; i < pairs.size(); ++i) {
        if (i) out += ",";
        out += json_string(pairs[i].first) + ":" + json_string(pairs[i].second);
    }
    return out + "}";
}

/// Trampoline letting any C++ callable serve as a `KjarniStreamCallbackFn`.
template <typename F>
bool stream_trampoline(const char* text, void* user_data) {
    return (*static_cast<F*>(user_data))(std::string_view{text ? text : ""});
}

/// Adopts a `char*` the C API allocated and hands back an owning string.
inline std::string take_string(char* raw) {
    if (!raw) return {};
    std::string s{raw};
    kjarni_string_free(raw);
    return s;
}

}  // namespace detail

// ─── Owned results ───────────────────────────────────────────────

/// A single embedding. Borrowed as a `std::span`, so no copy is made.
class Embedding {
public:
    explicit Embedding(KjarniFloatArray arr) noexcept : arr_(arr) {}

    /// The vector.
    [[nodiscard]] std::span<const float> values() const noexcept {
        return {arr_.raw().data, arr_.raw().len};
    }
    /// The number of dimensions.
    [[nodiscard]] std::size_t size() const noexcept { return arr_.raw().len; }
    /// A pointer to the first element, valid for the lifetime of this object.
    [[nodiscard]] const float* data() const noexcept { return arr_.raw().data; }

    /// An iterator to the first element.
    [[nodiscard]] auto begin() const noexcept { return values().begin(); }
    /// An iterator past the last element.
    [[nodiscard]] auto end() const noexcept { return values().end(); }

    /// Copies into an owning vector, for when the embedding must outlive this object.
    [[nodiscard]] std::vector<float> to_vector() const {
        return {values().begin(), values().end()};
    }

private:
    detail::Owning<KjarniFloatArray, kjarni_float_array_free> arr_;
};

/// One predicted label.
struct Label {
    std::string name;
    float score{};
};

/// One reranked document: an index into the input, and its score.
struct Ranked {
    std::size_t index{};
    float score{};
};

/// One search hit.
struct Hit {
    float score{};
    std::size_t document_id{};
    std::string text;
    std::string metadata_json;
};

// ─── Cosine similarity ───────────────────────────────────────────

/// Cosine similarity between two embeddings.
/// Vectors of unequal length compare over the shorter prefix, which is what the C
/// function does; mismatched dimensions almost always mean two different models.
[[nodiscard]] inline float cosine(std::span<const float> a, std::span<const float> b) noexcept {
    return kjarni_cosine_similarity(a.data(), b.data(), std::min(a.size(), b.size()));
}

[[nodiscard]] inline float cosine(const Embedding& a, const Embedding& b) noexcept {
    return cosine(a.values(), b.values());
}

// ─── Embedder ────────────────────────────────────────────────────

/// Turns text into vectors.
/// Designated-initialiser options: `Embedder::create({.model = "mpnet-base-v2"})`.
struct EmbedderOptions {
    std::string model = "minilm-l6-v2";
    std::string cache_dir;      ///< empty = default location
    bool gpu = false;
    bool normalize = true;
    bool quiet = true;
};

class Embedder {
public:
    using Options = EmbedderOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Embedder> create(const EmbedderOptions& opts = {}) {
        KjarniEmbedderConfig cfg = kjarni_embedder_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.cache_dir = opts.cache_dir.empty() ? nullptr : opts.cache_dir.c_str();
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.normalize = opts.normalize ? 1 : 0;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniEmbedder* raw = nullptr;
        if (auto e = detail::check(kjarni_embedder_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Embedder{raw};
    }

    /// The embedding of one text.
    [[nodiscard]] Result<Embedding> encode(std::string_view text) const {
        KjarniFloatArray arr{};
        const std::string owned{text};
        if (auto e = detail::check(kjarni_embedder_encode(handle_.get(), owned.c_str(), &arr));
            !e) {
            return std::unexpected(e.error());
        }
        return Embedding{arr};
    }

    /// Encodes a batch in one call, which is markedly faster than looping.
    [[nodiscard]] Result<std::vector<std::vector<float>>> encode(
        std::span<const std::string> texts) const {
        // An empty std::vector's data() may be null, and the C API rejects a null
        // array before it reaches its own zero-length branch. Nothing to encode is
        // not an error, so answer it here.
        if (texts.empty()) return std::vector<std::vector<float>>{};

        detail::CStrings ptrs{texts};
        detail::Owning<KjarniFloat2DArray, kjarni_float_2d_array_free> out;

        if (auto e = detail::check(kjarni_embedder_encode_batch(
                handle_.get(), ptrs.data(), ptrs.size(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }

        const auto& raw = out.raw();
        std::vector<std::vector<float>> result;
        result.reserve(raw.rows);
        for (std::size_t r = 0; r < raw.rows; ++r) {
            const float* row = raw.data + r * raw.cols;
            result.emplace_back(row, row + raw.cols);
        }
        return result;
    }

    /// The number of dimensions the model produces.
    [[nodiscard]] std::size_t dimensions() const noexcept {
        return kjarni_embedder_dim(handle_.get());
    }

private:
    explicit Embedder(KjarniEmbedder* raw) noexcept : handle_(raw) {}
    detail::Handle<KjarniEmbedder, kjarni_embedder_free> handle_;
};

// ─── Classifier ──────────────────────────────────────────────────

/// Sentiment, emotion and toxicity classification.
struct ClassifierOptions {
    std::string model = "distilbert-sentiment";
    std::string cache_dir;
    /// Names for the model's labels, in the order of its output. With a
    /// zero-shot model such as "minilm-zeroshot", the labels to choose from.
    std::vector<std::string> labels;
    /// Score each label on its own (sigmoid) instead of together (softmax).
    bool multi_label = false;
    bool gpu = false;
    bool quiet = true;
};

class Classifier {
public:
    using Options = ClassifierOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Classifier> create(const ClassifierOptions& opts = {}) {
        KjarniClassifierConfig cfg = kjarni_classifier_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.cache_dir = opts.cache_dir.empty() ? nullptr : opts.cache_dir.c_str();
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;
        cfg.multi_label = opts.multi_label ? 1 : 0;
        std::vector<const char*> labels;
        labels.reserve(opts.labels.size());
        for (const auto& l : opts.labels) labels.push_back(l.c_str());
        cfg.labels = labels.empty() ? nullptr : labels.data();
        cfg.num_labels = labels.size();

        KjarniClassifier* raw = nullptr;
        if (auto e = detail::check(kjarni_classifier_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Classifier{raw};
    }

    /// Every label with its score, highest first.
    [[nodiscard]] Result<std::vector<Label>> classify(std::string_view text) const {
        detail::Owning<KjarniClassResults, kjarni_class_results_free> out;
        const std::string owned{text};

        if (auto e = detail::check(
                kjarni_classifier_classify(handle_.get(), owned.c_str(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }

        std::vector<Label> labels;
        labels.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            const auto& r = out.raw().results[i];
            labels.push_back({r.label ? r.label : "", r.score});
        }
        return labels;
    }

    /// Every label with its score for each text, in order. One call for many
    /// texts is much faster than calling `classify` for each.
    [[nodiscard]] Result<std::vector<std::vector<Label>>> classify(std::span<const std::string> texts) const {
        if (texts.empty()) return std::vector<std::vector<Label>>{};
        detail::CStrings ptrs{texts};
        detail::Owning<KjarniClassBatch, kjarni_class_batch_free> out;
        if (auto e = detail::check(kjarni_classifier_classify_batch(handle_.get(), ptrs.data(), ptrs.size(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        std::vector<std::vector<Label>> all;
        all.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            const auto& r = out.raw().items[i];
            auto& labels = all.emplace_back();
            labels.reserve(r.len);
            for (std::size_t j = 0; j < r.len; ++j) {
                labels.push_back({r.results[j].label ? r.results[j].label : "", r.results[j].score});
            }
        }
        return all;
    }

    /// The highest-scoring label, or `std::nullopt` if the model returned nothing.
    [[nodiscard]] Result<std::optional<Label>> top(std::string_view text) const {
        auto labels = classify(text);
        if (!labels) return std::unexpected(labels.error());
        if (labels->empty()) return std::optional<Label>{};
        return std::optional<Label>{std::move(labels->front())};
    }

    /// The number of labels the model predicts.
    [[nodiscard]] std::size_t num_labels() const noexcept {
        return kjarni_classifier_num_labels(handle_.get());
    }

private:
    explicit Classifier(KjarniClassifier* raw) noexcept : handle_(raw) {}
    detail::Handle<KjarniClassifier, kjarni_classifier_free> handle_;
};

// ─── Reranker ────────────────────────────────────────────────────

/// Cross-encoder reranking: rescores candidates you already have.
struct RerankerOptions {
    std::string model = "minilm-l6-v2-cross-encoder";
    std::string cache_dir;
    bool gpu = false;
    bool quiet = true;
};

class Reranker {
public:
    using Options = RerankerOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Reranker> create(const RerankerOptions& opts = {}) {
        KjarniRerankerConfig cfg = kjarni_reranker_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.cache_dir = opts.cache_dir.empty() ? nullptr : opts.cache_dir.c_str();
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniReranker* raw = nullptr;
        if (auto e = detail::check(kjarni_reranker_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Reranker{raw};
    }

    /// Scores one query-document pair. Raw logits: negative values are normal, and
    /// only the ordering is meaningful.
    [[nodiscard]] Result<float> score(std::string_view query, std::string_view document) const {
        const std::string q{query}, d{document};
        float out = 0.f;
        if (auto e = detail::check(
                kjarni_reranker_score(handle_.get(), q.c_str(), d.c_str(), &out));
            !e) {
            return std::unexpected(e.error());
        }
        return out;
    }

    /// Reorders `documents`, best first. `Ranked::index` points back into the input,
    /// so the caller keeps its own IDs and metadata.
    [[nodiscard]] Result<std::vector<Ranked>> rerank(std::string_view query,
                                                     std::span<const std::string> documents) const {
        return collect(query, documents, std::nullopt);
    }

    /// Reranks and keeps only the best `k`.
    [[nodiscard]] Result<std::vector<Ranked>> rerank(std::string_view query,
                                                     std::span<const std::string> documents,
                                                     std::size_t k) const {
        return collect(query, documents, k);
    }

private:
    explicit Reranker(KjarniReranker* raw) noexcept : handle_(raw) {}

    [[nodiscard]] Result<std::vector<Ranked>> collect(std::string_view query,
                                                      std::span<const std::string> documents,
                                                      std::optional<std::size_t> k) const {
        // See Embedder::encode: a null array trips the C API's pointer check.
        if (documents.empty()) return std::vector<Ranked>{};

        const std::string q{query};
        detail::CStrings ptrs{documents};
        detail::Owning<KjarniRerankResults, kjarni_rerank_results_free> out;

        const auto code =
            k ? kjarni_reranker_rerank_top_k(handle_.get(), q.c_str(), ptrs.data(), ptrs.size(),
                                             *k, out.out())
              : kjarni_reranker_rerank(handle_.get(), q.c_str(), ptrs.data(), ptrs.size(),
                                       out.out());

        if (auto e = detail::check(code); !e) return std::unexpected(e.error());

        std::vector<Ranked> ranked;
        ranked.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            ranked.push_back({out.raw().results[i].index, out.raw().results[i].score});
        }
        return ranked;
    }

    detail::Handle<KjarniReranker, kjarni_reranker_free> handle_;
};

// ─── Chat ────────────────────────────────────────────────────────

/// Sampling controls. Defaults come from the model.
struct Generation {
    std::optional<float> temperature;
    std::optional<int> top_k;
    std::optional<float> top_p;
    std::optional<int> max_new_tokens;
    /// Seeds the sampler, so the same seed, prompt, model and device give the
    /// same tokens. Unset, or negative, draws a fresh seed for every reply.
    std::optional<std::int64_t> seed;

    /// Deterministic output: same prompt, same answer.
    ///
    /// Fields are assigned rather than designated-initialised so that a partial
    /// initialiser list does not warn under `-Wextra` in consumers' builds.
    [[nodiscard]] static Generation greedy(int max_tokens = 512) {
        Generation g;
        g.temperature = 0.f;
        g.max_new_tokens = max_tokens;
        return g;
    }

    [[nodiscard]] KjarniGenerationConfig to_c() const noexcept {
        KjarniGenerationConfig cfg = kjarni_generation_config_default();
        if (temperature) {
            cfg.temperature = *temperature;
            cfg.do_sample = *temperature > 0.f ? 1 : 0;
        }
        if (top_k) cfg.top_k = *top_k;
        if (top_p) cfg.top_p = *top_p;
        if (max_new_tokens) cfg.max_new_tokens = *max_new_tokens;
        if (seed) cfg.seed = *seed;
        return cfg;
    }
};

/// A local language model.
///
/// Generation is compute-bound and the underlying model is not re-entrant, so one
/// instance serves one request at a time. Share it behind your own queue rather than
/// creating several.
struct ChatOptions {
    std::string model = "llama3.2-3b-instruct";
    std::string system_prompt;
    bool gpu = false;
    bool quiet = true;
    /// Load the 4-bit GGUF weights instead of full precision: a fraction of the
    /// memory and several times faster to generate on a CPU.
    bool quantized = false;
    /// With `gpu`, keep a mixture of experts' routed experts in RAM and run them
    /// on the CPU, with everything else on the GPU: a far smaller card fits.
    bool cpu_moe = false;
    /// With `gpu`, keep the routed experts of the first N layers in RAM and the
    /// rest on the GPU, for a mixture of experts that almost fits. 0 = none.
    int n_cpu_moe = 0;
    /// With `gpu`, keep the token embedding table in RAM and look tokens up on
    /// the CPU. Qwen 3.5 models for now.
    bool cpu_embeddings = false;
};

/// A chat that remembers its earlier turns. Create one with `Chat::conversation`.
///
/// The `Chat` it came from has to outlive it, and serves one request at a time across
/// all of its conversations.
class Conversation {
public:
    /// Sends a message and returns the reply. Both join the history.
    [[nodiscard]] Result<std::string> send(std::string_view message) {
        return send_config(message, nullptr);
    }

    /// Sends a message with these generation settings and returns the reply.
    [[nodiscard]] Result<std::string> send(std::string_view message, const Generation& gen) {
        KjarniGenerationConfig cfg = gen.to_c();
        return send_config(message, &cfg);
    }

    /// Streams a reply as `Chat::stream` does. The message and the text produced join
    /// the history, including when `on_token` stops generation early.
    template <typename F>
    [[nodiscard]] std::expected<void, Error> stream(std::string_view message, F&& on_token) {
        return stream_config(message, nullptr, std::forward<F>(on_token));
    }

    /// Streams a reply with these generation settings.
    template <typename F>
    [[nodiscard]] std::expected<void, Error> stream(std::string_view message, const Generation& gen,
                                                    F&& on_token) {
        KjarniGenerationConfig cfg = gen.to_c();
        return stream_config(message, &cfg, std::forward<F>(on_token));
    }

    /// Forgets every turn. The system prompt stays unless `keep_system` is false.
    void clear(bool keep_system = true) noexcept {
        kjarni_chat_conversation_clear(handle_.get(), keep_system ? 1 : 0);
    }

    /// The number of messages in the history.
    [[nodiscard]] std::size_t size() const noexcept {
        return kjarni_chat_conversation_len(handle_.get());
    }

private:
    friend class Chat;
    explicit Conversation(KjarniChatConversation* raw) noexcept : handle_(raw) {}

    Result<std::string> send_config(std::string_view message, const KjarniGenerationConfig* cfg) {
        const std::string owned{message};
        char* out = nullptr;
        if (auto e = detail::check(
                kjarni_chat_conversation_send(handle_.get(), owned.c_str(), cfg, &out));
            !e) {
            return std::unexpected(e.error());
        }
        return detail::take_string(out);
    }

    template <typename F>
    std::expected<void, Error> stream_config(std::string_view message,
                                             const KjarniGenerationConfig* cfg, F&& on_token) {
        const std::string owned{message};
        auto fn = std::forward<F>(on_token);
        return detail::check(kjarni_chat_conversation_stream(
            handle_.get(), owned.c_str(), cfg, &detail::stream_trampoline<decltype(fn)>, &fn, nullptr));
    }

    detail::Handle<KjarniChatConversation, kjarni_chat_conversation_free> handle_;
};

class Chat {
public:
    using Options = ChatOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Chat> create(const ChatOptions& opts = {}) {
        KjarniChatConfig cfg = kjarni_chat_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.system_prompt = opts.system_prompt.empty() ? nullptr : opts.system_prompt.c_str();
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;
        cfg.quantized = opts.quantized ? 1 : 0;
        cfg.cpu_moe = opts.cpu_moe ? 1 : 0;
        cfg.n_cpu_moe = opts.n_cpu_moe;
        cfg.cpu_embeddings = opts.cpu_embeddings ? 1 : 0;

        KjarniChat* raw = nullptr;
        if (auto e = detail::check(kjarni_chat_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Chat{raw};
    }

    /// Generates a full response before returning.
    [[nodiscard]] Result<std::string> send(std::string_view message) const {
        const std::string owned{message};
        char* out = nullptr;
        if (auto e = detail::check(
                kjarni_chat_send(handle_.get(), owned.c_str(), nullptr, &out));
            !e) {
            return std::unexpected(e.error());
        }
        return detail::take_string(out);
    }

    /// Sends one message with these generation settings and returns the reply.
    [[nodiscard]] Result<std::string> send(std::string_view message,
                                           const Generation& gen) const {
        const std::string owned{message};
        KjarniGenerationConfig cfg = gen.to_c();
        char* out = nullptr;
        if (auto e = detail::check(
                kjarni_chat_send(handle_.get(), owned.c_str(), &cfg, &out));
            !e) {
            return std::unexpected(e.error());
        }
        return detail::take_string(out);
    }

    /// Streams tokens as they are produced.
    ///
    /// `on_token` is any callable taking `std::string_view`. Return `false` from it
    /// to stop generation early rather than running to completion and discarding the
    /// result.
    template <typename F>
    [[nodiscard]] std::expected<void, Error> stream(std::string_view message,
                                                    F&& on_token) const {
        const std::string owned{message};
        auto fn = std::forward<F>(on_token);
        return detail::check(kjarni_chat_stream(handle_.get(), owned.c_str(), nullptr,
                                                &detail::stream_trampoline<decltype(fn)>,
                                                &fn, nullptr));
    }

    /// Streams a reply with these generation settings. `on_token` works as in the overload above.
    template <typename F>
    [[nodiscard]] std::expected<void, Error> stream(std::string_view message,
                                                    const Generation& gen,
                                                    F&& on_token) const {
        const std::string owned{message};
        KjarniGenerationConfig cfg = gen.to_c();
        auto fn = std::forward<F>(on_token);
        return detail::check(kjarni_chat_stream(handle_.get(), owned.c_str(), &cfg,
                                                &detail::stream_trampoline<decltype(fn)>,
                                                &fn, nullptr));
    }

    /// Starts a conversation, which remembers its turns. `send` and `stream` above do not.
    [[nodiscard]] Result<Conversation> conversation() const {
        KjarniChatConversation* raw = nullptr;
        if (auto e = detail::check(kjarni_chat_conversation_new(handle_.get(), &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Conversation{raw};
    }

    /// The model's context window, in tokens.
    [[nodiscard]] std::size_t context_size() const noexcept {
        return kjarni_chat_context_size(handle_.get());
    }

    /// How many tokens `text` takes for this model, as a prompt is encoded for
    /// generation: for fitting text into `context_size()`.
    [[nodiscard]] Result<std::size_t> count_tokens(std::string_view text) const {
        const std::string owned{text};
        std::size_t count = 0;
        return detail::check(kjarni_chat_count_tokens(handle_.get(), owned.c_str(), &count),
                             [&] { return count; });
    }

private:
    explicit Chat(KjarniChat* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniChat, kjarni_chat_free> handle_;
};

// ─── Indexer ─────────────────────────────────────────────────────

/// What an indexing run did.
struct IndexStats {
    std::size_t documents_indexed{};
    std::size_t chunks_created{};
    std::size_t dimension{};
    std::uint64_t size_bytes{};
    std::size_t files_processed{};
    std::size_t files_skipped{};
    std::uint64_t elapsed_ms{};
};

/// What `Indexer::sync` changed.
struct SyncStats {
    /// Files not in the index before.
    std::size_t files_added{};
    /// Files whose size or modification time changed, embedded again.
    std::size_t files_updated{};
    /// Indexed files no longer found, their chunks removed.
    std::size_t files_removed{};
    /// Files left as they were.
    std::size_t files_unchanged{};
    /// Chunks embedded.
    std::size_t chunks_added{};
    bool operator==(const SyncStats&) const = default;
};

struct IndexerOptions {
    std::string model = "minilm-l6-v2";
    std::string cache_dir;
    /// Characters per chunk; 0 keeps the library's default.
    std::size_t chunk_size = 0;
    /// Characters shared by neighbouring chunks; 0 keeps the library's default.
    std::size_t chunk_overlap = 0;
    /// File extensions to index, e.g. {"md", "txt"}; empty keeps the defaults.
    std::vector<std::string> extensions;
    /// Names or `*` patterns to skip, e.g. {"node_modules", "*.min.js"}.
    std::vector<std::string> exclude;
    bool recursive = true;
    bool include_hidden = false;
    bool gpu = false;
    bool quiet = true;
};

/// Builds a search index on disk from files and folders.
class Indexer {
public:
    using Options = IndexerOptions;

    /// Loads the embedding model, downloading it on first use.
    [[nodiscard]] static Result<Indexer> create(const IndexerOptions& opts = {}) {
        KjarniIndexerConfig cfg = kjarni_indexer_config_default();
        const std::string extensions = detail::join(opts.extensions);
        const std::string exclude = detail::join(opts.exclude);
        cfg.model_name = opts.model.c_str();
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        if (opts.chunk_size) cfg.chunk_size = opts.chunk_size;
        if (opts.chunk_overlap) cfg.chunk_overlap = opts.chunk_overlap;
        cfg.extensions = detail::or_null(extensions);
        cfg.exclude_patterns = detail::or_null(exclude);
        cfg.recursive = opts.recursive ? 1 : 0;
        cfg.include_hidden = opts.include_hidden ? 1 : 0;
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniIndexer* raw = nullptr;
        if (auto e = detail::check(kjarni_indexer_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Indexer{raw};
    }

    /// Indexes `inputs` (files and folders) into a new index at `index_path`.
    /// `force` replaces an index already there.
    [[nodiscard]] Result<IndexStats> create_index(std::string_view index_path,
                                                  std::span<const std::string> inputs,
                                                  bool force = false) const {
        const std::string path{index_path};
        detail::CStrings ptrs{inputs};
        KjarniIndexStats stats{};
        if (auto e = detail::check(kjarni_indexer_create(handle_.get(), path.c_str(), ptrs.data(),
                                                         ptrs.size(), force ? 1 : 0, &stats));
            !e) {
            return std::unexpected(e.error());
        }
        return IndexStats{stats.documents_indexed, stats.chunks_created, stats.dimension,
                          stats.size_bytes,        stats.files_processed, stats.files_skipped,
                          stats.elapsed_ms};
    }

    /// Adds `inputs` to an existing index; returns how many chunks were added.
    /// Every file given is embedded again and a file already in the index has its
    /// chunks replaced; files deleted from disk stay. To keep an index in step with
    /// a folder, use `sync`.
    [[nodiscard]] Result<std::size_t> add(std::string_view index_path,
                                          std::span<const std::string> inputs) const {
        const std::string path{index_path};
        detail::CStrings ptrs{inputs};
        std::size_t added = 0;
        if (auto e = detail::check(
                kjarni_indexer_add(handle_.get(), path.c_str(), ptrs.data(), ptrs.size(), &added));
            !e) {
            return std::unexpected(e.error());
        }
        return added;
    }

    /// Brings the index up to date with `inputs`: embeds new files and files whose
    /// size or modification time changed, removes the chunks of indexed files that
    /// are gone from under `inputs`, and leaves unchanged files alone. Creates the
    /// index when there is none.
    [[nodiscard]] Result<SyncStats> sync(std::string_view index_path,
                                         std::span<const std::string> inputs) const {
        const std::string path{index_path};
        detail::CStrings ptrs{inputs};
        KjarniSyncStats stats{};
        if (auto e = detail::check(kjarni_indexer_sync(handle_.get(), path.c_str(), ptrs.data(),
                                                       ptrs.size(), nullptr, nullptr, nullptr,
                                                       &stats));
            !e) {
            return std::unexpected(e.error());
        }
        return SyncStats{stats.files_added, stats.files_updated, stats.files_removed,
                         stats.files_unchanged, stats.chunks_added};
    }

    /// Removes every chunk from `paths` (files, or folders and all under them)
    /// from the index; the files need not still exist. Needs no model.
    /// Returns how many chunks were removed.
    [[nodiscard]] static Result<std::size_t> remove(std::string_view index_path,
                                                    std::span<const std::string> paths) {
        const std::string path{index_path};
        detail::CStrings ptrs{paths};
        std::size_t removed = 0;
        if (auto e = detail::check(
                kjarni_index_remove(path.c_str(), ptrs.data(), ptrs.size(), &removed));
            !e) {
            return std::unexpected(e.error());
        }
        return removed;
    }

private:
    explicit Indexer(KjarniIndexer* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniIndexer, kjarni_indexer_free> handle_;
};

// ─── Searcher ────────────────────────────────────────────────────

enum class SearchMode { keyword = KJARNI_SEARCH_MODE_KEYWORD, semantic = KJARNI_SEARCH_MODE_SEMANTIC, hybrid = KJARNI_SEARCH_MODE_HYBRID };

struct SearcherOptions {
    /// Must be the model the index was built with.
    std::string model = "minilm-l6-v2";
    /// A cross-encoder for reranking, e.g. "minilm-l6-v2-cross-encoder"; empty for none.
    std::string rerank_model;
    std::string cache_dir;
    SearchMode mode = SearchMode::hybrid;
    std::size_t top_k = 10;
    bool gpu = false;
    bool quiet = true;
};

/// Which chunks a search may return, by their metadata. Every part left empty
/// lets everything through.
struct MetadataFilter {
    using Pairs = std::vector<std::pair<std::string, std::string>>;
    /// Pairs every result has.
    Pairs must;
    /// Groups of pairs: a result has every pair of at least one group.
    std::vector<Pairs> should;
    /// Pairs no result has.
    Pairs must_not;
    /// `*` and `**` patterns, any one of which the result's source matches.
    std::vector<std::string> sources;

    [[nodiscard]] bool empty() const noexcept {
        return must.empty() && should.empty() && must_not.empty() && sources.empty();
    }

    /// The filter as the JSON `KjarniSearchOptions::filter_json` takes.
    [[nodiscard]] std::string to_json() const {
        std::string out = "{\"must\":" + detail::json_pairs(must) + ",\"should\":[";
        for (std::size_t i = 0; i < should.size(); ++i) {
            if (i) out += ",";
            out += detail::json_pairs(should[i]);
        }
        out += "],\"must_not\":" + detail::json_pairs(must_not) + ",\"sources\":[";
        for (std::size_t i = 0; i < sources.size(); ++i) {
            if (i) out += ",";
            out += detail::json_string(sources[i]);
        }
        return out + "]}";
    }
};

/// Per-query overrides; anything left unset uses the searcher's defaults.
struct SearchOptions {
    std::optional<SearchMode> mode;
    std::size_t top_k = 0;
    std::optional<bool> rerank;
    /// Drop results scoring below this.
    float threshold = 0.f;
    /// Only files whose path matches this `*` pattern.
    std::string source_pattern;
    std::string filter_key;
    std::string filter_value;
    /// Several pairs, alternatives, exclusions and sources at once; combined
    /// with the three fields above.
    MetadataFilter filter;
};

/// Searches an index built by `Indexer`, by keyword, meaning or both.
class Searcher {
public:
    using Options = SearcherOptions;

    /// Loads the models, downloading them on first use.
    [[nodiscard]] static Result<Searcher> create(const SearcherOptions& opts = {}) {
        KjarniSearcherConfig cfg = kjarni_searcher_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.rerank_model = detail::or_null(opts.rerank_model);
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        cfg.default_mode = static_cast<KjarniSearchMode>(opts.mode);
        if (opts.top_k) cfg.default_top_k = opts.top_k;
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniSearcher* raw = nullptr;
        if (auto e = detail::check(kjarni_searcher_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Searcher{raw};
    }

    /// Searches an index with the searcher's default mode and result count.
    [[nodiscard]] Result<std::vector<Hit>> search(std::string_view index_path,
                                                  std::string_view query) const {
        const std::string path{index_path}, q{query};
        detail::Owning<KjarniSearchResults, kjarni_search_results_free> out;
        if (auto e = detail::check(kjarni_searcher_search(handle_.get(), path.c_str(), q.c_str(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return hits(out.raw());
    }

    /// Searches an index with these options for this call.
    [[nodiscard]] Result<std::vector<Hit>> search(std::string_view index_path, std::string_view query,
                                                  const SearchOptions& options) const {
        const std::string path{index_path}, q{query};
        KjarniSearchOptions o = kjarni_search_options_default();
        if (options.mode) o.mode = static_cast<std::int32_t>(*options.mode);
        if (options.top_k) o.top_k = options.top_k;
        if (options.rerank) o.use_reranker = *options.rerank ? 1 : 0;
        o.threshold = options.threshold;
        o.source_pattern = detail::or_null(options.source_pattern);
        o.filter_key = detail::or_null(options.filter_key);
        o.filter_value = detail::or_null(options.filter_value);
        const std::string filter_json = options.filter.empty() ? std::string{} : options.filter.to_json();
        o.filter_json = detail::or_null(filter_json);
        detail::Owning<KjarniSearchResults, kjarni_search_results_free> out;
        if (auto e = detail::check(kjarni_searcher_search_with_options(handle_.get(), path.c_str(),
                                                                        q.c_str(), &o, out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return hits(out.raw());
    }

    /// Whether this searcher was created with a reranker.
    [[nodiscard]] bool has_reranker() const noexcept { return kjarni_searcher_has_reranker(handle_.get()); }

private:
    explicit Searcher(KjarniSearcher* raw) noexcept : handle_(raw) {}

    static std::vector<Hit> hits(const KjarniSearchResults& raw) {
        std::vector<Hit> out;
        out.reserve(raw.len);
        for (std::size_t i = 0; i < raw.len; ++i) {
            const auto& r = raw.results[i];
            out.push_back({r.score, r.document_id, r.text ? r.text : "",
                           r.metadata_json ? r.metadata_json : ""});
        }
        return out;
    }

    detail::Handle<KjarniSearcher, kjarni_searcher_free> handle_;
};

// ─── Transcriber ─────────────────────────────────────────────────

/// A word of a transcript and when it was spoken, in seconds from the start.
/// How far a transcription has got.
struct TranscriptionProgress {
    /// What it is doing; most of the time goes to `KJARNI_TRANSCRIPTION_STAGE_DECODING`.
    KjarniTranscriptionStage stage;
    /// Items of this stage done, counted from 0.
    std::size_t current;
    /// Items in this stage; 0 when not known.
    std::size_t total;
};

struct Word {
    /// The word with its leading space and attached punctuation.
    std::string text;
    float start{};
    float end{};
    /// Who said it, as in `Segment::speaker`.
    std::optional<int> speaker;
    /// How sure the model was of the word, 0 to 1: Whisper's mean probability
    /// of its tokens. Empty for models that give none (Kyutai).
    std::optional<float> probability;
};

/// One timed piece of a transcript, in seconds from the start.
struct Segment {
    float start{};
    float end{};
    std::string text;
    /// Who said it, numbered from 0 in the order speakers are first heard,
    /// with `TranscriberOptions::speakers`. Subtitles label a segment with a
    /// speaker as `Speaker 1`, numbered from 1.
    std::optional<int> speaker;
    /// Its words, with `TranscriberOptions::word_timestamps` or `speakers`.
    std::vector<Word> words;
};

struct Transcript {
    std::string text;
    /// ISO code of the language transcribed: the one given, or the one detected.
    std::string language;
    float duration_secs{};
    std::vector<Segment> segments;
};

namespace detail {

template <auto Fn>
inline Result<std::string> format_subtitles(std::span<const Segment> segments) {
    std::vector<KjarniTranscriptionSegment> raw;
    raw.reserve(segments.size());
    for (const auto& s : segments) {
        raw.push_back(KjarniTranscriptionSegment{s.start, s.end, const_cast<char*>(s.text.c_str()),
                                                 s.speaker.value_or(-1)});
    }
    char* out = nullptr;
    if (auto e = check(Fn(raw.empty() ? nullptr : raw.data(), raw.size(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return adopt(out);
}

template <auto Fn>
inline Result<std::string> format_transcript(const Transcript& t) {
    std::vector<KjarniTranscriptionSegment> raw;
    raw.reserve(t.segments.size());
    for (const auto& s : t.segments) {
        raw.push_back(KjarniTranscriptionSegment{s.start, s.end, const_cast<char*>(s.text.c_str()),
                                                 s.speaker.value_or(-1)});
    }
    const KjarniTranscription c{const_cast<char*>(t.text.c_str()), nullptr, t.duration_secs,
                                raw.empty() ? nullptr : raw.data(), raw.size(), nullptr, 0};
    char* out = nullptr;
    if (auto e = check(Fn(&c, &out)); !e) {
        return std::unexpected(e.error());
    }
    return adopt(out);
}

}  // namespace detail

/// Formats timed segments as SubRip (`.srt`) subtitle text.
///
/// Long segments are wrapped on word boundaries at around 42 characters per
/// line and at most 2 lines per cue, with timestamps distributed proportionally.
[[nodiscard]] inline Result<std::string> to_srt(std::span<const Segment> segments) {
    return detail::format_subtitles<kjarni_transcription_to_srt>(segments);
}

/// Formats a transcript as SubRip (`.srt`) subtitle text.
///
/// Without segments, the whole text is one cue from 0 to `duration_secs`.
[[nodiscard]] inline Result<std::string> to_srt(const Transcript& transcript) {
    return detail::format_transcript<kjarni_transcription_srt>(transcript);
}

/// Formats timed segments as WebVTT (`.vtt`) subtitle text.
///
/// Always begins with the `WEBVTT` header. Long segments are wrapped on word
/// boundaries at around 42 characters per line and at most 2 lines per cue, with
/// timestamps distributed proportionally.
[[nodiscard]] inline Result<std::string> to_vtt(std::span<const Segment> segments) {
    return detail::format_subtitles<kjarni_transcription_to_vtt>(segments);
}

/// Formats a transcript as WebVTT (`.vtt`) subtitle text.
///
/// Without segments, the whole text is one cue from 0 to `duration_secs`.
[[nodiscard]] inline Result<std::string> to_vtt(const Transcript& transcript) {
    return detail::format_transcript<kjarni_transcription_vtt>(transcript);
}

/// A word heard live, and when it was spoken, in seconds from the session's start.
struct LiveWord {
    std::string text;
    float start{};
    /// Whether the word is settled. Words that are not come last in a push and
    /// may still change: the next push's replace them.
    bool is_final = true;
    /// Who said it, with `TranscriberOptions::speakers`: numbered from 0 in the
    /// order the session's words first name them. Empty without speakers, when
    /// no one was heard, and on a word not final that the speaker model has not
    /// heard to its end. A word stays not final until it has, about a second,
    /// and its speaker then does not change.
    std::optional<int> speaker;
};

/// A transcription fed audio as it is recorded, from `Transcriber::live`.
class LiveTranscription {
public:
    /// Adds mono samples in -1..1 at the session's sample rate, any number at a
    /// time, and returns the words they complete, possibly none.
    [[nodiscard]] Result<std::vector<LiveWord>> push(std::span<const float> samples) {
        detail::Owning<KjarniLiveWords, kjarni_live_words_free> out;
        if (auto e = detail::check(
                kjarni_live_push(handle_.get(), samples.data(), samples.size(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return words(out.raw());
    }

    /// Ends the session and returns the words still to come. Pushing afterwards
    /// is an error.
    [[nodiscard]] Result<std::vector<LiveWord>> finish() {
        detail::Owning<KjarniLiveWords, kjarni_live_words_free> out;
        if (auto e = detail::check(kjarni_live_finish(handle_.get(), out.out())); !e) {
            return std::unexpected(e.error());
        }
        return words(out.raw());
    }

private:
    friend class Transcriber;
    explicit LiveTranscription(KjarniLiveTranscription* raw) noexcept : handle_(raw) {}

    static std::vector<LiveWord> words(const KjarniLiveWords& raw) {
        std::vector<LiveWord> out;
        out.reserve(raw.len);
        for (std::size_t i = 0; i < raw.len; ++i) {
            const auto& w = raw.words[i];
            out.push_back({w.text ? w.text : "", w.start, w.is_final,
                           w.speaker >= 0 ? std::optional<int>(w.speaker) : std::nullopt});
        }
        return out;
    }

    detail::Handle<KjarniLiveTranscription, kjarni_live_free> handle_;
};

/// Where captured audio comes from.
enum class AudioSource {
    /// A microphone or other input.
    Microphone = KJARNI_AUDIO_SOURCE_MICROPHONE,
    /// What the computer plays: WASAPI loopback on Windows, a process tap on
    /// macOS 14.2 or newer, the PulseAudio or PipeWire monitor on Linux.
    SystemAudio = KJARNI_AUDIO_SOURCE_SYSTEM_AUDIO,
    /// An audio file played back at its own pace, as a device would deliver
    /// it. The device is the file's path. Needs no audio hardware.
    File = KJARNI_AUDIO_SOURCE_FILE,
};

/// A device that can be captured from.
struct AudioDevice {
    /// The name to open it by.
    std::string name;
    /// A longer description, empty when the system gives none.
    std::string description;
    bool is_default = false;
};

/// The devices `source` can capture from. On Linux, ALSA's devices for the
/// microphone and the default output's monitor for system audio.
[[nodiscard]] inline Result<std::vector<AudioDevice>> audio_devices(
    AudioSource source = AudioSource::Microphone) {
    detail::Owning<KjarniAudioDevices, kjarni_audio_devices_free> out;
    if (auto e = detail::check(
            kjarni_audio_devices(static_cast<KjarniAudioSource>(source), out.out()));
        !e) {
        return std::unexpected(e.error());
    }
    std::vector<AudioDevice> devices;
    devices.reserve(out.raw().len);
    for (std::size_t i = 0; i < out.raw().len; ++i) {
        const auto& d = out.raw().devices[i];
        devices.push_back({d.name ? d.name : "", d.description ? d.description : "",
                           d.is_default});
    }
    return devices;
}

struct CaptureOptions {
    AudioSource source = AudioSource::Microphone;
    /// The device by name or part of it, empty for the default. For
    /// `AudioSource::File`, the file's path.
    std::string device;
    /// The rate samples are delivered at, resampled from the device's.
    std::uint32_t sample_rate = 16000;
    /// If set, also write what is captured here, as 16-bit mono WAV.
    std::string wav_path;
};

/// Records the microphone, what the computer plays, or a file, delivering mono
/// samples in -1..1 at a chosen rate. It records until stopped or destroyed,
/// keeping up to ten minutes of what has not been read. Each capture is its
/// own stream, so the microphone and system audio can be open at once and
/// kept as separate tracks.
class Capture {
public:
    using Options = CaptureOptions;

    /// Opens a source and starts recording. Fails with
    /// `KJARNI_ERROR_CODE_DEVICE_LOST` when the device cannot be found or opened.
    [[nodiscard]] static Result<Capture> open(const CaptureOptions& opts = {}) {
        KjarniCaptureConfig cfg = kjarni_capture_config_default();
        cfg.source = static_cast<KjarniAudioSource>(opts.source);
        cfg.device = opts.device.empty() ? nullptr : opts.device.c_str();
        cfg.sample_rate = opts.sample_rate;
        cfg.wav_path = opts.wav_path.empty() ? nullptr : opts.wav_path.c_str();
        KjarniCapture* raw = nullptr;
        return detail::check(kjarni_capture_open(&cfg, &raw), [&] { return Capture(raw); });
    }

    /// The rate samples are delivered at.
    [[nodiscard]] std::uint32_t sample_rate() const noexcept {
        return kjarni_capture_sample_rate(handle_.get());
    }

    /// The name of the device being recorded, or the file's path.
    [[nodiscard]] std::string device_name() const {
        const char* name = kjarni_capture_device_name(handle_.get());
        return name ? name : "";
    }

    /// Reads what has been captured since the last read into `buffer`, waiting
    /// up to `timeout` for something. Gives how many samples were written, 0
    /// when nothing came in time, or `std::nullopt` once the capture has
    /// stopped or a file has played to its end and everything has been read.
    /// Fails with `KJARNI_ERROR_CODE_DEVICE_LOST` once the device has failed or
    /// gone away; samples from before that are read first.
    [[nodiscard]] Result<std::optional<std::size_t>> read(
        std::span<float> buffer,
        std::chrono::milliseconds timeout = std::chrono::milliseconds(100)) {
        std::size_t n = 0;
        auto ms = static_cast<std::uint32_t>(std::clamp<long long>(timeout.count(), 0, UINT32_MAX));
        auto code = kjarni_capture_read(handle_.get(), buffer.data(), buffer.size(), ms, &n);
        if (code == KJARNI_ERROR_CODE_TIMEOUT) return std::optional<std::size_t>(0);
        if (code == KJARNI_ERROR_CODE_STREAM_ENDED) return std::optional<std::size_t>();
        return detail::check(code, [&] { return std::optional<std::size_t>(n); });
    }

    /// Stops recording and finishes the WAV file. Samples not yet read can
    /// still be read. Fails if writing the WAV file did.
    [[nodiscard]] std::expected<void, Error> stop() {
        return detail::check(kjarni_capture_stop(handle_.get()));
    }

private:
    explicit Capture(KjarniCapture* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniCapture, kjarni_capture_free> handle_;
};

struct TranscriberOptions {
    std::string model = "whisper-small";
    /// ISO code such as "en" or "is"; empty detects it from the audio.
    std::string language;
    /// Translate the speech into English instead of transcribing it.
    bool translate = false;
    bool gpu = false;
    bool quiet = true;
    /// Times each word: segments then have `words`.
    bool word_timestamps = false;
    /// Says who speaks: each segment and word gets a `speaker`, and a segment
    /// is split where its speaker changes. Loads NVIDIA's Nemotron 3
    /// Diarization with the model (a 400 MB download on first use).
    bool speakers = false;
    /// With `speakers`, at most this many speakers: the voices heard longest
    /// are kept, and the words of the others go to whoever is heard nearest
    /// them. 0 for no limit.
    int max_speakers = 0;
    /// Text the model should expect, such as the names, places and terms in
    /// the recording, spelled as they should be written. Whisper reads it as
    /// if it were said just before the recording; Qwen3-ASR as its
    /// context. Empty for none. Kyutai takes no prompt.
    std::string prompt;
};

/// Speech to text with Whisper, Kyutai or Qwen3-ASR.
class Transcriber {
public:
    using Options = TranscriberOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Transcriber> create(const TranscriberOptions& opts = {}) {
        KjarniTranscriberConfig cfg = kjarni_transcriber_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.language = detail::or_null(opts.language);
        cfg.translate = opts.translate ? 1 : 0;
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;
        cfg.word_timestamps = opts.word_timestamps ? 1 : 0;
        cfg.speakers = opts.speakers ? 1 : 0;
        cfg.max_speakers = opts.max_speakers;
        cfg.prompt = detail::or_null(opts.prompt);

        KjarniTranscriber* raw = nullptr;
        if (auto e = detail::check(kjarni_transcriber_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Transcriber{raw};
    }

    /// Transcribes a wav, mp3, flac, ogg, oga, opus, m4a, mp4, aac, webm, weba or mkv file.
    [[nodiscard]] Result<Transcript> transcribe_file(std::string_view path) const {
        const std::string p{path};
        detail::Owning<KjarniTranscription, kjarni_transcription_free> out;
        if (auto e = detail::check(kjarni_transcriber_transcribe_file(handle_.get(), p.c_str(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return transcript(out.raw());
    }

    /// Transcribes mono samples in -1..1 at any sample rate.
    [[nodiscard]] Result<Transcript> transcribe(std::span<const float> samples,
                                                std::uint32_t sample_rate) const {
        detail::Owning<KjarniTranscription, kjarni_transcription_free> out;
        if (auto e = detail::check(kjarni_transcriber_transcribe_pcm(
                handle_.get(), samples.data(), samples.size(), sample_rate, out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return transcript(out.raw());
    }

    /// Transcribes a file as `transcribe_file(path)` does, telling `on_progress`
    /// how far it has got, on the calling thread. When `stop` is requested the
    /// call returns an error with `KJARNI_ERROR_CODE_CANCELLED`: within a token
    /// while Whisper decodes, and at the next chunk otherwise. An exception from
    /// `on_progress` stops the transcription and is rethrown.
    [[nodiscard]] Result<Transcript> transcribe_file(
        std::string_view path,
        const std::function<void(const TranscriptionProgress&)>& on_progress,
        std::stop_token stop = {}) const {
        const std::string p{path};
        return controlled(on_progress, stop, [&](auto cb, void* data, KjarniCancelToken* token,
                                                 KjarniTranscription* out) {
            return kjarni_transcriber_transcribe_file_with(handle_.get(), p.c_str(), cb, data, token, out);
        });
    }

    /// Transcribes samples as `transcribe(samples, sample_rate)` does, with
    /// progress and cancellation as for the `transcribe_file` that takes them.
    [[nodiscard]] Result<Transcript> transcribe(
        std::span<const float> samples, std::uint32_t sample_rate,
        const std::function<void(const TranscriptionProgress&)>& on_progress,
        std::stop_token stop = {}) const {
        return controlled(on_progress, stop, [&](auto cb, void* data, KjarniCancelToken* token,
                                                 KjarniTranscription* out) {
            return kjarni_transcriber_transcribe_pcm_with(handle_.get(), samples.data(), samples.size(),
                                                          sample_rate, cb, data, token, out);
        });
    }

    /// Starts transcribing audio as it is recorded, such as from a microphone:
    /// push mono samples at `sample_rate` as they arrive. A Kyutai model, such
    /// as "kyutai-stt-1b-en-fr", gives each word once, final. Whisper and
    /// Qwen3-ASR give words tentative first and final a second or more later: a
    /// push returns the newly final words, then the tentative ones, which
    /// replace the previous push's.
    [[nodiscard]] Result<LiveTranscription> live(std::uint32_t sample_rate) const {
        KjarniLiveTranscription* raw = nullptr;
        if (auto e = detail::check(kjarni_transcriber_live(handle_.get(), sample_rate, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return LiveTranscription{raw};
    }

private:
    explicit Transcriber(KjarniTranscriber* raw) noexcept : handle_(raw) {}

    /// One call's handler, the token it cancels, and the exception it threw.
    struct ProgressState {
        const std::function<void(const TranscriptionProgress&)>* handler;
        KjarniCancelToken* token;
        std::exception_ptr error;
    };

    static void on_progress(KjarniTranscriptionStage stage, std::uintptr_t current, std::uintptr_t total,
                            void* user_data) noexcept {
        auto* state = static_cast<ProgressState*>(user_data);
        if (state->error) return;
        // An exception cannot unwind through the C frames below: it is kept,
        // the work cancelled, and rethrown once the call returns.
        try {
            (*state->handler)(TranscriptionProgress{stage, current, total});
        } catch (...) {
            state->error = std::current_exception();
            kjarni_cancel_token_cancel(state->token);
        }
    }

    template <typename Call>
    Result<Transcript> controlled(const std::function<void(const TranscriptionProgress&)>& handler,
                                  std::stop_token stop, Call&& call) const {
        std::unique_ptr<KjarniCancelToken, decltype(&kjarni_cancel_token_free)> token{
            kjarni_cancel_token_new(), &kjarni_cancel_token_free};
        ProgressState state{&handler, token.get(), nullptr};
        KjarniErrorCode code;
        detail::Owning<KjarniTranscription, kjarni_transcription_free> out;
        {
            std::stop_callback on_stop{stop, [&] { kjarni_cancel_token_cancel(token.get()); }};
            code = call(handler ? &Transcriber::on_progress : nullptr, &state, token.get(), out.out());
        }
        if (state.error) std::rethrow_exception(state.error);
        if (auto e = detail::check(code); !e) return std::unexpected(e.error());
        return transcript(out.raw());
    }

    static Transcript transcript(const KjarniTranscription& raw) {
        Transcript t{raw.text ? raw.text : "", raw.language ? raw.language : "", raw.duration_secs, {}};
        t.segments.reserve(raw.len);
        const auto speaker = [](std::int32_t s) {
            return s >= 0 ? std::optional<int>{s} : std::nullopt;
        };
        for (std::size_t i = 0; i < raw.len; ++i) {
            const auto& s = raw.segments[i];
            t.segments.push_back({s.start, s.end, s.text ? s.text : "", speaker(s.speaker), {}});
        }
        for (std::size_t i = 0; i < raw.words_len; ++i) {
            const auto& w = raw.words[i];
            if (w.segment < t.segments.size()) {
                t.segments[w.segment].words.push_back(
                    {w.text ? w.text : "", w.start, w.end, speaker(w.speaker),
                     w.probability < 0 ? std::nullopt : std::optional<float>{w.probability}});
            }
        }
        return t;
    }

    detail::Handle<KjarniTranscriber, kjarni_transcriber_free> handle_;
};

// ─── Summarizer ──────────────────────────────────────────────────

struct SummarizerOptions {
    std::string model = "distilbart-cnn";
    std::string cache_dir;
    /// Summary length bounds in tokens; 0 keeps the model's defaults.
    std::size_t min_length = 0;
    std::size_t max_length = 0;
    bool gpu = false;
    bool quiet = true;
};

/// Summarizes article-length text.
class Summarizer {
public:
    using Options = SummarizerOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Summarizer> create(const SummarizerOptions& opts = {}) {
        KjarniSummarizerConfig cfg = kjarni_summarizer_config_default();
        cfg.model_name = opts.model.c_str();
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        cfg.min_length = opts.min_length;
        cfg.max_length = opts.max_length;
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniSummarizer* raw = nullptr;
        if (auto e = detail::check(kjarni_summarizer_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Summarizer{raw};
    }

    /// A summary of the text.
    [[nodiscard]] Result<std::string> summarize(std::string_view text) const {
        const std::string t{text};
        char* out = nullptr;
        if (auto e = detail::check(kjarni_summarizer_summarize(handle_.get(), t.c_str(), &out)); !e) {
            return std::unexpected(e.error());
        }
        return detail::adopt(out);
    }

private:
    explicit Summarizer(KjarniSummarizer* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniSummarizer, kjarni_summarizer_free> handle_;
};

// ─── Translator ──────────────────────────────────────────────────

struct TranslatorOptions {
    /// Empty picks by `from` and `to`: Opus-MT for English and German, French, Spanish
    /// or Chinese in either direction, otherwise flan-t5-base.
    std::string model;
    std::string cache_dir;
    /// Default languages for `translate(text)`, e.g. "en" and "de".
    std::string from;
    std::string to;
    bool gpu = false;
    bool quiet = true;
};

/// Translates text between languages.
class Translator {
public:
    using Options = TranslatorOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Translator> create(const TranslatorOptions& opts = {}) {
        KjarniTranslatorConfig cfg = kjarni_translator_config_default();
        cfg.model_name = detail::or_null(opts.model);
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        cfg.from = detail::or_null(opts.from);
        cfg.to = detail::or_null(opts.to);
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniTranslator* raw = nullptr;
        if (auto e = detail::check(kjarni_translator_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Translator{raw};
    }

    /// Translates between the default languages given at creation.
    [[nodiscard]] Result<std::string> translate(std::string_view text) const {
        return run(text, nullptr, nullptr);
    }

    /// Translates between these languages for this call, such as "en" and "de".
    [[nodiscard]] Result<std::string> translate(std::string_view text, std::string_view from,
                                                std::string_view to) const {
        const std::string f{from}, t{to};
        return run(text, f.c_str(), t.c_str());
    }

private:
    explicit Translator(KjarniTranslator* raw) noexcept : handle_(raw) {}

    [[nodiscard]] Result<std::string> run(std::string_view text, const char* from, const char* to) const {
        const std::string t{text};
        char* out = nullptr;
        if (auto e = detail::check(kjarni_translator_translate(handle_.get(), t.c_str(), from, to, &out)); !e) {
            return std::unexpected(e.error());
        }
        return detail::adopt(out);
    }

    detail::Handle<KjarniTranslator, kjarni_translator_free> handle_;
};

// ─── Pronouncer ──────────────────────────────────────────────────

struct PronouncerOptions {
    std::string model = "byt5-g2p";
    std::string cache_dir;
    /// A folder holding a ByT5 grapheme-to-phoneme model in the Hugging Face layout,
    /// used instead of `model`.
    std::string model_path;
    bool gpu = false;
    bool quiet = true;
};

/// Turns words into their pronunciation in IPA.
class Pronouncer {
public:
    using Options = PronouncerOptions;

    /// Loads the model, downloading it on first use.
    [[nodiscard]] static Result<Pronouncer> create(const PronouncerOptions& opts = {}) {
        KjarniPronouncerConfig cfg = kjarni_pronouncer_config_default();
        cfg.model_name = detail::or_null(opts.model);
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        cfg.model_path = detail::or_null(opts.model_path);
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniPronouncer* raw = nullptr;
        if (auto e = detail::check(kjarni_pronouncer_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Pronouncer{raw};
    }

    /// The pronunciation of `word` in IPA. `language` is a CharsiuG2P code such as
    /// "eng-us", "eng-uk", "ice" or "ger".
    [[nodiscard]] Result<std::string> pronounce(std::string_view word, std::string_view language) const {
        const std::string w{word}, l{language};
        char* out = nullptr;
        if (auto e = detail::check(kjarni_pronouncer_pronounce(handle_.get(), w.c_str(), l.c_str(), &out)); !e) {
            return std::unexpected(e.error());
        }
        return detail::adopt(out);
    }

    /// The pronunciation of each word, in order, all in one language.
    [[nodiscard]] Result<std::vector<std::string>> pronounce(std::span<const std::string> words,
                                                             std::string_view language) const {
        if (words.empty()) return std::vector<std::string>{};
        const std::string l{language};
        detail::CStrings ptrs{words};
        detail::Owning<KjarniStringArray, kjarni_string_array_free> out;
        if (auto e = detail::check(kjarni_pronouncer_pronounce_batch(handle_.get(), ptrs.data(), ptrs.size(),
                                                                     l.c_str(), out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        std::vector<std::string> all;
        all.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            all.emplace_back(out.raw().strings[i] ? out.raw().strings[i] : "");
        }
        return all;
    }

private:
    explicit Pronouncer(KjarniPronouncer* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniPronouncer, kjarni_pronouncer_free> handle_;
};

// ─── Diarizer ────────────────────────────────────────────────────

struct DiarizerOptions {
    /// At most this many speakers, the ones heard longest; speech the model gives
    /// to anyone else goes to the kept speaker heard nearest it. 0 for no limit.
    std::size_t max_speakers = 0;
    bool quiet = true;
};

/// One stretch of speech by one speaker.
struct SpeakerTurn {
    /// Seconds from the start of the recording.
    float start = 0;
    float end = 0;
    /// Numbered from 0 in the order speakers are first heard.
    std::size_t speaker = 0;
};

/// Who speaks when in a recording.
struct Diarization {
    /// Sorted by start time, then speaker. Turns overlap where two talk at once.
    std::vector<SpeakerTurn> turns;
    /// How many speakers are heard.
    std::size_t speakers = 0;
    /// The recording's length in seconds.
    float duration_secs = 0;

    /// The turns as RTTM, the format pyannote and the DIHARD scoring tools read:
    /// one `SPEAKER` line a turn, speakers as `speaker_1`, `speaker_2` and so on.
    [[nodiscard]] std::string to_rttm(std::string_view file_id = "audio") const {
        std::vector<KjarniSpeakerTurn> raw;
        raw.reserve(turns.size());
        for (const auto& t : turns) raw.push_back(KjarniSpeakerTurn{t.start, t.end, t.speaker});
        const KjarniDiarization d{raw.empty() ? nullptr : raw.data(), raw.size(), speakers, duration_secs};
        const std::string id{file_id};
        return detail::take_string(kjarni_diarization_to_rttm(&d, id.c_str()));
    }
};

/// Who speaks when in a recording, without a transcript, with NVIDIA's
/// Nemotron 3 Diarization.
class Diarizer {
public:
    using Options = DiarizerOptions;

    /// Loads the model, downloading it (about 400 MB) on first use.
    [[nodiscard]] static Result<Diarizer> create(const DiarizerOptions& opts = {}) {
        KjarniDiarizerConfig cfg = kjarni_diarizer_config_default();
        cfg.max_speakers = opts.max_speakers;
        cfg.quiet = opts.quiet ? 1 : 0;
        KjarniDiarizer* raw = nullptr;
        if (auto e = detail::check(kjarni_diarizer_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Diarizer{raw};
    }

    /// Who speaks when in an audio file (WAV, MP3, FLAC, OGG and others).
    [[nodiscard]] Result<Diarization> diarize_file(std::string_view path) const {
        const std::string p{path};
        detail::Owning<KjarniDiarization, kjarni_diarization_free> out;
        if (auto e = detail::check(kjarni_diarizer_diarize_file(handle_.get(), p.c_str(), out.out())); !e) {
            return std::unexpected(e.error());
        }
        return copy(out.raw());
    }

    /// Who speaks when in mono samples in -1..1 at any sample rate.
    [[nodiscard]] Result<Diarization> diarize(std::span<const float> samples, std::uint32_t sample_rate) const {
        detail::Owning<KjarniDiarization, kjarni_diarization_free> out;
        if (auto e = detail::check(kjarni_diarizer_diarize_audio(handle_.get(), samples.data(), samples.size(),
                                                                 sample_rate, out.out()));
            !e) {
            return std::unexpected(e.error());
        }
        return copy(out.raw());
    }

private:
    explicit Diarizer(KjarniDiarizer* raw) noexcept : handle_(raw) {}

    static Diarization copy(const KjarniDiarization& raw) {
        Diarization d;
        d.speakers = raw.speakers;
        d.duration_secs = raw.duration_secs;
        d.turns.reserve(raw.len);
        for (std::size_t i = 0; i < raw.len; ++i) {
            d.turns.push_back(SpeakerTurn{raw.turns[i].start, raw.turns[i].end, raw.turns[i].speaker});
        }
        return d;
    }

    detail::Handle<KjarniDiarizer, kjarni_diarizer_free> handle_;
};

// ─── Speaker ─────────────────────────────────────────────────────

struct SpeakerOptions {
    /// Null for the registry's only model, "kokoro-82m".
    std::string model;
    std::string cache_dir;
    /// A folder holding Kokoro, used instead of `model`: hexgrad/Kokoro-82M as it
    /// ships, or kjarni-ai/Kokoro-82M's layout. Text needs the English dictionaries
    /// only the latter has; phonemes do not.
    std::string model_path;
    /// The voice a call without one speaks in. Empty for "af_heart". Voices
    /// starting with `a` speak American English and `b` British; several
    /// separated by commas are mixed.
    std::string voice;
    /// How fast a call without a speed speaks: above 1 is faster. 0 or below for 1.
    float speed = 0.0f;
    /// Reads words no dictionary covers, names mostly, with byt5-g2p (a 1.2 GB
    /// download on first use).
    bool fallback = true;
    /// The seed of the noise a voice is made from; the same seed, text and voice
    /// give the same audio.
    std::uint64_t seed = 0;
    bool gpu = false;
    bool quiet = true;
};

/// What one call speaks differently from the speaker it is made with.
struct SpeakOptions {
    /// Empty for the speaker's voice; several separated by commas are mixed.
    std::string voice;
    /// Above 1 speaks faster; 0 or below is the speaker's.
    float speed = 0.0f;
};

/// Mono audio a Speaker made, in -1..1 at its sample rate.
class Speech {
public:
    explicit Speech(KjarniAudio raw) noexcept : raw_(raw) {}

    /// The samples.
    [[nodiscard]] std::span<const float> samples() const noexcept {
        return {raw_.raw().samples, raw_.raw().len};
    }
    /// Samples per second.
    [[nodiscard]] std::uint32_t sample_rate() const noexcept { return raw_.raw().sample_rate; }
    /// The number of samples.
    [[nodiscard]] std::size_t size() const noexcept { return raw_.raw().len; }

    /// Writes a mono 16-bit PCM WAV file.
    [[nodiscard]] std::expected<void, Error> write_wav(std::string_view path) const {
        const std::string p{path};
        KjarniAudio a = raw_.raw();
        return detail::check(kjarni_audio_write_wav(&a, p.c_str()));
    }

    /// The bytes of a mono 16-bit PCM WAV file.
    [[nodiscard]] Result<std::vector<std::uint8_t>> to_wav() const {
        KjarniAudio a = raw_.raw();
        std::size_t needed = 0;
        if (auto e = detail::check(kjarni_audio_to_wav(&a, nullptr, 0, &needed)); !e) {
            return std::unexpected(e.error());
        }
        std::vector<std::uint8_t> bytes(needed);
        std::size_t written = 0;
        if (auto e = detail::check(kjarni_audio_to_wav(&a, bytes.data(), bytes.size(), &written)); !e) {
            return std::unexpected(e.error());
        }
        bytes.resize(written);
        return bytes;
    }

private:
    detail::Owning<KjarniAudio, kjarni_audio_free> raw_;
};

/// Speaks text or phonemes with Kokoro.
class Speaker {
public:
    using Options = SpeakerOptions;

    /// Loads the model, downloading it (and byt5-g2p with it, when `fallback` is
    /// on) on first use.
    [[nodiscard]] static Result<Speaker> create(const SpeakerOptions& opts = {}) {
        KjarniSpeakerConfig cfg = kjarni_speaker_config_default();
        cfg.model_name = detail::or_null(opts.model);
        cfg.cache_dir = detail::or_null(opts.cache_dir);
        cfg.model_path = detail::or_null(opts.model_path);
        cfg.voice = detail::or_null(opts.voice);
        cfg.speed = opts.speed;
        cfg.fallback = opts.fallback ? 1 : 0;
        cfg.seed = opts.seed;
        cfg.device = opts.gpu ? KJARNI_DEVICE_GPU : KJARNI_DEVICE_CPU;
        cfg.quiet = opts.quiet ? 1 : 0;

        KjarniSpeaker* raw = nullptr;
        if (auto e = detail::check(kjarni_speaker_new(&cfg, &raw)); !e) {
            return std::unexpected(e.error());
        }
        return Speaker{raw};
    }

    /// English text spoken in a voice's English: American for `a…` voices,
    /// British for `b…`. Long text is spoken a few sentences at a time and joined.
    [[nodiscard]] Result<Speech> speak(std::string_view text, const SpeakOptions& opts = {}) const {
        const std::string t{text};
        KjarniAudio out{};
        auto code = run_speak(kjarni_speaker_speak, t, opts, out);
        if (code != KJARNI_ERROR_CODE_OK) {
            kjarni_audio_free(out);
            return std::unexpected(Error{code});
        }
        return Speech{out};
    }

    /// Phonemes, as `phonemes()` gives them or in another language's symbols
    /// Kokoro knows, spoken in any voice.
    [[nodiscard]] Result<Speech> speak_phonemes(std::string_view phonemes,
                                                const SpeakOptions& opts = {}) const {
        const std::string p{phonemes};
        KjarniAudio out{};
        auto code = run_speak(kjarni_speaker_speak_phonemes, p, opts, out);
        if (code != KJARNI_ERROR_CODE_OK) {
            kjarni_audio_free(out);
            return std::unexpected(Error{code});
        }
        return Speech{out};
    }

    /// English text spoken a few sentences at a time: `on_speech` gets each
    /// piece's samples as soon as they are made, on the calling thread, so
    /// playing can start before the rest is made. Returning `false` from it
    /// stops, and the call succeeds with what was made so far. Once `stop` is
    /// requested the call returns an error with `KJARNI_ERROR_CODE_CANCELLED`.
    [[nodiscard]] std::expected<void, Error> stream(
        std::string_view text, const std::function<bool(std::span<const float>, std::uint32_t)>& on_speech,
        const SpeakOptions& opts = {}, std::stop_token stop = {}) const {
        const std::string t{text};
        const std::string v{opts.voice};
        KjarniSpeakOptions copts{detail::or_null(v), opts.speed};

        std::unique_ptr<KjarniCancelToken, decltype(&kjarni_cancel_token_free)> token{
            kjarni_cancel_token_new(), &kjarni_cancel_token_free};
        StreamState state{&on_speech, nullptr};
        KjarniErrorCode code;
        {
            std::stop_callback on_stop{stop, [&] { kjarni_cancel_token_cancel(token.get()); }};
            code = kjarni_speaker_stream(handle_.get(), t.c_str(), &copts, &Speaker::on_speech, &state,
                                         token.get());
        }
        if (state.error) std::rethrow_exception(state.error);
        return detail::check(code);
    }

    /// The phonemes Kokoro reads for English `text` in a voice's English. Empty
    /// `voice` for the speaker's.
    [[nodiscard]] Result<std::string> phonemes(std::string_view text, std::string_view voice = {}) const {
        const std::string t{text}, v{voice};
        char* out = nullptr;
        if (auto e = detail::check(
                kjarni_speaker_phonemes(handle_.get(), t.c_str(), detail::or_null(v), &out));
            !e) {
            return std::unexpected(e.error());
        }
        return detail::adopt(out);
    }

    /// Read `word` as `how` says, ahead of the built-in dictionaries: phonemes
    /// between slashes, such as "/kjˈɑɹni/", or another spelling, such as
    /// "kyarnee". The word is found as dictionary words are, capitalised or not
    /// and with endings such as "'s". Phonemes with a symbol Kokoro has no
    /// sound for are an invalid config. Text can also give a pronunciation
    /// where a word is used: "[Kjarni](/kjˈɑɹni/)", or "[read](+2)" for more
    /// stress. Not while another thread uses the speaker.
    [[nodiscard]] Result<void> pronounce(std::string_view word, std::string_view how) {
        const std::string w{word}, h{how};
        return detail::check(kjarni_speaker_pronounce(handle_.get(), w.c_str(), h.c_str()));
    }

    /// `pronounce` for each word in a dictionary file: one word per line, then
    /// "/phonemes/" or another spelling; a line starting with "#" is skipped. A
    /// bad line adds none of the file's words.
    [[nodiscard]] Result<void> load_lexicon(const std::string& path) {
        return detail::check(kjarni_speaker_load_lexicon(handle_.get(), path.c_str()));
    }

    /// The speaker's voices, by name: "af_heart", "bm_george" and the rest.
    [[nodiscard]] Result<std::vector<std::string>> voices() const {
        detail::Owning<KjarniStringArray, kjarni_string_array_free> out;
        if (auto e = detail::check(kjarni_speaker_voices(handle_.get(), out.out())); !e) {
            return std::unexpected(e.error());
        }
        std::vector<std::string> all;
        all.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            all.emplace_back(out.raw().strings[i] ? out.raw().strings[i] : "");
        }
        return all;
    }

    /// Samples per second of the speaker's audio.
    [[nodiscard]] std::uint32_t sample_rate() const noexcept {
        return kjarni_speaker_sample_rate(handle_.get());
    }

private:
    explicit Speaker(KjarniSpeaker* raw) noexcept : handle_(raw) {}

    using SpeakFn = KjarniErrorCode (*)(const KjarniSpeaker*, const char*, const KjarniSpeakOptions*,
                                       KjarniAudio*);

    KjarniErrorCode run_speak(SpeakFn fn, const std::string& text, const SpeakOptions& opts,
                             KjarniAudio& out) const {
        const std::string v{opts.voice};
        KjarniSpeakOptions copts{detail::or_null(v), opts.speed};
        return fn(handle_.get(), text.c_str(), &copts, &out);
    }

    /// One `stream` call's handler and the exception it threw.
    struct StreamState {
        const std::function<bool(std::span<const float>, std::uint32_t)>* handler;
        std::exception_ptr error;
    };

    static bool on_speech(const float* samples, std::size_t len, std::uint32_t sample_rate,
                          void* user_data) noexcept {
        auto* state = static_cast<StreamState*>(user_data);
        if (state->error) return false;
        try {
            return (*state->handler)(std::span<const float>{samples, len}, sample_rate);
        } catch (...) {
            state->error = std::current_exception();
            return false;
        }
    }

    detail::Handle<KjarniSpeaker, kjarni_speaker_free> handle_;
};

#if defined(KJARNI_IMAGE_IO)
// ─── Image search ────────────────────────────────────────────────

struct ImageHit {
    std::string path;
    /// Cosine similarity; small even for good matches, so only the order matters.
    float score{};
};

struct ScanReport {
    std::size_t added{};
    /// Files that could not be decoded.
    std::size_t skipped{};
};

struct ImageIndexOptions {
    /// A CLIP model directory; empty uses clip-vit-base-32, downloaded on first use.
    std::string model_dir;
};

/// Photos searched by description, with CLIP. Not safe to share across threads
/// while adding.
class ImageIndex {
public:
    using Options = ImageIndexOptions;

    /// Loads the CLIP model, downloading it on first use.
    [[nodiscard]] static Result<ImageIndex> create(const ImageIndexOptions& opts = {}) {
        KjarniImageIndex* raw = nullptr;
        if (auto e = detail::check(kjarni_image_index_new(detail::or_null(opts.model_dir), &raw)); !e) {
            return std::unexpected(e.error());
        }
        return ImageIndex{raw};
    }

    /// Adds one image file.
    [[nodiscard]] std::expected<void, Error> add(std::string_view path) {
        const std::string p{path};
        return detail::check(kjarni_image_index_add(handle_.get(), p.c_str()));
    }

    /// Adds every JPEG and PNG under `dir`.
    [[nodiscard]] Result<ScanReport> add_directory(std::string_view dir) {
        const std::string d{dir};
        KjarniScanReport report{};
        if (auto e = detail::check(kjarni_image_index_add_directory(handle_.get(), d.c_str(), &report)); !e) {
            return std::unexpected(e.error());
        }
        return ScanReport{report.added, report.skipped};
    }

    /// The images that best match a description, best first.
    [[nodiscard]] Result<std::vector<ImageHit>> search(std::string_view query, std::size_t top_k = 10) const {
        const std::string q{query};
        detail::Owning<KjarniImageResults, kjarni_image_results_free> out;
        if (auto e = detail::check(kjarni_image_index_search(handle_.get(), q.c_str(), top_k, out.out())); !e) {
            return std::unexpected(e.error());
        }
        std::vector<ImageHit> hits;
        hits.reserve(out.raw().len);
        for (std::size_t i = 0; i < out.raw().len; ++i) {
            hits.push_back({out.raw().hits[i].path ? out.raw().hits[i].path : "", out.raw().hits[i].score});
        }
        return hits;
    }

    /// Writes the vectors (not the images) to `path`.
    [[nodiscard]] std::expected<void, Error> save(std::string_view path) const {
        const std::string p{path};
        return detail::check(kjarni_image_index_save(handle_.get(), p.c_str()));
    }

    /// Restores vectors saved by `save`; returns how many.
    [[nodiscard]] Result<std::size_t> load(std::string_view path) {
        const std::string p{path};
        std::size_t count = 0;
        if (auto e = detail::check(kjarni_image_index_load(handle_.get(), p.c_str(), &count)); !e) {
            return std::unexpected(e.error());
        }
        return count;
    }

    /// The number of images in the index.
    [[nodiscard]] std::size_t size() const noexcept { return kjarni_image_index_len(handle_.get()); }

private:
    explicit ImageIndex(KjarniImageIndex* raw) noexcept : handle_(raw) {}

    detail::Handle<KjarniImageIndex, kjarni_image_index_free> handle_;
};
#endif  // KJARNI_IMAGE_IO

/// Library version, e.g. "0.1.0".
[[nodiscard]] inline std::string_view version() noexcept {
    const char* v = kjarni_version();
    return v ? std::string_view{v} : std::string_view{};
}

// ─── Model cache ─────────────────────────────────────────────────

/// What is in the model cache, and downloads with progress, for an app that
/// fetches its models on first run rather than inside `create`.
namespace models {

/// The model `TranscriberOptions::speakers` loads to tell speakers apart.
inline constexpr std::string_view speaker_model = "nemotron-diarization";

/// How far a model download has got.
struct DownloadProgress {
    /// The file arriving.
    std::string_view file;
    /// Its bytes on disk, including any from an earlier, interrupted download.
    std::uint64_t file_done;
    /// Its size; 0 when the server does not say.
    std::uint64_t file_total;
    /// Bytes this download has fetched so far, across all its files.
    std::uint64_t done;
};

/// Whether the model `name`, such as "whisper-small", is in the model cache.
[[nodiscard]] inline Result<bool> is_downloaded(std::string_view name) {
    const std::string n{name};
    std::int32_t out = 0;
    if (auto e = detail::check(kjarni_model_is_downloaded(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return out != 0;
}

/// About how many bytes downloading `name` fetches.
[[nodiscard]] inline Result<std::uint64_t> download_bytes(std::string_view name) {
    const std::string n{name};
    std::uint64_t out = 0;
    if (auto e = detail::check(kjarni_model_download_bytes(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return out;
}

/// The model cache folder in use: the one `set_cache_dir` set, else
/// `KJARNI_CACHE_DIR`, else the platform's cache folder.
[[nodiscard]] inline Result<std::string> cache_dir() {
    char* out = nullptr;
    if (auto e = ::kjarni::detail::check(kjarni_models_cache_dir(&out)); !e) {
        return std::unexpected(e.error());
    }
    return ::kjarni::detail::take_string(out);
}

/// Makes `dir` the model cache for this process, for models created
/// afterwards; an empty `dir` goes back to `KJARNI_CACHE_DIR` and the default.
[[nodiscard]] inline std::expected<void, Error> set_cache_dir(std::string_view dir) {
    const std::string d{dir};
    return ::kjarni::detail::check(kjarni_models_set_cache_dir(d.empty() ? nullptr : d.c_str()));
}

/// Whether creating a model downloads it when it is missing (the default).
[[nodiscard]] inline bool auto_download() { return kjarni_models_auto_download() != 0; }

/// With `false`, creating a model that is not downloaded fails at once with
/// `KJARNI_ERROR_CODE_MODEL_NOT_DOWNLOADED` rather than fetching it: download
/// it first with `download`.
inline void set_auto_download(bool on) { kjarni_models_set_auto_download(on ? 1 : 0); }

/// The model's folder in the cache, whether or not it is there.
[[nodiscard]] inline Result<std::string> folder(std::string_view name) {
    const std::string n{name};
    char* out = nullptr;
    if (auto e = ::kjarni::detail::check(kjarni_model_folder(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return ::kjarni::detail::take_string(out);
}

/// The bytes in the model's folder, a partial download included.
[[nodiscard]] inline Result<std::uint64_t> bytes_on_disk(std::string_view name) {
    const std::string n{name};
    std::uint64_t out = 0;
    if (auto e = ::kjarni::detail::check(kjarni_model_bytes_on_disk(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return out;
}

/// Whether the model's folder holds an interrupted download, which the next
/// `download` resumes.
[[nodiscard]] inline Result<bool> is_partial(std::string_view name) {
    const std::string n{name};
    std::int32_t out = 0;
    if (auto e = ::kjarni::detail::check(kjarni_model_is_partial(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return out != 0;
}

/// Deletes the model from the cache, a partial download included, and says
/// whether there was anything to delete. Fails with
/// `KJARNI_ERROR_CODE_MODEL_IN_USE` while it is loaded in this process.
[[nodiscard]] inline Result<bool> remove(std::string_view name) {
    const std::string n{name};
    std::int32_t out = 0;
    if (auto e = ::kjarni::detail::check(kjarni_model_delete(n.c_str(), &out)); !e) {
        return std::unexpected(e.error());
    }
    return out != 0;
}

/// Copies a model into the cache from `folder`, for a machine with no
/// connection: config.json, the tokenizer, and model.safetensors or a sharded
/// index with every shard. Fails with `KJARNI_ERROR_CODE_INVALID_CONFIG` when
/// files are missing and `KJARNI_ERROR_CODE_MODEL_IN_USE` while it is loaded.
[[nodiscard]] inline std::expected<void, Error> import_folder(std::string_view name,
                                                               std::string_view folder) {
    const std::string n{name};
    const std::string f{folder};
    return ::kjarni::detail::check(kjarni_model_import(n.c_str(), f.c_str()));
}

namespace detail {
struct DownloadState {
    const std::function<void(const DownloadProgress&)>* handler;
    KjarniCancelToken* token;
    std::exception_ptr error;
};

inline void on_download(const char* file, std::uint64_t file_done, std::uint64_t file_total,
                        std::uint64_t done, void* user_data) noexcept {
    auto* state = static_cast<DownloadState*>(user_data);
    if (state->error) return;
    try {
        (*state->handler)(DownloadProgress{file ? file : "", file_done, file_total, done});
    } catch (...) {
        state->error = std::current_exception();
        kjarni_cancel_token_cancel(state->token);
    }
}
}  // namespace detail

/// Downloads `name` into the model cache unless it is there, resuming an
/// interrupted or cancelled download. `on_progress` is told about every
/// megabyte. A stop request ends it with `KJARNI_ERROR_CODE_CANCELLED` and
/// keeps what arrived. An exception from `on_progress` stops it and is
/// rethrown.
[[nodiscard]] inline std::expected<void, Error> download(
    std::string_view name, const std::function<void(const DownloadProgress&)>& on_progress = {},
    std::stop_token stop = {}) {
    const std::string n{name};
    std::unique_ptr<KjarniCancelToken, decltype(&kjarni_cancel_token_free)> token{
        kjarni_cancel_token_new(), &kjarni_cancel_token_free};
    detail::DownloadState state{&on_progress, token.get(), nullptr};
    KjarniErrorCode code;
    {
        std::stop_callback on_stop{stop, [&] { kjarni_cancel_token_cancel(token.get()); }};
        code = kjarni_model_download(n.c_str(), on_progress ? &detail::on_download : nullptr, &state,
                                     token.get());
    }
    if (state.error) std::rethrow_exception(state.error);
    return ::kjarni::detail::check(code);
}

}  // namespace models

}  // namespace kjarni

#endif  // KJARNI_HPP
