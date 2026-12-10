# hiprc

Rust HIP/ROCm FFI bindings and safe wrappers — the AMD counterpart to
[cudarc](https://github.com/chelsea0x3b/cudarc).

```rust
use hiprc::hip::{HipContext, LaunchConfig, PushKernelArg};

let ctx = HipContext::new(0)?;
let stream = ctx.default_stream();
let a = stream.clone_htod(&[1.0f32, 2.0, 3.0])?;
let host = stream.clone_dtoh(&a)?;
```

## Status

Initial `0.1` release. The API follows cudarc's shape closely so code can be
ported by rename; it is not a compatibility layer.

| module | tier | status |
| --- | --- | --- |
| `hip` | context, streams, events, slices/views, modules, graphs, unified memory | implemented |
| `hiprtc` | compile to code object, auto device architecture | implemented |
| `hipblas` | handle + gemm/gemv/asum/grouped-gemm traits | implemented |
| `hipblaslt` | matmul descriptors, epilogues, heuristics | implemented |
| `hipfft` | plan/exec for C2C, R2C/C2R, Z2Z, D2Z/Z2D; batched plans; Xt result level (opt-in) | implemented |
| `hiprand` | generator + fill traits | implemented |
| `hiptensor` | contraction, reduction, permutation, elementwise; result level (opt-in, ROCm 7.2+) | implemented |
| `roctx` | marks, pushed ranges, RAII ranges (opt-in, standalone) | implemented |
| `rccl` | communicator id, rank communicators, collectives, groups (opt-in) | implemented |
| `hipfile` | GPU file IO driver, handles, buffers, sync/async and batch IO; result level (opt-in, ROCm 7.14+) | implemented |
| `hipsparselt` | structured-sparse matmul pipeline; result level (opt-in) | implemented |
| `hipsolver` | dense/sparse solvers; generated result level + thin handle (opt-in) | implemented |
| `hipsparse` | sparse linear algebra; generated result level (opt-in) | implemented |
| `rocblas` | native BLAS backend; generated result level (opt-in) | implemented |
| `rocsolver` | native LAPACK backend; generated result level (opt-in) | implemented |
| `miopen` | deep-learning primitives; generated result level (opt-in) | implemented |
| `rocprofiler` | profiling SDK (7.14+); generated result level (opt-in) | implemented |

## Supported ROCm versions

The version axis follows the HIP ELF ABI nodes exported by `libamdhip64`.
Each feature is named by the introducing ROCm release as its arithmetic version
code (`major * 1000 + minor * 10`, zero-padded to five digits): ROCm 7.2 is
`rocm-07020`, 7.14 is `rocm-07140`, and 10.2 is `rocm-10020`. ROCm 8 and 9
were never released; ROCm 10.x ships HIP 7.15 and newer.

| feature | ROCm releases | newest HIP ABI node |
| --- | --- | --- |
| `rocm-06040` | 6.4–6.x | `hip_6.4` |
| `rocm-07000` | 7.0–7.1 | `hip_6.5` |
| `rocm-07020` | 7.2–7.13 | `hip_7.2` |
| `rocm-07140` | 7.14 | `hip_7.14` |
| `rocm-10000` | 10.0 | `hip_7.15` |
| `rocm-10010` | 10.1 | `hip_10.1` |
| `rocm-10020` | 10.2 | `hip_7.18` |

With no `rocm-*` feature, the version is detected at build time from
`HIPRC_ROCM_VERSION` (then `HIP_VERSION`, then `ROCM_VERSION`), then the ROCm
release file of the installation reported by `hipconfig --path`
(`.info/version` or `share/rocm-core/rocm_version`), then `hipconfig --version`
as a last resort. `HIPRC_ROCM_ROOT`, `HIP_PATH`, and `ROCM_PATH` select the
installation root. An explicit `rocm-*` feature takes precedence over the
version variables (`HIPRC_ROCM_VERSION`, `HIP_VERSION`, `ROCM_VERSION`).

## Linking

Dynamic loading is the default: no ROCm libraries are needed at build time,
and symbols resolve on first use. Enable `dynamic-linking` to link directly
against the libraries. There is no static-linking mode (no static HIP runtime
exists).

Runtime library lookup honors `HIPRC_ROCM_LIB_PATH` (colon-separated
directories), `HIPRC_LIB_<NAME>` (an explicit library file), `LD_LIBRARY_PATH`,
and the build-time installation path.

## Installation

hiprc 0.1 is published on crates.io. Add it with the `rocm-*` feature matching
your installed ROCm release:

```toml
[dependencies]
hiprc = { version = "0.1", features = ["rocm-10020"] }
```

`hip`, `hiprtc`, `hipblas`, `hipblaslt`, and `hiprand` are default features;
the remaining modules are opt-in. `hiptensor` needs ROCm 7.2 or newer,
`hipfile` needs ROCm 7.14 or newer.

A publish dry run needs no ROCm installation; pass an explicit ABI node so
the build does not probe the host:

```text
cargo publish --dry-run -F rocm-10020
```

Prerequisites:

- Rust 1.88+ (edition 2024, let-chains).
- A ROCm installation is optional for compilation: generated bindings encode
  every ABI node, and without an installation or `rocm-*` feature the newest
  node is selected with a warning. `dynamic-linking` needs the libraries at
  link time; the default dynamic-loading mode resolves them at runtime.
- For regenerating bindings: `bindgen` (which needs `libclang`), `rustfmt`,
  `curl`, and `dpkg-deb` (or `ar` and `tar`).

## Examples

```text
cargo run --example alloc
cargo run --example saxpy --features hiprtc
cargo run --example streams
cargo run --example threading
cargo run --example unified_memory
cargo run --example fft --features hipfft
```

GPU tests skip themselves when no HIP device is present; on a GPU host run
them with one test thread:

```text
cargo test --features hiprtc -- --test-threads=1
cargo test --features hipfft --test hipfft_gpu -- --test-threads=1
```

The hipFFT Xt descriptor test requires at least two GPUs and skips itself
otherwise.

## Platform notes

Linux is the supported platform. The dynamic-loading path is portable in
principle, but the library names and detection logic target ROCm's Linux
install layouts; Windows HIP SDK is untested.

ROCm 10 and newer no longer share HIP's major version. Always read
`hip_version.h`/`rocm_version.h` independently rather than deriving one from
the other.

## Bindings

`bindings_generator` regenerates the committed `sys` bindings from ROCm header
snapshots. No ROCm installation is needed to generate bindings:

```text
scripts/fetch-rocm-headers.sh        # 6.4.4, 7.0.2, 7.2.4, 7.14, 10.0, 10.1, 10.2
scripts/fetch-rocm-headers.sh 10.0   # one release
cargo run -p bindings_generator -- \
    --headers-dir ~/rocm/downloads/hiprc-rocm-headers
cargo fmt --all -- --check
```

The generator rustfmt-formats both `sys/mod.rs` and generated `result.rs`;
`cargo fmt --all -- --check` verifies the committed tree.

Headers come from the official package repositories, the same model cudarc
uses for the CUDA redistributables:

- Releases up to 7.2 are `-dev` packages in
  `https://repo.radeon.com/rocm/apt/<release>`.
- Later releases are `amdrocm-*-dev` packages in the Radeon Software
  channels under `https://repo.radeon.com/rocmradeon/apt/` (26.13 ships ROCm
  7.14, 26.14 ships 10.0, 26.16 ships 10.1, 26.17 ships 10.2). The script
  discovers the channel for a requested version. ROCm 7.13 is not in the
  default set because its channel publishes core headers only.
- `--source git` sparse-clones upstream tags instead, for releases that have
  them.
- `--from-install <root>` copies an installed include tree.

Every source writes a movable `manifest.tsv` next to the snapshots, and each
snapshot's include tree carries `SHA256SUMS` for input integrity. Package
downloads are recorded in `packages.tsv` as `<sha256>\t<url>`; cached `.deb`
files are verified against their sidecar before reuse. Package archives
include the CMake-generated version and export headers, so no header synthesis
is needed.

For each module the generator runs bindgen once per snapshot, merges the
results into a union of declarations, and gates every item with
`cfg(any(feature = "rocm-*"))` for the releases in which it is in effect. A
declaration that changes between releases is emitted separately per range, so
calling an API with a newer shape than the selected `rocm-*` feature is a
compile error rather than a runtime `dlopen` failure.

Each `rocm-*` feature uses the newest header snapshot in its ABI-node
interval: `rocm-07020` uses 7.2 (7.13 is core-only), `rocm-10000` uses 10.0
(HIP 7.15), `rocm-10010` uses 10.1 (HIP 7.16 / `hip_10.1`), and
`rocm-10020` uses the 10.2 header set (HIP 7.17) and exports ABI node
`hip_7.18`. Runs of identical
declarations extend through `rocm-10020`.

ROCm 10.2 exports HIP-versioned nodes (`hip_7.16` through `hip_7.18`)
instead of a ROCm-versioned one; 10.1's `hip_10.1` was a one-off.

## Origins and related projects

hiprc originated as an underlying GPU dependency for
[REST](https://gitee.com/restgroup/rest), a Rust-based electronic-structure
toolkit, and [RSTSR](https://github.com/RESTGroup/rstsr), an n-dimensional
tensor library for scientific computing. It now targets a separate layer:
HIP/ROCm FFI bindings and safe wrappers. The crate is usable independently and
does not depend on either project.

## AI disclosure

This project is human-guided. Code generation and documentation are primarily
produced by AI coding agents; humans set the design, scope, review, and release
decisions.

## Acknowledgments

hiprc significantly follows the design and spirit of
[cudarc](https://github.com/chelsea0x3b/cudarc), the CUDA counterpart. Thanks
to its authors and contributors.

## Funding

Supported by the National Natural Science Foundation of China (NSFC), grant
22503020, and by the REST development team in the groups of Xin Xu (徐昕) and
Igor Ying Zhang (张颖). See [FUNDING.md](FUNDING.md).

## License

MIT OR Apache-2.0.
