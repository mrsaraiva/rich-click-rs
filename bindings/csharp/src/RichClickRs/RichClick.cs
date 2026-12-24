using Microsoft.Win32.SafeHandles;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;

namespace RichClickRs;

public enum RichClickResultCode : uint
{
    Ok = NativeConstants.Ok,
    NullArgument = NativeConstants.ErrorNullArgument,
    InvalidArgument = NativeConstants.ErrorInvalidArgument,
    InvalidConfig = NativeConstants.ErrorInvalidConfig,
    Snapshot = NativeConstants.ErrorSnapshot,
    UnsupportedSnapshotVersion = NativeConstants.ErrorUnsupportedSnapshotVersion,
    UnsupportedSnapshotFeature = NativeConstants.ErrorUnsupportedSnapshotFeature,
    LimitExceeded = NativeConstants.ErrorLimitExceeded,
    Render = NativeConstants.ErrorRender,
    Panic = NativeConstants.ErrorPanic,
    Unsupported = NativeConstants.ErrorUnsupported,
    InvalidState = NativeConstants.ErrorInvalidState,
}

public enum RichClickFailureDomain : uint
{
    None = 0,
    Argument = 1,
    Config = 2,
    Snapshot = 3,
    Render = 4,
    Panic = 5,
}

public enum RichClickOutputMode : uint
{
    Plain = NativeConstants.OutputPlain,
    Ansi = NativeConstants.OutputAnsi,
}

public enum RichClickAnsiColor : uint
{
    Standard = NativeConstants.AnsiStandard,
    EightBit = NativeConstants.AnsiEightBit,
    TrueColor = NativeConstants.AnsiTrueColor,
}

public enum RichClickOperation : uint
{
    Help = NativeConstants.OperationHelp,
    Error = NativeConstants.OperationError,
}

public readonly record struct RichClickAbiVersion(
    uint AbiMajor, uint AbiMinor, uint SnapshotMajor, uint SnapshotMinor, ulong FeatureFlags);

public readonly record struct RichClickRenderReceipt(
    RichClickOperation Operation,
    RichClickOutputMode OutputMode,
    string InputSha256,
    ulong OutputLength,
    ulong ConfigFingerprint);

public sealed class RichClickRenderResult
{
    private readonly byte[] bytes;

    internal RichClickRenderResult(byte[] bytes, RichClickRenderReceipt receipt)
    {
        this.bytes = bytes;
        Receipt = receipt;
    }

    public ReadOnlyMemory<byte> Bytes => bytes;
    public string Text => new UTF8Encoding(false, true).GetString(bytes);
    public RichClickRenderReceipt Receipt { get; }
}

public sealed class RichClickException : Exception
{
    internal RichClickException(
        RichClickResultCode resultCode,
        RichClickFailureDomain domain,
        uint detailCode,
        ulong? snapshotOffset,
        string fieldPath,
        string diagnostic)
        : base(string.IsNullOrEmpty(diagnostic)
            ? $"rich-click-rs failed with {resultCode} ({(uint)resultCode})."
            : diagnostic)
    {
        ResultCode = resultCode;
        Domain = domain;
        DetailCode = detailCode;
        SnapshotOffset = snapshotOffset;
        FieldPath = fieldPath;
    }

    public RichClickResultCode ResultCode { get; }
    public RichClickFailureDomain Domain { get; }
    public uint DetailCode { get; }
    public ulong? SnapshotOffset { get; }
    public string FieldPath { get; }
}

public sealed class RichClickConfigOptions
{
    public uint? Width { get; set; }
    public uint? Height { get; set; }
    public RichClickOutputMode? OutputMode { get; set; }
    public RichClickAnsiColor? AnsiColor { get; set; }
    public ulong? MaxOutputBytes { get; set; }
    public ulong? MaxTotalBytes { get; set; }
    public ulong? MaxRecords { get; set; }
    public ulong? MaxFieldsPerRecord { get; set; }
    public ulong? MaxVectorElements { get; set; }
    public ulong? MaxStringBytes { get; set; }
    public ulong? MaxRecordDepth { get; set; }
}

internal sealed class ConfigHandle : SafeHandleZeroOrMinusOneIsInvalid
{
    internal ConfigHandle(nint value) : base(true) => SetHandle(value);

    protected override unsafe bool ReleaseHandle()
    {
        nint value = handle;
        uint result = NativeMethods.ConfigDestroy(&value);
        handle = value;
        return result == NativeConstants.Ok;
    }
}

public sealed class RichClickConfig : IDisposable
{
    private readonly ConfigHandle handle;

    private RichClickConfig(nint value, RichClickOutputMode outputMode)
    {
        handle = new ConfigHandle(value);
        OutputMode = outputMode;
    }

    public static unsafe RichClickConfig Create(RichClickConfigOptions? options = null)
    {
        RichClickAbi.Validate();
        NativeConfigInput input = default;
        NativeCall.Check(NativeMethods.ConfigInputDefault(&input), "rich_click_config_input_default");
        if (options is not null)
        {
            input.Width = options.Width ?? input.Width;
            input.Height = options.Height ?? input.Height;
            input.OutputMode = (uint)(options.OutputMode ?? (RichClickOutputMode)input.OutputMode);
            input.AnsiColor = (uint)(options.AnsiColor ?? (RichClickAnsiColor)input.AnsiColor);
            input.MaxOutputBytes = options.MaxOutputBytes ?? input.MaxOutputBytes;
            input.MaxTotalBytes = options.MaxTotalBytes ?? input.MaxTotalBytes;
            input.MaxRecords = options.MaxRecords ?? input.MaxRecords;
            input.MaxFieldsPerRecord = options.MaxFieldsPerRecord ?? input.MaxFieldsPerRecord;
            input.MaxVectorElements = options.MaxVectorElements ?? input.MaxVectorElements;
            input.MaxStringBytes = options.MaxStringBytes ?? input.MaxStringBytes;
            input.MaxRecordDepth = options.MaxRecordDepth ?? input.MaxRecordDepth;
        }

        nint builder = 0;
        nint config = 0;
        uint result = NativeMethods.ConfigBuilderNew(&builder);
        if (result != NativeConstants.Ok || builder == 0)
        {
            CleanupBuilder(ref builder);
            NativeCall.Check(result == NativeConstants.Ok ? NativeConstants.ErrorInvalidState : result,
                "rich_click_config_builder_new");
        }
        try
        {
            NativeCall.Check(NativeMethods.ConfigBuilderApply(builder, &input),
                "rich_click_config_builder_apply");
            result = NativeMethods.ConfigBuilderFinish(&builder, &config);
            if (result != NativeConstants.Ok || builder != 0 || config == 0)
            {
                if (config != 0)
                {
                    NativeCall.CheckCleanup(NativeMethods.ConfigDestroy(&config),
                        "rich_click_config_destroy");
                }
                NativeCall.Check(result == NativeConstants.Ok ? NativeConstants.ErrorInvalidState : result,
                    "rich_click_config_builder_finish");
            }
            return new RichClickConfig(config, (RichClickOutputMode)input.OutputMode);
        }
        finally
        {
            CleanupBuilder(ref builder);
        }
    }

    private static unsafe void CleanupBuilder(ref nint builder)
    {
        if (builder == 0)
        {
            return;
        }
        fixed (nint* owner = &builder)
        {
            _ = NativeMethods.ConfigBuilderDestroy(owner);
        }
    }

    internal ConfigHandle Handle => handle;
    internal RichClickOutputMode OutputMode { get; }

    public void Dispose() => handle.Dispose();
}

public static unsafe class RichClickRenderer
{
    public static RichClickRenderResult RenderHelp(ReadOnlySpan<byte> snapshot, RichClickConfig config) =>
        Render(snapshot, config, RichClickOperation.Help);

    public static RichClickRenderResult RenderError(ReadOnlySpan<byte> snapshot, RichClickConfig config) =>
        Render(snapshot, config, RichClickOperation.Error);

    private static RichClickRenderResult Render(
        ReadOnlySpan<byte> snapshot, RichClickConfig config, RichClickOperation operation)
    {
        ArgumentNullException.ThrowIfNull(config);
        RichClickAbi.Validate();
        bool lease = false;
        config.Handle.DangerousAddRef(ref lease);
        try
        {
            ObjectDisposedException.ThrowIf(config.Handle.IsInvalid || config.Handle.IsClosed, config);
            fixed (byte* data = snapshot)
            {
                Span<byte> inputHash = stackalloc byte[32];
                SHA256.HashData(snapshot, inputHash);
                NativeBytes input = new(snapshot.IsEmpty ? null : data, checked((ulong)snapshot.Length));
                NativeBuffer output = default;
                NativeRenderReceipt receipt = default;
                NativeFailure failure = default;
                uint result = operation == RichClickOperation.Help
                    ? NativeMethods.RenderHelp(input, config.Handle.DangerousGetHandle(), &output, &receipt, &failure)
                    : NativeMethods.RenderError(input, config.Handle.DangerousGetHandle(), &output, &receipt, &failure);
                return Complete(
                    result, operation, config.OutputMode, inputHash,
                    ref output, ref receipt, ref failure);
            }
        }
        finally
        {
            if (lease)
            {
                config.Handle.DangerousRelease();
            }
        }
    }

    private static RichClickRenderResult Complete(
        uint result, RichClickOperation operation, RichClickOutputMode outputMode,
        ReadOnlySpan<byte> inputHash, ref NativeBuffer output,
        ref NativeRenderReceipt receipt, ref NativeFailure failure)
    {
        try
        {
            if (result == NativeConstants.Ok)
            {
                ValidateSuccess(operation, outputMode, inputHash, output, receipt, failure);
                byte[] copied = NativeReceipts.Copy(output);
                return new RichClickRenderResult(copied, ConvertReceipt(receipt));
            }

            ValidateFailure(output, receipt, failure);
            ValidateResultDomain(result, failure.Domain);
            string fieldPath = NativeReceipts.DecodeUtf8(failure.FieldPath);
            string diagnostic = NativeReceipts.DecodeUtf8(failure.Diagnostic);
            throw new RichClickException(
                (RichClickResultCode)result,
                (RichClickFailureDomain)failure.Domain,
                failure.DetailCode,
                failure.HasSnapshotOffset == 1 ? failure.SnapshotOffset : null,
                fieldPath,
                diagnostic);
        }
        finally
        {
            uint outputCleanup = NativeReceipts.Destroy(ref output);
            uint failureCleanup = NativeReceipts.Destroy(ref failure);
            NativeCall.CheckCleanup(outputCleanup, "rich_click_buffer_destroy");
            NativeCall.CheckCleanup(failureCleanup, "rich_click_failure_destroy");
        }
    }

    private static void ValidateSuccess(
        RichClickOperation operation, RichClickOutputMode outputMode,
        ReadOnlySpan<byte> inputHash, NativeBuffer output,
        NativeRenderReceipt receipt, NativeFailure failure)
    {
        NativeReceipts.Validate(output);
        NativeReceipts.ValidateNeutralFailure(failure);
        if (receipt.Operation != (uint)operation ||
            receipt.OutputMode != (uint)outputMode ||
            receipt.OutputLength != output.Length || receipt.ConfigFingerprint == 0 ||
            !NativeReceipts.ReceiptReservedIsZero(receipt) ||
            !NativeReceipts.HashEquals(receipt, inputHash))
        {
            throw NativeReceipts.Malformed("render receipt");
        }
    }

    private static void ValidateFailure(
        NativeBuffer output, NativeRenderReceipt receipt, NativeFailure failure)
    {
        NativeReceipts.ValidateNeutral(output);
        if (!NativeReceipts.ReceiptIsNeutral(receipt))
        {
            throw NativeReceipts.Malformed("non-neutral failure receipt");
        }
        NativeReceipts.ValidateFailure(failure);
    }

    internal static void ValidateResultDomain(uint result, uint domain)
    {
        bool valid = result switch
        {
            NativeConstants.ErrorNullArgument or NativeConstants.ErrorInvalidArgument =>
                domain == (uint)RichClickFailureDomain.Argument,
            NativeConstants.ErrorInvalidConfig => domain == (uint)RichClickFailureDomain.Config,
            NativeConstants.ErrorSnapshot or NativeConstants.ErrorUnsupportedSnapshotVersion or
                NativeConstants.ErrorUnsupportedSnapshotFeature =>
                domain == (uint)RichClickFailureDomain.Snapshot,
            NativeConstants.ErrorLimitExceeded =>
                domain is (uint)RichClickFailureDomain.Argument or
                    (uint)RichClickFailureDomain.Config or
                    (uint)RichClickFailureDomain.Snapshot or
                    (uint)RichClickFailureDomain.Render,
            NativeConstants.ErrorRender =>
                domain is (uint)RichClickFailureDomain.Config or (uint)RichClickFailureDomain.Render,
            NativeConstants.ErrorPanic => domain == (uint)RichClickFailureDomain.Panic,
            NativeConstants.ErrorUnsupported => domain == (uint)RichClickFailureDomain.Render,
            _ => false,
        };
        if (!valid)
        {
            throw NativeReceipts.Malformed("result and failure-domain pair");
        }
    }

    private static RichClickRenderReceipt ConvertReceipt(NativeRenderReceipt receipt)
    {
        Span<byte> hash = stackalloc byte[32];
        byte* source = receipt.InputSha256;
        new ReadOnlySpan<byte>(source, 32).CopyTo(hash);
        return new(
            (RichClickOperation)receipt.Operation,
            (RichClickOutputMode)receipt.OutputMode,
            Convert.ToHexStringLower(hash),
            receipt.OutputLength,
            receipt.ConfigFingerprint);
    }
}

public static unsafe class RichClickAbi
{
    private static readonly Lazy<RichClickAbiVersion> Validated = new(
        ValidateCore, LazyThreadSafetyMode.ExecutionAndPublication);

    public static RichClickAbiVersion Validate() => Validated.Value;

    private static RichClickAbiVersion ValidateCore()
    {
        if (!Environment.Is64BitProcess || !OperatingSystem.IsLinux() ||
            RuntimeInformation.ProcessArchitecture != Architecture.X64)
        {
            throw new PlatformNotSupportedException(
                "RichClickRs.Native 0.1 is validated only for the Linux x64 JIT boundary.");
        }
        NativeAbiVersion version = default;
        NativeCall.Check(NativeMethods.AbiVersion(&version), "rich_click_abi_version");
        if (version.AbiMajor != 0 || version.AbiMinor != 1 ||
            version.SnapshotMajor != 1 || version.SnapshotMinor != 0 ||
            (version.FeatureFlags & NativeConstants.RequiredFeatures) != NativeConstants.RequiredFeatures)
        {
            throw new PlatformNotSupportedException(
                "The loaded rich-click-rs library is not the required pre-v1 ABI 0.1 snapshot 1.0 surface.");
        }
        NativeAbiLayout layout = default;
        NativeCall.Check(NativeMethods.AbiLayout(&layout), "rich_click_abi_layout");
        NativeReceipts.ValidateLayout(layout);
        return new(version.AbiMajor, version.AbiMinor, version.SnapshotMajor,
            version.SnapshotMinor, version.FeatureFlags);
    }
}

internal static unsafe class NativeReceipts
{
    internal static InvalidDataException Malformed(string name) =>
        new($"The native rich-click-rs library returned a malformed {name}.");

    internal static bool IsNeutral(NativeBuffer value) =>
        value.Data == null && value.Length == 0 && value.Receipt == 0;

    internal static void ValidateNeutral(NativeBuffer value)
    {
        if (!IsNeutral(value))
        {
            throw Malformed("neutral buffer receipt");
        }
    }

    internal static void Validate(NativeBuffer value)
    {
        if (IsNeutral(value))
        {
            return;
        }
        if (value.Data == null || value.Length == 0 || value.Receipt == 0 || value.Length > int.MaxValue)
        {
            throw Malformed("owned buffer receipt");
        }
    }

    internal static byte[] Copy(NativeBuffer value)
    {
        Validate(value);
        return value.Length == 0
            ? []
            : new ReadOnlySpan<byte>(value.Data, checked((int)value.Length)).ToArray();
    }

    internal static string DecodeUtf8(NativeBuffer value) =>
        new UTF8Encoding(false, true).GetString(Copy(value));

    internal static bool FailureReservedIsZero(NativeFailure value)
    {
        if (value.ReservedU32 != 0)
        {
            return false;
        }
        for (int index = 0; index < 7; index++)
        {
            if (value.ReservedU8[index] != 0)
            {
                return false;
            }
        }
        return true;
    }

    internal static void ValidateNeutralFailure(NativeFailure value)
    {
        if (value.StructSize != sizeof(NativeFailure) || value.Domain != 0 || value.DetailCode != 0 ||
            value.HasSnapshotOffset != 0 || value.SnapshotOffset != 0 ||
            !FailureReservedIsZero(value) || !IsNeutral(value.FieldPath) || !IsNeutral(value.Diagnostic))
        {
            throw Malformed("neutral failure receipt");
        }
    }

    internal static void ValidateFailure(NativeFailure value)
    {
        if (value.StructSize != sizeof(NativeFailure) || value.Domain is < 1 or > 5 ||
            value.HasSnapshotOffset > 1 ||
            (value.HasSnapshotOffset == 0 && value.SnapshotOffset != 0) ||
            !FailureReservedIsZero(value))
        {
            throw Malformed("structured failure receipt");
        }
        Validate(value.FieldPath);
        Validate(value.Diagnostic);
    }

    internal static bool ReceiptReservedIsZero(NativeRenderReceipt value) =>
        value.Reserved[0] == 0 && value.Reserved[1] == 0;

    internal static bool HashEquals(NativeRenderReceipt value, ReadOnlySpan<byte> expected)
    {
        Span<byte> actual = stackalloc byte[32];
        for (int index = 0; index < 32; index++)
        {
            actual[index] = value.InputSha256[index];
        }
        return CryptographicOperations.FixedTimeEquals(actual, expected);
    }

    internal static bool HashIsZero(NativeRenderReceipt value)
    {
        Span<byte> zero = stackalloc byte[32];
        return HashEquals(value, zero);
    }

    internal static bool ReceiptIsNeutral(NativeRenderReceipt value) =>
        value.Operation == 0 && value.OutputMode == 0 && value.OutputLength == 0 &&
        value.ConfigFingerprint == 0 && ReceiptReservedIsZero(value) && HashIsZero(value);

    internal static uint Destroy(ref NativeBuffer value)
    {
        fixed (NativeBuffer* pointer = &value)
        {
            return NativeMethods.BufferDestroy(pointer);
        }
    }

    internal static uint Destroy(ref NativeFailure value)
    {
        fixed (NativeFailure* pointer = &value)
        {
            return NativeMethods.FailureDestroy(pointer);
        }
    }

    internal static void ValidateLayout(NativeAbiLayout value)
    {
        uint[] actual =
        [
            value.StructSize, value.StructAlign, value.ResultSize, value.ResultAlign,
            value.AbiVersionSize, value.AbiVersionAlign, value.BytesSize, value.BytesAlign,
            value.BufferSize, value.BufferAlign, value.FailureSize, value.FailureAlign,
            value.ReceiptSize, value.ReceiptAlign, value.ConfigInputSize, value.ConfigInputAlign,
            value.BytesDataOffset, value.BytesLengthOffset, value.BufferDataOffset,
            value.BufferLengthOffset, value.BufferReceiptOffset, value.FailureDomainOffset,
            value.FailureDetailCodeOffset, value.FailureSnapshotOffsetOffset,
            value.FailureFieldPathOffset, value.FailureDiagnosticOffset,
            value.ReceiptInputSha256Offset, value.ReceiptOutputLengthOffset,
            value.ConfigInputMaxOutputBytesOffset,
        ];
        uint[] expected =
        [
            (uint)sizeof(NativeAbiLayout), 8, sizeof(uint), 4,
            (uint)sizeof(NativeAbiVersion), 8, (uint)sizeof(NativeBytes), 8,
            (uint)sizeof(NativeBuffer), 8, (uint)sizeof(NativeFailure), 8,
            (uint)sizeof(NativeRenderReceipt), 8, (uint)sizeof(NativeConfigInput), 8,
            0, 8, 0, 8, 16, 4, 8, 24, 32, 56, 8, 40, 32,
        ];
        if (!actual.SequenceEqual(expected))
        {
            throw new PlatformNotSupportedException("rich-click-rs ABI layout does not match the managed projection.");
        }
        for (int index = 0; index < 4; index++)
        {
            if (value.Reserved[index] != 0)
            {
                throw new PlatformNotSupportedException("rich-click-rs ABI layout reserved fields are nonzero.");
            }
        }
    }
}

internal static class NativeCall
{
    internal static void Check(uint result, string operation)
    {
        if (result != NativeConstants.Ok)
        {
            throw new RichClickException((RichClickResultCode)result, RichClickFailureDomain.None,
                0, null, string.Empty, $"{operation} failed with result {result}.");
        }
    }

    internal static void CheckCleanup(uint result, string operation)
    {
        if (result != NativeConstants.Ok && !Environment.HasShutdownStarted)
        {
            throw new InvalidDataException($"{operation} rejected a native ownership receipt with result {result}.");
        }
    }
}
