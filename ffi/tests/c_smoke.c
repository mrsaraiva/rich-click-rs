#include "rich_click.h"

#include <assert.h>
#include <stddef.h>
#include <stdalign.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint8_t nybble(char value) {
    if (value >= '0' && value <= '9') return (uint8_t)(value - '0');
    if (value >= 'a' && value <= 'f') return (uint8_t)(value - 'a' + 10);
    if (value >= 'A' && value <= 'F') return (uint8_t)(value - 'A' + 10);
    assert(!"invalid fixture hex");
    return 0;
}

static uint8_t *read_hex(const char *path, size_t *out_len) {
    FILE *file = fopen(path, "rb");
    assert(file != NULL);
    assert(fseek(file, 0, SEEK_END) == 0);
    long size = ftell(file);
    assert(size > 0);
    rewind(file);
    char *hex = (char *)malloc((size_t)size + 1);
    assert(hex != NULL);
    size_t read = fread(hex, 1, (size_t)size, file);
    assert(fclose(file) == 0);
    while (read > 0 && (hex[read - 1] == '\n' || hex[read - 1] == '\r')) --read;
    assert((read % 2) == 0);
    uint8_t *bytes = (uint8_t *)malloc(read / 2);
    assert(bytes != NULL);
    for (size_t index = 0; index < read; index += 2) {
        bytes[index / 2] = (uint8_t)((nybble(hex[index]) << 4) | nybble(hex[index + 1]));
    }
    free(hex);
    *out_len = read / 2;
    return bytes;
}

static int contains(const uint8_t *haystack, size_t haystack_len, const char *needle) {
    size_t needle_len = strlen(needle);
    if (needle_len > haystack_len) return 0;
    for (size_t offset = 0; offset <= haystack_len - needle_len; ++offset) {
        if (memcmp(haystack + offset, needle, needle_len) == 0) return 1;
    }
    return 0;
}

static RichClickConfig *make_config(uint32_t output_mode) {
    RichClickConfigInput input;
    assert(rich_click_config_input_default(&input) == RICH_CLICK_OK);
    input.output_mode = output_mode;
    RichClickConfigBuilder *builder = NULL;
    assert(rich_click_config_builder_new(&builder) == RICH_CLICK_OK);
    assert(rich_click_config_builder_apply(builder, &input) == RICH_CLICK_OK);
    RichClickConfig *config = NULL;
    assert(rich_click_config_builder_finish(&builder, &config) == RICH_CLICK_OK);
    assert(builder == NULL);
    assert(config != NULL);
    return config;
}

static void assert_layout(void) {
    RichClickAbiVersion version = {0};
    RichClickAbiLayout layout = {0};
    assert(rich_click_abi_version(&version) == RICH_CLICK_OK);
    assert(rich_click_abi_layout(&layout) == RICH_CLICK_OK);
    assert(version.abi_major == RICH_CLICK_ABI_MAJOR);
    assert(version.feature_flags & RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES);
    assert(layout.struct_size == sizeof(RichClickAbiLayout));
    assert(layout.struct_align == alignof(RichClickAbiLayout));
    assert(layout.bytes_size == sizeof(RichClickBytes));
    assert(layout.bytes_align == alignof(RichClickBytes));
    assert(layout.buffer_size == sizeof(RichClickBuffer));
    assert(layout.buffer_align == alignof(RichClickBuffer));
    assert(layout.failure_size == sizeof(RichClickFailure));
    assert(layout.receipt_size == sizeof(RichClickRenderReceipt));
    assert(layout.config_input_size == sizeof(RichClickConfigInput));
    assert(layout.bytes_data_offset == offsetof(RichClickBytes, data));
    assert(layout.bytes_len_offset == offsetof(RichClickBytes, len));
    assert(layout.buffer_data_offset == offsetof(RichClickBuffer, data));
    assert(layout.buffer_len_offset == offsetof(RichClickBuffer, len));
    assert(layout.buffer_receipt_offset == offsetof(RichClickBuffer, receipt));
    assert(layout.failure_domain_offset == offsetof(RichClickFailure, domain));
    assert(layout.failure_diagnostic_offset == offsetof(RichClickFailure, diagnostic));
    assert(layout.receipt_output_len_offset == offsetof(RichClickRenderReceipt, output_len));
    for (size_t i = 0; i < 4; ++i) assert(layout.reserved[i] == 0);
}

int main(int argc, char **argv) {
    assert(argc == 3);
    assert_layout();

    RichClickConfigInput unsupported;
    assert(rich_click_config_input_default(&unsupported) == RICH_CLICK_OK);
    unsupported.theme = 999;
    RichClickConfigBuilder *unsupported_builder = NULL;
    assert(rich_click_config_builder_new(&unsupported_builder) == RICH_CLICK_OK);
    assert(rich_click_config_builder_apply(unsupported_builder, &unsupported) ==
           RICH_CLICK_ERROR_UNSUPPORTED);
    assert(rich_click_config_builder_destroy(&unsupported_builder) == RICH_CLICK_OK);

    RichClickBuffer neutral_probe = {(uint8_t *)(uintptr_t)1, UINT64_MAX, UINT64_MAX};
    RichClickRenderReceipt receipt_probe;
    memset(&receipt_probe, 0xff, sizeof(receipt_probe));
    RichClickFailure failure_probe;
    memset(&failure_probe, 0xff, sizeof(failure_probe));
    assert(rich_click_render_help((RichClickBytes){NULL, 0}, NULL, &neutral_probe,
                                  &receipt_probe, &failure_probe) ==
           RICH_CLICK_ERROR_NULL_ARGUMENT);
    assert(neutral_probe.data == NULL && neutral_probe.len == 0 && neutral_probe.receipt == 0);
    assert(receipt_probe.output_len == 0 && receipt_probe.operation == 0);
    assert(failure_probe.struct_size == sizeof(RichClickFailure));
    assert(failure_probe.domain == RICH_CLICK_FAILURE_ARGUMENT);

    size_t help_len = 0;
    uint8_t *help = read_hex(argv[1], &help_len);
    RichClickConfig *plain_config = make_config(RICH_CLICK_OUTPUT_PLAIN);
    RichClickBuffer output = {NULL, 0, 0};
    RichClickRenderReceipt receipt = {0};
    RichClickFailure failure = {0};
    assert(rich_click_render_help((RichClickBytes){help, help_len}, plain_config,
                                  &output, &receipt, &failure) == RICH_CLICK_OK);
    assert(receipt.operation == RICH_CLICK_OPERATION_HELP);
    assert(receipt.output_mode == RICH_CLICK_OUTPUT_PLAIN);
    assert(receipt.output_len == output.len);
    assert(contains(output.data, (size_t)output.len, "--shout"));
    assert(!contains(output.data, (size_t)output.len, "\x1b["));
    memset(help, 0, help_len);
    assert(contains(output.data, (size_t)output.len, "bindings-core"));

    uint64_t valid_receipt = output.receipt;
    output.receipt ^= UINT64_MAX;
    assert(rich_click_buffer_destroy(&output) == RICH_CLICK_ERROR_INVALID_STATE);
    assert(output.data != NULL);
    output.receipt = valid_receipt;
    assert(rich_click_buffer_destroy(&output) == RICH_CLICK_OK);
    assert(rich_click_buffer_destroy(&output) == RICH_CLICK_OK);
    assert(rich_click_failure_destroy(&failure) == RICH_CLICK_OK);
    assert(rich_click_config_destroy(&plain_config) == RICH_CLICK_OK);
    free(help);

    size_t error_len = 0;
    uint8_t *error = read_hex(argv[2], &error_len);
    RichClickConfig *ansi_config = make_config(RICH_CLICK_OUTPUT_ANSI);
    assert(rich_click_render_error((RichClickBytes){error, error_len}, ansi_config,
                                   &output, &receipt, &failure) == RICH_CLICK_OK);
    assert(contains(output.data, (size_t)output.len, "Missing argument NAME"));
    assert(contains(output.data, (size_t)output.len, "\x1b["));
    assert(rich_click_buffer_destroy(&output) == RICH_CLICK_OK);
    assert(rich_click_failure_destroy(&failure) == RICH_CLICK_OK);

    assert(rich_click_render_help((RichClickBytes){error, error_len}, ansi_config,
                                  &output, &receipt, &failure) == RICH_CLICK_ERROR_SNAPSHOT);
    assert(output.data == NULL && receipt.operation == 0);
    assert(failure.domain == RICH_CLICK_FAILURE_SNAPSHOT);
    assert(rich_click_failure_destroy(&failure) == RICH_CLICK_OK);
    assert(rich_click_config_destroy(&ansi_config) == RICH_CLICK_OK);
    free(error);
    return 0;
}
