const std = @import("std");
const rich = @import("rich_click");

fn decodeHex(allocator: std.mem.Allocator, source: []const u8) ![]u8 {
    const trimmed = std.mem.trim(u8, source, " \t\r\n");
    if (trimmed.len == 0 or trimmed.len % 2 != 0) return error.InvalidHex;
    const output = try allocator.alloc(u8, trimmed.len / 2);
    errdefer allocator.free(output);
    for (output, 0..) |*byte, index| {
        byte.* = try std.fmt.parseInt(u8, trimmed[index * 2 .. index * 2 + 2], 16);
    }
    return output;
}

fn loadFixture(allocator: std.mem.Allocator, name: []const u8) ![]u8 {
    const path = try std.fmt.allocPrint(allocator, "snapshot-renderer/tests/fixtures/{s}.hex", .{name});
    defer allocator.free(path);
    const encoded = try std.fs.cwd().readFileAlloc(allocator, path, 16 * 1024);
    defer allocator.free(encoded);
    return decodeHex(allocator, encoded);
}

fn expectRendered(outcome: *rich.RenderOutcome) !*rich.Rendered {
    return switch (outcome.*) {
        .rendered => |*rendered| rendered,
        .failure => error.UnexpectedNativeFailure,
    };
}

test "ABI metadata, defaults, plain help, ANSI error, and copied ownership" {
    try rich.ensureAbi();
    try std.testing.expectError(error.NullArgument, rich.check(rich.raw.RICH_CLICK_ERROR_NULL_ARGUMENT));
    try std.testing.expectError(error.AbiMismatch, rich.check(0xffff_ffff));

    const allocator = std.testing.allocator;
    const help = try loadFixture(allocator, "canonical_help");
    defer allocator.free(help);
    const err_snapshot = try loadFixture(allocator, "canonical_error");
    defer allocator.free(err_snapshot);

    var plain_input = try rich.ConfigInput.defaults();
    plain_input.output_mode = .plain;
    var plain = try rich.Config.init(plain_input);
    defer plain.deinit();
    var help_outcome = try rich.renderHelp(allocator, help, &plain);
    defer help_outcome.deinit(allocator);
    const rendered_help = try expectRendered(&help_outcome);
    try std.testing.expectEqual(rich.Operation.help, rendered_help.receipt.operation);
    try std.testing.expectEqual(rich.OutputMode.plain, rendered_help.receipt.output_mode);
    try std.testing.expectEqual(rendered_help.bytes.len, rendered_help.receipt.output_len);
    try std.testing.expect(std.mem.indexOf(u8, rendered_help.bytes, "bindings-core") != null);
    try std.testing.expect(std.mem.indexOf(u8, rendered_help.bytes, "--shout") != null);
    try std.testing.expect(std.mem.indexOf(u8, rendered_help.bytes, "\x1b[") == null);
    @memset(help, 0);
    try std.testing.expect(std.mem.indexOf(u8, rendered_help.bytes, "bindings-core") != null);

    var ansi_input = try rich.ConfigInput.defaults();
    ansi_input.output_mode = .ansi;
    var ansi = try rich.Config.init(ansi_input);
    defer ansi.deinit();
    var error_outcome = try rich.renderError(allocator, err_snapshot, &ansi);
    defer error_outcome.deinit(allocator);
    const rendered_error = try expectRendered(&error_outcome);
    try std.testing.expectEqual(rich.Operation.error_snapshot, rendered_error.receipt.operation);
    try std.testing.expect(std.mem.indexOf(u8, rendered_error.bytes, "Missing argument NAME") != null);
    try std.testing.expect(std.mem.indexOf(u8, rendered_error.bytes, "\x1b[") != null);

    plain.deinit();
    ansi.deinit();
}

test "structured snapshot failure is copied and owner cleanup is idempotent" {
    const allocator = std.testing.allocator;
    const error_snapshot = try loadFixture(allocator, "canonical_error");
    defer allocator.free(error_snapshot);
    const input = try rich.ConfigInput.defaults();
    var config = try rich.Config.init(input);
    defer config.deinit();

    var outcome = try rich.renderHelp(allocator, error_snapshot, &config);
    defer outcome.deinit(allocator);
    switch (outcome) {
        .rendered => return error.UnexpectedRenderSuccess,
        .failure => |failure| {
            try std.testing.expectEqual(@as(u32, rich.raw.RICH_CLICK_ERROR_SNAPSHOT), failure.result);
            try std.testing.expectEqual(rich.FailureDomain.snapshot, failure.domain);
            try std.testing.expectEqualStrings("snapshot.kind", failure.field_path);
            try std.testing.expect(failure.diagnostic.len > 0);
        },
    }
    outcome.deinit(allocator);
    config.deinit();
    try std.testing.expectError(error.InvalidState, rich.renderHelp(allocator, error_snapshot, &config));
}

test "native malformed buffer and failure receipts are rejected without neutralization" {
    const allocator = std.testing.allocator;
    const help = try loadFixture(allocator, "canonical_help");
    defer allocator.free(help);
    const input = try rich.ConfigInput.defaults();
    var config = try rich.Config.init(input);
    defer config.deinit();

    var output: rich.raw.RichClickBuffer = std.mem.zeroes(rich.raw.RichClickBuffer);
    var receipt: rich.raw.RichClickRenderReceipt = std.mem.zeroes(rich.raw.RichClickRenderReceipt);
    var failure: rich.raw.RichClickFailure = std.mem.zeroes(rich.raw.RichClickFailure);
    const bytes = rich.raw.RichClickBytes{ .data = help.ptr, .len = help.len };
    try rich.check(rich.raw.rich_click_render_help(bytes, config.handle, &output, &receipt, &failure));
    const real_output_receipt = output.receipt;
    output.receipt ^= 0xffff_ffff_ffff_ffff;
    try std.testing.expectError(error.InvalidState, rich.check(rich.raw.rich_click_buffer_destroy(&output)));
    try std.testing.expect(output.data != null);
    output.receipt = real_output_receipt;
    try rich.check(rich.raw.rich_click_buffer_destroy(&output));
    try rich.check(rich.raw.rich_click_buffer_destroy(&output));
    try rich.check(rich.raw.rich_click_failure_destroy(&failure));

    try std.testing.expectEqual(@as(u32, rich.raw.RICH_CLICK_ERROR_SNAPSHOT), rich.raw.rich_click_render_help(
        rich.raw.RichClickBytes{ .data = null, .len = 0 },
        config.handle,
        &output,
        &receipt,
        &failure,
    ));
    if (failure.diagnostic.receipt != 0) {
        const original = failure.diagnostic.receipt;
        failure.diagnostic.receipt ^= 0xffff_ffff_ffff_ffff;
        try std.testing.expectError(error.InvalidState, rich.check(rich.raw.rich_click_failure_destroy(&failure)));
        try std.testing.expect(failure.diagnostic.data != null);
        failure.diagnostic.receipt = original;
    }
    try rich.check(rich.raw.rich_click_failure_destroy(&failure));
}

const ThreadCase = struct {
    config: *const rich.Config,
    snapshot: []const u8,
    failed: *std.atomic.Value(bool),

    fn run(self: ThreadCase) void {
        var outcome = rich.renderHelp(std.heap.page_allocator, self.snapshot, self.config) catch {
            self.failed.store(true, .release);
            return;
        };
        defer outcome.deinit(std.heap.page_allocator);
        switch (outcome) {
            .rendered => |rendered| if (std.mem.indexOf(u8, rendered.bytes, "--shout") == null) self.failed.store(true, .release),
            .failure => self.failed.store(true, .release),
        }
    }
};

test "one immutable config supports concurrent renders" {
    const allocator = std.testing.allocator;
    const help = try loadFixture(allocator, "canonical_help");
    defer allocator.free(help);
    const input = try rich.ConfigInput.defaults();
    var config = try rich.Config.init(input);
    defer config.deinit();
    var failed = std.atomic.Value(bool).init(false);
    var threads: [4]std.Thread = undefined;
    for (&threads) |*thread| thread.* = try std.Thread.spawn(.{}, ThreadCase.run, .{ThreadCase{ .config = &config, .snapshot = help, .failed = &failed }});
    for (&threads) |*thread| thread.join();
    try std.testing.expect(!failed.load(.acquire));
}

test "bounded configuration failures remain structured" {
    const allocator = std.testing.allocator;
    const help = try loadFixture(allocator, "canonical_help");
    defer allocator.free(help);
    var input = try rich.ConfigInput.defaults();
    input.max_output_bytes = 1;
    var config = try rich.Config.init(input);
    defer config.deinit();
    var outcome = try rich.renderHelp(allocator, help, &config);
    defer outcome.deinit(allocator);
    switch (outcome) {
        .rendered => return error.UnexpectedRenderSuccess,
        .failure => |failure| {
            try std.testing.expectEqual(@as(u32, rich.raw.RICH_CLICK_ERROR_LIMIT_EXCEEDED), failure.result);
            try std.testing.expect(failure.domain == .render or failure.domain == .config);
        },
    }
}
