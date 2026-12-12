#!/usr/bin/env bash
# Fetches the pinned cudarc crate source tarball used to generate
# `src/import_as_cuda` and `docs/compat/cudarc-<version>.md`.
#
# Output layout:
#   $HIPRC_CUDARC_DIR/cudarc-<version>/          extracted crate source
#   $HIPRC_CUDARC_DIR/cudarc-<version>/SOURCE    provenance (version, url, sha256)
#   $HIPRC_CUDARC_DIR/sources/cudarc-<version>.crate         cached tarball
#   $HIPRC_CUDARC_DIR/sources/cudarc-<version>.crate.sha256  sidecar checksum
#   $HIPRC_CUDARC_DIR/packages.tsv               <sha256>\t<url>
#
# Usage:
#   scripts/fetch-cudarc-source.sh [version]
#
# Environment:
#   HIPRC_CUDARC_DIR     output directory (default: ~/rocm/downloads/hiprc-cudarc)
#   HIPRC_CRATES_BASE    crate archive base URL (default: https://static.crates.io/crates)

set -euo pipefail

default_version="0.19.10"
output_dir="${HIPRC_CUDARC_DIR:-$HOME/rocm/downloads/hiprc-cudarc}"
crates_base="${HIPRC_CRATES_BASE:-https://static.crates.io/crates}"

usage() {
    sed -n '2,/^set -euo pipefail$/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
}

# Pinned crates.io archive checksums, one entry per supported cudarc release.
expected_sha256() {
    case "$1" in
        0.19.10) printf '%s\n' "7359bf1de037ddada72729c3acec9b040f3468400c6e9e740b01ba0cd2e89562" ;;
        *) return 1 ;;
    esac
}

version="$default_version"
if [ $# -gt 0 ]; then
    case "$1" in
        -h|--help) usage; exit 0 ;;
        -*) echo "unknown option: $1" >&2; exit 2 ;;
        *)
            if [ $# -gt 1 ]; then
                echo "expected at most one version argument" >&2
                exit 2
            fi
            version="$1"
            ;;
    esac
fi

case "$version" in
    ''|*[!0-9A-Za-z._-]*)
        echo "invalid cudarc version: $version" >&2
        exit 2
        ;;
esac

pinned_sha="$(expected_sha256 "$version")" || {
    echo "no pinned sha256 for cudarc $version in $0" >&2
    exit 1
}

mkdir -p "$output_dir/sources"
packages_manifest="$output_dir/packages.tsv"
touch "$packages_manifest"

tarball_name="cudarc-$version.crate"
cache="$output_dir/sources/$tarball_name"
sidecar="$cache.sha256"
url="$crates_base/cudarc/$tarball_name"

if [ -f "$cache" ]; then
    if [ -f "$sidecar" ]; then
        (cd "$output_dir/sources" && sha256sum -c "$(basename "$sidecar")" >/dev/null) || {
            echo "cached tarball sidecar mismatch: $cache" >&2
            exit 1
        }
    fi
    actual_sha="$(sha256sum "$cache" | cut -d' ' -f1)"
    if [ "$actual_sha" != "$pinned_sha" ]; then
        echo "cached tarball checksum mismatch: $cache (got $actual_sha, expected $pinned_sha)" >&2
        exit 1
    fi
    if [ ! -f "$sidecar" ]; then
        (cd "$output_dir/sources" && sha256sum "$tarball_name" >"$(basename "$sidecar")")
    fi
    echo "using cached cudarc $version tarball $cache" >&2
else
    echo "downloading $url" >&2
    part="$cache.part"
    rm -f "$part"
    curl -fsSL --retry 3 --retry-delay 2 --max-time 300 -o "$part" "$url" || {
        rm -f "$part"
        echo "failed to download $url" >&2
        exit 1
    }
    actual_sha="$(sha256sum "$part" | cut -d' ' -f1)"
    if [ "$actual_sha" != "$pinned_sha" ]; then
        rm -f "$part"
        echo "downloaded tarball checksum mismatch for $url (got $actual_sha, expected $pinned_sha)" >&2
        exit 1
    fi
    mv "$part" "$cache"
    (cd "$output_dir/sources" && sha256sum "$tarball_name" >"$(basename "$sidecar")")
fi

printf '%s\t%s\n' "$pinned_sha" "$url" >>"$packages_manifest"
sort -u -o "$packages_manifest" "$packages_manifest"

target="$output_dir/cudarc-$version"
work="$output_dir/sources/.extract-$version-$$"
rm -rf "$work"
mkdir -p "$work"
trap 'rm -rf "$work"' EXIT

tar --no-same-owner --no-same-permissions -xzf "$cache" -C "$work"
if [ ! -f "$work/cudarc-$version/Cargo.toml" ] || [ ! -d "$work/cudarc-$version/src" ]; then
    echo "unexpected archive layout in $cache" >&2
    exit 1
fi

rm -rf "$target"
mv "$work/cudarc-$version" "$target"
rm -rf "$work"
trap - EXIT

{
    printf 'version: %s\n' "$version"
    printf 'url: %s\n' "$url"
    printf 'sha256: %s\n' "$pinned_sha"
} >"$target/SOURCE"

echo "prepared cudarc $version source in $target" >&2
printf '%s\n' "$target"
