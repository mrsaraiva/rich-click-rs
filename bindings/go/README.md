# rich-click-rs Go binding

This module is the cgo projection of the frozen rich-click-ffi pre-v1 renderer
slice. It supports ABI/layout negotiation, validated immutable configuration,
plain or ANSI rendering of semantic Help and Error snapshots, copied render
receipts, and copied structured failures.

The current ABI intentionally exposes only the renderer-default theme. It does
not expose usage-only rendering, bundle/request receipts, schema-manifest
negotiation, or the broader `RichHelpConfig` theme/configuration surface.

## Native library contract

Go imports never invoke Cargo and never download a native artifact. Build or
obtain a target-matching `rich-click-ffi` library separately, then supply it to
cgo. The wrapper validates the loaded ABI, all advertised features, structure
sizes/alignments, and published offsets before creating an owner.

Verified contract header:

- `rich_click.h` SHA-256: `6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207`

Linux x86-64 is the only currently validated platform. Other targets require
their own target-matching native artifact, linker inputs, and execution
evidence; support is not inferred from compilation alone.

From the rich-click-rs repository:

```sh
cargo build --manifest-path ffi/Cargo.toml
cd bindings/go
export CGO_ENABLED=1
export CGO_CFLAGS="-I$(cd ../.. && pwd)/ffi/include"
export CGO_LDFLAGS="$(cd ../.. && pwd)/ffi/target/debug/librich_click_ffi.a"
go test ./...
go run ./cmd/demo testdata/canonical_help.hex
```

## Ownership and safety

`Renderer.Close` is explicit and idempotent; copied `Renderer` values share one
synchronized close state. Close waits for active renders, and a finalizer is
only a leak fallback. Each render copies the input only for the native call and
copies output, failure strings, and receipt metadata into Go memory before
destroying native buffers. The native immutable config can be shared among
goroutines.

Use finite non-zero limits deliberately. Zero budgets mean zero and are rejected
by this ABI. Unknown result codes, inconsistent owned-buffer descriptor shapes,
malformed failure metadata, render-receipt inconsistencies, or layout drift
become `ErrABIMismatch`. Caller-created owned-buffer receipts are never accepted
by the public Go API; native destructors test and enforce their registry identity.

The exact negotiated native library is part of the trusted computing base. The
frozen 12-symbol ABI has no non-consuming receipt-validation operation, so no
binding can authenticate a valid-looking pointer returned by a malicious or
binary-incompatible native library before copying it. Supply only the reviewed,
target-matching artifact; ABI/layout checks detect drift, not hostile code.

## Verification

```sh
gofmt -l .
go vet ./...
go test ./...
go test -race ./...
GOEXPERIMENT=cgocheck2 go test ./...
./package-release.sh 0.1.0 /tmp/releases
./verify-package.sh /tmp/releases/rich-click-go-0.1.0.tar.gz \
  ../../ffi/target/debug/librich_click_ffi.a
```
