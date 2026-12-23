#include "llama.h"

#include <algorithm>
#include <cstring>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>

#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT __attribute__((visibility("default")))
#endif

// Synchronous C ABI. A positive result is a UTF-8 byte count, negative values
// identify failures. Only the caller owns the output buffer.
extern "C" EXPORT int lumi_translate(const char *path, int bits, const char *prompt,
                                    char *output, int capacity) noexcept {
    try {
        static std::once_flag init;
        std::call_once(init, [] {
            llama_log_set([](ggml_log_level, const char *, void *) {}, nullptr);
            llama_backend_init();
        });
        auto mp = llama_model_default_params();
        mp.n_gpu_layers = 0;
        std::unique_ptr<llama_model, decltype(&llama_model_free)> model(
            llama_model_load_from_file(path, mp), llama_model_free);
        if (!model) return -1;
        const auto expected = bits == 8 ? LLAMA_FTYPE_MOSTLY_Q8_0 : LLAMA_FTYPE_MOSTLY_Q4_K_M;
        if (llama_model_ftype(model.get()) != expected) return -2;

        llama_chat_message message{"user", prompt};
        const char *tmpl = llama_model_chat_template(model.get(), nullptr);
        std::vector<char> chat(std::strlen(prompt) + 4096);
        int size = llama_chat_apply_template(tmpl ? tmpl : "hunyuan-dense", &message, 1, true, chat.data(), chat.size());
        if (size <= 0 || size >= static_cast<int>(chat.size())) {
            size = llama_chat_apply_template("hunyuan-dense", &message, 1, true, chat.data(), chat.size());
        }
        if (size <= 0 || size >= static_cast<int>(chat.size())) return -1;
        const auto *vocab = llama_model_get_vocab(model.get());
        std::vector<llama_token> tokens(3072);
        int n = llama_tokenize(vocab, chat.data(), size, tokens.data(), tokens.size(), true, true);
        if (n <= 0) return -3;

        auto cp = llama_context_default_params();
        cp.n_ctx = 4096;
        cp.n_batch = 512;
        cp.n_threads = cp.n_threads_batch = std::clamp(std::thread::hardware_concurrency(), 1u, 4u);
        std::unique_ptr<llama_context, decltype(&llama_free)> ctx(
            llama_init_from_model(model.get(), cp), llama_free);
        if (!ctx) return -4;
        for (int pos = 0; pos < n; pos += 512) {
            auto batch = llama_batch_get_one(tokens.data() + pos, std::min(512, n - pos));
            if (llama_decode(ctx.get(), batch) != 0) return -4;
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
        for (int i = n; i < 4096; ++i) {
            auto token = llama_sampler_sample(sampler.get(), ctx.get(), -1);
            if (llama_vocab_is_eog(vocab, token)) return used;
            int len = llama_token_to_piece(vocab, token, output + used, capacity - used, 0, false);
            if (len < 0) return -3;
            used += len;
            if (llama_decode(ctx.get(), llama_batch_get_one(&token, 1)) != 0) return -4;
        }
        return -3;
    } catch (...) {
        return -4;
    }
}
