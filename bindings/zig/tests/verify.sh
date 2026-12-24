#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)"
binding_dir="$project_dir/bindings/zig"
ffi_dir="$project_dir/ffi"
zig_bin="${ZIG_BIN:-/home/msaraiva/.cache/conman/zig-x86_64-linux-0.15.2/zig}"
expected_header="6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207"
actual_header="$(sha256sum "$ffi_dir/include/rich_click.h" | cut -d' ' -f1)"
test "$actual_header" = "$expected_header"

"$zig_bin" fmt --check "$binding_dir/build.zig" "$binding_dir/src/abi.zig" \
  "$binding_dir/src/rich_click.zig" "$binding_dir/tests/rich_click_test.zig" \
  "$binding_dir/examples/demo.zig"
"$zig_bin" build --build-file "$binding_dir/build.zig" test \
  -Drich-click-ffi-include-dir="$ffi_dir/include" \
  -Drich-click-ffi-static="$ffi_dir/target/release/librich_click_ffi.a"
ZIG_BIN="$zig_bin" bash "$binding_dir/tests/package_consumer.sh"

