const std = @import("std");

const archive_option = "rich-click-ffi-static";
const include_option = "rich-click-ffi-include-dir";

pub fn build(b: *std.Build) void {
    const target = b.standardTargetOptions(.{});
    const optimize = b.standardOptimizeOption(.{});
    const include_text = b.option([]const u8, include_option, "Directory containing rich_click.h") orelse "../../ffi/include";
    const archive_text = b.option([]const u8, archive_option, "Exact target-matching rich-click-ffi static archive") orelse defaultArchive(target);
    const include_dir = absolute(b, include_text);
    const archive = absolute(b, archive_text);
    requireFile(b, b.pathJoin(&.{ include_dir, "rich_click.h" }), include_option);
    requireFile(b, archive, archive_option);

    const module = b.addModule("rich_click", .{
        .root_source_file = b.path("src/rich_click.zig"),
        .target = target,
        .optimize = optimize,
    });
    configureNative(module, include_dir, archive, target);

    const test_module = b.createModule(.{
        .root_source_file = b.path("tests/rich_click_test.zig"),
        .target = target,
        .optimize = optimize,
        .imports = &.{.{ .name = "rich_click", .module = module }},
    });
    const tests = b.addTest(.{ .name = "rich-click-zig-tests", .root_module = test_module });
    const run_tests = b.addRunArtifact(tests);
    const test_step = b.step("test", "Build and run Zig binding tests");
    test_step.dependOn(&run_tests.step);

    const demo_module = b.createModule(.{
        .root_source_file = b.path("examples/demo.zig"),
        .target = target,
        .optimize = optimize,
        .imports = &.{.{ .name = "rich_click", .module = module }},
    });
    const demo = b.addExecutable(.{ .name = "rich-click-zig-demo", .root_module = demo_module });
    const run_demo = b.addRunArtifact(demo);
    if (b.args) |args| run_demo.addArgs(args);
    const example_step = b.step("example", "Run canonical Rich Click Zig demo");
    example_step.dependOn(&run_demo.step);

    const module_check = b.addTest(.{ .name = "rich-click-zig-module-check", .root_module = module });
    const check_step = b.step("check", "Compile binding, tests, and demo");
    check_step.dependOn(&module_check.step);
    check_step.dependOn(&tests.step);
    check_step.dependOn(&demo.step);
    b.default_step.dependOn(check_step);
}

fn configureNative(module: *std.Build.Module, include_dir: []const u8, archive: []const u8, target: std.Build.ResolvedTarget) void {
    module.addIncludePath(.{ .cwd_relative = include_dir });
    module.addObjectFile(.{ .cwd_relative = archive });
    module.linkSystemLibrary("c", .{});
    switch (target.result.os.tag) {
        .linux => {
            module.linkSystemLibrary("gcc_s", .{});
            module.linkSystemLibrary("pthread", .{});
            module.linkSystemLibrary("m", .{});
            module.linkSystemLibrary("dl", .{});
        },
        else => {},
    }
}

fn defaultArchive(target: std.Build.ResolvedTarget) []const u8 {
    if (!target.query.isNative()) {
        std.debug.print("rich-click Zig: cross-target builds require -D{s}=<path>\n", .{archive_option});
        std.process.exit(1);
    }
    return if (target.result.os.tag == .windows) "../../ffi/target/release/rich_click_ffi.lib" else "../../ffi/target/release/librich_click_ffi.a";
}

fn absolute(b: *std.Build, path: []const u8) []const u8 {
    return if (std.fs.path.isAbsolute(path)) path else b.pathFromRoot(path);
}

fn requireFile(b: *std.Build, path: []const u8, option_name: []const u8) void {
    _ = b;
    if (std.fs.cwd().access(path, .{})) |_| return else |_| {
        std.debug.print("rich-click Zig: required file not found: {s}\npass -D{s}=<path>\n", .{ path, option_name });
        std.process.exit(1);
    }
}
