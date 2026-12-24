#!/usr/bin/env bash
set -euo pipefail

package_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
ffi_dir="$(cd -- "$package_dir/../../ffi" && pwd)"
zig_bin="${ZIG_BIN:-/home/msaraiva/.cache/conman/zig-x86_64-linux-0.15.2/zig}"
expected_header="6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207"
actual_header="$(sha256sum "$ffi_dir/include/rich_click.h" | cut -d' ' -f1)"
test "$actual_header" = "$expected_header"
scratch="$(mktemp -d /tmp/rich-click-zig-consumer.XXXXXX)"
trap 'rm -rf -- "$scratch"' EXIT

cp -R "$package_dir" "$scratch/rich-click-zig"
rm -rf -- "$scratch/rich-click-zig/.zig-cache" "$scratch/rich-click-zig/zig-out"
"$zig_bin" build --build-file "$scratch/rich-click-zig/build.zig" check \
  -Drich-click-ffi-include-dir="$ffi_dir/include" \
  -Drich-click-ffi-static="$ffi_dir/target/release/librich_click_ffi.a"
