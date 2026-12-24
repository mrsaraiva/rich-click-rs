//! Low-level import of the frozen rich-click-ffi pre-v1 C ABI.

pub const raw = @cImport({
    @cInclude("rich_click.h");
});

comptime {
    if (raw.RICH_CLICK_ABI_MAJOR != 0 or raw.RICH_CLICK_ABI_MINOR != 1)
        @compileError("unsupported rich-click-ffi ABI version");
    if (raw.RICH_CLICK_SNAPSHOT_MAJOR != 1 or raw.RICH_CLICK_SNAPSHOT_MINOR != 0)
        @compileError("unsupported rich-click snapshot version");
    if (@sizeOf(raw.RichClickResult) != 4)
        @compileError("RichClickResult must be 32 bits");
    if (@sizeOf(raw.RichClickBytes) != 16 or @offsetOf(raw.RichClickBytes, "len") != 8)
        @compileError("RichClickBytes layout mismatch");
    if (@sizeOf(raw.RichClickBuffer) != 24 or @offsetOf(raw.RichClickBuffer, "receipt") != 16)
        @compileError("RichClickBuffer layout mismatch");
    if (@sizeOf(raw.RichClickRenderReceipt) != 72)
        @compileError("RichClickRenderReceipt layout mismatch");

    const production_functions = .{
        raw.rich_click_abi_version,
        raw.rich_click_abi_layout,
        raw.rich_click_config_input_default,
        raw.rich_click_config_builder_new,
        raw.rich_click_config_builder_apply,
        raw.rich_click_config_builder_finish,
        raw.rich_click_config_builder_destroy,
        raw.rich_click_config_destroy,
        raw.rich_click_buffer_destroy,
        raw.rich_click_failure_destroy,
        raw.rich_click_render_help,
        raw.rich_click_render_error,
    };
    if (production_functions.len != 12)
        @compileError("rich-click-ffi pre-v1 production symbol inventory changed");
}
