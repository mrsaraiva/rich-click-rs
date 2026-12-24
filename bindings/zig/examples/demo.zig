const std = @import("std");
const rich = @import("rich_click");

fn decodeHex(allocator: std.mem.Allocator, source: []const u8) ![]u8 {
    const trimmed = std.mem.trim(u8, source, " \t\r\n");
    if (trimmed.len == 0 or trimmed.len % 2 != 0) return error.InvalidHex;
    const output = try allocator.alloc(u8, trimmed.len / 2);
    errdefer allocator.free(output);
    for (output, 0..) |*byte, index| byte.* = try std.fmt.parseInt(u8, trimmed[index * 2 .. index * 2 + 2], 16);
    return output;
}

pub fn main() !void {
    var arena = std.heap.ArenaAllocator.init(std.heap.page_allocator);
    defer arena.deinit();
    const allocator = arena.allocator();
    const args = try std.process.argsAlloc(allocator);
    if (args.len != 2) return error.ExpectedSnapshotHexPath;
    const hex = try std.fs.cwd().readFileAlloc(allocator, args[1], rich.max_borrowed_bytes * 2);
    const snapshot = try decodeHex(allocator, hex);
    var input = try rich.ConfigInput.defaults();
    input.output_mode = .plain;
    var config = try rich.Config.init(input);
    defer config.deinit();
    var outcome = try rich.renderHelp(allocator, snapshot, &config);
    defer outcome.deinit(allocator);
    switch (outcome) {
        .rendered => |rendered| try std.fs.File.stdout().writeAll(rendered.bytes),
        .failure => |failure| {
            try std.fs.File.stderr().writeAll(failure.diagnostic);
            return error.RenderFailed;
        },
    }
}
