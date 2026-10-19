#!/usr/bin/env bash
# Fetches ROCm header snapshots used to gate bindings by ABI node.
#
# The headers are sparse, shallow clones of the upstream ROCm repositories.
# Output layout:
#
#   $HIPRC_HEADERS_DIR/rocm-<tag>/include/{hip,hipblas,hipblaslt,hiprand}
#   $HIPRC_HEADERS_DIR/manifest.tsv    # <version>\t<include dir, relative>
#
# Usage:
#   scripts/fetch-rocm-headers.sh [tag ...]
#
# Environment:
#   HIPRC_HEADERS_DIR  output directory (default: ~/rocm/downloads/hiprc-rocm-headers)
#   HIPRC_GIT_BASE     repository base (default: git@github.com:ROCm)

set -euo pipefail

output_dir="${HIPRC_HEADERS_DIR:-$HOME/rocm/downloads/hiprc-rocm-headers}"
git_base="${HIPRC_GIT_BASE:-git@github.com:ROCm}"
tags=("$@")
if [ ${#tags[@]} -eq 0 ]; then
    tags=(6.4.4 7.0.2 7.2.4)
fi

repos=(HIP hipBLAS hipBLASLt hipRAND)

mkdir -p "$output_dir/sources"
manifest="$output_dir/manifest.tsv"
: >"$manifest.tmp"

fetch_repo() {
    local repo="$1" tag="$2" dest="$3" sparse_path="$4"

    if [ ! -d "$dest/.git" ]; then
        echo "cloning $repo $tag" >&2
        git clone -q --depth 1 --branch "rocm-$tag" --filter=blob:none \
            --sparse "$git_base/$repo.git" "$dest"
    fi
    git -C "$dest" sparse-checkout set "$sparse_path" >/dev/null
}

for tag in "${tags[@]}"; do
    target="$output_dir/rocm-$tag/include"
    rm -rf "$target"
    mkdir -p "$target"

    for repo in "${repos[@]}"; do
        work="$output_dir/sources/$repo-$tag"

        if [ "$repo" = HIP ]; then
            fetch_repo "$repo" "$tag" "$work" include
            cp -a "$work/include/hip" "$target/"
        elif [ "$repo" = hipBLAS ]; then
            fetch_repo "$repo" "$tag" "$work" library/include
            mkdir -p "$target/hipblas"
            cp -a "$work/library/include/hipblas.h" "$target/hipblas/"
            cp -a "$work/library/include/hipblas-common" "$target/" 2>/dev/null || true
        elif [ "$repo" = hipBLASLt ]; then
            fetch_repo "$repo" "$tag" "$work" library/include
            mkdir -p "$target/hipblaslt"
            cp -a "$work/library/include/." "$target/hipblaslt/"
        else
            fetch_repo "$repo" "$tag" "$work" library/include
            cp -a "$work/library/include/hiprand" "$target/"
        fi
    done

    # Manifest paths are relative so the tree can be moved.
    printf '%s\t%s\n' "$tag" "${target#"$output_dir"/}" >>"$manifest.tmp"
    echo "prepared ROCm $tag headers in $target" >&2
done

mv "$manifest.tmp" "$manifest"
echo "manifest: $manifest"
