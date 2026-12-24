const std = @import("std");
const abi = @import("abi.zig");

pub const raw = abi.raw;
pub const max_borrowed_bytes: usize = raw.RICH_CLICK_MAX_BORROWED_BYTES;

pub const Error = error{
    NullArgument,
    InvalidArgument,
    InvalidConfig,
    Snapshot,
    UnsupportedSnapshotVersion,
    UnsupportedSnapshotFeature,
    LimitExceeded,
    Render,
    NativePanic,
    Unsupported,
    InvalidState,
    AbiMismatch,
    OutOfMemory,
};

pub const OutputMode = enum(u32) { plain = raw.RICH_CLICK_OUTPUT_PLAIN, ansi = raw.RICH_CLICK_OUTPUT_ANSI };
pub const AnsiColor = enum(u32) {
    standard = raw.RICH_CLICK_ANSI_STANDARD,
    eight_bit = raw.RICH_CLICK_ANSI_EIGHT_BIT,
    true_color = raw.RICH_CLICK_ANSI_TRUE_COLOR,
};
pub const Operation = enum(u32) { help = raw.RICH_CLICK_OPERATION_HELP, error_snapshot = raw.RICH_CLICK_OPERATION_ERROR };
pub const FailureDomain = enum(u32) {
    none = raw.RICH_CLICK_FAILURE_NONE,
    argument = raw.RICH_CLICK_FAILURE_ARGUMENT,
    config = raw.RICH_CLICK_FAILURE_CONFIG,
    snapshot = raw.RICH_CLICK_FAILURE_SNAPSHOT,
    render = raw.RICH_CLICK_FAILURE_RENDER,
    panic = raw.RICH_CLICK_FAILURE_PANIC,
};

pub const ConfigInput = struct {
    width: u32,
    height: u32,
    output_mode: OutputMode,
    ansi_color: AnsiColor,
    max_output_bytes: u64,
    max_total_bytes: u64,
    max_records: u64,
    max_fields_per_record: u64,
    max_vector_elements: u64,
    max_string_bytes: u64,
    max_record_depth: u64,

    pub fn defaults() Error!ConfigInput {
        try ensureAbi();
        var input: raw.RichClickConfigInput = std.mem.zeroes(raw.RichClickConfigInput);
        try check(raw.rich_click_config_input_default(&input));
        return fromNativeConfig(input);
    }

    fn native(self: ConfigInput) raw.RichClickConfigInput {
        return .{
            .struct_size = @sizeOf(raw.RichClickConfigInput),
            .width = self.width,
            .height = self.height,
            .output_mode = @intFromEnum(self.output_mode),
            .ansi_color = @intFromEnum(self.ansi_color),
            .theme = raw.RICH_CLICK_THEME_RENDERER_DEFAULT,
            .reserved_u32 = .{ 0, 0 },
            .max_output_bytes = self.max_output_bytes,
            .max_total_bytes = self.max_total_bytes,
            .max_records = self.max_records,
            .max_fields_per_record = self.max_fields_per_record,
            .max_vector_elements = self.max_vector_elements,
            .max_string_bytes = self.max_string_bytes,
            .max_record_depth = self.max_record_depth,
            .reserved = .{ 0, 0, 0, 0 },
        };
    }
};

fn fromNativeConfig(input: raw.RichClickConfigInput) Error!ConfigInput {
    if (input.theme != raw.RICH_CLICK_THEME_RENDERER_DEFAULT) return error.AbiMismatch;
    return .{
        .width = input.width,
        .height = input.height,
        .output_mode = std.meta.intToEnum(OutputMode, input.output_mode) catch return error.AbiMismatch,
        .ansi_color = std.meta.intToEnum(AnsiColor, input.ansi_color) catch return error.AbiMismatch,
        .max_output_bytes = input.max_output_bytes,
        .max_total_bytes = input.max_total_bytes,
        .max_records = input.max_records,
        .max_fields_per_record = input.max_fields_per_record,
        .max_vector_elements = input.max_vector_elements,
        .max_string_bytes = input.max_string_bytes,
        .max_record_depth = input.max_record_depth,
    };
}

pub const Config = struct {
    handle: ?*raw.RichClickConfig,
    output_mode: OutputMode,

    pub fn init(input: ConfigInput) Error!Config {
        try ensureAbi();
        var builder: ?*raw.RichClickConfigBuilder = null;
        try check(raw.rich_click_config_builder_new(&builder));
        errdefer _ = raw.rich_click_config_builder_destroy(&builder);
        var native = input.native();
        try check(raw.rich_click_config_builder_apply(builder, &native));
        var output: ?*raw.RichClickConfig = null;
        try check(raw.rich_click_config_builder_finish(&builder, &output));
        return .{ .handle = output orelse return error.AbiMismatch, .output_mode = input.output_mode };
    }

    pub fn deinit(self: *Config) void {
        _ = raw.rich_click_config_destroy(&self.handle);
    }
};

pub const Receipt = struct {
    operation: Operation,
    output_mode: OutputMode,
    input_sha256: [32]u8,
    output_len: u64,
    config_fingerprint: u64,
};

pub const Failure = struct {
    result: u32,
    domain: FailureDomain,
    detail_code: u32,
    snapshot_offset: ?u64,
    field_path: []u8,
    diagnostic: []u8,

    pub fn deinit(self: *Failure, allocator: std.mem.Allocator) void {
        allocator.free(self.field_path);
        allocator.free(self.diagnostic);
        self.field_path = &.{};
        self.diagnostic = &.{};
    }
};

pub const Rendered = struct {
    bytes: []u8,
    receipt: Receipt,

    pub fn deinit(self: *Rendered, allocator: std.mem.Allocator) void {
        allocator.free(self.bytes);
        self.bytes = &.{};
    }
};

pub const RenderOutcome = union(enum) {
    rendered: Rendered,
    failure: Failure,

    pub fn deinit(self: *RenderOutcome, allocator: std.mem.Allocator) void {
        switch (self.*) {
            .rendered => |*value| value.deinit(allocator),
            .failure => |*value| value.deinit(allocator),
        }
    }
};

pub fn check(result: u32) Error!void {
    return switch (result) {
        raw.RICH_CLICK_OK => {},
        raw.RICH_CLICK_ERROR_NULL_ARGUMENT => error.NullArgument,
        raw.RICH_CLICK_ERROR_INVALID_ARGUMENT => error.InvalidArgument,
        raw.RICH_CLICK_ERROR_INVALID_CONFIG => error.InvalidConfig,
        raw.RICH_CLICK_ERROR_SNAPSHOT => error.Snapshot,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION => error.UnsupportedSnapshotVersion,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE => error.UnsupportedSnapshotFeature,
        raw.RICH_CLICK_ERROR_LIMIT_EXCEEDED => error.LimitExceeded,
        raw.RICH_CLICK_ERROR_RENDER => error.Render,
        raw.RICH_CLICK_ERROR_PANIC => error.NativePanic,
        raw.RICH_CLICK_ERROR_UNSUPPORTED => error.Unsupported,
        raw.RICH_CLICK_ERROR_INVALID_STATE => error.InvalidState,
        else => error.AbiMismatch,
    };
}

pub fn ensureAbi() Error!void {
    var version: raw.RichClickAbiVersion = std.mem.zeroes(raw.RichClickAbiVersion);
    try check(raw.rich_click_abi_version(&version));
    const features = raw.RICH_CLICK_FEATURE_OWNED_BUFFERS |
        raw.RICH_CLICK_FEATURE_CONFIG_BUILDER |
        raw.RICH_CLICK_FEATURE_RENDER_HELP |
        raw.RICH_CLICK_FEATURE_RENDER_ERROR |
        raw.RICH_CLICK_FEATURE_PLAIN_OUTPUT |
        raw.RICH_CLICK_FEATURE_ANSI_OUTPUT |
        raw.RICH_CLICK_FEATURE_STRUCTURED_FAILURES |
        raw.RICH_CLICK_FEATURE_CONCURRENT_CONFIG |
        raw.RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES;
    if (version.abi_major != raw.RICH_CLICK_ABI_MAJOR or version.abi_minor != raw.RICH_CLICK_ABI_MINOR or
        version.snapshot_major != raw.RICH_CLICK_SNAPSHOT_MAJOR or version.snapshot_minor != raw.RICH_CLICK_SNAPSHOT_MINOR or
        version.feature_flags != features) return error.AbiMismatch;

    var layout: raw.RichClickAbiLayout = std.mem.zeroes(raw.RichClickAbiLayout);
    try check(raw.rich_click_abi_layout(&layout));
    try validateLayout(layout);
}

fn u32Size(comptime T: type) u32 {
    return @intCast(@sizeOf(T));
}
fn u32Align(comptime T: type) u32 {
    return @intCast(@alignOf(T));
}
fn u32Offset(comptime T: type, comptime field: []const u8) u32 {
    return @intCast(@offsetOf(T, field));
}

fn validateLayout(value: raw.RichClickAbiLayout) Error!void {
    if (value.struct_size != u32Size(raw.RichClickAbiLayout) or value.struct_align != u32Align(raw.RichClickAbiLayout) or
        value.result_size != u32Size(raw.RichClickResult) or value.result_align != u32Align(raw.RichClickResult) or
        value.abi_version_size != u32Size(raw.RichClickAbiVersion) or value.abi_version_align != u32Align(raw.RichClickAbiVersion) or
        value.bytes_size != u32Size(raw.RichClickBytes) or value.bytes_align != u32Align(raw.RichClickBytes) or
        value.buffer_size != u32Size(raw.RichClickBuffer) or value.buffer_align != u32Align(raw.RichClickBuffer) or
        value.failure_size != u32Size(raw.RichClickFailure) or value.failure_align != u32Align(raw.RichClickFailure) or
        value.receipt_size != u32Size(raw.RichClickRenderReceipt) or value.receipt_align != u32Align(raw.RichClickRenderReceipt) or
        value.config_input_size != u32Size(raw.RichClickConfigInput) or value.config_input_align != u32Align(raw.RichClickConfigInput) or
        value.bytes_data_offset != u32Offset(raw.RichClickBytes, "data") or value.bytes_len_offset != u32Offset(raw.RichClickBytes, "len") or
        value.buffer_data_offset != u32Offset(raw.RichClickBuffer, "data") or value.buffer_len_offset != u32Offset(raw.RichClickBuffer, "len") or
        value.buffer_receipt_offset != u32Offset(raw.RichClickBuffer, "receipt") or
        value.failure_domain_offset != u32Offset(raw.RichClickFailure, "domain") or
        value.failure_detail_code_offset != u32Offset(raw.RichClickFailure, "detail_code") or
        value.failure_snapshot_offset_offset != u32Offset(raw.RichClickFailure, "snapshot_offset") or
        value.failure_field_path_offset != u32Offset(raw.RichClickFailure, "field_path") or
        value.failure_diagnostic_offset != u32Offset(raw.RichClickFailure, "diagnostic") or
        value.receipt_input_sha256_offset != u32Offset(raw.RichClickRenderReceipt, "input_sha256") or
        value.receipt_output_len_offset != u32Offset(raw.RichClickRenderReceipt, "output_len") or
        value.config_input_max_output_bytes_offset != u32Offset(raw.RichClickConfigInput, "max_output_bytes")) return error.AbiMismatch;
    for (value.reserved) |reserved| if (reserved != 0) return error.AbiMismatch;
}

pub fn renderHelp(allocator: std.mem.Allocator, snapshot: []const u8, config: *const Config) Error!RenderOutcome {
    return render(allocator, .help, snapshot, config);
}

pub fn renderError(allocator: std.mem.Allocator, snapshot: []const u8, config: *const Config) Error!RenderOutcome {
    return render(allocator, .error_snapshot, snapshot, config);
}

fn render(allocator: std.mem.Allocator, operation: Operation, snapshot: []const u8, config: *const Config) Error!RenderOutcome {
    const handle = config.handle orelse return error.InvalidState;
    var output: raw.RichClickBuffer = std.mem.zeroes(raw.RichClickBuffer);
    var receipt: raw.RichClickRenderReceipt = std.mem.zeroes(raw.RichClickRenderReceipt);
    var failure: raw.RichClickFailure = std.mem.zeroes(raw.RichClickFailure);
    const bytes = raw.RichClickBytes{ .data = if (snapshot.len == 0) null else snapshot.ptr, .len = snapshot.len };
    const code = switch (operation) {
        .help => raw.rich_click_render_help(bytes, handle, &output, &receipt, &failure),
        .error_snapshot => raw.rich_click_render_error(bytes, handle, &output, &receipt, &failure),
    };
    if (code == raw.RICH_CLICK_OK) {
        defer checkedBufferDestroy(&output) catch {};
        defer checkedFailureDestroy(&failure) catch {};
        try validateNeutralFailure(failure);
        const copied = try copyBuffer(allocator, output);
        errdefer allocator.free(copied);
        const mapped = try mapReceipt(receipt, copied.len, operation, config.output_mode);
        try checkedBufferDestroy(&output);
        try checkedFailureDestroy(&failure);
        return .{ .rendered = .{ .bytes = copied, .receipt = mapped } };
    }
    defer checkedBufferDestroy(&output) catch {};
    defer checkedFailureDestroy(&failure) catch {};
    if (!isKnownFailureCode(code) or !isNeutralBuffer(output) or !isNeutralReceipt(receipt)) return error.AbiMismatch;
    try validateFailure(code, failure);
    const domain = std.meta.intToEnum(FailureDomain, failure.domain) catch return error.AbiMismatch;
    const detail_code = failure.detail_code;
    const snapshot_offset: ?u64 = switch (failure.has_snapshot_offset) {
        0 => null,
        1 => failure.snapshot_offset,
        else => return error.AbiMismatch,
    };
    const field_path = try copyBuffer(allocator, failure.field_path);
    errdefer allocator.free(field_path);
    const diagnostic = try copyBuffer(allocator, failure.diagnostic);
    errdefer allocator.free(diagnostic);
    try checkedBufferDestroy(&output);
    try checkedFailureDestroy(&failure);
    return .{ .failure = .{
        .result = code,
        .domain = domain,
        .detail_code = detail_code,
        .snapshot_offset = snapshot_offset,
        .field_path = field_path,
        .diagnostic = diagnostic,
    } };
}

fn isKnownFailureCode(code: u32) bool {
    return switch (code) {
        raw.RICH_CLICK_ERROR_NULL_ARGUMENT,
        raw.RICH_CLICK_ERROR_INVALID_ARGUMENT,
        raw.RICH_CLICK_ERROR_INVALID_CONFIG,
        raw.RICH_CLICK_ERROR_SNAPSHOT,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE,
        raw.RICH_CLICK_ERROR_LIMIT_EXCEEDED,
        raw.RICH_CLICK_ERROR_RENDER,
        raw.RICH_CLICK_ERROR_PANIC,
        raw.RICH_CLICK_ERROR_UNSUPPORTED,
        raw.RICH_CLICK_ERROR_INVALID_STATE,
        => true,
        else => false,
    };
}

fn validateFailure(code: u32, failure: raw.RichClickFailure) Error!void {
    if (failure.struct_size != @sizeOf(raw.RichClickFailure) or failure.reserved_u32 != 0 or
        failure.domain == raw.RICH_CLICK_FAILURE_NONE or failure.has_snapshot_offset > 1) return error.AbiMismatch;
    for (failure.reserved_u8) |reserved| if (reserved != 0) return error.AbiMismatch;
    const offset_absent = failure.has_snapshot_offset == 0 and failure.snapshot_offset == 0;
    const domain_shape_valid = switch (failure.domain) {
        raw.RICH_CLICK_FAILURE_ARGUMENT, raw.RICH_CLICK_FAILURE_CONFIG, raw.RICH_CLICK_FAILURE_RENDER => offset_absent,
        raw.RICH_CLICK_FAILURE_SNAPSHOT => failure.has_snapshot_offset == 1 or failure.snapshot_offset == 0,
        raw.RICH_CLICK_FAILURE_PANIC => failure.detail_code == 0 and offset_absent,
        else => false,
    };
    if (!domain_shape_valid) return error.AbiMismatch;
    const result_domain_valid = switch (code) {
        raw.RICH_CLICK_ERROR_NULL_ARGUMENT, raw.RICH_CLICK_ERROR_INVALID_ARGUMENT => failure.domain == raw.RICH_CLICK_FAILURE_ARGUMENT,
        raw.RICH_CLICK_ERROR_INVALID_CONFIG => failure.domain == raw.RICH_CLICK_FAILURE_CONFIG,
        raw.RICH_CLICK_ERROR_SNAPSHOT,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION,
        raw.RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE,
        => failure.domain == raw.RICH_CLICK_FAILURE_SNAPSHOT,
        raw.RICH_CLICK_ERROR_LIMIT_EXCEEDED => failure.domain == raw.RICH_CLICK_FAILURE_ARGUMENT or
            failure.domain == raw.RICH_CLICK_FAILURE_CONFIG or failure.domain == raw.RICH_CLICK_FAILURE_SNAPSHOT or
            failure.domain == raw.RICH_CLICK_FAILURE_RENDER,
        raw.RICH_CLICK_ERROR_RENDER => failure.domain == raw.RICH_CLICK_FAILURE_CONFIG or failure.domain == raw.RICH_CLICK_FAILURE_RENDER,
        raw.RICH_CLICK_ERROR_PANIC => failure.domain == raw.RICH_CLICK_FAILURE_PANIC,
        raw.RICH_CLICK_ERROR_UNSUPPORTED => failure.domain == raw.RICH_CLICK_FAILURE_RENDER,
        raw.RICH_CLICK_ERROR_INVALID_STATE => false,
        else => false,
    };
    if (!result_domain_valid) return error.AbiMismatch;
}

fn isNeutralBuffer(buffer: raw.RichClickBuffer) bool {
    return buffer.data == null and buffer.len == 0 and buffer.receipt == 0;
}

fn isNeutralReceipt(receipt: raw.RichClickRenderReceipt) bool {
    if (receipt.operation != 0 or receipt.output_mode != 0 or receipt.output_len != 0 or receipt.config_fingerprint != 0) return false;
    for (receipt.input_sha256) |byte| if (byte != 0) return false;
    for (receipt.reserved) |reserved| if (reserved != 0) return false;
    return true;
}

fn validateNeutralFailure(failure: raw.RichClickFailure) Error!void {
    if (failure.struct_size != @sizeOf(raw.RichClickFailure) or failure.domain != raw.RICH_CLICK_FAILURE_NONE or
        failure.detail_code != 0 or failure.reserved_u32 != 0 or failure.has_snapshot_offset != 0 or
        failure.snapshot_offset != 0 or !isNeutralBuffer(failure.field_path) or !isNeutralBuffer(failure.diagnostic)) return error.AbiMismatch;
    for (failure.reserved_u8) |reserved| if (reserved != 0) return error.AbiMismatch;
}

fn copyBuffer(allocator: std.mem.Allocator, buffer: raw.RichClickBuffer) Error![]u8 {
    if (buffer.len == 0) {
        if (buffer.data != null or buffer.receipt != 0) return error.AbiMismatch;
        return allocator.alloc(u8, 0) catch error.OutOfMemory;
    }
    if (buffer.data == null or buffer.receipt == 0 or buffer.len > raw.RICH_CLICK_MAX_BORROWED_BYTES) return error.AbiMismatch;
    const len: usize = std.math.cast(usize, buffer.len) orelse return error.AbiMismatch;
    return allocator.dupe(u8, buffer.data[0..len]) catch error.OutOfMemory;
}

fn mapReceipt(receipt: raw.RichClickRenderReceipt, copied_len: usize, expected_operation: Operation, expected_mode: OutputMode) Error!Receipt {
    for (receipt.reserved) |reserved| if (reserved != 0) return error.AbiMismatch;
    if (receipt.output_len != copied_len) return error.AbiMismatch;
    if (receipt.operation != @intFromEnum(expected_operation) or receipt.output_mode != @intFromEnum(expected_mode)) return error.AbiMismatch;
    return .{
        .operation = std.meta.intToEnum(Operation, receipt.operation) catch return error.AbiMismatch,
        .output_mode = std.meta.intToEnum(OutputMode, receipt.output_mode) catch return error.AbiMismatch,
        .input_sha256 = receipt.input_sha256,
        .output_len = receipt.output_len,
        .config_fingerprint = receipt.config_fingerprint,
    };
}

fn checkedBufferDestroy(buffer: *raw.RichClickBuffer) Error!void {
    try check(raw.rich_click_buffer_destroy(buffer));
}
fn checkedFailureDestroy(failure: *raw.RichClickFailure) Error!void {
    try check(raw.rich_click_failure_destroy(failure));
}
