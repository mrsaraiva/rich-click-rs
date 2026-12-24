#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
    echo "usage: $0 VERSION OUTPUT_DIR" >&2
    exit 2
fi

version=$1
output_dir=$2
if [[ ! $version =~ ^[0-9A-Za-z][0-9A-Za-z.+-]*$ ]]; then
    echo "invalid version: $version" >&2
    exit 2
fi

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd "$script_dir/../.." && pwd)
expected_header_hash=6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207
actual_header_hash=$(sha256sum "$repo_root/ffi/include/rich_click.h" | cut -d' ' -f1)
if [[ $actual_header_hash != "$expected_header_hash" ]]; then
    echo "rich-click-ffi header hash mismatch" >&2
    exit 1
fi

mkdir -p "$output_dir"
output_dir=$(cd "$output_dir" && pwd)
staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT

archive_root="rich-click-go-$version"
destination="$staging/$archive_root"
mkdir -p "$destination/cmd/demo" "$destination/include" "$destination/testdata"
cp "$script_dir"/*.go "$destination/"
cp "$script_dir/go.mod" "$script_dir/README.md" "$script_dir/package-release.sh" "$script_dir/verify-package.sh" "$destination/"
cp "$script_dir/cmd/demo/main.go" "$destination/cmd/demo/"
cp "$script_dir/testdata"/*.hex "$destination/testdata/"
cp "$repo_root/ffi/include/rich_click.h" "$destination/include/"
cp "$repo_root/LICENSE" "$destination/"

archive="$output_dir/$archive_root.tar.gz"
tar --sort=name --mtime='@0' --owner=0 --group=0 --numeric-owner \
    -C "$staging" -czf "$archive" "$archive_root"
printf '%s\n' "$archive"
