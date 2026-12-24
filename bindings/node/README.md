# `@rich-click-rs/native`

Node-API bindings for the frozen rich-click-rs pre-v1 snapshot renderer. The
package renders canonical Click Help and Error snapshot bytes using an immutable
native configuration and returns copied bytes plus a validated render receipt.

This release supports Linux x64 and Node 22.14 or newer. It is a source package:
installation does not download or build native code. Build the matching
`rich-click-ffi` static archive, install dependencies, then run `npm run build`.

```js
const richClick = require('@rich-click-rs/native');

const config = richClick.RendererConfig.from({
  width: 88,
  outputMode: richClick.OutputMode.Plain,
});
try {
  const result = richClick.renderHelp(snapshotBytes, config);
  process.stdout.write(result.bytes);
} finally {
  config.close();
}
```

Inputs are copied before native rendering. `SharedArrayBuffer`-backed and
detached inputs are rejected. Call `close()` on builders and finished configs;
garbage collection is a safety net. Configs cannot be used after close.

The executable pre-v1 boundary includes only the default renderer theme,
plain/ANSI selection, terminal dimensions, and decode/render limits. Usage-only
rendering, custom themes/config schema, and receipt bundles are not exposed.
