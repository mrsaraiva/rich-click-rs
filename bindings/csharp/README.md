# RichClickRs.Native

Safe .NET 10 bindings for the pre-v1 rich-click-rs snapshot renderer ABI.

The current package renders semantic Help and Error snapshots in plain or ANSI form. It does not expose usage-only rendering, non-default themes, or the future full configuration schema.

The native library is intentionally not bundled or downloaded. Set `RICH_CLICK_RS_NATIVE_LIBRARY` to an absolute path to the target-matching native library before the first API call. Version 0.1 is validated on Linux x64 under the .NET JIT.

```csharp
using RichClickRs;

using RichClickConfig config = RichClickConfig.Create();
RichClickRenderResult result = RichClickRenderer.RenderHelp(snapshotBytes, config);
Console.Write(result.Text);
```
