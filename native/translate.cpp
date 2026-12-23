#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
#define EXPORT __declspec(dllexport)
#else
#define EXPORT __attribute__((visibility("default")))
#endif
#include "llama.h"

#include <algorithm>
#include <cstring>
#include <memory>
#include <mutex>
#include <thread>
#include <vector>

namespace {
using Cancelled = bool (*)(const void *);
struct Session {
    Cancelled cancelled;
    const void *flag;
    std::unique_ptr<llama_model, decltype(&llama_model_free)> model{nullptr, llama_model_free};
    std::unique_ptr<llama_context, decltype(&llama_free)> ctx{nullptr, llama_free};
    bool stopped() const { return cancelled(flag); }
};
bool abort_decode(void *data) { return static_cast<Session *>(data)->stopped(); }
bool loading(float, void *data) { return !abort_decode(data); }
}

// The Rust worker keeps the flag and library alive until lumi_close. Only
// cancellation reads cross threads. A session processes one document.
extern "C" EXPORT int lumi_open(const char *path, int bits, bool large, Cancelled cancelled,
                                const void *flag, Session **out) noexcept {
    try {
        static std::once_flag init;
        std::call_once(init, [] {
            llama_log_set([](ggml_log_level, const char *, void *) {}, nullptr);
            llama_backend_init();
        });
        auto s = std::unique_ptr<Session>(new Session{cancelled, flag});
        auto mp = llama_model_default_params();
        mp.n_gpu_layers = 0;
        mp.progress_callback = loading;
        mp.progress_callback_user_data = s.get();
        s->model.reset(llama_model_load_from_file(path, mp));
        if (!s->model) return -1;
        const auto expected = bits == 8 ? LLAMA_FTYPE_MOSTLY_Q8_0 : LLAMA_FTYPE_MOSTLY_Q4_K_M;
        if (llama_model_ftype(s->model.get()) != expected) return -2;
        auto cp = llama_context_default_params();
        cp.n_ctx = 4096;
#ifdef _WIN32
        MEMORYSTATUSEX mem{};
        mem.dwLength = sizeof(mem);
        if (large && llama_model_n_ctx_train(s->model.get()) >= 8192 &&
            GlobalMemoryStatusEx(&mem) && mem.ullAvailPhys >= (8ULL << 30)) cp.n_ctx = 8192;
#endif
        cp.n_batch = 512;
        cp.n_threads = cp.n_threads_batch = std::clamp(std::thread::hardware_concurrency(), 1u, 4u);
        cp.abort_callback = abort_decode;
        cp.abort_callback_data = s.get();
        if (s->stopped()) return -5;
        s->ctx.reset(llama_init_from_model(s->model.get(), cp));
        if (!s->ctx && cp.n_ctx > 4096 && !s->stopped()) {
            cp.n_ctx = 4096;
            s->ctx.reset(llama_init_from_model(s->model.get(), cp));
        }
        if (!s->ctx) return -4;
        *out = s.release();
        return static_cast<int>(cp.n_ctx);
    } catch (...) {
        return -4;
    }
}

extern "C" EXPORT void lumi_close(Session *session) noexcept { delete session; }

// A null output requests the exact size after applying the GGUF chat template.
// -3 means retry with less text. Never emit a truncated translation as success.
extern "C" EXPORT int lumi_translate_part(Session *s, const char *prompt, char *output,
                                         int capacity) noexcept {
    try {
        if (s->stopped()) return -5;
        llama_chat_message message{"user", prompt};
        const char *tmpl = llama_model_chat_template(s->model.get(), nullptr);
        std::vector<char> chat(std::strlen(prompt) + 4096);
        int size = llama_chat_apply_template(tmpl ? tmpl : "hunyuan-dense", &message, 1, true, chat.data(), chat.size());
        if (size <= 0 || size >= static_cast<int>(chat.size())) {
            size = llama_chat_apply_template("hunyuan-dense", &message, 1, true, chat.data(), chat.size());
        }
        if (size <= 0 || size >= static_cast<int>(chat.size())) return -1;
        const auto *vocab = llama_model_get_vocab(s->model.get());
        auto *ctx = s->ctx.get();
        const int limit = static_cast<int>(llama_n_ctx(ctx));
        std::vector<llama_token> tokens(limit);
        int n = llama_tokenize(vocab, chat.data(), size, tokens.data(), limit, true, true);
        if (n == 0 || n == INT32_MIN) return -4;
        if (!output) return n < 0 ? -n : n;
        if (n < 0 || n >= limit) return -3;
        llama_memory_clear(llama_get_memory(ctx), false);
        for (int pos = 0; pos < n; pos += 512) {
            if (s->stopped()) return -5;
            auto batch = llama_batch_get_one(tokens.data() + pos, std::min(512, n - pos));
            if (llama_decode(ctx, batch) != 0) return -4;
        }
        std::unique_ptr<llama_sampler, decltype(&llama_sampler_free)> sampler(
            llama_sampler_chain_init(llama_sampler_chain_default_params()), llama_sampler_free);
        llama_sampler_chain_add(sampler.get(), llama_sampler_init_penalties(
            llama_vocab_n_tokens(vocab), 64, 1.05f, 0, 0));
        llama_sampler_chain_add(sampler.get(), llama_sampler_init_top_k(20));
        llama_sampler_chain_add(sampler.get(), llama_sampler_init_top_p(0.6f, 1));
        llama_sampler_chain_add(sampler.get(), llama_sampler_init_temp(0.7f));
        llama_sampler_chain_add(sampler.get(), llama_sampler_init_dist(LLAMA_DEFAULT_SEED));
        int used = 0;
        for (int i = n; i < limit; ++i) {
            if (s->stopped()) return -5;
            auto token = llama_sampler_sample(sampler.get(), ctx, -1);
            if (llama_vocab_is_eog(vocab, token)) return used;
            int len = llama_token_to_piece(vocab, token, output + used, capacity - used, 0, false);
            if (len < 0) return -3;
            used += len;
            if (llama_decode(ctx, llama_batch_get_one(&token, 1)) != 0) return -4;
        }
        return -3;
    } catch (...) {
        return -4;
    }
}
