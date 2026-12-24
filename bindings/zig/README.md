# rich-click-rs for Zig

Safe Zig 0.15.2 bindings for the frozen rich-click-ffi pre-v1 renderer ABI
(`0.1`, snapshot `1.0`). The package validates ABI metadata and every published
layout, creates immutable render configurations, copies native output and
structured failures into caller-owned Zig allocations, and supports concurrent
help/error rendering. The demo only uses the high-level Zig API.

```sh
cargo build --manifest-path ffi/Cargo.toml --release
/home/msaraiva/.cache/conman/zig-x86_64-linux-0.15.2/zig build \
  --build-file bindings/zig/build.zig test \
  -Drich-click-ffi-include-dir=../../ffi/include \
  -Drich-click-ffi-static=../../ffi/target/release/librich_click_ffi.a
```

The binding requires the generated header with SHA-256
`6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207`.
The build accepts the header directory and a target-matching static archive as
explicit inputs; it never invokes Cargo or downloads native artifacts.

`Config`, `Rendered`, `Failure`, and `RenderOutcome` are move-only by contract.
Keep each live owner in one `var` and call its idempotent `deinit` through that
variable. All output slices belong to the allocator supplied to the render
call; no native-owned view escapes. Render failures are returned as the
`.failure` outcome so domain, detail code, offset, field path, and diagnostic
remain inspectable.

The verified platform is Linux x86_64 with Zig 0.15.2 and the matching Rust
static archive. Other native and cross targets require an explicit compatible
archive and system-link adjustments; they are not currently claimed as
validated. This pre-v1 surface intentionally excludes usage-only rendering,
request-role receipts, schema-manifest negotiation, and non-default themes.

