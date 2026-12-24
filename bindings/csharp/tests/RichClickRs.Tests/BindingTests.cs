using System.Security.Cryptography;
using Xunit;

namespace RichClickRs.Tests;

public sealed class BindingTests
{
    [Fact]
    public void FrozenHeaderLayoutAndSymbolProjectionMatch()
    {
        RichClickAbiVersion version = RichClickAbi.Validate();
        Assert.Equal(0U, version.AbiMajor);
        Assert.Equal(1U, version.AbiMinor);
        Assert.Equal(1U, version.SnapshotMajor);
        string header = Path.Combine(TestSupport.RepositoryRoot(), "ffi", "include", "rich_click.h");
        Assert.Equal(
            "6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207",
            Convert.ToHexStringLower(SHA256.HashData(File.ReadAllBytes(header))));
        Assert.Equal(TestSupport.HeaderSymbols(), TestSupport.ProjectedSymbols());
        Assert.Equal(12, TestSupport.ProjectedSymbols().Count);
    }

    [Fact]
    public void CanonicalHelpAndErrorRenderWithCopiedOutputsAndReceipts()
    {
        byte[] helpSnapshot = TestSupport.Fixture("help");
        using RichClickConfig plain = RichClickConfig.Create();
        RichClickRenderResult help = RichClickRenderer.RenderHelp(helpSnapshot, plain);
        helpSnapshot.AsSpan().Clear();
        Assert.Contains("bindings-core", help.Text, StringComparison.Ordinal);
        Assert.Contains("--shout", help.Text, StringComparison.Ordinal);
        Assert.DoesNotContain("\u001b[", help.Text, StringComparison.Ordinal);
        Assert.Equal(RichClickOperation.Help, help.Receipt.Operation);
        Assert.Equal((ulong)help.Bytes.Length, help.Receipt.OutputLength);
        Assert.Equal(64, help.Receipt.InputSha256.Length);

        using RichClickConfig ansi = RichClickConfig.Create(new()
        {
            Width = 72,
            OutputMode = RichClickOutputMode.Ansi,
            AnsiColor = RichClickAnsiColor.TrueColor,
        });
        RichClickRenderResult error = RichClickRenderer.RenderError(TestSupport.Fixture("error"), ansi);
        Assert.Contains("Missing argument NAME", error.Text, StringComparison.Ordinal);
        Assert.Contains("\u001b[", error.Text, StringComparison.Ordinal);
        Assert.Equal(RichClickOperation.Error, error.Receipt.Operation);
    }

    [Fact]
    public void WrongSnapshotKindReturnsCopiedStructuredFailure()
    {
        using RichClickConfig config = RichClickConfig.Create();
        RichClickException error = Assert.Throws<RichClickException>(() =>
            RichClickRenderer.RenderHelp(TestSupport.Fixture("error"), config));
        Assert.Equal(RichClickResultCode.Snapshot, error.ResultCode);
        Assert.Equal(RichClickFailureDomain.Snapshot, error.Domain);
        Assert.Equal("snapshot.kind", error.FieldPath);
        Assert.NotEmpty(error.Message);
    }

    [Fact]
    public void MalformedAndUnsupportedSnapshotsRemainDistinct()
    {
        using RichClickConfig config = RichClickConfig.Create();
        RichClickException malformed = Assert.Throws<RichClickException>(() =>
            RichClickRenderer.RenderHelp([0xff], config));
        Assert.Equal(RichClickResultCode.Snapshot, malformed.ResultCode);

        byte[] version = TestSupport.Fixture("help");
        version[12] = 1;
        version[13] = 0;
        RichClickException unsupportedVersion = Assert.Throws<RichClickException>(() =>
            RichClickRenderer.RenderHelp(version, config));
        Assert.Equal(RichClickResultCode.UnsupportedSnapshotVersion, unsupportedVersion.ResultCode);
        Assert.Equal(10UL, unsupportedVersion.SnapshotOffset);

        byte[] feature = TestSupport.Fixture("help");
        feature[14] = 99;
        feature[15] = 0;
        feature[16] = 1;
        feature.AsSpan(17, 3).Clear();
        feature.AsSpan(24, 8).Clear();
        RichClickException unsupportedFeature = Assert.Throws<RichClickException>(() =>
            RichClickRenderer.RenderHelp(feature, config));
        Assert.Equal(RichClickResultCode.UnsupportedSnapshotFeature, unsupportedFeature.ResultCode);
        Assert.Equal(16UL, unsupportedFeature.SnapshotOffset);
    }

    [Fact]
    public void ConfigValidationAndOutputLimitsAreProjected()
    {
        RichClickException invalid = Assert.Throws<RichClickException>(() =>
            RichClickConfig.Create(new() { MaxRecordDepth = 0 }));
        Assert.Equal(RichClickResultCode.LimitExceeded, invalid.ResultCode);

        using RichClickConfig tiny = RichClickConfig.Create(new() { MaxTotalBytes = 48 });
        RichClickException limited = Assert.Throws<RichClickException>(() =>
            RichClickRenderer.RenderHelp(TestSupport.Fixture("help"), tiny));
        Assert.Equal(RichClickResultCode.LimitExceeded, limited.ResultCode);
    }

    [Fact]
    public async Task ImmutableConfigSupportsConcurrentRenderingAndDisposeIsIdempotent()
    {
        RichClickConfig config = RichClickConfig.Create();
        byte[] fixture = TestSupport.Fixture("help");
        RichClickRenderResult[] outputs = await Task.WhenAll(
            Enumerable.Range(0, 16).Select(_ => Task.Run(() =>
                RichClickRenderer.RenderHelp(fixture, config))));
        Assert.All(outputs, output => Assert.Equal(outputs[0].Text, output.Text));
        config.Dispose();
        config.Dispose();
        Assert.Throws<ObjectDisposedException>(() => RichClickRenderer.RenderHelp(fixture, config));
    }

    [Fact]
    public async Task ActiveNativeRenderLeaseSurvivesConcurrentConfigDispose()
    {
        RichClickConfig config = RichClickConfig.Create();
        byte[] fixture = TestSupport.Fixture("help");
        using ManualResetEventSlim leased = new();
        using ManualResetEventSlim resume = new();
        Task render = Task.Run(() =>
        {
            bool lease = false;
            config.Handle.DangerousAddRef(ref lease);
            try
            {
                nint pointer = config.Handle.DangerousGetHandle();
                leased.Set();
                if (!resume.Wait(TimeSpan.FromSeconds(10), TestContext.Current.CancellationToken))
                {
                    throw new TimeoutException("Concurrent config disposal did not resume the render.");
                }
                RenderWithLeasedConfig(fixture, pointer);
            }
            finally
            {
                if (lease)
                {
                    config.Handle.DangerousRelease();
                }
            }
        }, TestContext.Current.CancellationToken);
        Assert.True(leased.Wait(TimeSpan.FromSeconds(10), TestContext.Current.CancellationToken));
        config.Dispose();
        resume.Set();
        await render;
        Assert.Throws<ObjectDisposedException>(() => RichClickRenderer.RenderHelp(fixture, config));
    }

    [Fact]
    public unsafe void ResultDomainAndHashValidationRejectMalformedNativeReceipts()
    {
        RichClickRenderer.ValidateResultDomain(
            NativeConstants.ErrorSnapshot, (uint)RichClickFailureDomain.Snapshot);
        Assert.Throws<InvalidDataException>(() => RichClickRenderer.ValidateResultDomain(
            99, (uint)RichClickFailureDomain.Snapshot));
        Assert.Throws<InvalidDataException>(() => RichClickRenderer.ValidateResultDomain(
            NativeConstants.ErrorPanic, (uint)RichClickFailureDomain.Render));

        NativeRenderReceipt receipt = default;
        Span<byte> expected = stackalloc byte[32];
        expected.Fill(7);
        for (int index = 0; index < expected.Length; index++)
        {
            receipt.InputSha256[index] = 7;
        }
        Assert.True(NativeReceipts.HashEquals(receipt, expected));
        receipt.InputSha256[31] = 8;
        Assert.False(NativeReceipts.HashEquals(receipt, expected));
    }

    [Fact]
    public unsafe void ManagedMalformedReceiptValidationRejectsEveryPointerShape()
    {
        NativeBuffer neutral = default;
        NativeReceipts.Validate(neutral);
        NativeReceipts.ValidateNeutral(neutral);
        Assert.Throws<InvalidDataException>(() => NativeReceipts.Validate(new()
        {
            Data = null,
            Length = 1,
            Receipt = 1,
        }));
        Assert.Throws<InvalidDataException>(() => NativeReceipts.Validate(new()
        {
            Data = (byte*)1,
            Length = 0,
            Receipt = 1,
        }));
        Assert.Throws<InvalidDataException>(() => NativeReceipts.Validate(new()
        {
            Data = (byte*)1,
            Length = 1,
            Receipt = 0,
        }));

        NativeFailure failure = default;
        failure.StructSize = (uint)sizeof(NativeFailure);
        failure.Domain = 99;
        Assert.Throws<InvalidDataException>(() => NativeReceipts.ValidateFailure(failure));
        failure.Domain = (uint)RichClickFailureDomain.Snapshot;
        failure.SnapshotOffset = 9;
        Assert.Throws<InvalidDataException>(() => NativeReceipts.ValidateFailure(failure));
    }

    private static unsafe void RenderWithLeasedConfig(byte[] fixture, nint pointer)
    {
        fixed (byte* bytes = fixture)
        {
            NativeBuffer output = default;
            NativeRenderReceipt receipt = default;
            NativeFailure failure = default;
            Assert.Equal(NativeConstants.Ok, NativeMethods.RenderHelp(
                new NativeBytes(bytes, (ulong)fixture.Length), pointer,
                &output, &receipt, &failure));
            Assert.Equal(NativeConstants.Ok, NativeReceipts.Destroy(ref output));
            Assert.Equal(NativeConstants.Ok, NativeReceipts.Destroy(ref failure));
        }
    }
}
