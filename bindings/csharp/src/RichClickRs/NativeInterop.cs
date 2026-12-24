using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RichClickRs;

[StructLayout(LayoutKind.Sequential)]
internal struct NativeAbiVersion
{
    internal uint AbiMajor;
    internal uint AbiMinor;
    internal uint SnapshotMajor;
    internal uint SnapshotMinor;
    internal ulong FeatureFlags;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeAbiLayout
{
    internal uint StructSize;
    internal uint StructAlign;
    internal uint ResultSize;
    internal uint ResultAlign;
    internal uint AbiVersionSize;
    internal uint AbiVersionAlign;
    internal uint BytesSize;
    internal uint BytesAlign;
    internal uint BufferSize;
    internal uint BufferAlign;
    internal uint FailureSize;
    internal uint FailureAlign;
    internal uint ReceiptSize;
    internal uint ReceiptAlign;
    internal uint ConfigInputSize;
    internal uint ConfigInputAlign;
    internal uint BytesDataOffset;
    internal uint BytesLengthOffset;
    internal uint BufferDataOffset;
    internal uint BufferLengthOffset;
    internal uint BufferReceiptOffset;
    internal uint FailureDomainOffset;
    internal uint FailureDetailCodeOffset;
    internal uint FailureSnapshotOffsetOffset;
    internal uint FailureFieldPathOffset;
    internal uint FailureDiagnosticOffset;
    internal uint ReceiptInputSha256Offset;
    internal uint ReceiptOutputLengthOffset;
    internal uint ConfigInputMaxOutputBytesOffset;
    internal fixed ulong Reserved[4];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeConfigInput
{
    internal uint StructSize;
    internal uint Width;
    internal uint Height;
    internal uint OutputMode;
    internal uint AnsiColor;
    internal uint Theme;
    internal fixed uint ReservedU32[2];
    internal ulong MaxOutputBytes;
    internal ulong MaxTotalBytes;
    internal ulong MaxRecords;
    internal ulong MaxFieldsPerRecord;
    internal ulong MaxVectorElements;
    internal ulong MaxStringBytes;
    internal ulong MaxRecordDepth;
    internal fixed ulong Reserved[4];
}

[StructLayout(LayoutKind.Sequential)]
internal readonly unsafe struct NativeBytes(byte* data, ulong length)
{
    internal readonly byte* Data = data;
    internal readonly ulong Length = length;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeBuffer
{
    internal byte* Data;
    internal ulong Length;
    internal ulong Receipt;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeFailure
{
    internal uint StructSize;
    internal uint Domain;
    internal uint DetailCode;
    internal uint ReservedU32;
    internal byte HasSnapshotOffset;
    internal fixed byte ReservedU8[7];
    internal ulong SnapshotOffset;
    internal NativeBuffer FieldPath;
    internal NativeBuffer Diagnostic;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeRenderReceipt
{
    internal uint Operation;
    internal uint OutputMode;
    internal fixed byte InputSha256[32];
    internal ulong OutputLength;
    internal ulong ConfigFingerprint;
    internal fixed ulong Reserved[2];
}

internal static class NativeConstants
{
    internal const uint Ok = 0;
    internal const uint ErrorNullArgument = 1;
    internal const uint ErrorInvalidArgument = 2;
    internal const uint ErrorInvalidConfig = 3;
    internal const uint ErrorSnapshot = 4;
    internal const uint ErrorUnsupportedSnapshotVersion = 5;
    internal const uint ErrorUnsupportedSnapshotFeature = 6;
    internal const uint ErrorLimitExceeded = 7;
    internal const uint ErrorRender = 8;
    internal const uint ErrorPanic = 9;
    internal const uint ErrorUnsupported = 10;
    internal const uint ErrorInvalidState = 11;

    internal const uint OutputPlain = 1;
    internal const uint OutputAnsi = 2;
    internal const uint AnsiStandard = 1;
    internal const uint AnsiEightBit = 2;
    internal const uint AnsiTrueColor = 3;
    internal const uint ThemeRendererDefault = 1;
    internal const uint OperationHelp = 1;
    internal const uint OperationError = 2;
    internal const ulong RequiredFeatures = 0x1ff;
}

internal static unsafe partial class NativeMethods
{
    private const string Library = NativeLibraryResolver.LogicalName;

    [LibraryImport(Library, EntryPoint = "rich_click_abi_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint AbiVersion(NativeAbiVersion* output);

    [LibraryImport(Library, EntryPoint = "rich_click_abi_layout")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint AbiLayout(NativeAbiLayout* output);

    [LibraryImport(Library, EntryPoint = "rich_click_config_input_default")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigInputDefault(NativeConfigInput* output);

    [LibraryImport(Library, EntryPoint = "rich_click_config_builder_new")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigBuilderNew(nint* output);

    [LibraryImport(Library, EntryPoint = "rich_click_config_builder_apply")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigBuilderApply(nint builder, NativeConfigInput* input);

    [LibraryImport(Library, EntryPoint = "rich_click_config_builder_finish")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigBuilderFinish(nint* builder, nint* output);

    [LibraryImport(Library, EntryPoint = "rich_click_config_builder_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigBuilderDestroy(nint* builder);

    [LibraryImport(Library, EntryPoint = "rich_click_config_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint ConfigDestroy(nint* config);

    [LibraryImport(Library, EntryPoint = "rich_click_buffer_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint BufferDestroy(NativeBuffer* buffer);

    [LibraryImport(Library, EntryPoint = "rich_click_failure_destroy")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint FailureDestroy(NativeFailure* failure);

    [LibraryImport(Library, EntryPoint = "rich_click_render_help")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint RenderHelp(
        NativeBytes snapshot, nint config, NativeBuffer* output,
        NativeRenderReceipt* receipt, NativeFailure* failure);

    [LibraryImport(Library, EntryPoint = "rich_click_render_error")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint RenderError(
        NativeBytes snapshot, nint config, NativeBuffer* output,
        NativeRenderReceipt* receipt, NativeFailure* failure);
}

internal static class NativeLibraryResolver
{
    internal const string LogicalName = "rich_click_ffi";
    internal const string OverrideVariable = "RICH_CLICK_RS_NATIVE_LIBRARY";

    [ModuleInitializer]
    internal static void Install() =>
        NativeLibrary.SetDllImportResolver(typeof(NativeLibraryResolver).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (!string.Equals(name, LogicalName, StringComparison.Ordinal))
        {
            return 0;
        }
        string? explicitPath = Environment.GetEnvironmentVariable(OverrideVariable);
        if (!string.IsNullOrWhiteSpace(explicitPath))
        {
            if (!Path.IsPathFullyQualified(explicitPath))
            {
                throw new DllNotFoundException($"{OverrideVariable} must be an absolute path.");
            }
            if (NativeLibrary.TryLoad(explicitPath, out nint explicitHandle))
            {
                return explicitHandle;
            }
            throw new DllNotFoundException($"Unable to load rich-click-rs native library from {explicitPath}.");
        }
        string platformName = OperatingSystem.IsWindows()
            ? "rich_click_ffi.dll"
            : OperatingSystem.IsMacOS() ? "librich_click_ffi.dylib" : "librich_click_ffi.so";
        if (NativeLibrary.TryLoad(platformName, assembly, searchPath, out nint handle))
        {
            return handle;
        }
        throw new DllNotFoundException(
            $"Unable to load {platformName}. Set {OverrideVariable} to an absolute path.");
    }
}
