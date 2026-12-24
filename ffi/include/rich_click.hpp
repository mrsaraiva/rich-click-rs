#ifndef RICH_CLICK_HPP
#define RICH_CLICK_HPP

#include "rich_click.h"

#include <cstddef>
#include <cstdint>
#include <stdexcept>
#include <string>
#include <utility>

namespace rich_click {

class config;
struct rendered;
rendered render_help(const std::uint8_t *data, std::size_t len, const config &cfg);
rendered render_error(const std::uint8_t *data, std::size_t len, const config &cfg);

class error : public std::runtime_error {
public:
    explicit error(RichClickResult result)
        : std::runtime_error("rich-click native operation failed"), result_(result) {}
    error(RichClickResult result, const RichClickFailure &failure)
        : std::runtime_error("rich-click native operation failed"), result_(result),
          domain_(failure.domain), detail_code_(failure.detail_code),
          has_snapshot_offset_(failure.has_snapshot_offset != 0),
          snapshot_offset_(failure.snapshot_offset), field_path_(copy(failure.field_path)),
          diagnostic_(copy(failure.diagnostic)) {}
    RichClickResult result() const noexcept { return result_; }
    std::uint32_t domain() const noexcept { return domain_; }
    std::uint32_t detail_code() const noexcept { return detail_code_; }
    bool has_snapshot_offset() const noexcept { return has_snapshot_offset_; }
    std::uint64_t snapshot_offset() const noexcept { return snapshot_offset_; }
    const std::string &field_path() const noexcept { return field_path_; }
    const std::string &diagnostic() const noexcept { return diagnostic_; }
private:
    static std::string copy(const RichClickBuffer &value) {
        if (value.data == nullptr || value.len == 0) return {};
        return std::string(reinterpret_cast<const char *>(value.data),
                           static_cast<std::size_t>(value.len));
    }
    RichClickResult result_;
    std::uint32_t domain_ = RICH_CLICK_FAILURE_NONE;
    std::uint32_t detail_code_ = 0;
    bool has_snapshot_offset_ = false;
    std::uint64_t snapshot_offset_ = 0;
    std::string field_path_;
    std::string diagnostic_;
};

inline void check(RichClickResult result) {
    if (result != RICH_CLICK_OK) throw error(result);
}

class buffer {
public:
    buffer() noexcept = default;
    ~buffer() { (void)rich_click_buffer_destroy(&value_); }
    buffer(const buffer &) = delete;
    buffer &operator=(const buffer &) = delete;
    buffer(buffer &&other) noexcept : value_(other.release()) {}
    buffer &operator=(buffer &&other) noexcept {
        if (this != &other) {
            (void)rich_click_buffer_destroy(&value_);
            value_ = other.release();
        }
        return *this;
    }
    const std::uint8_t *data() const noexcept { return value_.data; }
    std::size_t size() const noexcept { return static_cast<std::size_t>(value_.len); }
private:
    explicit buffer(RichClickBuffer value) noexcept : value_(value) {}
    friend rendered render_help(const std::uint8_t *, std::size_t, const config &);
    friend rendered render_error(const std::uint8_t *, std::size_t, const config &);
    RichClickBuffer release() noexcept {
        RichClickBuffer moved = value_;
        value_ = RichClickBuffer{nullptr, 0, 0};
        return moved;
    }
    RichClickBuffer value_{nullptr, 0, 0};
};

class failure {
public:
    failure() noexcept = default;
    ~failure() { (void)rich_click_failure_destroy(&value_); }
    failure(const failure &) = delete;
    failure &operator=(const failure &) = delete;
    RichClickFailure *out() noexcept { return &value_; }
    const RichClickFailure &get() const noexcept { return value_; }
    std::uint32_t domain() const noexcept { return value_.domain; }
private:
    RichClickFailure value_{};
};

class config {
public:
    config() noexcept = default;
    ~config() { (void)rich_click_config_destroy(&value_); }
    config(const config &) = delete;
    config &operator=(const config &) = delete;
    config(config &&other) noexcept : value_(std::exchange(other.value_, nullptr)) {}
    config &operator=(config &&other) noexcept {
        if (this != &other) {
            (void)rich_click_config_destroy(&value_);
            value_ = std::exchange(other.value_, nullptr);
        }
        return *this;
    }
    const RichClickConfig *get() const noexcept { return value_; }
    static config create(const RichClickConfigInput &input) {
        RichClickConfigBuilder *builder = nullptr;
        check(rich_click_config_builder_new(&builder));
        try {
            check(rich_click_config_builder_apply(builder, &input));
            RichClickConfig *result = nullptr;
            check(rich_click_config_builder_finish(&builder, &result));
            return config(result);
        } catch (...) {
            (void)rich_click_config_builder_destroy(&builder);
            throw;
        }
    }
private:
    explicit config(RichClickConfig *value) noexcept : value_(value) {}
    RichClickConfig *value_ = nullptr;
};

struct rendered {
    buffer bytes;
    RichClickRenderReceipt receipt{};
};

inline rendered render_help(const std::uint8_t *data, std::size_t len, const config &cfg) {
    RichClickBuffer raw{nullptr, 0, 0};
    RichClickRenderReceipt receipt{};
    failure detail;
    RichClickResult result = rich_click_render_help(
        RichClickBytes{data, static_cast<std::uint64_t>(len)}, cfg.get(), &raw, &receipt,
        detail.out());
    if (result != RICH_CLICK_OK) throw error(result, detail.get());
    return rendered{buffer(raw), receipt};
}

inline rendered render_error(const std::uint8_t *data, std::size_t len, const config &cfg) {
    RichClickBuffer raw{nullptr, 0, 0};
    RichClickRenderReceipt receipt{};
    failure detail;
    RichClickResult result = rich_click_render_error(
        RichClickBytes{data, static_cast<std::uint64_t>(len)}, cfg.get(), &raw, &receipt,
        detail.out());
    if (result != RICH_CLICK_OK) throw error(result, detail.get());
    return rendered{buffer(raw), receipt};
}

} // namespace rich_click

#endif
