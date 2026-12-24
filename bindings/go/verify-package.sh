#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
    echo "usage: $0 ARCHIVE NATIVE_STATIC_LIBRARY" >&2
    exit 2
fi

archive=$(realpath "$1")
native_library=$(realpath "$2")
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
tar -xzf "$archive" -C "$staging"
package_dir=$(find "$staging" -mindepth 1 -maxdepth 1 -type d -name 'rich-click-go-*' -print -quit)
if [[ -z $package_dir || ! -f $package_dir/include/rich_click.h ]]; then
    echo "invalid rich-click Go archive" >&2
    exit 1
fi

expected_header_hash=6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207
actual_header_hash=$(sha256sum "$package_dir/include/rich_click.h" | cut -d' ' -f1)
if [[ $actual_header_hash != "$expected_header_hash" ]]; then
    echo "archive header hash mismatch" >&2
    exit 1
fi

(
    cd "$package_dir"
    CGO_ENABLED=1 \
    CGO_CFLAGS="-I$package_dir/include" \
    CGO_LDFLAGS="$native_library" \
    go test ./...
)

consumer_dir="$staging/external-consumer"
mkdir -p "$consumer_dir"
cat >"$consumer_dir/go.mod" <<EOF
module example.com/rich-click-external-consumer

go 1.27.0

require github.com/mrsaraiva/rich-click-rs/bindings/go v0.0.0
replace github.com/mrsaraiva/rich-click-rs/bindings/go => $package_dir
EOF
cat >"$consumer_dir/main.go" <<'EOF'
package main

import (
    "encoding/hex"
    "fmt"
    "os"
    "strings"

    richclick "github.com/mrsaraiva/rich-click-rs/bindings/go"
)

func main() {
    encoded, err := os.ReadFile(os.Args[1])
    if err != nil { panic(err) }
    snapshot, err := hex.DecodeString(strings.TrimSpace(string(encoded)))
    if err != nil { panic(err) }
    config, err := richclick.DefaultConfig()
    if err != nil { panic(err) }
    renderer, err := richclick.NewRenderer(config)
    if err != nil { panic(err) }
    rendered, err := renderer.RenderHelp(snapshot)
    if err != nil { panic(err) }
    if err := renderer.Close(); err != nil { panic(err) }
    if !strings.Contains(string(rendered.Bytes), "--shout") { panic("missing canonical output") }
    fmt.Printf("%d\n", rendered.Receipt.OutputLength)
}
EOF
(
    cd "$consumer_dir"
    CGO_ENABLED=1 \
    CGO_CFLAGS="-I$package_dir/include" \
    CGO_LDFLAGS="$native_library" \
    go run . "$package_dir/testdata/canonical_help.hex"
)
