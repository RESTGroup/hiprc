#!/usr/bin/env bash
# Fetches ROCm header snapshots used as the binding-generation source.
#
# Each snapshot is a normalized include tree:
#
#   $HIPRC_HEADERS_DIR/rocm-<version>/include/{hip,hipblas,hipblas-common,
#       hipblaslt,hiprand,hiptensor,rccl,rocrand,roctracer,hipsparselt,
#       hipsolver}
#
# hipfile: amdrocm-hipfile-dev (Radeon channels) and hipfile-dev (mainline,
# when present) carry include/hipfile.h at the include root.
#
# hipsparselt: hipsparselt-dev (mainline) and amdrocm-sparse-dev (Radeon
# channels) carry include/hipsparselt.
#
# rccl: mainline rccl-dev packages ship include/rccl for 6.4-7.2 only; the
# Radeon channels carry no rccl headers, so later snapshots bind RCCL from
# the 7.2-era union (RCCL keeps the NCCL 2.x ABI).
#   $HIPRC_HEADERS_DIR/manifest.tsv     # <version>\t<include dir, relative>
#   $HIPRC_HEADERS_DIR/packages.tsv     # <sha256>\t<package url>
#
# Each snapshot's include tree carries SHA256SUMS; verify it with:
#   (cd "$HIPRC_HEADERS_DIR/rocm-<version>/include" && sha256sum -c SHA256SUMS)
#
# Usage:
#   scripts/fetch-rocm-headers.sh [release ...]
#   scripts/fetch-rocm-headers.sh --source git [tag ...]
#   scripts/fetch-rocm-headers.sh --from-install /opt/rocm/core-7.14
#   scripts/fetch-rocm-headers.sh --dtk 26.10
#   scripts/fetch-rocm-headers.sh --dtk 26.10 --dtk-url <tarball url>
#
# By default releases are assembled from the official ROCm/Radeon package
# repositories: the `-dev` component packages are downloaded and their include
# trees extracted, no root access or installed ROCm is needed. Release names
# are the ROCm versions (`6.4.4`, `7.0.2`, `7.2.4`, `7.14`, `10.0`, `10.1`,
# `10.2`); Radeon package channels are discovered automatically. `--source git` sparse-clones
# upstream release tags instead. `--from-install` copies an installed tree.
#
# DTK is opt-in. --dtk downloads Hygon's monolithic tarball, extracts a
# curated set of public component include trees (plus the archive's top-level
# include), merges them into $HIPRC_HEADERS_DIR/dtk-<version>/include, and
# records that snapshot in manifest.tsv. With no --dtk, behavior is unchanged
# and only ROCm is fetched.
#
# Environment:
#   HIPRC_HEADERS_DIR    output directory (default: ~/rocm/downloads/hiprc-rocm-headers)
#   HIPRC_REPO_BASE      package repository base (default: https://repo.radeon.com)
#   HIPRC_GIT_BASE       repository base (default: https://github.com/ROCm)
#   HIPRC_DTK_TIMEOUT    download timeout seconds for --dtk (default: 7200)

set -euo pipefail

output_dir="${HIPRC_HEADERS_DIR:-$HOME/rocm/downloads/hiprc-rocm-headers}"
repo_base="${HIPRC_REPO_BASE:-https://repo.radeon.com}"
git_base="${HIPRC_GIT_BASE:-https://github.com/ROCm}"
source_kind="packages"
from_install=""
dtk_version=""
dtk_url=""
releases=()

usage() {
    sed -n '2,/^set -euo pipefail$/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
    case "$1" in
        --source) source_kind="$2"; shift 2 ;;
        --source=*) source_kind="${1#*=}"; shift ;;
        --from-install) from_install="$2"; shift 2 ;;
        --from-install=*) from_install="${1#*=}"; shift ;;
        --dtk)
            [ $# -ge 2 ] || { echo "--dtk requires a version" >&2; exit 2; }
            dtk_version="$2"; shift 2 ;;
        --dtk=*) dtk_version="${1#*=}"; shift ;;
        --dtk-url)
            [ $# -ge 2 ] || { echo "--dtk-url requires a URL" >&2; exit 2; }
            dtk_url="$2"; shift 2 ;;
        --dtk-url=*) dtk_url="${1#*=}"; shift ;;
        -h|--help) usage; exit 0 ;;
        *) releases+=("$1"); shift ;;
    esac
done

case "$source_kind" in
    packages|git) ;;
    *) echo "unknown source: $source_kind (expected packages or git)" >&2; exit 2 ;;
esac

if [ -n "$dtk_url" ] && [ -z "$dtk_version" ]; then
    echo "--dtk-url requires --dtk <version>" >&2
    exit 2
fi

if [ -n "$dtk_version" ]; then
    case "$dtk_version" in
        ''|*[!0-9A-Za-z._-]*)
            echo "invalid DTK version: $dtk_version" >&2
            exit 2
            ;;
    esac
    if [ -n "$from_install" ] || [ ${#releases[@]} -gt 0 ] || [ "$source_kind" != packages ]; then
        echo "--dtk cannot be combined with release arguments, --source, or --from-install" >&2
        exit 2
    fi
fi

mkdir -p "$output_dir/sources"
manifest="$output_dir/manifest.tsv"
packages_manifest="$output_dir/packages.tsv"
touch "$manifest" "$packages_manifest"

append_manifest() { # <version> <relative include dir>
    local version="$1" include="$2" tmp="$manifest.tmp"
    # One snapshot per toolkit minor (the ABI node granularity); this also
    # replaces older labels from another source, such as 7.14.60850 or
    # dtk-26.04.0 when dtk-26.04.1 arrives. Families are kept separate so a
    # ROCm and a DTK release with the same number do not evict each other.
    awk -F'\t' -v version="$version" '
        function family(label) { return label ~ /^dtk-/ ? "dtk" : "rocm" }
        function minor(label,   parts) {
            sub(/^(dtk|rocm)-/, "", label)
            split(label, parts, ".")
            return parts[1] "." parts[2]
        }
        $1 != version && !(family($1) == family(version) && minor($1) == minor(version)) {
            print
        }' "$manifest" >"$tmp"
    printf '%s\t%s\n' "$version" "$include" >>"$tmp"
    sort -t$'\t' -k1,1V "$tmp" >"$manifest"
    rm -f "$tmp"
}

# ---------------------------------------------------------------------------
# Official package repositories
# ---------------------------------------------------------------------------

url_exists() { # <url>
    curl -fsS -o /dev/null --max-time 30 "$1" 2>/dev/null
}

list_debs() { # <listing url> [filename prefix]
    local listing
    listing="$(curl -fsS --max-time 30 "$1")" || return 1
    printf '%s\n' "$listing" |
        grep -oE 'href="[^"]+\.deb"' |
        sed 's/^href="//;s/"$//' |
        grep -E '^[^/]+_amd64\.deb$' |
        if [ -n "${2:-}" ]; then grep -F "$2"; else cat; fi
}

pick_deb() { # <listing url> [prefix] -> newest preferred Ubuntu build
    local debs matches
    debs="$(list_debs "$@")" || return 1
    matches="$(printf '%s\n' "$debs" | grep -E '24\.04_amd64\.deb$' || true)"
    [ -n "$matches" ] || matches="$(printf '%s\n' "$debs" | grep -E '22\.04_amd64\.deb$' || true)"
    [ -n "$matches" ] || matches="$debs"
    printf '%s\n' "$matches" | sort -V | tail -n1
}

extract_deb() { # <deb> <destination root>
    if command -v dpkg-deb >/dev/null 2>&1; then
        dpkg-deb -x "$1" "$2"
        return
    fi
    local work
    work="$(mktemp -d)"
    (cd "$work" && ar x "$1")
    local data
    data="$(find "$work" -maxdepth 1 -name 'data.tar.*' | head -n1)"
    [ -n "$data" ] || { echo "no data archive in $1" >&2; exit 1; }
    tar --no-same-owner --no-same-permissions --no-absolute-names -xf "$data" -C "$2"
    rm -rf "$work"
}

find_radeon_channel() { # <major.minor> -> channel
    local minor="$1" channel listing
    listing="$(curl -fsS --max-time 30 "$repo_base/rocmradeon/apt/")" || return 1
    while IFS= read -r channel; do
        [ -n "$channel" ] || continue
        if url_exists "$repo_base/rocmradeon/apt/$channel/pool/main/a/amdrocm-runtime-dev$minor/"; then
            printf '%s\n' "$channel"
            return 0
        fi
    done < <(printf '%s\n' "$listing" |
        grep -oE 'href="[0-9]+\.[0-9]+/"' |
        sed 's/^href="//;s/"$//;s/\/$//' |
        sort -Vr)
    return 1
}

locate_include() { # <extracted root>
    local candidate
    while IFS= read -r candidate; do
        if [ -f "$candidate/hip/hip_version.h" ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done < <(find "$1" -type d -name include | sort)
    return 1
}

write_snapshot_checksums() { # <include dir>
    (cd "$1" && find . -type f ! -name SHA256SUMS -print0 | sort -z | xargs -0 sha256sum) \
        >"$1/SHA256SUMS"
}

copy_include_tree() { # <source include> <target include>
    local source="$1" target="$2" dir
    mkdir -p "$target"
    # hipfile.h installs flat at the include root.
    if [ -f "$source/hipfile.h" ]; then
        cp -a "$source/hipfile.h" "$target/"
    fi
    for dir in hip hipblas hipblas-common hipblaslt hipfft hiprand hiptensor rccl roctracer rocrand hipsparselt hipsparse hipsolver rocblas rocsolver miopen rocprofiler-sdk rocprofiler-sdk-roctx hsakmt hsa; do
        if [ -d "$source/$dir" ]; then
            cp -a "$source/$dir" "$target/"
        fi
    done

    # Older hipBLASLt packages install the headers flat; hipblaslt.h still
    # includes them as <hipblaslt/...>, so rearrange them.
    if [ ! -d "$target/hipblaslt" ]; then
        mkdir -p "$target/hipblaslt"
        cp -a "$source"/hipblaslt*.h "$target/hipblaslt/" 2>/dev/null || true
    fi
    if [ ! -f "$target/hipblas-common/hipblas-common.h" ] &&
       [ -f "$source/hipblas-common.h" ]; then
        mkdir -p "$target/hipblas-common"
        cp -a "$source/hipblas-common.h" "$target/hipblas-common/"
    fi
}

download_package() { # <base pool url> <package dir> <cache dir> <prefix>
    local pool="$1" package="$2" cache="$3" prefix="$4"
    local url deb
    url="$pool/$package/"
    deb="$(pick_deb "$url" "$prefix")" || {
        echo "no .deb found at $url" >&2
        exit 1
    }
    if [ -f "$cache/$deb" ]; then
        (cd "$cache" && sha256sum -c "$deb.sha256" >/dev/null) || {
            echo "cached package checksum mismatch: $cache/$deb" >&2
            exit 1
        }
    else
        echo "downloading $deb" >&2
        curl -fsS --max-time 600 -o "$cache/$deb.part" "$url/$deb"
        mv "$cache/$deb.part" "$cache/$deb"
        (cd "$cache" && sha256sum "$deb" >"$deb.sha256")
    fi
    local digest
    digest="$(cut -d' ' -f1 "$cache/$deb.sha256")"
    printf '%s\t%s\n' "$digest" "$url/$deb" >>"$packages_manifest"
    sort -u -o "$packages_manifest" "$packages_manifest"
    printf '%s\n' "$cache/$deb"
}

snapshot_packages() { # <release>
    local release="$1" minor work target include label cache deb channel
    local debs=()
    minor="$(printf '%s\n' "$release" | cut -d. -f1-2)"
    cache="$output_dir/debs/$release"
    mkdir -p "$cache"

    if url_exists "$repo_base/rocm/apt/$release/"; then
        # Mainline ROCm repository: one versioned package per component.
        # A leading "?" marks an optional package: hipTensor ships from 7.2.
        local pool="$repo_base/rocm/apt/$release/pool/main"
        for spec in \
            "h/hip-dev$release" \
            "h/hipblas-dev$release" \
            "h/hipblas-common-dev$release" \
            "h/hipblaslt-dev$release" \
            "h/hipfft-dev$release" \
            "h/hiprand-dev$release" \
            "?h/hiptensor-dev$release" \
            "?r/roctracer-dev$release" \
            "?r/rccl-dev$release" \
            "?h/hipfile-dev$release" \
            "?h/hipsparselt-dev$release" \
            "?h/hipsparse-dev$release" \
            "?h/hipsolver-dev$release" \
            "?r/rocblas-dev$release" \
            "?r/rocsolver-dev$release" \
            "?m/miopen-hip-dev$release" \
            "?r/rocprofiler-dev$release" \
            "?r/rocm-dev$release" \
            "r/rocrand-dev$release"; do
            if [ "${spec#\?}" != "$spec" ]; then
                spec="${spec#\?}"
                if ! url_exists "$pool/$spec/"; then
                    echo "warning: optional package $(basename "$spec") not present for ROCm $release" >&2
                    continue
                fi
            fi
            deb="$(download_package "$pool/$(dirname "$spec")" "$(basename "$spec")" "$cache" "$(basename "$spec")_")"
            debs+=("$deb")
        done
        label="$release"
    else
        # Radeon Software repository: channels such as 26.13 ship ROCm 7.14.
        channel="$(find_radeon_channel "$minor")" || {
            echo "no ROCm $minor headers found in $repo_base/rocmradeon/apt/" >&2
            exit 1
        }
        local pool="$repo_base/rocmradeon/apt/$channel/pool/main/a"
        for package in \
            "amdrocm-runtime-dev$minor" \
            "amdrocm-blas-dev$minor" \
            "amdrocm-fft-dev$minor" \
            "amdrocm-hipblas-common-dev$minor" \
            "amdrocm-rand-dev$minor" \
            "amdrocm-hiptensor-dev$minor" \
            "amdrocm-profiler-base$minor" \
            "amdrocm-hipfile-dev$minor" \
            "amdrocm-sparse-dev$minor" \
            "amdrocm-solver-dev$minor" \
            "amdrocm-dnn-dev$minor" \
            "amdrocm-core-dev$minor"; do
            if ! url_exists "$pool/$package/"; then
                # Some Radeon channels ship core only (7.13 has no BLAS or
                # RAND packages); the snapshot then carries HIP headers only.
                echo "warning: no $package package for ROCm $minor" >&2
                continue
            fi
            deb="$(download_package "$pool" "$package" "$cache" "${package}_")"
            debs+=("$deb")
        done
        [ ${#debs[@]} -gt 0 ] || {
            echo "no packages found for ROCm $minor in channel $channel" >&2
            exit 1
        }
        # The package version is the ROCm release version (10.x no longer
        # shares HIP's major), e.g. 10.0.0~pre4-... -> 10.0.0.
        local first="${debs[0]}"
        label="$(basename "$first" | sed -E 's/^[^_]+_([0-9]+\.[0-9]+\.[0-9]+).*/\1/')"
        echo "ROCm $release uses Radeon channel $channel (package $label)" >&2
    fi

    work="$output_dir/sources/package-$release"
    rm -rf "$work"
    mkdir -p "$work/root"
    for deb in "${debs[@]}"; do
        extract_deb "$deb" "$work/root"
    done
    include="$(locate_include "$work/root")" || {
        echo "no include/hip/hip_version.h in packages for ROCm $release" >&2
        exit 1
    }

    target="$output_dir/rocm-$label/include"
    rm -rf "$target"
    copy_include_tree "$include" "$target"
    write_snapshot_checksums "$target"

    append_manifest "$label" "rocm-$label/include"
    echo "prepared ROCm $label headers from packages in $target" >&2
}

# ---------------------------------------------------------------------------
# Upstream Git tags
# ---------------------------------------------------------------------------

fetch_repo() { # <repo> <tag> <dest> <sparse path...>
    local repo="$1" tag="$2" dest="$3"
    shift 3

    if [ ! -d "$dest/.git" ]; then
        echo "cloning $repo rocm-$tag" >&2
        git clone -q --depth 1 --branch "rocm-$tag" --filter=blob:none \
            --sparse "$git_base/$repo.git" "$dest"
    else
        # Reused checkouts must point at the requested repository and tag,
        # not whatever an earlier run left behind.
        [ "$(git -C "$dest" remote get-url origin)" = "$git_base/$repo.git" ] || {
            echo "$dest has an unexpected origin" >&2
            exit 1
        }
        git -C "$dest" fetch -q --depth 1 --force origin \
            "refs/tags/rocm-$tag:refs/tags/rocm-$tag"
        git -C "$dest" checkout -q -f "refs/tags/rocm-$tag"
    fi
    [ "$(git -C "$dest" describe --tags --exact-match HEAD 2>/dev/null || true)" = "rocm-$tag" ] || {
        echo "$dest is not at tag rocm-$tag" >&2
        exit 1
    }
    git -C "$dest" sparse-checkout set "$@" >/dev/null
}

render_version_header() { # <template> <output> <major> <minor> <patch>
    local template="$1" output="$2"
    local major="$3" minor="$4" patch="$5"
    sed -e "s/@[A-Za-z0-9_]*_VERSION_MAJOR@/$major/" \
        -e "s/@[A-Za-z0-9_]*_VERSION_MINOR@/$minor/" \
        -e "s/@[A-Za-z0-9_]*_VERSION_PATCH@/$patch/" \
        -e "s/@[A-Za-z0-9_]*_VERSION_TWEAK@/0/" \
        -e "s/@[A-Za-z0-9_]*_VERSION_NUMBER@/$((major * 100000 + minor * 100 + patch))/" \
        -e "s/@[A-Za-z0-9_]*@//g" \
        "$template" >"$output"
}

write_hip_version() { # <hip source tree> <target include>
    local work="$1" target="$2"
    local major minor patch field
    major="$(awk '$0 == "#HIP_VERSION_MAJOR" { getline; print; exit }' "$work/VERSION")"
    minor="$(awk '$0 == "#HIP_VERSION_MINOR" { getline; print; exit }' "$work/VERSION")"
    patch="$(awk '$0 == "#HIP_VERSION_PATCH" { getline; print; exit }' "$work/VERSION")"
    [ -n "$major" ] && [ -n "$minor" ] && [ -n "$patch" ] || {
        echo "cannot read HIP version from $work/VERSION" >&2
        exit 1
    }
    cat >"$target/hip/hip_version.h" <<EOF
// Generated by fetch-rocm-headers.sh from the HIP VERSION file.
#ifndef HIP_VERSION_H
#define HIP_VERSION_H

#define HIP_VERSION_MAJOR $major
#define HIP_VERSION_MINOR $minor
#define HIP_VERSION_PATCH $patch
#define HIP_VERSION_GITHASH "0000000"
#define HIP_VERSION_BUILD_ID 0
#define HIP_VERSION_BUILD_NAME ""
#define HIP_VERSION (HIP_VERSION_MAJOR * 10000000 + HIP_VERSION_MINOR * 100000 + HIP_VERSION_PATCH)

#endif
EOF
}

snapshot_tag() { # <tag>
    local tag="$1" target major minor patch work

    IFS=. read -r major minor patch <<<"$tag"
    patch="${patch:-0}"
    target="$output_dir/rocm-$tag/include"
    rm -rf "$target"
    mkdir -p "$target"

    work="$output_dir/sources/HIP-$tag"
    fetch_repo HIP "$tag" "$work" include
    cp -a "$work/include/hip" "$target/"
    write_hip_version "$work" "$target"

    # AMD platform headers live in the CLR repository.
    work="$output_dir/sources/clr-$tag"
    fetch_repo clr "$tag" "$work" hipamd/include
    cp -a "$work/hipamd/include/hip/amd_detail" "$target/hip/"

    work="$output_dir/sources/hipBLAS-$tag"
    fetch_repo hipBLAS "$tag" "$work" library/include
    mkdir -p "$target/hipblas"
    cp -a "$work/library/include/hipblas.h" "$target/hipblas/"
    render_version_header "$work/library/include/hipblas-version.h.in" \
        "$target/hipblas/hipblas-version.h" "$major" "$minor" "$patch"
    # CMake generates this export header; hipblas.h includes it by path.
    cat >"$target/hipblas/hipblas-export.h" <<'EOF'
#ifndef HIPBLAS_EXPORT_H
#define HIPBLAS_EXPORT_H

#ifdef HIPBLAS_STATIC_DEFINE
#  define HIPBLAS_EXPORT
#  define HIPBLAS_NO_EXPORT
#else
#  define HIPBLAS_EXPORT __attribute__((visibility("default")))
#  define HIPBLAS_NO_EXPORT __attribute__((visibility("hidden")))
#endif

#ifndef HIPBLAS_DEPRECATED
#  define HIPBLAS_DEPRECATED __attribute__((__deprecated__))
#endif
#ifndef HIPBLAS_DEPRECATED_EXPORT
#  define HIPBLAS_DEPRECATED_EXPORT HIPBLAS_EXPORT HIPBLAS_DEPRECATED
#endif
#ifndef HIPBLAS_DEPRECATED_NO_EXPORT
#  define HIPBLAS_DEPRECATED_NO_EXPORT HIPBLAS_NO_EXPORT HIPBLAS_DEPRECATED
#endif

#endif /* HIPBLAS_EXPORT_H */
EOF

    work="$output_dir/sources/hipBLAS-common-$tag"
    fetch_repo hipBLAS-common "$tag" "$work" library/include include
    if [ -d "$work/library/include/hipblas-common" ]; then
        cp -a "$work/library/include/hipblas-common" "$target/"
    elif [ -d "$work/include/hipblas-common" ]; then
        cp -a "$work/include/hipblas-common" "$target/"
    else
        # Older releases ship a single header; hipblas.h includes it by path.
        mkdir -p "$target/hipblas-common"
        cp -a "$work/library/include/hipblas-common.h" "$target/hipblas-common/"
    fi

    work="$output_dir/sources/hipBLASLt-$tag"
    fetch_repo hipBLASLt "$tag" "$work" library/include
    mkdir -p "$target/hipblaslt"
    if [ -d "$work/library/include/hipblaslt" ]; then
        # Newer releases nest the headers under a hipblaslt/ directory.
        cp -a "$work/library/include/hipblaslt/." "$target/hipblaslt/"
    else
        cp -a "$work/library/include/." "$target/hipblaslt/"
    fi
    local template="$target/hipblaslt/hipblaslt-version.h.in"
    [ -f "$template" ] || template="$work/library/include/hipblaslt-version.h.in"
    render_version_header "$template" \
        "$target/hipblaslt/hipblaslt-version.h" "$major" "$minor" "$patch"
    cat >"$target/hipblaslt/hipblaslt-export.h" <<'EOF'
#ifndef HIPBLASLT_EXPORT_H
#define HIPBLASLT_EXPORT_H

#ifdef HIPBLASLT_STATIC_DEFINE
#  define HIPBLASLT_EXPORT
#  define HIPBLASLT_NO_EXPORT
#else
#  define HIPBLASLT_EXPORT __attribute__((visibility("default")))
#  define HIPBLASLT_NO_EXPORT __attribute__((visibility("hidden")))
#endif

#ifndef HIPBLASLT_DEPRECATED
#  define HIPBLASLT_DEPRECATED __attribute__((__deprecated__))
#endif
#ifndef HIPBLASLT_DEPRECATED_EXPORT
#  define HIPBLASLT_DEPRECATED_EXPORT HIPBLASLT_EXPORT HIPBLASLT_DEPRECATED
#endif
#ifndef HIPBLASLT_DEPRECATED_NO_EXPORT
#  define HIPBLASLT_DEPRECATED_NO_EXPORT HIPBLASLT_NO_EXPORT HIPBLASLT_DEPRECATED
#endif

#endif /* HIPBLASLT_EXPORT_H */
EOF

    work="$output_dir/sources/hipFFT-$tag"
    fetch_repo hipFFT "$tag" "$work" library/include
    cp -a "$work/library/include/hipfft" "$target/"
    render_version_header "$target/hipfft/hipfft-version.h.in" \
        "$target/hipfft/hipfft-version.h" "$major" "$minor" "$patch"
    cat >"$target/hipfft/hipfft-export.h" <<'EOF'
#ifndef HIPFFT_EXPORT_H
#define HIPFFT_EXPORT_H

#ifdef HIPFFT_STATIC_DEFINE
#  define HIPFFT_EXPORT
#  define HIPFFT_NO_EXPORT
#else
#  ifndef HIPFFT_EXPORT
#    define HIPFFT_EXPORT __attribute__((visibility("default")))
#  endif
#  ifndef HIPFFT_NO_EXPORT
#    define HIPFFT_NO_EXPORT __attribute__((visibility("hidden")))
#  endif
#endif

#ifndef HIPFFT_DEPRECATED
#  define HIPFFT_DEPRECATED __attribute__((__deprecated__))
#endif
#ifndef HIPFFT_DEPRECATED_EXPORT
#  define HIPFFT_DEPRECATED_EXPORT HIPFFT_EXPORT HIPFFT_DEPRECATED
#endif
#ifndef HIPFFT_DEPRECATED_NO_EXPORT
#  define HIPFFT_DEPRECATED_NO_EXPORT HIPFFT_NO_EXPORT HIPFFT_DEPRECATED
#endif

#endif /* HIPFFT_EXPORT_H */
EOF

    work="$output_dir/sources/hipRAND-$tag"
    fetch_repo hipRAND "$tag" "$work" library/include
    cp -a "$work/library/include/hiprand" "$target/"
    render_version_header "$target/hiprand/hiprand_version.h.in" \
        "$target/hiprand/hiprand_version.h" "$major" "$minor" "$patch"

    # hipTensor moved into the rocm-libraries monorepo; its C API exists from
    # ROCm 7.2 (hipTensor 2.2.0) only, so older tags carry no hiptensor tree.
    work="$output_dir/sources/rocm-libraries-$tag"
    fetch_repo rocm-libraries "$tag" "$work" projects/hiptensor/library/include
    if [ -d "$work/projects/hiptensor/library/include/hiptensor" ]; then
        cp -a "$work/projects/hiptensor/library/include/hiptensor" "$target/"
        render_version_header \
            "$target/hiptensor/internal/hiptensor-version.h.in" \
            "$target/hiptensor/internal/hiptensor-version.h" \
            "$major" "$minor" "$patch"
        cat >"$target/hiptensor/internal/hiptensor-export.h" <<'EOF'
#ifndef HIPTENSOR_EXPORT_H
#define HIPTENSOR_EXPORT_H

#ifdef HIPTENSOR_STATIC_DEFINE
#  define HIPTENSOR_EXPORT
#  define HIPTENSOR_NO_EXPORT
#else
#  ifndef HIPTENSOR_EXPORT
#    define HIPTENSOR_EXPORT __attribute__((visibility("default")))
#  endif
#  ifndef HIPTENSOR_NO_EXPORT
#    define HIPTENSOR_NO_EXPORT __attribute__((visibility("hidden")))
#  endif
#endif

#endif /* HIPTENSOR_EXPORT_H */
EOF
    else
        echo "warning: no hiptensor headers in rocm-libraries tag $tag" >&2
    fi

    work="$output_dir/sources/rocRAND-$tag"
    fetch_repo rocRAND "$tag" "$work" library/include
    cp -a "$work/library/include/rocrand" "$target/"
    render_version_header "$target/rocrand/rocrand_version.h.in" \
        "$target/rocrand/rocrand_version.h" "$major" "$minor" "$patch"

    write_snapshot_checksums "$target"
    append_manifest "$tag" "rocm-$tag/include"
    echo "prepared ROCm $tag headers in $target" >&2
}

# ---------------------------------------------------------------------------
# DTK
# ---------------------------------------------------------------------------

snapshot_dtk() { # <version>
    local version="$1"
    local url work target version_header source_include timeout archive archive_bytes

    url="${dtk_url:-https://download.sourcefind.cn:65024/file/1/DTK-$version/Ubuntu22.04/DTK-$version-Ubuntu22.04-x86_64.tar.gz}"
    timeout="${HIPRC_DTK_TIMEOUT:-7200}"
    case "$timeout" in
        ''|*[!0-9]*|0)
            echo "HIPRC_DTK_TIMEOUT must be a positive integer" >&2
            exit 2
            ;;
    esac
    archive="$output_dir/sources/dtk-$version.tar.gz"
    work="$output_dir/sources/dtk-$version-extract"
    target="$output_dir/dtk-$version/include"

    if [ -s "$archive" ] && gzip -t "$archive" 2>/dev/null; then
        echo "using cached DTK archive $archive" >&2
    else
        rm -f "$archive"
        echo "downloading $url" >&2
        curl -fL --retry 3 --retry-delay 2 --max-time "$timeout" \
            -o "$archive" "$url" || {
            echo "failed to download $url" >&2
            exit 1
        }
        gzip -t "$archive" || {
            echo "downloaded archive is incomplete or corrupt: $archive" >&2
            exit 1
        }
    fi

    rm -rf "$work"
    mkdir -p "$work/root"
    trap "rm -rf $(printf '%q' "$work")" EXIT

    # DTK ships one include tree per component (hip, hipblas, hipblaslt,
    # hipfft, rocblas, ...). Extract the curated public component trees and
    # merge them into one include root, which is what bindgen and build.rs
    # expect.
    tar --no-same-owner --no-same-permissions \
        -xzf "$archive" -C "$work/root" \
        --wildcards '*/include/*' 2>"$work/tar.err" || {
        cat "$work/tar.err" >&2
        echo "failed to extract the DTK archive" >&2
        exit 1
    }

    local -a include_dirs=()
    mapfile -t include_dirs < <(find "$work/root" -type d -path '*/include' -print | sort)
    [ ${#include_dirs[@]} -gt 0 ] || {
        cat "$work/tar.err" >&2
        echo "no include tree found in the DTK archive" >&2
        exit 1
    }

    version_header="$(find "$work/root" -type f -path '*/hip/include/hip/hip_version.h' -print -quit)"
    [ -n "$version_header" ] || {
        cat "$work/tar.err" >&2
        echo "no hip/include/hip/hip_version.h found in the DTK archive" >&2
        exit 1
    }
    grep -q '^#endif' "$version_header" || {
        echo "truncated $version_header" >&2
        exit 1
    }

    rm -rf "$target"
    mkdir -p "$target"
    trap "rm -rf $(printf '%q' "$work") $(printf '%q' "$target")" EXIT
    # Copy only public API trees and their dependencies. The top-level include
    # contains the real public headers, while some component trees only carry
    # deprecated wrappers; component trees supply headers the top level lacks.
    # Copy components first, then the top level, then hip last so hip wins.
    local rel component top_include="" hip_include=""
    local -a merged_components=()
    for source_include in "${include_dirs[@]}"; do
        rel="${source_include#"$work/root/"}"
        if [[ "$rel" == */*/* ]]; then
            component="${rel#*/}"
            component="${component%%/*}"
        else
            component="include"
        fi
        case "$component" in
            include) top_include="$source_include"; merged_components+=("$rel"); continue ;;
            hip) hip_include="$source_include"; merged_components+=("$rel"); continue ;;
            hipblas|hipblas-common|hipblaslt|hipfft|hiprand|hipsolver|hipsparse|hipsparselt|hiptensor|rocblas|rocsolver|rocfft|rocsparse|rocrand|roctracer|miopen|rccl|hsa|hipfile|rocprofiler-sdk) ;;
            *) continue ;;
        esac
        merged_components+=("$rel")
        cp -a "$source_include/." "$target/"
    done
    if [ -n "$top_include" ]; then
        # Symlinks here point at the component trees copied above.
        find "$top_include" -mindepth 1 -maxdepth 1 -type l -delete
        cp -a "$top_include/." "$target/"
    fi
    if [ -n "$hip_include" ]; then
        cp -a "$hip_include/." "$target/"
    else
        cp -a "${version_header%/hip/hip_version.h}/." "$target/"
    fi
    # DTK 25.04-era archives put roctx.h at the include root; normalize it to
    # the roctracer/roctx.h path used by the module configuration.
    if [ -f "$target/roctx.h" ] && [ ! -f "$target/roctracer/roctx.h" ]; then
        mkdir -p "$target/roctracer"
        cp -a "$target/roctx.h" "$target/roctracer/roctx.h"
    fi
    [ -s "$target/hip/hip_runtime.h" ] && [ -s "$target/hip/hiprtc.h" ] || {
        echo "incomplete HIP headers in the DTK archive" >&2
        exit 1
    }
    write_snapshot_checksums "$target"

    archive_bytes="$(stat -c '%s' "$archive")"
    {
        printf 'version: %s\n' "$version"
        printf 'url: %s\n' "$url"
        printf 'archive_bytes: %s\n' "$archive_bytes"
        printf 'components:'
        for rel in "${merged_components[@]}"; do
            printf ' %s' "$rel"
        done
        printf '\n'
    } >"$output_dir/dtk-$version/SOURCE"

    append_manifest "dtk-$version" "dtk-$version/include"
    rm -rf "$work"
    trap - EXIT
    echo "prepared DTK $version headers in $target" >&2
}

# ---------------------------------------------------------------------------
# Installed tree
# ---------------------------------------------------------------------------

snapshot_install() { # <rocm root>
    local root="$1" target version
    # Prefer the ROCm release; HIP_VERSION_* is a different number since ROCm 10.
    version="$(cat "$root/.info/version" 2>/dev/null || cat "$root/share/rocm-core/rocm_version" 2>/dev/null || true)"
    version="$(printf '%s' "$version" | tr -d '[:space:]')"
    if [ -z "$version" ]; then
        version="$(awk '
            /^#define HIP_VERSION_MAJOR/ { major = $3 }
            /^#define HIP_VERSION_MINOR/ { minor = $3 }
            /^#define HIP_VERSION_PATCH/ { patch = $3 }
            END { if (major != "" && minor != "" && patch != "")
                      print major "." minor "." patch }' \
            "$root/include/hip/hip_version.h")"
    fi
    [ -n "$version" ] || {
        echo "cannot read ROCm/HIP version from $root" >&2
        exit 1
    }

    target="$output_dir/rocm-$version/include"
    rm -rf "$target"
    copy_include_tree "$root/include" "$target"
    write_snapshot_checksums "$target"

    append_manifest "$version" "rocm-$version/include"
    echo "prepared ROCm $version headers from $root in $target" >&2
}

if [ -n "$dtk_version" ]; then
    snapshot_dtk "$dtk_version"
    exit 0
fi

if [ -n "$from_install" ]; then
    snapshot_install "$from_install"
else
    if [ ${#releases[@]} -eq 0 ]; then
        # One snapshot per ABI node, using the newest release in each node's
        # interval. Do not advance the newest past 10.2 without adding a new
        # rocm-* feature in releases.rs. ROCm 7.13 is skipped because its
        # channel ships core headers only.
        releases=(6.4.4 7.0.2 7.2.4 7.14 10.0 10.1 10.2)
    fi
    for release in "${releases[@]}"; do
        if [ "$source_kind" = git ]; then
            snapshot_tag "$release"
        else
            snapshot_packages "$release"
        fi
    done
fi

echo "manifest: $manifest"
