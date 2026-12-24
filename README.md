# hiprc

Rust HIP/ROCm and Hygon DTK FFI bindings and safe wrappers — the AMD
counterpart to [cudarc](https://github.com/chelsea0x3b/cudarc).

```rust
use hiprc::hip::{HipContext, LaunchConfig, PushKernelArg};

let ctx = HipContext::new(0)?;
let stream = ctx.default_stream();
let a = stream.clone_htod(&[1.0f32, 2.0, 3.0])?;
let host = stream.clone_dtoh(&a)?;
```

## Status

`0.3` release. ROCm and DTK now share canonicalized FFI spellings; the native
API follows cudarc's shape closely so code can be ported by rename, and opt-in
cudarc-compatible names are available behind the `import-as-cuda` feature.

| module | tier |
| --- | --- |
| `hip` | context, streams, events, slices/views, modules, graphs, unified memory |
| `hiprtc` | compile to code object, auto device architecture |
| `hipblas` | handle + gemm/gemv/asum/grouped-gemm traits |
| `hipblaslt` | matmul descriptors, epilogues, heuristics |
| `hipfft` | plan/exec for C2C, R2C/C2R, Z2Z, D2Z/Z2D; batched plans; Xt result level (opt-in) |
| `hiprand` | generator + fill traits |
| `hiptensor` | contraction, reduction, permutation, elementwise; result level (opt-in, ROCm 7.2+) |
| `roctx` | marks, pushed ranges, RAII ranges (opt-in, standalone) |
| `rccl` | communicator id, rank communicators, collectives, groups (opt-in) |
| `hipfile` | GPU file IO driver, handles, buffers, sync/async and batch IO; result level (opt-in, ROCm 7.14+) |
| `hipsparselt` | structured-sparse matmul pipeline; result level (opt-in) |
| `hipsolver` | dense/sparse solvers; generated result level + thin handle (opt-in) |
| `hipsparse` | sparse linear algebra; generated result level (opt-in) |
| `rocblas` | native BLAS backend; generated result level (opt-in) |
| `rocsolver` | native LAPACK backend; generated result level (opt-in) |
| `miopen` | deep-learning primitives; generated result level (opt-in) |
| `rocprofiler` | profiling SDK (7.14+); generated result level (opt-in) |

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

## DTK (Hygon DCU Toolkit)

DTK is Hygon's ROCm-derived toolkit. It is a separate ABI family: DTK release
numbers do not follow ROCm's, and one build enables at most one ABI feature
across both families. Mixing `rocm-*` and `dtk-*`, or two nodes of the same
family, is a build error.

DTK features use `major * 1000 + minor * 10 + patch`, with the patch slot
normalized to 0 for the current nodes (`dtk-26040` for DTK 26.04.1). A patch
release reuses its minor's node until a new ABI needs a separate feature.

| feature | DTK | packaged HIP | bound modules |
| --- | --- | --- | --- |
| `dtk-25040` | 25.04.4 | 6.3.25521 | full DTK module set |
| `dtk-26040` | 26.04.1 | 6.3.26255 | full DTK module set |
| `dtk-26100` | 26.10 | 7.2.26365 | full DTK module set |

The full DTK module set is `hip`, `hiprtc`, `hipblas`, `hipblaslt`, `hipfft`,
`hiprand`, `hipsolver`, `hipsparse`, `rocblas`, `rocsolver`, `miopen`, `rccl`,
and `roctx`. DTK ships no hipTensor, hipFile, hipSPARSELt, or rocprofiler-sdk
headers, so those features fail at build time on every DTK node. On ROCm,
hipTensor, hipFile, and rocprofiler-sdk have ABI-node floors; hipSPARSELt does
not. rocprofiler-sdk is distinct from the older `rocprofiler/v2` headers DTK
does carry.

Detection is conservative. An explicit `dtk-*` feature is authoritative;
otherwise `HIPRC_DTK_VERSION` / `HIPRC_DTK_ROOT`, then a HIP path under a
`dtk-<version>` directory (including `hipconfig --path`), then the ROCm
detection described above, then an installed `/opt/dtk-*`. `HIP_PATH` may
point at either toolkit. `hipconfig --version` reports the packaged HIP
version, not the DTK release, so DTK versions come from
`HIPRC_DTK_VERSION` or the installation path. An automatically detected DTK
root is used only when it matches the selected node; `HIPRC_DTK_ROOT` is
treated as an explicit choice.

DTK device queries use `hipGetDeviceProperties_v2` and the larger
`hipDeviceProp_t_v2`; `hip::result::DeviceProperties` selects the right type at
compile time. DTK 26.10 also exposes the fat-binary, code-object-library, and
driver launch-config APIs, so those wrappers are available under
`dtk-26100`.

DTK support ships from hiprc 0.1.1. Enable the `dtk-*` feature matching the
installed toolkit; hiprc 0.1.0 does not recognize `dtk-*` features.

Source the toolkit's `env.sh` before building or running. DTK keeps OpenMP and
ROCm SMI in non-default subdirectories, and math libraries will fail to load
without those directories on `LD_LIBRARY_PATH`.

## Linking

Dynamic loading is the default: no toolkit libraries are needed at build time,
and symbols resolve on first use. Enable `dynamic-linking` to link directly
against the libraries. There is no static-linking mode (no static HIP runtime
exists).

Runtime library lookup honors `HIPRC_ROCM_LIB_PATH` / `HIPRC_DTK_LIB_PATH`
(colon-separated directories), `HIPRC_LIB_<NAME>` (an explicit library file),
`LD_LIBRARY_PATH`, and the build-time installation path. Dynamic linking never
mixes ROCm and DTK search roots: the two toolkits share library sonames.

## Installation

hiprc 0.3 is published on crates.io. Add it with the `rocm-*` feature matching
your installed ROCm release:

```toml
[dependencies]
hiprc = { version = "0.3", features = ["rocm-10020"] }
```

`hip`, `hiprtc`, `hipblas`, `hipblaslt`, and `hiprand` are default features;
the remaining modules are opt-in. `hiptensor` needs ROCm 7.2 or newer,
`hipfile` needs ROCm 7.14 or newer.

A publish dry run needs no ROCm or DTK installation; pass an explicit ABI node
so the build does not probe the host:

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

`bindings_generator` regenerates the committed `sys` bindings from ROCm and
DTK header snapshots. No installation is needed to generate bindings:

```text
scripts/fetch-rocm-headers.sh        # 6.4.4, 7.0.2, 7.2.4, 7.14, 10.0, 10.1, 10.2
scripts/fetch-rocm-headers.sh 10.0   # one release
scripts/fetch-rocm-headers.sh --dtk 26.10  # one DTK release
cargo run --manifest-path bindings_generator/Cargo.toml -- \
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
`cfg(any(feature = "rocm-*", feature = "dtk-*"))` for the toolkit releases in
which it is in effect. A declaration that changes between releases is emitted
separately per range, so calling an API with a newer shape than the selected
ABI feature is a compile error rather than a runtime `dlopen` failure. ROCm
and DTK are independent axes: a declaration that differs between the toolkits
gets one gated entry per family instead of pretending the shapes are
interchangeable.

The DTK fetch mode downloads the full release tarball, verifies it with
`gzip -t`, and extracts a curated set of public component include trees plus
the archive's top-level include into one include root. It skips components
hiprc does not bind (for example hipcub, hipdnn, rocprim, rocthrust,
rocalution, and opencl) and compiler/CUDA/internal trees that carry
conflicting copies of `hsa/` and standard headers. The top-level include is
authoritative; some component trees carry only deprecated wrappers. The
snapshot's `SOURCE` file records the merged component trees and `manifest.tsv`
records the include root; a component absent from `SOURCE` can still be
provided by the top-level include. `build.rs` rejects a module whose generated
bindings do not list the selected `dtk-*` feature.
`HIPRC_DTK_TIMEOUT` controls the download timeout (default 7200 seconds). The
full tarball is cached as `sources/dtk-<version>.tar.gz` and reused on reruns;
delete that file to force a fresh download.

Each `rocm-*` feature uses the newest header snapshot in its ABI-node
interval: `rocm-07020` uses 7.2 (7.13 is core-only), `rocm-10000` uses 10.0
(HIP 7.15), `rocm-10010` uses 10.1 (HIP 7.16 / `hip_10.1`), and
`rocm-10020` uses the 10.2 header set (HIP 7.17) and exports ABI node
`hip_7.18`. Runs of identical
declarations extend through `rocm-10020`.

ROCm 10.2 exports HIP-versioned nodes (`hip_7.16` through `hip_7.18`)
instead of a ROCm-versioned one; 10.1's `hip_10.1` was a one-off.

## cudarc-compatible names (`import-as-cuda`)

The `import-as-cuda` feature adds the module `hiprc::import_as_cuda`, which
re-exports hiprc under the names cudarc 0.19.10 uses. A crate written against
cudarc switches with one cfg-gated alias per module:

```toml
hiprc = { features = ["import-as-cuda", "hiprtc", "hipblas"] }
```

```rust
#[cfg(feature = "cuda")]
use cudarc;
#[cfg(not(feature = "cuda"))]
use hiprc::import_as_cuda as cudarc;

use cudarc::driver::safe::CudaContext;
```

Every existing `use cudarc::…` line below the alias stays unchanged; the
names can also be spelled `hiprc::import_as_cuda::…`. The alias works only in
the module where it is declared, because a `use` does not reach submodules.

| cudarc module | hiprc module | hiprc feature | beyond `sys` |
| --- | --- | --- | --- |
| `driver`, `runtime` | `hip` | `hip` | `driver`: `result` and `safe` with aliases and adapters; `runtime`: `result` aliases where names match |
| `cublas` | `hipblas` | `hipblas` | `result`, `safe`: aliases (error type, `CudaBlas` handle) |
| `cublaslt` | `hipblaslt` | `hipblaslt` | `result`, `safe`: aliases where names match |
| `cusolver` | `hipsolver` | `hipsolver` | `result`, `safe`: aliases (status type, `DnHandle`) |
| `cusparse` | `hipsparse` | `hipsparse` | `result`: aliases |
| `curand` | `hiprand` | `hiprand` | `result`, `safe`: aliases where names match |
| `cufft` | `hipfft` | `hipfft` | `result`, `safe`: aliases where names match |
| `cutensor` | `hiptensor` | `hiptensor` | `result`: aliases; `sys`: `cutensorGetCudartVersion` adapter |
| `nvrtc` | `hiprtc` | `hiprtc` | `result`, `safe`: adapters (`Ptx::to_src`, `CompileOptions`, `compile_ptx_with_opts`) |
| `nccl` | `rccl` | `rccl` | `result`, `safe`: aliases where names match |
| `types` | `types` | — | `CudaTypeName` |

Each compat sub-module is enabled by the hiprc feature in its row. The report
lists what "where names match" leaves out. `cudnn`, `nvtx`, `cufile`, `cupti`,
and `cusolvermg` have no HIP counterpart and are not provided.

**This is not a drop-in replacement.** The names are cudarc's; the types,
values, and behavior are HIP's. Every difference is enumerated in
`docs/compat/cudarc-0.19.10.md`, one line per cudarc item: `aliased`,
`renamed-variant`, `rebuilt-flag-type`, `translated`, `adapted`,
`signature-differs`, `shape-differs`, or `missing`. What a port meets most
often:

- `CUdeviceptr` is an integer here, as in cudarc. hiprc's own `leak`,
  `upgrade_device_ptr`, and `view_ptr*` methods and structs such as
  `CUDA_MEMCPY2D` keep the pointer; convert with `as usize as *mut c_void`.
  `DevicePtr` and `DevicePtrMut` are blanket impls over the hiprc traits of
  the same name: code generic over the hiprc traits, and types with their own
  hiprc impl, do not meet the cudarc-shaped traits.
- Constants keep cudarc's names and carry HIP's values. Never hard-code CUDA
  numbers.
- HIP has no counterpart for some entry points (`cublasLtMatmulAlgoCheck`,
  `cusolverDnXgesvd` on older ABI nodes, the PTX JIT functions), no CUDA
  contexts (`cuCtx*`, primary contexts), no profiler start/stop, and no
  cudarc version constants.
- Names and signatures do not imply behavior. `driver::result::stream::null`
  returns HIP's default stream under HIP's ordering rules, not a promise of
  CUDA legacy-stream transitivity. Events require the same device context;
  CUDA cross-context event operations are unsupported. Peer access is
  device-scoped (`hipDevice*PeerAccess`, `hipMemcpyPeerAsync`) rather than
  context-scoped, so context-shaped peer APIs and `cu_ctx` remain missing.
- Some names are withheld on purpose, because the nearest HIP name has a
  different meaning: `nvrtcGetCUBIN{,Size}` (hipRTC returns unlinked LLVM IR);
  device attributes HIP collapses onto one value (`cudaDevAttrGpuOverlap`, the
  2D/3D surface and texture extent axes, and
  `CU_DEVICE_ATTRIBUTE_CAN_USE_STREAM_WAIT_VALUE_NOR`); and
  `CUSOLVER_STATUS_IRS_*`. The report lists each as `missing` with the reason.
- `nvrtc::safe` rejects options HIPRTC cannot express (`prec_sqrt`,
  `prec_div`, `maxrregcount`) with a compile error instead of ignoring them;
  `ftz`, `fmad`, and `use_fast_math` map onto the matching Clang flags.
- Available functions follow hiprc's ABI-node features, not cudarc's
  `cuda-XXXXX` features.

**No API stability.** `import_as_cuda` follows the cudarc release named by
`import_as_cuda::CUDARC_VERSION` and promises no API stability across hiprc
releases, not even patch releases. The pin moves when the maintainers decide,
without a minor version bump. Pin hiprc exactly (`=x.y.z`) if you use this
module. Everything else in hiprc keeps normal semver.

Regenerating the module and the report:

```text
cudarc_dir="$(scripts/fetch-cudarc-source.sh)"
cargo run --manifest-path bindings_generator/Cargo.toml -- \
    --compat-cudarc "$cudarc_dir"
cargo fmt --all
```

The script checks the cudarc tarball against the pinned sha256 and caches it
under `HIPRC_CUDARC_CACHE_DIR`. The pass reads the committed bindings and the
cudarc source; it needs no header snapshots and runs no bindgen. CI
regenerates both and fails on a diff or on an unexpected file, so a new
difference can only enter through a reviewed change.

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

See [FUNDING.md](FUNDING.md).

## License

MIT OR Apache-2.0.
