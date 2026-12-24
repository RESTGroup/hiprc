# Changelog

All notable changes to this project will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.3.0] - 2026-12-24

### Added

- DTK bindings now expose `hipsolverDiagType_t`, `hipDevResourceDesc_t`, and
  `hipExecutionCtx_t`; `import-as-cuda` gains DTK coverage for
  `CUdevResourceDesc`, `CUgreenCtx`, `cudaDevResourceDesc_t`,
  `cudaExecutionContext_t`, `cuGreenCtxCreate`, `cuDevResourceGenerateDesc`,
  `cudaGreenCtxCreate`, `cudaDevResourceGenerateDesc`, and
  `cusparseCreateConstSlicedEll`.

### Changed

- Canonicalize ABI-equivalent FFI declarations across ROCm and DTK to the
  newest ROCm spelling, including hipSOLVER module aliases,
  `hipsolverDnHandle_t`, hipSPARSE const descriptors, audited pointer
  constness, and the opaque handles `hipDevResourceDesc_t` and
  `hipExecutionCtx_t`. DTK code that used the previous family-specific
  spellings (for example `hipDevResourceDesc`, `hipGreenCtx`, and the
  `hipblas*` hipSOLVER aliases) must use the canonical names.
- In `import-as-cuda`, stop emitting `cusparseConstrainedGeMM` and
  `cusparseConstrainedGeMM_bufferSize` for DTK because cudarc spells their
  descriptors non-const while the canonical hipSPARSE aliases are const.
- Add a cross-family canonicalization pass to `bindings_generator` for
  ABI-equivalent aliases, pointer constness, and trailing commas. It runs
  before declaration merging and fails on unexpected audited shapes.
  Duplicated declarations drop from 152 to 2 names in hipSOLVER, 3 to 0 in
  hipSPARSE, 4 to 0 in rocSOLVER, and 11 to 9 in hip.

### Fixed

- Fix the `import-as-cuda` parity report so opaque handles reached through
  type-alias chains are classified as `aliased` rather than `shape-differs`.

## [0.2.1] - 2026-12-16

### Added

- `hip::result::device::{can_access_peer, enable_peer_access, disable_peer_access}`
  and `hip::result::memcpy_peer_async` as typed peer-access wrappers.
- `hip::result::stream::null`, returning the default HIP stream handle.
- `import_as_cuda::driver::result::stream::null`, returning the HIP default
  stream under cudarc's name.

### Changed

- The `import-as-cuda` module documentation, parity report, and README now
  distinguish symbol compatibility from semantic differences: absent CUDA
  contexts, context-scoped events, peer-access scope, and default-stream
  ordering.

## [0.2.0] - 2026-12-13

### Added

- `import-as-cuda` feature (`hiprc::import_as_cuda`), re-exporting hiprc under
  the names of cudarc 0.19.10 across `driver`, `runtime`, `cublas`, `cublaslt`,
  `cusolver`, `cusparse`, `curand`, `cufft`, `cutensor`, `nvrtc`, `nccl`, and
  `types`, with a full item-by-item parity report in
  `docs/compat/cudarc-0.19.10.md`. The module tracks the pinned cudarc release
  (`import_as_cuda::CUDARC_VERSION`) and promises no API stability across hiprc
  releases.
- Inherent `.result()` methods on `hip::sys::hipError_t` and
  `hiprtc::sys::hiprtcResult`.
- `hip::safe::CodeObject::{from_src, from_binary, from_file, as_bytes}`.
- `Debug` derive on `hipsolver::safe::HipsolverHandle`.
- `Copy` and `Clone` derives on `hiprand::sys::__half`.

### Changed

- Updated `libloading` from `0.8` to `0.9` (public dependency via
  `sys::lib() -> &'static libloading::Library`).
- `hip::sys::hipMemAllocationHandleType` and `hipblas::sys::hipblasGemmFlags_t`
  are now `#[repr(transparent)]` bitfield newtypes instead of closed Rust
  enums, making bitwise flag combinations sound while keeping `Type::VARIANT`
  constant paths valid.
- `hip::sys::double2` is now `#[repr(C, align(16))] struct double2 { pub x: f64, pub y: f64 }`
  (retaining `const fn new`, `x()`, and `y()`) instead of a `__m128d` tuple
  struct, matching the x86_64 SysV calling convention for by-value `double2`
  FFI calls and removing `#![allow(improper_ctypes)]` from every `sys` module.
- `rocprofiler::sys::ncclConfig_t` now binds its own 88-byte `ncclConfig_v22800`
  layout locally instead of aliasing `rccl::sys::ncclConfig_t` (72-byte
  `ncclConfig_v22700`), and `rocprofiler::sys::uint3` is normalized to a
  `#[repr(C)]` `{ x, y, z }` struct.
- Removed leaked `__BindgenOpaqueArray*` helpers and unused `__hip_internal_*`
  types from generated `sys` modules.
- Removed the root `[workspace]` table from `Cargo.toml` so `hiprc` is a
  standalone single-package crate; `bindings_generator` is its own standalone
  workspace and is excluded from published crate packages along with other
  repository-only files.
- Enabled `docs.rs` `doc_cfg` metadata (`--cfg docsrs`) and included
  `import-as-cuda` in `[package.metadata.docs.rs]`.

### Deprecated

- `hip::result::HipErrorCheck` and `hiprtc::result::HipRtcErrorCheck`: call the
  inherent `.result()` method on `hipError_t` and `hiprtcResult` instead.

### Fixed

- Fixed `aarch64-unknown-linux-gnu` compilation by using `std::ffi::c_char` in
  `hip::result` and `hiprtc::result` and selecting the Debian multiarch library
  search directory from `CARGO_CFG_TARGET_ARCH` in `build.rs`.
- Bounded the read in `hiprtc::result::Program::log` to the buffer returned by
  `hiprtcGetProgramLog`, avoiding out-of-bounds scanning when the log contains
  no NUL terminator.

## [0.1.1] - 2026-12-11

### Added

- DTK (Hygon DCU Toolkit) support as a second ABI family: `dtk-25040`,
  `dtk-26040`, and `dtk-26100` features, with DTK header snapshots and
  build-time detection (`HIPRC_DTK_VERSION`, `HIPRC_DTK_ROOT`, `/opt/dtk-*`);
  automatically detected roots are accepted only when they match the selected
  node.
- DTK bindings for `hip`, `hiprtc`, `hipblas`, `hipblaslt`, `hipfft`,
  `hiprand`, `hipsolver`, `hipsparse`, `rocblas`, `rocsolver`, `miopen`,
  `rccl`, and `roctx` on all three nodes. hipTensor, hipFile, hipSPARSELt, and
  rocprofiler-sdk are rejected for every DTK node.
- `hip::result::DeviceProperties` selects `hipDeviceProp_t_v2` on DTK and
  `hipDeviceProp_tR0600` on ROCm; `ABI_FAMILY` reports the active family.
- DTK builds honor `HIPRC_DTK_LIB_PATH` for runtime library lookup and never
  mix ROCm link roots. Unversioned DTK sonames are tried first so a ROCm
  `libamdhip64.so.7` cannot be loaded instead, and DTK's C++-mangled surface
  object exports are resolved through bindgen's `#[link_name]`.

### Changed

- ABI feature names and the registry are shared across two families; enabling
  more than one `rocm-*` or `dtk-*` feature is now a build error.
- `hipsparse` owns the shared sparse operand enums; `hipsparselt` reuses them.
  `hipsparse` no longer pulls in `hipsparselt` (`hipsparselt` now depends on
  `hipsparse`).
- DTK 25.04/26.04 hipBLAS `GemmEx`/`GemmStridedBatchedEx` wrappers convert the
  public `hipDataType`/`hipblasComputeType_t` arguments to the legacy
  `hipblasDatatype_t` these releases declare; hipRAND `set_ordering` is gated
  off for DTK 25.04, which lacks the symbol.
- `scripts/fetch-rocm-headers.sh --dtk` downloads the full DTK tarball instead
  of a 150 MiB prefix, extracts a curated set of public component include
  trees plus the archive's top-level include, and caches the archive under
  `sources/dtk-<version>.tar.gz`.

## [0.1.0] - 2026-12-10

Initial release.

### Added

- HIP runtime safe wrappers (`hip`): contexts, streams, events, slices and
  views, modules and functions, graphs, and unified memory.
- `hip` safe-wrapper parity with cudarc for portable APIs: slice/view
  splitting, transmute and leak helpers, stream fork/join, cooperative
  launches, module globals, device limits/cache/UUID queries, event-tracking
  toggles, occupancy queries, unified-memory device/host trait
  implementations, and profiler control.
- hipRTC compilation with automatic device architecture selection (`hiprtc`).
- Safe wrappers for hipBLAS (`hipblas`), hipBLASLt (`hipblaslt`), and
  hipRAND (`hiprand`).
- hipFFT (`hipfft`, opt-in): `Complex32`/`Complex64` types, classic plan and
  execution wrappers for C2C, R2C/C2R, Z2Z, and D2Z/Z2D, batched `plan_many`,
  and result-level `hipfftXt` descriptors, callbacks, and multi-device plans.
  ROCm 10.1+ adds JIT-callback and extended work-area entry points.
- hipTensor (`hiptensor`, opt-in, ROCm 7.2+): result-level wrappers over the
  C API's contraction, trinary contraction (ROCm 7.14+), reduction,
  permutation, and elementwise pipelines, plus plan and kernel cache
  management. Enabling the feature with `rocm-06040` or `rocm-07000` is a
  build error. The `hiptensorLogger*` family stays `sys`-only; the
  `hiptensorLoggerSetFile` entry point is not bound because it requires the
  glibc `FILE` layout.
- ROCTX annotations (`roctx`, opt-in, standalone): marks, pushed ranges, and
  an RAII range guard over the legacy `roctracer/roctx.h` surface served by
  `libroctx64`, matching cudarc's `nvtx` tier.
- RCCL collectives (`rccl`, opt-in): communicator ids, per-rank communicators
  (`from_rank`, and `from_devices` through `ncclCommInitAll` to avoid the
  sequential-init deadlock), broadcast/reduce/reduce-scatter/all-gather/
  all-reduce/send/recv, custom reduction operators, and group guards, in
  cudarc's `nccl` shape.
- hipFile (`hipfile`, opt-in, ROCm 7.14+): result-level wrappers over the
  GPU IO driver, file-handle and buffer registration, stream registration,
  synchronous and asynchronous reads/writes, batch IO queues, configuration
  parameters, and statistics. Enabling the feature with `rocm-07020` or
  older is a build error.
- hipSPARSELt (`hipsparselt`, opt-in): result-level wrappers over handle,
  dense and structured-sparse descriptors, matmul descriptor, algorithm
  selection, plan, workspace, execution, compression, and pruning. The
  SpMMA pipeline is CDNA-only upstream; unsupported GPUs report
  `HIPSPARSE_STATUS_NOT_SUPPORTED`.
- hipSOLVER (`hipsolver`, opt-in): generated result wrappers over the full
  dense, 64-bit-integer (`hipsolverDnX*`), refactor, and sparse surfaces
  (status mapped to `Result`, version-gated per ROCm release), plus a thin
  safe `HipsolverHandle` with stream binding. `hipsolver` implies `hipblas` for the shared enums.
- hipSPARSE (`hipsparse`, opt-in): generated result wrappers over the full
  sparse surface (generic SpMM/SpMV, conversions, preconditioners, dense-to-
  sparse and sparse-to-dense), matching cudarc's sys + result tier. No safe
  layer.
- rocBLAS (`rocblas`, opt-in) and rocSOLVER (`rocsolver`, opt-in, depends on
  `rocblas`): generated result wrappers over the native backend surfaces
  (~1220 and ~1053 result wrappers); rocSOLVER reuses the rocBLAS handle and
  status types via the reuse table's prefix patterns.
- MIOpen (`miopen`, opt-in): generated result wrappers over the deep-learning
  primitive surface (~226 entry points: handles, tensor/convolution
  descriptors, operators, fusion). MIOpen diverges from cuDNN, so a safe
  layer is deferred; the generated surface lands first.
- rocprofiler-sdk (`rocprofiler`, opt-in, ROCm 7.14+): generated result
  wrappers over the profiling SDK surface (contexts, buffers, callback and
  buffer tracing services, counters, PC sampling, agent queries). Passive
  queries work in any process; context creation requires the SDK's tool
  launcher environment.
- ABI-node features `rocm-06040` through `rocm-10020`, with bindings
  generated from ROCm header snapshots.
- ROCm 10.2 bindings (`rocm-10020`): GPUDirect RDMA flush, per-device
  kernel attributes, library-to-module lookup, and module function
  enumeration.
- Dynamic loading (default) and dynamic linking modes.

### Changed

- Shared ROCm base types are generated once and re-exported from the owning
  module: `hip::sys` owns the stream and library handles, `hipDataType`, the
  complex/vector types, and the JIT enums; the new `hipblas_common` module
  owns `hipblasStatus_t`, `hipblasOperation_t`, and `hipblasComputeType_t`.
  Library `sys` paths remain valid, and cross-module handles no longer need
  casts.
- ABI-node features use arithmetic ROCm version codes (`major * 1000 + minor *
  10`, zero-padded to five digits): `rocm-07020` (ROCm 7.2, was
  `rocm-07200`), `rocm-10010` (10.1, was `rocm-10100`), and `rocm-10020`
  (10.2, was `rocm-10200`).
- `hiprtc` now enables `hip`, matching its existing use of the HIP runtime.
- `sys::hipblasStatus_t::result()` is no longer inherent; use
  `HipblasError(status).result()` or `HipblasLtError(status).result()`.
