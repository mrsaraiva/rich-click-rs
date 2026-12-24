#include "rich_click.hpp"

#include <algorithm>
#include <cassert>
#include <cstdint>
#include <fstream>
#include <iterator>
#include <string>
#include <thread>
#include <type_traits>
#include <utility>
#include <vector>

static std::uint8_t nybble(char value) {
    if (value >= '0' && value <= '9') return static_cast<std::uint8_t>(value - '0');
    if (value >= 'a' && value <= 'f') return static_cast<std::uint8_t>(value - 'a' + 10);
    if (value >= 'A' && value <= 'F') return static_cast<std::uint8_t>(value - 'A' + 10);
    throw std::runtime_error("invalid fixture hex");
}

static std::vector<std::uint8_t> read_hex(const char *path) {
    std::ifstream stream(path);
    std::string hex((std::istreambuf_iterator<char>(stream)), std::istreambuf_iterator<char>());
    while (!hex.empty() && (hex.back() == '\n' || hex.back() == '\r')) hex.pop_back();
    assert((hex.size() % 2) == 0);
    std::vector<std::uint8_t> bytes(hex.size() / 2);
    for (std::size_t index = 0; index < hex.size(); index += 2) {
        bytes[index / 2] = static_cast<std::uint8_t>(
            (nybble(hex[index]) << 4) | nybble(hex[index + 1]));
    }
    return bytes;
}

static bool contains(const rich_click::buffer &buffer, const std::string &needle) {
    return std::search(buffer.data(), buffer.data() + buffer.size(), needle.begin(), needle.end()) !=
           buffer.data() + buffer.size();
}

int main(int argc, char **argv) {
    static_assert(!std::is_constructible_v<rich_click::config, RichClickConfig *>);
    assert(argc == 3);
    auto help = read_hex(argv[1]);
    auto error = read_hex(argv[2]);
    RichClickConfigInput input{};
    rich_click::check(rich_click_config_input_default(&input));
    input.output_mode = RICH_CLICK_OUTPUT_ANSI;
    rich_click::config config = rich_click::config::create(input);

    rich_click::rendered help_render = rich_click::render_help(help.data(), help.size(), config);
    assert(help_render.receipt.operation == RICH_CLICK_OPERATION_HELP);
    assert(contains(help_render.bytes, "--shout"));
    assert(contains(help_render.bytes, "\x1b["));
    rich_click::buffer moved = std::move(help_render.bytes);
    assert(moved.size() > 0);
    assert(help_render.bytes.size() == 0);

    rich_click::rendered error_render = rich_click::render_error(error.data(), error.size(), config);
    assert(contains(error_render.bytes, "Missing argument NAME"));

    const auto config_address = reinterpret_cast<std::uintptr_t>(config.get());
    std::vector<std::thread> threads;
    for (int index = 0; index < 4; ++index) {
        threads.emplace_back([&, config_address]() {
            RichClickBuffer raw{nullptr, 0, 0};
            RichClickRenderReceipt receipt{};
            RichClickFailure failure{};
            auto *shared = reinterpret_cast<const RichClickConfig *>(config_address);
            assert(rich_click_render_help(RichClickBytes{help.data(), help.size()}, shared,
                                          &raw, &receipt, &failure) == RICH_CLICK_OK);
            assert(receipt.output_len == raw.len);
            assert(rich_click_buffer_destroy(&raw) == RICH_CLICK_OK);
            assert(rich_click_failure_destroy(&failure) == RICH_CLICK_OK);
        });
    }
    for (auto &thread : threads) thread.join();

    input.theme = 2;
    try {
        (void)rich_click::config::create(input);
        assert(!"unsupported theme unexpectedly accepted");
    } catch (const rich_click::error &caught) {
        assert(caught.result() == RICH_CLICK_ERROR_UNSUPPORTED);
    }

    try {
        (void)rich_click::render_help(error.data(), error.size(), config);
        assert(!"wrong-kind snapshot unexpectedly rendered");
    } catch (const rich_click::error &caught) {
        assert(caught.result() == RICH_CLICK_ERROR_SNAPSHOT);
        assert(caught.domain() == RICH_CLICK_FAILURE_SNAPSHOT);
        assert(caught.field_path() == "snapshot.kind");
        assert(!caught.diagnostic().empty());
    }
    return 0;
}
