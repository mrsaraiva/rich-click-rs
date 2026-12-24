#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
project_dir="$(cd -- "$script_dir/.." && pwd)"
candidate_dir="$script_dir/target/release"
shared_library="$candidate_dir/librich_click_ffi.so"
static_library="$candidate_dir/librich_click_ffi.a"
help_fixture="$project_dir/snapshot-renderer/tests/fixtures/canonical_help.hex"
error_fixture="$project_dir/snapshot-renderer/tests/fixtures/canonical_error.hex"
scratch="$(mktemp -d /tmp/rich-click-ffi-production.XXXXXX)"
trap 'rm -rf -- "$scratch"' EXIT

cargo build --manifest-path "$script_dir/Cargo.toml" --release
test -f "$shared_library"
test -f "$static_library"

cc -std=c11 -Wall -Wextra -Wpedantic -Werror \
    -I "$script_dir/include" "$script_dir/tests/c_smoke.c" \
    -L "$candidate_dir" -lrich_click_ffi -Wl,-rpath,"$candidate_dir" \
    -o "$scratch/c_smoke"
"$scratch/c_smoke" "$help_fixture" "$error_fixture"

c++ -std=c++17 -Wall -Wextra -Wpedantic -Werror -pthread \
    -I "$script_dir/include" "$script_dir/tests/cpp_smoke.cpp" \
    -L "$candidate_dir" -lrich_click_ffi -Wl,-rpath,"$candidate_dir" \
    -o "$scratch/cpp_smoke"
"$scratch/cpp_smoke" "$help_fixture" "$error_fixture"

cc -std=c11 -Wall -Wextra -Wpedantic -Werror \
    -I "$script_dir/include" "$script_dir/tests/c_smoke.c" \
    "$static_library" -ldl -lpthread -lm -o "$scratch/c_static_smoke"
"$scratch/c_static_smoke" "$help_fixture" "$error_fixture"

c++ -std=c++17 -Wall -Wextra -Wpedantic -Werror -pthread \
    -I "$script_dir/include" "$script_dir/tests/cpp_smoke.cpp" \
    "$static_library" -ldl -lpthread -lm -o "$scratch/cpp_static_smoke"
"$scratch/cpp_static_smoke" "$help_fixture" "$error_fixture"

clang -std=c11 -Wall -Wextra -Wpedantic -Werror \
    -fsanitize=address,undefined -fno-omit-frame-pointer \
    -I "$script_dir/include" "$script_dir/tests/c_smoke.c" \
    -L "$candidate_dir" -lrich_click_ffi -Wl,-rpath,"$candidate_dir" \
    -o "$scratch/c_sanitized"
"$scratch/c_sanitized" "$help_fixture" "$error_fixture"

clang++ -std=c++17 -Wall -Wextra -Wpedantic -Werror -pthread \
    -fsanitize=address,undefined -fno-omit-frame-pointer \
    -I "$script_dir/include" "$script_dir/tests/cpp_smoke.cpp" \
    -L "$candidate_dir" -lrich_click_ffi -Wl,-rpath,"$candidate_dir" \
    -o "$scratch/cpp_sanitized"
"$scratch/cpp_sanitized" "$help_fixture" "$error_fixture"

valgrind --quiet --error-exitcode=99 --leak-check=full \
    --show-leak-kinds=definite,indirect --errors-for-leak-kinds=definite,indirect \
    "$scratch/c_smoke" "$help_fixture" "$error_fixture"
valgrind --quiet --error-exitcode=99 --leak-check=full \
    --show-leak-kinds=definite,indirect --errors-for-leak-kinds=definite,indirect \
    "$scratch/cpp_smoke" "$help_fixture" "$error_fixture"

nm -D --defined-only "$shared_library" \
    | awk '$3 ~ /^rich_click_/ {print $3}' | sort -u > "$scratch/exported.txt"
nm -D --defined-only "$shared_library" \
    | awk '$3 ~ /^click_/ {print $3}' | sort -u > "$scratch/exported_click.txt"
sort -u "$script_dir/expected_symbols.txt" > "$scratch/expected.txt"
diff -u "$scratch/expected.txt" "$scratch/exported.txt"
test ! -s "$scratch/exported_click.txt"

cc -E -P -x c "$script_dir/include/rich_click.h" \
    | grep -Eo 'rich_click_[A-Za-z0-9_]+' | sort -u > "$scratch/header.txt"
diff -u "$scratch/expected.txt" "$scratch/header.txt"

printf 'RICH_CLICK_FFI_SHARED_SHA256=%s\n' "$(sha256sum "$shared_library" | awk '{print $1}')"
printf 'RICH_CLICK_FFI_STATIC_SHA256=%s\n' "$(sha256sum "$static_library" | awk '{print $1}')"
printf 'RICH_CLICK_FFI_HEADER_SHA256=%s\n' "$(sha256sum "$script_dir/include/rich_click.h" | awk '{print $1}')"
printf 'RICH_CLICK_FFI_EXPORTED_SYMBOLS=%s\n' "$(wc -l < "$scratch/exported.txt" | tr -d ' ')"
printf '%s\n' 'RICH_CLICK_FFI_C11=PASS' 'RICH_CLICK_FFI_CPP17_RAII=PASS' \
    'RICH_CLICK_FFI_STATIC=PASS' 'RICH_CLICK_FFI_ASAN_UBSAN=PASS' \
    'RICH_CLICK_FFI_VALGRIND=PASS' 'RICH_CLICK_FFI_SYMBOL_INVENTORY=PASS' \
    'RICH_CLICK_FFI_NO_CLICK_EXPORTS=PASS'
