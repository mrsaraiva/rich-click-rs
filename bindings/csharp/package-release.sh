#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
    echo "usage: $0 <version> <output-dir>" >&2
    exit 2
fi

version=$1
output_dir=$2
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repository_root=$(cd -- "$script_dir/../.." && pwd)
project="$script_dir/src/RichClickRs/RichClickRs.csproj"
expected_header_hash=6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207

if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "version must be a stable SemVer triplet" >&2
    exit 2
fi
if [[ -z ${RICH_CLICK_RS_NATIVE_LIBRARY:-} || ! -f ${RICH_CLICK_RS_NATIVE_LIBRARY:-} ]]; then
    echo "RICH_CLICK_RS_NATIVE_LIBRARY must name the target-matching rich-click-ffi shared library" >&2
    exit 2
fi

managed_version=$(sed -n 's:.*<Version>\([^<]*\)</Version>.*:\1:p' "$script_dir/Directory.Build.props")
ffi_version=$(sed -n '0,/^version = /s/^version = "\([^"]*\)"/\1/p' "$repository_root/ffi/Cargo.toml")
header_hash=$(sha256sum "$repository_root/ffi/include/rich_click.h" | cut -d' ' -f1)
for observed in "$managed_version" "$ffi_version"; do
    if [[ $observed != "$version" ]]; then
        echo "version drift: requested $version but observed $observed" >&2
        exit 1
    fi
done
if [[ $header_hash != "$expected_header_hash" ]]; then
    echo "header drift: expected $expected_header_hash but observed $header_hash" >&2
    exit 1
fi

mkdir -p -- "$output_dir"
output_dir=$(cd -- "$output_dir" && pwd)
find "$output_dir" -maxdepth 1 -type f \( -name 'RichClickRs.Native.*.nupkg' -o -name 'RichClickRs.Native.*.snupkg' \) -delete
export SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH:-315532800}
dotnet pack "$project" \
    --configuration Release \
    --no-restore \
    --output "$output_dir" \
    -p:PackageVersion="$version" \
    -p:ContinuousIntegrationBuild=true

package="$output_dir/RichClickRs.Native.$version.nupkg"
test -f "$package"

normalize_dir=$(mktemp -d)
consumer_dir=$(mktemp -d)
trap 'rm -rf -- "$normalize_dir" "$consumer_dir"' EXIT
unzip -q "$package" -d "$normalize_dir"
core_dir="$normalize_dir/package/services/metadata/core-properties"
core_file=$(find "$core_dir" -maxdepth 1 -type f -name '*.psmdcp' -print -quit)
mv -- "$core_file" "$core_dir/richclickrs.psmdcp"
sed -E -i \
    -e 's#Target="/package/services/metadata/core-properties/[^"]+"#Target="/package/services/metadata/core-properties/richclickrs.psmdcp"#' \
    -e '/manifest/ s#Id="R[0-9A-F]+"#Id="RICHCLICKRS_MANIFEST"#' \
    -e '/metadata\/core-properties/ s#Id="R[0-9A-F]+"#Id="RICHCLICKRS_METADATA"#' \
    "$normalize_dir/_rels/.rels"
find "$normalize_dir" -type f -exec touch -d "@$SOURCE_DATE_EPOCH" {} +
normalized="$normalize_dir/normalized.nupkg"
(
    cd "$normalize_dir"
    find . -type f ! -name normalized.nupkg -printf '%P\0' \
        | LC_ALL=C sort -z \
        | xargs -0 zip -X -q "$normalized"
)
mv -- "$normalized" "$package"

contents=$(unzip -Z1 "$package")
for required in \
    "lib/net10.0/RichClickRs.dll" \
    "lib/net10.0/RichClickRs.xml" \
    "README.md" \
    "LICENSE"; do
    if ! grep -Fxq "$required" <<<"$contents"; then
        echo "package is missing $required" >&2
        exit 1
    fi
done
if grep -E '(^|/)(runtimes|native)/|\.(so|dylib|dll)$' <<<"$contents" | grep -vF 'lib/net10.0/RichClickRs.dll' >/dev/null; then
    echo "managed package must not contain native runtime assets" >&2
    exit 1
fi

cp -- "$script_dir/tests/package-consumer/PackageConsumer.csproj" "$consumer_dir/"
cp -- "$script_dir/tests/package-consumer/Program.cs" "$consumer_dir/"
mkdir -p -- "$consumer_dir/sentinel-bin" "$consumer_dir/nuget-packages" "$consumer_dir/dotnet-home"
printf '#!/bin/sh\ntouch %q\nexit 97\n' "$consumer_dir/cargo-called" >"$consumer_dir/sentinel-bin/cargo"
chmod +x "$consumer_dir/sentinel-bin/cargo"
(
    cd "$consumer_dir"
    export PATH="$consumer_dir/sentinel-bin:$PATH"
    export NUGET_PACKAGES="$consumer_dir/nuget-packages"
    export DOTNET_CLI_HOME="$consumer_dir/dotnet-home"
    dotnet restore PackageConsumer.csproj --no-cache --source "$output_dir"
    dotnet build PackageConsumer.csproj --configuration Release --no-restore
    load_output=$(env -u RICH_CLICK_RS_NATIVE_LIBRARY \
        dotnet run --project PackageConsumer.csproj --configuration Release --no-build --no-restore -- load-only)
    if [[ $load_output != 'RichClickRs' ]]; then
        echo "load-only external consumer output mismatch: $load_output" >&2
        exit 1
    fi
    consumer_output=$(dotnet run --project PackageConsumer.csproj --configuration Release --no-build --no-restore)
    if [[ $consumer_output != '0.1:ready' ]]; then
        echo "extracted package consumer output mismatch: $consumer_output" >&2
        exit 1
    fi
)
if [[ -e $consumer_dir/cargo-called ]]; then
    echo "C# package restore/build/load unexpectedly invoked Cargo" >&2
    exit 1
fi

printf '%s\n' "$package"
